use crate::model::{CommandSpec, FieldSpec, Risk, flag, flag_on};

const NAMESPACES: &[(&str, &str)] = &[("system", "system"), ("secure", "secure"), ("global", "global")];
const RESET_NAMESPACES: &[(&str, &str)] = &[("global", "global"), ("secure", "secure")];
const ON_OFF: &[(&str, &str)] = &[("enable", "enable"), ("disable", "disable")];
const RESET_MODES: &[(&str, &str)] = &[
    ("untrusted_defaults", "untrusted_defaults"),
    ("untrusted_clear", "untrusted_clear"),
    ("trusted_defaults", "trusted_defaults"),
];
const REBOOT_MODES: &[(&str, &str)] = &[
    ("", "System (default)"),
    ("bootloader", "bootloader"),
    ("recovery", "recovery"),
    ("sideload", "sideload"),
    ("sideload-auto-reboot", "sideload-auto-reboot"),
];
const STAYON_MODES: &[(&str, &str)] = &[
    ("usb", "usb"),
    ("ac", "ac"),
    ("wireless", "wireless"),
    ("true", "true (always on while plugged in)"),
    ("false", "false (off)"),
];
const BIND_HINT: &str = "Use column:type:value, where type is s (string), i (int), l (long), f (float), or d (double).";

