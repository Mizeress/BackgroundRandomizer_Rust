# Desktop Background Randomizer

This project is a lightweight tool to periodically randomize your desktop wallpaper. Picking and sticking with a single wallpaper gets a little boring, so I originally wrote a Java application to handle rotating it automatically. However, keeping the JVM running constantly in the background was heavier than necessary—so I rewrote it in Rust.

This Rust rewrite compiles to native, low-footprint binaries and uses an event-driven architecture instead of polling or idling in memory. Currently, scheduling targets **Windows** (via Windows Task Scheduler), with cross-platform support for **Linux** and **macOS** planned.

## Architecture

The workspace is split into focused binaries and shared internal libraries:

- [Background Randomizer (`random-bg`)](#background-randomizer)
- [Watchdog Daemon (`random-bg-daemon`)](#watchdog-daemon)
- [Scheduler (`scheduler`)](#scheduler)
- [Config Parser (`config-parser`)](#config-parser)
- [Config Manager (`TBD`)](#config-manager)

### Background Randomizer
**Package:** `random-bg` (Binary)

A one-shot executable triggered on a schedule by the OS. When invoked, it reads the active `config.toml`, selects a random valid image (`jpg`, `jpeg`, `png`, `bmp`, `gif`) from the configured directory, applies it as the desktop wallpaper, and exits immediately.

### Watchdog Daemon
**Package:** `random-bg-daemon` (Binary)

A lightweight background process that hooks into native OS file-system events (`notify`) to watch `config.toml` for changes. On startup—and whenever a valid edit is saved—it applies the wallpaper scaling mode and invokes `scheduler` to sync the OS task schedule.

### Scheduler
**Package:** `scheduler` (Library)

An internal library responsible for creating and updating the OS-level scheduled task (`schtasks` on Windows) that triggers `random-bg` at the configured interval.

### Config Parser
**Package:** `config-parser` (Library)

A shared internal library that serves as the single source of truth for configuration handling. It resolves the OS-standard config directory (`dirs`), auto-generates a default `config.toml` if one doesn't exist yet, parses TOML via `serde` and `toml`, and validates fields into strongly-typed Rust structures.

### Config Manager
**Package:** `TBD` *(Planned)*

A convenience UI tool for safely editing and managing `config.toml`.

---

## Configuration

Both `random-bg` and `random-bg-daemon` look for `config.toml` in your OS's standard configuration directory. If the file does not exist yet, a default `config.toml` pointing to your system `Pictures` folder is generated automatically on first run:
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

## Build, Install & Run

This project uses [`just`](https://github.com) to automate building, installing, and managing the background service. (If you don't have `just` installed yet, run `cargo install just`.)

### Full Setup (Recommended)
Build release binaries, copy them to `%LOCALAPPDATA%\random-bg` (or `~/.local/bin`), add `random-bg-daemon` to your system startup, and launch it immediately:
```bash
just enable
```

### Available `just` Recipes
- **`just build`** — Compiles release binaries in `target/release/`.
- **`just install`** — Stops any running `random-bg-daemon` instance, builds release binaries, and copies them to the install directory.
- **`just enable`** — Runs `install`, creates a boot/login startup shortcut (`BackgroundRandomizer.lnk` on Windows), and starts `random-bg-daemon`.
- **`just clean`** — Removes Cargo build artifacts (`cargo clean`).
- **`just uninstall`** — Stops `random-bg-daemon`, deletes the scheduled task, removes the startup shortcut, and deletes the installed binaries and `config.toml`.

### Manual Testing (Without Installing)
- **Trigger a one-shot wallpaper change:** `cargo run --release -p random-bg`
- **Run the daemon in the foreground:** `cargo run --release -p random-bg-daemon`

---

## Cleanup / Uninstall

To completely remove the background service, scheduled task, startup entry, installed binaries, and configuration files:
```bash
just uninstall
```

To also remove compiled build artifacts from this repository:
```bash
just clean
```
