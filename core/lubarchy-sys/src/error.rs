use thiserror::Error;

/// Typed errors returned by `lubarchy-sys`.
#[derive(Debug, Error)]
pub enum SysError {
    #[error("invalid systemd unit name '{0}'")]
    InvalidUnitName(String),

    #[error("invalid snapshot description: {0}")]
    InvalidDescription(String),

    #[error("command '{program}' failed (exit {code:?}): {stderr}")]
    CommandFailed {
        program: String,
        code: Option<i32>,
        stderr: String,
    },

    #[error("failed to execute '{program}': {source}")]
    Spawn {
        program: String,
        #[source]
        source: std::io::Error,
    },

    #[error("required binary '{0}' not found in PATH")]
    MissingBinary(String),
}
