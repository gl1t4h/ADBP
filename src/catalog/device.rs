use crate::model::{CommandSpec, FieldSpec, Risk, flag};

pub static COMMANDS: &[CommandSpec] = &[
    CommandSpec {
        id: "devices.list",
        tab: "devices",
        title: "List connected devices",
        summary: "Show every phone, headset, or emulator that the ADB server can see.",
        syntax: "adb devices [-l]",
        template: "devices {flags}",
        flags: &[flag("long", "Long output, with model and product (-l)", "-l")],
        ..CommandSpec::HOST
    },
    CommandSpec {
        id: "devices.list_long",
        tab: "devices",
        title: "List devices with details",
        summary: "List devices with product, model, device name, and transport ID.",
        syntax: "adb devices -l",
        template: "devices -l",
        ..CommandSpec::HOST
    },
    CommandSpec {
        id: "devices.track",
        tab: "devices",
        title: "Track device changes",
        summary: "Keep the command open and print a new line whenever a device connects or disconnects.",
        syntax: "adb track-devices [-l] [--proto-text | --proto-binary]",
        template: "track-devices {flags}",
        flags: &[
            flag("long", "Legacy long output (-l)", "-l"),
            flag("proto_text", "Protobuf text output (--proto-text)", "--proto-text"),
            flag("proto_binary", "Protobuf binary output (--proto-binary)", "--proto-binary"),
        ],
        target: crate::model::Target::Host,
        long_running: true,
        ..CommandSpec::HOST
    },
    CommandSpec {
        id: "devices.version",
        tab: "devices",
        title: "ADB version",
        summary: "Print the ADB client and server version and the installed executable path.",
        syntax: "adb version",
        template: "version",
        ..CommandSpec::HOST
    },
    CommandSpec {
        id: "devices.help",
        tab: "devices",
        title: "ADB help",
        summary: "Show the complete help text from the installed ADB executable.",
        syntax: "adb help",
        template: "help",
        ..CommandSpec::HOST
    },
    CommandSpec {
        id: "devices.state",
        tab: "devices",
        title: "Get device state",
        summary: "Print the current state of the selected device: device, offline, or bootloader.",
        syntax: "adb get-state",
        template: "get-state",
        ..CommandSpec::DEVICE
    },
    CommandSpec {
        id: "devices.serial",
        tab: "devices",
        title: "Get serial number",
        summary: "Print the serial number of the selected device.",
        syntax: "adb get-serialno",
        template: "get-serialno",
        ..CommandSpec::DEVICE
    },
    CommandSpec {
        id: "devices.devpath",
        tab: "devices",
        title: "Get device path",
        summary: "Print the USB or transport path of the selected device.",
        syntax: "adb get-devpath",
        template: "get-devpath",
        ..CommandSpec::DEVICE
    },
    CommandSpec {
        id: "devices.start_server",
        tab: "devices",
        title: "Start ADB server",
        summary: "Make sure the ADB background server is running on this computer.",
        syntax: "adb start-server",
        template: "start-server",
        refresh_devices_after: true,
        ..CommandSpec::HOST
    },
    CommandSpec {
        id: "devices.kill_server",
        tab: "devices",
        title: "Stop ADB server",
        summary: "Stop the ADB server. Every active ADB connection closes until a new command starts it again.",
        syntax: "adb kill-server",
        template: "kill-server",
        risk: Risk::Caution,
        refresh_devices_after: true,
        ..CommandSpec::HOST
    },
    CommandSpec {
        id: "devices.reconnect",
        tab: "devices",
        title: "Reconnect all devices",
        summary: "Close host-side connections and force ADB to reconnect every device.",
        syntax: "adb reconnect",
        template: "reconnect",
        risk: Risk::Caution,
        refresh_devices_after: true,
        ..CommandSpec::HOST
    },
    CommandSpec {
        id: "devices.reconnect_device",
        tab: "devices",
        title: "Reconnect from device side",
        summary: "Ask the device daemon to drop its connection so the host reconnects.",
        syntax: "adb reconnect device",
        template: "reconnect device",
        risk: Risk::Caution,
        refresh_devices_after: true,
        ..CommandSpec::HOST
    },
    CommandSpec {
        id: "devices.reconnect_offline",
        tab: "devices",
        title: "Reset offline devices",
        summary: "Reset offline and unauthorized devices so ADB can try to reconnect them.",
        syntax: "adb reconnect offline",
        template: "reconnect offline",
        risk: Risk::Caution,
        refresh_devices_after: true,
        ..CommandSpec::HOST
    },
    CommandSpec {
        id: "devices.server_status",
        tab: "devices",
        title: "ADB server status",
        summary: "Show server configuration: USB backend, mDNS backend, log file, and version.",
        syntax: "adb server-status",
        template: "server-status",
        notes: "Available in ADB 37 and newer. Use it to check whether mDNS discovery is enabled for wireless debugging.",
        ..CommandSpec::HOST
    },
    CommandSpec {
        id: "devices.host_features",
        tab: "devices",
        title: "Host ADB features",
        summary: "List the protocol features supported by the ADB server on this computer.",
        syntax: "adb host-features",
        template: "host-features",
        ..CommandSpec::HOST
    },
    CommandSpec {
        id: "devices.features",
        tab: "devices",
        title: "Device ADB features",
        summary: "List the protocol features supported by both the ADB server and the selected device.",
        syntax: "adb features",
        template: "features",
        ..CommandSpec::DEVICE
    },
    CommandSpec {
        id: "devices.wait",
        tab: "devices",
        title: "Wait for device state",
        summary: "Pause until a device reaches the chosen state. Useful before scripted commands.",
        syntax: "adb wait-for[-TRANSPORT]-STATE",
        template: "wait-for-{transport}-{state}",
        notes: "Transport: any, usb, or local. State: device, recovery, rescue, sideload, bootloader, or disconnect.",
        fields: &[
            FieldSpec::sel(
                "transport",
                "Transport",
                "any",
                &[("any", "any"), ("usb", "usb"), ("local", "local")],
            ),
            FieldSpec::sel(
                "state",
                "State",
                "device",
                &[
                    ("device", "device"),
                    ("recovery", "recovery"),
                    ("rescue", "rescue"),
                    ("sideload", "sideload"),
                    ("bootloader", "bootloader"),
                    ("disconnect", "disconnect"),
                ],
            ),
        ],
        target: crate::model::Target::Host,
        long_running: true,
        ..CommandSpec::HOST
    },
    CommandSpec {
        id: "devices.attach",
        tab: "devices",
        title: "Attach a USB device",
        summary: "Re-attach a previously detached USB device so ADB can use it again.",
        syntax: "adb attach SERIAL",
        template: "attach {serial}",
        notes: "Only valid with the libusb backend. The serial can be a device serial or USB address.",
        fields: &[FieldSpec::text("serial", "Device serial or USB address", "usb:1-3 or 1WMHHB6GTR2244", "", true)],
        risk: Risk::Caution,
        refresh_devices_after: true,
        ..CommandSpec::HOST
    },
    CommandSpec {
        id: "devices.detach",
        tab: "devices",
        title: "Detach a USB device",
        summary: "Detach a USB device so another process on this computer can use it.",
        syntax: "adb detach SERIAL",
        template: "detach {serial}",
        notes: "Only valid with the libusb backend. The serial can be a device serial or USB address.",
        fields: &[FieldSpec::text("serial", "Device serial or USB address", "usb:1-3 or 1WMHHB6GTR2244", "", true)],
        risk: Risk::Caution,
        refresh_devices_after: true,
        ..CommandSpec::HOST
    },
];
