use crate::model::{CommandSpec, FieldSpec, Risk, flag};

const BOOL_CHOICES: &[(&str, &str)] = &[("true", "true"), ("false", "false")];
const LINK_STATES: &[(&str, &str)] = &[
    ("0", "0 — no response"),
    ("1", "1 — success"),
    ("2", "2 — approved"),
    ("3", "3 — denied"),
];

pub static COMMANDS: &[CommandSpec] = &[
    CommandSpec {
        id: "packages.list",
        tab: "packages",
        title: "List installed packages",
        summary: "Print packages on the device. Filter by name or narrow the list with options.",
        syntax: "adb shell pm list packages [options] [FILTER]",
        template: "pm list packages {flags} {user} {filter}",
        fields: &[
            FieldSpec::text("filter", "Name filter", "e.g. google (optional)", "", false),
            FieldSpec::opt("user", "User ID", "0 or current", "--user"),
        ],
        flags: &[
            flag("file", "Show APK path (-f)", "-f"),
            flag("disabled", "Only disabled packages (-d)", "-d"),
            flag("enabled", "Only enabled packages (-e)", "-e"),
            flag("system", "Only system packages (-s)", "-s"),
            flag("third_party", "Only third-party packages (-3)", "-3"),
            flag("installer", "Show installer package (-i)", "-i"),
            flag("uid", "Show package UID (-U)", "-U"),
            flag("uninstalled", "Include uninstalled packages (-u)", "-u"),
            flag("version", "Show version code (--show-versioncode)", "--show-versioncode"),
            flag("apex", "Only APEX packages (--apex-only)", "--apex-only"),
            flag("factory", "Only factory system packages (--factory-only)", "--factory-only"),
        ],
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "packages.list_staged",
        tab: "packages",
        title: "List staged sessions",
        summary: "Show package install sessions that are waiting for a reboot or verification.",
        syntax: "adb shell pm list staged-sessions [options]",
        template: "pm list staged-sessions {flags}",
        flags: &[
            flag("ready", "Only sessions that are ready (--only-ready)", "--only-ready"),
            flag("session", "Only session IDs (--only-sessionid)", "--only-sessionid"),
            flag("parent", "Hide child sessions (--only-parent)", "--only-parent"),
        ],
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "packages.features",
        tab: "packages",
        title: "List system features",
        summary: "Print every hardware or software feature the device reports, such as cameras and sensors.",
        syntax: "adb shell pm list features",
        template: "pm list features",
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "packages.libraries",
        tab: "packages",
        title: "List shared libraries",
        summary: "Print the shared libraries supported by the device.",
        syntax: "adb shell pm list libraries",
        template: "pm list libraries",
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "packages.instrumentation",
        tab: "packages",
        title: "List test packages",
        summary: "List instrumentation test packages, optionally with APK paths or for one target package.",
        syntax: "adb shell pm list instrumentation [-f] [TARGET-PACKAGE]",
        template: "pm list instrumentation {flags} {target}",
        fields: &[FieldSpec::text("target", "Target package", "e.g. com.example.app (optional)", "", false)],
        flags: &[flag("file", "Show the test APK path (-f)", "-f")],
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "packages.users",
        tab: "packages",
        title: "List users",
        summary: "List every user profile on the device, including the current foreground user.",
        syntax: "adb shell pm list users",
        template: "pm list users",
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "packages.path",
        tab: "packages",
        title: "Find APK path",
        summary: "Print the installed APK path (or split APK paths) for a package.",
        syntax: "adb shell pm path [--user USER_ID] PACKAGE",
        template: "pm path {user} {package}",
        fields: &[
            FieldSpec::val("package", "Package name", "com.android.settings", "com.android.settings"),
            FieldSpec::opt("user", "User ID", "0 or current", "--user"),
        ],
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "packages.dump",
        tab: "packages",
        title: "Dump package details",
        summary: "Print Package Manager's full state for a package: activities, permissions, versions, and more.",
        syntax: "adb shell pm dump PACKAGE",
        template: "pm dump {package}",
        fields: &[FieldSpec::val("package", "Package name", "com.android.settings", "com.android.settings")],
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "packages.has_feature",
        tab: "packages",
        title: "Check a system feature",
        summary: "Print true or false when the device has the named feature.",
        syntax: "adb shell pm has-feature FEATURE_NAME [version]",
        template: "pm has-feature {feature} {version}",
        fields: &[
            FieldSpec::val("feature", "Feature name", "android.hardware.camera", "android.hardware.camera"),
            FieldSpec::opt("version", "Feature version", "e.g. 1", ""),
        ],
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "packages.resolve_activity",
        tab: "packages",
        title: "Resolve an activity",
        summary: "Find which activity Android would launch for an intent.",
        syntax: "adb shell pm resolve-activity [options] INTENT",
        template: "pm resolve-activity {flags} {user} {intent}",
        fields: &[
            FieldSpec::raw("intent", "Intent", "-a android.intent.action.VIEW -d https://example.com", "-a android.intent.action.MAIN -c android.intent.category.LAUNCHER", true),
            FieldSpec::opt("user", "User ID", "0 or current", "--user"),
        ],
        flags: &[
            flag("brief", "Brief output (--brief)", "--brief"),
            flag("components", "Show components (--components)", "--components"),
        ],
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "packages.query_activities",
        tab: "packages",
        title: "Query activities",
        summary: "Print every activity that can handle an intent.",
        syntax: "adb shell pm query-activities [options] INTENT",
        template: "pm query-activities {flags} {user} {intent}",
        fields: &[
            FieldSpec::raw("intent", "Intent", "-a android.intent.action.VIEW -d https://example.com", "-a android.intent.action.VIEW -d https://example.com", true),
            FieldSpec::opt("user", "User ID", "0 or current", "--user"),
        ],
        flags: &[
            flag("brief", "Brief output (--brief)", "--brief"),
            flag("components", "Show components (--components)", "--components"),
        ],
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "packages.query_services",
        tab: "packages",
        title: "Query services",
        summary: "Print every service that can handle an intent.",
        syntax: "adb shell pm query-services [options] INTENT",
        template: "pm query-services {flags} {user} {intent}",
        fields: &[
            FieldSpec::raw("intent", "Intent", "-a com.example.ACTION_START", "-a android.intent.action.VIEW -d https://example.com", true),
            FieldSpec::opt("user", "User ID", "0 or current", "--user"),
        ],
        flags: &[
            flag("brief", "Brief output (--brief)", "--brief"),
            flag("components", "Show components (--components)", "--components"),
        ],
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "packages.query_receivers",
        tab: "packages",
        title: "Query broadcast receivers",
        summary: "Print every broadcast receiver that can handle an intent.",
        syntax: "adb shell pm query-receivers [options] INTENT",
        template: "pm query-receivers {flags} {user} {intent}",
        fields: &[
            FieldSpec::raw("intent", "Intent", "-a android.intent.action.BOOT_COMPLETED", "-a android.intent.action.BOOT_COMPLETED", true),
            FieldSpec::opt("user", "User ID", "0 or current", "--user"),
        ],
        flags: &[
            flag("brief", "Brief output (--brief)", "--brief"),
            flag("components", "Show components (--components)", "--components"),
        ],
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "packages.enable",
        tab: "packages",
        title: "Enable a package or component",
        summary: "Set a package or a package/class component back to its default enabled state.",
        syntax: "adb shell pm enable [--user USER_ID] PACKAGE_OR_COMPONENT",
        template: "pm enable {user} {component}",
        fields: &[
            FieldSpec::text("component", "Package or component", "com.example.app/.MainActivity", "", true),
            FieldSpec::opt("user", "User ID", "0 or current", "--user"),
        ],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "packages.disable",
        tab: "packages",
        title: "Disable a package or component",
        summary: "Disable a package or component. Disabling critical packages can break the device.",
        syntax: "adb shell pm disable [--user USER_ID] PACKAGE_OR_COMPONENT",
        template: "pm disable {user} {component}",
        fields: &[
            FieldSpec::text("component", "Package or component", "com.example.app/.MainActivity", "", true),
            FieldSpec::opt("user", "User ID", "0 or current", "--user"),
        ],
        risk: Risk::Destructive,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "packages.disable_user",
        tab: "packages",
        title: "Disable for a user",
        summary: "Disable a package or component for one user (or the current user).",
        syntax: "adb shell pm disable-user [--user USER_ID] PACKAGE_OR_COMPONENT",
        template: "pm disable-user {user} {component}",
        fields: &[
            FieldSpec::text("component", "Package or component", "com.example.app/.MainActivity", "", true),
            FieldSpec::opt("user", "User ID", "0 or current", "--user"),
        ],
        risk: Risk::Destructive,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "packages.disable_until_used",
        tab: "packages",
        title: "Disable until used",
        summary: "Put a package or component in the disabled-until-used state.",
        syntax: "adb shell pm disable-until-used [--user USER_ID] PACKAGE_OR_COMPONENT",
        template: "pm disable-until-used {user} {component}",
        fields: &[
            FieldSpec::text("component", "Package or component", "com.example.app/.MainActivity", "", true),
            FieldSpec::opt("user", "User ID", "0 or current", "--user"),
        ],
        risk: Risk::Destructive,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "packages.default_state",
        tab: "packages",
        title: "Reset component state",
        summary: "Return a package or component to its default enabled state.",
        syntax: "adb shell pm default-state [--user USER_ID] PACKAGE_OR_COMPONENT",
        template: "pm default-state {user} {component}",
        fields: &[
            FieldSpec::text("component", "Package or component", "com.example.app/.MainActivity", "", true),
            FieldSpec::opt("user", "User ID", "0 or current", "--user"),
        ],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "packages.hide",
        tab: "packages",
        title: "Hide a package",
        summary: "Hide a package or component from the current user.",
        syntax: "adb shell pm hide [--user USER_ID] PACKAGE_OR_COMPONENT",
        template: "pm hide {user} {component}",
        fields: &[
            FieldSpec::text("component", "Package or component", "com.example.app/.MainActivity", "", true),
            FieldSpec::opt("user", "User ID", "0 or current", "--user"),
        ],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "packages.unhide",
        tab: "packages",
        title: "Unhide a package",
        summary: "Make a hidden package or component visible again.",
        syntax: "adb shell pm unhide [--user USER_ID] PACKAGE_OR_COMPONENT",
        template: "pm unhide {user} {component}",
        fields: &[
            FieldSpec::text("component", "Package or component", "com.example.app/.MainActivity", "", true),
            FieldSpec::opt("user", "User ID", "0 or current", "--user"),
        ],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "packages.unstop",
        tab: "packages",
        title: "Unstop an app",
        summary: "Remove the stopped state from a package so it can receive broadcasts again.",
        syntax: "adb shell pm unstop [--user USER_ID] PACKAGE",
        template: "pm unstop {user} {package}",
        fields: &[
            FieldSpec::text("package", "Package name", "com.example.app", "", true),
            FieldSpec::opt("user", "User ID", "0 or current", "--user"),
        ],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "packages.suspend",
        tab: "packages",
        title: "Suspend a package",
        summary: "Suspend one or more packages for the current user. The launcher shows them as unavailable.",
        syntax: "adb shell pm suspend [--user USER_ID] PACKAGE...",
        template: "pm suspend {user} {packages}",
        notes: "Separate several package names with spaces.",
        fields: &[
            FieldSpec::raw("packages", "Package names", "com.example.app", "", true),
            FieldSpec::opt("user", "User ID", "0 or current", "--user"),
        ],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "packages.unsuspend",
        tab: "packages",
        title: "Unsuspend a package",
        summary: "Remove the suspended state from one or more packages.",
        syntax: "adb shell pm unsuspend [--user USER_ID] PACKAGE...",
        template: "pm unsuspend {user} {packages}",
        notes: "Separate several package names with spaces.",
        fields: &[
            FieldSpec::raw("packages", "Package names", "com.example.app", "", true),
            FieldSpec::opt("user", "User ID", "0 or current", "--user"),
        ],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "packages.distracting",
        tab: "packages",
        title: "Set distracting-app restrictions",
        summary: "Hide notifications or suggestions from one or more packages for a user.",
        syntax: "adb shell pm set-distracting-restriction [--user USER_ID] [--flag FLAG ...] PACKAGE...",
        template: "pm set-distracting-restriction {user} {flags} {packages}",
        notes: "Existing flags are overwritten. With no flags selected, all restrictions are cleared.",
        fields: &[
            FieldSpec::raw("packages", "Package names", "com.example.app", "", true),
            FieldSpec::opt("user", "User ID", "0 or current", "--user"),
        ],
        flags: &[
            flag("notifications", "Hide notifications (--flag hide-notifications)", "--flag hide-notifications"),
            flag("suggestions", "Hide from suggestions (--flag hide-from-suggestions)", "--flag hide-from-suggestions"),
        ],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "packages.get_install_location",
        tab: "packages",
        title: "Get install location",
        summary: "Print the default install location: 0 auto, 1 internal, or 2 external.",
        syntax: "adb shell pm get-install-location",
        template: "pm get-install-location",
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "packages.set_install_location",
        tab: "packages",
        title: "Set install location",
        summary: "Change where new apps are installed. Intended for debugging only.",
        syntax: "adb shell pm set-install-location LOCATION",
        template: "pm set-install-location {location}",
        fields: &[FieldSpec::sel(
            "location",
            "Location",
            "0",
            &[("0", "0 — auto"), ("1", "1 — internal"), ("2", "2 — external")],
        )],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "packages.move_package",
        tab: "packages",
        title: "Move a package",
        summary: "Move an installed package to internal storage or to an adoptive storage volume UUID.",
        syntax: "adb shell pm move-package PACKAGE [internal|UUID]",
        template: "pm move-package {package} {volume}",
        fields: &[
            FieldSpec::text("package", "Package name", "com.example.app", "", true),
            FieldSpec::pref_val("volume", "Destination", "internal or volume UUID", "", "internal").hint("Use internal or a storage volume UUID"),
        ],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "packages.move_primary_storage",
        tab: "packages",
        title: "Move primary storage",
        summary: "Move the primary shared storage to internal storage or an adoptive volume UUID.",
        syntax: "adb shell pm move-primary-storage [internal|UUID]",
        template: "pm move-primary-storage {volume}",
        fields: &[FieldSpec::pref_val("volume", "Destination", "internal or volume UUID", "", "internal")],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "packages.trim_caches",
        tab: "packages",
        title: "Trim app caches",
        summary: "Delete cached files across apps until the device has the requested free space.",
        syntax: "adb shell pm trim-caches DESIRED_FREE_SPACE",
        template: "pm trim-caches {space} {volume}",
        fields: &[
            FieldSpec::val("space", "Desired free space", "1G, 500M, or bytes", "1G"),
            FieldSpec::opt("volume", "Storage volume", "internal or volume UUID (optional)", ""),
        ],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "packages.create_user",
        tab: "packages",
        title: "Create a user",
        summary: "Create a new user profile and print its user ID.",
        syntax: "adb shell pm create-user [options] USER_NAME",
        template: "pm create-user {flags} {name}",
        fields: &[FieldSpec::val("name", "User name", "NewUser", "NewUser")],
        flags: &[
            flag("managed", "Managed profile (--managed)", "--managed"),
            flag("restricted", "Restricted profile (--restricted)", "--restricted"),
            flag("guest", "Guest user (--guest)", "--guest"),
            flag("ephemeral", "Ephemeral user (--ephemeral)", "--ephemeral"),
            flag("testing", "For testing (--for-testing)", "--for-testing"),
        ],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "packages.remove_user",
        tab: "packages",
        title: "Remove a user",
        summary: "Delete a user profile and all data that belongs to it.",
        syntax: "adb shell pm remove-user [options] USER_ID",
        template: "pm remove-user {flags} {user_id}",
        notes: "This permanently deletes the user's apps and data. User 0 (the owner) cannot be removed.",
        fields: &[FieldSpec::text("user_id", "User ID", "10", "", true)],
        flags: &[
            flag("ephemeral", "Mark ephemeral if in use (--set-ephemeral-if-in-use)", "--set-ephemeral-if-in-use"),
            flag("wait", "Wait until removed (--wait)", "--wait"),
        ],
        risk: Risk::Destructive,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "packages.get_max_users",
        tab: "packages",
        title: "Get maximum users",
        summary: "Print the maximum number of user profiles the device supports.",
        syntax: "adb shell pm get-max-users",
        template: "pm get-max-users",
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "packages.get_max_running_users",
        tab: "packages",
        title: "Get maximum running users",
        summary: "Print the maximum number of user profiles that can run at the same time.",
        syntax: "adb shell pm get-max-running-users",
        template: "pm get-max-running-users",
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "packages.rename_user",
        tab: "packages",
        title: "Rename a user",
        summary: "Change the display name of a user profile. Leave the name empty to reset it.",
        syntax: "adb shell pm rename-user USER_ID [USER_NAME]",
        template: "pm rename-user {user_id} {name}",
        fields: &[
            FieldSpec::text("user_id", "User ID", "10", "", true),
            FieldSpec::text("name", "New name", "e.g. Work (optional)", "", false),
        ],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "packages.set_user_restriction",
        tab: "packages",
        title: "Set a user restriction",
        summary: "Set or clear a user restriction for a user profile.",
        syntax: "adb shell pm set-user-restriction [--user USER_ID] RESTRICTION VALUE",
        template: "pm set-user-restriction {user} {restriction} {value}",
        fields: &[
            FieldSpec::opt("user", "User ID", "0 or current", "--user"),
            FieldSpec::val("restriction", "Restriction", "no_install_apps", "no_install_apps"),
            FieldSpec::val("value", "Value", "0 or 1", "0").hint("Use 0 to clear, 1 to set"),
        ],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "packages.set_home_activity",
        tab: "packages",
        title: "Set default home activity",
        summary: "Choose the launcher (home) app for a user.",
        syntax: "adb shell pm set-home-activity [--user USER_ID] TARGET-COMPONENT",
        template: "pm set-home-activity {user} {component}",
        notes: "Only the package part is used; Android chooses the actual home activity from that package.",
        fields: &[
            FieldSpec::text("component", "Home package or component", "com.example.launcher", "", true),
            FieldSpec::opt("user", "User ID", "0 or current", "--user"),
        ],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "packages.set_installer",
        tab: "packages",
        title: "Set installer package",
        summary: "Change the installer package name recorded for an app.",
        syntax: "adb shell pm set-installer PACKAGE INSTALLER",
        template: "pm set-installer {package} {installer}",
        fields: &[
            FieldSpec::text("package", "Package name", "com.example.app", "", true),
            FieldSpec::val("installer", "Installer package", "com.android.vending", "com.android.vending"),
        ],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "packages.instant_resolver",
        tab: "packages",
        title: "Get instant app resolver",
        summary: "Print the component that is the current instant app installer.",
        syntax: "adb shell pm get-instantapp-resolver",
        template: "pm get-instantapp-resolver",
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "packages.get_harmful_warning",
        tab: "packages",
        title: "Get harmful app warning",
        summary: "Print the harmful-app warning for a package, if one is set.",
        syntax: "adb shell pm get-harmful-app-warning [--user USER_ID] PACKAGE",
        template: "pm get-harmful-app-warning {user} {package}",
        fields: &[
            FieldSpec::val("package", "Package name", "com.android.settings", "com.android.settings"),
            FieldSpec::opt("user", "User ID", "0 or current", "--user"),
        ],
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "packages.set_harmful_warning",
        tab: "packages",
        title: "Set harmful app warning",
        summary: "Mark an app with a harmful warning message, or clear the warning.",
        syntax: "adb shell pm set-harmful-app-warning [--user USER_ID] PACKAGE [WARNING]",
        template: "pm set-harmful-app-warning {user} {package} {warning}",
        fields: &[
            FieldSpec::opt("user", "User ID", "0 or current", "--user"),
            FieldSpec::text("package", "Package name", "com.example.app", "", true),
            FieldSpec::text("warning", "Warning message (optional)", "e.g. Spam app", "", false),
        ],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "packages.uninstall_updates",
        tab: "packages",
        title: "Uninstall system app updates",
        summary: "Remove updates from one system app, or from every system app when the package is empty.",
        syntax: "adb shell pm uninstall-system-updates [PACKAGE]",
        template: "pm uninstall-system-updates {package}",
        notes: "The app returns to the version stored in the read-only system image. User data is not removed.",
        fields: &[FieldSpec::text("package", "Package name", "com.example.systemapp (empty = all)", "", false)],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "packages.moduleinfo",
        tab: "packages",
        title: "Show module info",
        summary: "List Mainline modules, optionally all known modules or one module.",
        syntax: "adb shell pm get-moduleinfo [--all | --installed] [module-name]",
        template: "pm get-moduleinfo {flags} {module}",
        fields: &[FieldSpec::text("module", "Module name", "e.g. com.android.art (optional)", "", false)],
        flags: &[
            flag("all", "Show all modules (--all)", "--all"),
            flag("installed", "Show installed modules (--installed)", "--installed"),
        ],
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "packages.log_visibility",
        tab: "packages",
        title: "Log package visibility",
        summary: "Enable or disable debug logging when package visibility is blocked for an app.",
        syntax: "adb shell pm log-visibility [--enable|--disable] PACKAGE",
        template: "pm log-visibility {mode} {package}",
        fields: &[
            FieldSpec::text("package", "Package name", "com.example.app", "", true),
            FieldSpec::sel("mode", "Mode", "--enable", &[("--enable", "Enable"), ("--disable", "Disable")]),
        ],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "packages.get_app_links",
        tab: "packages",
        title: "Get app link states",
        summary: "Show domain verification states for one package, or for every package when empty.",
        syntax: "adb shell pm get-app-links [--user USER_ID] [PACKAGE]",
        template: "pm get-app-links {user} {package}",
        fields: &[
            FieldSpec::text("package", "Package name", "e.g. com.example.app (empty = all)", "", false),
            FieldSpec::opt("user", "User ID", "0 or current", "--user"),
        ],
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "packages.reset_app_links",
        tab: "packages",
        title: "Reset app link states",
        summary: "Reset domain verification for one package, for all packages, or for a user.",
        syntax: "adb shell pm reset-app-links [--user USER_ID] [PACKAGE|all]",
        template: "pm reset-app-links {user} {package}",
        fields: &[
            FieldSpec::text("package", "Package name or all", "all or com.example.app", "all", false),
            FieldSpec::opt("user", "User ID", "0 or current", "--user"),
        ],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "packages.verify_app_links",
        tab: "packages",
        title: "Verify app links",
        summary: "Send a domain verification request for a package, or for all packages when empty.",
        syntax: "adb shell pm verify-app-links [--re-verify] [PACKAGE]",
        template: "pm verify-app-links {flags} {package}",
        fields: &[FieldSpec::text("package", "Package name", "e.g. com.example.app (empty = all)", "", false)],
        flags: &[flag("reverify", "Re-verify even if a response is recorded (--re-verify)", "--re-verify")],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "packages.set_app_links",
        tab: "packages",
        title: "Set app link state",
        summary: "Manually set domain verification for a package's declared auto-verify domains.",
        syntax: "adb shell pm set-app-links [--package PACKAGE] STATE DOMAINS",
        template: "pm set-app-links {pkg} {state} {domains}",
        notes: "Domains are space-separated, or use all. State 2 (approved) keeps the domain approved.",
        fields: &[
            FieldSpec::pref_val("pkg", "Package", "com.example.app or all", "--package", "com.example.app"),
            FieldSpec::sel("state", "State", "2", LINK_STATES),
            FieldSpec::val("domains", "Domains", "example.com", "example.com"),
        ],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "packages.set_app_links_user_selection",
        tab: "packages",
        title: "Set user app link selection",
        summary: "Approve or deny a package's link handling for a specific user.",
        syntax: "adb shell pm set-app-links-user-selection --user USER_ID [--package PACKAGE] ENABLED DOMAINS",
        template: "pm set-app-links-user-selection {user} {pkg} {enabled} {domains}",
        fields: &[
            FieldSpec::pref_val("user", "User ID", "0", "--user", "0"),
            FieldSpec::pref_val("pkg", "Package", "com.example.app", "--package", "com.example.app"),
            FieldSpec::sel("enabled", "Allowed", "true", BOOL_CHOICES),
            FieldSpec::val("domains", "Domains", "example.com", "example.com"),
        ],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "packages.set_app_links_allowed",
        tab: "packages",
        title: "Allow or block app link handling",
        summary: "Toggle the auto-verified link handling setting for a package and user.",
        syntax: "adb shell pm set-app-links-allowed --user USER_ID [--package PACKAGE] ALLOWED",
        template: "pm set-app-links-allowed {user} {pkg} {allowed}",
        fields: &[
            FieldSpec::pref_val("user", "User ID", "0", "--user", "0"),
            FieldSpec::pref_val("pkg", "Package", "com.example.app", "--package", "com.example.app"),
            FieldSpec::sel("allowed", "Allowed", "true", BOOL_CHOICES),
        ],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "packages.get_app_link_owners",
        tab: "packages",
        title: "Get app link owners",
        summary: "Print the packages that own a domain, in priority order from low to high.",
        syntax: "adb shell pm get-app-link-owners --user USER_ID [--package PACKAGE] DOMAINS",
        template: "pm get-app-link-owners {user} {pkg} {domains}",
        fields: &[
            FieldSpec::pref_val("user", "User ID", "0", "--user", "0"),
            FieldSpec::opt("pkg", "Package (optional)", "com.example.app", "--package"),
            FieldSpec::val("domains", "Domains", "example.com", "example.com"),
        ],
        ..CommandSpec::SHELL
    },
];
