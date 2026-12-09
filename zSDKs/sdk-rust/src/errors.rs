use std::fmt;

/// The error type returned by every SDK operation.
#[derive(Debug)]
#[non_exhaustive]
pub enum Error {
    /// The request could not be sent or the response could not be read.
    Transport(TransportError),
    /// A request value could not be serialized.
    Serialize(serde_json::Error),
    /// A request value was rejected before the request was sent.
    Validation(String),
    /// The server responded with a status code outside the 2xx range.
    Api(Box<ApiError>),
    /// The operation has no decoder for this response status and media type.
    UnexpectedResponse {
        status: u16,
        content_type: Option<String>,
    },
    /// The response body did not match the expected shape.
    Decode {
        status: u16,
        body: String,
        source: serde_json::Error,
    },
    /// An event stream ended before its declared end-of-stream sentinel.
    TruncatedStream,
    /// A hook stopped the operation.
    Hook(Box<dyn std::error::Error + Send + Sync>),
    /// The callback that supplies credentials failed.
    Security(Box<dyn std::error::Error + Send + Sync>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TransportErrorKind {
    Timeout,
    Connect,
    Other,
}

/// A failure to send a request or to read a response.
#[derive(Debug)]
pub struct TransportError {
    kind: TransportErrorKind,
    source: Box<dyn std::error::Error + Send + Sync>,
}

impl TransportError {
    /// Whether the request timed out.
    pub fn is_timeout(&self) -> bool {
        self.kind == TransportErrorKind::Timeout
    }

    /// Whether the connection to the server could not be established.
    pub fn is_connect(&self) -> bool {
        self.kind == TransportErrorKind::Connect
    }
}

impl fmt::Display for TransportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self.kind {
            TransportErrorKind::Timeout => "request timed out",
            TransportErrorKind::Connect => "connection failed",
            TransportErrorKind::Other => "request failed",
        })
    }
}

impl std::error::Error for TransportError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(self.source.as_ref())
    }
}

/// A response with a status code outside the 2xx range.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ApiError {
    /// The HTTP status code of the response.
    pub status: u16,
    /// The response headers, in the order the server sent them.
    pub headers: Vec<(String, String)>,
    /// The raw response body.
    pub body: String,
    /// The response body decoded into the error model the API documents for
    /// this status code, when there is one and the body matches it.
    pub data: Option<ErrorData>,
}

impl ApiError {
    /// Returns the first value of the named response header, ignoring case.
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(key, _)| key.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.as_str())
    }
}

/// The documented error models an [`ApiError`] can carry.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum ErrorData {
    #[cfg(any(
        feature = "tag1",
        feature = "test-group-tag2",
        feature = "test-group-tag3"
    ))]
    BadRequestResponse(Box<crate::models::shared::BadRequestResponse>),
    Error(Box<crate::models::shared::Error>),
    #[cfg(any(feature = "test-group-tag2", feature = "test-group-tag3"))]
    Test2Response(Box<crate::models::shared::Test2Response>),
    GetUnionErrorsInternalServerErrorResponseBody(
        Box<crate::models::operations::GetUnionErrorsInternalServerErrorResponseBody>,
    ),
    GetUnionErrorsClientErrorResponseBody(
        Box<crate::models::operations::GetUnionErrorsClientErrorResponseBody>,
    ),
    GetErrorInUnionResponseBody(Box<crate::models::operations::GetErrorInUnionResponseBody>),
    RequestTimeoutError(Box<crate::models::errors::RequestTimeoutError>),
    FailedResponse(Box<crate::models::shared::FailedResponse>),
}

pub(crate) type ErrorDecoder = fn(&[u8]) -> Option<ErrorData>;

/// Status code patterns paired with the decoder for their documented body.
pub(crate) type ErrorMapping = (&'static [&'static str], ErrorDecoder);

#[cfg(any(
    feature = "tag1",
    feature = "test-group-tag2",
    feature = "test-group-tag3"
))]
pub(crate) fn decode_bad_request_response(body: &[u8]) -> Option<ErrorData> {
    serde_json::from_slice(body)
        .ok()
        .map(Box::new)
        .map(ErrorData::BadRequestResponse)
}

pub(crate) fn decode_error(body: &[u8]) -> Option<ErrorData> {
    serde_json::from_slice(body)
        .ok()
        .map(Box::new)
        .map(ErrorData::Error)
}

