use crate::model::{CommandSpec, FieldSpec, Risk};

pub static COMMANDS: &[CommandSpec] = &[
    CommandSpec {
        id: "lab.raw",
        tab: "lab",
        title: "Raw ADB command",
        summary: "Type any ADB arguments and run them. Use this for new, device-specific, or uncommon commands.",
        syntax: "adb [GLOBAL_OPTIONS] ARGS...",
        template: "{args}",
        notes: "Arguments are split with shell-like quoting, so spaces in a path need quotes. The selected device serial is added as `-s SERIAL` automatically. Examples: `devices -l`, `shell wm size`, `install \"C:\\APKs\\My App.apk\"`.",
        fields: &[FieldSpec::raw_args("args", "Arguments after adb", "devices -l", "devices -l")],
        risk: Risk::Destructive,
        refresh_devices_after: true,
        ..CommandSpec::DEVICE
    },
    CommandSpec {
        id: "lab.sqlite",
        tab: "lab",
        title: "Open a SQLite database",
        summary: "Start the device's sqlite3 shell on a database file. Type SQL or dot-commands in the console input row.",
        syntax: "adb shell sqlite3 DATABASE",
        template: "sqlite3 {database}",
        notes: "Useful dot-commands: .tables, .schema, .dump. Production app databases usually need root or run-as access. Type .quit or press Stop to finish.",
        fields: &[FieldSpec::text("database", "Database path on device", "/data/data/com.example.app/databases/app.db", "", true)],
        risk: Risk::Caution,
        long_running: true,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "lab.testharness",
        tab: "lab",
        title: "Enable test harness (factory reset)",
        summary: "Reset a test device into the Android test harness state using `cmd testharness enable`.",
        syntax: "adb shell cmd testharness enable",
        template: "cmd testharness enable",
        notes: "This performs a factory reset of a test device, then applies test-friendly settings: no lock screen, no setup wizard, no auto-sync, no automatic updates, and some preinstalled security apps disabled. Only use it on a disposable test device.",
        risk: Risk::Destructive,
        long_running: true,
        refresh_devices_after: true,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "lab.server_nodaemon",
        tab: "lab",
        title: "Run ADB server in foreground",
        summary: "Start the ADB server in the current process without detaching. Intended for debugging ADB itself.",
        syntax: "adb server nodaemon",
        template: "server nodaemon",
        notes: "Stop any running ADB server first with Stop ADB server. The command keeps running until you press Stop. The --one-device global option is only valid with start-server or server nodaemon.",
        risk: Risk::Caution,
        long_running: true,
        refresh_devices_after: true,
        ..CommandSpec::HOST
    },
];
