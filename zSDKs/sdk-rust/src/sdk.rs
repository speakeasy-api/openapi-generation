use crate::errors::Error;
use crate::hooks::{Failure, Hook, HookContext, Hooks, SdkInit};
use crate::retries::RetryConfig;
use std::sync::Arc;

#[allow(dead_code)]
const DEFAULT_SERVER_URL: &str = "http://localhost:35123";
const USER_AGENT: &str = "speakeasy-sdk/rust 0.0.1 internal 0.1.0 openapi";
const SDK_VERSION: &str = "0.0.1";
const GEN_VERSION: &str = "internal";
const OPENAPI_DOC_VERSION: &str = "0.1.0";

#[derive(Clone)]
#[allow(dead_code)]
enum SecuritySource {
    Static(Box<crate::models::shared::Security>),
    Callback(Arc<dyn Fn() -> SecurityFuture + Send + Sync>),
}

type SecurityFuture = std::pin::Pin<
    Box<
        dyn std::future::Future<
                Output = Result<
                    crate::models::shared::Security,
                    Box<dyn std::error::Error + Send + Sync>,
                >,
            > + Send,
    >,
>;

impl std::fmt::Debug for SecuritySource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            SecuritySource::Static(_) => "SecuritySource::Static",
            SecuritySource::Callback(_) => "SecuritySource::Callback",
        })
    }
}

/// Parameters set once on the SDK and sent with every operation that accepts them.
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct Globals {
    /// A long winded, multi-line description
    /// for the query parameter number one.
    pub query_param1: Option<String>,
    /// A deprecated description
    pub deprecated_query_param1: Option<String>,
    pub deprecated_query_param2: Option<String>,
    pub lone_query_param: Option<String>,
}

/// The per-operation settings used to send a request.
#[derive(Debug, Clone)]
pub(crate) struct OperationContext {
    pub(crate) id: &'static str,
    pub(crate) server_url: String,
    pub(crate) retries: Option<RetryConfig>,
    pub(crate) timeout: Option<std::time::Duration>,
    pub(crate) errors: &'static [crate::errors::ErrorMapping],
    pub(crate) uses_user_agent_header: bool,
    pub(crate) skip_global_security: bool,
    pub(crate) security_fields: Option<&'static [&'static str]>,
}

#[derive(Debug)]
pub(crate) struct SdkConfiguration {
    client: reqwest::Client,
    #[allow(dead_code)]
    server_url: Option<String>,
    #[allow(dead_code)]
    security: Option<SecuritySource>,
    globals: Globals,
    hooks: Hooks,
    retry_override: Option<Option<RetryConfig>>,
    timeout: Option<std::time::Duration>,
}

impl SdkConfiguration {
    #[allow(dead_code)]
    fn server_url(&self) -> &str {
        self.server_url.as_deref().unwrap_or(DEFAULT_SERVER_URL)
    }

    #[allow(unused_mut, unused_variables, unused_assignments)]
    async fn apply_security(
        &self,
        mut req: reqwest::RequestBuilder,
        allowed: Option<&[&str]>,
    ) -> Result<reqwest::RequestBuilder, Error> {
        let security = match &self.security {
            Some(SecuritySource::Static(security)) => security.as_ref().clone(),
            Some(SecuritySource::Callback(source)) => source().await.map_err(Error::Security)?,
            None => return Ok(req),
        };
        let security = &security;
        let mut authorized = false;
        if allowed.is_none_or(|allowed| allowed.contains(&"UserPassAuth")) {
            if let Some(security) = &security.user_pass_auth {
                if !authorized {
                    req = req.basic_auth(&security.username, Some(&security.password));
                    authorized = true;
                }
            }
        }
        if allowed.is_none_or(|allowed| allowed.contains(&"Option2")) {
            if let Some(security) = &security.option2 {
                {
                    let value = &security.bearer_auth;
                    if !authorized {
                        req = req.bearer_auth(crate::utils::bearer_token(value));
                        authorized = true;
                    }
                }
                {
                    let value = &security.my_api_key;
                    req = crate::utils::secret_header(req, "api_key", value.as_str());
                }
            }
        }
        if allowed.is_none_or(|allowed| allowed.contains(&"Option3")) {
            if let Some(security) = &security.option3 {
                {
                    let value = &security.oauth2;
                    if !authorized {
                        req = req.bearer_auth(crate::utils::bearer_token(value));
                        authorized = true;
                    }
                }
            }
        }
        if allowed.is_none_or(|allowed| allowed.contains(&"Option5")) {
            if let Some(security) = &security.option5 {
                {
                    let value = &security.mobile_auth;
                    if !authorized {
                        req = req.bearer_auth(crate::utils::bearer_token(value));
                        authorized = true;
                    }
                }
            }
        }
        if allowed.is_none_or(|allowed| allowed.contains(&"Option6")) {
            if let Some(security) = &security.option6 {
                {
                    let value = &security.client_credentials;
                    if !authorized {
                        req = req.bearer_auth(crate::utils::bearer_token(value));
                        authorized = true;
                    }
                }
            }
        }
        if allowed.is_none_or(|allowed| allowed.contains(&"MyApiKey")) {
            if let Some(security) = &security.my_api_key {
                {
                    let value = &security.my_api_key;
                    req = crate::utils::secret_header(req, "api_key", value.as_str());
                }
            }
        }
        Ok(req)
    }

    pub(crate) async fn execute(
        &self,
        op: &OperationContext,
        options: &CallOptions,
        mut req: reqwest::RequestBuilder,
    ) -> Result<reqwest::Response, Error> {
        if !op.skip_global_security {
            req = self.apply_security(req, op.security_fields).await?;
        }

        let mut request = req
            .build()
            .map_err(|err| Error::Validation(err.to_string()))?;
        let user_agent_header = if op.uses_user_agent_header {
            reqwest::header::HeaderName::from_static("x-speakeasy-user-agent")
        } else {
            reqwest::header::USER_AGENT
        };
        request
            .headers_mut()
            .entry(user_agent_header)
            .or_insert(reqwest::header::HeaderValue::from_static(USER_AGENT));
        for (name, value) in &options.headers {
            let name = reqwest::header::HeaderName::from_bytes(name.as_bytes())
                .map_err(|err| Error::Validation(format!("invalid header name {name:?}: {err}")))?;
            let value = reqwest::header::HeaderValue::from_str(value).map_err(|err| {
                Error::Validation(format!("invalid value for header {name}: {err}"))
            })?;
            request.headers_mut().insert(name, value);
        }
        let timeout = options.timeout.or(op.timeout).or(self.timeout);

        let ctx = HookContext {
            operation_id: op.id,
            server_url: op.server_url.clone(),
            sdk_version: SDK_VERSION,
            gen_version: GEN_VERSION,
            openapi_doc_version: OPENAPI_DOC_VERSION,
            globals: self.globals.clone(),
        };
        let retries = match (&options.retries, &self.retry_override) {
            (Some(config), _) | (None, Some(config)) => config.as_ref(),
            (None, None) => op.retries.as_ref(),
        };
        let failure =
            match crate::retries::send(&self.client, request, retries, timeout, &self.hooks, &ctx)
                .await
            {
                Ok(response) if response.status().as_u16() < 400 => {
                    let response = self.hooks.after_success(&ctx, response).await?;
                    return crate::utils::check_status(response, op.errors).await;
                }
                Ok(response) => Failure::Response(response),
                Err(Error::Transport(err)) => Failure::Transport(err),
                Err(err) => return Err(err),
            };
        let response = match self.hooks.after_error(&ctx, failure).await? {
            Failure::Response(response) => response,
            Failure::Transport(err) => return Err(Error::Transport(err)),
        };

        crate::utils::check_status(response, op.errors).await
    }
}

#[derive(Debug, Clone, Default)]
pub(crate) struct CallOptions {
    server_url: Option<String>,
    timeout: Option<std::time::Duration>,
    retries: Option<Option<RetryConfig>>,
    headers: Vec<(String, String)>,
}

pub(crate) type PreparedRequest = Result<(OperationContext, reqwest::RequestBuilder), Error>;
type Prepare = Box<dyn FnOnce(Option<&str>) -> PreparedRequest + Send>;
// A pager also needs the JSON wire body to find its continuation token.
type Read<T> = for<'a> fn(
    reqwest::Response,
    Option<&'a mut serde_json::Value>,
) -> std::pin::Pin<
    Box<dyn std::future::Future<Output = Result<T, Error>> + Send + 'a>,
>;

/// A successful response with its decoded body and HTTP metadata.
#[derive(Debug)]
#[non_exhaustive]
pub struct Response<T> {
    /// The HTTP status returned by the server.
    pub status: reqwest::StatusCode,
    /// The response headers, including repeated values.
    pub headers: reqwest::header::HeaderMap,
    /// The decoded operation result.
    pub body: T,
}

/// An operation that is ready to be sent.
///
/// Await the call directly or use [`send`](Call::send) to send it. Options apply
/// only to this call.
#[must_use = "a call does nothing until it is sent"]
pub struct Call<T, P = ()> {
    config: Arc<SdkConfiguration>,
    prepare: Prepare,
    read: Read<T>,
    #[allow(dead_code)]
    pagination: P,
    options: CallOptions,
}

impl<T, P> std::fmt::Debug for Call<T, P> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Call")
            .field("server_url", &self.options.server_url)
            .field("timeout", &self.options.timeout)
            .field("retries", &self.options.retries)
            .field(
                "headers",
                &self
                    .options
                    .headers
                    .iter()
                    .map(|(name, _)| name)
                    .collect::<Vec<_>>(),
            )
            .finish_non_exhaustive()
    }
}

