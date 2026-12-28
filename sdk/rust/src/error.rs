//! Typed errors.

use serde_json::Value;

/// Result alias used by the whole crate.
pub type Result<T, E = Error> = std::result::Result<T, E>;

/// Category of an HTTP error response.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ErrorKind {
    /// 401: missing, invalid or expired token.
    Authentication,
    /// 403: the token is valid but not allowed to do this.
    Authorization,
    /// 404.
    NotFound,
    /// 400 and 422.
    Validation,
    /// 429; see [`ApiError::retry_after`].
    RateLimit,
    /// 5xx.
    Server,
    /// Any other status of 400 or more, or a 2xx answer that is not usable (for example a login
    /// response without a token).
    Other,
}

impl ErrorKind {
    /// Maps an HTTP status to its category.
    pub fn from_status(status: u16) -> Self {
        match status {
            401 => Self::Authentication,
            403 => Self::Authorization,
            404 => Self::NotFound,
            400 | 422 => Self::Validation,
            429 => Self::RateLimit,
            500..=599 => Self::Server,
            _ => Self::Other,
        }
    }
}

/// Details of an error answer from the API.
#[derive(Debug, Clone)]
pub struct ApiError {
    /// Category derived from the status.
    pub kind: ErrorKind,
    /// HTTP status code.
    pub status: u16,
    /// Machine-readable code from the body (`code` or `error_code`), when the server sent one.
    pub code: Option<String>,
    /// Human-readable message (`error`, `message` or `errors` of the body, else `HTTP <status>`).
    pub message: String,
    /// Raw response body.
    pub body: String,
    /// Decoded JSON body (an object; non-object bodies are wrapped as `{"data": ...}`).
    pub data: Value,
    /// Seconds to wait before retrying, from `Retry-After` (or `X-RateLimit-Reset`), when known.
    pub retry_after: Option<u64>,
}

impl ApiError {
    pub(crate) fn new(status: u16, data: Value, body: String, retry_after: Option<u64>) -> Self {
        Self {
            kind: ErrorKind::from_status(status),
            status,
            code: code_from(&data),
            message: message_from(&data, status),
            body,
            data,
            retry_after,
        }
    }
}

impl std::fmt::Display for ApiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "HTTP {}: {}", self.status, self.message)
    }
}

/// Every error returned by the SDK.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// The API answered with an error status (or an unusable answer); see [`ApiError::kind`].
    #[error("hitechcloud: {0}")]
    Api(Box<ApiError>),
    /// The server asked for a second factor and no code or handler supplied one.
    /// [`ApiError::data`] holds the server challenge.
    #[error("hitechcloud: two-factor authentication required")]
    TwoFactorRequired(Box<ApiError>),
    /// No response was received (connection failure or timeout).
    #[error("hitechcloud: network error: {message}")]
    Network {
        /// Description of the failure.
        message: String,
        /// `true` when the request timed out.
        timeout: bool,
        /// Underlying transport error.
        #[source]
        source: Option<reqwest::Error>,
    },
    /// Invalid client configuration (for example a base URL that is neither a preset nor http(s)).
    #[error("hitechcloud: invalid configuration: {0}")]
    Config(String),
    /// The SDK method's endpoint is not part of the HiTechCloud User API (`openapi.json`); no
    /// request was sent. `operation` is the SDK method, `endpoint` the old request.
    #[error("hitechcloud: {operation} is not available in the HiTechCloud User API ({endpoint}); {hint}")]
    EndpointNotAvailable {
        /// SDK method, e.g. `ProxmoxBackup::get_usage`.
        operation: String,
        /// Old request, e.g. `GET service/{service_id}/pbs/usage`.
        endpoint: String,
        /// What to use instead.
        hint: String,
    },
    /// An argument was rejected before sending the request (for example an unknown power action).
    #[error("hitechcloud: invalid argument: {0}")]
    InvalidArgument(String),
    /// A request body could not be encoded as JSON.
    #[error("hitechcloud: JSON error: {0}")]
    Json(#[from] serde_json::Error),
}

impl Error {
    pub(crate) fn not_available(operation: &str, endpoint: &str, hint: &str) -> Self {
        Self::EndpointNotAvailable {
            operation: operation.to_owned(),
            endpoint: endpoint.to_owned(),
            hint: hint.to_owned(),
        }
    }

    /// Details of the API answer, for [`Error::Api`] and [`Error::TwoFactorRequired`].
    pub fn api(&self) -> Option<&ApiError> {
        match self {
            Self::Api(e) | Self::TwoFactorRequired(e) => Some(e),
            _ => None,
        }
    }

    /// HTTP status, when a response was received.
    pub fn status(&self) -> Option<u16> {
        self.api().map(|e| e.status)
    }

    /// Error category, for [`Error::Api`].
    pub fn kind(&self) -> Option<ErrorKind> {
        match self {
            Self::Api(e) => Some(e.kind),
            _ => None,
        }
    }

    /// Seconds to wait before retrying a rate-limited call, when the server said so.
    pub fn retry_after(&self) -> Option<u64> {
        self.api().and_then(|e| e.retry_after)
    }

    /// Server challenge of a [`Error::TwoFactorRequired`] error.
    pub fn two_factor_challenge(&self) -> Option<&Value> {
        match self {
            Self::TwoFactorRequired(e) => Some(&e.data),
            _ => None,
        }
    }

    /// `true` when no response was received because of a timeout.
    pub fn is_timeout(&self) -> bool {
        matches!(self, Self::Network { timeout: true, .. })
    }
}

fn message_from(data: &Value, status: u16) -> String {
    for key in ["error", "message", "errors"] {
        match data.get(key) {
            Some(Value::String(s)) if !s.is_empty() => return s.clone(),
            Some(Value::Array(items)) if !items.is_empty() => {
                return items
                    .iter()
                    .map(|v| match v {
                        Value::String(s) => s.clone(),
                        other => other.to_string(),
                    })
                    .collect::<Vec<_>>()
                    .join("; ");
            }
            _ => {}
        }
    }
    format!("HTTP {status}")
}

fn code_from(data: &Value) -> Option<String> {
    ["code", "error_code"]
        .iter()
        .find_map(|key| match data.get(*key) {
            Some(Value::String(s)) if !s.is_empty() => Some(s.clone()),
            Some(Value::Number(n)) => Some(n.to_string()),
            _ => None,
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn maps_status_message_and_code() {
        let e = ApiError::new(
            422,
            json!({"errors": ["a", "b"], "code": "E1"}),
            "{}".into(),
            None,
        );
        assert_eq!(e.kind, ErrorKind::Validation);
        assert_eq!(e.message, "a; b");
        assert_eq!(e.code.as_deref(), Some("E1"));
        let e = ApiError::new(503, json!({}), String::new(), None);
        assert_eq!(e.kind, ErrorKind::Server);
        assert_eq!(e.message, "HTTP 503");
        assert_eq!(ErrorKind::from_status(400), ErrorKind::Validation);
        assert_eq!(ErrorKind::from_status(418), ErrorKind::Other);
    }
}
