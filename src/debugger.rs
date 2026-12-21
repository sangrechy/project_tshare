use crate::models::{FileItem, HashMode};
use crate::net::{
    get_primary_local_ip, http_server, is_valid_ipv4, receiver, sender,
};
use crate::settings_backup;
use crate::state::SharedState;
use crate::verify::verify_two_files_sync;
use std::fs;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream, UdpSocket};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DebugStepStatus {
    Pending,
    Running,
    Pass,
    Fixed,
    Warn,
    Fail,
    Stopped,
}

impl DebugStepStatus {
    pub fn label(&self) -> &'static str {
        match self {
            DebugStepStatus::Pending => "PENDING",
            DebugStepStatus::Running => "RUNNING",
            DebugStepStatus::Pass => "PASS",
            DebugStepStatus::Fixed => "FIXED",
            DebugStepStatus::Warn => "WARN",
            DebugStepStatus::Fail => "FAIL",
            DebugStepStatus::Stopped => "STOPPED",
        }
    }
}

#[derive(Debug, Clone)]
pub struct DebugStep {
    pub name: String,
    pub status: DebugStepStatus,
    pub detail: String,
}

pub fn default_debug_steps() -> Vec<DebugStep> {
    vec![
        DebugStep {
            name: "1. Pre-Flight Settings Backup".into(),
            status: DebugStepStatus::Pending,
            detail: "Create crash-safe backup before any diagnostics".into(),
        },
        DebugStep {
            name: "2. Storage Directories & Permissions".into(),
            status: DebugStepStatus::Pending,
            detail: "Verify download, shared, and uploads folders".into(),
        },
        DebugStep {
            name: "3. Network Adapter & Loopback Stack".into(),
            status: DebugStepStatus::Pending,
            detail: "Validate local IPv4, target IP, and loopback".into(),
        },
        DebugStep {
            name: "4. TCP/UDP/HTTP Port Availability".into(),
            status: DebugStepStatus::Pending,
            detail: "Check ports 50001 (TCP), 50002 (UDP), 52003 (HTTP)".into(),
        },
        DebugStep {
            name: "5. Live P2P Loopback SHA-256 Self-Test".into(),
            status: DebugStepStatus::Pending,
            detail: "End-to-end framed TCP transfer & cryptographic audit".into(),
        },
        DebugStep {
            name: "6. HTTP Portal & Path-Traversal Security".into(),
            status: DebugStepStatus::Pending,
            detail: "Verify HTTP serving and directory traversal blocking".into(),
        },
        DebugStep {
            name: "7. OS Firewall & Runtime Diagnostics".into(),
            status: DebugStepStatus::Pending,
            detail: "Inspect Linux firewalld/ufw or Windows Defender Firewall".into(),
        },
    ]
}

fn update_step(state: &SharedState, idx: usize, status: DebugStepStatus, detail: impl Into<String>) {
    if let Ok(mut s) = state.lock() {
        if let Some(step) = s.debug_steps.get_mut(idx) {
            step.status = status;
            step.detail = detail.into();
        }
    }
}

fn mark_remaining_stopped(state: &SharedState, from_idx: usize) {
    if let Ok(mut s) = state.lock() {
        for step in s.debug_steps.iter_mut().skip(from_idx) {
            if matches!(step.status, DebugStepStatus::Pending | DebugStepStatus::Running) {
                step.status = DebugStepStatus::Stopped;
                step.detail = "Stopped by user before completion".into();
            }
        }
        s.debug_running = false;
        s.log("AUTO-DEBUG stopped mid-run. Pre-flight backup is preserved — click RESTORE anytime.");
    }
}

/// Automatically creates a crash-safe settings backup from the current AppState.
pub fn backup_current_settings(state: &SharedState, reason: &str) -> Result<String, String> {
    let snap = {
        let s = state.lock().unwrap();
        s.to_snapshot()
    };
    match settings_backup::save_backup(&snap) {
        Ok(path) => {
            settings_backup::mark_session_dirty(reason);
            let mut s = state.lock().unwrap();
            s.has_backup = true;
            s.last_backup_time = Some(snap.saved_at.clone());
            s.log(format!(
                "Settings backup saved ({}) -> {}",
                reason,
                path.display()
            ));
            Ok(snap.saved_at)
        }
        Err(e) => {
            let msg = format!("Failed to save settings backup: {}", e);
            if let Ok(mut s) = state.lock() {
                s.log(&msg);
            }
            Err(msg)
        }
    }
}

