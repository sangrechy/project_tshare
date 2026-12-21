pub mod discovery;
pub mod http_server;
pub mod protocol;
pub mod receiver;
pub mod sender;

use std::net::{Ipv4Addr, UdpSocket};
use std::path::PathBuf;

/// Returns the primary local IPv4 address using a non-transmitting UDP route probe.
pub fn get_primary_local_ip() -> String {
    if let Ok(socket) = UdpSocket::bind("0.0.0.0:0") {
        if socket.connect("8.8.8.8:80").is_ok() {
            if let Ok(addr) = socket.local_addr() {
                let ip = addr.ip().to_string();
                if ip != "0.0.0.0" && !ip.starts_with("127.") {
                    return ip;
                }
            }
        }
    }
    "127.0.0.1".to_string()
}

/// Validates whether the given string is a syntactically valid IPv4 address.
pub fn is_valid_ipv4(ip: &str) -> bool {
    ip.trim().parse::<Ipv4Addr>().is_ok()
}

/// Returns the local machine hostname.
pub fn get_hostname() -> String {
    if let Ok(name) = std::env::var("HOSTNAME") {
        if !name.trim().is_empty() {
            return name.trim().to_string();
        }
    }
    if let Ok(name) = std::env::var("COMPUTERNAME") {
        if !name.trim().is_empty() {
            return name.trim().to_string();
        }
    }
    if let Ok(content) = std::fs::read_to_string("/etc/hostname") {
        let trimmed = content.trim();
        if !trimmed.is_empty() {
            return trimmed.to_string();
        }
    }
    "tshare-node".to_string()
}

/// Returns the default user Downloads/TShare directory.
pub fn default_download_dir() -> PathBuf {
    let home = std::env::var("HOME")
        .or_else(|_| std::env::var("USERPROFILE"))
        .unwrap_or_else(|_| ".".to_string());
    let dir = PathBuf::from(home).join("Downloads").join("TShare");
    let _ = std::fs::create_dir_all(&dir);
    dir
}

pub fn default_shared_dir() -> PathBuf {
    let home = std::env::var("HOME")
        .or_else(|_| std::env::var("USERPROFILE"))
        .unwrap_or_else(|_| ".".to_string());
    let dir = PathBuf::from(home).join("Downloads").join("TShare_Shared");
    let _ = std::fs::create_dir_all(&dir);
    dir
}

pub fn default_uploads_dir() -> PathBuf {
    let home = std::env::var("HOME")
        .or_else(|_| std::env::var("USERPROFILE"))
        .unwrap_or_else(|_| ".".to_string());
    let dir = PathBuf::from(home).join("Downloads").join("TShare_Uploads");
    let _ = std::fs::create_dir_all(&dir);
    dir
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ipv4_validation_works() {
        assert!(is_valid_ipv4("127.0.0.1"));
        assert!(is_valid_ipv4("192.168.1.42"));
        assert!(is_valid_ipv4("  10.0.0.1  "));
        assert!(!is_valid_ipv4(""));
        assert!(!is_valid_ipv4("256.0.0.1"));
        assert!(!is_valid_ipv4("localhost"));
        assert!(!is_valid_ipv4("::1"));
    }
}
