# ⚡ TShare — High-Performance Cross-Platform P2P File Sharing & Local Network Suite

<p align="center">
  <img src="assets/docs/stage1_rotary_dial.png" alt="TShare Rotary Dial Interface" width="700"/>
</p>

<p align="center">
  <b>Blazing-Fast P2P Socket Transfers • Authentic Rotary Telephone Dial UI • Embedded LAN HTTP Server • Cryptographic SHA-256 Audit</b>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/Flutter-3.x-02569B?logo=flutter" alt="Flutter"/>
  <img src="https://img.shields.io/badge/Dart-3.x-0175C2?logo=dart" alt="Dart"/>
  <img src="https://img.shields.io/badge/Platform-Linux%20%7C%20Windows%20%7C%20macOS%20%7C%20Android-black" alt="Platforms"/>
  <img src="https://img.shields.io/badge/Tests-9%2F9%20Passing-brightgreen" alt="Tests"/>
  <img src="https://img.shields.io/badge/Analysis-0%20Issues-brightgreen" alt="Dart Analyze"/>
  <img src="https://img.shields.io/badge/License-MIT-blue" alt="License"/>
</p>

---

## 🌟 Overview

**TShare** is an all-in-one local file sharing ecosystem engineered for maximum speed, security, and tactile usability. It combines low-latency framed TCP socket streaming with an authentic mechanical rotary telephone selector, an embedded HTTP web portal for instant mobile uploads/downloads via QR code, and a pairwise bit-for-bit SHA-256 audit engine.

Designed with a high-contrast dark monochrome aesthetic inspired by developer widget systems (`project_dev_android_widgets`), TShare offers zero cloud dependency, line-rate throughput, and complete local privacy.

---

## ✨ Core Features

### ☎️ Authentic Rotary Telephone Dial UI
* **Tactile Mechanical Wheel:** Rotating finger wheel shell with physical cutout holes (`BlendMode.clear`) that dynamically reveal and mask underlying numbers and transmission labels (`1: SEND`, `2: RECEIVE`, `3: WIFI`, `4: ETHERNET`, `5: BLE`).
* **Physics Spring Recoil:** Drag or tap any hole to rotate the dial clockwise against the fixed metal finger stop; on release, an elastic spring animation rewinds the dial to resting position.
* **Three-Wing Cockpit Console:**
  * **Left Wing (`Action`):** Direct selection of `SEND` or `RECEIVE`.
  * **Center Dial:** Rotary telephone selector with center confirmation hub.
  * **Right Wing (`Connection`):** Direct selection of transmission medium (`WIFI`, `ETHERNET`, `BLE`).

<p align="center">
  <img src="assets/docs/stage2_connection.png" alt="Device Connection Stage" width="450"/>
  &nbsp;&nbsp;
  <img src="assets/docs/stage3_dashboard.png" alt="Transfer Dashboard Stage" width="450"/>
</p>

### 🚀 High-Speed Framed P2P Engine
* **Pure TCP Binary Protocol:** Custom binary wire framing (`TSHR` magic header, 24-byte protocol frame, 44-byte block frame) streaming 64 KB to 4 MB chunked blocks with minimal CPU overhead.
* **In-Flight Integrity:** Real-time block checksum verification supporting `CRC32`, cryptographic `SHA-256`, or raw `TURBO` mode.
* **Zero-Drop Asynchronous Queue:** Integrated socket response queuing prevents race conditions and packet drops on ultra-low-latency loopback (`127.0.0.1`) and gigabit networks.
* **Smart Peer Discovery:** Subnet UDP broadcast presence beaconing with self-packet suppression and automatic peer negotiation.

### 🌐 Embedded LAN HTTP Server & Mobile QR Portal
* **Zero-Install Client:** Any smartphone, tablet, or browser on the local network can download hosted files or upload new files to your PC without installing an app.
* **Instant QR Code:** On-screen QR code allows mobile devices to connect in a single scan.
* **Path-Traversal Protected:** Strict sanitization against directory traversal (`../`, absolute paths, illegal characters).

### 🔒 Pairwise Cryptographic SHA-256 Audit
* **Bit-for-Bit Authenticity:** Stream-based chunked SHA-256 digest comparison of original vs. received files without loading entire files into RAM.
* **Audit Dossier:** Real-time progress bars, byte size matches, hex digests, and verified `MATCH` / `MISMATCH` verdicts.

