//! The ADBP command library.
//!
//! Coverage target: every command in `adb --help` (Platform Tools 37.x), the official Android
//! `adb` documentation tables, and the commonly used on-device tools invoked through `adb shell`.
//! The raw builders in Command Lab cover arbitrary future or device-specific commands.

pub mod activity;
pub mod apps;
pub mod device;
pub mod display;
pub mod emulator;
pub mod files;
pub mod lab;
pub mod logs;
pub mod network;
pub mod packages;
pub mod permissions;
pub mod security;
pub mod shell;
pub mod system;

use crate::model::CommandSpec;
use crate::theme::IconKind;
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug)]
pub struct Tab {
    pub id: &'static str,
    pub title: &'static str,
    pub subtitle: &'static str,
    pub icon: IconKind,
}

pub const TABS: &[Tab] = &[
    Tab {
        id: "devices",
        title: "Devices & Server",
        subtitle: "Find devices, manage the ADB server, and inspect host and device features.",
        icon: IconKind::Device,
    },
    Tab {
        id: "network",
        title: "Wireless & Ports",
        subtitle: "Pair over Wi-Fi, connect wirelessly, and forward or reverse ports.",
        icon: IconKind::Network,
    },
    Tab {
        id: "apps",
        title: "Install & Apps",
        subtitle: "Install APKs and split bundles, update apps, and remove or clear packages.",
        icon: IconKind::Download,
    },
    Tab {
        id: "packages",
        title: "Packages & Users",
        subtitle: "Inspect, enable, disable, suspend, and manage packages, users, and app links.",
        icon: IconKind::Box,
    },
    Tab {
        id: "permissions",
        title: "Permissions & AppOps",
        subtitle: "Grant or revoke runtime permissions and control special app operations.",
        icon: IconKind::Key,
    },
    Tab {
        id: "files",
        title: "Files & Sync",
        subtitle: "Push, pull, and sync files. Browse, edit, checksum, and clean device storage.",
        icon: IconKind::Folder,
    },
    Tab {
        id: "shell",
        title: "Shell & Input",
        subtitle: "Run remote shell commands, stream raw output, and send taps, swipes, and keys.",
        icon: IconKind::Terminal,
    },
    Tab {
        id: "activity",
        title: "Activities & Intents",
        subtitle: "Start activities and services, send broadcasts, profile apps, and drive the UI.",
        icon: IconKind::Activity,
    },
    Tab {
        id: "display",
        title: "Display & Media",
        subtitle: "Control screen size, density, rotation, screenshots, and screen recording.",
        icon: IconKind::Display,
    },
    Tab {
        id: "system",
        title: "System & Control",
        subtitle: "Power controls, Android settings, system properties, content providers, and services.",
        icon: IconKind::Power,
    },
    Tab {
        id: "logs",
        title: "Logs & Diagnostics",
        subtitle: "Read and stream logcat, collect bug reports, and dump system services.",
        icon: IconKind::Pulse,
    },
    Tab {
        id: "security",
        title: "Security & Policy",
        subtitle: "Verify, device policy, lock credentials, and ADB key management.",
        icon: IconKind::Shield,
    },
    Tab {
        id: "emulator",
        title: "Emulator Console",
        subtitle: "Send console commands to a running Android emulator (adb emu).",
        icon: IconKind::Robot,
    },
    Tab {
        id: "lab",
        title: "Command Lab",
        subtitle: "Build any raw ADB command, open a SQLite database, or reset a test device.",
        icon: IconKind::Lab,
    },
];

pub fn tab(id: &str) -> Option<&'static Tab> {
    TABS.iter().find(|t| t.id == id)
}

/// Every catalog command, in tab order.
pub fn all() -> &'static [&'static CommandSpec] {
    static ALL: OnceLock<Vec<&'static CommandSpec>> = OnceLock::new();
    ALL.get_or_init(|| {
        let mut out = Vec::new();
        for slice in [
            device::COMMANDS,
            network::COMMANDS,
            apps::COMMANDS,
            packages::COMMANDS,
            permissions::COMMANDS,
            files::COMMANDS,
            shell::COMMANDS,
            activity::COMMANDS,
            display::COMMANDS,
            system::COMMANDS,
            logs::COMMANDS,
            security::COMMANDS,
            emulator::COMMANDS,
            lab::COMMANDS,
        ] {
            out.extend(slice.iter());
        }
        out
    })
}

