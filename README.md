# Desktop Background Randomizer

This project is a lightweight tool to periodically randomize your desktop wallpaper. Picking and sticking with a single wallpaper gets a little boring, so I originally wrote a Java application to handle rotating it automatically. However, keeping the JVM running constantly in the background was heavier than necessary—so I rewrote it in Rust.

This Rust rewrite compiles to native, low-footprint binaries and uses an event-driven architecture instead of polling or idling in memory. Currently, scheduling targets **Windows** (via Windows Task Scheduler), with cross-platform support for **Linux** and **macOS** planned.

## Architecture

The workspace is split into focused binaries and shared internal libraries:

- [Background Randomizer (`random-bg`)](#background-randomizer)
- [Watchdog Daemon (`daemon`)](#watchdog-daemon)
- [Scheduler (`scheduler`)](#scheduler)
- [Config Parser (`config-parser`)](#config-parser)
- [Config Manager (`TBD`)](#config-manager)

### Background Randomizer
**Package:** `random-bg` (Binary)

A one-shot executable triggered on a schedule by the OS. When invoked, it reads the active `config.toml`, selects a random valid image (`jpg`, `jpeg`, `png`, `bmp`, `gif`) from the configured directory, applies it as the desktop wallpaper using the configured scaling mode, and exits immediately.

### Watchdog Daemon
**Package:** `daemon` (Binary)

A lightweight background process that hooks into native OS file-system events (`notify`) to watch `config.toml` for changes. On startup—and whenever a valid edit is saved—it automatically invokes `scheduler` to sync the OS task schedule.

### Scheduler
**Package:** `scheduler` (Library)

An internal library responsible for creating and updating the OS-level scheduled task (`schtasks` on Windows) that triggers `random-bg` at the configured interval.

### Config Parser
**Package:** `config-parser` (Library)

A shared internal library that serves as the single source of truth for configuration handling. It resolves the OS-standard config directory (`dirs`), parses `config.toml` via `serde` and `toml`, and validates fields into strongly-typed Rust structures.

### Config Manager
**Package:** `TBD` *(Planned)*

A convenience UI tool for safely editing and managing `config.toml`.

---

## Configuration

Both `random-bg` and `daemon` look for `config.toml` in your OS's standard configuration directory:
- **Windows:** `%APPDATA%\random-bg\config.toml` (`C:\Users\<User>\AppData\Roaming\random-bg\config.toml`)
- **Linux:** `~/.config/random-bg/config.toml`
- **macOS:** `~/Library/Application Support/random-bg/config.toml`

### Example `config.toml`
```toml
directory = 'C:\Users\YourName\Pictures\Wallpapers'
wallpaper_mode = "crop" # Options: center, crop, fit, span, stretch, tile
interval_minutes = 30
```

---

## Build & Run

### 1. Build the Workspace
Build both `random-bg` and `daemon` (release mode is recommended so `random-bg` runs silently without a console window on Windows):
```bash
cargo build --release
```

### 2. Test a One-Shot Wallpaper Change
Run `random-bg` manually once to verify your `config.toml` and wallpaper directory work:
```bash
cargo run --release -p random-bg
```

### 3. Start the Watchdog Daemon
Run `daemon` to register the scheduled task and begin watching `config.toml` for live updates:
```bash
cargo run --release -p daemon
```
*(Tip: To have the schedule update automatically on boot/login, add a shortcut to `target\release\daemon.exe` in your Windows Startup folder via `Win + R` -> `shell:startup`.)*

---

## Cleanup / Uninstall

If you want to stop automatic wallpaper changes and remove the scheduled task from Windows:

1. **Stop the daemon** if it is currently running (`Ctrl + C` in its terminal, or end `daemon.exe` in Task Manager).
2. **Delete the Windows Scheduled Task:**
   ```powershell
   schtasks /Delete /TN "RandomBg" /F
   ```
3. *(Optional)* Remove your configuration folder at `%APPDATA%\random-bg` and delete the compiled `target/` directory with `cargo clean`.
