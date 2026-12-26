use crate::model::{CommandSpec, FieldSpec, Risk, flag, flag_on};

const COMPRESSION: &[(&str, &str)] = &[
    ("", "Default (no -z flag)"),
    ("any", "any"),
    ("none", "none"),
    ("brotli", "brotli"),
    ("lz4", "lz4"),
    ("zstd", "zstd"),
];

const PARTITIONS: &[(&str, &str)] = &[
    ("", "Default (all)"),
    ("all", "all"),
    ("data", "data"),
    ("odm", "odm"),
    ("odm_dlkm", "odm_dlkm"),
    ("oem", "oem"),
    ("product", "product"),
    ("system", "system"),
    ("system_dlkm", "system_dlkm"),
    ("system_ext", "system_ext"),
    ("vendor", "vendor"),
    ("vendor_dlkm", "vendor_dlkm"),
];

pub static COMMANDS: &[CommandSpec] = &[
    CommandSpec {
        id: "files.push",
        tab: "files",
        title: "Push files to device",
        summary: "Copy a local file or folder to the device. The remote path is the destination.",
        syntax: "adb push [options] LOCAL... REMOTE",
        template: "push {flags} {compress} {local} {remote}",
        notes: "Several local items can be separated with `;` in the local field. --sync copies only files that differ on the host and device.",
        fields: &[
            FieldSpec::path("local", "Local file or folder", "Choose a file or type a path", "", true),
            FieldSpec::val("remote", "Remote destination", "/sdcard/Download/", "/sdcard/Download/"),
            FieldSpec::opt_sel("compress", "Compression (-z)", "-z", "", COMPRESSION),
        ],
        flags: &[
            flag("sync", "Only push newer/changed files (--sync)", "--sync"),
            flag("dry_run", "Dry run, do not store files (-n)", "-n"),
            flag("quiet", "Suppress progress messages (-q)", "-q"),
            flag("no_compress", "Disable compression (-Z)", "-Z"),
        ],
        risk: Risk::Caution,
        ..CommandSpec::DEVICE
    },
    CommandSpec {
        id: "files.pull",
        tab: "files",
        title: "Pull files from device",
        summary: "Copy a file or folder from the device to a local file or folder.",
        syntax: "adb pull [options] REMOTE... LOCAL",
        template: "pull {flags} {compress} {remote} {local}",
        notes: "Multiple remote items can be separated with spaces and wrapped in quotes. -a preserves timestamps and file mode where supported.",
        fields: &[
            FieldSpec::val("remote", "Remote file or folder", "/sdcard/Download/", "/sdcard/Download/"),
            FieldSpec::path("local", "Local destination", "Choose a folder or type a path", ".", true),
            FieldSpec::opt_sel("compress", "Compression (-z)", "-z", "", COMPRESSION),
        ],
        flags: &[
            flag("preserve", "Preserve timestamp and mode (-a)", "-a"),
            flag("quiet", "Suppress progress messages (-q)", "-q"),
            flag("no_compress", "Disable compression (-Z)", "-Z"),
        ],
        ..CommandSpec::DEVICE
    },
    CommandSpec {
        id: "files.sync",
        tab: "files",
        title: "Sync a local build to device",
        summary: "Push files from $ANDROID_PRODUCT_OUT to the matching partitions on the device.",
        syntax: "adb sync [options] [all|data|odm|oem|product|system|system_ext|vendor|...]",
        notes: "Set the ANDROID_PRODUCT_OUT environment variable before starting ADBP. Use -l first to preview files.",
        fields: &[FieldSpec::opt_sel("partition", "Partition", "", "", PARTITIONS)],
        flags: &[
            flag("list", "List files only, do not copy (-l)", "-l"),
            flag("dry_run", "Dry run (-n)", "-n"),
            flag("quiet", "Suppress progress messages (-q)", "-q"),
            flag("no_compress", "Disable compression (-Z)", "-Z"),
        ],
        template: "sync {flags} {partition}",
        risk: Risk::Caution,
        ..CommandSpec::DEVICE
    },
    CommandSpec {
        id: "files.ls",
        tab: "files",
        title: "List files in a folder",
        summary: "Run the device's `ls` command to browse files and permissions.",
        syntax: "adb shell ls [-l] [-a] [-h] [-R] PATH",
        template: "ls {flags} {path}",
        fields: &[FieldSpec::val("path", "Device path", "/sdcard/", "/sdcard/")],
        flags: &[
            flag_on("long", "Long format (-l)", "-l"),
            flag("all", "Include hidden entries (-a)", "-a"),
            flag("human", "Human-readable sizes (-h)", "-h"),
            flag("recursive", "List subfolders recursively (-R)", "-R"),
        ],
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "files.cat",
        tab: "files",
        title: "Show a text file",
        summary: "Print the contents of a file on the device to the console.",
        syntax: "adb shell cat PATH",
        template: "cat {path}",
        notes: "Do not use this for large binary files. Use Pull to copy those to the computer.",
        fields: &[FieldSpec::val("path", "Device file path", "/sdcard/Download/file.txt", "/sdcard/Download/file.txt")],
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "files.mkdir",
        tab: "files",
        title: "Create a folder",
        summary: "Create a directory on the device.",
        syntax: "adb shell mkdir [-p] PATH",
        template: "mkdir {flags} {path}",
        fields: &[FieldSpec::text("path", "New folder path", "/sdcard/Download/NewFolder", "", true)],
        flags: &[flag("parents", "Create parent folders too (-p)", "-p")],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "files.cp",
        tab: "files",
        title: "Copy a file or folder",
        summary: "Copy a file or directory to another location on the device.",
        syntax: "adb shell cp [-r] SOURCE DEST",
        template: "cp {flags} {source} {dest}",
        fields: &[
            FieldSpec::text("source", "Source path", "/sdcard/Download/source.txt", "", true),
            FieldSpec::text("dest", "Destination path", "/sdcard/Download/copy.txt", "", true),
        ],
        flags: &[flag("recursive", "Copy folders recursively (-r)", "-r")],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "files.mv",
        tab: "files",
        title: "Move or rename a file",
        summary: "Move a file or directory to a new path on the device.",
        syntax: "adb shell mv SOURCE DEST",
        template: "mv {source} {dest}",
        fields: &[
            FieldSpec::text("source", "Source path", "/sdcard/Download/old.txt", "", true),
            FieldSpec::text("dest", "Destination path", "/sdcard/Download/new.txt", "", true),
        ],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "files.rm",
        tab: "files",
        title: "Delete a file or folder",
        summary: "Permanently remove a file or directory from the device.",
        syntax: "adb shell rm [-r] [-f] PATH",
        template: "rm {flags} {path}",
        notes: "There is no recycle bin for shell deletions. Check the path in the confirmation dialog.",
        fields: &[FieldSpec::text("path", "Path to delete", "/sdcard/Download/file.txt", "", true)],
        flags: &[
            flag("recursive", "Delete folders and their contents (-r)", "-r"),
            flag("force", "Ignore missing files and prompts (-f)", "-f"),
        ],
        risk: Risk::Destructive,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "files.chmod",
        tab: "files",
        title: "Change file permissions",
        summary: "Set the Unix permission mode of a file on the device.",
        syntax: "adb shell chmod MODE PATH",
        template: "chmod {mode} {path}",
        notes: "Shared storage (/sdcard) often ignores Unix modes. This is most useful on app data or local shell folders.",
        fields: &[
            FieldSpec::sel(
                "mode",
                "Mode",
                "644",
                &[
                    ("644", "644 — owner read/write, others read"),
                    ("755", "755 — executable for all"),
                    ("600", "600 — owner read/write only"),
                    ("700", "700 — owner only, executable"),
                    ("777", "777 — read/write/execute for all"),
                ],
            ),
            FieldSpec::text("path", "Device path", "/data/local/tmp/file.txt", "", true),
        ],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "files.df",
        tab: "files",
        title: "Show free disk space",
        summary: "Show filesystem size, used space, and available space.",
        syntax: "adb shell df -h [PATH]",
        template: "df -h {path}",
        fields: &[FieldSpec::val("path", "Device path", "/sdcard", "/sdcard")],
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "files.du",
        tab: "files",
        title: "Show folder size",
        summary: "Show the total disk space used by a folder and its contents.",
        syntax: "adb shell du -sh PATH",
        template: "du -sh {path}",
        fields: &[FieldSpec::val("path", "Device folder", "/sdcard/Download", "/sdcard/Download")],
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "files.find",
        tab: "files",
        title: "Find files by name",
        summary: "Search a folder tree for files that match a name pattern.",
        syntax: "adb shell find PATH -name PATTERN",
        template: "find {path} -name {pattern}",
        fields: &[
            FieldSpec::val("path", "Start folder", "/sdcard/Download", "/sdcard/Download"),
            FieldSpec::val("pattern", "Name pattern", "*.apk", "*.apk").hint("Wrap the pattern in quotes if your shell needs it"),
        ],
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "files.stat",
        tab: "files",
        title: "Show file details",
        summary: "Print size, permissions, owner, and timestamps from the device's `stat` tool.",
        syntax: "adb shell stat PATH",
        template: "stat {path}",
        fields: &[FieldSpec::val("path", "Device path", "/sdcard/Download/file.txt", "/sdcard/Download/file.txt")],
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "files.md5",
        tab: "files",
        title: "MD5 checksum",
        summary: "Print the MD5 hash of a file on the device.",
        syntax: "adb shell md5sum PATH",
        template: "md5sum {path}",
        fields: &[FieldSpec::val("path", "Device path", "/sdcard/Download/file.txt", "/sdcard/Download/file.txt")],
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "files.sha256",
        tab: "files",
        title: "SHA-256 checksum",
        summary: "Print the SHA-256 hash of a file on the device.",
        syntax: "adb shell sha256sum PATH",
        template: "sha256sum {path}",
        fields: &[FieldSpec::val("path", "Device path", "/sdcard/Download/file.txt", "/sdcard/Download/file.txt")],
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "files.unzip",
        tab: "files",
        title: "Extract a ZIP archive",
        summary: "Unzip an archive on the device into a target folder.",
        syntax: "adb shell unzip ARCHIVE -d DEST",
        template: "unzip {archive} -d {dest}",
        fields: &[
            FieldSpec::text("archive", "Device ZIP path", "/sdcard/Download/archive.zip", "", true),
            FieldSpec::text("dest", "Destination folder", "/sdcard/Download/extracted", "", true),
        ],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
    CommandSpec {
        id: "files.touch",
        tab: "files",
        title: "Create an empty file",
        summary: "Create an empty file, or update the modification time of an existing file.",
        syntax: "adb shell touch PATH",
        template: "touch {path}",
        fields: &[FieldSpec::text("path", "Device file path", "/sdcard/Download/new_file.txt", "", true)],
        risk: Risk::Caution,
        ..CommandSpec::SHELL
    },
];
