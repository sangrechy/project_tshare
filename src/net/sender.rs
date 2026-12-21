use crate::models::{FileItem, HashMode, TransferStatus};
use crate::net::protocol::{
    compute_block_checksum, encode_block_header, encode_header, read_frame, write_json_frame,
    BlockHeader, BLOCK_HEADER_SIZE, CHUNK_SIZE, MSG_ACCEPT, MSG_BLOCK, MSG_CANCEL, MSG_FILE_DONE,
    MSG_FILE_DONE_ACK, MSG_HELLO, MSG_HELLO_ACK, MSG_MANIFEST, MSG_SESSION_DONE,
};
use crate::state::SharedState;
use serde_json::{json, Value};
use std::fs::File;
use std::io::{self, Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

struct ExpandedFile {
    abs_path: PathBuf,
    rel_path: String,
    size: u64,
}

fn expand_items(items: &[FileItem]) -> Vec<ExpandedFile> {
    let mut out = Vec::new();
    for item in items {
        if item.path.is_file() {
            let size = std::fs::metadata(&item.path).map(|m| m.len()).unwrap_or(0);
            out.push(ExpandedFile {
                abs_path: item.path.clone(),
                rel_path: item.name.clone(),
                size,
            });
        } else if item.path.is_dir() {
            let root_name = item.name.clone();
            collect_dir(&item.path, &item.path, &root_name, &mut out);
        }
    }
    out
}

fn collect_dir(base: &Path, current: &Path, prefix: &str, out: &mut Vec<ExpandedFile>) {
    if let Ok(entries) = std::fs::read_dir(current) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_file() {
                if let Ok(rel) = p.strip_prefix(base) {
                    let rel_str = format!(
                        "{}/{}",
                        prefix,
                        rel.to_string_lossy().replace('\\', "/")
                    );
                    let size = entry.metadata().map(|m| m.len()).unwrap_or(0);
                    out.push(ExpandedFile {
                        abs_path: p,
                        rel_path: rel_str,
                        size,
                    });
                }
            } else if p.is_dir() {
                collect_dir(base, &p, prefix, out);
            }
        }
    }
}

pub fn spawn_send_transfer(state: SharedState) {
    let (target_ip, target_port, items, hash_mode, hostname, cancel_flag) = {
        let mut s = state.lock().unwrap();
        if s.status.is_active() {
            return;
        }
        let ip = s.target_ip.trim().to_string();
        if ip.is_empty() || s.staged_files.is_empty() {
            s.log("Cannot start transfer: missing Target IP or staged files.");
            return;
        }
        s.cancel_flag = Arc::new(AtomicBool::new(false));
        s.status = TransferStatus::Connecting;
        s.error_message = None;
        s.transferred_bytes = 0;
        s.total_bytes = 0;
        s.speed_mbps = 0.0;
        s.eta_seconds = 0;
        s.current_file_index = 0;
        s.total_files = 0;
        s.current_file_name.clear();
        let port = s.target_port;
        s.log(format!("Connecting to peer {}:{}...", ip, port));
        (
            ip,
            port,
            s.staged_files.clone(),
            s.hash_mode,
            s.hostname.clone(),
            s.cancel_flag.clone(),
        )
    };

    thread::spawn(move || {
        if let Err(e) = run_send_transfer(
            &state,
            &target_ip,
            target_port,
            &items,
            hash_mode,
            &hostname,
            &cancel_flag,
        ) {
            let mut s = state.lock().unwrap();
            if cancel_flag.load(Ordering::Relaxed) {
                s.status = TransferStatus::Cancelled;
                s.log("Transfer cancelled by user");
            } else {
                s.status = TransferStatus::Error;
                s.error_message = Some(e.to_string());
                s.log(format!("Transfer error: {}", e));
            }
        }
    });
}