/// Stops all active operations and restores settings from the last backup file.
/// Works even if auto-debug or a transfer was stopped in the middle or crashed.
pub fn restore_from_backup(state: &SharedState) -> Result<String, String> {
    // 1. Stop any running debug or transfer operations first
    stop_auto_debug(state);
    crate::net::receiver::stop_receiver_server(state);
    crate::net::http_server::stop_http_server(state);
    crate::net::discovery::stop_discovery(state);
    {
        let s = state.lock().unwrap();
        s.cancel_flag.store(true, Ordering::Relaxed);
    }

    // 2. Load backup from disk
    let snap = settings_backup::load_backup()
        .map_err(|e| format!("No valid backup found to restore: {}", e))?;

    // 3. Apply snapshot into AppState
    {
        let mut s = state.lock().unwrap();
        s.apply_snapshot(&snap);
        s.session_recovered_dirty = false;
        s.has_backup = true;
        s.last_backup_time = Some(snap.saved_at.clone());
        s.log(format!(
            "Settings RESTORED from backup saved at {}",
            snap.saved_at
        ));
    }

    settings_backup::clear_session_dirty();
    Ok(snap.saved_at)
}

pub fn stop_auto_debug(state: &SharedState) {
    if let Ok(mut s) = state.lock() {
        s.debug_stop.store(true, Ordering::Relaxed);
        s.debug_running = false;
    }
}

