use std::fs;

use serde::{Deserialize, Serialize};
use tokio::process::Command;

/// Structured host system information.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemInfo {
    pub hostname: String,
    pub kernel: String,
    pub os_name: String,
    pub arch: String,
    pub gpu_summary: String,
}

impl SystemInfo {
    /// Collects read-only host metadata without requiring elevated privileges.
    pub async fn collect() -> Self {
        let hostname = fs::read_to_string("/etc/hostname")
            .ok()
            .map(|s| s.trim().to_owned())
            .filter(|s| !s.is_empty())
            .or_else(|| std::env::var("HOSTNAME").ok())
            .unwrap_or_else(|| "unknown".to_owned());

        let kernel = Command::new("uname")
            .arg("-r")
            .output()
            .await
            .ok()
            .filter(|o| o.status.success())
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "unknown".to_owned());

        let os_name = read_os_pretty_name().unwrap_or_else(|| "Linux".to_owned());
        let arch = std::env::consts::ARCH.to_owned();

        let gpu_summary = Command::new("lspci")
            .output()
            .await
            .ok()
            .filter(|o| o.status.success())
            .map(|o| {
                String::from_utf8_lossy(&o.stdout)
                    .lines()
                    .find(|l| {
                        l.contains("VGA compatible controller")
                            || l.contains("3D controller")
                            || l.contains("Display controller")
                    })
                    .unwrap_or("unknown")
                    .trim()
                    .to_owned()
            })
            .unwrap_or_else(|| "unknown".to_owned());

        Self {
            hostname,
            kernel,
            os_name,
            arch,
            gpu_summary,
        }
    }
}

fn read_os_pretty_name() -> Option<String> {
    let raw = fs::read_to_string("/etc/os-release").ok()?;
    for line in raw.lines() {
        if let Some(val) = line.strip_prefix("PRETTY_NAME=") {
            return Some(val.trim().trim_matches('"').to_owned());
        }
    }
    None
}
