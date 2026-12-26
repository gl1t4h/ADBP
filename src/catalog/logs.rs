use crate::model::{CommandSpec, FieldSpec, Risk, flag, flag_on};

const FORMATS: &[(&str, &str)] = &[
    ("threadtime", "threadtime"),
    ("brief", "brief"),
    ("process", "process"),
    ("tag", "tag"),
    ("thread", "thread"),
    ("raw", "raw"),
    ("time", "time"),
    ("long", "long"),
];

pub static COMMANDS: &[CommandSpec] = &[
    CommandSpec {
        id: "logs.logcat",
        tab: "logs",
        title: "Logcat (filtered dump)",
        summary: "Dump recent device logs with a chosen format, line count, and optional tag filters, then stop.",
        syntax: "adb shell logcat [options] [filterspec]",
        template: "logcat {flags} {format} {tail} {file} {pid} {filter}",
        notes: "Filter specs look like `ActivityManager:I *:S` (tag:priority). Priorities: V, D, I, W, E, F, S. For a continuous stream, use Live log stream.",
        fields: &[
            FieldSpec::pref_sel("format", "Format (-v)", "-v", "threadtime", FORMATS),
            FieldSpec::pref_val("tail", "Last N lines (-t)", "200", "-t", "200"),
            FieldSpec::opt("file", "Also write to device file (-f)", "/sdcard/logcat.txt", "-f"),
            FieldSpec::opt("pid", "Only this PID (--pid)", "e.g. 1234", "--pid"),
            FieldSpec::extra("filter", "Tag filters (raw)", "ActivityManager:I *:S"),
        ],
        flags: &[
            flag_on("dump", "Dump and exit (-d)", "-d"),
            flag("silent", "Use filter specs as silent filters (-s)", "-s"),
        ],
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "logs.logcat_live",
        tab: "logs",
        title: "Live log stream",
        summary: "Stream logcat continuously. Use Stop in the console to end the stream.",
        syntax: "adb shell logcat -v FORMAT -T N [filterspec]",
        template: "logcat {format} {tail} {filter}",
        notes: "Starts with the last 50 matching lines, then follows new entries. Stop ends the stream.",
        fields: &[
            FieldSpec::pref_sel("format", "Format (-v)", "-v", "threadtime", FORMATS),
            FieldSpec::pref_val("tail", "Start with last N lines (-T)", "50", "-T", "50"),
            FieldSpec::extra("filter", "Tag filters (raw)", "ActivityManager:I *:S"),
        ],
        long_running: true,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "logs.logcat_clear",
        tab: "logs",
        title: "Clear the log buffer",
        summary: "Erase all current logcat buffers on the device.",
        syntax: "adb shell logcat -c",
        template: "logcat -c",
        notes: "Cleared logs cannot be recovered.",
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "logs.logcat_size",
        tab: "logs",
        title: "Show log buffer sizes",
        summary: "Print each log buffer's configured and consumed size.",
        syntax: "adb shell logcat -g",
        template: "logcat -g",
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "logs.logcat_set_size",
        tab: "logs",
        title: "Set log buffer size",
        summary: "Resize the logcat ring buffers. The size applies to the main buffers.",
        syntax: "adb shell logcat -G SIZE",
        template: "logcat -G {size}",
        fields: &[FieldSpec::sel(
            "size",
            "Buffer size",
            "1M",
            &[("64K", "64K"), ("256K", "256K"), ("1M", "1M"), ("4M", "4M"), ("16M", "16M")],
        )],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "logs.logcat_help",
        tab: "logs",
        title: "Logcat help",
        summary: "Print the device's full logcat help, including buffer and format options.",
        syntax: "adb shell logcat --help",
        template: "logcat --help",
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "logs.bugreport",
        tab: "logs",
        title: "Collect a bug report",
        summary: "Collect system logs, dumps, and diagnostics into a zip file. Leave the path empty for bugreport.zip.",
        syntax: "adb bugreport [PATH]",
        template: "bugreport {path}",
        notes: "Can take several minutes on a busy device. If PATH is a folder, the report is saved inside it. The console shows ADB progress.",
        fields: &[FieldSpec::save("path", "Local report path or folder (optional)", "bugreport.zip or a folder", "", false)],
        risk: Risk::Caution,
        long_running: true,
        ..CommandSpec::DEVICE
    },
    CommandSpec {
        id: "logs.jdwp",
        tab: "logs",
        title: "List JDWP processes",
        summary: "List PIDs of processes that expose a Java debugger (JDWP) transport.",
        syntax: "adb jdwp",
        template: "jdwp",
        ..CommandSpec::DEVICE
    },
    CommandSpec {
        id: "logs.dumpsys_list",
        tab: "logs",
        title: "List dumpsys services",
        summary: "List the system service names accepted by `dumpsys`.",
        syntax: "adb shell dumpsys -l",
        template: "dumpsys -l",
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "logs.dumpsys_generic",
        tab: "logs",
        title: "Dump any system service",
        summary: "Run `dumpsys` for a service name. Use `dumpsys -l` to see available names.",
        syntax: "adb shell dumpsys SERVICE",
        template: "dumpsys {service}",
        fields: &[FieldSpec::val("service", "Service", "battery", "battery")],
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "logs.dumpsys_battery",
        tab: "logs",
        title: "Battery state",
        summary: "Dump battery level, charging status, health, voltage, and temperature.",
        syntax: "adb shell dumpsys battery",
        template: "dumpsys battery",
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "logs.dumpsys_battery_reset",
        tab: "logs",
        title: "Reset battery test state",
        summary: "Undo any battery level or charging state overrides used for testing.",
        syntax: "adb shell dumpsys battery reset",
        template: "dumpsys battery reset",
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "logs.dumpsys_meminfo",
        tab: "logs",
        title: "Memory information",
        summary: "Dump memory use for the whole system or for one package.",
        syntax: "adb shell dumpsys meminfo [PACKAGE]",
        template: "dumpsys meminfo {package}",
        fields: &[FieldSpec::text("package", "Package name (optional)", "com.example.app (empty = summary)", "", false)],
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "logs.dumpsys_cpuinfo",
        tab: "logs",
        title: "CPU usage",
        summary: "Dump CPU load and recent process CPU usage.",
        syntax: "adb shell dumpsys cpuinfo",
        template: "dumpsys cpuinfo",
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "logs.dumpsys_activity",
        tab: "logs",
        title: "Activity manager dump",
        summary: "Dump activities, processes, intents, and other Activity Manager state.",
        syntax: "adb shell dumpsys activity [SECTION]",
        template: "dumpsys activity {section}",
        notes: "Useful sections: activities, top, processes, intents, broadcasts, providers. Leave the default for the activity stack list.",
        fields: &[FieldSpec::val("section", "Section", "activities", "activities")],
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "logs.dumpsys_window",
        tab: "logs",
        title: "Window manager dump",
        summary: "Dump window stacks, focus, displays, and input method windows.",
        syntax: "adb shell dumpsys window [SECTION]",
        template: "dumpsys window {section}",
        notes: "Useful sections: windows, displays, tokens, sessions, input-method.",
        fields: &[FieldSpec::val("section", "Section", "windows", "windows")],
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "logs.dumpsys_display",
        tab: "logs",
        title: "Display manager dump",
        summary: "Dump display devices, modes, density, and rotation state.",
        syntax: "adb shell dumpsys display",
        template: "dumpsys display",
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "logs.dumpsys_connectivity",
        tab: "logs",
        title: "Connectivity dump",
        summary: "Dump network requests, transports, and connectivity state.",
        syntax: "adb shell dumpsys connectivity",
        template: "dumpsys connectivity",
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "logs.dumpsys_wifi",
        tab: "logs",
        title: "Wi-Fi dump",
        summary: "Dump Wi-Fi state, saved networks, and supplicant information.",
        syntax: "adb shell dumpsys wifi",
        template: "dumpsys wifi",
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "logs.dumpsys_power",
        tab: "logs",
        title: "Power manager dump",
        summary: "Dump wake locks, power state, and battery saver information.",
        syntax: "adb shell dumpsys power",
        template: "dumpsys power",
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "logs.dumpsys_audio",
        tab: "logs",
        title: "Audio dump",
        summary: "Dump audio devices, streams, players, and recording state.",
        syntax: "adb shell dumpsys audio",
        template: "dumpsys audio",
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "logs.dumpsys_package",
        tab: "logs",
        title: "Package manager dump",
        summary: "Dump Package Manager state for one package or for all packages.",
        syntax: "adb shell dumpsys package [PACKAGE]",
        template: "dumpsys package {package}",
        fields: &[FieldSpec::text("package", "Package name (optional)", "com.example.app (empty = all)", "", false)],
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "logs.dumpsys_gfxinfo",
        tab: "logs",
        title: "Graphics performance info",
        summary: "Dump frame timing and rendering statistics for a package.",
        syntax: "adb shell dumpsys gfxinfo [PACKAGE]",
        template: "dumpsys gfxinfo {package}",
        fields: &[FieldSpec::text("package", "Package name (optional)", "com.example.app", "", false)],
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "logs.dumpsys_usagestats",
        tab: "logs",
        title: "Usage statistics",
        summary: "Dump app usage events and daily usage statistics.",
        syntax: "adb shell dumpsys usagestats",
        template: "dumpsys usagestats",
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "logs.dumpsys_surfaceflinger",
        tab: "logs",
        title: "SurfaceFlinger dump",
        summary: "Dump display layers, composition, and frame scheduling information.",
        syntax: "adb shell dumpsys SurfaceFlinger",
        template: "dumpsys SurfaceFlinger",
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "logs.dumpsys_alarm",
        tab: "logs",
        title: "Alarm manager dump",
        summary: "Dump scheduled alarms and alarm batches.",
        syntax: "adb shell dumpsys alarm",
        template: "dumpsys alarm",
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "logs.dumpsys_notification",
        tab: "logs",
        title: "Notification manager dump",
        summary: "Dump active and recent notifications and their ranking.",
        syntax: "adb shell dumpsys notification",
        template: "dumpsys notification",
        ..CommandSpec::SHELL
    },
];
