use crate::errors::Error;
use std::time::{Duration, Instant};

/// Controls how failed requests are retried with exponential backoff.
///
/// Start from [`RetryConfig::default`] and chain the setters for the values you want to change.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct RetryConfig {
    /// The delay before the first retry.
    pub initial_interval: Duration,
    /// The longest delay between two attempts.
    pub max_interval: Duration,
    /// The factor the delay grows by after every attempt.
    pub exponent: f64,
    /// Retrying stops once this much time has passed since the first attempt.
    pub max_elapsed_time: Duration,
    /// Status codes to retry, either exact (`"429"`) or a range (`"5XX"`).
    pub status_codes: Vec<String>,
    /// Whether to retry when the connection fails or times out.
    pub retry_connection_errors: bool,
}

impl Default for RetryConfig {
    /// Retries `5XX` responses and connection failures, starting at 500ms
    /// and growing by half each attempt up to 60s, for at most an hour.
    fn default() -> Self {
        RetryConfig {
            initial_interval: Duration::from_millis(500),
            max_interval: Duration::from_millis(60_000),
            exponent: 1.5,
            max_elapsed_time: Duration::from_millis(3_600_000),
            status_codes: vec!["5XX".to_string()],
            retry_connection_errors: true,
        }
    }
}

impl RetryConfig {
    /// Sets the delay before the first retry.
    #[must_use]
    pub fn with_initial_interval(mut self, initial_interval: Duration) -> Self {
        self.initial_interval = initial_interval;
        self
    }

    /// Sets the maximum delay between attempts.
    #[must_use]
    pub fn with_max_interval(mut self, max_interval: Duration) -> Self {
        self.max_interval = max_interval;
        self
    }

    /// Sets the exponential backoff factor.
    #[must_use]
    pub fn with_exponent(mut self, exponent: f64) -> Self {
        self.exponent = exponent;
        self
    }

    /// Sets the total time available for retries.
    #[must_use]
    pub fn with_max_elapsed_time(mut self, max_elapsed_time: Duration) -> Self {
        self.max_elapsed_time = max_elapsed_time;
        self
    }

    /// Sets the exact status codes and ranges that trigger retries.
    #[must_use]
    pub fn with_status_codes(mut self, status_codes: Vec<String>) -> Self {
        self.status_codes = status_codes;
        self
    }

    /// Enables or disables retries for connection failures and timeouts.
    #[must_use]
    pub fn with_retry_connection_errors(mut self, retry_connection_errors: bool) -> Self {
        self.retry_connection_errors = retry_connection_errors;
        self
    }

    #[allow(dead_code)]
    pub(crate) fn backoff(
        initial_interval_ms: u64,
        max_interval_ms: u64,
        exponent: f64,
        max_elapsed_time_ms: u64,
        status_codes: &[&str],
        retry_connection_errors: bool,
    ) -> Self {
        RetryConfig {
            initial_interval: Duration::from_millis(initial_interval_ms),
            max_interval: Duration::from_millis(max_interval_ms),
            exponent,
            max_elapsed_time: Duration::from_millis(max_elapsed_time_ms),
            status_codes: status_codes.iter().map(|code| code.to_string()).collect(),
            retry_connection_errors,
        }
    }

    fn retries_status(&self, status: u16) -> bool {
        self.status_codes
            .iter()
            .any(|pattern| matches_status(pattern, status))
    }

    fn delay(&self, attempt: u32) -> Duration {
        use std::hash::{BuildHasher, Hasher};

        let max = self.max_interval.as_secs_f64();
        let base =
            self.initial_interval.as_secs_f64() * self.exponent.powi(attempt.min(1024) as i32);
        let capped = if base.is_finite() {
            base.clamp(0.0, max)
        } else {
            max
        };
        let random = std::collections::hash_map::RandomState::new()
            .build_hasher()
            .finish();
        let jitter = 0.75 + (random % 1000) as f64 / 1000.0 * 0.5;
        Duration::try_from_secs_f64((capped * jitter).min(max)).unwrap_or(self.max_interval)
    }
}

/// Reports whether a status code matches an exact (`"404"`) or range (`"4XX"`) pattern.
pub(crate) fn matches_status(pattern: &str, status: u16) -> bool {
    let pattern = pattern.trim();
    if let Ok(code) = pattern.parse::<u16>() {
        return code == status;
    }
    let bytes = pattern.as_bytes();
    bytes.len() == 3
        && bytes[0].is_ascii_digit()
        && bytes[1..].iter().all(|b| b.eq_ignore_ascii_case(&b'x'))
        && u16::from(bytes[0] - b'0') == status / 100
}

fn retry_after(response: &reqwest::Response) -> Option<Duration> {
    let header = |name: &str| Some(response.headers().get(name)?.to_str().ok()?.trim());
    if let Some(ms) = header("retry-after-ms").and_then(|s| s.parse::<u64>().ok()) {
        return Some(Duration::from_millis(ms));
    }
    let value = header("retry-after")?;
    if let Ok(seconds) = value.parse::<u64>() {
        return Some(Duration::from_secs(seconds));
    }
    let date = httpdate::parse_http_date(value).ok()?;
    Some(
        date.duration_since(std::time::SystemTime::now())
            .unwrap_or_default(),
    )
}

pub(crate) async fn send(
    client: &reqwest::Client,
    request: reqwest::Request,
    config: Option<&RetryConfig>,
    timeout: Option<Duration>,
    hooks: &crate::hooks::Hooks,
    ctx: &crate::hooks::HookContext,
) -> Result<reqwest::Response, Error> {
    let mut request = request;
    *request.timeout_mut() = timeout;
    let Some(config) = config else {
        let request = hooks.before_request(ctx, request).await?;
        return client.execute(request).await.map_err(Error::transport);
    };

    let start = Instant::now();
    let mut attempt: u32 = 0;

    loop {
        let Some(mut attempt_request) = request.try_clone() else {
            let request = hooks.before_request(ctx, request).await?;
            return client.execute(request).await.map_err(Error::transport);
        };
        if let Some(timeout) = timeout {
            *attempt_request.timeout_mut() = Some(timeout.saturating_sub(start.elapsed()));
        }
        let attempt_request = hooks.before_request(ctx, attempt_request).await?;

        let result = client.execute(attempt_request).await;
        let server_delay = match &result {
            Ok(response) if config.retries_status(response.status().as_u16()) => {
                retry_after(response)
            }
            Err(err)
                if config.retry_connection_errors && (err.is_connect() || err.is_timeout()) =>
            {
                None
            }
            _ => return result.map_err(Error::transport),
        };

        let delay = server_delay.unwrap_or_else(|| config.delay(attempt));
        let within_budget = start.elapsed().checked_add(delay).is_some_and(|total| {
            total <= config.max_elapsed_time && timeout.is_none_or(|timeout| total < timeout)
        });
        if !within_budget {
            return result.map_err(Error::transport);
        }

        tokio::time::sleep(delay).await;
        attempt += 1;
    }
}