pub fn run_send_transfer(
    state: &SharedState,
    target_ip: &str,
    target_port: u16,
    items: &[FileItem],
    hash_mode: HashMode,
    hostname: &str,
    cancel_flag: &Arc<AtomicBool>,
) -> io::Result<()> {
    let files = expand_items(items);
    if files.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "No readable files found in staged selection",
        ));
    }

    let total_bytes: u64 = files.iter().map(|f| f.size).sum();
    let total_files = files.len();
    let session_id = (chrono::Utc::now().timestamp_millis() as u64) & 0xFFFF_FFFF;

    let addr = format!("{}:{}", target_ip, target_port);
    let mut stream = TcpStream::connect_timeout(
        &addr
            .parse()
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidInput, format!("{}", e)))?,
        Duration::from_secs(10),
    )?;
    let _ = stream.set_nodelay(true);
    let _ = stream.set_read_timeout(Some(Duration::from_secs(30)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(30)));

    {
        let mut s = state.lock().unwrap();
        s.status = TransferStatus::Negotiating;
        s.total_files = total_files;
        s.total_bytes = total_bytes;
        s.log(format!("TCP link established to {}", addr));
    }

    // 1. HELLO
    write_json_frame(
        &mut stream,
        MSG_HELLO,
        session_id,
        &json!({
            "version": 4,
            "hostname": hostname,
            "hash_mode": hash_mode.as_wire_str(),
        }),
    )?;

    let (ack_hdr, ack_payload) = read_frame(&mut stream)?;
    if ack_hdr.msg_type != MSG_HELLO_ACK {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Expected HELLO_ACK from receiver",
        ));
    }
    let ack_json: Value = serde_json::from_slice(&ack_payload)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    if ack_json.get("accepted").and_then(|v| v.as_bool()) != Some(true) {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "Peer rejected connection handshake",
        ));
    }
    let peer_name = ack_json
        .get("name")
        .and_then(|v| v.as_str())
        .unwrap_or("Receiver")
        .to_string();

    {
        let mut s = state.lock().unwrap();
        s.peer_name = peer_name.clone();
        s.log(format!("Handshake verified with {}", peer_name));
    }

    // 2. MANIFEST
    let manifest_files: Vec<Value> = files
        .iter()
        .enumerate()
        .map(|(idx, f)| {
            json!({
                "id": idx + 1,
                "rel_path": f.rel_path,
                "size": f.size,
            })
        })
        .collect();

    write_json_frame(
        &mut stream,
        MSG_MANIFEST,
        session_id,
        &json!({
            "hash_mode": hash_mode.as_wire_str(),
            "total_files": total_files,
            "total_bytes": total_bytes,
            "files": manifest_files,
        }),
    )?;

    {
        let mut s = state.lock().unwrap();
        s.log(format!(
            "Waiting for receiver approval ({} file(s), {:.2} MB)...",
            total_files,
            total_bytes as f64 / 1_048_576.0
        ));
    }

    // Allow longer timeout for human acceptance
    let _ = stream.set_read_timeout(Some(Duration::from_secs(120)));
    let (acc_hdr, acc_payload) = read_frame(&mut stream)?;
    if acc_hdr.msg_type != MSG_ACCEPT {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Expected ACCEPT response from receiver",
        ));
    }
    let acc_json: Value = serde_json::from_slice(&acc_payload)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    if acc_json.get("accepted").and_then(|v| v.as_bool()) != Some(true) {
        let reason = acc_json
            .get("reason")
            .and_then(|v| v.as_str())
            .unwrap_or("Declined by receiver");
        return Err(io::Error::new(io::ErrorKind::PermissionDenied, reason));
    }
    let _ = stream.set_read_timeout(Some(Duration::from_secs(30)));

    // 3. STREAMING BLOCKS
    {
        let mut s = state.lock().unwrap();
        s.status = TransferStatus::Streaming;
        s.log(format!(
            "Streaming {} file(s) [mode: {}]...",
            total_files,
            hash_mode.label()
        ));
    }

    let session_start = Instant::now();
    let mut last_tick = Instant::now();
    let mut last_bytes: u64 = 0;
    let mut sent_total: u64 = 0;
    let mut chunk_buf = vec![0u8; CHUNK_SIZE];

    for (idx, file_meta) in files.iter().enumerate() {
        let file_id = (idx + 1) as u64;
        {
            let mut s = state.lock().unwrap();
            s.current_file_index = idx + 1;
            s.current_file_name = file_meta.rel_path.clone();
        }

        let mut file = File::open(&file_meta.abs_path)?;
        let mut block_index: u64 = 0;

        loop {
            if cancel_flag.load(Ordering::Relaxed) {
                let _ = write_json_frame(
                    &mut stream,
                    MSG_CANCEL,
                    session_id,
                    &json!({ "reason": "Cancelled by sender" }),
                );
                return Err(io::Error::new(io::ErrorKind::Interrupted, "Cancelled"));
            }

            let n = file.read(&mut chunk_buf)?;
            if n == 0 {
                break;
            }

            let slice = &chunk_buf[..n];
            let chk = compute_block_checksum(slice, hash_mode);
            let b_hdr = BlockHeader {
                session_id,
                file_id,
                block_index,
                block_size: n as u64,
                checksum: chk,
            };
            let frame_hdr = encode_header(
                MSG_BLOCK,
                session_id,
                (BLOCK_HEADER_SIZE + n) as u64,
            );
            let b_hdr_bytes = encode_block_header(&b_hdr);

            stream.write_all(&frame_hdr)?;
            stream.write_all(&b_hdr_bytes)?;
            stream.write_all(slice)?;

            block_index += 1;
            sent_total += n as u64;

            let dt = last_tick.elapsed().as_secs_f64();
            if dt >= 0.25 {
                let diff = sent_total.saturating_sub(last_bytes);
                let speed = (diff as f64 / dt) / 1_048_576.0;
                let rem = total_bytes.saturating_sub(sent_total);
                let eta = if speed > 0.01 {
                    (rem as f64 / (speed * 1_048_576.0)) as u64
                } else {
                    0
                };
                if let Ok(mut s) = state.lock() {
                    s.transferred_bytes = sent_total;
                    s.speed_mbps = speed;
                    s.eta_seconds = eta;
                }
                last_tick = Instant::now();
                last_bytes = sent_total;
            }
        }

        // Send FILE_DONE and wait for FILE_DONE_ACK
        write_json_frame(
            &mut stream,
            MSG_FILE_DONE,
            session_id,
            &json!({ "file_id": file_id }),
        )?;

        let (done_hdr, _) = read_frame(&mut stream)?;
        if done_hdr.msg_type != MSG_FILE_DONE_ACK {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Expected FILE_DONE_ACK from receiver",
            ));
        }

        if let Ok(mut s) = state.lock() {
            s.transferred_bytes = sent_total;
            s.log(format!(
                "Sent [{}/{}]: {}",
                idx + 1,
                total_files,
                file_meta.rel_path
            ));
        }
    }

    // 4. SESSION_DONE
    write_json_frame(
        &mut stream,
        MSG_SESSION_DONE,
        session_id,
        &json!({ "total_files": total_files }),
    )?;

    let dur = session_start.elapsed().as_secs_f64().max(0.001);
    let avg = (sent_total as f64 / dur) / 1_048_576.0;
    {
        let mut s = state.lock().unwrap();
        s.transferred_bytes = total_bytes;
        s.speed_mbps = avg;
        s.eta_seconds = 0;
        s.status = TransferStatus::Completed;
        s.log(format!(
            "Transfer complete: {} file(s) in {:.2}s (avg {:.1} MB/s)",
            total_files, dur, avg
        ));
    }

    Ok(())
}
