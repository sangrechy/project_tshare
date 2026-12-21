use crate::models::{HashMode, ManifestOffer, TransferStatus};
use crate::net::protocol::{
    compute_block_checksum, decode_block_header, read_frame, write_json_frame, BLOCK_HEADER_SIZE,
    MSG_ACCEPT, MSG_BLOCK, MSG_CANCEL, MSG_FILE_DONE, MSG_FILE_DONE_ACK, MSG_HELLO, MSG_HELLO_ACK,
    MSG_MANIFEST, MSG_SESSION_DONE,
};
use crate::state::SharedState;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::fs::File;
use std::io::{self, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc};
use std::thread;
use std::time::{Duration, Instant};

/// Sanitizes a relative path sent by a remote peer to prevent directory traversal.
fn sanitize_rel_path(rel: &str) -> PathBuf {
    let mut clean = PathBuf::new();
    for comp in Path::new(rel).components() {
        if let Component::Normal(c) = comp {
            clean.push(c);
        }
    }
    if clean.as_os_str().is_empty() {
        clean.push("received_file.bin");
    }
    clean
}

pub fn start_receiver_server(state: SharedState, port: u16) {
    let stop_flag = {
        let mut s = state.lock().unwrap();
        if s.receiver_running {
            return;
        }
        s.receiver_stop = Arc::new(AtomicBool::new(false));
        s.receiver_running = true;
        s.status = TransferStatus::Listening;
        s.log(format!("Receiver listening on TCP port {}", port));
        s.receiver_stop.clone()
    };

    thread::spawn(move || {
        let listener = match TcpListener::bind(format!("0.0.0.0:{}", port)) {
            Ok(l) => l,
            Err(e) => {
                if let Ok(mut s) = state.lock() {
                    s.receiver_running = false;
                    s.status = TransferStatus::Error;
                    s.error_message = Some(format!("Receiver bind error: {}", e));
                    s.log(format!("Failed to bind receiver on port {}: {}", port, e));
                }
                return;
            }
        };

        let _ = listener.set_nonblocking(true);

        while !stop_flag.load(Ordering::Relaxed) {
            match listener.accept() {
                Ok((stream, _)) => {
                    let st = state.clone();
                    if let Err(e) = handle_incoming_peer(stream, &st) {
                        if let Ok(mut s) = st.lock() {
                            if s.status != TransferStatus::Cancelled {
                                s.status = TransferStatus::Error;
                                s.error_message = Some(e.to_string());
                                s.log(format!("Receiver session error: {}", e));
                            }
                        }
                    }
                }
                Err(ref e) if e.kind() == io::ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(50));
                }
                Err(_) => {
                    thread::sleep(Duration::from_millis(100));
                }
            }
        }

        if let Ok(mut s) = state.lock() {
            s.receiver_running = false;
            if s.status == TransferStatus::Listening {
                s.status = TransferStatus::Idle;
            }
            s.pending_offer = None;
            s.log("Receiver server stopped");
        }
    });
}

pub fn stop_receiver_server(state: &SharedState) {
    if let Ok(mut s) = state.lock() {
        s.receiver_stop.store(true, Ordering::Relaxed);
        s.cancel_flag.store(true, Ordering::Relaxed);
        if let Some(mut offer) = s.pending_offer.take() {
            offer.respond(false);
        }
        s.receiver_running = false;
    }
}

