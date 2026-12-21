use crate::models::AuditResult;
use crate::state::SharedState;
use sha2::{Digest, Sha256};
use std::fs::File;
use std::io::{self, Read};
use std::path::Path;
use std::thread;
use std::time::Instant;

pub fn calculate_file_sha256<F: FnMut(u64, u64)>(
    path: &Path,
    mut on_progress: F,
) -> io::Result<(String, u64)> {
    let mut file = File::open(path)?;
    let total = file.metadata()?.len();
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 512 * 1024];
    let mut read_total = 0u64;

    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
        read_total += n as u64;
        on_progress(read_total, total);
    }

    let digest = hasher.finalize();
    let hex: String = digest.iter().map(|b| format!("{:02x}", b)).collect();
    Ok((hex, total))
}

pub fn verify_two_files_sync(orig: &Path, recv: &Path) -> AuditResult {
    if !orig.exists() {
        return AuditResult::err(format!("Original file not found: {}", orig.display()));
    }
    if !recv.exists() {
        return AuditResult::err(format!("Received file not found: {}", recv.display()));
    }

    let start = Instant::now();
    let (orig_hash, orig_size) = match calculate_file_sha256(orig, |_, _| {}) {
        Ok(v) => v,
        Err(e) => return AuditResult::err(format!("Error hashing original file: {}", e)),
    };
    let (recv_hash, recv_size) = match calculate_file_sha256(recv, |_, _| {}) {
        Ok(v) => v,
        Err(e) => return AuditResult::err(format!("Error hashing received file: {}", e)),
    };

    let matched = orig_hash == recv_hash;
    AuditResult {
        success: true,
        matched,
        status: if matched { "MATCH" } else { "MISMATCH" }.to_string(),
        original_name: orig
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("Original")
            .to_string(),
        original_hash: orig_hash,
        original_size: orig_size,
        received_name: recv
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("Received")
            .to_string(),
        received_hash: recv_hash,
        received_size: recv_size,
        duration_sec: start.elapsed().as_secs_f64(),
        error: None,
    }
}

pub fn spawn_verify(state: SharedState, orig_path: String, recv_path: String) {
    {
        let mut s = state.lock().unwrap();
        if s.verify_running {
            return;
        }
        s.verify_running = true;
        s.verify_progress = 0.0;
        s.verify_result = None;
        s.log(format!(
            "Starting SHA-256 audit: {} vs {}",
            orig_path, recv_path
        ));
    }

    thread::spawn(move || {
        let orig = Path::new(&orig_path);
        let recv = Path::new(&recv_path);

        if !orig.exists() || !recv.exists() {
            let res = verify_two_files_sync(orig, recv);
            let mut s = state.lock().unwrap();
            s.verify_running = false;
            s.verify_progress = 1.0;
            s.verify_result = Some(res);
            return;
        }

        let start = Instant::now();
        let state_p1 = state.clone();
        let res1 = calculate_file_sha256(orig, move |done, total| {
            if total > 0 {
                if let Ok(mut s) = state_p1.lock() {
                    s.verify_progress = (done as f32 / total as f32) * 0.5;
                }
            }
        });

        let (orig_hash, orig_size) = match res1 {
            Ok(v) => v,
            Err(e) => {
                let mut s = state.lock().unwrap();
                s.verify_running = false;
                s.verify_result = Some(AuditResult::err(format!("Original read error: {}", e)));
                return;
            }
        };

        let state_p2 = state.clone();
        let res2 = calculate_file_sha256(recv, move |done, total| {
            if total > 0 {
                if let Ok(mut s) = state_p2.lock() {
                    s.verify_progress = 0.5 + (done as f32 / total as f32) * 0.5;
                }
            }
        });

        let (recv_hash, recv_size) = match res2 {
            Ok(v) => v,
            Err(e) => {
                let mut s = state.lock().unwrap();
                s.verify_running = false;
                s.verify_result = Some(AuditResult::err(format!("Received read error: {}", e)));
                return;
            }
        };

        let matched = orig_hash == recv_hash;
        let duration = start.elapsed().as_secs_f64();
        let result = AuditResult {
            success: true,
            matched,
            status: if matched { "MATCH" } else { "MISMATCH" }.to_string(),
            original_name: orig
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("Original")
                .to_string(),
            original_hash: orig_hash,
            original_size: orig_size,
            received_name: recv
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("Received")
                .to_string(),
            received_hash: recv_hash,
            received_size: recv_size,
            duration_sec: duration,
            error: None,
        };

        let mut s = state.lock().unwrap();
        s.log(format!(
            "SHA-256 Audit complete: {} ({:.3}s)",
            result.status, duration
        ));
        s.verify_progress = 1.0;
        s.verify_running = false;
        s.verify_result = Some(result);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pairwise_sha256_matches_and_mismatches() {
        let dir = std::env::temp_dir().join("tshare_verify_unit_test");
        let _ = std::fs::create_dir_all(&dir);
        let a = dir.join("a.txt");
        let b = dir.join("b.txt");
        let c = dir.join("c.txt");
        std::fs::write(&a, b"identical payload data").unwrap();
        std::fs::write(&b, b"identical payload data").unwrap();
        std::fs::write(&c, b"corrupted payload data").unwrap();

        let r1 = verify_two_files_sync(&a, &b);
        assert!(r1.success && r1.matched);
        assert_eq!(r1.original_hash, r1.received_hash);

        let r2 = verify_two_files_sync(&a, &c);
        assert!(r2.success && !r2.matched);
        assert_ne!(r2.original_hash, r2.received_hash);

        let _ = std::fs::remove_dir_all(&dir);
    }
}
