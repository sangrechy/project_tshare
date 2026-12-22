# ⚡ TShare — Pure Native Portable P2P File Sharing & LAN Server (Rust + egui)

<p align="center">
  <b>Single Portable Executable (~6–8 MB) • Zero WebView / Zero Flutter / Zero Runtime Dependencies • Line-Rate TCP Transfers • Embedded LAN HTTP + QR Portal • Pairwise SHA-256 Verifier</b>
</p>

<p align="center">
  <a href="https://github.com/sangrechy/project_tshare/actions/workflows/cargo-test.yml">
    <img src="https://github.com/sangrechy/project_tshare/actions/workflows/cargo-test.yml/badge.svg" alt="Cargo Test"/>
  </a>
  <a href="https://github.com/sangrechy/project_tshare/actions/workflows/build.yml">
    <img src="https://github.com/sangrechy/project_tshare/actions/workflows/build.yml/badge.svg" alt="Build Portable Binaries"/>
  </a>
  <img src="https://img.shields.io/badge/Rust-2021-orange?logo=rust" alt="Rust"/>
  <img src="https://img.shields.io/badge/UI-egui%20%2F%20eframe-00ff88" alt="egui"/>
  <img src="https://img.shields.io/badge/Platform-Linux%20%7C%20Windows-black" alt="Platforms"/>
  <img src="https://img.shields.io/badge/License-MIT-blue" alt="License"/>
</p>

---

## 🌟 Overview

