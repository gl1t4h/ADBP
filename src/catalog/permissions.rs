use crate::model::{CommandSpec, FieldSpec, Risk, flag};

const BOOL_CHOICES: &[(&str, &str)] = &[("true", "true"), ("false", "false")];
const APPOPS_MODES: &[(&str, &str)] = &[
    ("allow", "allow"),
    ("ignore", "ignore"),
    ("deny", "deny"),
    ("default", "default"),
    ("foreground", "foreground"),
];

pub static COMMANDS: &[CommandSpec] = &[
    CommandSpec {
        id: "perms.list_groups",
        tab: "permissions",
        title: "List permission groups",
        summary: "Print every known permission group on the device.",
        syntax: "adb shell pm list permission-groups",
        template: "pm list permission-groups",
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "perms.list",
        tab: "permissions",
        title: "List permissions",
        summary: "List known permissions, optionally filtered by group or by dangerous/user-visible flags.",
        syntax: "adb shell pm list permissions [options] [GROUP]",
        template: "pm list permissions {flags} {group}",
        fields: &[FieldSpec::text("group", "Permission group", "e.g. android.permission-group.CAMERA (optional)", "", false)],
        flags: &[
            flag("group", "Organize by group (-g)", "-g"),
            flag("full", "Print all information (-f)", "-f"),
            flag("short", "Short summary (-s)", "-s"),
            flag("dangerous", "Only dangerous permissions (-d)", "-d"),
            flag("user", "Only user-visible permissions (-u)", "-u"),
        ],
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "perms.grant",
        tab: "permissions",
        title: "Grant a runtime permission",
        summary: "Grant a permission declared in the app's manifest to a package.",
        syntax: "adb shell pm grant [--user USER_ID] PACKAGE PERMISSION",
        template: "pm grant {user} {package} {permission}",
        notes: "Example permission: android.permission.CAMERA. The app must declare the permission as a runtime permission.",
        fields: &[
            FieldSpec::text("package", "Package name", "com.example.app", "", true),
            FieldSpec::text("permission", "Permission", "android.permission.CAMERA", "android.permission.CAMERA", true),
            FieldSpec::opt("user", "User ID", "0 or current", "--user"),
        ],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "perms.revoke",
        tab: "permissions",
        title: "Revoke a runtime permission",
        summary: "Remove a runtime permission from a package.",
        syntax: "adb shell pm revoke [--user USER_ID] PACKAGE PERMISSION",
        template: "pm revoke {user} {package} {permission}",
        fields: &[
            FieldSpec::text("package", "Package name", "com.example.app", "", true),
            FieldSpec::text("permission", "Permission", "android.permission.CAMERA", "android.permission.CAMERA", true),
            FieldSpec::opt("user", "User ID", "0 or current", "--user"),
        ],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "perms.set_flags",
        tab: "permissions",
        title: "Set permission flags",
        summary: "Set one or more Package Manager permission flags for an app permission.",
        syntax: "adb shell pm set-permission-flags [--user USER_ID] PACKAGE PERMISSION FLAGS...",
        template: "pm set-permission-flags {user} {package} {permission} {perm_flags}",
        notes: "Flags: review-required, revoked-compat, revoke-when-requested, user-fixed, user-set.",
        fields: &[
            FieldSpec::text("package", "Package name", "com.example.app", "", true),
            FieldSpec::val("permission", "Permission", "android.permission.CAMERA", "android.permission.CAMERA"),
            FieldSpec::raw("perm_flags", "Flags", "user-set user-fixed", "user-set", true),
            FieldSpec::opt("user", "User ID", "0 or current", "--user"),
        ],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "perms.clear_flags",
        tab: "permissions",
        title: "Clear permission flags",
        summary: "Clear one or more Package Manager permission flags for an app permission.",
        syntax: "adb shell pm clear-permission-flags [--user USER_ID] PACKAGE PERMISSION FLAGS...",
        template: "pm clear-permission-flags {user} {package} {permission} {perm_flags}",
        notes: "Flags: review-required, revoked-compat, revoke-when-requested, user-fixed, user-set.",
        fields: &[
            FieldSpec::text("package", "Package name", "com.example.app", "", true),
            FieldSpec::val("permission", "Permission", "android.permission.CAMERA", "android.permission.CAMERA"),
            FieldSpec::raw("perm_flags", "Flags", "user-set user-fixed", "user-set", true),
            FieldSpec::opt("user", "User ID", "0 or current", "--user"),
        ],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "perms.reset_all",
        tab: "permissions",
        title: "Reset all runtime permissions",
        summary: "Revert every runtime permission on the device to its default state.",
        syntax: "adb shell pm reset-permissions",
        template: "pm reset-permissions",
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "perms.set_enforced",
        tab: "permissions",
        title: "Set permission enforcement",
        summary: "Choose whether a permission is enforced by the platform.",
        syntax: "adb shell pm set-permission-enforced PERMISSION [true|false]",
        template: "pm set-permission-enforced {permission} {enforce}",
        fields: &[
            FieldSpec::val("permission", "Permission", "android.permission.CAMERA", "android.permission.CAMERA"),
            FieldSpec::sel("enforce", "Enforced", "false", BOOL_CHOICES),
        ],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "perms.privapp",
        tab: "permissions",
        title: "List privileged permissions",
        summary: "Print all privileged permissions declared by a package.",
        syntax: "adb shell pm get-privapp-permissions PACKAGE",
        template: "pm get-privapp-permissions {package}",
        fields: &[FieldSpec::val("package", "Package name", "com.android.settings", "com.android.settings")],
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "perms.privapp_deny",
        tab: "permissions",
        title: "List denied privileged permissions",
        summary: "Print privileged permissions that are denied to a package.",
        syntax: "adb shell pm get-privapp-deny-permissions PACKAGE",
        template: "pm get-privapp-deny-permissions {package}",
        fields: &[FieldSpec::val("package", "Package name", "com.android.settings", "com.android.settings")],
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "perms.oem",
        tab: "permissions",
        title: "List OEM permissions",
        summary: "Print all OEM-specific permissions for a package.",
        syntax: "adb shell pm get-oem-permissions PACKAGE",
        template: "pm get-oem-permissions {package}",
        fields: &[FieldSpec::val("package", "Package name", "com.android.settings", "com.android.settings")],
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "perms.appops_get",
        tab: "permissions",
        title: "Get app operation mode",
        summary: "Read AppOps special-access modes for a package, or for one operation.",
        syntax: "adb shell appops get PACKAGE [OP]",
        template: "appops get {package} {op}",
        fields: &[
            FieldSpec::val("package", "Package name", "com.android.settings", "com.android.settings"),
            FieldSpec::text("op", "Operation (optional)", "e.g. android:coarse_location", "", false),
        ],
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "perms.appops_set",
        tab: "permissions",
        title: "Set app operation mode",
        summary: "Allow, ignore, deny, or set another AppOps mode for a special app operation.",
        syntax: "adb shell appops set PACKAGE OP MODE",
        template: "appops set {package} {op} {mode}",
        notes: "Common operations: android:coarse_location, android:fine_location, android:camera, android:microphone, android:record_audio. Use `appops get` to see active operations.",
        fields: &[
            FieldSpec::text("package", "Package name", "com.example.app", "", true),
            FieldSpec::text("op", "Operation", "android:coarse_location", "", true),
            FieldSpec::sel("mode", "Mode", "allow", APPOPS_MODES),
        ],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "perms.appops_reset",
        tab: "permissions",
        title: "Reset app operations",
        summary: "Reset all AppOps modes for a package back to their defaults.",
        syntax: "adb shell appops reset PACKAGE",
        template: "appops reset {package}",
        fields: &[FieldSpec::text("package", "Package name", "com.example.app", "", true)],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "perms.cmd_appops",
        tab: "permissions",
        title: "AppOps service command",
        summary: "Call the lower-level `cmd appops` service with custom arguments.",
        syntax: "adb shell cmd appops ARGS...",
        template: "cmd appops {args}",
        notes: "Start with `help` to see subcommands on this device.",
        fields: &[FieldSpec::raw("args", "AppOps arguments", "help", "help", true)],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
];
