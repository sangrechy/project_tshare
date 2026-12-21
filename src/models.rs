use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::mpsc;
use std::time::Instant;

pub const TCP_TRANSFER_PORT: u16 = 50001;
pub const UDP_DISCOVERY_PORT: u16 = 50002;
pub const HTTP_PORTAL_PORT: u16 = 52003;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppTab {
    Share,
    Server,
    Verify,
    Debug,
    Settings,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransferAction {
    Send,
    Receive,
}

impl TransferAction {
    pub fn as_str(&self) -> &'static str {
        match self {
            TransferAction::Send => "SEND",
            TransferAction::Receive => "RECEIVE",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectionMedium {
    Wifi,
    Ethernet,
    Ble,
}

impl ConnectionMedium {
    pub fn as_str(&self) -> &'static str {
        match self {
            ConnectionMedium::Wifi => "WIFI",
            ConnectionMedium::Ethernet => "ETHERNET",
            ConnectionMedium::Ble => "BLE",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HashMode {
    Crc32,
    Sha256,
    Turbo,
}

impl HashMode {
    pub fn as_wire_str(&self) -> &'static str {
        match self {
            HashMode::Crc32 => "crc32",
            HashMode::Sha256 => "sha256",
            HashMode::Turbo => "none",
        }
    }

    pub fn from_wire_str(s: &str) -> Self {
        match s.to_ascii_lowercase().as_str() {
            "sha256" => HashMode::Sha256,
            "none" | "turbo" => HashMode::Turbo,
            _ => HashMode::Crc32,
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            HashMode::Crc32 => "CRC32 (FAST)",
            HashMode::Sha256 => "SHA-256 (STRICT)",
            HashMode::Turbo => "TURBO (RAW)",
        }
    }
}

#[derive(Debug, Clone)]
pub struct FileItem {
    pub path: PathBuf,
    pub name: String,
    pub size: u64,
    pub is_dir: bool,
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct PeerDevice {
    pub id: String,
    pub name: String,
    pub ip: String,
    pub port: u16,
    pub medium: String,
    pub last_seen: Instant,
}

#[derive(Debug)]
pub struct ManifestOffer {
    pub peer_name: String,
    pub peer_ip: String,
    pub hash_mode: String,
    pub total_files: usize,
    pub total_bytes: u64,
    pub decision_tx: Option<mpsc::Sender<bool>>,
}

impl ManifestOffer {
    pub fn respond(&mut self, accept: bool) {
        if let Some(tx) = self.decision_tx.take() {
            let _ = tx.send(accept);
        }
    }
}

#[derive(Debug, Clone)]
pub struct AuditResult {
    pub success: bool,
    pub matched: bool,
    pub status: String,
    pub original_name: String,
    pub original_hash: String,
    pub original_size: u64,
    pub received_name: String,
    pub received_hash: String,
    pub received_size: u64,
    pub duration_sec: f64,
    pub error: Option<String>,
}

impl AuditResult {
    pub fn err(msg: impl Into<String>) -> Self {
        Self {
            success: false,
            matched: false,
            status: "ERROR".to_string(),
            original_name: String::new(),
            original_hash: String::new(),
            original_size: 0,
            received_name: String::new(),
            received_hash: String::new(),
            received_size: 0,
            duration_sec: 0.0,
            error: Some(msg.into()),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransferStatus {
    Idle,
    Listening,
    Connecting,
    Negotiating,
    Streaming,
    Completed,
    Cancelled,
    Error,
}

impl TransferStatus {
    pub fn label(&self) -> &'static str {
        match self {
            TransferStatus::Idle => "IDLE",
            TransferStatus::Listening => "LISTENING",
            TransferStatus::Connecting => "CONNECTING",
            TransferStatus::Negotiating => "NEGOTIATING",
            TransferStatus::Streaming => "STREAMING",
            TransferStatus::Completed => "COMPLETED",
            TransferStatus::Cancelled => "CANCELLED",
            TransferStatus::Error => "ERROR",
        }
    }

    pub fn is_active(&self) -> bool {
        matches!(
            self,
            TransferStatus::Connecting | TransferStatus::Negotiating | TransferStatus::Streaming
        )
    }
}