pub fn for_tab(tab_id: &str) -> Vec<&'static CommandSpec> {
    all().iter().copied().filter(|c| c.tab == tab_id).collect()
}

pub fn find(id: &str) -> Option<&'static CommandSpec> {
    all().iter().copied().find(|c| c.id == id)
}

pub fn count_for_tab(tab_id: &str) -> usize {
    all().iter().filter(|c| c.tab == tab_id).count()
}

/// True when the query matches the title, summary, syntax, command text, id, tab, or flag labels.
pub fn matches_query(spec: &CommandSpec, query: &str) -> bool {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return true;
    }
    let tab_title = tab(spec.tab).map(|t| t.title).unwrap_or("");
    if spec.title.to_lowercase().contains(&q)
        || spec.summary.to_lowercase().contains(&q)
        || spec.syntax.to_lowercase().contains(&q)
        || spec.template.to_lowercase().contains(&q)
        || spec.notes.to_lowercase().contains(&q)
        || spec.id.to_lowercase().contains(&q)
        || tab_title.to_lowercase().contains(&q)
    {
        return true;
    }
    if spec.flags.iter().any(|f| {
        f.label.to_lowercase().contains(&q) || f.arg.to_lowercase().contains(&q) || f.id.contains(&q)
    }) {
        return true;
    }
    spec.fields.iter().any(|f| {
        f.label.to_lowercase().contains(&q)
            || f.placeholder.to_lowercase().contains(&q)
            || f.id.to_lowercase().contains(&q)
            || f.prefix.to_lowercase().contains(&q)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{FieldKind, build};
    use std::collections::HashSet;

    #[test]
    fn catalog_ids_are_unique_and_well_formed() {
        let mut ids = HashSet::new();
        for spec in all() {
            assert!(ids.insert(spec.id), "duplicate command id: {}", spec.id);
            assert!(tab(spec.tab).is_some(), "{} has unknown tab {}", spec.id, spec.tab);
            assert!(!spec.title.is_empty(), "{} has no title", spec.id);
            assert!(!spec.summary.is_empty(), "{} has no summary", spec.id);
            assert!(!spec.syntax.is_empty(), "{} has no syntax", spec.id);
            assert!(!spec.template.is_empty(), "{} has no template", spec.id);
            assert!(spec.syntax.starts_with("adb"), "{} syntax should start with adb", spec.id);

            let mut field_ids = HashSet::new();
            for field in spec.fields {
                assert!(field_ids.insert(field.id), "{} has duplicate field {}", spec.id, field.id);
                assert!(!field.label.is_empty(), "{} field {} has no label", spec.id, field.id);
                if field.kind == FieldKind::Select {
                    assert!(!field.choices.is_empty(), "{} select {} has no choices", spec.id, field.id);
                    assert!(
                        field.choices.iter().any(|(v, _)| *v == field.default),
                        "{} select {} default {:?} is not a choice",
                        spec.id,
                        field.id,
                        field.default
                    );
                }
                assert!(
                    spec.template.contains(&format!("{{{}}}", field.id))
                        || spec.redirect_stdout_field == field.id,
                    "{} field {} is not used in the command template",
                    spec.id,
                    field.id
                );
            }

            let mut flag_ids = HashSet::new();
            for flag in spec.flags {
                assert!(flag_ids.insert(flag.id), "{} has duplicate flag {}", spec.id, flag.id);
                assert!(spec.template.contains("{flags}"), "{} has flags but no {{flags}} token", spec.id);
            }

            // Every placeholder token must refer to a real field.
            for token in spec.template.split_whitespace() {
                let mut rest = token;
                while let Some(start) = rest.find('{') {
                    let after = &rest[start + 1..];
                    let Some(end) = after.find('}') else { break };
                    let name = &after[..end];
                    if name != "flags" {
                        assert!(
                            spec.find_field(name).is_some(),
                            "{} template uses unknown field {{{}}}",
                            spec.id,
                            name
                        );
                    }
                    rest = &after[end + 1..];
                }
            }
        }
    }

    #[test]
    fn every_tab_has_commands() {
        for t in TABS {
            assert!(count_for_tab(t.id) >= 2, "tab {} has too few commands", t.id);
        }
    }

    #[test]
    fn default_forms_build_expected_commands() {
        for spec in all() {
            let built = build(
                spec,
                |f| f.default.to_owned(),
                |f| f.default_on,
                None,
            );
            let needs_input: Vec<_> = spec
                .fields
                .iter()
                .filter(|f| f.required && f.default.is_empty())
                .map(|f| f.id)
                .collect();
            if needs_input.is_empty() {
                assert!(built.missing.is_empty(), "{} unexpectedly missing {:?}", spec.id, built.missing);
                assert!(built.preview.starts_with("adb "), "{} has bad preview {}", spec.id, built.preview);
                assert!(
                    built.args.len() >= if spec.via_shell { 2 } else { 1 },
                    "{} built too few args: {:?}",
                    spec.id,
                    built.args
                );
                if spec.via_shell {
                    assert_eq!(built.args[0], "shell", "{} should run via shell", spec.id);
                }
                if spec.target == crate::model::Target::Device {
                    let with_serial = build(
                        spec,
                        |f| f.default.to_owned(),
                        |f| f.default_on,
                        Some("SERIAL123"),
                    );
                    assert_eq!(with_serial.args[0], "-s", "{} ignores selected device", spec.id);
                    assert_eq!(with_serial.args[1], "SERIAL123", "{} has wrong serial slot", spec.id);
                }
            } else {
                assert!(!built.missing.is_empty(), "{} should require input", spec.id);
            }
        }
    }

    #[test]
    fn coverage_of_adb_help_top_level_commands() {
        // Top-level commands from `adb --help` (Platform Tools 37.0.x).
        let expected = [
            "devices", "help", "version", "connect", "disconnect", "pair", "forward", "reverse",
            "mdns", "push", "pull", "sync", "shell", "emu", "install", "install-multiple",
            "install-multi-package", "uninstall", "bugreport", "jdwp", "logcat", "server-status",
            "disable-verity", "enable-verity", "keygen", "wait-for", "get-state", "get-serialno",
            "get-devpath", "remount", "reboot", "sideload", "root", "unroot", "usb", "tcpip",
            "start-server", "kill-server", "reconnect", "attach", "detach", "host-features",
            "features", "exec-out", "track-devices",
        ];
        for name in expected {
            let needle = format!("{name} ");
            let found = all().iter().any(|spec| {
                spec.template == name
                    || spec.template.starts_with(&needle)
                    || (name == "wait-for" && spec.template.starts_with("wait-for"))
            });
            assert!(found, "missing top-level adb command: {name}");
        }
    }

    #[test]
    fn sample_commands_build_correct_argv() {
        let devices = find("devices.list_long").unwrap();
        let built = build(devices, |f| f.default.to_owned(), |f| f.default_on, None);
        assert_eq!(built.args, vec!["devices", "-l"]);

        let grant = find("perms.grant").unwrap();
        let built = build(
            grant,
            |f| match f.id {
                "package" => "com.example.app".to_owned(),
                "permission" => "android.permission.CAMERA".to_owned(),
                _ => f.default.to_owned(),
            },
            |f| f.default_on,
            Some("emulator-5554"),
        );
        assert_eq!(
            built.args,
            vec![
                "-s",
                "emulator-5554",
                "shell",
                "pm grant com.example.app android.permission.CAMERA"
            ]
        );

        let raw = find("lab.raw").unwrap();
        let built = build(
            raw,
            |f| if f.id == "args" { "shell \"echo hello\"".to_owned() } else { f.default.to_owned() },
            |f| f.default_on,
            None,
        );
        assert_eq!(built.args, vec!["shell", "echo hello"]);
    }
}