### 🎨 DevWidgets Design Architecture
* **Standardized Outer Cards:** `22.dp` border radius with elevated dark card fills (`#F2101010`) and subtle boundary stroke (`0x28FFFFFF`).
* **Inner Container Boxes:** `14.dp` radius inner surface (`#0C0C0C`) for section nesting and visual hierarchy.
* **Status Badges & Pills:** `10.dp` radius pills with status accent indicator dots (Green: Ready/Streaming, Amber: Idle, Red: Error).

---

## 📐 Architecture & System Design

### 🔄 Application Workflow

```mermaid
flowchart TD
    subgraph UI ["🎨 User Interface Layer"]
        TopBar["Pinned Top Navigation Bar"]
        Tab1["Home Telemetry Dashboard"]
        Tab2["File Sharing (3-Stage Rotary)"]
        Tab3["LAN HTTP File Server"]
        Tab4["Pairwise SHA-256 Verifier"]
        Tab5["System Settings & Diagnostics"]
    end

    subgraph Core ["⚙️ Core Business Logic & State"]
        AppVM["AppViewModel"]
        SharingVM["SharingViewModel"]
        ServerVM["ServerViewModel"]
        VerifyVM["VerifyViewModel"]
    end

    subgraph NetworkEngine ["⚡ High-Performance Network Engine"]
        WireProto["WireProtocol (CRC32 / Framed Headers)"]
        Sender["TransferSender (Chunked Block Streaming)"]
        Receiver["TransferReceiver (Staging & Verification)"]
        Discovery["PeerDiscovery (UDP Beaconing)"]
        HttpPortal["LanFileServer (HTTP / Web Portal / QR)"]
        CryptoAudit["VerifyService (Chunked SHA-256)"]
    end

    TopBar --> AppVM
    Tab2 --> SharingVM
    Tab3 --> ServerVM
    Tab4 --> VerifyVM

    SharingVM --> Sender
    SharingVM --> Receiver
    SharingVM --> Discovery
    ServerVM --> HttpPortal
    VerifyVM --> CryptoAudit
    Sender --> WireProto
    Receiver --> WireProto
```

### 📦 Wire Framing Protocol Specification

Every frame transmitted over TCP conforms to the streamlined binary wire layout:

1. **Header Frame (24 bytes):**
   * `Bytes 0..3`: Magic Bytes (`TSHR`)
   * `Bytes 4..5`: Protocol Version (e.g. `0x0004`)
   * `Bytes 6..7`: Message Type (`HELLO`, `MANIFEST`, `BLOCK`, `FILE_DONE`, `SESSION_DONE`, `CANCEL`)
   * `Bytes 8..15`: Session ID (64-bit integer)
   * `Bytes 16..23`: Payload Length (64-bit integer)
2. **Block Header Frame (44 bytes for streaming data chunks):**
   * `Bytes 0..7`: Session ID
   * `Bytes 8..15`: File ID
   * `Bytes 16..23`: Block Index
   * `Bytes 24..31`: Block Size
   * `Bytes 32..43`: Checksum bytes (CRC32 or SHA-256 prefix)

---

## 🛠️ Technology Stack

| Component | Technology | Description |
| :--- | :--- | :--- |
| **Framework** | Flutter 3.x / Dart 3.x | Reactive cross-platform desktop and mobile UI |
| **P2P Networking** | `dart:io` Sockets | Raw asynchronous TCP framing with zero-copy stream chunking |
| **Discovery** | `RawDatagramSocket` | Subnet UDP presence broadcasts with auto-pruning |
| **Web Server** | `HttpServer` | Built-in non-blocking HTTP server with CORS and upload handlers |
| **Cryptography** | `package:crypto` | Streaming SHA-256 chunked calculation for files of any size |
| **QR Code** | `package:qr_flutter` | High-definition QR matrix rendering |
| **File Picker** | `package:file_picker` | Native file & folder dialogs across Linux, Windows, macOS |

---

## 📂 Repository Structure

