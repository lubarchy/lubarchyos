//! Typed errors returned by [`crate::LubarchyClient`].

use thiserror::Error;

/// Result alias for SDK operations.
pub type Result<T> = std::result::Result<T, SdkError>;

/// Errors produced when communicating with the `lubarchy-core` HTTP IPC daemon.
#[derive(Debug, Error)]
pub enum SdkError {
    /// Failed to construct the client or parse the configured base URL.
    #[error("invalid base URL '{0}': expected http:// or https:// URL")]
    InvalidBaseUrl(String),

    /// Rejected a widget identifier before issuing an HTTP request.
    #[error("invalid widget id '{0}'")]
    InvalidWidgetId(String),

    /// Transport or request-building failure from the HTTP client.
    #[error("http request failed: {0}")]
    Http(#[from] reqwest::Error),

    /// The daemon responded with a non-success HTTP status code.
    #[error("daemon returned HTTP {status}: {message}")]
    Api {
        /// HTTP status code returned by the daemon.
        status: u16,
        /// Extracted error message from the response body.
        message: String,
    },

    /// The daemon returned a body that did not match the expected JSON contract.
    #[error("failed to decode daemon response: {source}")]
    Deserialize {
        /// Underlying JSON decoding error.
        source: serde_json::Error,
        /// Raw response payload received from the daemon.
        body: String,
    },
}
