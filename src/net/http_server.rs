use crate::state::SharedState;
use serde_json::json;
use std::fs::File;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

/// Validates a filename query parameter to block path traversal (.., /, \).
pub fn is_safe_filename(raw: &str) -> bool {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed == "." || trimmed == ".." {
        return false;
    }
    if trimmed.contains("..") || trimmed.contains('/') || trimmed.contains('\\') {
        return false;
    }
    true
}

pub fn start_http_server(state: SharedState) {
    let (stop_flag, start_port) = {
        let mut s = state.lock().unwrap();
        if s.server_running {
            return;
        }
        s.server_stop = Arc::new(AtomicBool::new(false));
        (s.server_stop.clone(), s.server_port)
    };

    thread::spawn(move || {
        let mut listener_opt = None;
        let mut bound_port = start_port;
        for offset in 0..=5 {
            let p = start_port + offset;
            if let Ok(l) = TcpListener::bind(format!("0.0.0.0:{}", p)) {
                bound_port = p;
                listener_opt = Some(l);
                break;
            }
        }

        let listener = match listener_opt {
            Some(l) => l,
            None => {
                if let Ok(mut s) = state.lock() {
                    s.log("Failed to bind LAN HTTP server port");
                    s.server_running = false;
                }
                return;
            }
        };

        let _ = listener.set_nonblocking(true);

        {
            let mut s = state.lock().unwrap();
            s.server_port = bound_port;
            s.server_running = true;
            let url = s.portal_url();
            s.log(format!("LAN HTTP File Server active at {}", url));
        }

        while !stop_flag.load(Ordering::Relaxed) {
            match listener.accept() {
                Ok((stream, _)) => {
                    let st = state.clone();
                    thread::spawn(move || {
                        let _ = handle_http_client(stream, st);
                    });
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
            s.server_running = false;
            s.log("LAN HTTP File Server stopped");
        }
    });
}

pub fn stop_http_server(state: &SharedState) {
    if let Ok(mut s) = state.lock() {
        s.server_stop.store(true, Ordering::Relaxed);
        s.server_running = false;
    }
}

fn handle_http_client(stream: TcpStream, state: SharedState) -> io::Result<()> {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(30)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(30)));

    let mut reader = BufReader::new(stream.try_clone()?);
    let mut request_line = String::new();
    if reader.read_line(&mut request_line)? == 0 {
        return Ok(());
    }

    let parts: Vec<&str> = request_line.split_whitespace().collect();
    if parts.len() < 2 {
        return Ok(());
    }
    let method = parts[0];
    let raw_target = parts[1];

    // Parse headers
    let mut content_length: usize = 0;
    loop {
        let mut line = String::new();
        let n = reader.read_line(&mut line)?;
        if n == 0 || line == "\r\n" || line == "\n" {
            break;
        }
        if let Some((k, v)) = line.split_once(':') {
            if k.trim().eq_ignore_ascii_case("content-length") {
                content_length = v.trim().parse().unwrap_or(0);
            }
        }
    }

    let mut writer = stream;

    if method == "OPTIONS" {
        write_response(&mut writer, "200 OK", "text/plain", b"")?;
        return Ok(());
    }

    let (path, query) = match raw_target.split_once('?') {
        Some((p, q)) => (p, q),
        None => (raw_target, ""),
    };

    let (hostname, shared_dir, uploads_dir, allow_uploads) = {
        let s = state.lock().unwrap();
        (
            s.hostname.clone(),
            s.shared_dir.clone(),
            s.uploads_dir.clone(),
            s.allow_uploads,
        )
    };

    match (method, path) {
        ("GET", "/api/info") => {
            let body = json!({
                "hostname": hostname,
                "shared_folder": shared_dir.display().to_string(),
                "allow_uploads": allow_uploads,
                "os": std::env::consts::OS,
            })
            .to_string();
            write_response(&mut writer, "200 OK", "application/json", body.as_bytes())?;
        }
        ("GET", "/api/list") => {
            let mut items = Vec::new();
            if let Ok(entries) = std::fs::read_dir(&shared_dir) {
                for entry in entries.flatten() {
                    let p = entry.path();
                    if p.is_file() {
                        let name = p
                            .file_name()
                            .and_then(|n| n.to_str())
                            .unwrap_or("file")
                            .to_string();
                        let size = entry.metadata().map(|m| m.len()).unwrap_or(0);
                        items.push(json!({ "name": name, "size": size }));
                    }
                }
            }
            let body = json!({ "success": true, "items": items }).to_string();
            write_response(&mut writer, "200 OK", "application/json", body.as_bytes())?;
        }
        ("GET", "/api/download") => {
            let file_param = get_query_param(query, "file").unwrap_or_default();
            if !is_safe_filename(&file_param) {
                write_response(
                    &mut writer,
                    "400 Bad Request",
                    "text/plain",
                    b"Invalid file path",
                )?;
                return Ok(());
            }
            let target = shared_dir.join(&file_param);
            if !target.is_file() {
                write_response(&mut writer, "404 Not Found", "text/plain", b"File not found")?;
                return Ok(());
            }
            let mut f = File::open(&target)?;
            let len = f.metadata()?.len();
            let header = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/octet-stream\r\nContent-Disposition: attachment; filename=\"{}\"\r\nContent-Length: {}\r\nAccess-Control-Allow-Origin: *\r\nConnection: close\r\n\r\n",
                file_param, len
            );
            writer.write_all(header.as_bytes())?;
            io::copy(&mut f, &mut writer)?;
            writer.flush()?;
        }
        ("POST", "/api/upload") => {
            if !allow_uploads {
                let body = json!({ "success": false, "error": "Uploads disabled by host" })
                    .to_string();
                write_response(
                    &mut writer,
                    "403 Forbidden",
                    "application/json",
                    body.as_bytes(),
                )?;
                return Ok(());
            }
            let raw_name = get_query_param(query, "name").unwrap_or_else(|| {
                format!(
                    "upload_{}.bin",
                    chrono::Utc::now().timestamp_millis()
                )
            });
            if !is_safe_filename(&raw_name) {
                let body = json!({ "success": false, "error": "Invalid file name" }).to_string();
                write_response(
                    &mut writer,
                    "400 Bad Request",
                    "application/json",
                    body.as_bytes(),
                )?;
                return Ok(());
            }
            let _ = std::fs::create_dir_all(&uploads_dir);
            let target: PathBuf = Path::new(&uploads_dir).join(&raw_name);
            let mut out = File::create(&target)?;
            let mut limited = reader.take(content_length as u64);
            io::copy(&mut limited, &mut out)?;
            out.flush()?;

            if let Ok(mut s) = state.lock() {
                s.log(format!(
                    "HTTP Upload received: {} ({} bytes)",
                    raw_name, content_length
                ));
                s.refresh_hosted_files();
            }

            let body = json!({ "success": true, "filename": raw_name }).to_string();
            write_response(&mut writer, "200 OK", "application/json", body.as_bytes())?;
        }
        _ => {
            let html = portal_html(&hostname);
            write_response(
                &mut writer,
                "200 OK",
                "text/html; charset=utf-8",
                html.as_bytes(),
            )?;
        }
    }

    Ok(())
}