impl<T, P> Call<T, P> {
    #[allow(dead_code)]
    pub(crate) fn new(
        config: Arc<SdkConfiguration>,
        prepare: Prepare,
        read: Read<T>,
        pagination: P,
    ) -> Self {
        Call {
            config,
            prepare,
            read,
            pagination,
            options: CallOptions::default(),
        }
    }

    /// Sends this call to the given server URL instead of the one the SDK
    /// is configured with.
    pub fn server_url(mut self, server_url: impl Into<String>) -> Self {
        self.options.server_url = Some(server_url.into());
        self
    }

    /// Fails the call when it takes longer than the given duration, counted
    /// from sending the first attempt until the response body has been read.
    /// Retries share this time: no attempt starts after it has run out.
    pub fn timeout(mut self, timeout: std::time::Duration) -> Self {
        self.options.timeout = Some(timeout);
        self
    }

    /// Uses the given retry behaviour for this call.
    pub fn retry_config(mut self, config: RetryConfig) -> Self {
        self.options.retries = Some(Some(config));
        self
    }

    /// Turns off retries for this call.
    pub fn disable_retries(mut self) -> Self {
        self.options.retries = Some(None);
        self
    }

    /// Sets a request header for this call, replacing any value the SDK
    /// would otherwise send for it.
    pub fn header(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.options.headers.push((name.into(), value.into()));
        self
    }

    async fn execute(self) -> Result<(reqwest::Response, Read<T>), Error> {
        let (op, req) = (self.prepare)(self.options.server_url.as_deref())?;
        let response = self.config.execute(&op, &self.options, req).await?;
        Ok((response, self.read))
    }

    /// Sends the request and decodes the response.
    pub async fn send(self) -> Result<T, Error> {
        let (response, read) = self.execute().await?;
        read(response, None).await
    }

    /// Sends the request and returns the HTTP status and headers with the decoded body.
    pub async fn send_with_response(self) -> Result<Response<T>, Error> {
        let (response, read) = self.execute().await?;
        Ok(Response {
            status: response.status(),
            headers: response.headers().clone(),
            body: read(response, None).await?,
        })
    }
}

impl<T: 'static, P: Send + 'static> std::future::IntoFuture for Call<T, P> {
    type Output = Result<T, Error>;
    type IntoFuture = std::pin::Pin<Box<dyn std::future::Future<Output = Self::Output> + Send>>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

/// Where a pagination value is sent in a request.
#[derive(Debug, Clone, Copy)]
pub(crate) struct PageInput {
    pub(crate) name: &'static str,
    pub(crate) body: bool,
}

/// How an operation moves from one page to the next.
#[derive(Debug, Clone, Copy)]
#[allow(dead_code)]
pub(crate) enum PageKind {
    Url {
        next: &'static [&'static str],
    },
    Cursor {
        cursor: PageInput,
        next: &'static [&'static str],
        results: &'static [&'static str],
    },
    Offset {
        offset: Option<PageInput>,
        page: Option<PageInput>,
        limit: Option<PageInput>,
        results: &'static [&'static str],
        num_pages: &'static [&'static str],
    },
}

/// Marks a [`Call`] to an operation whose results are returned in pages.
#[derive(Debug, Clone, Copy)]
pub struct Paginated {
    #[allow(dead_code)]
    pub(crate) kind: PageKind,
}

impl<T: 'static> Call<T, Paginated> {
    /// Fetches pages on demand, starting with the page this call asks for.
    /// The options set on this call apply to every page.
    pub fn pages(self) -> Pager<T> {
        let initial =
            (self.prepare)(self.options.server_url.as_deref()).and_then(|(op, builder)| {
                let request = builder
                    .build()
                    .map_err(|err| Error::Validation(err.to_string()))?;
                Ok(PageState {
                    config: self.config,
                    op,
                    options: self.options,
                    request,
                    next: NextPage::First,
                    kind: self.pagination.kind,
                    read: self.read,
                })
            });
        Pager {
            pending: Some(Box::pin(async move {
                match initial {
                    Ok(state) => state.step().await,
                    Err(err) => (None, Err(err)),
                }
            })),
        }
    }
}

#[derive(Debug)]
enum NextPage {
    First,
    Url { base: reqwest::Url, link: String },
    Inputs(Vec<(PageInput, serde_json::Value)>),
    Done,
}

type PageFuture<T> = std::pin::Pin<
    Box<dyn std::future::Future<Output = (Option<PageState<T>>, Result<T, Error>)> + Send>,
>;

/// Fetches the pages of a paginated operation one at a time.
pub struct Pager<T> {
    pending: Option<PageFuture<T>>,
}

struct PageState<T> {
    config: Arc<SdkConfiguration>,
    op: OperationContext,
    options: CallOptions,
    request: reqwest::Request,
    next: NextPage,
    kind: PageKind,
    read: Read<T>,
}

impl<T> std::fmt::Debug for Pager<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Pager")
            .field("finished", &self.pending.is_none())
            .finish_non_exhaustive()
    }
}

fn page_value<'a>(body: &'a serde_json::Value, path: &[&str]) -> Option<&'a serde_json::Value> {
    if path.is_empty() {
        return None;
    }
    path.iter().try_fold(body, |value, key| value.get(key))
}

fn page_input(request: &reqwest::Request, input: PageInput) -> Option<i64> {
    let value = if input.body {
        let bytes = request.body().and_then(reqwest::Body::as_bytes)?;
        let body: serde_json::Value = serde_json::from_slice(bytes).ok()?;
        body.get(input.name).cloned()?
    } else {
        let (_, value) = request
            .url()
            .query_pairs()
            .find(|(name, _)| name == input.name)?;
        serde_json::Value::String(value.into_owned())
    };

    match value {
        serde_json::Value::Number(number) => number.as_i64(),
        serde_json::Value::String(text) => text.parse().ok(),
        _ => None,
    }
}

fn set_page_input(
    request: &mut reqwest::Request,
    input: PageInput,
    value: &serde_json::Value,
) -> Result<(), Error> {
    if input.body {
        let mut body = match request.body().and_then(reqwest::Body::as_bytes) {
            Some(bytes) => serde_json::from_slice(bytes).map_err(Error::Serialize)?,
            None => serde_json::Value::Object(Default::default()),
        };
        match body.as_object_mut() {
            Some(fields) => {
                fields.insert(input.name.to_string(), value.clone());
            }
            None => {
                return Err(Error::Validation(format!(
                    "the request body must be an object to carry the pagination value {:?}",
                    input.name
                )));
            }
        }
        let bytes = serde_json::to_vec(&body).map_err(Error::Serialize)?;
        request
            .headers_mut()
            .remove(reqwest::header::CONTENT_LENGTH);
        request
            .headers_mut()
            .entry(reqwest::header::CONTENT_TYPE)
            .or_insert(reqwest::header::HeaderValue::from_static(
                "application/json",
            ));
        *request.body_mut() = Some(bytes.into());
        return Ok(());
    }

    let text = match value {
        serde_json::Value::String(text) => text.clone(),
        other => other.to_string(),
    };
    let kept: Vec<(String, String)> = request
        .url()
        .query_pairs()
        .filter(|(name, _)| name != input.name)
        .map(|(name, value)| (name.into_owned(), value.into_owned()))
        .collect();
    request
        .url_mut()
        .query_pairs_mut()
        .clear()
        .extend_pairs(kept)
        .append_pair(input.name, &text);
    Ok(())
}

impl<T: 'static> Pager<T> {
    fn poll_page(
        &mut self,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Option<Result<T, Error>>> {
        let Some(future) = self.pending.as_mut() else {
            return std::task::Poll::Ready(None);
        };
        let (state, result) = std::task::ready!(future.as_mut().poll(cx));
        self.pending = state.map(|state| Box::pin(state.step()) as PageFuture<T>);
        std::task::Poll::Ready(Some(result))
    }

    /// Returns the next page or error, or `None` at the end. A failed fetch
    /// can be retried by requesting the same page again.
    pub async fn next(&mut self) -> Option<Result<T, Error>> {
        std::future::poll_fn(|cx| self.poll_page(cx)).await
    }

    /// Returns the next page with errors in the outer `Result`.
    pub async fn next_page(&mut self) -> Result<Option<T>, Error> {
        self.next().await.transpose()
    }
}

#[cfg(feature = "stream")]
impl<T: 'static> futures_core::Stream for Pager<T> {
    type Item = Result<T, Error>;

    fn poll_next(
        self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Option<Self::Item>> {
        self.get_mut().poll_page(cx)
    }
}

impl<T> PageState<T> {
    async fn step(mut self) -> (Option<Self>, Result<T, Error>) {
        let page = self.fetch().await;
        let next = (!matches!(self.next, NextPage::Done)).then_some(self);
        (next, page)
    }

    fn template(&self) -> Result<reqwest::Request, Error> {
        self.request.try_clone().ok_or_else(|| {
            Error::Validation("a request with a streamed body cannot be paginated".to_string())
        })
    }

