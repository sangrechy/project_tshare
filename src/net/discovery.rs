use crate::models::{PeerDevice, UDP_DISCOVERY_PORT};
use crate::state::SharedState;
use serde_json::json;
use std::collections::HashMap;
use std::net::UdpSocket;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

pub fn start_discovery(state: SharedState) {
    let (stop_flag, hostname, tcp_port) = {
        let mut s = state.lock().unwrap();
        if s.discovery_running {
            return;
        }
        s.discovery_running = true;
        s.discovery_stop = Arc::new(AtomicBool::new(false));
        s.peers.clear();
        s.log(format!(
            "UDP peer discovery started on port {}",
            UDP_DISCOVERY_PORT
        ));
        (s.discovery_stop.clone(), s.hostname.clone(), s.target_port)
    };

    thread::spawn(move || {
        let socket = match UdpSocket::bind(format!("0.0.0.0:{}", UDP_DISCOVERY_PORT)) {
            Ok(sock) => sock,
            Err(e) => {
                if let Ok(mut s) = state.lock() {
                    s.log(format!("UDP discovery bind warning: {}", e));
                    s.discovery_running = false;
                }
                return;
            }
        };

        let _ = socket.set_broadcast(true);
        let _ = socket.set_read_timeout(Some(Duration::from_millis(250)));

        let beacon = json!({
            "magic": "TSHR",
            "version": 4,
            "hostname": hostname,
            "port": tcp_port,
            "os": std::env::consts::OS,
        })
        .to_string();

        let targets = [
            format!("255.255.255.255:{}", UDP_DISCOVERY_PORT),
            format!("192.168.123.255:{}", UDP_DISCOVERY_PORT),
            format!("169.254.255.255:{}", UDP_DISCOVERY_PORT),
        ];

        let mut peers_map: HashMap<String, PeerDevice> = HashMap::new();
        let mut last_broadcast = Instant::now() - Duration::from_secs(10);
        let mut buf = [0u8; 2048];

        while !stop_flag.load(Ordering::Relaxed) {
            if last_broadcast.elapsed() >= Duration::from_millis(2500) {
                for t in &targets {
                    let _ = socket.send_to(beacon.as_bytes(), t);
                }
                last_broadcast = Instant::now();

                // Prune stale peers (>10s)
                let before = peers_map.len();
                peers_map.retain(|_, p| p.last_seen.elapsed() <= Duration::from_secs(10));
                if peers_map.len() != before {
                    if let Ok(mut s) = state.lock() {
                        s.peers = peers_map.values().cloned().collect();
                    }
                }
            }

            if let Ok((len, addr)) = socket.recv_from(&mut buf) {
                if let Ok(text) = std::str::from_utf8(&buf[..len]) {
                    if let Ok(val) = serde_json::from_str::<serde_json::Value>(text) {
                        if val.get("magic").and_then(|v| v.as_str()) != Some("TSHR") {
                            continue;
                        }
                        let peer_name = val
                            .get("hostname")
                            .and_then(|v| v.as_str())
                            .unwrap_or("Peer")
                            .to_string();
                        let peer_port = val
                            .get("port")
                            .and_then(|v| v.as_u64())
                            .unwrap_or(tcp_port as u64) as u16;

                        // Filter out self-broadcasts
                        if peer_name == hostname && peer_port == tcp_port {
                            continue;
                        }

                        let ip = addr.ip().to_string();
                        let medium = if ip.starts_with("192.168.123.") || ip.starts_with("169.254.")
                        {
                            "ETHERNET"
                        } else {
                            "WIFI"
                        };

                        let id = format!("{}:{}", ip, peer_port);
                        peers_map.insert(
                            id.clone(),
                            PeerDevice {
                                id,
                                name: peer_name,
                                ip,
                                port: peer_port,
                                medium: medium.to_string(),
                                last_seen: Instant::now(),
                            },
                        );

                        if let Ok(mut s) = state.lock() {
                            s.peers = peers_map.values().cloned().collect();
                        }
                    }
                }
            }
        }

        if let Ok(mut s) = state.lock() {
            s.discovery_running = false;
            s.log("UDP peer discovery stopped");
        }
    });
}

pub fn stop_discovery(state: &SharedState) {
    if let Ok(mut s) = state.lock() {
        s.discovery_stop.store(true, Ordering::Relaxed);
        s.discovery_running = false;
    }
}
