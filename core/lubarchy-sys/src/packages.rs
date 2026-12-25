use serde::{Deserialize, Serialize};
use tokio::process::Command;

use crate::error::SysError;

/// One planned or executed step in a unified system update.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateStep {
    pub tool: String,
    pub args: Vec<String>,
    pub executed: bool,
    pub exit_code: Option<i32>,
}

/// Summary of a unified update run (`pacman`, `yay`, `mise`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateReport {
    pub steps: Vec<UpdateStep>,
    pub exit_code: i32,
}

/// Builds the ordered update plan without executing anything.
pub fn plan_update(dry_run: bool, no_snapshot: bool) -> Vec<UpdateStep> {
    let mut args = Vec::new();
    if dry_run {
        args.push("--dry-run".to_owned());
    }
    if no_snapshot {
        args.push("--no-snapshot".to_owned());
    }
    vec![
        UpdateStep {
            tool: "lubarchy-update".to_owned(),
            args,
            executed: false,
            exit_code: None,
        },
        UpdateStep {
            tool: "pacman".to_owned(),
            args: vec!["-Syu".to_owned()],
            executed: false,
            exit_code: None,
        },
        UpdateStep {
            tool: "yay".to_owned(),
            args: vec!["-Sua".to_owned()],
            executed: false,
            exit_code: None,
        },
        UpdateStep {
            tool: "mise".to_owned(),
            args: vec!["upgrade".to_owned()],
            executed: false,
            exit_code: None,
        },
    ]
}

/// Runs the unified system updater (or returns the dry-run plan when `dry_run` is true).
pub async fn update_all(dry_run: bool, no_snapshot: bool) -> Result<UpdateReport, SysError> {
    let steps = plan_update(dry_run, no_snapshot);
    if dry_run {
        return Ok(UpdateReport {
            steps,
            exit_code: 0,
        });
    }

    let mut cmd = Command::new("/usr/local/bin/lubarchy-update");
    if no_snapshot {
        cmd.arg("--no-snapshot");
    }
    let output = cmd.output().await.map_err(|source| SysError::Spawn {
        program: "/usr/local/bin/lubarchy-update".to_owned(),
        source,
    })?;
    let code = output.status.code().unwrap_or(1);
    Ok(UpdateReport {
        steps: vec![UpdateStep {
            tool: "/usr/local/bin/lubarchy-update".to_owned(),
            args: if no_snapshot {
                vec!["--no-snapshot".to_owned()]
            } else {
                vec![]
            },
            executed: true,
            exit_code: output.status.code(),
        }],
        exit_code: code,
    })
}

/// Lists explicitly installed pacman packages (`pacman -Qqe`).
pub async fn list_explicit() -> Result<Vec<String>, SysError> {
    run_lines("pacman", &["-Qqe"]).await
}

/// Lists foreign/AUR packages (`pacman -Qqm`).
pub async fn list_foreign() -> Result<Vec<String>, SysError> {
    run_lines("pacman", &["-Qqm"]).await
}

async fn run_lines(program: &str, args: &[&str]) -> Result<Vec<String>, SysError> {
    let output = Command::new(program)
        .args(args)
        .output()
        .await
        .map_err(|source| SysError::Spawn {
            program: program.to_owned(),
            source,
        })?;
    if !output.status.success() {
        return Err(SysError::CommandFailed {
            program: program.to_owned(),
            code: output.status.code(),
            stderr: String::from_utf8_lossy(&output.stderr).trim().to_owned(),
        });
    }
    Ok(String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(str::to_owned)
        .collect())
}