```text
project_tshare/
├── .git/
├── .gitattributes
├── .gitignore                      # Cleaned root ignore for Flutter/Dart/OS artifacts
├── README.md                       # Master documentation (this file)
├── assets/                         # Visual assets, branding & screenshots
│   └── docs/
│       ├── stage1_rotary_dial.png
│       ├── stage2_connection.png
│       └── stage3_dashboard.png
└── tshare_flutter/                 # ⭐ Unified Production Application
    ├── pubspec.yaml
    ├── analysis_options.yaml
    ├── lib/
    │   ├── main.dart               # Pinned top bar, navigation switcher, host status
    │   ├── core/
    │   │   ├── constants/          # Ports, packet framing constants, buffer sizes
    │   │   ├── theme/              # DevWidgets monochrome tokens (22dp cards, 14dp inner box)
    │   │   └── utils/              # NetworkInfo (IPv4 validation, adapter resolution)
    │   ├── data/
    │   │   ├── models/             # FileItem, PeerDevice, AuditResult
    │   │   └── services/           # WireProtocol, TransferSender, TransferReceiver, 
    │   │                           # LanFileServer, PeerDiscovery, VerifyService
    │   └── presentation/
    │       ├── viewmodels/         # AppViewModel, SharingViewModel, ServerViewModel, VerifyViewModel
    │       ├── views/              # HomeView, FileSharingView, FileServerView, VerifyView, SettingsView
    │       └── widgets/            # RotaryDialWidget (mechanical phone dial with cutout holes),
    │                               # CircularTelemetryGauge, CustomProgressBar, TerminalLogView
    └── test/
        ├── services_test.dart      # Wire framing, loopback transfer, HTTP server, security tests
        └── widget_test.dart        # Full widget smoke and rotary navigation suite
```

---

## 🚀 Getting Started

### 📋 Prerequisites
* [Flutter SDK](https://docs.flutter.dev/get-started/install) (version 3.19 or later)
* Desktop build dependencies (for Linux / Fedora):
  ```bash
  sudo dnf install clang cmake ninja-build gtk3-devel
  ```

### 📦 Installation & Setup

1. **Clone the repository:**
   ```bash
   git clone https://github.com/sangrechy/project_tshare.git
   cd project_tshare/tshare_flutter
   ```

2. **Fetch dependencies:**
   ```bash
   flutter pub get
   ```

### 💻 Running the Application

* **Linux (Fedora/Ubuntu):**
  ```bash
  flutter run -d linux
  ```
* **Windows:**
  ```bash
  flutter run -d windows
  ```
* **macOS:**
  ```bash
  flutter run -d macos
  ```
* **Android Device / Emulator:**
  ```bash
  flutter run -d android
  ```

---

## 🧪 Testing & Quality Assurance

The test suite validates wire framing serialization, loopback socket transfers with SHA-256 verification, HTTP portal endpoints, input validation, and UI navigation:

```bash
cd tshare_flutter

# Run Dart static analysis (0 warnings / 0 errors required)
dart analyze

# Run all unit, service, and widget test suites
flutter test
```

### ✅ Test Suite Highlights
* **`WireProtocol Tests`**: Validates CRC32 calculation, packet framing, and block header serialization roundtrips.
* **`VerifyService Tests`**: Validates chunked SHA-256 computation and exact pairwise file match/mismatch verdicts.
* **`Loopback Transfer Tests`**: Executes full loopback sender-to-receiver block transmission with on-the-fly checksum validation.
* **`LAN File Server Tests`**: Verifies portal HTML serving, file downloads, and path-traversal vulnerability rejection (`../`, nested paths).
* **`NetworkInfo Tests`**: Validates IPv4 parsing and malformed IP rejection.
* **`Widget Tests`**: Verifies 5-tab top navigation switcher, rotary dial gestures, and UI hit-testing.

---

## 🤝 Contributing

Contributions, bug reports, and suggestions are welcome!
1. Fork the Project
2. Create your Feature Branch (`git checkout -b feature/AmazingFeature`)
3. Ensure static analysis and tests pass (`dart analyze && flutter test`)
4. Commit your Changes (`git commit -m 'Add AmazingFeature'`)
5. Push to the Branch (`git push origin feature/AmazingFeature`)
6. Open a Pull Request

---

## 📄 License

Distributed under the MIT License. See `LICENSE` for more information.