fn handle_incoming_peer(mut stream: TcpStream, state: &SharedState) -> io::Result<()> {
    let _ = stream.set_nonblocking(false);
    let _ = stream.set_read_timeout(Some(Duration::from_secs(30)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(30)));

    let peer_ip = stream
        .peer_addr()
        .map(|a| a.ip().to_string())
        .unwrap_or_else(|_| "unknown".to_string());

    let (hostname, download_dir, auto_accept, cancel_flag) = {
        let mut s = state.lock().unwrap();
        s.cancel_flag = Arc::new(AtomicBool::new(false));
        s.log(format!("Incoming TCP connection from {}", peer_ip));
        (
            s.hostname.clone(),
            s.download_dir.clone(),
            s.auto_accept,
            s.cancel_flag.clone(),
        )
    };

    let staging_dir = download_dir.join(".tshare_staging");
    let _ = std::fs::create_dir_all(&staging_dir);

    let mut hash_mode = HashMode::Crc32;
    let mut peer_name = "Sender".to_string();
    let mut manifest_map: HashMap<u64, String> = HashMap::new();
    let mut total_files: usize = 0;
    let mut total_bytes: u64 = 0;
    let mut recv_bytes: u64 = 0;

    let mut current_file_id: Option<u64> = None;
    let mut current_file: Option<File> = None;
    let mut current_staging_path: Option<PathBuf> = None;
    let mut current_final_path: Option<PathBuf> = None;

    let mut session_start = Instant::now();
    let mut last_tick = Instant::now();
    let mut last_bytes: u64 = 0;

    loop {
        if cancel_flag.load(Ordering::Relaxed) {
            return Err(io::Error::new(io::ErrorKind::Interrupted, "Cancelled"));
        }

        let (hdr, payload) = match read_frame(&mut stream) {
            Ok(frame) => frame,
            Err(e) if e.kind() == io::ErrorKind::UnexpectedEof => break,
            Err(e) => return Err(e),
        };

        match hdr.msg_type {
            MSG_HELLO => {
                let val: Value = serde_json::from_slice(&payload)
                    .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
                peer_name = val
                    .get("hostname")
                    .and_then(|v| v.as_str())
                    .unwrap_or("Sender")
                    .to_string();
                if let Some(hm) = val.get("hash_mode").and_then(|v| v.as_str()) {
                    hash_mode = HashMode::from_wire_str(hm);
                }

                if let Ok(mut s) = state.lock() {
                    s.peer_name = peer_name.clone();
                    s.log(format!(
                        "Handshake from {} ({}) [mode: {}]",
                        peer_name,
                        peer_ip,
                        hash_mode.label()
                    ));
                }

                write_json_frame(
                    &mut stream,
                    MSG_HELLO_ACK,
                    hdr.session_id,
                    &json!({
                        "accepted": true,
                        "name": hostname,
                    }),
                )?;
            }
            MSG_MANIFEST => {
                let val: Value = serde_json::from_slice(&payload)
                    .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
                if let Some(hm) = val.get("hash_mode").and_then(|v| v.as_str()) {
                    hash_mode = HashMode::from_wire_str(hm);
                }
                total_files = val.get("total_files").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
                total_bytes = val.get("total_bytes").and_then(|v| v.as_u64()).unwrap_or(0);
                recv_bytes = 0;
                manifest_map.clear();

                if let Some(arr) = val.get("files").and_then(|v| v.as_array()) {
                    for f in arr {
                        let id = f.get("id").and_then(|v| v.as_u64()).unwrap_or(0);
                        let rel = f
                            .get("rel_path")
                            .and_then(|v| v.as_str())
                            .unwrap_or("file.bin")
                            .to_string();
                        manifest_map.insert(id, rel);
                    }
                }

                let accepted = if auto_accept {
                    true
                } else {
                    let (tx, rx) = mpsc::channel::<bool>();
                    {
                        let mut s = state.lock().unwrap();
                        s.status = TransferStatus::Negotiating;
                        s.total_files = total_files;
                        s.total_bytes = total_bytes;
                        s.transferred_bytes = 0;
                        s.pending_offer = Some(ManifestOffer {
                            peer_name: peer_name.clone(),
                            peer_ip: peer_ip.clone(),
                            hash_mode: hash_mode.as_wire_str().to_string(),
                            total_files,
                            total_bytes,
                            decision_tx: Some(tx),
                        });
                        s.log(format!(
                            "Incoming offer from {}: {} file(s), {:.2} MB — awaiting confirmation",
                            peer_name,
                            total_files,
                            total_bytes as f64 / 1_048_576.0
                        ));
                    }
                    rx.recv_timeout(Duration::from_secs(115)).unwrap_or(false)
                };

                if accepted {
                    write_json_frame(
                        &mut stream,
                        MSG_ACCEPT,
                        hdr.session_id,
                        &json!({ "accepted": true }),
                    )?;
                    session_start = Instant::now();
                    last_tick = Instant::now();
                    last_bytes = 0;
                    if let Ok(mut s) = state.lock() {
                        s.pending_offer = None;
                        s.status = TransferStatus::Streaming;
                        s.total_files = total_files;
                        s.total_bytes = total_bytes;
                        s.transferred_bytes = 0;
                        s.log(format!("Accepted transfer from {}", peer_name));
                    }
                } else {
                    write_json_frame(
                        &mut stream,
                        MSG_ACCEPT,
                        hdr.session_id,
                        &json!({ "accepted": false, "reason": "Declined by receiver" }),
                    )?;
                    if let Ok(mut s) = state.lock() {
                        s.pending_offer = None;
                        s.status = TransferStatus::Listening;
                        s.log(format!("Declined transfer from {}", peer_name));
                    }
                    break;
                }
            }
            MSG_BLOCK => {
                if payload.len() < BLOCK_HEADER_SIZE {
                    continue;
                }
                let b_hdr = decode_block_header(&payload[..BLOCK_HEADER_SIZE]).ok_or_else(|| {
                    io::Error::new(io::ErrorKind::InvalidData, "Corrupt block header")
                })?;
                let data = &payload[BLOCK_HEADER_SIZE..];
                if data.len() as u64 != b_hdr.block_size {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        "Block size mismatch",
                    ));
                }

                if hash_mode != HashMode::Turbo {
                    let computed = compute_block_checksum(data, hash_mode);
                    if computed != b_hdr.checksum {
                        return Err(io::Error::new(
                            io::ErrorKind::InvalidData,
                            format!(
                                "Checksum mismatch at block {} of file #{}",
                                b_hdr.block_index, b_hdr.file_id
                            ),
                        ));
                    }
                }

                if current_file_id != Some(b_hdr.file_id) {
                    if let Some(mut f) = current_file.take() {
                        f.flush()?;
                    }
                    let rel = manifest_map
                        .get(&b_hdr.file_id)
                        .cloned()
                        .unwrap_or_else(|| format!("file_{}.bin", b_hdr.file_id));
                    let safe_rel = sanitize_rel_path(&rel);
                    let stg = staging_dir.join(format!("{}_{}.part", hdr.session_id, b_hdr.file_id));
                    let fin = download_dir.join(&safe_rel);

                    let f = File::create(&stg)?;
                    current_file = Some(f);
                    current_file_id = Some(b_hdr.file_id);
                    current_staging_path = Some(stg);
                    current_final_path = Some(fin);

                    if let Ok(mut s) = state.lock() {
                        s.current_file_index = b_hdr.file_id as usize;
                        s.current_file_name = rel;
                    }
                }

                if let Some(ref mut f) = current_file {
                    f.write_all(data)?;
                }
                recv_bytes += data.len() as u64;

                let dt = last_tick.elapsed().as_secs_f64();
                if dt >= 0.25 {
                    let diff = recv_bytes.saturating_sub(last_bytes);
                    let speed = (diff as f64 / dt) / 1_048_576.0;
                    let rem = total_bytes.saturating_sub(recv_bytes);
                    let eta = if speed > 0.01 {
                        (rem as f64 / (speed * 1_048_576.0)) as u64
                    } else {
                        0
                    };
                    if let Ok(mut s) = state.lock() {
                        s.transferred_bytes = recv_bytes;
                        s.speed_mbps = speed;
                        s.eta_seconds = eta;
                    }
                    last_tick = Instant::now();
                    last_bytes = recv_bytes;
                }
            }
            MSG_FILE_DONE => {
                if let Some(mut f) = current_file.take() {
                    f.flush()?;
                }
                current_file_id = None;

                if let (Some(stg), Some(fin)) =
                    (current_staging_path.take(), current_final_path.take())
                {
                    if let Some(parent) = fin.parent() {
                        let _ = std::fs::create_dir_all(parent);
                    }
                    if fin.exists() {
                        let _ = std::fs::remove_file(&fin);
                    }
                    if stg.exists() {
                        std::fs::rename(&stg, &fin)?;
                    }
                    if let Ok(mut s) = state.lock() {
                        s.transferred_bytes = recv_bytes;
                        s.log(format!("Saved file: {}", fin.display()));
                    }
                }

                write_json_frame(
                    &mut stream,
                    MSG_FILE_DONE_ACK,
                    hdr.session_id,
                    &json!({ "status": "ok" }),
                )?;
            }
            MSG_SESSION_DONE => {
                let dur = session_start.elapsed().as_secs_f64().max(0.001);
                let avg = (recv_bytes as f64 / dur) / 1_048_576.0;
                if let Ok(mut s) = state.lock() {
                    s.transferred_bytes = total_bytes;
                    s.speed_mbps = avg;
                    s.eta_seconds = 0;
                    s.status = TransferStatus::Completed;
                    s.log(format!(
                        "Received {} file(s) in {:.2}s (avg {:.1} MB/s)",
                        total_files, dur, avg
                    ));
                }
                break;
            }
            MSG_CANCEL => {
                if let Ok(mut s) = state.lock() {
                    s.status = TransferStatus::Cancelled;
                    s.log("Transfer cancelled by sender");
                }
                break;
            }
            _ => {}
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::FileItem;
    use crate::net::sender::run_send_transfer;
    use crate::state::AppState;
    use crate::verify::verify_two_files_sync;
    use std::sync::Mutex;

    #[test]
    fn full_loopback_transfer_with_sha256_integrity() {
        let src_dir = std::env::temp_dir().join("tshare_loopback_src");
        let dst_dir = std::env::temp_dir().join("tshare_loopback_dst");
        let _ = std::fs::remove_dir_all(&src_dir);
        let _ = std::fs::remove_dir_all(&dst_dir);
        std::fs::create_dir_all(&src_dir).unwrap();
        std::fs::create_dir_all(&dst_dir).unwrap();

        let f1 = src_dir.join("doc.txt");
        let f2 = src_dir.join("data.bin");
        std::fs::write(&f1, "TShare Rust Loopback Test\n".repeat(400)).unwrap();
        let bin_data: Vec<u8> = (0..50_000).map(|i| (i % 251) as u8).collect();
        std::fs::write(&f2, &bin_data).unwrap();

        let recv_state = Arc::new(Mutex::new(AppState::new()));
        {
            let mut s = recv_state.lock().unwrap();
            s.download_dir = dst_dir.clone();
            s.auto_accept = true;
        }
        start_receiver_server(recv_state.clone(), 52499);
        thread::sleep(Duration::from_millis(120));

        let send_state = Arc::new(Mutex::new(AppState::new()));
        let items = vec![
            FileItem {
                path: f1.clone(),
                name: "doc.txt".into(),
                size: std::fs::metadata(&f1).unwrap().len(),
                is_dir: false,
            },
            FileItem {
                path: f2.clone(),
                name: "data.bin".into(),
                size: std::fs::metadata(&f2).unwrap().len(),
                is_dir: false,
            },
        ];
        let cancel = Arc::new(AtomicBool::new(false));
        run_send_transfer(
            &send_state,
            "127.0.0.1",
            52499,
            &items,
            HashMode::Sha256,
            "test-sender",
            &cancel,
        )
        .expect("loopback transfer should succeed");

        let r1 = verify_two_files_sync(&f1, &dst_dir.join("doc.txt"));
        assert!(r1.matched, "doc.txt SHA-256 mismatch");
        let r2 = verify_two_files_sync(&f2, &dst_dir.join("data.bin"));
        assert!(r2.matched, "data.bin SHA-256 mismatch");

        stop_receiver_server(&recv_state);
        let _ = std::fs::remove_dir_all(&src_dir);
        let _ = std::fs::remove_dir_all(&dst_dir);
    }
}
