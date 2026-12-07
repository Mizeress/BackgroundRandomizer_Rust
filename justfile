# Use PowerShell on Windows and sh on Linux/macOS
set windows-shell := ["powershell.exe", "-NoLogo", "-Command"]
set shell := ["sh", "-cu"]

# OS-specific paths
install_dir := if os() == "windows" { env("LOCALAPPDATA") + "\\random-bg" } else { env("HOME") + "/.local/bin" }
config_dir  := if os() == "windows" { env("APPDATA") + "\\random-bg" } else { env("HOME") + "/.config/random-bg" }
startup_dir := if os() == "windows" { env("APPDATA") + "\\Microsoft\\Windows\\Start Menu\\Programs\\Startup" } else { "" }

# Default recipe when running `just` with no arguments
default:
    @just --list

# Build release binaries in target/release
build:
    cargo build --release

# Stop running daemon and copy binaries to install directory
install: build
    @{{ if os() == "windows" { "Stop-Process -Name 'random-bg-daemon' -Force -ErrorAction SilentlyContinue; New-Item -ItemType Directory -Force -Path '" + install_dir + "' | Out-Null; Copy-Item -Force 'target\\release\\random-bg.exe', 'target\\release\\random-bg-daemon.exe' '" + install_dir + "\\'; Write-Host 'Installed binaries to " + install_dir + "'" } else { "pkill -f '" + install_dir + "/random-bg-daemon' || true; mkdir -p '" + install_dir + "'; cp 'target/release/random-bg' 'target/release/random-bg-daemon' '" + install_dir + "/'; echo 'Installed binaries to " + install_dir + "'" } }}

# Create boot/login startup shortcut and launch the daemon now
enable: install
    @{{ if os() == "windows" { "$ws = New-Object -ComObject WScript.Shell; $s = $ws.CreateShortcut('" + startup_dir + "\\BackgroundRandomizer.lnk'); $s.TargetPath = '" + install_dir + "\\random-bg-daemon.exe'; $s.Save(); Start-Process '" + install_dir + "\\random-bg-daemon.exe'; Write-Host 'Enabled startup shortcut and launched daemon.'" } else { "echo 'Linux/macOS service setup goes here.'" } }}

# Remove Cargo build artifacts (target/)
clean:
    cargo clean

# Stop daemon, remove scheduled task, startup shortcut, binaries, and config
uninstall:
    @{{ if os() == "windows" { "Stop-Process -Name 'random-bg-daemon' -Force -ErrorAction SilentlyContinue; schtasks /Delete /TN 'RandomBg' /F 2>$null; Remove-Item -Force -ErrorAction SilentlyContinue '" + startup_dir + "\\BackgroundRandomizer.lnk'; Remove-Item -Recurse -Force -ErrorAction SilentlyContinue '" + install_dir + "'; Remove-Item -Recurse -Force -ErrorAction SilentlyContinue '" + config_dir + "'; Write-Host 'Uninstalled Background Randomizer completely.'" } else { "pkill -f '" + install_dir + "/random-bg-daemon' || true; rm -f '" + install_dir + "/random-bg' '" + install_dir + "/random-bg-daemon'; rm -rf '" + config_dir + "'; echo 'Uninstalled Background Randomizer.'" } }}
