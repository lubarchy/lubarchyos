use serde::{Deserialize, Serialize};
use tokio::process::Command;

use crate::error::SysError;

/// Result of creating (or planning) a Btrfs/Snapper snapshot.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnapshotResult {
    pub snapshot_id: Option<String>,
    pub backend: String,
    pub dry_run: bool,
    pub command: String,
}

/// Validates a snapshot description to block control characters and empty strings.
pub fn validate_description(description: &str) -> Result<String, SysError> {
    let trimmed = description.trim();
    if trimmed.is_empty() {
        return Err(SysError::InvalidDescription(
            "description cannot be empty".to_owned(),
        ));
    }
    if trimmed.len() > 160 || trimmed.chars().any(char::is_control) {
        return Err(SysError::InvalidDescription(
            "description contains control characters or exceeds 160 chars".to_owned(),
        ));
    }
    Ok(trimmed.to_owned())
}

/// Creates a Btrfs/Snapper snapshot (or returns the exact command when `dry_run` is true).
pub async fn create_snapshot(description: &str, dry_run: bool) -> Result<SnapshotResult, SysError> {
    let desc = validate_description(description)?;
    let cmd_preview = format!("snapper -c root create --print-number --description {desc}");
    if dry_run {
        return Ok(SnapshotResult {
            snapshot_id: None,
            backend: "snapper".to_owned(),
            dry_run: true,
            command: cmd_preview,
        });
    }

    let output = Command::new("snapper")
        .args(["-c", "root", "create", "--print-number", "--description", &desc])
        .output()
        .await
        .map_err(|source| SysError::Spawn {
            program: "snapper".to_owned(),
            source,
        })?;
    if !output.status.success() {
        return Err(SysError::CommandFailed {
            program: "snapper".to_owned(),
            code: output.status.code(),
            stderr: String::from_utf8_lossy(&output.stderr).trim().to_owned(),
        });
    }
    let id = String::from_utf8_lossy(&output.stdout).trim().to_owned();

    // Best-effort Limine snapshot entry sync when installed.
    let _ = Command::new("/usr/local/bin/lubarchy-limine-sync")
        .output()
        .await;

    Ok(SnapshotResult {
        snapshot_id: if id.is_empty() { None } else { Some(id) },
        backend: "snapper".to_owned(),
        dry_run: false,
        command: cmd_preview,
    })
}