**TShare** is a standalone, zero-dependency native desktop application for **Linux** and **Windows**, built in **pure Rust + `egui`/`eframe`** following the clean cyber-terminal aesthetic of [`project_netvision/v3`](https://github.com/sangrechy/project_netvision/tree/main/v3).

No Flutter engine, no Node.js, no Python, no browser runtime — just a single portable binary with full P2P wire streaming, automatic LAN peer discovery, a built-in HTTP web portal with QR code for phones/tablets, and a chunked SHA-256 file auditor.

---

## ✨ Key Features

### 🚀 High-Speed Framed P2P Engine (`P2P SHARE`)
* **Binary `TSHR` Wire Protocol:** 24-byte frame headers + 44-byte block headers streaming 256 KB chunks over raw TCP (`TCP_NODELAY`).
* **Hardware-Accelerated Integrity:** Choose between `CRC32` (SIMD `crc32fast`), cryptographic `SHA-256` (`sha2`), or `TURBO` (raw max speed).
* **Safe Atomic Staging:** Incoming files stream into `.tshare_staging/*.part` and atomically rename on completion, with remote path-traversal sanitization.
* **UDP LAN Peer Discovery:** Broadcasts presence on UDP port `50002`, filters out self-beacons, and auto-prunes stale peers.
* **Built-In Loopback Testing:** One-click `127.0.0.1 LOOPBACK`, `+ SAMPLE` payload generator, and `SIMULATE OFFER` banner testing.

### 🌐 Embedded LAN HTTP Server & Pure-Rust QR Portal (`LAN SERVER`)
* **Zero-Install Mobile Access:** Built-in pure-Rust HTTP/1.1 server on port `52003` serves a dark mobile-friendly web portal for downloading hosted files and uploading files from any phone or browser.
* **Live Painted QR Code:** Pure-Rust QR matrix rendered directly on the `egui` canvas — scan with any smartphone camera.
* **Path-Traversal Guard:** Strictly blocks `..`, `/`, and `\` in download and upload parameters.

### 🔒 Pairwise Cryptographic SHA-256 Audit (`VERIFY`)
* **Chunked Streaming Hashing:** Compares original and received files in 512 KB chunks without loading large files into RAM.
* **Instant Verdict:** Displays `MATCH` / `MISMATCH`, full 64-character hex SHA-256 digests, byte sizes, and elapsed duration.

### 🛠️ Automatic Settings Debugger & Crash-Safe Backup/Restore (`AUTO DEBUG`)
* **Mandatory Pre-Flight Backup:** Automatically creates an atomic JSON settings backup (`tshare_settings_backup.json`) before every `AUTO DEBUG`, P2P transfer, Receiver start, or LAN HTTP Server start.
* **7-Step Live Auto-Debug + `STOP`:** Checks & auto-fixes storage directories, network adapter/IPv4, TCP/UDP/HTTP port binds, live loopback SHA-256 P2P transfer, HTTP path-traversal guard, and OS firewall status — with an instant **`■ STOP`** button to halt mid-run safely.
* **Crash / Mid-Run `↺ RESTORE`:** Even if stopped in the middle or killed unexpectedly, TShare detects the unfinished session on next launch and lets you click **`↺ RESTORE BACKUP`** to revert all settings cleanly.

### 🖥️ Simple NetVision-Style Native UI
* **Zero-Clutter Cyber-Terminal Layout:** Topbar (status dot, 5 tabs, local IP, 24h clock), Left Control Sidebar, Main Workspace + Rolling Protocol Terminal Log, and live Footer Bar.

---

## 📂 Repository Structure

```text
project_tshare/
├── .github/workflows/
│   └── build.yml               # Automated Linux & Windows portable binary CI
├── Cargo.toml                  # Release profile (opt-level=3, LTO, strip)
├── launch_linux.sh             # 1-Click Linux launcher (auto-builds if needed)
├── launch_windows.bat          # 1-Click Windows launcher (auto-builds if needed)
├── README.md                   # Master documentation (this file)
└── src/
    ├── main.rs                 # eframe native window entrypoint
    ├── models.rs               # Core data types & protocol constants
    ├── state.rs                # Shared Arc<Mutex<AppState>> & rolling log buffer
    ├── settings_backup.rs      # Crash-safe atomic backup/restore & dirty-session lock
    ├── debugger.rs             # 7-step automatic settings debugger with mid-run STOP
    ├── verify.rs               # Threaded chunked SHA-256 pairwise verifier
    ├── net/
    │   ├── mod.rs              # Local IPv4 detection, IPv4 validation, default dirs
    │   ├── protocol.rs         # TSHR binary framing & CRC32/SHA-256 checksums
    │   ├── sender.rs           # Threaded TCP file/folder sender
    │   ├── receiver.rs         # TcpListener receiver with staging & offer channel
    │   ├── discovery.rs        # UDP port 50002 peer discovery
    │   └── http_server.rs      # Embedded pure-Rust HTTP/1.1 LAN file server
    └── ui/
        ├── theme.rs            # NetVision V3 cyber-terminal theme & helpers
        └── mod.rs              # 5-tab native egui interface + pure-Rust QR painter
```

---

## 🚀 Building & Running

### ⚡ 1-Click Launchers
* **Linux:**
  ```bash
  chmod +x launch_linux.sh
  ./launch_linux.sh
  ```
* **Windows:** Double-click `launch_windows.bat`

### 📋 Prerequisites (If Building From Source)
* [Rust toolchain](https://rustup.rs/) (`cargo` & `rustc`)
* **Linux (Fedora):**
  ```bash
  sudo dnf install gtk3-devel
  ```
* **Linux (Ubuntu / Debian):**
  ```bash
  sudo apt install libgtk-3-dev libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev libxkbcommon-dev
  ```

### 🛠️ Manual Build & Run
```bash
# Run all unit & loopback integration tests
cargo test

# Run directly
cargo run --release

# Or build standalone portable binary:
cargo build --release
# Output:
#   Linux:   target/release/tshare
#   Windows: target\release\tshare.exe
```

You can also trigger the **Build TShare (Linux & Windows Portable)** GitHub Actions workflow to download pre-built binaries for Linux and Windows automatically.

---

## 🧪 Test Suite

`cargo test` verifies:
* **`net::protocol::tests`**: Binary frame header & block header roundtrips, deterministic CRC32.
* **`net::tests`**: IPv4 validation and malformed address rejection.
* **`net::receiver::tests::full_loopback_transfer_with_sha256_integrity`**: Full end-to-end TCP loopback transfer of text & binary payloads with SHA-256 block verification and post-transfer pairwise audit.
* **`net::http_server::tests`**: Live HTTP file download + path-traversal (`../../etc/passwd`) `400 Bad Request` rejection.
* **`verify::tests`**: Pairwise SHA-256 match and mismatch detection.

---

## 📄 License

Distributed under the MIT License.
