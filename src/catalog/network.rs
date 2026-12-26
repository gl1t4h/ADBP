use crate::model::{CommandSpec, FieldSpec, Risk, flag};

pub static COMMANDS: &[CommandSpec] = &[
    CommandSpec {
        id: "network.connect",
        tab: "network",
        title: "Connect over Wi-Fi",
        summary: "Connect to a phone or emulator listening for ADB on TCP/IP.",
        syntax: "adb connect HOST[:PORT]",
        template: "connect {host}",
        notes: "Port 5555 is used when no port is given. For Android 11+ wireless debugging, use the IP address and port on the main Wireless debugging screen (not the pairing port).",
        fields: &[FieldSpec::val("host", "Host[:port]", "192.168.1.100:5555", "192.168.1.100:5555")],
        refresh_devices_after: true,
        ..CommandSpec::HOST
    },
    CommandSpec {
        id: "network.disconnect",
        tab: "network",
        title: "Disconnect one device",
        summary: "Close the TCP/IP connection to one device.",
        syntax: "adb disconnect HOST[:PORT]",
        template: "disconnect {host}",
        fields: &[FieldSpec::val("host", "Host[:port]", "192.168.1.100:5555", "192.168.1.100:5555")],
        refresh_devices_after: true,
        ..CommandSpec::HOST
    },
    CommandSpec {
        id: "network.disconnect_all",
        tab: "network",
        title: "Disconnect all wireless devices",
        summary: "Close every TCP/IP device connection. USB devices stay connected.",
        syntax: "adb disconnect",
        template: "disconnect",
        risk: Risk::Caution,
        refresh_devices_after: true,
        ..CommandSpec::HOST
    },
    CommandSpec {
        id: "network.pair",
        tab: "network",
        title: "Pair with a pairing code",
        summary: "Pair with a device for secure wireless debugging using the 6-digit code on the phone.",
        syntax: "adb pair HOST[:PORT] [PAIRING_CODE]",
        template: "pair {host} {code}",
        notes: "Open Developer options → Wireless debugging → Pair device with pairing code. Use the IP address and port shown in that dialog, then enter the 6-digit code.",
        fields: &[
            FieldSpec::val("host", "Pairing address", "192.168.1.100:37099", "192.168.1.100:37099"),
            FieldSpec::text("code", "Pairing code", "123456", "", true).hint("6-digit code from the pairing dialog"),
        ],
        ..CommandSpec::HOST
    },
    CommandSpec {
        id: "network.pair_qr",
        tab: "network",
        title: "Pair with QR code",
        summary: "Show a QR code in the console. Scan it from the phone's wireless debugging screen.",
        syntax: "adb pair --qr",
        template: "pair --qr",
        notes: "Requires ADB 37.0.3 or newer. On the phone, choose Pair device with QR code. Stop the command after pairing finishes.",
        long_running: true,
        ..CommandSpec::HOST
    },
    CommandSpec {
        id: "network.mdns_check",
        tab: "network",
        title: "Check mDNS discovery",
        summary: "Check whether the ADB server can discover wireless debugging services on the network.",
        syntax: "adb mdns check",
        template: "mdns check",
        ..CommandSpec::HOST
    },
    CommandSpec {
        id: "network.mdns_services",
        tab: "network",
        title: "List mDNS services",
        summary: "List devices that advertise ADB or wireless debugging on the local network.",
        syntax: "adb mdns services",
        template: "mdns services",
        ..CommandSpec::HOST
    },
    CommandSpec {
        id: "network.forward_list",
        tab: "network",
        title: "List port forwards",
        summary: "List all host-to-device socket forwards.",
        syntax: "adb forward --list",
        template: "forward --list",
        ..CommandSpec::HOST
    },
    CommandSpec {
        id: "network.forward_add",
        tab: "network",
        title: "Forward a host port to the device",
        summary: "Forward connections from a local port or socket to a port or socket on the device.",
        syntax: "adb forward [--no-rebind] LOCAL REMOTE",
        template: "forward {flags} {local} {remote}",
        notes: "Endpoints: tcp:<port>, localabstract:<name>, localreserved:<name>, localfilesystem:<name>, dev:<name>, dev-raw:<name>, jdwp:<pid>, vsock:<cid>:<port>, acceptfd:<fd>. Local may be tcp:0 to pick a free port.",
        fields: &[
            FieldSpec::val("local", "Local (host) endpoint", "tcp:6100", "tcp:6100"),
            FieldSpec::val("remote", "Remote (device) endpoint", "tcp:7100", "tcp:7100"),
        ],
        flags: &[flag("no_rebind", "Fail if the local port is already forwarded (--no-rebind)", "--no-rebind")],
        ..CommandSpec::DEVICE
    },
    CommandSpec {
        id: "network.forward_remove",
        tab: "network",
        title: "Remove one port forward",
        summary: "Remove a specific host-to-device socket forward.",
        syntax: "adb forward --remove LOCAL",
        template: "forward --remove {local}",
        fields: &[FieldSpec::val("local", "Local endpoint", "tcp:6100", "tcp:6100")],
        risk: Risk::Caution,
        ..CommandSpec::DEVICE
    },
    CommandSpec {
        id: "network.forward_remove_all",
        tab: "network",
        title: "Remove all port forwards",
        summary: "Remove every host-to-device socket forward for this device.",
        syntax: "adb forward --remove-all",
        template: "forward --remove-all",
        risk: Risk::Caution,
        ..CommandSpec::DEVICE
    },
    CommandSpec {
        id: "network.reverse_list",
        tab: "network",
        title: "List reverse port forwards",
        summary: "List all device-to-host socket forwards.",
        syntax: "adb reverse --list",
        template: "reverse --list",
        ..CommandSpec::DEVICE
    },
    CommandSpec {
        id: "network.reverse_add",
        tab: "network",
        title: "Forward a device port to the host",
        summary: "Forward connections from a device port or socket back to this computer.",
        syntax: "adb reverse [--no-rebind] REMOTE LOCAL",
        template: "reverse {flags} {remote} {local}",
        notes: "Endpoints: tcp:<port> (REMOTE may be tcp:0), localabstract:<name>, localreserved:<name>, localfilesystem:<name>.",
        fields: &[
            FieldSpec::val("remote", "Remote (device) endpoint", "tcp:7100", "tcp:7100"),
            FieldSpec::val("local", "Local (host) endpoint", "tcp:6100", "tcp:6100"),
        ],
        flags: &[flag("no_rebind", "Fail if the remote port is already forwarded (--no-rebind)", "--no-rebind")],
        ..CommandSpec::DEVICE
    },
    CommandSpec {
        id: "network.reverse_remove",
        tab: "network",
        title: "Remove one reverse forward",
        summary: "Remove a specific device-to-host socket forward.",
        syntax: "adb reverse --remove REMOTE",
        template: "reverse --remove {remote}",
        fields: &[FieldSpec::val("remote", "Remote endpoint", "tcp:7100", "tcp:7100")],
        risk: Risk::Caution,
        ..CommandSpec::DEVICE
    },
    CommandSpec {
        id: "network.reverse_remove_all",
        tab: "network",
        title: "Remove all reverse forwards",
        summary: "Remove every device-to-host socket forward.",
        syntax: "adb reverse --remove-all",
        template: "reverse --remove-all",
        risk: Risk::Caution,
        ..CommandSpec::DEVICE
    },
    CommandSpec {
        id: "network.tcpip",
        tab: "network",
        title: "Restart adbd on a TCP port",
        summary: "Make the device daemon listen on TCP so you can unplug USB and connect over Wi-Fi.",
        syntax: "adb tcpip PORT",
        template: "tcpip {port}",
        notes: "The device must be connected over USB. After it restarts, run adb connect <device-ip>:<port>. Android 11+ wireless debugging usually does not need this command.",
        fields: &[FieldSpec::val("port", "TCP port", "5555", "5555")],
        risk: Risk::Caution,
        refresh_devices_after: true,
        ..CommandSpec::DEVICE
    },
    CommandSpec {
        id: "network.usb",
        tab: "network",
        title: "Restart adbd on USB",
        summary: "Make the device daemon listen on USB again.",
        syntax: "adb usb",
        template: "usb",
        risk: Risk::Caution,
        refresh_devices_after: true,
        ..CommandSpec::DEVICE
    },
];