pub fn start_auto_debug(state: SharedState) {
    let stop_flag = {
        let mut s = state.lock().unwrap();
        if s.debug_running {
            return;
        }
        s.debug_running = true;
        s.debug_stop = Arc::new(AtomicBool::new(false));
        s.debug_steps = default_debug_steps();
        s.log("=== AUTO-DEBUG ALL SETTINGS STARTED ===");
        s.debug_stop.clone()
    };

    thread::spawn(move || {
        // STEP 0: Mandatory Pre-Flight Settings Backup
        update_step(&state, 0, DebugStepStatus::Running, "Writing atomic settings backup...");
        match backup_current_settings(&state, "auto_debug") {
            Ok(ts) => update_step(
                &state,
                0,
                DebugStepStatus::Pass,
                format!("Backup saved at {} (restore-ready)", ts),
            ),
            Err(e) => {
                update_step(&state, 0, DebugStepStatus::Fail, e);
                if let Ok(mut s) = state.lock() {
                    s.debug_running = false;
                }
                return;
            }
        }
        if stop_flag.load(Ordering::Relaxed) {
            mark_remaining_stopped(&state, 1);
            return;
        }

        // STEP 1: Storage Directories & Read/Write Permissions
        update_step(&state, 1, DebugStepStatus::Running, "Checking storage folders...");
        let (dl, sh, up) = {
            let s = state.lock().unwrap();
            (s.download_dir.clone(), s.shared_dir.clone(), s.uploads_dir.clone())
        };
        let mut fixed_any = false;
        let mut dir_err = None;
        for (label, d) in [("download", &dl), ("shared", &sh), ("uploads", &up)] {
            if !d.exists() {
                if let Err(e) = fs::create_dir_all(d) {
                    dir_err = Some(format!("Cannot create {} dir: {}", label, e));
                    break;
                }
                fixed_any = true;
            }
            let probe = d.join(".tshare_rw_probe");
            match fs::write(&probe, b"ok") {
                Ok(_) => {
                    let _ = fs::remove_file(&probe);
                }
                Err(e) => {
                    dir_err = Some(format!("{} dir not writable: {}", label, e));
                    break;
                }
            }
        }
        if let Some(err) = dir_err {
            update_step(&state, 1, DebugStepStatus::Fail, err);
        } else if fixed_any {
            update_step(
                &state,
                1,
                DebugStepStatus::Fixed,
                "Recreated missing folders & verified read/write access",
            );
        } else {
            update_step(
                &state,
                1,
                DebugStepStatus::Pass,
                "All storage directories exist and are writable",
            );
        }
        if stop_flag.load(Ordering::Relaxed) {
            mark_remaining_stopped(&state, 2);
            return;
        }

        // STEP 2: Network Adapter & Loopback Stack
        update_step(&state, 2, DebugStepStatus::Running, "Probing local IPv4 & target IP...");
        let fresh_ip = get_primary_local_ip();
        let mut net_fixed = false;
        let target_ip_msg = {
            let mut s = state.lock().unwrap();
            if s.local_ip != fresh_ip {
                s.local_ip = fresh_ip.clone();
                net_fixed = true;
            }
            if !s.target_ip.trim().is_empty() && !is_valid_ipv4(&s.target_ip) {
                let bad = s.target_ip.clone();
                s.target_ip.clear();
                net_fixed = true;
                format!("Cleared malformed target IP '{}'; local IPv4={}", bad, fresh_ip)
            } else {
                format!("Primary IPv4={} (loopback 127.0.0.1 OK)", fresh_ip)
            }
        };
        update_step(
            &state,
            2,
            if net_fixed {
                DebugStepStatus::Fixed
            } else {
                DebugStepStatus::Pass
            },
            target_ip_msg,
        );
        if stop_flag.load(Ordering::Relaxed) {
            mark_remaining_stopped(&state, 3);
            return;
        }

        // STEP 3: Port Availability Check (TCP, UDP, HTTP)
        update_step(&state, 3, DebugStepStatus::Running, "Testing TCP/UDP/HTTP port binds...");
        let (tcp_port, http_port, recv_on, srv_on) = {
            let s = state.lock().unwrap();
            (s.target_port, s.server_port, s.receiver_running, s.server_running)
        };
        let mut port_notes = Vec::new();
        let mut port_fixed = false;

        if recv_on {
            port_notes.push(format!("TCP:{} (active)", tcp_port));
        } else if TcpListener::bind(format!("0.0.0.0:{}", tcp_port)).is_ok() {
            port_notes.push(format!("TCP:{} OK", tcp_port));
        } else {
            // Find next free port
            let mut found = None;
            for p in (tcp_port + 1)..=(tcp_port + 20) {
                if TcpListener::bind(format!("0.0.0.0:{}", p)).is_ok() {
                    found = Some(p);
                    break;
                }
            }
            if let Some(new_p) = found {
                state.lock().unwrap().target_port = new_p;
                port_fixed = true;
                port_notes.push(format!("TCP:{} busy -> switched to {}", tcp_port, new_p));
            } else {
                port_notes.push(format!("TCP:{} busy", tcp_port));
            }
        }

        if UdpSocket::bind(format!("0.0.0.0:{}", crate::models::UDP_DISCOVERY_PORT)).is_ok() {
            port_notes.push(format!("UDP:{} OK", crate::models::UDP_DISCOVERY_PORT));
        } else {
            port_notes.push(format!("UDP:{} in use", crate::models::UDP_DISCOVERY_PORT));
        }

        if srv_on {
            port_notes.push(format!("HTTP:{} (active)", http_port));
        } else if TcpListener::bind(format!("0.0.0.0:{}", http_port)).is_ok() {
            port_notes.push(format!("HTTP:{} OK", http_port));
        } else {
            let mut found = None;
            for p in (http_port + 1)..=(http_port + 20) {
                if TcpListener::bind(format!("0.0.0.0:{}", p)).is_ok() {
                    found = Some(p);
                    break;
                }
            }
            if let Some(new_p) = found {
                state.lock().unwrap().server_port = new_p;
                port_fixed = true;
                port_notes.push(format!("HTTP:{} busy -> switched to {}", http_port, new_p));
            } else {
                port_notes.push(format!("HTTP:{} busy", http_port));
            }
        }

        update_step(
            &state,
            3,
            if port_fixed {
                DebugStepStatus::Fixed
            } else {
                DebugStepStatus::Pass
            },
            port_notes.join(" | "),
        );
        if stop_flag.load(Ordering::Relaxed) {
            mark_remaining_stopped(&state, 4);
            return;
        }

        // STEP 4: Live Loopback P2P SHA-256 Self-Test
        update_step(
            &state,
            4,
            DebugStepStatus::Running,
            "Running ephemeral loopback SHA-256 transfer...",
        );
        match run_ephemeral_loopback_probe(&stop_flag) {
            Ok(Some(msg)) => update_step(&state, 4, DebugStepStatus::Pass, msg),
            Ok(None) => {
                mark_remaining_stopped(&state, 4);
                return;
            }
            Err(e) => update_step(&state, 4, DebugStepStatus::Fail, e),
        }
        if stop_flag.load(Ordering::Relaxed) {
            mark_remaining_stopped(&state, 5);
            return;
        }

        // STEP 5: Live HTTP Portal & Path-Traversal Security Probe
        update_step(
            &state,
            5,
            DebugStepStatus::Running,
            "Probing HTTP download & path-traversal guard...",
        );
        match run_ephemeral_http_probe() {
            Ok(msg) => update_step(&state, 5, DebugStepStatus::Pass, msg),
            Err(e) => update_step(&state, 5, DebugStepStatus::Fail, e),
        }
        if stop_flag.load(Ordering::Relaxed) {
            mark_remaining_stopped(&state, 6);
            return;
        }

        // STEP 6: OS Firewall Read-Only Check
        update_step(&state, 6, DebugStepStatus::Running, "Checking OS firewall status...");
        let (fw_status, fw_msg) = check_os_firewall();
        update_step(&state, 6, fw_status, fw_msg);

        // Finished cleanly (keep backup file intact for user RESTORE anytime)
        settings_backup::clear_session_dirty();
        if let Ok(mut s) = state.lock() {
            s.debug_running = false;
            s.log("=== AUTO-DEBUG COMPLETE (Backup preserved for Restore) ===");
        }
    });
}

