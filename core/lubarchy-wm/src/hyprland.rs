use std::env;
use std::path::{Path, PathBuf};

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::UnixStream;

use crate::error::WmError;

/// Async client for the Hyprland Unix domain socket IPC protocol.
#[derive(Debug, Clone)]
pub struct HyprlandIpc {
    socket_path: Option<PathBuf>,
}

impl HyprlandIpc {
    /// Discovers the active Hyprland IPC socket from the session environment.
    pub fn from_env() -> Self {
        let runtime = env::var("XDG_RUNTIME_DIR").ok();
        let signature = env::var("HYPRLAND_INSTANCE_SIGNATURE").ok();
        let socket_path = match (runtime, signature) {
            (Some(rt), Some(sig)) if !rt.is_empty() && !sig.is_empty() => {
                Some(PathBuf::from(rt).join("hypr").join(sig).join(".socket.sock"))
            }
            _ => None,
        };
        Self { socket_path }
    }

    /// Creates an IPC client targeting an explicit socket path (useful for testing).
    pub fn with_socket(path: impl Into<PathBuf>) -> Self {
        Self {
            socket_path: Some(path.into()),
        }
    }

    pub fn socket_path(&self) -> Option<&Path> {
        self.socket_path.as_deref()
    }

    pub fn is_available(&self) -> bool {
        self.socket_path.as_ref().is_some_and(|p| p.exists())
    }

    /// Sends a raw command string to the Hyprland command socket.
    pub async fn send(&self, command: &str) -> Result<String, WmError> {
        let path = self
            .socket_path
            .as_ref()
            .filter(|p| p.exists())
            .ok_or(WmError::HyprlandUnavailable)?;
        let mut stream = UnixStream::connect(path)
            .await
            .map_err(|source| WmError::Io {
                path: path.display().to_string(),
                source,
            })?;
        stream
            .write_all(command.as_bytes())
            .await
            .map_err(|source| WmError::Io {
                path: path.display().to_string(),
                source,
            })?;
        stream.shutdown().await.map_err(|source| WmError::Io {
            path: path.display().to_string(),
            source,
        })?;
        let mut buf = String::new();
        stream
            .read_to_string(&mut buf)
            .await
            .map_err(|source| WmError::Io {
                path: path.display().to_string(),
                source,
            })?;
        Ok(buf)
    }

    pub async fn reload(&self) -> Result<String, WmError> {
        self.send("reload").await
    }

    pub async fn monitors(&self) -> Result<String, WmError> {
        self.send("j/monitors").await
    }

    pub async fn workspaces(&self) -> Result<String, WmError> {
        self.send("j/workspaces").await
    }

    pub async fn dispatch(&self, dispatcher: &str, args: &str) -> Result<String, WmError> {
        let cmd = if args.trim().is_empty() {
            format!("dispatch {dispatcher}")
        } else {
            format!("dispatch {dispatcher} {args}")
        };
        self.send(&cmd).await
    }
}