#[cfg(any(feature = "test-group-tag2", feature = "test-group-tag3"))]
pub(crate) fn decode_test2_response(body: &[u8]) -> Option<ErrorData> {
    serde_json::from_slice(body)
        .ok()
        .map(Box::new)
        .map(ErrorData::Test2Response)
}

pub(crate) fn decode_get_union_errors_internal_server_error_response_body(
    body: &[u8],
) -> Option<ErrorData> {
    serde_json::from_slice(body)
        .ok()
        .map(Box::new)
        .map(ErrorData::GetUnionErrorsInternalServerErrorResponseBody)
}

pub(crate) fn decode_get_union_errors_client_error_response_body(body: &[u8]) -> Option<ErrorData> {
    serde_json::from_slice(body)
        .ok()
        .map(Box::new)
        .map(ErrorData::GetUnionErrorsClientErrorResponseBody)
}

pub(crate) fn decode_get_error_in_union_response_body(body: &[u8]) -> Option<ErrorData> {
    serde_json::from_slice(body)
        .ok()
        .map(Box::new)
        .map(ErrorData::GetErrorInUnionResponseBody)
}

pub(crate) fn decode_request_timeout_error(body: &[u8]) -> Option<ErrorData> {
    serde_json::from_slice(body)
        .ok()
        .map(Box::new)
        .map(ErrorData::RequestTimeoutError)
}

pub(crate) fn decode_failed_response(body: &[u8]) -> Option<ErrorData> {
    serde_json::from_slice(body)
        .ok()
        .map(Box::new)
        .map(ErrorData::FailedResponse)
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Transport(err) => err.fmt(f),
            Error::Serialize(_) => f.write_str("failed to serialize request"),
            Error::Validation(message) => write!(f, "invalid request: {message}"),
            Error::Api(err) => err.fmt(f),
            Error::UnexpectedResponse {
                status,
                content_type,
            } => write!(
                f,
                "unexpected response with status {status} and content type {}",
                content_type.as_deref().unwrap_or("(missing)"),
            ),
            Error::Decode { status, .. } => {
                write!(f, "failed to decode response with status {status}")
            }
            Error::TruncatedStream => f.write_str("event stream ended before its sentinel"),
            Error::Hook(_) => f.write_str("hook failed"),
            Error::Security(_) => f.write_str("failed to obtain credentials"),
        }
    }
}

const MAX_DISPLAYED_BODY_CHARS: usize = 512;

impl fmt::Display for ApiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "API error: status {}", self.status)?;
        match self.body.char_indices().nth(MAX_DISPLAYED_BODY_CHARS) {
            Some((end, _)) => write!(f, ": {}...", &self.body[..end]),
            None if self.body.is_empty() => Ok(()),
            None => write!(f, ": {}", self.body),
        }
    }
}

impl std::error::Error for ApiError {}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Transport(err) => Some(err.source.as_ref()),
            Error::Serialize(err) => Some(err),
            Error::Validation(_) | Error::TruncatedStream => None,
            Error::Api(_) | Error::UnexpectedResponse { .. } => None,
            Error::Decode { source, .. } => Some(source),
            Error::Hook(err) => Some(err.as_ref()),
            Error::Security(err) => Some(err.as_ref()),
        }
    }
}

impl Error {
    /// The HTTP status of a server response, including responses that failed to decode.
    pub fn status(&self) -> Option<u16> {
        match self {
            Self::Api(err) => Some(err.status),
            Self::UnexpectedResponse { status, .. } | Self::Decode { status, .. } => Some(*status),
            _ => None,
        }
    }

    /// The API error returned by the server, if present.
    pub fn api(&self) -> Option<&ApiError> {
        match self {
            Self::Api(err) => Some(err),
            _ => None,
        }
    }

    /// Whether the HTTP transport timed out.
    pub fn is_timeout(&self) -> bool {
        matches!(self, Self::Transport(err) if err.is_timeout())
    }

    pub(crate) fn transport(err: reqwest::Error) -> Self {
        let kind = if err.is_timeout() {
            TransportErrorKind::Timeout
        } else if err.is_connect() {
            TransportErrorKind::Connect
        } else {
            TransportErrorKind::Other
        };

        Error::Transport(TransportError {
            kind,
            source: Box::new(err.without_url()),
        })
    }
}