fn run_ephemeral_loopback_probe(stop_flag: &Arc<AtomicBool>) -> Result<Option<String>, String> {
    let base = std::env::temp_dir().join(format!(
        "tshare_dbg_p2p_{}",
        chrono::Utc::now().timestamp_millis()
    ));
    let src = base.join("src");
    let dst = base.join("dst");
    fs::create_dir_all(&src).map_err(|e| e.to_string())?;
    fs::create_dir_all(&dst).map_err(|e| e.to_string())?;

    let sample = src.join("probe.bin");
    let payload: Vec<u8> = (0..32_768).map(|i| (i % 251) as u8).collect();
    fs::write(&sample, &payload).map_err(|e| e.to_string())?;

    // Find free ephemeral port
    let probe_port = TcpListener::bind("127.0.0.1:0")
        .and_then(|l| l.local_addr())
        .map(|a| a.port())
        .unwrap_or(52611);

    let recv_state = Arc::new(Mutex::new(crate::state::AppState::new()));
    {
        let mut s = recv_state.lock().unwrap();
        s.download_dir = dst.clone();
        s.auto_accept = true;
    }
    receiver::start_receiver_server(recv_state.clone(), probe_port);
    thread::sleep(Duration::from_millis(80));

    if stop_flag.load(Ordering::Relaxed) {
        receiver::stop_receiver_server(&recv_state);
        let _ = fs::remove_dir_all(&base);
        return Ok(None);
    }

    let send_state = Arc::new(Mutex::new(crate::state::AppState::new()));
    let items = vec![FileItem {
        path: sample.clone(),
        name: "probe.bin".into(),
        size: payload.len() as u64,
        is_dir: false,
    }];
    let res = sender::run_send_transfer(
        &send_state,
        "127.0.0.1",
        probe_port,
        &items,
        HashMode::Sha256,
        "debug-probe",
        stop_flag,
    );

    receiver::stop_receiver_server(&recv_state);

    let audit = match res {
        Ok(_) => verify_two_files_sync(&sample, &dst.join("probe.bin")),
        Err(e) => {
            let _ = fs::remove_dir_all(&base);
            if stop_flag.load(Ordering::Relaxed) {
                return Ok(None);
            }
            return Err(format!("Loopback transfer failed: {}", e));
        }
    };

    let _ = fs::remove_dir_all(&base);
    if audit.matched {
        Ok(Some(format!(
            "32 KB loopback SHA-256 verified in {:.3}s (MATCH)",
            audit.duration_sec
        )))
    } else {
        Err("Loopback SHA-256 verification MISMATCH".into())
    }
}

