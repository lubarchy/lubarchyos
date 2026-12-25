use serde::{Deserialize, Serialize};
use tokio::process::Command;

use crate::error::SysError;

/// Output of invoking `lubarchy-gpu-detect.sh`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GpuDetectReport {
    pub env_only: bool,
    pub dry_run: bool,
    pub stdout: String,
    pub exit_code: i32,
}

/// Runs `/usr/local/bin/lubarchy-gpu-detect.sh` with structured flags.
pub async fn detect_gpu(env_only: bool, dry_run: bool) -> Result<GpuDetectReport, SysError> {
    let script = "/usr/local/bin/lubarchy-gpu-detect.sh";
    let mut cmd = Command::new(script);
    if env_only {
        cmd.arg("--env-only");
    }
    if dry_run {
        cmd.arg("--dry-run");
    }
    let output = cmd.output().await.map_err(|source| SysError::Spawn {
        program: script.to_owned(),
        source,
    })?;
    Ok(GpuDetectReport {
        env_only,
        dry_run,
        stdout: String::from_utf8_lossy(&output.stdout).trim().to_owned(),
        exit_code: output.status.code().unwrap_or(1),
    })
}
