use crate::model::{CommandSpec, FieldSpec, Risk};

const SPEEDS: &[(&str, &str)] = &[
    ("full", "full (no limit)"),
    ("gsm", "gsm"),
    ("hscsd", "hscsd"),
    ("gprs", "gprs"),
    ("edge", "edge"),
    ("umts", "umts"),
    ("hsdpa", "hsdpa"),
    ("lte", "lte"),
    ("evdo", "evdo"),
];
const DELAYS: &[(&str, &str)] = &[("none", "none"), ("gprs", "gprs"), ("edge", "edge"), ("umts", "umts")];

pub static COMMANDS: &[CommandSpec] = &[
    CommandSpec {
        id: "emulator.raw",
        tab: "emulator",
        title: "Emulator console command",
        summary: "Send any console command to the emulator through `adb emu`.",
        syntax: "adb emu COMMAND [ARGS...]",
        template: "emu {args}",
        notes: "Only works when the selected device is an emulator. Choose the emulator in the device picker (for example emulator-5554). Start with `help` or `avd status`.",
        fields: &[FieldSpec::raw_args("args", "Console command", "avd status", "avd status")],
        risk: Risk::Caution,
        ..CommandSpec::DEVICE
    },
    CommandSpec {
        id: "emulator.help",
        tab: "emulator",
        title: "Emulator console help",
        summary: "Ask the emulator console to list its available commands.",
        syntax: "adb emu help",
        template: "emu help",
        ..CommandSpec::DEVICE
    },
    CommandSpec {
        id: "emulator.avd_name",
        tab: "emulator",
        title: "Show AVD name",
        summary: "Print the name of the Android Virtual Device running in the emulator.",
        syntax: "adb emu avd name",
        template: "emu avd name",
        ..CommandSpec::DEVICE
    },
    CommandSpec {
        id: "emulator.avd_status",
        tab: "emulator",
        title: "Show AVD status",
        summary: "Print whether the emulator is running, loading, or stopped.",
        syntax: "adb emu avd status",
        template: "emu avd status",
        ..CommandSpec::DEVICE
    },
    CommandSpec {
        id: "emulator.kill",
        tab: "emulator",
        title: "Kill the emulator",
        summary: "Terminate the emulator process immediately.",
        syntax: "adb emu kill",
        template: "emu kill",
        notes: "Unsaved state in the emulator is lost, as if the power were cut.",
        risk: Risk::Destructive,
        refresh_devices_after: true,
        ..CommandSpec::DEVICE
    },
    CommandSpec {
        id: "emulator.geo_fix",
        tab: "emulator",
        title: "Set GPS location",
        summary: "Send a simulated GPS fix to the emulator.",
        syntax: "adb emu geo fix LONGITUDE LATITUDE [ALTITUDE]",
        template: "emu geo fix {longitude} {latitude} {altitude}",
        notes: "Longitude comes first. Example: -122.084, 37.422 is Googleplex in Mountain View.",
        fields: &[
            FieldSpec::val("longitude", "Longitude", "-122.084", "-122.084"),
            FieldSpec::val("latitude", "Latitude", "37.422", "37.422"),
            FieldSpec::text("altitude", "Altitude in meters (optional)", "0", "", false),
        ],
        risk: Risk::Caution,
        ..CommandSpec::DEVICE
    },
    CommandSpec {
        id: "emulator.network_status",
        tab: "emulator",
        title: "Network status",
        summary: "Show the emulator's simulated network speed and latency settings.",
        syntax: "adb emu network status",
        template: "emu network status",
        ..CommandSpec::DEVICE
    },
    CommandSpec {
        id: "emulator.network_speed",
        tab: "emulator",
        title: "Set network speed",
        summary: "Simulate a slower mobile network profile in the emulator.",
        syntax: "adb emu network speed SPEED",
        template: "emu network speed {speed}",
        fields: &[FieldSpec::sel("speed", "Speed profile", "full", SPEEDS)],
        risk: Risk::Caution,
        ..CommandSpec::DEVICE
    },
    CommandSpec {
        id: "emulator.network_delay",
        tab: "emulator",
        title: "Set network latency",
        summary: "Simulate network delay in the emulator.",
        syntax: "adb emu network delay DELAY",
        template: "emu network delay {delay}",
        fields: &[FieldSpec::sel("delay", "Latency profile", "none", DELAYS)],
        risk: Risk::Caution,
        ..CommandSpec::DEVICE
    },
    CommandSpec {
        id: "emulator.sms_send",
        tab: "emulator",
        title: "Send an SMS to the emulator",
        summary: "Inject a text message from a simulated phone number into the emulator.",
        syntax: "adb emu sms send PHONE_NUMBER MESSAGE",
        template: "emu sms send {phone} {message}",
        notes: "The default number is a common emulator test port. Use a short message without control characters.",
        fields: &[
            FieldSpec::val("phone", "Sender number", "15555215554", "15555215554"),
            FieldSpec::raw("message", "Message", "Hello from ADBP", "Hello from ADBP", true),
        ],
        risk: Risk::Caution,
        ..CommandSpec::DEVICE
    },
    CommandSpec {
        id: "emulator.power_status",
        tab: "emulator",
        title: "Emulator power status",
        summary: "Show the emulator's simulated battery and power state.",
        syntax: "adb emu power status",
        template: "emu power status",
        ..CommandSpec::DEVICE
    },
    CommandSpec {
        id: "emulator.rotate",
        tab: "emulator",
        title: "Rotate the emulator",
        summary: "Rotate the emulated device display by 90 degrees.",
        syntax: "adb emu rotate",
        template: "emu rotate",
        risk: Risk::Caution,
        ..CommandSpec::DEVICE
    },
    CommandSpec {
        id: "emulator.redir_list",
        tab: "emulator",
        title: "List emulator port redirections",
        summary: "List host-to-guest port redirections configured in the emulator console.",
        syntax: "adb emu redir list",
        template: "emu redir list",
        ..CommandSpec::DEVICE
    },
    CommandSpec {
        id: "emulator.redir_add",
        tab: "emulator",
        title: "Add emulator port redirection",
        summary: "Redirect a host TCP port to a port inside the emulator.",
        syntax: "adb emu redir add PROTOCOL:HOST_PORT:GUEST_PORT",
        template: "emu redir add {spec}",
        notes: "Example: tcp:5000:6000 forwards host port 5000 to guest port 6000.",
        fields: &[FieldSpec::val("spec", "Redirection", "tcp:5000:6000", "tcp:5000:6000")],
        risk: Risk::Caution,
        ..CommandSpec::DEVICE
    },
];
