use crate::model::{CommandSpec, FieldSpec, Risk, flag, flag_on};

const ROTATIONS: &[(&str, &str)] = &[
    ("", "Keep current"),
    ("0", "0 — natural"),
    ("1", "1 — 90°"),
    ("2", "2 — 180°"),
    ("3", "3 — 270°"),
];
const ROTATION_MODES: &[(&str, &str)] = &[("", "Show current"), ("free", "free"), ("lock", "lock")];
const FIXED_ROTATION: &[(&str, &str)] = &[
    ("", "Show current"),
    ("enabled", "enabled"),
    ("disabled", "disabled"),
    ("default", "default"),
];
const BOOL_CHOICES: &[(&str, &str)] = &[("true", "true"), ("false", "false")];
pub static COMMANDS: &[CommandSpec] = &[
    CommandSpec {
        id: "display.wm_size_get",
        tab: "display",
        title: "Get screen size",
        summary: "Print the current display resolution in pixels.",
        syntax: "adb shell wm size",
        template: "wm size",
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "display.wm_size_set",
        tab: "display",
        title: "Set screen size",
        summary: "Override the logical display resolution for testing. Use `reset` to restore it.",
        syntax: "adb shell wm size [reset | WxH] [-d DISPLAY_ID]",
        template: "wm size {size} {display}",
        notes: "Example: 1080x1920. Invalid or tiny sizes can make the device hard to use. `reset` restores the real size.",
        fields: &[
            FieldSpec::val("size", "Size", "reset or 1080x1920", "1080x1920").hint("reset, or width x height in pixels"),
            FieldSpec::opt("display", "Display ID (-d)", "Default display", "-d"),
        ],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "display.wm_density_get",
        tab: "display",
        title: "Get screen density",
        summary: "Print the current display density in dpi.",
        syntax: "adb shell wm density",
        template: "wm density",
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "display.wm_density_set",
        tab: "display",
        title: "Set screen density",
        summary: "Override the display density for testing. Use `reset` to restore the real density.",
        syntax: "adb shell wm density [reset | DENSITY] [-d DISPLAY_ID]",
        template: "wm density {density} {display}",
        notes: "Typical values: 160 (mdpi), 240 (hdpi), 320 (xhdpi), 420 (xxhdpi), 480 (xxxhdpi). `reset` restores the real density.",
        fields: &[
            FieldSpec::val("density", "Density", "reset or 420", "420").hint("reset, or dpi such as 320 or 480"),
            FieldSpec::opt("display", "Display ID (-d)", "Default display", "-d"),
        ],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "display.wm_scaling",
        tab: "display",
        title: "Set display scaling mode",
        summary: "Turn display scaling off or let Android choose it automatically.",
        syntax: "adb shell wm scaling [off|auto] [-d DISPLAY_ID]",
        template: "wm scaling {mode} {display}",
        fields: &[
            FieldSpec::sel("mode", "Scaling", "auto", &[("auto", "auto"), ("off", "off")]),
            FieldSpec::opt("display", "Display ID (-d)", "Default display", "-d"),
        ],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "display.wm_dismiss_keyguard",
        tab: "display",
        title: "Dismiss the lock screen",
        summary: "Dismiss the keyguard. Android still asks for authentication when the lock is secure.",
        syntax: "adb shell wm dismiss-keyguard",
        template: "wm dismiss-keyguard",
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "display.wm_disable_blur",
        tab: "display",
        title: "Disable window blur",
        summary: "Enable or disable background blur behind windows, which can help performance testing.",
        syntax: "adb shell wm disable-blur [true|false]",
        template: "wm disable-blur {value}",
        fields: &[FieldSpec::sel("value", "Disable blur", "true", BOOL_CHOICES)],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "display.wm_user_rotation",
        tab: "display",
        title: "User rotation",
        summary: "Show, free, or lock the user rotation mode and rotation angle.",
        syntax: "adb shell wm user-rotation [-d DISPLAY_ID] [free|lock] [ROTATION]",
        template: "wm user-rotation {display} {mode} {rotation}",
        notes: "Leave mode and rotation at their empty defaults to print the current setting.",
        fields: &[
            FieldSpec::opt("display", "Display ID (-d)", "Default display", "-d"),
            FieldSpec::opt_sel("mode", "Mode", "", "", ROTATION_MODES),
            FieldSpec::opt_sel("rotation", "Rotation", "", "", ROTATIONS),
        ],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "display.wm_fixed_rotation",
        tab: "display",
        title: "Fixed-to-user rotation",
        summary: "Show or set whether apps must follow the user rotation instead of requesting their own.",
        syntax: "adb shell wm fixed-to-user-rotation [-d DISPLAY_ID] [enabled|disabled|default]",
        template: "wm fixed-to-user-rotation {display} {value}",
        fields: &[
            FieldSpec::opt("display", "Display ID (-d)", "Default display", "-d"),
            FieldSpec::opt_sel("value", "Setting", "", "", FIXED_ROTATION),
        ],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "display.wm_set_ignore_orientation",
        tab: "display",
        title: "Ignore app orientation requests",
        summary: "Tell the window manager to ignore orientation requests from apps on a display.",
        syntax: "adb shell wm set-ignore-orientation-request [-d DISPLAY_ID] [true|false]",
        template: "wm set-ignore-orientation-request {display} {value}",
        fields: &[
            FieldSpec::opt("display", "Display ID (-d)", "Default display", "-d"),
            FieldSpec::sel("value", "Ignore requests", "false", BOOL_CHOICES),
        ],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "display.wm_get_ignore_orientation",
        tab: "display",
        title: "Get ignore-orientation setting",
        summary: "Print whether the window manager ignores app orientation requests.",
        syntax: "adb shell wm get-ignore-orientation-request [-d DISPLAY_ID]",
        template: "wm get-ignore-orientation-request {display}",
        fields: &[FieldSpec::opt("display", "Display ID (-d)", "Default display", "-d")],
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "display.wm_raw",
        tab: "display",
        title: "Window manager command (raw)",
        summary: "Run any other `wm` subcommand, such as folded-area, set-letterbox-style, or dump-visible-window-views.",
        syntax: "adb shell wm ARGS...",
        template: "wm {args}",
        notes: "Start with `help` to list every subcommand supported by this device. Arguments are passed as a raw remote shell fragment.",
        fields: &[FieldSpec::raw("args", "wm arguments", "help", "help", true)],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "display.screenshot_device",
        tab: "display",
        title: "Take a screenshot on device",
        summary: "Capture the display to a PNG file on the device. Pull it afterward to view it on the PC.",
        syntax: "adb shell screencap [-p] [-d DISPLAY_ID] FILENAME",
        template: "screencap {flags} {display} {file}",
        notes: "For a one-click capture saved straight to this computer, use Screenshot to computer instead.",
        fields: &[
            FieldSpec::val("file", "Device image path", "/sdcard/screenshot.png", "/sdcard/screenshot.png"),
            FieldSpec::opt("display", "Display ID (-d)", "Default display", "-d"),
        ],
        flags: &[flag_on("png", "Save as PNG (-p)", "-p")],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "display.screenshot_pc",
        tab: "display",
        title: "Screenshot to computer",
        summary: "Capture the display and save the PNG directly on this computer.",
        syntax: "adb exec-out screencap -p > screenshot.png",
        template: "exec-out screencap -p",
        notes: "Raw PNG bytes go straight to the chosen local file. A relative path is resolved from the folder where ADBP was started.",
        fields: &[FieldSpec::save("path", "Local PNG file", "screenshot.png", "screenshot.png", true)],
        redirect_stdout_field: "path",
        ..CommandSpec::DEVICE
    },
    CommandSpec {
        id: "display.screenrecord",
        tab: "display",
        title: "Record the screen",
        summary: "Record an MP4 of the display to the device. Stop it from the console, or let the time limit end it.",
        syntax: "adb shell screenrecord [options] FILENAME",
        template: "screenrecord {flags} {size} {bitrate} {timelimit} {file}",
        notes: "Default limit is 180 seconds (maximum). Recording runs in real time; pull the file afterward. Default bit rate is 20 Mbps; --bit-rate takes bits per second (for example 6000000).",
        fields: &[
            FieldSpec::val("file", "Device video path", "/sdcard/demo.mp4", "/sdcard/demo.mp4"),
            FieldSpec::opt("size", "Video size (--size)", "1280x720", "--size"),
            FieldSpec::opt("bitrate", "Bit rate in bps (--bit-rate)", "6000000", "--bit-rate"),
            FieldSpec::pref_val("timelimit", "Time limit in seconds (--time-limit)", "180", "--time-limit", "30"),
        ],
        flags: &[
            flag("rotate", "Rotate output 90° (--rotate)", "--rotate"),
            flag("verbose", "Show recording details (--verbose)", "--verbose"),
        ],
        risk: Risk::Caution,
        long_running: true,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "display.screenrecord_help",
        tab: "display",
        title: "Screenrecord help",
        summary: "Show the device's own screenrecord options and supported sizes.",
        syntax: "adb shell screenrecord --help",
        template: "screenrecord --help",
        ..CommandSpec::SHELL
    },
];
