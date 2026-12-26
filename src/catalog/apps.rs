use crate::model::{CommandSpec, FieldSpec, FlagSpec, Risk, flag};

const INSTALL_FLAGS: &[FlagSpec] = &[
    flag("replace", "Replace existing app, keep data (-r)", "-r"),
    flag("test", "Allow test packages (-t)", "-t"),
    flag("downgrade", "Allow version downgrade (-d)", "-d"),
    flag("grant", "Grant all runtime permissions (-g)", "-g"),
    flag("instant", "Install as an instant app (--instant)", "--instant"),
    flag("streaming", "Force streaming install (--streaming)", "--streaming"),
    flag("no_streaming", "Push first, then install (--no-streaming)", "--no-streaming"),
    flag("fastdeploy", "Use Fast Deploy (--deprecated-fastdeploy)", "--deprecated-fastdeploy"),
    flag("no_fastdeploy", "Disable Fast Deploy (--no-fastdeploy)", "--no-fastdeploy"),
    flag("force_agent", "Force an agent update (--force-agent)", "--force-agent"),
    flag("date_agent", "Update agent by date (--date-check-agent)", "--date-check-agent"),
    flag("version_agent", "Update agent by version (--version-check-agent)", "--version-check-agent"),
    flag("local_agent", "Use local agent files (--local-agent)", "--local-agent"),
];

const INSTALL_MULTIPLE_FLAGS: &[FlagSpec] = &[
    flag("replace", "Replace existing app, keep data (-r)", "-r"),
    flag("test", "Allow test packages (-t)", "-t"),
    flag("downgrade", "Allow version downgrade (-d)", "-d"),
    flag("partial", "Partial install, add splits to an installed app (-p)", "-p"),
    flag("grant", "Grant all runtime permissions (-g)", "-g"),
    flag("instant", "Install as an instant app (--instant)", "--instant"),
    flag("streaming", "Force streaming install (--streaming)", "--streaming"),
    flag("no_streaming", "Push first, then install (--no-streaming)", "--no-streaming"),
];

const INSTALL_PACKAGE_FLAGS: &[FlagSpec] = &[
    flag("replace", "Replace existing app, keep data (-r)", "-r"),
    flag("test", "Allow test packages (-t)", "-t"),
    flag("downgrade", "Allow version downgrade (-d)", "-d"),
    flag("partial", "Partial install, add splits to an installed app (-p)", "-p"),
    flag("grant", "Grant all runtime permissions (-g)", "-g"),
    flag("instant", "Install as an instant app (--instant)", "--instant"),
];

