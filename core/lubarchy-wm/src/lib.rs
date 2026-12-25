//! Hyprland 0.57 Lua IPC and Quickshell plugin/theme manager for Lubarchy OS.

#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

pub mod error;
pub mod hyprland;
pub mod themes;
pub mod widgets;

use serde::{Deserialize, Serialize};
use tokio::process::Command;

pub use error::WmError;
pub use hyprland::HyprlandIpc;
pub use themes::{ThemeColors, ThemeManager, ThemeSpec};
pub use widgets::{RollbackResult, WidgetEntry, WidgetManager, WidgetManifest, WidgetSource};

/// Live desktop shell status snapshot.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WmStatus {
    pub compositor: String,
    pub shell: String,
    pub hyprland_running: bool,
    pub quickshell_running: bool,
    pub active_theme: String,
}

/// Reload report across Hyprland and Quickshell.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReloadReport {
    pub hyprland: bool,
    pub quickshell: bool,
}

/// Facade coordinating Hyprland IPC, Quickshell plugins, and live theme updates.
#[derive(Debug, Clone)]
pub struct WmManager {
    pub ipc: HyprlandIpc,
    pub themes: ThemeManager,
    pub widgets: WidgetManager,
}

impl WmManager {
    pub fn from_env() -> Self {
        Self {
            ipc: HyprlandIpc::from_env(),
            themes: ThemeManager::from_env(),
            widgets: WidgetManager::from_env(),
        }
    }

    pub async fn status(&self) -> WmStatus {
        let quickshell_running = Command::new("pgrep")
            .arg("-x")
            .arg("quickshell")
            .output()
            .await
            .is_ok_and(|o| o.status.success());
        WmStatus {
            compositor: "hyprland".to_owned(),
            shell: "quickshell".to_owned(),
            hyprland_running: self.ipc.is_available(),
            quickshell_running,
            active_theme: self.themes.active_name(),
        }
    }

    pub async fn reload(&self) -> ReloadReport {
        let hyprland = self.ipc.reload().await.is_ok();
        let quickshell = Command::new("pgrep")
            .arg("-x")
            .arg("quickshell")
            .output()
            .await
            .is_ok_and(|o| o.status.success());
        ReloadReport {
            hyprland,
            quickshell,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::process::Command as StdCommand;

    use tempfile::TempDir;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::UnixListener;

    use super::*;

    #[test]
    fn widget_enable_disable_and_rollback_cycle() {
        let tmp = TempDir::new().unwrap();
        let sys_dir = tmp.path().join("sys");
        let user_dir = tmp.path().join("user");
        let backup_dir = tmp.path().join("backups");

        let sys_widget = sys_dir.join("clock");
        fs::create_dir_all(&sys_widget).unwrap();
        fs::write(
            sys_widget.join("manifest.json"),
            r#"{"id":"lubarchy.clock","name":"Clock","version":"0.1.0","kind":"bar-widget","enabled":true}"#,
        )
        .unwrap();

        let user_widget = user_dir.join("custom");
        fs::create_dir_all(&user_widget).unwrap();
        fs::write(
            user_widget.join("manifest.json"),
            r#"{"id":"user.custom","name":"Custom","version":"0.1.0","kind":"bar-widget","enabled":true}"#,
        )
        .unwrap();

        let mgr = WidgetManager::new(&sys_dir, &user_dir, &backup_dir);
        assert_eq!(mgr.list().unwrap().len(), 2);

        // System plugin is read-only.
        assert!(matches!(
            mgr.set_enabled("lubarchy.clock", false),
            Err(WmError::ReadOnlyPlugin(_))
        ));

        let disabled = mgr.set_enabled("user.custom", false).unwrap();
        assert!(!disabled.enabled);

        let restored = mgr.rollback("user.custom").unwrap();
        assert!(restored.restored);
        let after = mgr
            .list()
            .unwrap()
            .into_iter()
            .find(|w| w.id == "user.custom")
            .unwrap();
        assert!(after.enabled);
    }

    #[test]
    fn theme_apply_generates_valid_hyprland_lua_and_assets() {
        let tmp = TempDir::new().unwrap();
        let sys_dir = tmp.path().join("sys-themes");
        let user_dir = tmp.path().join("user-themes");
        let midnight = sys_dir.join("midnight");
        fs::create_dir_all(&midnight).unwrap();
        fs::write(
            midnight.join("theme.json"),
            r##"{
                "name": "midnight",
                "mode": "dark",
                "colors": {
                    "background": "#0f172a",
                    "surface": "#1e293b",
                    "foreground": "#e2e8f0",
                    "muted": "#475569",
                    "accent": "#38bdf8"
                }
            }"##,
        )
        .unwrap();

        let mgr = ThemeManager::new(&sys_dir, &user_dir);
        assert_eq!(mgr.list().unwrap(), vec!["midnight"]);
        let spec = mgr.apply("midnight").unwrap();
        assert_eq!(spec.name, "midnight");
        assert_eq!(mgr.active_name(), "midnight");

        let active = mgr.active_dir();
        for file in [
            "theme.json",
            "theme.name",
            "hyprland.lua",
            "ghostty.conf",
            "fuzzel.ini",
            "mako.conf",
            "gtk.css",
        ] {
            assert!(active.join(file).is_file(), "missing {file}");
        }

        if let Ok(status) = StdCommand::new("luac")
            .arg("-p")
            .arg(active.join("hyprland.lua"))
            .status()
        {
            assert!(status.success(), "generated hyprland.lua failed luac -p");
        }
    }

    #[tokio::test]
    async fn hyprland_ipc_sends_and_receives_over_unix_socket() {
        let tmp = TempDir::new().unwrap();
        let sock_path = tmp.path().join(".socket.sock");
        let listener = UnixListener::bind(&sock_path).unwrap();

        let server = tokio::spawn(async move {
            let (mut stream, _) = listener.accept().await.unwrap();
            let mut cmd = String::new();
            stream.read_to_string(&mut cmd).await.unwrap();
            assert_eq!(cmd, "reload");
            stream.write_all(b"ok").await.unwrap();
        });

        let client = HyprlandIpc::with_socket(&sock_path);
        assert!(client.is_available());
        let resp = client.reload().await.unwrap();
        assert_eq!(resp, "ok");
        server.await.unwrap();
    }
}