    fn after(
        &self,
        sent: &reqwest::Request,
        response_url: reqwest::Url,
        body: &serde_json::Value,
    ) -> NextPage {
        let count = |path: &[&str]| {
            page_value(body, path)
                .and_then(serde_json::Value::as_array)
                .map(|items| items.len() as i64)
        };

        match self.kind {
            PageKind::Url { next } => page_value(body, next)
                .and_then(serde_json::Value::as_str)
                .filter(|url| !url.is_empty())
                .map_or(NextPage::Done, |link| NextPage::Url {
                    base: response_url,
                    link: link.to_owned(),
                }),
            PageKind::Cursor {
                cursor,
                next,
                results,
            } => {
                if count(results) == Some(0) {
                    return NextPage::Done;
                }
                match page_value(body, next) {
                    Some(serde_json::Value::String(text)) if text.is_empty() => NextPage::Done,
                    Some(value @ (serde_json::Value::String(_) | serde_json::Value::Number(_))) => {
                        NextPage::Inputs(vec![(cursor, value.clone())])
                    }
                    _ => NextPage::Done,
                }
            }
            PageKind::Offset {
                offset,
                page,
                limit,
                results,
                num_pages,
            } => {
                let received = count(results);
                let limit = limit.and_then(|input| page_input(sent, input));
                if received == Some(0) {
                    return NextPage::Done;
                }
                if let (Some(received), Some(limit)) = (received, limit) {
                    if received < limit {
                        return NextPage::Done;
                    }
                }

                let mut inputs = Vec::new();
                if let Some(input) = page {
                    let current = page_input(sent, input).unwrap_or(1);
                    let last = page_value(body, num_pages).and_then(serde_json::Value::as_i64);
                    if last.is_some_and(|last| current >= last) {
                        return NextPage::Done;
                    }
                    if last.is_none() && received.is_none() {
                        return NextPage::Done;
                    }
                    inputs.push((input, serde_json::Value::from(current.saturating_add(1))));
                }
                if let Some(input) = offset {
                    let step = match received.or(limit) {
                        Some(step) if step > 0 => step,
                        _ => return NextPage::Done,
                    };
                    let current = page_input(sent, input).unwrap_or(0);
                    inputs.push((input, serde_json::Value::from(current.saturating_add(step))));
                }

                if inputs.is_empty() {
                    NextPage::Done
                } else {
                    NextPage::Inputs(inputs)
                }
            }
        }
    }

    async fn fetch(&mut self) -> Result<T, Error> {
        let request = match &self.next {
            NextPage::Done => unreachable!("finished pagers have no pending fetch"),
            NextPage::First => self.template()?,
            NextPage::Inputs(inputs) => {
                let mut request = self.template()?;
                for (input, value) in inputs {
                    set_page_input(&mut request, *input, value)?;
                }
                request
            }
            NextPage::Url { base, link } => {
                let mut request = self.template()?;
                let next = base.join(link).map_err(|err| {
                    Error::Validation(format!("invalid next page URL {link:?}: {err}"))
                })?;
                if next.origin() != request.url().origin() {
                    return Err(Error::Validation(format!(
                        "the next page URL {link:?} points at a different server than the first page"
                    )));
                }
                *request.url_mut() = next;
                request
            }
        };
        let sent = request.try_clone().ok_or_else(|| {
            Error::Validation("a request with a streamed body cannot be paginated".to_string())
        })?;

        let req = reqwest::RequestBuilder::from_parts(self.config.client.clone(), request);
        let res = self.config.execute(&self.op, &self.options, req).await?;
        let response_url = res.url().clone();
        let mut body = serde_json::Value::Null;
        let page = (self.read)(res, Some(&mut body)).await?;
        self.next = self.after(&sent, response_url, &body);

        Ok(page)
    }
}

/// SDK Review: A test document for reviewing the SDK.
///
/// This document will show case as many of our features as possible in as little operations/models as possible.
/// This will then generate a SDK that we can more easily review than the test SDKs based on uber.yaml spec.
#[derive(Debug, Clone)]
pub struct Sdk {
    #[allow(dead_code)]
    config: Arc<SdkConfiguration>,
}

/// Configures and creates a [`Sdk`].
#[derive(Default)]
pub struct SdkBuilder {
    client: Option<reqwest::Client>,
    server_url: Option<String>,
    security: Option<SecuritySource>,
    globals: Globals,
    hooks: Vec<Box<dyn Hook>>,
    retry_override: Option<Option<RetryConfig>>,
    timeout: Option<std::time::Duration>,
}

impl std::fmt::Debug for SdkBuilder {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SdkBuilder")
            .field("server_url", &self.server_url)
            .field("timeout", &self.timeout)
            .finish_non_exhaustive()
    }
}

impl SdkBuilder {
    /// Uses the given HTTP client instead of a default one.
    pub fn client(mut self, client: reqwest::Client) -> Self {
        self.client = Some(client);
        self
    }

    /// Overrides the server URL used for every request.
    pub fn server_url(mut self, server_url: impl Into<String>) -> Self {
        self.server_url = Some(server_url.into());
        self
    }

    /// Sets the credentials sent with every request.
    pub fn security(mut self, security: crate::models::shared::Security) -> Self {
        self.security = Some(SecuritySource::Static(Box::new(security)));
        self
    }

    /// Sets an asynchronous callback that supplies the credentials for each
    /// request, for example to refresh an expiring token. An error it returns
    /// stops the operation and surfaces as [`Error::Security`].
    pub fn security_source<F, Fut>(mut self, source: F) -> Self
    where
        F: Fn() -> Fut + Send + Sync + 'static,
        Fut: std::future::Future<
                Output = Result<
                    crate::models::shared::Security,
                    Box<dyn std::error::Error + Send + Sync>,
                >,
            > + Send
            + 'static,
    {
        self.security = Some(SecuritySource::Callback(Arc::new(move || {
            Box::pin(source()) as SecurityFuture
        })));
        self
    }

    /// A long winded, multi-line description
    /// for the query parameter number one.
    pub fn query_param1(mut self, query_param1: impl Into<String>) -> Self {
        self.globals.query_param1 = Some(query_param1.into());
        self
    }

    /// A deprecated description
    pub fn deprecated_query_param1(mut self, deprecated_query_param1: impl Into<String>) -> Self {
        self.globals.deprecated_query_param1 = Some(deprecated_query_param1.into());
        self
    }

    pub fn deprecated_query_param2(mut self, deprecated_query_param2: impl Into<String>) -> Self {
        self.globals.deprecated_query_param2 = Some(deprecated_query_param2.into());
        self
    }

    pub fn lone_query_param(mut self, lone_query_param: impl Into<String>) -> Self {
        self.globals.lone_query_param = Some(lone_query_param.into());
        self
    }

    /// Registers a hook that runs for every operation.
    /// It runs after the hooks in `hooks::registration`.
    pub fn hook(mut self, hook: impl Hook + 'static) -> Self {
        self.hooks.push(Box::new(hook));
        self
    }

    /// Uses the given retry behaviour for every operation, replacing the
    /// behaviour each operation defines.
    pub fn retry_config(mut self, config: RetryConfig) -> Self {
        self.retry_override = Some(Some(config));
        self
    }

    /// Turns off retries for every operation.
    pub fn disable_retries(mut self) -> Self {
        self.retry_override = Some(None);
        self
    }

    /// Fails a call that takes longer than the given duration, for every
    /// operation that does not set its own timeout. The time is counted from
    /// sending the first attempt until the response body has been read, and
    /// retries share it.
    pub fn timeout(mut self, timeout: std::time::Duration) -> Self {
        self.timeout = Some(timeout);
        self
    }

    /// Creates the SDK, or fails when the server URL is not a valid URL.
    pub fn build(self) -> Result<Sdk, Error> {
        let mut hooks = Hooks::default();
        crate::hooks::registration::init_hooks(&mut hooks);
        for hook in self.hooks {
            hooks.register_boxed(hook);
        }

        let init = hooks.sdk_init(SdkInit {
            server_url: self.server_url,
            client: self.client.unwrap_or_default(),
            sdk_version: SDK_VERSION,
            gen_version: GEN_VERSION,
            openapi_doc_version: OPENAPI_DOC_VERSION,
        });
        #[allow(unused_mut)]
        let mut globals = self.globals;
        if globals.query_param1.is_none() {
            if let Ok(value) = std::env::var("SPEAKEASY_QUERY_PARAM1") {
                globals.query_param1 = Some(value);
            }
        }
        if globals.deprecated_query_param1.is_none() {
            if let Ok(value) = std::env::var("SPEAKEASY_DEPRECATED_QUERY_PARAM1") {
                globals.deprecated_query_param1 = Some(value);
            }
        }
        if globals.deprecated_query_param2.is_none() {
            if let Ok(value) = std::env::var("SPEAKEASY_DEPRECATED_QUERY_PARAM2") {
                globals.deprecated_query_param2 = Some(value);
            }
        }
        if globals.lone_query_param.is_none() {
            if let Ok(value) = std::env::var("SPEAKEASY_LONE_QUERY_PARAM") {
                globals.lone_query_param = Some(value);
            }
        }

        if let Some(server_url) = &init.server_url {
            reqwest::Url::parse(server_url).map_err(|err| {
                Error::Validation(format!("invalid server URL {server_url:?}: {err}"))
            })?;
        }

        Ok(Sdk {
            config: Arc::new(SdkConfiguration {
                client: init.client,
                server_url: init.server_url,
                security: self.security,
                globals,
                hooks,
                retry_override: self.retry_override,
                timeout: self.timeout,
            }),
        })
    }
}

impl Sdk {
    /// Starts configuring a client.
    pub fn builder() -> SdkBuilder {
        SdkBuilder::default()
    }

    /// The first tag.
    #[cfg(feature = "tag1")]
    pub fn tag1(&self) -> Tag1 {
        Tag1 {
            config: self.config.clone(),
        }
    }

    /// A subSDK in which all operations are deprecated.
    #[cfg(feature = "obsolete")]
    pub fn obsolete(&self) -> Obsolete {
        Obsolete {
            config: self.config.clone(),
        }
    }

    /// The `testGroup.tag2` operations.
    #[cfg(feature = "test-group-tag2")]
    pub fn test_group_tag2(&self) -> TestGroupTag2 {
        TestGroupTag2 {
            config: self.config.clone(),
        }
    }

    /// The `testGroup.tag3` operations.
    #[cfg(feature = "test-group-tag3")]
    pub fn test_group_tag3(&self) -> TestGroupTag3 {
        TestGroupTag3 {
            config: self.config.clone(),
        }
    }

    /// The `Group` operations.
    #[cfg(feature = "group")]
    pub fn group(&self) -> Group {
        Group {
            config: self.config.clone(),
        }
    }