pub static COMMANDS: &[CommandSpec] = &[
    CommandSpec {
        id: "apps.install",
        tab: "apps",
        title: "Install an APK",
        summary: "Push one APK from this computer to the selected device and install it.",
        syntax: "adb install [options] PACKAGE",
        template: "install {flags} {abi} {apk}",
        notes: "Fast Deploy flags need a matching deployment agent. Most installs only need -r (replace) or -g (grant permissions).",
        fields: &[
            FieldSpec::file("apk", "APK file"),
            FieldSpec::opt("abi", "Override ABI", "arm64-v8a", "--abi"),
        ],
        flags: INSTALL_FLAGS,
        risk: Risk::Caution,
        refresh_devices_after: false,
        ..CommandSpec::DEVICE
    },
    CommandSpec {
        id: "apps.install_multiple",
        tab: "apps",
        title: "Install split APKs",
        summary: "Install several APK splits that belong to one app, such as a base APK plus config splits.",
        syntax: "adb install-multiple [options] PACKAGE...",
        template: "install-multiple {flags} {abi} {apks}",
        notes: "Select every split for the same app. Use -p to add splits to an app that is already installed.",
        fields: &[
            FieldSpec::files("apks", "APK files"),
            FieldSpec::opt("abi", "Override ABI", "arm64-v8a", "--abi"),
        ],
        flags: INSTALL_MULTIPLE_FLAGS,
        risk: Risk::Caution,
        ..CommandSpec::DEVICE
    },
    CommandSpec {
        id: "apps.install_multi_package",
        tab: "apps",
        title: "Install multiple packages atomically",
        summary: "Install one or more APKs or split bundles as a single atomic transaction.",
        syntax: "adb install-multi-package [options] PACKAGE...",
        template: "install-multi-package {flags} {abi} {apks}",
        notes: "All packages are committed together: if one fails, none are installed.",
        fields: &[
            FieldSpec::files("apks", "APK files"),
            FieldSpec::opt("abi", "Override ABI", "arm64-v8a", "--abi"),
        ],
        flags: INSTALL_PACKAGE_FLAGS,
        risk: Risk::Caution,
        ..CommandSpec::DEVICE
    },
    CommandSpec {
        id: "apps.uninstall",
        tab: "apps",
        title: "Uninstall an app",
        summary: "Remove an application package from the device.",
        syntax: "adb uninstall [-k] PACKAGE",
        template: "uninstall {flags} {package}",
        notes: "Without -k, the app's data and cache are deleted too. Example package: com.example.app.",
        fields: &[FieldSpec::text("package", "Package name", "com.example.app", "", true)],
        flags: &[flag("keep", "Keep app data and cache (-k)", "-k")],
        risk: Risk::Destructive,
        ..CommandSpec::DEVICE
    },
    CommandSpec {
        id: "apps.pm_install",
        tab: "apps",
        title: "Install APK already on device",
        summary: "Ask Package Manager to install an APK stored on the device, such as /data/local/tmp/app.apk.",
        syntax: "adb shell pm install [options] PATH",
        template: "pm install {flags} {abi} {path}",
        notes: "For an APK on this computer, use Install an APK instead. This command is for a path inside the device.",
        fields: &[
            FieldSpec::val("path", "Device APK path", "/data/local/tmp/app.apk", "/data/local/tmp/app.apk"),
            FieldSpec::opt("abi", "Override ABI", "arm64-v8a", "--abi"),
        ],
        flags: &[
            flag("replace", "Replace existing app (-r)", "-r"),
            flag("test", "Allow test packages (-t)", "-t"),
            flag("downgrade", "Allow version downgrade (-d)", "-d"),
            flag("grant", "Grant all runtime permissions (-g)", "-g"),
            flag("flash", "Install on internal flash (-f)", "-f"),
            flag("instant", "Install as an instant app (--instant)", "--instant"),
            flag("full", "Install as a full app (--full)", "--full"),
            flag("dont_kill", "Do not kill the running app (--dont-kill)", "--dont-kill"),
        ],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "apps.pm_install_existing",
        tab: "apps",
        title: "Reinstall an existing system app",
        summary: "Make an existing app available for a user without downloading it again.",
        syntax: "adb shell pm install-existing [options] PACKAGE",
        template: "pm install-existing {flags} {user} {package}",
        fields: &[
            FieldSpec::text("package", "Package name", "com.android.settings", "com.android.settings", true),
            FieldSpec::opt("user", "User ID", "0 or current", "--user"),
        ],
        flags: &[
            flag("wait", "Wait until installed (--wait)", "--wait"),
            flag("instant", "Install as instant app (--instant)", "--instant"),
            flag("full", "Install as full app (--full)", "--full"),
            flag("restrict", "Do not whitelist restricted permissions (--restrict-permissions)", "--restrict-permissions"),
        ],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "apps.pm_uninstall",
        tab: "apps",
        title: "Uninstall with Package Manager",
        summary: "Remove all splits of a package, optionally keeping its data, or target a specific user.",
        syntax: "adb shell pm uninstall [options] PACKAGE",
        template: "pm uninstall {flags} {user} {version} {package}",
        notes: "Use this instead of adb uninstall when you need --user or --versionCode.",
        fields: &[
            FieldSpec::text("package", "Package name", "com.example.app", "", true),
            FieldSpec::opt("user", "User ID", "0 or current", "--user"),
            FieldSpec::opt("version", "Only if versionCode matches", "123", "--versionCode"),
        ],
        flags: &[flag("keep", "Keep app data and cache (-k)", "-k")],
        risk: Risk::Destructive,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "apps.pm_clear",
        tab: "apps",
        title: "Clear app data",
        summary: "Delete all data stored by an app. With --cache-only, delete only its cache.",
        syntax: "adb shell pm clear [--cache-only] PACKAGE",
        template: "pm clear {flags} {user} {package}",
        notes: "This cannot be undone. The app is stopped when its data is cleared.",
        fields: &[
            FieldSpec::text("package", "Package name", "com.example.app", "", true),
            FieldSpec::opt("user", "User ID", "0 or current", "--user"),
        ],
        flags: &[flag("cache_only", "Clear cache only (--cache-only)", "--cache-only")],
        risk: Risk::Destructive,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "apps.pm_help",
        tab: "apps",
        title: "List Package Manager commands",
        summary: "Print the device's own `pm help` text. This is the authoritative list for that Android version.",
        syntax: "adb shell pm help",
        template: "pm help",
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "apps.cmd_package",
        tab: "apps",
        title: "Package service command",
        summary: "Call `cmd package` directly. This is the low-level service behind `pm`.",
        syntax: "adb shell cmd package ARGS...",
        template: "cmd package {args}",
        notes: "Start with `help` to list every subcommand supported by this device. Arguments are passed as a raw remote shell fragment.",
        fields: &[FieldSpec::raw("args", "Package service arguments", "help", "help", true)],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
];
