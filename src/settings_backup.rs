use crate::models::HashMode;
use chrono::Local;
use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SettingsSnapshot {
    pub saved_at: String,
    pub download_dir: PathBuf,
    pub shared_dir: PathBuf,
    pub uploads_dir: PathBuf,
    pub allow_uploads: bool,
    pub auto_accept: bool,
    pub hash_mode: HashMode,
    pub target_ip: String,
    pub target_port: u16,
    pub server_port: u16,
}

impl SettingsSnapshot {
    pub fn now_timestamp() -> String {
        Local::now().format("%Y-%m-%d %H:%M:%S").to_string()
    }
}

/// Returns the persistent per-user config directory for TShare backups.
pub fn config_dir() -> PathBuf {
    #[cfg(target_os = "windows")]
    let base = std::env::var("APPDATA")
        .or_else(|_| std::env::var("USERPROFILE"))
        .unwrap_or_else(|_| ".".to_string());

    #[cfg(not(target_os = "windows"))]
    let base = std::env::var("XDG_CONFIG_HOME").unwrap_or_else(|_| {
        let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
        format!("{}/.config", home)
    });

    let dir = PathBuf::from(base).join("tshare");
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn backup_file_path() -> PathBuf {
    config_dir().join("tshare_settings_backup.json")
}

pub fn dirty_lock_path() -> PathBuf {
    config_dir().join("tshare_session_dirty.lock")
}

/// Atomically writes a settings backup to disk (write .tmp -> sync -> rename).
/// Safe against mid-run crashes or forced termination.
pub fn save_backup_to(path: &Path, snapshot: &SettingsSnapshot) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp_path = path.with_extension("json.tmp");
    let json = serde_json::to_string_pretty(snapshot)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;

    {
        let mut f = File::create(&tmp_path)?;
        f.write_all(json.as_bytes())?;
        f.sync_all()?;
    }

    // On Windows, rename over an existing file may fail if target exists
    #[cfg(target_os = "windows")]
    if path.exists() {
        let _ = fs::remove_file(path);
    }

    fs::rename(&tmp_path, path)?;
    Ok(())
}

pub fn save_backup(snapshot: &SettingsSnapshot) -> io::Result<PathBuf> {
    let path = backup_file_path();
    save_backup_to(&path, snapshot)?;
    Ok(path)
}

pub fn load_backup_from(path: &Path) -> io::Result<SettingsSnapshot> {
    let content = fs::read_to_string(path)?;
    serde_json::from_str(&content).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
}

pub fn load_backup() -> io::Result<SettingsSnapshot> {
    load_backup_from(&backup_file_path())
}

pub fn mark_session_dirty(reason: &str) {
    let path = dirty_lock_path();
    let _ = fs::write(
        path,
        format!("{} | {}", SettingsSnapshot::now_timestamp(), reason),
    );
}

pub fn clear_session_dirty() {
    let path = dirty_lock_path();
    if path.exists() {
        let _ = fs::remove_file(path);
    }
}

pub fn is_session_dirty() -> bool {
    dirty_lock_path().is_file()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn atomic_backup_and_restore_roundtrip() {
        let dir = std::env::temp_dir().join("tshare_backup_unit_test");
        let _ = fs::create_dir_all(&dir);
        let path = dir.join("backup.json");

        let snap = SettingsSnapshot {
            saved_at: "2026-12-21 10:45:00".into(),
            download_dir: PathBuf::from("/tmp/tshare_dl"),
            shared_dir: PathBuf::from("/tmp/tshare_shared"),
            uploads_dir: PathBuf::from("/tmp/tshare_uploads"),
            allow_uploads: true,
            auto_accept: false,
            hash_mode: HashMode::Sha256,
            target_ip: "192.168.1.50".into(),
            target_port: 50001,
            server_port: 52003,
        };

        save_backup_to(&path, &snap).expect("save backup");
        let loaded = load_backup_from(&path).expect("load backup");
        assert_eq!(loaded, snap);

        let _ = fs::remove_dir_all(&dir);
    }
}
