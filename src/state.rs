use crate::debugger::{default_debug_steps, DebugStep};
use crate::models::{
    AuditResult, ConnectionMedium, FileItem, HashMode, ManifestOffer, PeerDevice, TransferAction,
    TransferStatus, HTTP_PORTAL_PORT, TCP_TRANSFER_PORT,
};
use crate::net::{
    default_download_dir, default_shared_dir, default_uploads_dir, get_hostname,
    get_primary_local_ip,
};
use crate::settings_backup::{self, SettingsSnapshot};
use chrono::Local;
use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

pub type SharedState = Arc<Mutex<AppState>>;

pub struct AppState {
    pub hostname: String,
    pub local_ip: String,

    // P2P Sharing state
    pub action: TransferAction,
    pub medium: ConnectionMedium,
    pub hash_mode: HashMode,
    pub auto_accept: bool,
    pub target_ip: String,
    pub target_port: u16,
    pub staged_files: Vec<FileItem>,

    // Transfer telemetry
    pub status: TransferStatus,
    pub peer_name: String,
    pub current_file_index: usize,
    pub total_files: usize,
    pub current_file_name: String,
    pub transferred_bytes: u64,
    pub total_bytes: u64,
    pub speed_mbps: f64,
    pub eta_seconds: u64,
    pub error_message: Option<String>,
    pub cancel_flag: Arc<AtomicBool>,

    // Receiver state
    pub receiver_running: bool,
    pub receiver_stop: Arc<AtomicBool>,
    pub pending_offer: Option<ManifestOffer>,

    // Peer discovery state
    pub discovery_running: bool,
    pub discovery_stop: Arc<AtomicBool>,
    pub peers: Vec<PeerDevice>,

    // LAN HTTP Server state
    pub server_running: bool,
    pub server_stop: Arc<AtomicBool>,
    pub server_port: u16,
    pub shared_dir: PathBuf,
    pub uploads_dir: PathBuf,
    pub allow_uploads: bool,
    pub hosted_files: Vec<FileItem>,

    // Download directory
    pub download_dir: PathBuf,

    // Verify state
    pub verify_original: String,
    pub verify_received: String,
    pub verify_running: bool,
    pub verify_progress: f32,
    pub verify_result: Option<AuditResult>,

    // Auto-Debugger & Settings Backup state
    pub debug_running: bool,
    pub debug_stop: Arc<AtomicBool>,
    pub debug_steps: Vec<DebugStep>,
    pub has_backup: bool,
    pub last_backup_time: Option<String>,
    pub session_recovered_dirty: bool,

    // Terminal logs
    pub logs: VecDeque<String>,
}

impl AppState {
    pub fn new() -> Self {
        let shared_dir = default_shared_dir();
        let uploads_dir = default_uploads_dir();
        let download_dir = default_download_dir();
        let existing_backup = settings_backup::load_backup().ok();
        let has_backup = existing_backup.is_some();
        let last_backup_time = existing_backup.as_ref().map(|b| b.saved_at.clone());
        let dirty = settings_backup::is_session_dirty();

        let mut s = Self {
            hostname: get_hostname(),
            local_ip: get_primary_local_ip(),
            action: TransferAction::Send,
            medium: ConnectionMedium::Wifi,
            hash_mode: HashMode::Crc32,
            auto_accept: false,
            target_ip: String::new(),
            target_port: TCP_TRANSFER_PORT,
            staged_files: Vec::new(),
            status: TransferStatus::Idle,
            peer_name: "NONE".to_string(),
            current_file_index: 0,
            total_files: 0,
            current_file_name: String::new(),
            transferred_bytes: 0,
            total_bytes: 0,
            speed_mbps: 0.0,
            eta_seconds: 0,
            error_message: None,
            cancel_flag: Arc::new(AtomicBool::new(false)),
            receiver_running: false,
            receiver_stop: Arc::new(AtomicBool::new(false)),
            pending_offer: None,
            discovery_running: false,
            discovery_stop: Arc::new(AtomicBool::new(false)),
            peers: Vec::new(),
            server_running: false,
            server_stop: Arc::new(AtomicBool::new(false)),
            server_port: HTTP_PORTAL_PORT,
            shared_dir,
            uploads_dir,
            allow_uploads: true,
            hosted_files: Vec::new(),
            download_dir,
            verify_original: String::new(),
            verify_received: String::new(),
            verify_running: false,
            verify_progress: 0.0,
            verify_result: None,
            debug_running: false,
            debug_stop: Arc::new(AtomicBool::new(false)),
            debug_steps: default_debug_steps(),
            has_backup,
            last_backup_time,
            session_recovered_dirty: dirty && has_backup,
            logs: VecDeque::with_capacity(512),
        };
        s.refresh_hosted_files();
        s.log(format!(
            "TShare Native Engine ready — host={} ip={}",
            s.hostname, s.local_ip
        ));
        if s.session_recovered_dirty {
            s.log(
                "NOTICE: Previous session stopped mid-run — settings backup is available (click RESTORE BACKUP).",
            );
        }
        s
    }