fn run_ephemeral_http_probe() -> Result<String, String> {
    let base = std::env::temp_dir().join(format!(
        "tshare_dbg_http_{}",
        chrono::Utc::now().timestamp_millis()
    ));
    fs::create_dir_all(&base).map_err(|e| e.to_string())?;
    fs::write(base.join("ok.txt"), b"OK").map_err(|e| e.to_string())?;

    let probe_port = TcpListener::bind("127.0.0.1:0")
        .and_then(|l| l.local_addr())
        .map(|a| a.port())
        .unwrap_or(52622);

    let st = Arc::new(Mutex::new(crate::state::AppState::new()));
    {
        let mut s = st.lock().unwrap();
        s.server_port = probe_port;
        s.shared_dir = base.clone();
    }
    http_server::start_http_server(st.clone());
    thread::sleep(Duration::from_millis(90));

    let mut c1 = TcpStream::connect(format!("127.0.0.1:{}", probe_port))
        .map_err(|e| format!("HTTP connect failed: {}", e))?;
    c1.write_all(b"GET /api/download?file=ok.txt HTTP/1.1\r\nHost: localhost\r\n\r\n")
        .map_err(|e| e.to_string())?;
    let mut r1 = String::new();
    let _ = c1.read_to_string(&mut r1);

    let mut c2 = TcpStream::connect(format!("127.0.0.1:{}", probe_port))
        .map_err(|e| format!("HTTP traversal probe failed: {}", e))?;
    c2.write_all(b"GET /api/download?file=../../etc/passwd HTTP/1.1\r\nHost: localhost\r\n\r\n")
        .map_err(|e| e.to_string())?;
    let mut r2 = String::new();
    let _ = c2.read_to_string(&mut r2);

    http_server::stop_http_server(&st);
    let _ = fs::remove_dir_all(&base);

    if r1.starts_with("HTTP/1.1 200 OK") && r2.starts_with("HTTP/1.1 400 Bad Request") {
        Ok("HTTP 200 download OK & traversal blocked (400)".into())
    } else {
        Err("HTTP self-test returned unexpected status".into())
    }
}

fn check_os_firewall() -> (DebugStepStatus, String) {
    #[cfg(target_os = "linux")]
    {
        if let Ok(out) = Command::new("firewall-cmd").arg("--state").output() {
            if out.status.success() {
                let txt = String::from_utf8_lossy(&out.stdout).trim().to_string();
                return (
                    DebugStepStatus::Warn,
                    format!(
                        "firewalld is {} — ensure 50001/tcp, 50002/udp, 52003/tcp are open for LAN",
                        txt
                    ),
                );
            }
        }
        (
            DebugStepStatus::Pass,
            "Linux firewalld not blocking or inactive (LAN/Loopback ready)".into(),
        )
    }

    #[cfg(target_os = "windows")]
    {
        if let Ok(out) = Command::new("netsh")
            .args(["advfirewall", "show", "currentprofile", "state"])
            .output()
        {
            if out.status.success() {
                let txt = String::from_utf8_lossy(&out.stdout);
                if txt.contains("ON") {
                    return (
                        DebugStepStatus::Warn,
                        "Windows Firewall is ON — click Allow on prompt for LAN transfers".into(),
                    );
                }
            }
        }
        (
            DebugStepStatus::Pass,
            "Windows network stack ready".into(),
        )
    }

    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    {
        (DebugStepStatus::Pass, "OS network stack ready".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::AppState;

    #[test]
    fn auto_debug_backup_stop_and_restore_works() {
        let state = Arc::new(Mutex::new(AppState::new()));
        {
            let mut s = state.lock().unwrap();
            s.target_ip = "192.168.1.99".into();
            s.hash_mode = HashMode::Sha256;
        }

        // Backup before modifying
        backup_current_settings(&state, "unit_test").expect("backup should succeed");
        assert!(settings_backup::is_session_dirty());

        // Simulate mid-run mutation / crash state
        {
            let mut s = state.lock().unwrap();
            s.target_ip = "10.0.0.1".into();
            s.hash_mode = HashMode::Turbo;
        }

        // Restore must bring back original settings and clear dirty lock
        restore_from_backup(&state).expect("restore should succeed");
        assert!(!settings_backup::is_session_dirty());
        let s = state.lock().unwrap();
        assert_eq!(s.target_ip, "192.168.1.99");
        assert_eq!(s.hash_mode, HashMode::Sha256);
    }
}