pub static COMMANDS: &[CommandSpec] = &[
    // ---------- top-level ADB power & filesystem control ----------
    CommandSpec {
        id: "system.reboot",
        tab: "system",
        title: "Reboot the device",
        summary: "Restart Android, or reboot into bootloader, recovery, or sideload mode.",
        syntax: "adb reboot [bootloader|recovery|sideload|sideload-auto-reboot]",
        template: "reboot {mode}",
        notes: "All apps close and unsaved work is lost. `sideload` boots recovery and starts sideload mode.",
        fields: &[FieldSpec::opt_sel("mode", "Reboot mode", "", "", REBOOT_MODES)],
        risk: Risk::Destructive,
        refresh_devices_after: true,
        ..CommandSpec::DEVICE
    },
    CommandSpec {
        id: "system.sideload",
        tab: "system",
        title: "Sideload an OTA package",
        summary: "Send a full OTA package to a device that is already in recovery sideload mode.",
        syntax: "adb sideload OTAPACKAGE",
        template: "sideload {ota}",
        notes: "Boot the device into sideload mode first (recovery → Apply update from ADB, or use Reboot → sideload). Sideloading replaces system software.",
        fields: &[FieldSpec::file("ota", "OTA package")],
        risk: Risk::Destructive,
        long_running: true,
        refresh_devices_after: true,
        ..CommandSpec::DEVICE
    },
    CommandSpec {
        id: "system.remount",
        tab: "system",
        title: "Remount partitions read-write",
        summary: "Remount system partitions read-write so files can be changed. Needs root or a userdebug build.",
        syntax: "adb remount [-R]",
        template: "remount {flags}",
        notes: "-R automatically reboots the device when a reboot is needed for the remount.",
        flags: &[flag("reboot", "Reboot automatically if required (-R)", "-R")],
        risk: Risk::Caution,
        refresh_devices_after: true,
        ..CommandSpec::DEVICE
    },
    CommandSpec {
        id: "system.root",
        tab: "system",
        title: "Restart adbd as root",
        summary: "Restart the device daemon with root permissions. Only works on userdebug or eng builds.",
        syntax: "adb root",
        template: "root",
        risk: Risk::Caution,
        refresh_devices_after: true,
        ..CommandSpec::DEVICE
    },
    CommandSpec {
        id: "system.unroot",
        tab: "system",
        title: "Restart adbd without root",
        summary: "Restart the device daemon with normal shell permissions.",
        syntax: "adb unroot",
        template: "unroot",
        risk: Risk::Caution,
        refresh_devices_after: true,
        ..CommandSpec::DEVICE
    },

    // ---------- svc ----------
    CommandSpec {
        id: "system.svc_stayon",
        tab: "system",
        title: "Keep the screen on while charging",
        summary: "Control the `svc power stayon` setting for USB, AC, or wireless charging.",
        syntax: "adb shell svc power stayon [true|false|usb|ac|wireless]",
        template: "svc power stayon {mode}",
        fields: &[FieldSpec::sel("mode", "Stay on while", "usb", STAYON_MODES)],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "system.svc_reboot",
        tab: "system",
        title: "Reboot with a reason",
        summary: "Reboot the device through the power service, optionally recording a reason string.",
        syntax: "adb shell svc power reboot [reason]",
        template: "svc power reboot {reason}",
        fields: &[FieldSpec::text("reason", "Reboot reason (optional)", "e.g. update", "", false)],
        risk: Risk::Destructive,
        refresh_devices_after: true,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "system.svc_shutdown",
        tab: "system",
        title: "Power off the device",
        summary: "Shut down the device completely through the power service.",
        syntax: "adb shell svc power shutdown",
        template: "svc power shutdown",
        risk: Risk::Destructive,
        refresh_devices_after: true,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "system.svc_data",
        tab: "system",
        title: "Enable or disable mobile data",
        summary: "Turn the mobile data connection on or off.",
        syntax: "adb shell svc data enable|disable",
        template: "svc data {mode}",
        fields: &[FieldSpec::sel("mode", "Mobile data", "enable", ON_OFF)],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "system.svc_wifi",
        tab: "system",
        title: "Enable or disable Wi-Fi",
        summary: "Turn Wi-Fi on or off through the device's service manager.",
        syntax: "adb shell svc wifi enable|disable",
        template: "svc wifi {mode}",
        fields: &[FieldSpec::sel("mode", "Wi-Fi", "enable", ON_OFF)],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "system.svc_bluetooth",
        tab: "system",
        title: "Enable or disable Bluetooth",
        summary: "Turn Bluetooth on or off. Not all devices expose this svc command.",
        syntax: "adb shell svc bluetooth enable|disable",
        template: "svc bluetooth {mode}",
        fields: &[FieldSpec::sel("mode", "Bluetooth", "enable", ON_OFF)],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "system.svc_nfc",
        tab: "system",
        title: "Enable or disable NFC",
        summary: "Turn NFC on or off. Not all devices expose this svc command.",
        syntax: "adb shell svc nfc enable|disable",
        template: "svc nfc {mode}",
        fields: &[FieldSpec::sel("mode", "NFC", "enable", ON_OFF)],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "system.svc_usb_get",
        tab: "system",
        title: "Get USB functions",
        summary: "Print the USB functions the device currently exposes.",
        syntax: "adb shell svc usb getFunctions",
        template: "svc usb getFunctions",
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "system.svc_usb_set",
        tab: "system",
        title: "Set USB functions",
        summary: "Change the USB functions the device exposes, such as mtp or adb.",
        syntax: "adb shell svc usb setFunctions FUNCTIONS",
        template: "svc usb setFunctions {functions}",
        notes: "Examples: mtp, ptp, rndis, midi, adb. Some combinations are platform-specific. Removing adb can drop this connection.",
        fields: &[FieldSpec::raw("functions", "USB functions", "mtp,adb", "mtp,adb", true).hint("Comma-separated, for example mtp,adb")],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },

    // ---------- settings ----------
    CommandSpec {
        id: "system.settings_list",
        tab: "system",
        title: "List settings in a namespace",
        summary: "Print all keys and values in the system, secure, or global settings table.",
        syntax: "adb shell settings list [--user USER_ID] NAMESPACE",
        template: "settings list {user} {namespace}",
        fields: &[
            FieldSpec::sel("namespace", "Namespace", "system", NAMESPACES),
            FieldSpec::opt("user", "User ID (--user)", "0 or current", "--user"),
        ],
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "system.settings_get",
        tab: "system",
        title: "Get a setting",
        summary: "Read one setting value from the system, secure, or global namespace.",
        syntax: "adb shell settings get [--user USER_ID] NAMESPACE [PACKAGE] KEY",
        template: "settings get {user} {namespace} {pkg} {key}",
        notes: "Examples: system screen_brightness, secure enabled_accessibility_services, global airplane_mode_on. Leave PACKAGE empty for normal settings.",
        fields: &[
            FieldSpec::sel("namespace", "Namespace", "system", NAMESPACES),
            FieldSpec::val("key", "Key", "screen_brightness", "screen_brightness"),
            FieldSpec::opt("pkg", "Package (optional, for per-package settings)", "com.example.app", ""),
            FieldSpec::opt("user", "User ID (--user)", "0 or current", "--user"),
        ],
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "system.settings_put",
        tab: "system",
        title: "Change a setting",
        summary: "Write a value to the system, secure, or global settings table.",
        syntax: "adb shell settings put [--user USER_ID] NAMESPACE [PACKAGE] KEY VALUE",
        template: "settings put {user} {namespace} {pkg} {key} {value}",
        notes: "Some keys need special permissions. Use reset, or change the value back, to undo. Example: system screen_brightness with value 128.",
        fields: &[
            FieldSpec::sel("namespace", "Namespace", "system", NAMESPACES),
            FieldSpec::val("key", "Key", "screen_brightness", "screen_brightness"),
            FieldSpec::val("value", "Value", "128", "128"),
            FieldSpec::opt("pkg", "Package (optional, for per-package settings)", "com.example.app", ""),
            FieldSpec::opt("user", "User ID (--user)", "0 or current", "--user"),
        ],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "system.settings_delete",
        tab: "system",
        title: "Delete a setting",
        summary: "Remove a key from a settings table, returning it to the system default if one exists.",
        syntax: "adb shell settings delete [--user USER_ID] NAMESPACE KEY",
        template: "settings delete {user} {namespace} {key}",
        fields: &[
            FieldSpec::sel("namespace", "Namespace", "system", NAMESPACES),
            FieldSpec::val("key", "Key", "screen_brightness", "screen_brightness"),
            FieldSpec::opt("user", "User ID (--user)", "0 or current", "--user"),
        ],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "system.settings_reset",
        tab: "system",
        title: "Reset settings to defaults",
        summary: "Reset global or secure settings, either untrusted defaults or trusted defaults.",
        syntax: "adb shell settings reset [--user USER_ID] NAMESPACE RESET_MODE",
        template: "settings reset {user} {namespace} {target}",
        notes: "Use with care: this resets settings across apps. RESET_MODE is untrusted_defaults, untrusted_clear, or trusted_defaults.",
        fields: &[
            FieldSpec::sel("namespace", "Namespace", "global", RESET_NAMESPACES),
            FieldSpec::sel("target", "Reset mode", "untrusted_defaults", RESET_MODES),
            FieldSpec::opt("user", "User ID (--user)", "0 or current", "--user"),
        ],
        risk: Risk::Destructive,
        ..CommandSpec::SHELL
    },

    // ---------- properties & process tools ----------
    CommandSpec {
        id: "system.getprop_all",
        tab: "system",
        title: "List all system properties",
        summary: "Print every Android system property and its current value.",
        syntax: "adb shell getprop",
        template: "getprop",
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "system.getprop",
        tab: "system",
        title: "Get a system property",
        summary: "Read one Android system property, such as the Android version or build fingerprint.",
        syntax: "adb shell getprop PROPERTY",
        template: "getprop {property}",
        notes: "Useful properties: ro.build.version.release, ro.build.version.sdk, ro.product.model, ro.product.manufacturer, ro.build.fingerprint, ro.serialno, ro.debuggable.",
        fields: &[FieldSpec::val("property", "Property", "ro.build.version.release", "ro.build.version.release")],
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "system.setprop",
        tab: "system",
        title: "Set a system property",
        summary: "Change a writable Android system property until the next reboot.",
        syntax: "adb shell setprop PROPERTY VALUE",
        template: "setprop {property} {value}",
        notes: "Example: debug.layout true shows layout bounds. Set debug.layout false to undo. Many properties are read-only or need root.",
        fields: &[
            FieldSpec::val("property", "Property", "debug.layout", "debug.layout"),
            FieldSpec::val("value", "Value", "true", "true"),
        ],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "system.ps",
        tab: "system",
        title: "List running processes",
        summary: "Show processes on the device with PID, user, and name.",
        syntax: "adb shell ps [-A] [-f] [FILTER]",
        template: "ps {flags} {filter}",
        fields: &[FieldSpec::text("filter", "Name filter", "e.g. systemui (optional)", "", false)],
        flags: &[
            flag_on("all", "Show all processes (-A)", "-A"),
            flag("full", "Full-format listing (-f)", "-f"),
        ],
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "system.top",
        tab: "system",
        title: "Process snapshot (top)",
        summary: "Show one batch snapshot of the busiest processes, sorted by CPU use.",
        syntax: "adb shell top -b -n 1 -m 15",
        template: "top -b -n 1 -m 15",
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "system.pidof",
        tab: "system",
        title: "Find a process ID",
        summary: "Print the PID of a running process by name.",
        syntax: "adb shell pidof PROCESS",
        template: "pidof {name}",
        fields: &[FieldSpec::val("name", "Process name", "system_server", "system_server")],
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "system.kill",
        tab: "system",
        title: "Kill a process",
        summary: "Send a signal to a process by PID. Killing system processes can reboot or destabilize the device.",
        syntax: "adb shell kill [-9] PID",
        template: "kill {flags} {pid}",
        fields: &[FieldSpec::text("pid", "Process ID", "1234", "", true)],
        flags: &[flag("force", "Send SIGKILL (-9)", "-9")],
        risk: Risk::Destructive,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "system.date",
        tab: "system",
        title: "Show device date and time",
        summary: "Print the device's current date, time, and time zone.",
        syntax: "adb shell date",
        template: "date",
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "system.uptime",
        tab: "system",
        title: "Show device uptime",
        summary: "Print how long the device has been running and its load averages.",
        syntax: "adb shell uptime",
        template: "uptime",
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "system.uname",
        tab: "system",
        title: "Show kernel information",
        summary: "Print the kernel name, host, version, and CPU architecture.",
        syntax: "adb shell uname -a",
        template: "uname -a",
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "system.id",
        tab: "system",
        title: "Show shell user identity",
        summary: "Print the user and group IDs of the ADB shell session (shell, root, or an app UID).",
        syntax: "adb shell id",
        template: "id",
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "system.service_list",
        tab: "system",
        title: "List binder services",
        summary: "List the system services registered with the service manager.",
        syntax: "adb shell service list",
        template: "service list",
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "system.cmd_list",
        tab: "system",
        title: "List cmd services",
        summary: "List every service name accepted by the `cmd` command on this device.",
        syntax: "adb shell cmd -l",
        template: "cmd -l",
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "system.cmd_run",
        tab: "system",
        title: "Run a system service command",
        summary: "Call any Android system service through `cmd`. This reaches services that have no dedicated ADB command.",
        syntax: "adb shell cmd SERVICE ARGS...",
        template: "cmd {service} {args}",
        notes: "Default `package help` lists Package Manager commands. Try `cmd -l` to see every service, and `cmd <service> help` for its subcommands. Arguments are passed as a raw remote shell fragment.",
        fields: &[
            FieldSpec::val("service", "Service", "package", "package"),
            FieldSpec::raw("args", "Service arguments", "help", "help", true),
        ],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },

    // ---------- content providers ----------
    CommandSpec {
        id: "system.content_query",
        tab: "system",
        title: "Query a content provider",
        summary: "Read rows from a content URI with optional projection, selection, and sort order.",
        syntax: "adb shell content query --uri URI [options]",
        template: "content query --uri {uri} {user} {projection} {where} {sort}",
        notes: "Example URI: content://settings/system. Use --projection name:value to pick columns, quotes inside --where are sent to the provider.",
        fields: &[
            FieldSpec::val("uri", "Content URI", "content://settings/system", "content://settings/system"),
            FieldSpec::opt("projection", "Columns (--projection)", "name:value", "--projection"),
            FieldSpec::opt("where", "Selection (--where)", "name='screen_brightness'", "--where"),
            FieldSpec::opt("sort", "Sort order (--sort)", "name ASC", "--sort"),
            FieldSpec::opt("user", "User ID (--user)", "0 or current", "--user"),
        ],
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "system.content_insert",
        tab: "system",
        title: "Insert into a content provider",
        summary: "Create a new row in a content provider.",
        syntax: "adb shell content insert --uri URI --bind COLUMN:TYPE:VALUE",
        template: "content insert --uri {uri} {user} {binding}",
        notes: BIND_HINT,
        fields: &[
            FieldSpec::val("uri", "Content URI", "content://settings/system", "content://settings/system"),
            FieldSpec::pref_val("binding", "Value binding (--bind)", "name:s:my_setting", "--bind", "name:s:my_setting"),
            FieldSpec::opt("user", "User ID (--user)", "0 or current", "--user"),
        ],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "system.content_update",
        tab: "system",
        title: "Update content provider rows",
        summary: "Change values in rows that match a selection.",
        syntax: "adb shell content update --uri URI --where SELECTION --bind COLUMN:TYPE:VALUE",
        template: "content update --uri {uri} {user} {where} {binding}",
        notes: BIND_HINT,
        fields: &[
            FieldSpec::val("uri", "Content URI", "content://settings/system", "content://settings/system"),
            FieldSpec::pref_val("where", "Selection (--where)", "name='screen_brightness'", "--where", "name='screen_brightness'"),
            FieldSpec::pref_val("binding", "Value binding (--bind)", "value:i:128", "--bind", "value:i:128"),
            FieldSpec::opt("user", "User ID (--user)", "0 or current", "--user"),
        ],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "system.content_delete",
        tab: "system",
        title: "Delete content provider rows",
        summary: "Delete rows that match a selection from a content provider.",
        syntax: "adb shell content delete --uri URI --where SELECTION",
        template: "content delete --uri {uri} {user} {where}",
        fields: &[
            FieldSpec::val("uri", "Content URI", "content://settings/system", "content://settings/system"),
            FieldSpec::pref_val("where", "Selection (--where)", "name='my_setting'", "--where", "name='my_setting'"),
            FieldSpec::opt("user", "User ID (--user)", "0 or current", "--user"),
        ],
        risk: Risk::Destructive,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "system.content_call",
        tab: "system",
        title: "Call a content provider method",
        summary: "Invoke a provider-defined method with an optional argument and extras.",
        syntax: "adb shell content call --uri URI --method METHOD [--arg ARG] [--extra KEY:TYPE:VALUE]",
        template: "content call --uri {uri} --method {method} {arg} {extras}",
        notes: "Provider-specific. For example, SettingsProvider exposes call methods for global and secure settings.",
        fields: &[
            FieldSpec::val("uri", "Content URI", "content://settings/system", "content://settings/system"),
            FieldSpec::text("method", "Method", "e.g. GET_global", "", true),
            FieldSpec::opt("arg", "Argument (--arg)", "optional argument", "--arg"),
            FieldSpec::extra("extras", "Extras (raw)", "--extra key:s:value"),
        ],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
];
