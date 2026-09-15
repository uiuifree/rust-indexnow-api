use std::fmt::{Debug, Display, Formatter};

/// Error returned by [`IndexNowApi::send_urls`](crate::IndexNowApi::send_urls).
///
/// Implements [`std::error::Error`], so it works with `?` in functions that
/// return `Result<(), Box<dyn std::error::Error>>`.
#[derive(Clone, PartialEq, Eq)]
pub enum IndexNowError {
    /// The request could not be sent (DNS, TLS, timeout, ...) or the response
    /// body could not be read. Holds the transport error message.
    Connection(String),
    /// The search engine answered with a status other than 200 or 202.
    Status {
        /// HTTP status code, e.g. 400, 403, 422, 429.
        code: u16,
        /// Response body as returned by the endpoint.
        body: String,
    },
}

impl Display for IndexNowError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            IndexNowError::Connection(e) => f.write_str(e),
            IndexNowError::Status { code, body } => {
                write!(f, "IndexNow API returned status {}: {}", code, body)
            }
        }
    }
}

impl Debug for IndexNowError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        Display::fmt(self, f)
    }
}

impl std::error::Error for IndexNowError {}

/// Former name of [`IndexNowError`], kept so 1.0 code keeps compiling.
#[deprecated(since = "1.1.0", note = "renamed to `IndexNowError`")]
pub type GoogleApiError = IndexNowError;