    /// The `Group.SubGroup` operations.
    #[cfg(feature = "group-sub-group")]
    pub fn group_sub_group(&self) -> GroupSubGroup {
        GroupSubGroup {
            config: self.config.clone(),
        }
    }

    /// The `Group.SubGroup.empty.Tail` operations.
    #[cfg(feature = "group-sub-group-empty-tail")]
    pub fn group_sub_group_empty_tail(&self) -> GroupSubGroupEmptyTail {
        GroupSubGroupEmptyTail {
            config: self.config.clone(),
        }
    }

    /// The `namespaceTests.conflicts` operations.
    #[cfg(feature = "namespace-tests-conflicts")]
    pub fn namespace_tests_conflicts(&self) -> NamespaceTestsConflicts {
        NamespaceTestsConflicts {
            config: self.config.clone(),
        }
    }

    /// The `namespaceTests.singleFoo` operations.
    #[cfg(feature = "namespace-tests-single-foo")]
    pub fn namespace_tests_single_foo(&self) -> NamespaceTestsSingleFoo {
        NamespaceTestsSingleFoo {
            config: self.config.clone(),
        }
    }

    /// The `namespaceTests.singleBar` operations.
    #[cfg(feature = "namespace-tests-single-bar")]
    pub fn namespace_tests_single_bar(&self) -> NamespaceTestsSingleBar {
        NamespaceTestsSingleBar {
            config: self.config.clone(),
        }
    }

    /// The `namespaceTests.types` operations.
    #[cfg(feature = "namespace-tests-types")]
    pub fn namespace_tests_types(&self) -> NamespaceTestsTypes {
        NamespaceTestsTypes {
            config: self.config.clone(),
        }
    }

    #[allow(unused_variables, unused_mut, unused_assignments)]
    fn operation_with_leading_and_trailing_underscores_request(
        &self,
        server_url: Option<&str>,
        request: crate::models::operations::OperationWithLeadingAndTrailingUnderscoresRequest,
    ) -> PreparedRequest {
        let base_url = server_url.unwrap_or(self.config.server_url());
        let path = "/test_operation_id_with_underscores";
        let url = format!("{}{}", base_url.trim_end_matches('/'), path);
        #[allow(unused_mut)]
        let mut req = self.config.client.request(reqwest::Method::GET, url);
        let mut query: Vec<(String, String)> = Vec::new();
        crate::utils::push_query(&mut query, "queryParam1", &request.qp1, true)?;
        req = req.query(&query);
        const ERRORS: &[crate::errors::ErrorMapping] = &[];
        let op = OperationContext {
            id: "_operation_with_leading_and_trailing_underscores_",
            server_url: base_url.to_string(),
            retries: None,
            timeout: None,
            errors: ERRORS,
            uses_user_agent_header: false,
            skip_global_security: false,
            security_fields: None,
        };
        Ok((op, req))
    }

    pub fn operation_with_leading_and_trailing_underscores_(
        &self,
        request: crate::models::operations::OperationWithLeadingAndTrailingUnderscoresRequest,
    ) -> Call<()> {
        let this = std::clone::Clone::clone(self);
        Call::new(
            self.config.clone(),
            Box::new(move |server_url: Option<&str>| {
                this.operation_with_leading_and_trailing_underscores_request(server_url, request)
            }),
            |res, _| Box::pin(crate::utils::read_empty(res)),
            (),
        )
    }

    #[allow(unused_variables, unused_mut, unused_assignments)]
    fn post_file_request(
        &self,
        server_url: Option<&str>,
        request: crate::models::operations::PostFileRequest,
    ) -> PreparedRequest {
        let base_url = server_url.unwrap_or(self.config.server_url());
        let path = "/file";
        let url = format!("{}{}", base_url.trim_end_matches('/'), path);
        #[allow(unused_mut)]
        let mut req = self.config.client.request(reqwest::Method::POST, url);
        {
            let body = &request;
            let mut form = crate::utils::Multipart::new();
            for file in std::iter::once(&body.upload) {
                form.file("upload", &file.file_name, &file.content);
            }
            req = req
                .header("Content-Type", form.content_type())
                .body(form.finish());
        }
        req = req.header("Accept", "application/octet-stream");
        const ERRORS: &[crate::errors::ErrorMapping] = &[
            (&["415", "4XX"], crate::errors::decode_error),
            (&["5XX"], crate::errors::decode_error),
        ];
        let op = OperationContext {
            id: "postFile",
            server_url: base_url.to_string(),
            retries: None,
            timeout: None,
            errors: ERRORS,
            uses_user_agent_header: false,
            skip_global_security: false,
            security_fields: None,
        };
        Ok((op, req))
    }

    /// Post File
    ///
    /// This is a test endpoint.
    /// It has a description.
    pub fn post_file(
        &self,
        request: crate::models::operations::PostFileRequest,
    ) -> Call<crate::types::Binary> {
        let this = std::clone::Clone::clone(self);
        Call::new(
            self.config.clone(),
            Box::new(move |server_url: Option<&str>| this.post_file_request(server_url, request)),
            |res, _| Box::pin(crate::utils::read_bytes(res)),
            (),
        )
    }

    #[allow(unused_variables, unused_mut, unused_assignments)]
    fn get_polymorphism_request(&self, server_url: Option<&str>) -> PreparedRequest {
        let base_url = server_url.unwrap_or(self.config.server_url());
        let path = "/polymorphism";
        let url = format!("{}{}", base_url.trim_end_matches('/'), path);
        #[allow(unused_mut)]
        let mut req = self.config.client.request(reqwest::Method::GET, url);
        req = req.header("Accept", "application/json");
        const ERRORS: &[crate::errors::ErrorMapping] = &[];
        let op = OperationContext {
            id: "getPolymorphism",
            server_url: base_url.to_string(),
            retries: None,
            timeout: None,
            errors: ERRORS,
            uses_user_agent_header: false,
            skip_global_security: false,
            security_fields: None,
        };
        Ok((op, req))
    }

    pub fn get_polymorphism(&self) -> Call<crate::models::operations::GetPolymorphismResponseBody> {
        let this = std::clone::Clone::clone(self);
        Call::new(
            self.config.clone(),
            Box::new(move |server_url: Option<&str>| this.get_polymorphism_request(server_url)),
            |res, page| Box::pin(crate::utils::read_json(res, page)),
            (),
        )
    }

    #[allow(unused_variables, unused_mut, unused_assignments)]
    fn get_union_errors_request(
        &self,
        server_url: Option<&str>,
        request: crate::models::operations::GetUnionErrorsRequest,
    ) -> PreparedRequest {
        let base_url = server_url.unwrap_or(self.config.server_url());
        let path = "/unionErrors";
        let url = format!("{}{}", base_url.trim_end_matches('/'), path);
        #[allow(unused_mut)]
        let mut req = self.config.client.request(reqwest::Method::GET, url);
        let mut query: Vec<(String, String)> = Vec::new();
        crate::utils::push_query(&mut query, "page", &request.page, true)?;
        req = req.query(&query);
        req = req.header("Accept", "application/json");
        const ERRORS: &[crate::errors::ErrorMapping] = &[
            (&["404"], crate::errors::decode_error),
            (
                &["500"],
                crate::errors::decode_get_union_errors_internal_server_error_response_body,
            ),
            (
                &["4XX"],
                crate::errors::decode_get_union_errors_client_error_response_body,
            ),
        ];
        let op = OperationContext {
            id: "getUnionErrors",
            server_url: base_url.to_string(),
            retries: None,
            timeout: None,
            errors: ERRORS,
            uses_user_agent_header: false,
            skip_global_security: false,
            security_fields: None,
        };
        Ok((op, req))
    }

    pub fn get_union_errors(
        &self,
        request: crate::models::operations::GetUnionErrorsRequest,
    ) -> Call<crate::models::operations::GetUnionErrorsResponseBody, Paginated> {
        let this = std::clone::Clone::clone(self);
        Call::new(
            self.config.clone(),
            Box::new(move |server_url: Option<&str>| {
                this.get_union_errors_request(server_url, request)
            }),
            |res, page| Box::pin(crate::utils::read_json(res, page)),
            Paginated {
                kind: PageKind::Offset {
                    offset: None,
                    page: Some(PageInput {
                        name: "page",
                        body: false,
                    }),
                    limit: None,
                    results: &["pages"],
                    num_pages: &[],
                },
            },
        )
    }

    #[allow(unused_variables, unused_mut, unused_assignments)]
    fn get_request_body_flattened_away_request(
        &self,
        server_url: Option<&str>,
        request: crate::models::operations::GetRequestBodyFlattenedAwayRequest,
    ) -> PreparedRequest {
        let base_url = server_url.unwrap_or(self.config.server_url());
        let path = "/requestBodyFlattenedAway";
        let url = format!("{}{}", base_url.trim_end_matches('/'), path);
        #[allow(unused_mut)]
        let mut req = self.config.client.request(reqwest::Method::GET, url);
        let mut query: Vec<(String, String)> = Vec::new();
        crate::utils::push_query(
            &mut query,
            "loneQueryParam",
            &self.config.globals.lone_query_param,
            true,
        )?;
        req = req.query(&query);
        const ERRORS: &[crate::errors::ErrorMapping] = &[];
        let op = OperationContext {
            id: "getRequestBodyFlattenedAway",
            server_url: base_url.to_string(),
            retries: None,
            timeout: None,
            errors: ERRORS,
            uses_user_agent_header: false,
            skip_global_security: false,
            security_fields: None,
        };
        Ok((op, req))
    }

    pub fn get_request_body_flattened_away(
        &self,
        request: crate::models::operations::GetRequestBodyFlattenedAwayRequest,
    ) -> Call<()> {
        let this = std::clone::Clone::clone(self);
        Call::new(
            self.config.clone(),
            Box::new(move |server_url: Option<&str>| {
                this.get_request_body_flattened_away_request(server_url, request)
            }),
            |res, _| Box::pin(crate::utils::read_empty(res)),
            (),
        )
    }

