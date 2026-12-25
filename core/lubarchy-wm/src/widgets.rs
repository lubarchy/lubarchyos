use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::error::WmError;

/// Quickshell plugin/widget manifest stored at `<widget-dir>/manifest.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WidgetManifest {
    pub id: String,
    pub name: String,
    pub version: String,
    pub kind: String,
    #[serde(default = "default_true")]
    pub enabled: bool,
}

fn default_true() -> bool {
    true
}

/// Source classification of a discovered Quickshell plugin.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WidgetSource {
    System,
    User,
}

/// Resolved Quickshell plugin entry returned to CLI/IPC callers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WidgetEntry {
    pub id: String,
    pub name: String,
    pub version: String,
    pub kind: String,
    pub enabled: bool,
    pub source: WidgetSource,
    pub path: String,
}

/// Result of a widget rollback operation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RollbackResult {
    pub id: String,
    pub restored: bool,
    pub backup_used: String,
}

/// Manages Quickshell plugins across read-only system and writable user directories.
#[derive(Debug, Clone)]
pub struct WidgetManager {
    system_dir: PathBuf,
    user_dir: PathBuf,
    backup_dir: PathBuf,
}

impl WidgetManager {
    pub fn from_env() -> Self {
        let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_owned());
        Self {
            system_dir: PathBuf::from("/usr/share/lubarchy/shell/plugins"),
            user_dir: PathBuf::from(&home).join(".config/lubarchy/widgets"),
            backup_dir: PathBuf::from(home).join(".local/state/lubarchy/widget-backups"),
        }
    }

    pub fn new(
        system_dir: impl Into<PathBuf>,
        user_dir: impl Into<PathBuf>,
        backup_dir: impl Into<PathBuf>,
    ) -> Self {
        Self {
            system_dir: system_dir.into(),
            user_dir: user_dir.into(),
            backup_dir: backup_dir.into(),
        }
    }

    pub fn validate_id(id: &str) -> Result<(), WmError> {
        let valid = !id.is_empty()
            && !id.contains("..")
            && id
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'));
        if valid {
            Ok(())
        } else {
            Err(WmError::InvalidId(id.to_owned()))
        }
    }

    pub fn list(&self) -> Result<Vec<WidgetEntry>, WmError> {
        let mut entries = Vec::new();
        self.scan_dir(&self.system_dir, WidgetSource::System, &mut entries)?;
        self.scan_dir(&self.user_dir, WidgetSource::User, &mut entries)?;
        entries.sort_by(|a, b| a.id.cmp(&b.id));
        Ok(entries)
    }

    fn scan_dir(
        &self,
        root: &Path,
        source: WidgetSource,
        out: &mut Vec<WidgetEntry>,
    ) -> Result<(), WmError> {
        if !root.is_dir() {
            return Ok(());
        }
        let rd = fs::read_dir(root).map_err(|source_err| WmError::Io {
            path: root.display().to_string(),
            source: source_err,
        })?;
        for item in rd {
            let entry = item.map_err(|source_err| WmError::Io {
                path: root.display().to_string(),
                source: source_err,
            })?;
            let manifest_path = entry.path().join("manifest.json");
            if !manifest_path.is_file() {
                continue;
            }
            let raw = fs::read_to_string(&manifest_path).map_err(|source_err| WmError::Io {
                path: manifest_path.display().to_string(),
                source: source_err,
            })?;
            let manifest: WidgetManifest = serde_json::from_str(&raw)?;
            out.push(WidgetEntry {
                id: manifest.id,
                name: manifest.name,
                version: manifest.version,
                kind: manifest.kind,
                enabled: manifest.enabled,
                source,
                path: manifest_path.display().to_string(),
            });
        }
        Ok(())
    }

    fn find_widget(&self, id: &str) -> Result<WidgetEntry, WmError> {
        Self::validate_id(id)?;
        let entries = self.list()?;
        // Prefer user override if same id exists in both roots.
        if let Some(user_entry) = entries
            .iter()
            .find(|e| e.id == id && e.source == WidgetSource::User)
        {
            return Ok(user_entry.clone());
        }
        entries
            .into_iter()
            .find(|e| e.id == id)
            .ok_or_else(|| WmError::WidgetNotFound(id.to_owned()))
    }

    /// Atomically sets `enabled` in a user widget's `manifest.json` after creating a backup.
    pub fn set_enabled(&self, id: &str, enabled: bool) -> Result<WidgetEntry, WmError> {
        let mut entry = self.find_widget(id)?;
        if entry.source == WidgetSource::System {
            return Err(WmError::ReadOnlyPlugin(id.to_owned()));
        }
        let manifest_path = PathBuf::from(&entry.path);
        let raw = fs::read_to_string(&manifest_path).map_err(|source| WmError::Io {
            path: manifest_path.display().to_string(),
            source,
        })?;
        self.write_backup(id, &raw)?;

        let mut manifest: WidgetManifest = serde_json::from_str(&raw)?;
        manifest.enabled = enabled;
        let updated = serde_json::to_string_pretty(&manifest)?;
        atomic_write(&manifest_path, &format!("{updated}\n"))?;
        entry.enabled = enabled;
        Ok(entry)
    }

    /// Restores the most recent backup of a user widget's `manifest.json`.
    pub fn rollback(&self, id: &str) -> Result<RollbackResult, WmError> {
        let entry = self.find_widget(id)?;
        if entry.source == WidgetSource::System {
            return Err(WmError::ReadOnlyPlugin(id.to_owned()));
        }
        let dir = self.backup_dir.join(id);
        if !dir.is_dir() {
            return Err(WmError::NoBackupAvailable(id.to_owned()));
        }
        let mut backups: Vec<PathBuf> = fs::read_dir(&dir)
            .map_err(|source| WmError::Io {
                path: dir.display().to_string(),
                source,
            })?
            .filter_map(|e| e.ok().map(|x| x.path()))
            .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("json"))
            .collect();
        backups.sort();
        let latest = backups
            .pop()
            .ok_or_else(|| WmError::NoBackupAvailable(id.to_owned()))?;
        let raw = fs::read_to_string(&latest).map_err(|source| WmError::Io {
            path: latest.display().to_string(),
            source,
        })?;
        // Validate JSON before restoring.
        let _: WidgetManifest = serde_json::from_str(&raw)?;
        let manifest_path = PathBuf::from(&entry.path);
        atomic_write(&manifest_path, &raw)?;
        Ok(RollbackResult {
            id: id.to_owned(),
            restored: true,
            backup_used: latest.display().to_string(),
        })
    }

    fn write_backup(&self, id: &str, raw: &str) -> Result<PathBuf, WmError> {
        let dir = self.backup_dir.join(id);
        fs::create_dir_all(&dir).map_err(|source| WmError::Io {
            path: dir.display().to_string(),
            source,
        })?;
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let backup_path = dir.join(format!("manifest-{stamp}.json"));
        atomic_write(&backup_path, raw)?;
        Ok(backup_path)
    }
}

pub(crate) fn atomic_write(path: &Path, content: &str) -> Result<(), WmError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|source| WmError::Io {
            path: parent.display().to_string(),
            source,
        })?;
    }
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, content).map_err(|source| WmError::Io {
        path: tmp.display().to_string(),
        source,
    })?;
    fs::rename(&tmp, path).map_err(|source| WmError::Io {
        path: path.display().to_string(),
        source,
    })?;
    Ok(())
}
