@echo off
setlocal
cd /d "%~dp0"

echo ============================================
echo   TSHARE -- Native Rust Launcher (Windows)
echo ============================================

if exist "tshare.exe" (
    start "" "tshare.exe"
    exit /b 0
)

if exist "target\release\tshare.exe" (
    start "" "target\release\tshare.exe"
    exit /b 0
)

if exist "target\debug\tshare.exe" (
    start "" "target\debug\tshare.exe"
    exit /b 0
)

where cargo >nul 2>&1
if errorlevel 1 (
    echo [ERROR] Rust (cargo) is not installed and no pre-built tshare.exe was found.
    echo Install Rust from https://rustup.rs/ or download tshare-windows-x86_64.exe from GitHub Actions.
    pause
    exit /b 1
)

echo [BUILD] Building TShare release executable (first-time setup)...
cargo build --release
if errorlevel 1 (
    echo [ERROR] Build failed.
    pause
    exit /b 1
)

start "" "target\release\tshare.exe"
endlocal
