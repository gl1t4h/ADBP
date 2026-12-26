use crate::model::{CommandSpec, FieldSpec, Risk};

const BOOL_CHOICES: &[(&str, &str)] = &[("true", "true"), ("false", "false")];

pub static COMMANDS: &[CommandSpec] = &[
    CommandSpec {
        id: "security.disable_verity",
        tab: "security",
        title: "Disable dm-verity",
        summary: "Disable dm-verity checking on a userdebug build so system partitions can be changed.",
        syntax: "adb disable-verity",
        template: "disable-verity",
        notes: "Needs a userdebug or eng build. A reboot and `adb remount` are usually needed afterward. Disabling verification weakens system integrity checks.",
        risk: Risk::Caution,
        refresh_devices_after: true,
        ..CommandSpec::DEVICE
    },
    CommandSpec {
        id: "security.enable_verity",
        tab: "security",
        title: "Enable dm-verity",
        summary: "Re-enable dm-verity checking on a userdebug build.",
        syntax: "adb enable-verity",
        template: "enable-verity",
        risk: Risk::Caution,
        refresh_devices_after: true,
        ..CommandSpec::DEVICE
    },
    CommandSpec {
        id: "security.keygen",
        tab: "security",
        title: "Generate an ADB key pair",
        summary: "Create a new ADB public/private RSA key pair. The public key is saved as FILE.pub.",
        syntax: "adb keygen FILE",
        template: "keygen {file}",
        notes: "Writes the private key to FILE and the public key to FILE.pub on this computer. Do not overwrite your existing ~/.android/adbkey unless you intend to.",
        fields: &[FieldSpec::save("file", "Private key file", "my_adbkey", "", true)],
        risk: Risk::Caution,
        ..CommandSpec::HOST
    },

    // ---------- Device Policy Manager ----------
    CommandSpec {
        id: "security.dpm_set_active_admin",
        tab: "security",
        title: "Set active admin",
        summary: "Set a device admin component as an active admin for a user.",
        syntax: "adb shell dpm set-active-admin [--user USER_ID] COMPONENT",
        template: "dpm set-active-admin {user} {component}",
        notes: "COMPONENT looks like com.example/.MyDeviceAdminReceiver.",
        fields: &[
            FieldSpec::text("component", "Admin component", "com.example/.MyDeviceAdminReceiver", "", true),
            FieldSpec::opt("user", "User ID (--user)", "0 or current", "--user"),
        ],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "security.dpm_set_profile_owner",
        tab: "security",
        title: "Set profile owner",
        summary: "Make an app the profile owner for an existing user, such as a work profile.",
        syntax: "adb shell dpm set-profile-owner [--user USER_ID] [--name NAME] COMPONENT",
        template: "dpm set-profile-owner {user} {name} {component}",
        notes: "The package must be able to act as a profile owner and should not already be provisioned.",
        fields: &[
            FieldSpec::text("component", "Admin component", "com.example/.MyDeviceAdminReceiver", "", true),
            FieldSpec::opt("name", "Organization name (--name)", "Example Org", "--name"),
            FieldSpec::opt("user", "User ID (--user)", "0 or current", "--user"),
        ],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "security.dpm_set_device_owner",
        tab: "security",
        title: "Set device owner",
        summary: "Make an app the device owner of an unprovisioned device.",
        syntax: "adb shell dpm set-device-owner [--user USER_ID] [--name NAME] COMPONENT",
        template: "dpm set-device-owner {user} {name} {component}",
        notes: "Usually requires a freshly wiped device with no accounts. Removing a device owner can require factory reset unless the admin is testOnly.",
        fields: &[
            FieldSpec::text("component", "Admin component", "com.example/.MyDeviceAdminReceiver", "", true),
            FieldSpec::opt("name", "Organization name (--name)", "Example Org", "--name"),
            FieldSpec::opt("user", "User ID (--user)", "0 or current", "--user"),
        ],
        risk: Risk::Destructive,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "security.dpm_remove_active_admin",
        tab: "security",
        title: "Remove active admin",
        summary: "Disable an active device admin. The app must declare android:testOnly.",
        syntax: "adb shell dpm remove-active-admin [--user USER_ID] COMPONENT",
        template: "dpm remove-active-admin {user} {component}",
        notes: "This also removes device owner or profile owner status held by that admin.",
        fields: &[
            FieldSpec::text("component", "Admin component", "com.example/.MyDeviceAdminReceiver", "", true),
            FieldSpec::opt("user", "User ID (--user)", "0 or current", "--user"),
        ],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "security.dpm_clear_freeze_period",
        tab: "security",
        title: "Clear freeze period record",
        summary: "Clear the record of system OTA freeze periods used while testing device management apps.",
        syntax: "adb shell dpm clear-freeze-period-record",
        template: "dpm clear-freeze-period-record",
        notes: "Android 9 (API 28) and newer.",
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "security.dpm_force_network_logs",
        tab: "security",
        title: "Force network logs",
        summary: "Make existing network logs ready for a device policy controller and trigger its callback.",
        syntax: "adb shell dpm force-network-logs",
        template: "dpm force-network-logs",
        notes: "Android 9 (API 28) and newer. This command is rate-limited.",
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "security.dpm_force_security_logs",
        tab: "security",
        title: "Force security logs",
        summary: "Make existing security logs ready for a device policy controller and trigger its callback.",
        syntax: "adb shell dpm force-security-logs",
        template: "dpm force-security-logs",
        notes: "Android 9 (API 28) and newer. This command is rate-limited.",
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "security.dpm_raw",
        tab: "security",
        title: "Device policy command (raw)",
        summary: "Run any other `dpm` subcommand. With no arguments, `dpm` prints its usage.",
        syntax: "adb shell dpm ARGS...",
        template: "dpm {args}",
        fields: &[FieldSpec::extra("args", "dpm arguments (raw)", "e.g. list-bugreport-approval-ids")],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },

    // ---------- Lock settings ----------
    CommandSpec {
        id: "security.lock_is_disabled",
        tab: "security",
        title: "Check if lock screen is disabled",
        summary: "Ask LockSettings whether the lock screen is currently disabled.",
        syntax: "adb shell locksettings get-disabled [--old CREDENTIAL] [--user USER_ID]",
        template: "locksettings get-disabled {old} {user}",
        notes: "When a secure lock is set, commands need the current credential in --old.",
        fields: &[
            FieldSpec::opt("old", "Current credential (--old)", "PIN, pattern, password, or empty", "--old"),
            FieldSpec::opt("user", "User ID (--user)", "0 or current", "--user"),
        ],
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "security.lock_set_disabled",
        tab: "security",
        title: "Disable or enable lock screen",
        summary: "Set the lock screen disabled flag. Intended for test devices.",
        syntax: "adb shell locksettings set-disabled [--old CREDENTIAL] [--user USER_ID] true|false",
        template: "locksettings set-disabled {old} {user} {disabled}",
        notes: "This changes device security. A secure lock requires the current credential in --old.",
        fields: &[
            FieldSpec::sel("disabled", "Lock screen disabled", "true", BOOL_CHOICES),
            FieldSpec::opt("old", "Current credential (--old)", "PIN, pattern, password, or empty", "--old"),
            FieldSpec::opt("user", "User ID (--user)", "0 or current", "--user"),
        ],
        risk: Risk::Destructive,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "security.lock_verify",
        tab: "security",
        title: "Verify lock credential",
        summary: "Check a lock screen credential without changing it.",
        syntax: "adb shell locksettings verify [--old CREDENTIAL] [--user USER_ID]",
        template: "locksettings verify {old} {user}",
        fields: &[
            FieldSpec::opt("old", "Credential (--old)", "Current PIN, pattern, or password", "--old"),
            FieldSpec::opt("user", "User ID (--user)", "0 or current", "--user"),
        ],
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "security.lock_clear",
        tab: "security",
        title: "Clear lock credential",
        summary: "Remove the PIN, pattern, or password from the lock screen.",
        syntax: "adb shell locksettings clear [--old CREDENTIAL] [--user USER_ID]",
        template: "locksettings clear {old} {user}",
        notes: "If a secure lock is set, the current credential is required in --old. Removing a lock lowers device security.",
        fields: &[
            FieldSpec::opt("old", "Current credential (--old)", "PIN, pattern, password, or empty", "--old"),
            FieldSpec::opt("user", "User ID (--user)", "0 or current", "--user"),
        ],
        risk: Risk::Destructive,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "security.lock_set_pin",
        tab: "security",
        title: "Set lock screen PIN",
        summary: "Set a numeric PIN for the lock screen.",
        syntax: "adb shell locksettings set-pin [--old CREDENTIAL] [--user USER_ID] PIN",
        template: "locksettings set-pin {old} {user} {pin}",
        notes: "If a credential already exists, enter it in --old. New PIN must meet the device's lock policy.",
        fields: &[
            FieldSpec::text("pin", "New PIN", "New PIN", "", true),
            FieldSpec::opt("old", "Current credential (--old)", "Existing PIN, pattern, or password", "--old"),
            FieldSpec::opt("user", "User ID (--user)", "0 or current", "--user"),
        ],
        risk: Risk::Destructive,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "security.lock_set_password",
        tab: "security",
        title: "Set lock screen password",
        summary: "Set a text password for the lock screen.",
        syntax: "adb shell locksettings set-password [--old CREDENTIAL] [--user USER_ID] PASSWORD",
        template: "locksettings set-password {old} {user} {password}",
        notes: "If a credential already exists, enter it in --old. Choose a password that meets the device's lock policy and remember it.",
        fields: &[
            FieldSpec::text("password", "New password", "New password", "", true),
            FieldSpec::opt("old", "Current credential (--old)", "Existing PIN, pattern, or password", "--old"),
            FieldSpec::opt("user", "User ID (--user)", "0 or current", "--user"),
        ],
        risk: Risk::Destructive,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "security.lock_set_pattern",
        tab: "security",
        title: "Set lock screen pattern",
        summary: "Set a pattern for the lock screen using digit positions 1–9.",
        syntax: "adb shell locksettings set-pattern [--old CREDENTIAL] [--user USER_ID] PATTERN",
        template: "locksettings set-pattern {old} {user} {pattern}",
        notes: "A pattern is a sequence of digits from 1 to 9, at least 4 digits long. Connect each digit through the 3×3 grid.",
        fields: &[
            FieldSpec::text("pattern", "New pattern", "e.g. 1234", "", true),
            FieldSpec::opt("old", "Current credential (--old)", "Existing PIN, pattern, or password", "--old"),
            FieldSpec::opt("user", "User ID (--user)", "0 or current", "--user"),
        ],
        risk: Risk::Destructive,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "security.lock_remove_cache",
        tab: "security",
        title: "Remove lock challenge cache",
        summary: "Remove the cached unified challenge for a managed profile.",
        syntax: "adb shell locksettings remove-cache [--user USER_ID]",
        template: "locksettings remove-cache {user}",
        fields: &[FieldSpec::opt("user", "User ID (--user)", "0 or current", "--user")],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "security.lock_raw",
        tab: "security",
        title: "Lock settings command (raw)",
        summary: "Run any other `locksettings` subcommand, or print its help with no arguments.",
        syntax: "adb shell locksettings [ARGS...]",
        template: "locksettings {args}",
        notes: "Other subcommands include set-resume-on-reboot-provider-package and require-strong-auth. They are device- and version-specific.",
        fields: &[FieldSpec::extra("args", "locksettings arguments (raw)", "e.g. help")],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
];