    #[allow(unused_variables, unused_mut, unused_assignments)]
    fn get_fully_flattened_request_request(
        &self,
        server_url: Option<&str>,
        request: crate::models::operations::GetFullyFlattenedRequestRequest,
    ) -> PreparedRequest {
        let base_url = server_url.unwrap_or(self.config.server_url());
        let path = "/fullyFlattenedRequest";
        let url = format!("{}{}", base_url.trim_end_matches('/'), path);
        #[allow(unused_mut)]
        let mut req = self.config.client.request(reqwest::Method::POST, url);
        let mut query: Vec<(String, String)> = Vec::new();
        crate::utils::push_query(&mut query, "lang", &request.lang, true)?;
        crate::utils::push_query(&mut query, "max_length", &request.max_length, true)?;
        req = req.query(&query);
        {
            let body = &request.request_body;
            req = req.json(body);
        }
        const ERRORS: &[crate::errors::ErrorMapping] = &[];
        let op = OperationContext {
            id: "getFullyFlattenedRequest",
            server_url: base_url.to_string(),
            retries: None,
            timeout: None,
            errors: ERRORS,
            uses_user_agent_header: false,
            skip_global_security: false,
            security_fields: Some(&["Option6", "MyApiKey"]),
        };
        Ok((op, req))
    }

    pub fn get_fully_flattened_request(
        &self,
        request: crate::models::operations::GetFullyFlattenedRequestRequest,
    ) -> Call<()> {
        let this = std::clone::Clone::clone(self);
        Call::new(
            self.config.clone(),
            Box::new(move |server_url: Option<&str>| {
                this.get_fully_flattened_request_request(server_url, request)
            }),
            |res, _| Box::pin(crate::utils::read_empty(res)),
            (),
        )
    }

    #[allow(unused_variables, unused_mut, unused_assignments)]
    fn create_with_union_request(
        &self,
        server_url: Option<&str>,
        request: crate::models::operations::CreateWithUnionRequest,
    ) -> PreparedRequest {
        let base_url = server_url.unwrap_or(self.config.server_url());
        let path = "/unionRequestBody";
        let url = format!("{}{}", base_url.trim_end_matches('/'), path);
        #[allow(unused_mut)]
        let mut req = self.config.client.request(reqwest::Method::POST, url);
        let mut query: Vec<(String, String)> = Vec::new();
        crate::utils::push_query(&mut query, "dryRun", &request.dry_run, true)?;
        req = req.query(&query);
        {
            let body = &request.shape_request;
            req = req.json(body);
        }
        req = req.header("Accept", "application/json");
        const ERRORS: &[crate::errors::ErrorMapping] = &[];
        let op = OperationContext {
            id: "createWithUnion",
            server_url: base_url.to_string(),
            retries: None,
            timeout: None,
            errors: ERRORS,
            uses_user_agent_header: false,
            skip_global_security: false,
            security_fields: None,
        };
        Ok((op, req))
    }

    /// Create with discriminated union request body
    ///
    /// Test CLI generation for discriminated unions with dot-notation flags
    pub fn create_with_union(
        &self,
        request: crate::models::operations::CreateWithUnionRequest,
    ) -> Call<crate::models::operations::CreateWithUnionResponseBody> {
        let this = std::clone::Clone::clone(self);
        Call::new(
            self.config.clone(),
            Box::new(move |server_url: Option<&str>| {
                this.create_with_union_request(server_url, request)
            }),
            |res, page| Box::pin(crate::utils::read_json(res, page)),
            (),
        )
    }

    #[allow(unused_variables, unused_mut, unused_assignments)]
    fn test_endpoint_request(
        &self,
        server_url: Option<&str>,
        request: crate::models::operations::TestEndpointRequest,
    ) -> PreparedRequest {
        let base_url = server_url.unwrap_or(self.config.server_url());
        let mut path = String::from("/test/endpoint/{testName}");
        path = path.replace(
            "{testName}",
            &crate::utils::path_value("testName", &request.test_name, false)?,
        );
        let url = format!("{}{}", base_url.trim_end_matches('/'), path);
        #[allow(unused_mut)]
        let mut req = self.config.client.request(reqwest::Method::POST, url);
        {
            let body = &request.request_body;
            req = req.json(body);
        }
        const ERRORS: &[crate::errors::ErrorMapping] = &[];
        let op = OperationContext {
            id: "testEndpoint",
            server_url: base_url.to_string(),
            retries: None,
            timeout: None,
            errors: ERRORS,
            uses_user_agent_header: false,
            skip_global_security: false,
            security_fields: None,
        };
        Ok((op, req))
    }

    pub fn test_endpoint(
        &self,
        request: crate::models::operations::TestEndpointRequest,
    ) -> Call<()> {
        let this = std::clone::Clone::clone(self);
        Call::new(
            self.config.clone(),
            Box::new(move |server_url: Option<&str>| {
                this.test_endpoint_request(server_url, request)
            }),
            |res, _| Box::pin(crate::utils::read_empty(res)),
            (),
        )
    }

    #[allow(unused_variables, unused_mut, unused_assignments)]
    fn create_user_request(
        &self,
        server_url: Option<&str>,
        request: crate::models::shared::BaseUser,
    ) -> PreparedRequest {
        let base_url = server_url.unwrap_or(self.config.server_url());
        let path = "/user";
        let url = format!("{}{}", base_url.trim_end_matches('/'), path);
        #[allow(unused_mut)]
        let mut req = self.config.client.request(reqwest::Method::PUT, url);
        {
            let body = &request;
            req = req.json(body);
        }
        req = req.header("Accept", "application/json");
        const ERRORS: &[crate::errors::ErrorMapping] = &[];
        let op = OperationContext {
            id: "createUser",
            server_url: base_url.to_string(),
            retries: None,
            timeout: None,
            errors: ERRORS,
            uses_user_agent_header: false,
            skip_global_security: false,
            security_fields: None,
        };
        Ok((op, req))
    }

    /// Create User
    ///
    /// Creates a new user in the system. Multiple named examples demonstrate
    /// different pairing scenarios for documentation generation.
    pub fn create_user(
        &self,
        request: crate::models::shared::BaseUser,
    ) -> Call<crate::models::shared::User> {
        let this = std::clone::Clone::clone(self);
        Call::new(
            self.config.clone(),
            Box::new(move |server_url: Option<&str>| this.create_user_request(server_url, request)),
            |res, page| Box::pin(crate::utils::read_json(res, page)),
            (),
        )
    }

    #[allow(unused_variables, unused_mut, unused_assignments)]
    fn get_user_request(
        &self,
        server_url: Option<&str>,
        request: crate::models::operations::GetUserRequest,
    ) -> PreparedRequest {
        let base_url = server_url.unwrap_or(self.config.server_url());
        let mut path = String::from("/user/{id}");
        path = path.replace("{id}", &crate::utils::path_value("id", &request.id, false)?);
        let url = format!("{}{}", base_url.trim_end_matches('/'), path);
        #[allow(unused_mut)]
        let mut req = self.config.client.request(reqwest::Method::GET, url);
        req = req.header("Accept", "application/json");
        const ERRORS: &[crate::errors::ErrorMapping] = &[];
        let op = OperationContext {
            id: "getUser",
            server_url: base_url.to_string(),
            retries: None,
            timeout: None,
            errors: ERRORS,
            uses_user_agent_header: false,
            skip_global_security: false,
            security_fields: None,
        };
        Ok((op, req))
    }

    /// Get User
    pub fn get_user(
        &self,
        request: crate::models::operations::GetUserRequest,
    ) -> Call<crate::models::shared::User> {
        let this = std::clone::Clone::clone(self);
        Call::new(
            self.config.clone(),
            Box::new(move |server_url: Option<&str>| this.get_user_request(server_url, request)),
            |res, page| Box::pin(crate::utils::read_json(res, page)),
            (),
        )
    }

    #[allow(unused_variables, unused_mut, unused_assignments)]
    fn update_user_request(
        &self,
        server_url: Option<&str>,
        request: crate::models::operations::UpdateUserRequest,
    ) -> PreparedRequest {
        let base_url = server_url.unwrap_or(self.config.server_url());
        let mut path = String::from("/user/{id}");
        path = path.replace("{id}", &crate::utils::path_value("id", &request.id, false)?);
        let url = format!("{}{}", base_url.trim_end_matches('/'), path);
        #[allow(unused_mut)]
        let mut req = self.config.client.request(reqwest::Method::POST, url);
        {
            let body = &request.user;
            req = req.json(body);
        }
        req = req.header("Accept", "application/json");
        const ERRORS: &[crate::errors::ErrorMapping] = &[];
        let op = OperationContext {
            id: "updateUser",
            server_url: base_url.to_string(),
            retries: None,
            timeout: None,
            errors: ERRORS,
            uses_user_agent_header: false,
            skip_global_security: false,
            security_fields: None,
        };
        Ok((op, req))
    }

    /// Update User
    pub fn update_user(
        &self,
        request: crate::models::operations::UpdateUserRequest,
    ) -> Call<crate::models::shared::User> {
        let this = std::clone::Clone::clone(self);
        Call::new(
            self.config.clone(),
            Box::new(move |server_url: Option<&str>| this.update_user_request(server_url, request)),
            |res, page| Box::pin(crate::utils::read_json(res, page)),
            (),
        )
    }

