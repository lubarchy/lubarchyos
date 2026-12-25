//! Safe wrappers for pacman, yay, mise, btrfs/snapper, GPU setup, and systemd.

#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

pub mod error;
pub mod gpu;
pub mod info;
pub mod packages;
pub mod snapshots;
pub mod systemd;

pub use error::SysError;
pub use gpu::{GpuDetectReport, detect_gpu};
pub use info::SystemInfo;
pub use packages::{UpdateReport, UpdateStep, list_explicit, list_foreign, plan_update, update_all};
pub use snapshots::{SnapshotResult, create_snapshot, validate_description};
pub use systemd::{is_active, validate_unit_name};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unit_name_validation_blocks_injection() {
        assert!(validate_unit_name("NetworkManager.service").is_ok());
        assert!(validate_unit_name("user@1000.service").is_ok());
        assert!(validate_unit_name("snapper-cleanup.timer").is_ok());

        for bad in [
            "",
            "../etc/passwd",
            "foo.service; rm -rf /",
            "-flag",
            "a/b.service",
            "foo bar",
        ] {
            assert!(validate_unit_name(bad).is_err(), "expected error for {bad}");
        }
    }

    #[tokio::test]
    async fn dry_run_snapshot_and_update_plans() {
        let snap = create_snapshot("pre-change check", true).await.unwrap();
        assert!(snap.dry_run);
        assert_eq!(snap.backend, "snapper");
        assert!(snap.command.contains("pre-change check"));

        let report = update_all(true, false).await.unwrap();
        assert_eq!(report.exit_code, 0);
        assert!(!report.steps.is_empty());
        assert!(report.steps.iter().all(|s| !s.executed));
    }

    #[tokio::test]
    async fn system_info_collects_non_empty_arch() {
        let info = SystemInfo::collect().await;
        assert!(!info.arch.is_empty());
        assert!(!info.hostname.is_empty());
    }
}
