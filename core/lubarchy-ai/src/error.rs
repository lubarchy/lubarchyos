use thiserror::Error;

/// Typed errors returned by `lubarchy-ai`.
#[derive(Debug, Error)]
pub enum AiError {
    #[error("provider {provider} is not configured (missing API key or endpoint)")]
    UnconfiguredProvider { provider: String },

    #[error("HTTP transport error for provider {provider}: {source}")]
    Transport {
        provider: String,
        #[source]
        source: reqwest::Error,
    },

    #[error("provider {provider} returned HTTP {status}: {body}")]
    HttpStatus {
        provider: String,
        status: u16,
        body: String,
    },

    #[error("failed to parse response from provider {provider}: {message}")]
    Parse { provider: String, message: String },

    #[error("no providers available; all attempts failed: {details}")]
    AllProvidersFailed { details: String },

    #[error("invalid configuration: {0}")]
    Config(String),
}

impl AiError {
    /// Returns true when the error is transient and eligible for retry.
    pub fn is_retryable(&self) -> bool {
        match self {
            Self::Transport { .. } => true,
            Self::HttpStatus { status, .. } => *status == 429 || *status >= 500,
            _ => false,
        }
    }
}