    #[allow(unused_variables, unused_mut, unused_assignments)]
    fn delete_user_request(
        &self,
        server_url: Option<&str>,
        request: crate::models::operations::DeleteUserRequest,
    ) -> PreparedRequest {
        let base_url = server_url.unwrap_or(self.config.server_url());
        let mut path = String::from("/user/{id}");
        path = path.replace("{id}", &crate::utils::path_value("id", &request.id, false)?);
        let url = format!("{}{}", base_url.trim_end_matches('/'), path);
        #[allow(unused_mut)]
        let mut req = self.config.client.request(reqwest::Method::DELETE, url);
        const ERRORS: &[crate::errors::ErrorMapping] = &[];
        let op = OperationContext {
            id: "deleteUser",
            server_url: base_url.to_string(),
            retries: None,
            timeout: None,
            errors: ERRORS,
            uses_user_agent_header: false,
            skip_global_security: false,
            security_fields: None,
        };
        Ok((op, req))
    }

    /// Delete User
    pub fn delete_user(&self, request: crate::models::operations::DeleteUserRequest) -> Call<()> {
        let this = std::clone::Clone::clone(self);
        Call::new(
            self.config.clone(),
            Box::new(move |server_url: Option<&str>| this.delete_user_request(server_url, request)),
            |res, _| Box::pin(crate::utils::read_empty(res)),
            (),
        )
    }

    #[allow(unused_variables, unused_mut, unused_assignments)]
    fn login_request(&self, server_url: Option<&str>) -> PreparedRequest {
        let base_url = server_url.unwrap_or(self.config.server_url());
        let path = "/auth/login";
        let url = format!("{}{}", base_url.trim_end_matches('/'), path);
        #[allow(unused_mut)]
        let mut req = self.config.client.request(reqwest::Method::GET, url);
        req = req.header("Accept", "application/json");
        const ERRORS: &[crate::errors::ErrorMapping] = &[];
        let op = OperationContext {
            id: "login",
            server_url: base_url.to_string(),
            retries: None,
            timeout: None,
            errors: ERRORS,
            uses_user_agent_header: false,
            skip_global_security: false,
            security_fields: None,
        };
        Ok((op, req))
    }

    /// Login
    pub fn login(&self) -> Call<crate::models::operations::LoginResponseBody> {
        let this = std::clone::Clone::clone(self);
        Call::new(
            self.config.clone(),
            Box::new(move |server_url: Option<&str>| this.login_request(server_url)),
            |res, page| Box::pin(crate::utils::read_json(res, page)),
            (),
        )
    }

    #[allow(unused_variables, unused_mut, unused_assignments)]
    fn validate_request(&self, server_url: Option<&str>) -> PreparedRequest {
        let base_url = server_url.unwrap_or(self.config.server_url());
        let path = "/auth/validate";
        let url = format!("{}{}", base_url.trim_end_matches('/'), path);
        #[allow(unused_mut)]
        let mut req = self.config.client.request(reqwest::Method::GET, url);
        req = req.header("Accept", "application/json");
        const ERRORS: &[crate::errors::ErrorMapping] = &[];
        let op = OperationContext {
            id: "validate",
            server_url: base_url.to_string(),
            retries: None,
            timeout: None,
            errors: ERRORS,
            uses_user_agent_header: false,
            skip_global_security: false,
            security_fields: None,
        };
        Ok((op, req))
    }

    /// Validate
    pub fn validate(&self) -> Call<crate::models::operations::ValidateResponseBody> {
        let this = std::clone::Clone::clone(self);
        Call::new(
            self.config.clone(),
            Box::new(move |server_url: Option<&str>| this.validate_request(server_url)),
            |res, page| Box::pin(crate::utils::read_json(res, page)),
            (),
        )
    }

    #[allow(unused_variables, unused_mut, unused_assignments)]
    fn chat_request(
        &self,
        server_url: Option<&str>,
        request: crate::models::operations::ChatRequest,
    ) -> PreparedRequest {
        let base_url = server_url.unwrap_or(self.config.server_url());
        let path = "/chat";
        let url = format!("{}{}", base_url.trim_end_matches('/'), path);
        #[allow(unused_mut)]
        let mut req = self.config.client.request(reqwest::Method::POST, url);
        {
            let body = &request;
            req = req.json(body);
        }
        req = req.header("Accept", "application/json, text/event-stream");
        const ERRORS: &[crate::errors::ErrorMapping] = &[];
        let op = OperationContext {
            id: "chat",
            server_url: base_url.to_string(),
            retries: None,
            timeout: None,
            errors: ERRORS,
            uses_user_agent_header: false,
            skip_global_security: false,
            security_fields: None,
        };
        Ok((op, req))
    }

    pub fn chat(
        &self,
        request: crate::models::operations::ChatRequest,
    ) -> Call<crate::models::operations::ChatResponse> {
        let this = std::clone::Clone::clone(self);
        Call::new(
            self.config.clone(),
            Box::new(move |server_url: Option<&str>| this.chat_request(server_url, request)),
            |res, page| {
                Box::pin(async move {
                    match res.status().as_u16() {
                        200 => {
                            if crate::utils::matches_media_type(&res, "application/json") {
                                crate::utils::read_json(res, page).await.map(crate::models::operations::ChatResponse::Status200ApplicationJson)
                            } else if crate::utils::matches_media_type(&res, "text/event-stream") {
                                crate::stream::read_events(res, Some("[DONE]")).await.map(crate::models::operations::ChatResponse::Status200TextEventStream)
                            } else {
                                Err(crate::utils::unexpected_response(&res))
                            }
                        }
                        _ => Err(crate::utils::unexpected_response(&res)),
                    }
                })
            },
            (),
        )
    }

    #[allow(unused_variables, unused_mut, unused_assignments)]
    fn get_binary_default_response_request(&self, server_url: Option<&str>) -> PreparedRequest {
        let base_url = server_url.unwrap_or(self.config.server_url());
        let path = "/binaryDefaultResponse";
        let url = format!("{}{}", base_url.trim_end_matches('/'), path);
        #[allow(unused_mut)]
        let mut req = self.config.client.request(reqwest::Method::GET, url);
        req = req.header("Accept", "application/octet-stream");
        const ERRORS: &[crate::errors::ErrorMapping] = &[];
        let op = OperationContext {
            id: "getBinaryDefaultResponse",
            server_url: base_url.to_string(),
            retries: None,
            timeout: None,
            errors: ERRORS,
            uses_user_agent_header: false,
            skip_global_security: false,
            security_fields: None,
        };
        Ok((op, req))
    }

    pub fn get_binary_default_response(&self) -> Call<Option<crate::types::Binary>> {
        let this = std::clone::Clone::clone(self);
        Call::new(
            self.config.clone(),
            Box::new(move |server_url: Option<&str>| {
                this.get_binary_default_response_request(server_url)
            }),
            |res, _| {
                Box::pin(async move {
                    match res.status().as_u16() {
                        200 => Ok(None),
                        _ => crate::utils::read_bytes(res).await.map(Some),
                    }
                })
            },
            (),
        )
    }

    #[allow(unused_variables, unused_mut, unused_assignments)]
    fn test_enum_formats_request(
        &self,
        server_url: Option<&str>,
        request: crate::models::operations::TestEnumFormatsRequest,
    ) -> PreparedRequest {
        let base_url = server_url.unwrap_or(self.config.server_url());
        let path = "/enumFormats";
        let url = format!("{}{}", base_url.trim_end_matches('/'), path);
        #[allow(unused_mut)]
        let mut req = self.config.client.request(reqwest::Method::POST, url);
        {
            let body = &request;
            req = req.json(body);
        }
        req = req.header("Accept", "application/json");
        const ERRORS: &[crate::errors::ErrorMapping] = &[];
        let op = OperationContext {
            id: "testEnumFormats",
            server_url: base_url.to_string(),
            retries: None,
            timeout: None,
            errors: ERRORS,
            uses_user_agent_header: false,
            skip_global_security: false,
            security_fields: None,
        };
        Ok((op, req))
    }

    /// Test x-speakeasy-enums in different formats
    ///
    /// This endpoint tests the x-speakeasy-enums extension in both array and map formats,
    /// including partial map coverage and both string and integer enum types.
    pub fn test_enum_formats(
        &self,
        request: crate::models::operations::TestEnumFormatsRequest,
    ) -> Call<crate::models::operations::TestEnumFormatsResponseBody> {
        let this = std::clone::Clone::clone(self);
        Call::new(
            self.config.clone(),
            Box::new(move |server_url: Option<&str>| {
                this.test_enum_formats_request(server_url, request)
            }),
            |res, page| Box::pin(crate::utils::read_json(res, page)),
            (),
        )
    }

    #[allow(unused_variables, unused_mut, unused_assignments)]
    fn binary_and_string_upload_request(
        &self,
        server_url: Option<&str>,
        request: crate::models::operations::BinaryAndStringUploadRequest,
    ) -> PreparedRequest {
        let base_url = server_url.unwrap_or(self.config.server_url());
        let path = "/binaryAndStringUpload";
        let url = format!("{}{}", base_url.trim_end_matches('/'), path);
        #[allow(unused_mut)]
        let mut req = self.config.client.request(reqwest::Method::POST, url);
        {
            let body = &request;
            req = req.json(body);
        }
        const ERRORS: &[crate::errors::ErrorMapping] = &[];
        let op = OperationContext {
            id: "binaryAndStringUpload",
            server_url: base_url.to_string(),
            retries: None,
            timeout: None,
            errors: ERRORS,
            uses_user_agent_header: false,
            skip_global_security: false,
            security_fields: None,
        };
        Ok((op, req))
    }

    pub fn binary_and_string_upload(
        &self,
        request: crate::models::operations::BinaryAndStringUploadRequest,
    ) -> Call<()> {
        let this = std::clone::Clone::clone(self);
        Call::new(
            self.config.clone(),
            Box::new(move |server_url: Option<&str>| {
                this.binary_and_string_upload_request(server_url, request)
            }),
            |res, _| Box::pin(crate::utils::read_empty(res)),
            (),
        )
    }