fn write_response(
    writer: &mut TcpStream,
    status: &str,
    content_type: &str,
    body: &[u8],
) -> io::Result<()> {
    let header = format!(
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nAccess-Control-Allow-Origin: *\r\nAccess-Control-Allow-Methods: GET, POST, OPTIONS\r\nAccess-Control-Allow-Headers: Content-Type\r\nConnection: close\r\n\r\n",
        status,
        content_type,
        body.len()
    );
    writer.write_all(header.as_bytes())?;
    writer.write_all(body)?;
    writer.flush()
}

fn get_query_param(query: &str, key: &str) -> Option<String> {
    for pair in query.split('&') {
        if let Some((k, v)) = pair.split_once('=') {
            if k == key {
                return Some(url_decode(v));
            }
        }
    }
    None
}

fn url_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(hex) = std::str::from_utf8(&bytes[i + 1..i + 3]) {
                if let Ok(val) = u8::from_str_radix(hex, 16) {
                    out.push(val);
                    i += 3;
                    continue;
                }
            }
        } else if bytes[i] == b'+' {
            out.push(b' ');
            i += 1;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).to_string()
}

fn portal_html(hostname: &str) -> String {
    format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>TShare LAN Portal</title>
<style>
body{{font-family:ui-monospace,monospace;background:#050a0e;color:#a0ffb8;margin:0;padding:18px}}
.card{{background:#0b1820;border:1px solid #0d2218;border-radius:4px;padding:16px;margin-bottom:14px}}
h2,h3{{margin:0 0 10px;color:#00ff88;letter-spacing:1px}}
.btn{{background:#0e2a18;color:#00ff88;border:1px solid #00cc66;padding:8px 14px;border-radius:3px;font-weight:bold;text-decoration:none;cursor:pointer;display:inline-block}}
.item{{display:flex;justify-content:space-between;align-items:center;padding:8px 0;border-bottom:1px solid #0d2218}}
.drop{{border:1px dashed #00e5ff;padding:18px;text-align:center;color:#00e5ff;cursor:pointer}}
</style>
</head>
<body>
<h2>TSHARE // LAN PORTAL</h2>
<p style="color:#3d7a52">HOST: <strong style="color:#00ff88">{hostname}</strong></p>
<div class="card">
  <h3>SHARED FILES</h3>
  <div id="list">Loading...</div>
</div>
<div class="card">
  <h3>UPLOAD FILE TO HOST</h3>
  <input type="file" id="up" style="display:none" onchange="uploadFile(this.files[0])">
  <div class="drop" onclick="document.getElementById('up').click()">TAP TO SELECT &amp; UPLOAD FILE</div>
  <div id="st" style="margin-top:8px;font-size:12px;color:#00e5ff"></div>
</div>
<script>
async function load(){{
  const r=await fetch('/api/list');const d=await r.json();
  const el=document.getElementById('list');
  if(!d.items||!d.items.length){{el.innerHTML='<span style="color:#3d7a52">No shared files.</span>';return;}}
  el.innerHTML=d.items.map(f=>`<div class="item"><span>${{f.name}} (${{(f.size/1048576).toFixed(2)}} MB)</span><a class="btn" href="/api/download?file=${{encodeURIComponent(f.name)}}">DOWNLOAD</a></div>`).join('');
}}
async function uploadFile(f){{
  if(!f)return;
  const st=document.getElementById('st');st.textContent='Uploading '+f.name+'...';
  const r=await fetch('/api/upload?name='+encodeURIComponent(f.name),{{method:'POST',body:f}});
  const d=await r.json();
  st.textContent=d.success?'Uploaded: '+d.filename:'Failed: '+d.error;
  load();
}}
load();
</script>
</body>
</html>"#,
        hostname = hostname
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::AppState;
    use std::sync::Mutex;

    #[test]
    fn path_traversal_filter_blocks_malicious_names() {
        assert!(is_safe_filename("report.pdf"));
        assert!(is_safe_filename("my_photo_01.png"));
        assert!(!is_safe_filename(""));
        assert!(!is_safe_filename(".."));
        assert!(!is_safe_filename("../../etc/passwd"));
        assert!(!is_safe_filename("sub/secret.txt"));
        assert!(!is_safe_filename(r"sub\secret.txt"));
    }

    #[test]
    fn http_server_serves_portal_and_blocks_traversal() {
        let dir = std::env::temp_dir().join("tshare_http_unit_test");
        let _ = std::fs::create_dir_all(&dir);
        std::fs::write(dir.join("hello.txt"), b"TShare HTTP OK").unwrap();

        let state = Arc::new(Mutex::new(AppState::new()));
        {
            let mut s = state.lock().unwrap();
            s.server_port = 52311;
            s.shared_dir = dir.clone();
        }
        start_http_server(state.clone());
        thread::sleep(Duration::from_millis(150));

        // 1. Download valid file
        let mut conn = TcpStream::connect("127.0.0.1:52311").unwrap();
        conn.write_all(b"GET /api/download?file=hello.txt HTTP/1.1\r\nHost: localhost\r\n\r\n")
            .unwrap();
        let mut resp = String::new();
        conn.read_to_string(&mut resp).unwrap();
        assert!(resp.starts_with("HTTP/1.1 200 OK"));
        assert!(resp.ends_with("TShare HTTP OK"));

        // 2. Reject path traversal
        let mut conn2 = TcpStream::connect("127.0.0.1:52311").unwrap();
        conn2
            .write_all(b"GET /api/download?file=../../etc/passwd HTTP/1.1\r\nHost: localhost\r\n\r\n")
            .unwrap();
        let mut resp2 = String::new();
        conn2.read_to_string(&mut resp2).unwrap();
        assert!(resp2.starts_with("HTTP/1.1 400 Bad Request"));

        stop_http_server(&state);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