    pub fn to_snapshot(&self) -> SettingsSnapshot {
        SettingsSnapshot {
            saved_at: SettingsSnapshot::now_timestamp(),
            download_dir: self.download_dir.clone(),
            shared_dir: self.shared_dir.clone(),
            uploads_dir: self.uploads_dir.clone(),
            allow_uploads: self.allow_uploads,
            auto_accept: self.auto_accept,
            hash_mode: self.hash_mode,
            target_ip: self.target_ip.clone(),
            target_port: self.target_port,
            server_port: self.server_port,
        }
    }

    pub fn apply_snapshot(&mut self, snap: &SettingsSnapshot) {
        self.download_dir = snap.download_dir.clone();
        self.shared_dir = snap.shared_dir.clone();
        self.uploads_dir = snap.uploads_dir.clone();
        self.allow_uploads = snap.allow_uploads;
        self.auto_accept = snap.auto_accept;
        self.hash_mode = snap.hash_mode;
        self.target_ip = snap.target_ip.clone();
        self.target_port = snap.target_port;
        self.server_port = snap.server_port;
        self.refresh_hosted_files();
    }

    pub fn log(&mut self, msg: impl Into<String>) {
        let ts = Local::now().format("%H:%M:%S");
        self.logs.push_back(format!("{}  {}", ts, msg.into()));
        while self.logs.len() > 500 {
            self.logs.pop_front();
        }
    }

    pub fn portal_url(&self) -> String {
        format!("http://{}:{}", self.local_ip, self.server_port)
    }

    pub fn progress_fraction(&self) -> f32 {
        if self.total_bytes == 0 {
            return 0.0;
        }
        (self.transferred_bytes as f64 / self.total_bytes as f64).clamp(0.0, 1.0) as f32
    }

    pub fn add_path(&mut self, path: PathBuf) -> bool {
        if !path.exists() {
            return false;
        }
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("item")
            .to_string();
        let is_dir = path.is_dir();
        let size = if is_dir {
            dir_size(&path)
        } else {
            std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0)
        };
        self.staged_files.push(FileItem {
            path,
            name,
            size,
            is_dir,
        });
        true
    }

    pub fn add_sample_file(&mut self) {
        let sample_path = std::env::temp_dir().join("tshare_sample_payload.txt");
        if !sample_path.exists() {
            let mut body = String::from(
                "=== TSHARE NATIVE RUST SAMPLE PAYLOAD ===\nHigh-speed P2P transfer test block.\n",
            );
            for i in 0..2000 {
                body.push_str(&format!(
                    "BLOCK-{:04} 0123456789 ABCDEFGHIJKLMNOPQRSTUVWXYZ\n",
                    i
                ));
            }
            let _ = std::fs::write(&sample_path, body);
        }
        if self.add_path(sample_path.clone()) {
            self.log(format!("Staged sample file: {}", sample_path.display()));
        }
    }

    pub fn refresh_hosted_files(&mut self) {
        self.hosted_files.clear();
        if let Ok(entries) = std::fs::read_dir(&self.shared_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_file() {
                    let name = path
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("file")
                        .to_string();
                    let size = entry.metadata().map(|m| m.len()).unwrap_or(0);
                    self.hosted_files.push(FileItem {
                        path,
                        name,
                        size,
                        is_dir: false,
                    });
                }
            }
        }
        self.hosted_files.sort_by(|a, b| a.name.cmp(&b.name));
    }
}

fn dir_size(path: &Path) -> u64 {
    let mut total = 0u64;
    if let Ok(entries) = std::fs::read_dir(path) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_file() {
                total += entry.metadata().map(|m| m.len()).unwrap_or(0);
            } else if p.is_dir() {
                total += dir_size(&p);
            }
        }
    }
    total
}
