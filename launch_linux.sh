#!/usr/bin/env bash
set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$SCRIPT_DIR"

echo "============================================"
echo "  TSHARE — Native Rust Launcher (Linux)"
echo "============================================"

if [ -x "./tshare" ]; then
    exec "./tshare" "$@"
elif [ -x "./target/release/tshare" ]; then
    exec "./target/release/tshare" "$@"
elif [ -x "./target/debug/tshare" ]; then
    exec "./target/debug/tshare" "$@"
fi

if ! command -v cargo >/dev/null 2>&1; then
    echo "[ERROR] Rust (cargo) is not installed and no pre-built binary was found."
    echo "Install Rust from https://rustup.rs/ and re-run this launcher."
    exit 1
fi

echo "[BUILD] Building TShare release binary (first-time setup)..."
cargo build --release
exec "./target/release/tshare" "$@"
