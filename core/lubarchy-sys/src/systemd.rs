use tokio::process::Command;

use crate::error::SysError;

/// Validates a systemd unit name to prevent injection or path traversal.
pub fn validate_unit_name(unit: &str) -> Result<(), SysError> {
    let valid = !unit.is_empty()
        && unit.len() <= 128
        && !unit.starts_with('-')
        && !unit.contains("..")
        && !unit.contains('/')
        && !unit.contains('\\')
        && unit
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | '@'));
    if valid {
        Ok(())
    } else {
        Err(SysError::InvalidUnitName(unit.to_owned()))
    }
}

/// Queries whether a systemd unit is currently active (`systemctl is-active`).
pub async fn is_active(unit: &str, user_scope: bool) -> Result<bool, SysError> {
    validate_unit_name(unit)?;
    let mut cmd = Command::new("systemctl");
    if user_scope {
        cmd.arg("--user");
    }
    cmd.args(["is-active", "--quiet", unit]);
    let status = cmd.status().await.map_err(|source| SysError::Spawn {
        program: "systemctl".to_owned(),
        source,
    })?;
    Ok(status.success())
}
