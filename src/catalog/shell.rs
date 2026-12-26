use crate::model::{Choices, CommandSpec, FieldSpec, Risk, flag};

const SOURCES: Choices = &[
    ("", "Default source"),
    ("touchscreen", "touchscreen"),
    ("keyboard", "keyboard"),
    ("mouse", "mouse"),
    ("trackball", "trackball"),
    ("dpad", "dpad"),
    ("gamepad", "gamepad"),
    ("touchnavigation", "touchnavigation"),
    ("joystick", "joystick"),
    ("stylus", "stylus"),
    ("touchpad", "touchpad"),
];

const MOTION_ACTIONS: Choices = &[
    ("DOWN", "DOWN"),
    ("UP", "UP"),
    ("MOVE", "MOVE"),
    ("CANCEL", "CANCEL"),
];

pub static COMMANDS: &[CommandSpec] = &[
    CommandSpec {
        id: "shell.run",
        tab: "shell",
        title: "Run a shell command",
        summary: "Execute one command on the device without opening an interactive shell.",
        syntax: "adb shell [options] COMMAND...",
        template: "shell {flags} {escape} {command}",
        notes: "Examples: getprop ro.build.version.release, pm list packages -3, dumpsys battery. The command is sent as one remote shell string, so quotes inside it are preserved.",
        fields: &[
            FieldSpec::raw("command", "Shell command", "getprop ro.build.version.release", "getprop ro.build.version.release", true),
            FieldSpec::opt("escape", "Escape character (-e)", "none or a character", "-e"),
        ],
        flags: &[
            flag("no_stdin", "Do not read stdin (-n)", "-n"),
            flag("no_pty", "Disable PTY allocation (-T)", "-T"),
            flag("pty", "Allocate a PTY if on a TTY (-t)", "-t"),
            flag("force_pty", "Force PTY allocation (-tt)", "-tt"),
            flag("no_exit_codes", "Disable remote exit codes (-x)", "-x"),
        ],
        ..CommandSpec::DEVICE
    },
    CommandSpec {
        id: "shell.interactive",
        tab: "shell",
        title: "Open an interactive shell",
        summary: "Start a live `adb shell`. Type each line in the console's input box and press Enter.",
        syntax: "adb shell",
        template: "shell",
        notes: "Use the input row at the bottom of the console. Type `exit` or press Stop to end the session.",
        long_running: true,
        ..CommandSpec::DEVICE
    },
    CommandSpec {
        id: "shell.exec_out",
        tab: "shell",
        title: "Exec-out (raw command)",
        summary: "Run a shell command without a PTY and with no shell protocol wrapper, for raw stdout.",
        syntax: "adb exec-out COMMAND...",
        template: "exec-out {command}",
        notes: "Useful for text output and for piping binary data. This console shows text only; for screenshots use Display & Media → Screenshot to computer.",
        fields: &[FieldSpec::raw("command", "Shell command", "getprop ro.product.model", "getprop ro.product.model", true)],
        ..CommandSpec::DEVICE
    },
    CommandSpec {
        id: "shell.ime_list",
        tab: "shell",
        title: "List input methods",
        summary: "List installed keyboards and input methods (IME).",
        syntax: "adb shell ime list [-s] [-a]",
        template: "ime list {flags}",
        flags: &[
            flag("short", "Short output (-s)", "-s"),
            flag("all", "Include all IMEs (-a)", "-a"),
        ],
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "shell.ime_enable",
        tab: "shell",
        title: "Enable an input method",
        summary: "Enable an installed keyboard or input method (IME).",
        syntax: "adb shell ime enable [--user USER_ID] ID",
        template: "ime enable {user} {id}",
        fields: &[
            FieldSpec::text("id", "IME ID", "com.example/.MyIme", "", true),
            FieldSpec::opt("user", "User ID", "0 or current", "--user"),
        ],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "shell.ime_disable",
        tab: "shell",
        title: "Disable an input method",
        summary: "Disable an installed keyboard or input method (IME).",
        syntax: "adb shell ime disable [--user USER_ID] ID",
        template: "ime disable {user} {id}",
        fields: &[
            FieldSpec::text("id", "IME ID", "com.example/.MyIme", "", true),
            FieldSpec::opt("user", "User ID", "0 or current", "--user"),
        ],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "shell.ime_set",
        tab: "shell",
        title: "Set the active input method",
        summary: "Switch the selected user's active keyboard or input method (IME).",
        syntax: "adb shell ime set [--user USER_ID] ID",
        template: "ime set {user} {id}",
        fields: &[
            FieldSpec::text("id", "IME ID", "com.example/.MyIme", "", true),
            FieldSpec::opt("user", "User ID", "0 or current", "--user"),
        ],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "shell.input_text",
        tab: "shell",
        title: "Type text",
        summary: "Enter text into the focused text field on the device.",
        syntax: "adb shell input [<source>] [-d DISPLAY_ID] text TEXT",
        template: "input {source} {display} text {text}",
        notes: "Some apps and keyboards need %s instead of a literal space. Use ASCII text for best results.",
        fields: &[
            FieldSpec::opt_sel("source", "Input source", "", "", SOURCES),
            FieldSpec::opt("display", "Display ID", "Default display", "-d"),
            FieldSpec::val("text", "Text", "hello%sworld", "hello%sworld").hint("Use %s for a space if literal spaces do not work"),
        ],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "shell.input_keyevent",
        tab: "shell",
        title: "Send a key event",
        summary: "Press a key by key code name or number, such as KEYCODE_HOME or KEYCODE_BACK.",
        syntax: "adb shell input [<source>] [-d DISPLAY_ID] keyevent [options] KEYCODE",
        template: "input {source} {display} keyevent {flags} {keycode}",
        notes: "Common names: KEYCODE_HOME, KEYCODE_BACK, KEYCODE_APP_SWITCH, KEYCODE_POWER, KEYCODE_WAKEUP, KEYCODE_SLEEP, KEYCODE_ENTER, KEYCODE_VOLUME_UP, KEYCODE_VOLUME_DOWN, KEYCODE_MENU. Use `input keyevent --help` on newer devices for more.",
        fields: &[
            FieldSpec::opt_sel("source", "Input source", "", "", SOURCES),
            FieldSpec::opt("display", "Display ID", "Default display", "-d"),
            FieldSpec::raw("keycode", "Key code", "KEYCODE_HOME", "KEYCODE_HOME", true),
        ],
        flags: &[
            flag("longpress", "Long press (--longpress)", "--longpress"),
            flag("doubletap", "Double tap (--doubletap)", "--doubletap"),
        ],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "shell.input_tap",
        tab: "shell",
        title: "Tap a screen position",
        summary: "Send a tap at pixel coordinates (x, y) on the device display.",
        syntax: "adb shell input [<source>] [-d DISPLAY_ID] tap X Y",
        template: "input {source} {display} tap {x} {y}",
        notes: "Coordinates are physical pixels. Check the size with Display & Media → Get screen size.",
        fields: &[
            FieldSpec::opt_sel("source", "Input source", "", "", SOURCES),
            FieldSpec::opt("display", "Display ID", "Default display", "-d"),
            FieldSpec::val("x", "X", "540", "540"),
            FieldSpec::val("y", "Y", "960", "960"),
        ],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "shell.input_swipe",
        tab: "shell",
        title: "Swipe",
        summary: "Swipe from one screen coordinate to another over a chosen duration.",
        syntax: "adb shell input [<source>] [-d DISPLAY_ID] swipe X1 Y1 X2 Y2 [DURATION_MS]",
        template: "input {source} {display} swipe {x1} {y1} {x2} {y2} {duration}",
        fields: &[
            FieldSpec::opt_sel("source", "Input source", "", "", SOURCES),
            FieldSpec::opt("display", "Display ID", "Default display", "-d"),
            FieldSpec::val("x1", "Start X", "540", "540"),
            FieldSpec::val("y1", "Start Y", "1600", "1600"),
            FieldSpec::val("x2", "End X", "540", "540"),
            FieldSpec::val("y2", "End Y", "600", "600"),
            FieldSpec::val("duration", "Duration (ms)", "300", "300"),
        ],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "shell.input_drag",
        tab: "shell",
        title: "Drag and drop",
        summary: "Press, hold, drag, and release between two screen positions.",
        syntax: "adb shell input [<source>] [-d DISPLAY_ID] draganddrop X1 Y1 X2 Y2 [DURATION_MS]",
        template: "input {source} {display} draganddrop {x1} {y1} {x2} {y2} {duration}",
        fields: &[
            FieldSpec::opt_sel("source", "Input source", "", "", SOURCES),
            FieldSpec::opt("display", "Display ID", "Default display", "-d"),
            FieldSpec::val("x1", "Start X", "540", "540"),
            FieldSpec::val("y1", "Start Y", "1600", "1600"),
            FieldSpec::val("x2", "End X", "540", "540"),
            FieldSpec::val("y2", "End Y", "600", "600"),
            FieldSpec::val("duration", "Duration (ms)", "800", "800"),
        ],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "shell.input_press",
        tab: "shell",
        title: "Trackball press",
        summary: "Press the trackball button using the default trackball input source.",
        syntax: "adb shell input press",
        template: "input press",
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "shell.input_roll",
        tab: "shell",
        title: "Trackball roll",
        summary: "Roll the trackball by a horizontal and vertical delta.",
        syntax: "adb shell input roll DX DY",
        template: "input roll {dx} {dy}",
        fields: &[
            FieldSpec::val("dx", "Horizontal delta", "1", "1"),
            FieldSpec::val("dy", "Vertical delta", "1", "1"),
        ],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "shell.input_motion",
        tab: "shell",
        title: "Send a motion event",
        summary: "Send a low-level DOWN, UP, MOVE, or CANCEL touch event at a coordinate.",
        syntax: "adb shell input [<source>] [-d DISPLAY_ID] motionevent ACTION X Y",
        template: "input {source} {display} motionevent {action} {x} {y}",
        notes: "For a complete gesture, send DOWN, one or more MOVE events, then UP at the same display.",
        fields: &[
            FieldSpec::opt_sel("source", "Input source", "", "", SOURCES),
            FieldSpec::opt("display", "Display ID", "Default display", "-d"),
            FieldSpec::sel("action", "Action", "DOWN", MOTION_ACTIONS),
            FieldSpec::val("x", "X", "540", "540"),
            FieldSpec::val("y", "Y", "960", "960"),
        ],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "shell.input_keycombination",
        tab: "shell",
        title: "Send a key combination",
        summary: "Press several keys together, such as Ctrl + A. Key order matters.",
        syntax: "adb shell input keycombination [-t DURATION_MS] KEYCODE1 KEYCODE2...",
        template: "input keycombination {duration} {keys}",
        notes: "Requires a device that supports the keycombination command (Android 14+ / recent input tool). Separate key codes with spaces.",
        fields: &[
            FieldSpec::opt("duration", "Hold duration in ms (-t)", "e.g. 200", "-t"),
            FieldSpec::raw("keys", "Key codes", "KEYCODE_CTRL_LEFT KEYCODE_A", "KEYCODE_CTRL_LEFT KEYCODE_A", true),
        ],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
];