    #[allow(unused_variables, unused_mut, unused_assignments)]
    fn get_error_in_union_request(&self, server_url: Option<&str>) -> PreparedRequest {
        let base_url = server_url.unwrap_or(self.config.server_url());
        let path = "/errorInUnion";
        let url = format!("{}{}", base_url.trim_end_matches('/'), path);
        #[allow(unused_mut)]
        let mut req = self.config.client.request(reqwest::Method::GET, url);
        const ERRORS: &[crate::errors::ErrorMapping] = &[(
            &["500"],
            crate::errors::decode_get_error_in_union_response_body,
        )];
        let op = OperationContext {
            id: "getErrorInUnion",
            server_url: base_url.to_string(),
            retries: None,
            timeout: None,
            errors: ERRORS,
            uses_user_agent_header: false,
            skip_global_security: false,
            security_fields: None,
        };
        Ok((op, req))
    }

    pub fn get_error_in_union(&self) -> Call<()> {
        let this = std::clone::Clone::clone(self);
        Call::new(
            self.config.clone(),
            Box::new(move |server_url: Option<&str>| this.get_error_in_union_request(server_url)),
            |res, _| Box::pin(crate::utils::read_empty(res)),
            (),
        )
    }

    #[allow(unused_variables, unused_mut, unused_assignments)]
    fn get_duplicate_export_collision_request(&self, server_url: Option<&str>) -> PreparedRequest {
        let base_url = server_url.unwrap_or(self.config.server_url());
        let path = "/duplicateExportCollision";
        let url = format!("{}{}", base_url.trim_end_matches('/'), path);
        #[allow(unused_mut)]
        let mut req = self.config.client.request(reqwest::Method::GET, url);
        req = req.header("Accept", "application/json");
        const ERRORS: &[crate::errors::ErrorMapping] =
            &[(&["408"], crate::errors::decode_request_timeout_error)];
        let op = OperationContext {
            id: "getDuplicateExportCollision",
            server_url: base_url.to_string(),
            retries: None,
            timeout: None,
            errors: ERRORS,
            uses_user_agent_header: false,
            skip_global_security: false,
            security_fields: None,
        };
        Ok((op, req))
    }

    /// Tests that a spec-defined error type colliding with a built-in SDK error name does not cause TS2308
    pub fn get_duplicate_export_collision(
        &self,
    ) -> Call<crate::models::operations::GetDuplicateExportCollisionResponseBody> {
        let this = std::clone::Clone::clone(self);
        Call::new(
            self.config.clone(),
            Box::new(move |server_url: Option<&str>| {
                this.get_duplicate_export_collision_request(server_url)
            }),
            |res, page| Box::pin(crate::utils::read_json(res, page)),
            (),
        )
    }

    #[allow(unused_variables, unused_mut, unused_assignments)]
    fn get_named_primitive_union_request(&self, server_url: Option<&str>) -> PreparedRequest {
        let base_url = server_url.unwrap_or(self.config.server_url());
        let path = "/namedPrimitiveUnion";
        let url = format!("{}{}", base_url.trim_end_matches('/'), path);
        #[allow(unused_mut)]
        let mut req = self.config.client.request(reqwest::Method::GET, url);
        req = req.header("Accept", "application/json");
        const ERRORS: &[crate::errors::ErrorMapping] = &[];
        let op = OperationContext {
            id: "getNamedPrimitiveUnion",
            server_url: base_url.to_string(),
            retries: None,
            timeout: None,
            errors: ERRORS,
            uses_user_agent_header: false,
            skip_global_security: false,
            security_fields: None,
        };
        Ok((op, req))
    }

    /// Test named primitive union options using title and x-speakeasy-name-override
    pub fn get_named_primitive_union(&self) -> Call<crate::models::shared::SomeUnion> {
        let this = std::clone::Clone::clone(self);
        Call::new(
            self.config.clone(),
            Box::new(move |server_url: Option<&str>| {
                this.get_named_primitive_union_request(server_url)
            }),
            |res, page| Box::pin(crate::utils::read_json(res, page)),
            (),
        )
    }

    #[allow(unused_variables, unused_mut, unused_assignments)]
    fn get_empty_object_error_request(&self, server_url: Option<&str>) -> PreparedRequest {
        let base_url = server_url.unwrap_or(self.config.server_url());
        let path = "/emptyObjectError";
        let url = format!("{}{}", base_url.trim_end_matches('/'), path);
        #[allow(unused_mut)]
        let mut req = self.config.client.request(reqwest::Method::GET, url);
        req = req.header("Accept", "application/json");
        const ERRORS: &[crate::errors::ErrorMapping] =
            &[(&["500"], crate::errors::decode_failed_response)];
        let op = OperationContext {
            id: "getEmptyObjectError",
            server_url: base_url.to_string(),
            retries: None,
            timeout: None,
            errors: ERRORS,
            uses_user_agent_header: false,
            skip_global_security: false,
            security_fields: None,
        };
        Ok((op, req))
    }

    /// Get Empty Object Error
    ///
    /// This endpoint tests the behavior when an error response has an empty object schema.
    pub fn get_empty_object_error(
        &self,
    ) -> Call<crate::models::operations::GetEmptyObjectErrorResponseBody> {
        let this = std::clone::Clone::clone(self);
        Call::new(
            self.config.clone(),
            Box::new(move |server_url: Option<&str>| {
                this.get_empty_object_error_request(server_url)
            }),
            |res, page| Box::pin(crate::utils::read_json(res, page)),
            (),
        )
    }

    #[allow(unused_variables, unused_mut, unused_assignments)]
    fn url_validation_stress_test_request(&self, server_url: Option<&str>) -> PreparedRequest {
        let base_url = server_url.unwrap_or(self.config.server_url());
        let path = "/AZaz09-._~!\u{24}&'*+,;=:@/%20%25/-._~!\u{24}&'()*+,;=:@";
        let url = format!("{}{}", base_url.trim_end_matches('/'), path);
        #[allow(unused_mut)]
        let mut req = self.config.client.request(reqwest::Method::GET, url);
        const ERRORS: &[crate::errors::ErrorMapping] = &[];
        let op = OperationContext {
            id: "urlValidationStressTest",
            server_url: base_url.to_string(),
            retries: None,
            timeout: None,
            errors: ERRORS,
            uses_user_agent_header: false,
            skip_global_security: false,
            security_fields: None,
        };
        Ok((op, req))
    }

    pub fn url_validation_stress_test(&self) -> Call<()> {
        let this = std::clone::Clone::clone(self);
        Call::new(
            self.config.clone(),
            Box::new(move |server_url: Option<&str>| {
                this.url_validation_stress_test_request(server_url)
            }),
            |res, _| Box::pin(crate::utils::read_empty(res)),
            (),
        )
    }

    #[allow(unused_variables, unused_mut, unused_assignments)]
    fn parentheses_in_path_allowed_request(
        &self,
        server_url: Option<&str>,
        request: crate::models::operations::ParenthesesInPathAllowedRequest,
    ) -> PreparedRequest {
        let base_url = server_url.unwrap_or(self.config.server_url());
        let mut path = String::from("/jobs/job({id})");
        path = path.replace("{id}", &crate::utils::path_value("id", &request.id, false)?);
        let url = format!("{}{}", base_url.trim_end_matches('/'), path);
        #[allow(unused_mut)]
        let mut req = self.config.client.request(reqwest::Method::POST, url);
        {
            let body = &request.template_braces_test;
            req = req.json(body);
        }
        req = req.header("Accept", "application/json");
        const ERRORS: &[crate::errors::ErrorMapping] = &[];
        let op = OperationContext {
            id: "parenthesesInPathAllowed",
            server_url: base_url.to_string(),
            retries: None,
            timeout: None,
            errors: ERRORS,
            uses_user_agent_header: false,
            skip_global_security: false,
            security_fields: None,
        };
        Ok((op, req))
    }

    /// A string with {{ double braces }} and { single braces }
    /// and \{\{ escaped curlies \}\} and `backticks`.
    /// and \`escaped backticks\` and double slashes\\
    /// and 'single quotes' and "double quotes".
    /// and  \'escaped single quotes\' and \"escaped double quotes\".
    ///
    ///
    /// A string with {{ double braces }} and { single braces }
    /// and \{\{ escaped curlies \}\} and `backticks`.
    /// and \`escaped backticks\` and double slashes\\
    /// and 'single quotes' and "double quotes".
    /// and  \'escaped single quotes\' and \"escaped double quotes\".
    pub fn parentheses_in_path_allowed(
        &self,
        request: crate::models::operations::ParenthesesInPathAllowedRequest,
    ) -> Call<crate::models::shared::TemplateBracesTest> {
        let this = std::clone::Clone::clone(self);
        Call::new(
            self.config.clone(),
            Box::new(move |server_url: Option<&str>| {
                this.parentheses_in_path_allowed_request(server_url, request)
            }),
            |res, page| Box::pin(crate::utils::read_json(res, page)),
            (),
        )
    }

    #[allow(unused_variables, unused_mut, unused_assignments)]
    fn get_nested_integer_string_request(&self, server_url: Option<&str>) -> PreparedRequest {
        let base_url = server_url.unwrap_or(self.config.server_url());
        let path = "/nestedIntegerString";
        let url = format!("{}{}", base_url.trim_end_matches('/'), path);
        #[allow(unused_mut)]
        let mut req = self.config.client.request(reqwest::Method::GET, url);
        req = req.header("Accept", "application/json");
        const ERRORS: &[crate::errors::ErrorMapping] = &[];
        let op = OperationContext {
            id: "getNestedIntegerString",
            server_url: base_url.to_string(),
            retries: None,
            timeout: None,
            errors: ERRORS,
            uses_user_agent_header: false,
            skip_global_security: false,
            security_fields: None,
        };
        Ok((op, req))
    }

