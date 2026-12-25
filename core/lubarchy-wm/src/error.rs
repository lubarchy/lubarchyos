use thiserror::Error;

/// Typed errors returned by `lubarchy-wm`.
#[derive(Debug, Error)]
pub enum WmError {
    #[error("Hyprland IPC is unavailable (missing HYPRLAND_INSTANCE_SIGNATURE or socket)")]
    HyprlandUnavailable,

    #[error("invalid identifier '{0}'")]
    InvalidId(String),

    #[error("theme '{0}' was not found")]
    ThemeNotFound(String),

    #[error("widget '{0}' was not found")]
    WidgetNotFound(String),

    #[error("no backup snapshot available for widget '{0}'")]
    NoBackupAvailable(String),

    #[error("cannot modify read-only system plugin '{0}' directly; copy it to ~/.config/lubarchy/widgets/")]
    ReadOnlyPlugin(String),

    #[error("I/O error at {path}: {source}")]
    Io {
        path: String,
        #[source]
        source: std::io::Error,
    },

    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("TOML error: {0}")]
    Toml(#[from] toml::de::Error),
}
