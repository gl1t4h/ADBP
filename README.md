# ADBP — Android Debug Bridge Panel

ADBP turns ADB into a desktop control panel. Every ADB command becomes a clickable button. Each button has a short explanation, its syntax, editable fields, option checkboxes, a live command preview, and a **Run** action. You do not need to remember terminal flags.

ADBP is a native Rust app built with [egui/eframe](https://github.com/emilk/egui). It runs on Windows, macOS, and Linux.

## Features

- **291 command buttons in 14 tabs**, plus a Start dashboard and a Favorites page.
- **Command cards**: description, notes, syntax, fields, checkboxes, copyable `adb …` preview, and Run.
- **Global search** (`Ctrl+F`) across titles, IDs, summaries, syntax, fields, flags, notes, and tab names.
- **Device picker** populated from `adb devices -l`, with `Automatic` mode. The selected serial is added as `-s SERIAL` for device commands only.
- **Console** with streamed stdout/stderr, status pill, elapsed time, exit code, copy, clear, Stop, and an input row for commands that read stdin (for example `sqlite3` and interactive `shell`).
- **History** of recent runs with timing, exit code, Copy, and Run again.
- **Two-step safety** for destructive commands. Red `CONFIRM` commands open a dialog with the exact command before anything runs. Amber `CHANGES DEVICE` commands run directly. Safe commands run directly.
- **Inline validation** for missing required fields.
- **ADB setup**: auto-detect, custom path, file browser, live version check, and an automatic Platform Tools download on Windows.
- **Persistence** of favorites, field values, checkbox states, device choice, last tab, and console state.

## Command coverage

ADBP covers the complete top-level `adb --help` command set from Android SDK Platform Tools 37.x:

`devices`, `connect`, `disconnect`, `pair`, `mdns`, `push`, `pull`, `sync`, `shell`, `emu`, `logcat`, `install`, `install-multi-package`, `uninstall`, `bugreport`, `jdwp`, `backup`, `restore`, `root`, `unroot`, `remount`, `reboot`, `sideload`, `disable-verity`, `enable-verity`, `keygen`, `version`, `help`, `start-server`, `kill-server`, `reconnect`, `offline`, `attach`, `detach`, `wait-for-*`, `get-state`, `get-serialno`, `get-devpath`, `exec-out`, `track-devices`, `track-jdwp`, `features`, `host-features`, `host-status`, `server-status`, `list`, `forward`, `reverse`, `transport`, and raw arguments.

It also covers the common device-side tools through `adb shell` and their documented options: `am`, `pm`, `dpm`, `cmd`, `input`, `wm`, `settings`, `svc`, `locksettings`, `dumpsys`, `content`, `logcat`, `sqlite3`, plus file and process commands.

The 14 command tabs:

| Tab | What it holds |
| --- | --- |
| Devices & Server | Device list, ADB server, transports, JDWP, `wait-for-*`, raw command builder |
| Wireless & Ports | `pair`, `connect`, `disconnect`, `mdns`, TCP/IP mode, `forward`, `reverse` |
| Install & Apps | APK installs, split installs, uninstall, permissions, AppOps, staged sessions |
| Packages & Users | `pm` list/enable/disable/clear/suspend/compile, users, storage locations |
| Permissions & AppOps | Runtime permissions, AppOps policies, roles, device admins, special access |
| Files & Sync | `push`, `pull`, `sync`, `exec-out`, file and folder operations, screenshots |
| Shell & Input | Key events, text input, taps, swipes, gestures, clipboard, interactive shell |
| Activities & Intents | Start activities, services, broadcasts, force-stop, instrumentation, `dumpsys activity` |
| Display & Media | Display size/density, screen power, screen records, media scans, window and animation settings |
| System & Control | Reboot variants, root/verity, properties, settings, locale, battery, power, connectivity |
| Logs & Diagnostics | `logcat` filters and live streams, bug reports, `dmesg`, `dumpsys`, trace, simpleperf |
| Security & Policy | Locks, passwords, encryption, SELinux, device policy, security settings |
| Emulator Console | Emulator-only commands through `adb emu` |
| Command Lab | Raw ADB command builder, SQLite shell, ADB server in foreground, test-harness reset |

Use the search box for anything not listed here, or use **Command Lab → Raw ADB command** to run arguments that are not in a card.

## Requirements

- Rust and Cargo (tested with Rust 1.100.1).
- A desktop environment supported by `eframe`.
- Android SDK Platform Tools (`adb`), or use the built-in downloader on Windows.
- For device commands: a phone or emulator with USB debugging or wireless debugging enabled.

## Build and run

```bash
cargo run --release
```

Or build a standalone binary:

```bash
cargo build --release
```

The binary is written to `target/release/adbp.exe` on Windows and `target/release/adbp` on macOS/Linux.

## ADB setup

On first start ADBP looks for `adb` in this order:

1. The path saved in the previous session.
2. The `ADB_PATH` environment variable.
3. Every folder on `PATH`.
4. `%LOCALAPPDATA%\Android\Sdk\platform-tools\` and `%LOCALAPPDATA%\ADBP\platform-tools\`.
5. `C:\adb\platform-tools\`, `C:\platform-tools\`, `C:\Android\platform-tools\`.
6. Common macOS/Linux SDK folders.
7. Next to the ADBP binary (`platform-tools\adb.exe` or `adb.exe`).

Open **ADB setup** in the top-right corner to:

- **Use this path** for a typed path (or simply `adb` if it is on `PATH`).
- **Auto-detect** the executable again.
- **Browse…** for `adb.exe`.
- **Download Platform Tools** (Windows). ADBP downloads the official archive from `https://dl.google.com/android/repository/platform-tools-latest-windows.zip`, extracts it to `%LOCALAPPDATA%\ADBP\platform-tools\`, and checks the version. On macOS/Linux this button opens the official Platform Tools page.

When ADB is missing or fails, the Start page shows a setup banner with the same actions.

## Using commands

- Pick a target in the top device picker or let `Automatic` use ADB's default device. Host commands such as `adb devices` do not receive `-s`.
- Each card shows the exact command that will run. Fields update the preview as you type.
- File fields have **Browse** buttons; save fields use a Save dialog; path fields offer **File** and **Folder** buttons.
- Click **Copy** to copy the preview command.
- Click the star on a card to pin it to **Favorites**.
- **Run** starts the command. A red **CONFIRM** card opens a confirmation dialog first.
- **Start** is used for long-running or interactive commands.

### Console

- **Output** shows the command, streamed stdout/stderr, status, elapsed time, exit code, and file output messages.
- **History** lists finished runs; use **Run again** to repeat one with the same arguments.
- **Stop** terminates the running `adb` process.
- For commands that read stdin, an **INPUT** row appears while they run. Type a line and press Enter or Send. This is useful for `sqlite3` and interactive shells.
- The chevron on the left collapses the console to a single bar.

## Safety notes

- Commands marked **CONFIRM** are destructive or broad. They always show the exact command in a dialog, and nothing runs until you press **Run command**.
- Commands marked **CHANGES DEVICE** change state without a dialog. Read the card summary and notes first.
- **Raw ADB command** always asks for confirmation. It runs the arguments you type exactly as written. The selected serial is inserted as `-s SERIAL` before them unless you clear the device selection.
- `adb sync` copies from `$ANDROID_PRODUCT_OUT` in your environment. Use the list-only option (`-l`) to preview first.
- `sideload`, `wait-for-*`, `logcat` streams, `shell`, `sqlite3`, `track-devices`, and `Run ADB server in foreground` wait until the device responds, the command is stopped, or you press Stop.
- **Clear** is ignored while a command runs. Stop it first.
- `adb root`, `remount`, `disable-verity`, `enable-verity`, and `reboot` behave differently on production devices and emulators. The card notes explain each one.

## Saved state

ADBP stores favorites, field values, flags, selected device, last tab, and console state in a small JSON file:

- Windows: `%APPDATA%\ADBP\state.json`
- macOS: `~/Library/Application Support/ADBP/state.json`
- Linux: `~/.config/ADBP/state.json`

Delete that file to reset the app to defaults. ADBP sends no telemetry. The only network request is the optional Windows Platform Tools download you start yourself.

## Tests

```bash
cargo test
```

The test suite checks:

- Command IDs are unique and tab-prefixed.
- Templates reference only fields that exist, flags are valid, and every tab has commands.
- Default field values/options/flags produce expected sample argv lines.
- `-s SERIAL` is added only for device commands.
- Every top-level `adb --help` command from Platform Tools 37.0.3 has at least one card or builder path.
- Shell-like argument splitting and preview quoting.

## Project layout

```text
src/
  main.rs          Native window bootstrap and icon
  app.rs           App state, ADB discovery/download workers, console, all UI
  model.rs         CommandSpec/FieldSpec/FlagSpec and argv/preview builder
  runner.rs        Background process runner, readers, stdin, cancel, capture
  theme.rs         Dark navy + mint theme, fonts, painted icons, shared widgets
  catalog/
    mod.rs         Tabs, lookup, search, invariants tests
    device.rs      Devices & Server
    network.rs     Wireless & Ports
    apps.rs        Install & Apps
    packages.rs    Packages & Users
    permissions.rs Permissions & AppOps
    files.rs       Files & Sync
    shell.rs       Shell & Input
    activity.rs    Activities & Intents
    display.rs     Display & Media
    system.rs      System & Control
    logs.rs        Logs & Diagnostics
    security.rs    Security & Policy
    emulator.rs    Emulator Console
    lab.rs         Command Lab
```

## Adding a command

Add a `CommandSpec` to the right module in `src/catalog/`. Use `CommandSpec::HOST` for server/host commands, `CommandSpec::DEVICE` for device commands, and `CommandSpec::SHELL` for commands that run through `adb shell`. Mark anything that can erase data or break connectivity as `Risk::Destructive` and add clear notes. `cargo test` checks that the new card is consistent.

## Known limits

- ADB must be started/available on the machine; ADBP does not bundle `adb` in the repository. It can download the official Platform Tools on Windows.
- Automatic download is Windows-only. macOS/Linux users should install Platform Tools or set the path manually.
- `adb *` commands are tied to the Platform Tools 37.x syntax. Future ADB versions may add commands that need new cards or the Raw ADB command builder.
- Interactive terminal programs that draw a full-screen TUI are not supported inside the console. Use line-based commands such as `sqlite3`.