    /// Test nested struct with integer:string tag
    ///
    /// This endpoint tests the behavior when a deeply nested struct contains
    /// an integer field that should be unmarshaled from a string.
    pub fn get_nested_integer_string(&self) -> Call<crate::models::shared::TaskResponse> {
        let this = std::clone::Clone::clone(self);
        Call::new(
            self.config.clone(),
            Box::new(move |server_url: Option<&str>| {
                this.get_nested_integer_string_request(server_url)
            }),
            |res, page| Box::pin(crate::utils::read_json(res, page)),
            (),
        )
    }

    #[allow(unused_variables, unused_mut, unused_assignments)]
    fn render_asset_request(
        &self,
        server_url: Option<&str>,
        request: crate::models::operations::RenderAssetRequest,
    ) -> PreparedRequest {
        let base_url = server_url.unwrap_or(self.config.server_url());
        let path = "/assets/render";
        let url = format!("{}{}", base_url.trim_end_matches('/'), path);
        #[allow(unused_mut)]
        let mut req = self.config.client.request(reqwest::Method::POST, url);
        {
            let body = &request;
            req = req.json(body);
        }
        req = req.header("Accept", "application/json, text/event-stream");
        const ERRORS: &[crate::errors::ErrorMapping] = &[];
        let op = OperationContext {
            id: "renderAsset",
            server_url: base_url.to_string(),
            retries: None,
            timeout: None,
            errors: ERRORS,
            uses_user_agent_header: false,
            skip_global_security: false,
            security_fields: None,
        };
        Ok((op, req))
    }

    /// Render Asset
    ///
    /// Render a media asset from a text prompt.
    pub fn render_asset(
        &self,
        request: crate::models::operations::RenderAssetRequest,
    ) -> Call<crate::models::operations::RenderAssetResponse> {
        let this = std::clone::Clone::clone(self);
        Call::new(
            self.config.clone(),
            Box::new(move |server_url: Option<&str>| {
                this.render_asset_request(server_url, request)
            }),
            |res, page| {
                Box::pin(async move {
                    match res.status().as_u16() {
                        200 => {
                            if crate::utils::matches_media_type(&res, "application/json") {
                                crate::utils::read_json(res, page).await.map(crate::models::operations::RenderAssetResponse::Status200ApplicationJson)
                            } else if crate::utils::matches_media_type(&res, "text/event-stream") {
                                crate::stream::read_events(res, None).await.map(crate::models::operations::RenderAssetResponse::Status200TextEventStream)
                            } else {
                                Err(crate::utils::unexpected_response(&res))
                            }
                        }
                        _ => Err(crate::utils::unexpected_response(&res)),
                    }
                })
            },
            (),
        )
    }

    #[allow(unused_variables, unused_mut, unused_assignments)]
    fn get_asset_request(
        &self,
        server_url: Option<&str>,
        request: crate::models::operations::GetAssetRequest,
    ) -> PreparedRequest {
        let base_url = server_url.unwrap_or(self.config.server_url());
        let mut path = String::from("/assets/{id}");
        path = path.replace("{id}", &crate::utils::path_value("id", &request.id, false)?);
        let url = format!("{}{}", base_url.trim_end_matches('/'), path);
        #[allow(unused_mut)]
        let mut req = self.config.client.request(reqwest::Method::GET, url);
        let mut query: Vec<(String, String)> = Vec::new();
        crate::utils::push_query(&mut query, "stream", &request.stream, true)?;
        req = req.query(&query);
        req = req.header("Accept", "application/json, text/event-stream");
        const ERRORS: &[crate::errors::ErrorMapping] = &[];
        let op = OperationContext {
            id: "getAsset",
            server_url: base_url.to_string(),
            retries: None,
            timeout: None,
            errors: ERRORS,
            uses_user_agent_header: false,
            skip_global_security: false,
            security_fields: None,
        };
        Ok((op, req))
    }

    /// Get Asset
    ///
    /// Get the current result of an asset job.
    pub fn get_asset(
        &self,
        request: crate::models::operations::GetAssetRequest,
    ) -> Call<crate::models::operations::GetAssetResponse> {
        let this = std::clone::Clone::clone(self);
        Call::new(
            self.config.clone(),
            Box::new(move |server_url: Option<&str>| this.get_asset_request(server_url, request)),
            |res, page| {
                Box::pin(async move {
                    match res.status().as_u16() {
                        200 => {
                            if crate::utils::matches_media_type(&res, "application/json") {
                                crate::utils::read_json(res, page).await.map(crate::models::operations::GetAssetResponse::Status200ApplicationJson)
                            } else if crate::utils::matches_media_type(&res, "text/event-stream") {
                                crate::stream::read_events(res, None).await.map(crate::models::operations::GetAssetResponse::Status200TextEventStream)
                            } else {
                                Err(crate::utils::unexpected_response(&res))
                            }
                        }
                        _ => Err(crate::utils::unexpected_response(&res)),
                    }
                })
            },
            (),
        )
    }

    #[allow(unused_variables, unused_mut, unused_assignments)]
    fn get_positional_default_request(
        &self,
        server_url: Option<&str>,
        request: crate::models::operations::GetPositionalDefaultRequest,
    ) -> PreparedRequest {
        let base_url = server_url.unwrap_or(self.config.server_url());
        let mut path = String::from("/positionalDefault/{id}");
        path = path.replace("{id}", &crate::utils::path_value("id", &request.id, false)?);
        let url = format!("{}{}", base_url.trim_end_matches('/'), path);
        #[allow(unused_mut)]
        let mut req = self.config.client.request(reqwest::Method::GET, url);
        const ERRORS: &[crate::errors::ErrorMapping] = &[];
        let op = OperationContext {
            id: "getPositionalDefault",
            server_url: base_url.to_string(),
            retries: None,
            timeout: None,
            errors: ERRORS,
            uses_user_agent_header: false,
            skip_global_security: false,
            security_fields: None,
        };
        Ok((op, req))
    }

    /// Get an item with a default path identifier
    ///
    /// Check that a default-backed path parameter can be supplied as an argument or omitted.
    pub fn get_positional_default(
        &self,
        request: crate::models::operations::GetPositionalDefaultRequest,
    ) -> Call<()> {
        let this = std::clone::Clone::clone(self);
        Call::new(
            self.config.clone(),
            Box::new(move |server_url: Option<&str>| {
                this.get_positional_default_request(server_url, request)
            }),
            |res, _| Box::pin(crate::utils::read_empty(res)),
            (),
        )
    }

    #[allow(unused_variables, unused_mut, unused_assignments)]
    fn get_error_only_example_request(&self, server_url: Option<&str>) -> PreparedRequest {
        let base_url = server_url.unwrap_or(self.config.server_url());
        let path = "/errorOnlyExample";
        let url = format!("{}{}", base_url.trim_end_matches('/'), path);
        #[allow(unused_mut)]
        let mut req = self.config.client.request(reqwest::Method::GET, url);
        req = req.header("Accept", "application/json");
        const ERRORS: &[crate::errors::ErrorMapping] = &[(&["404"], crate::errors::decode_error)];
        let op = OperationContext {
            id: "getErrorOnlyExample",
            server_url: base_url.to_string(),
            retries: None,
            timeout: None,
            errors: ERRORS,
            uses_user_agent_header: false,
            skip_global_security: false,
            security_fields: None,
        };
        Ok((op, req))
    }

    /// Operation with example only on error response
    ///
    /// This endpoint tests that when an operation has a named example only on
    /// an error response (not on the success response), we still generate
    /// a default example for the success response.
    pub fn get_error_only_example(
        &self,
    ) -> Call<crate::models::operations::GetErrorOnlyExampleResponseBody> {
        let this = std::clone::Clone::clone(self);
        Call::new(
            self.config.clone(),
            Box::new(move |server_url: Option<&str>| {
                this.get_error_only_example_request(server_url)
            }),
            |res, page| Box::pin(crate::utils::read_json(res, page)),
            (),
        )
    }
}

#[cfg(feature = "tag1")]
mod tag1_group;
#[cfg(feature = "tag1")]
pub use tag1_group::*;

#[cfg(feature = "obsolete")]
mod obsolete_group;
#[cfg(feature = "obsolete")]
pub use obsolete_group::*;

#[cfg(feature = "test-group-tag2")]
mod test_group_tag2_group;
#[cfg(feature = "test-group-tag2")]
pub use test_group_tag2_group::*;

#[cfg(feature = "test-group-tag3")]
mod test_group_tag3_group;
#[cfg(feature = "test-group-tag3")]
pub use test_group_tag3_group::*;

#[cfg(feature = "group")]
mod group_group;
#[cfg(feature = "group")]
pub use group_group::*;

#[cfg(feature = "group-sub-group")]
mod group_sub_group_group;
#[cfg(feature = "group-sub-group")]
pub use group_sub_group_group::*;

#[cfg(feature = "group-sub-group-empty-tail")]
mod group_sub_group_empty_tail_group;
#[cfg(feature = "group-sub-group-empty-tail")]
pub use group_sub_group_empty_tail_group::*;

#[cfg(feature = "namespace-tests-conflicts")]
mod namespace_tests_conflicts_group;
#[cfg(feature = "namespace-tests-conflicts")]
pub use namespace_tests_conflicts_group::*;

#[cfg(feature = "namespace-tests-single-foo")]
mod namespace_tests_single_foo_group;
#[cfg(feature = "namespace-tests-single-foo")]
pub use namespace_tests_single_foo_group::*;

#[cfg(feature = "namespace-tests-single-bar")]
mod namespace_tests_single_bar_group;
#[cfg(feature = "namespace-tests-single-bar")]
pub use namespace_tests_single_bar_group::*;

#[cfg(feature = "namespace-tests-types")]
mod namespace_tests_types_group;
#[cfg(feature = "namespace-tests-types")]
pub use namespace_tests_types_group::*;
