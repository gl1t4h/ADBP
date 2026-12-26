//! Core command model: declarative specs that become both UI cards and ADB argv.

use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Risk {
    Safe,
    Caution,
    Destructive,
}

impl Risk {
    pub fn needs_confirm(self) -> bool {
        self == Risk::Destructive
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Target {
    /// Runs against the ADB server on this computer; the selected device is not attached.
    Host,
    /// Runs against a device; the selected serial is added with `-s` when one is chosen.
    Device,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FieldKind {
    Text,
    Select,
    File,
    Files,
    SaveFile,
    Path,
    RawArgs,
}

pub type Choices = &'static [(&'static str, &'static str)];

#[derive(Clone, Copy, Debug)]
pub struct FieldSpec {
    pub id: &'static str,
    pub label: &'static str,
    pub placeholder: &'static str,
    pub default: &'static str,
    pub kind: FieldKind,
    pub choices: Choices,
    pub hint: &'static str,
    /// Optional flag or switch placed before the value (for example `--user`).
    pub prefix: &'static str,
    /// A required field must not be empty.
    pub required: bool,
    /// Raw values in shell templates are inserted without automatic quoting.
    pub raw: bool,
}

impl FieldSpec {
    const BASE: Self = Self {
        id: "",
        label: "",
        placeholder: "",
        default: "",
        kind: FieldKind::Text,
        choices: &[],
        hint: "",
        prefix: "",
        required: false,
        raw: false,
    };

    /// Text field. `required` controls validation when it is empty.
    pub const fn text(
        id: &'static str,
        label: &'static str,
        placeholder: &'static str,
        default: &'static str,
        required: bool,
    ) -> Self {
        Self {
            id,
            label,
            placeholder,
            default,
            required,
            ..Self::BASE
        }
    }

    /// Required text field that already has a useful default.
    pub const fn val(
        id: &'static str,
        label: &'static str,
        placeholder: &'static str,
        default: &'static str,
    ) -> Self {
        Self::text(id, label, placeholder, default, true)
    }

    /// Optional text field that becomes `<prefix> <value>` when filled.
    pub const fn opt(
        id: &'static str,
        label: &'static str,
        placeholder: &'static str,
        prefix: &'static str,
    ) -> Self {
        Self {
            id,
            label,
            placeholder,
            prefix,
            ..Self::BASE
        }
    }

    /// Select field that must have a value.
    pub const fn sel(
        id: &'static str,
        label: &'static str,
        default: &'static str,
        choices: Choices,
    ) -> Self {
        Self {
            id,
            label,
            kind: FieldKind::Select,
            choices,
            default,
            required: true,
            ..Self::BASE
        }
    }

    /// Select field with a prefix. An empty default means "do not add this option".
    pub const fn opt_sel(
        id: &'static str,
        label: &'static str,
        prefix: &'static str,
        default: &'static str,
        choices: Choices,
    ) -> Self {
        Self {
            id,
            label,
            kind: FieldKind::Select,
            choices,
            prefix,
            default,
            required: false,
            ..Self::BASE
        }
    }

    /// Select field that always emits its prefix and a default value.
    pub const fn pref_sel(
        id: &'static str,
        label: &'static str,
        prefix: &'static str,
        default: &'static str,
        choices: Choices,
    ) -> Self {
        Self {
            id,
            label,
            kind: FieldKind::Select,
            choices,
            prefix,
            default,
            required: true,
            ..Self::BASE
        }
    }

    /// Text field with a prefix and a default value that is always emitted.
    pub const fn pref_val(
        id: &'static str,
        label: &'static str,
        placeholder: &'static str,
        prefix: &'static str,
        default: &'static str,
    ) -> Self {
        Self {
            id,
            label,
            placeholder,
            prefix,
            default,
            required: true,
            ..Self::BASE
        }
    }

    pub const fn hint(mut self, hint: &'static str) -> Self {
        self.hint = hint;
        self
    }

    /// Local file picker.
    pub const fn file(id: &'static str, label: &'static str) -> Self {
        Self {
            id,
            label,
            placeholder: "Choose a file…",
            kind: FieldKind::File,
            required: true,
            ..Self::BASE
        }
    }

    /// Local multi-file picker. Selected paths are joined with `;`.
    pub const fn files(id: &'static str, label: &'static str) -> Self {
        Self {
            id,
            label,
            placeholder: "Choose one or more files…",
            kind: FieldKind::Files,
            required: true,
            ..Self::BASE
        }
    }

    /// Local path: shows both file and folder pickers, and also accepts typed paths.
    pub const fn path(
        id: &'static str,
        label: &'static str,
        placeholder: &'static str,
        default: &'static str,
        required: bool,
    ) -> Self {
        Self {
            id,
            label,
            placeholder,
            default,
            kind: FieldKind::Path,
            required,
            ..Self::BASE
        }
    }

    /// Local save-file picker.
    pub const fn save(
        id: &'static str,
        label: &'static str,
        placeholder: &'static str,
        default: &'static str,
        required: bool,
    ) -> Self {
        Self {
            id,
            label,
            placeholder,
            default,
            kind: FieldKind::SaveFile,
            required,
            ..Self::BASE
        }
    }

    /// Raw text inserted into a remote shell command without automatic quoting.
    pub const fn raw(
        id: &'static str,
        label: &'static str,
        placeholder: &'static str,
        default: &'static str,
        required: bool,
    ) -> Self {
        Self {
            id,
            label,
            placeholder,
            default,
            required,
            raw: true,
            ..Self::BASE
        }
    }

    /// Optional raw fragment inserted without quoting and omitted when empty.
    pub const fn extra(id: &'static str, label: &'static str, placeholder: &'static str) -> Self {
        Self {
            id,
            label,
            placeholder,
            raw: true,
            ..Self::BASE
        }
    }

    /// Raw ADB arguments, split with quote-aware rules by the command builder.
    pub const fn raw_args(
        id: &'static str,
        label: &'static str,
        placeholder: &'static str,
        default: &'static str,
    ) -> Self {
        Self {
            id,
            label,
            placeholder,
            default,
            kind: FieldKind::RawArgs,
            required: true,
            raw: true,
            ..Self::BASE
        }
    }

    pub fn choice_label<'a>(&self, value: &'a str) -> &'a str {
        self.choices
            .iter()
            .find(|(v, _)| *v == value)
            .map(|(_, l)| *l)
            .unwrap_or(value)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct FlagSpec {
    pub id: &'static str,
    pub label: &'static str,
    /// Flag text. Spaces split it into several argv tokens (for example `--flag hide-notifications`).
    pub arg: &'static str,
    pub default_on: bool,
}

/// Optional checkbox flag, off by default.
pub const fn flag(id: &'static str, label: &'static str, arg: &'static str) -> FlagSpec {
    FlagSpec {
        id,
        label,
        arg,
        default_on: false,
    }
}

/// Checkbox flag that is on by default.
pub const fn flag_on(id: &'static str, label: &'static str, arg: &'static str) -> FlagSpec {
    FlagSpec {
        id,
        label,
        arg,
        default_on: true,
    }
}

#[derive(Clone, Copy, Debug)]
pub struct CommandSpec {
    pub id: &'static str,
    pub tab: &'static str,
    pub title: &'static str,
    pub summary: &'static str,
    /// Human-readable syntax shown on the card.
    pub syntax: &'static str,
    /// Arguments after `adb`. `{field}` tokens expand fields, `{flags}` expands selected flags.
    pub template: &'static str,
    pub notes: &'static str,
    pub fields: &'static [FieldSpec],
    pub flags: &'static [FlagSpec],
    pub risk: Risk,
    pub target: Target,
    /// Run the built command through `adb shell <remote command>`.
    pub via_shell: bool,
    pub long_running: bool,
    /// When set, the field holds a local path that receives stdout (used for screenshots).
    pub redirect_stdout_field: &'static str,
    /// Refresh the device list after this command succeeds.
    pub refresh_devices_after: bool,
}

impl CommandSpec {
    pub const HOST: Self = Self {
        id: "",
        tab: "",
        title: "",
        summary: "",
        syntax: "",
        template: "",
        notes: "",
        fields: &[],
        flags: &[],
        risk: Risk::Safe,
        target: Target::Host,
        via_shell: false,
        long_running: false,
        redirect_stdout_field: "",
        refresh_devices_after: false,
    };

    pub const DEVICE: Self = Self {
        target: Target::Device,
        ..Self::HOST
    };

    pub const SHELL: Self = Self {
        target: Target::Device,
        via_shell: true,
        ..Self::HOST
    };

    pub fn find_field(&self, id: &str) -> Option<&'static FieldSpec> {
        self.fields.iter().find(|f| f.id == id)
    }

}

/// A fully built ADB invocation.
#[derive(Clone, Debug, Default)]
pub struct Built {
    /// Arguments after the ADB executable, including `-s SERIAL` when selected.
    pub args: Vec<String>,
    /// Copyable preview beginning with `adb`.
    pub preview: String,
    /// Labels of required fields that are still empty.
    pub missing: Vec<String>,
    /// Optional local path that receives stdout.
    pub redirect_stdout: Option<PathBuf>,
}

impl Built {
    pub fn is_valid(&self) -> bool {
        self.missing.is_empty()
    }
}

/// Build an ADB invocation from a command spec and current form values.
///
/// `value(field)` returns the current text/selection value; `flag_on(flag)` returns checkbox state.
pub fn build<F, G>(
    spec: &'static CommandSpec,
    value: F,
    flag_on: G,
    serial: Option<&str>,
) -> Built
where
    F: Fn(&FieldSpec) -> String,
    G: Fn(&FlagSpec) -> bool,
{
    let mut missing = Vec::new();
    for field in spec.fields {
        let v = value(field);
        if field.required && v.trim().is_empty() {
            missing.push(field.label.to_owned());
        }
    }

    let mut argv: Vec<String> = Vec::new();
    let mut remote_chunks: Vec<String> = Vec::new();

    for token in spec.template.split_whitespace() {
        if token == "{flags}" {
            for flag in spec.flags {
                if flag_on(flag) {
                    for part in flag.arg.split_whitespace() {
                        push_token(spec.via_shell, &mut argv, &mut remote_chunks, part);
                    }
                }
            }
            continue;
        }

        if let Some(inner) = token.strip_prefix('{').and_then(|t| t.strip_suffix('}')) {
            if let Some(field) = spec.find_field(inner) {
                let raw_value = value(field);
                let v = raw_value.trim();
                if v.is_empty() {
                    continue;
                }
                if field.kind == FieldKind::RawArgs {
                    for part in split_args(v) {
                        push_token(spec.via_shell, &mut argv, &mut remote_chunks, &part);
                    }
                    continue;
                }
                for part in field.prefix.split_whitespace() {
                    push_token(spec.via_shell, &mut argv, &mut remote_chunks, part);
                }
                if spec.via_shell {
                    if field.raw {
                        // Keep raw fragments intact so the remote shell can parse them.
                        remote_chunks.push(v.to_owned());
                    } else {
                        remote_chunks.push(quote_remote(v));
                    }
                } else {
                    argv.push(v.to_owned());
                }
                continue;
            }
        }

        if token.contains('{') {
            // Embedded placeholder such as wait-for-{transport}-{state}.
            let mut expanded = String::new();
            let mut rest = token;
            let mut skip_token = false;
            while let Some(start) = rest.find('{') {
                expanded.push_str(&rest[..start]);
                let after = &rest[start + 1..];
                if let Some(end) = after.find('}') {
                    let name = &after[..end];
                    if let Some(field) = spec.find_field(name) {
                        let v = value(field);
                        let v = v.trim();
                        if v.is_empty() {
                            skip_token = true;
                            break;
                        }
                        expanded.push_str(v);
                    } else {
                        expanded.push('{');
                        expanded.push_str(name);
                        expanded.push('}');
                    }
                    rest = &after[end + 1..];
                } else {
                    expanded.push_str(&rest[start..]);
                    rest = "";
                    break;
                }
            }
            if !skip_token {
                expanded.push_str(rest);
                push_token(spec.via_shell, &mut argv, &mut remote_chunks, &expanded);
            }
            continue;
        }

        push_token(spec.via_shell, &mut argv, &mut remote_chunks, token);
    }

    let mut command_args: Vec<String> = if spec.via_shell {
        let mut args = vec!["shell".to_owned()];
        let remote = remote_chunks.join(" ");
        if !remote.is_empty() {
            args.push(remote);
        }
        args
    } else {
        argv
    };

    let mut final_args: Vec<String> = Vec::new();
    if spec.target == Target::Device {
        if let Some(serial) = serial.filter(|s| !s.trim().is_empty()) {
            final_args.push("-s".to_owned());
            final_args.push(serial.to_owned());
        }
    }
    final_args.append(&mut command_args);

    let mut redirect_stdout = None;
    let mut preview = String::from("adb");
    for arg in &final_args {
        preview.push(' ');
        preview.push_str(&preview_quote(arg));
    }
    if !spec.redirect_stdout_field.is_empty() {
        if let Some(field) = spec.find_field(spec.redirect_stdout_field) {
            let path = value(field).trim().to_owned();
            if !path.is_empty() {
                preview.push_str(" > ");
                preview.push_str(&preview_quote(&path));
                redirect_stdout = Some(PathBuf::from(path));
            }
        }
    }

    Built {
        args: final_args,
        preview,
        missing,
        redirect_stdout,
    }
}

fn push_token(via_shell: bool, argv: &mut Vec<String>, remote: &mut Vec<String>, token: &str) {
    if via_shell {
        remote.push(token.to_owned());
    } else {
        argv.push(token.to_owned());
    }
}

/// Quote a value for the device's remote shell when needed.
pub fn quote_remote(value: &str) -> String {
    if value.is_empty() {
        return "''".to_owned();
    }
    let safe = value.chars().all(|c| {
        c.is_ascii_alphanumeric() || matches!(c, '_' | '@' | '%' | '+' | '=' | ':' | ',' | '.' | '/' | '-')
    });
    if safe {
        value.to_owned()
    } else {
        format!("'{}'", value.replace('\'', "'\\''"))
    }
}

/// Quote an argument for display and copy/paste in a local terminal.
pub fn preview_quote(arg: &str) -> String {
    if !arg.is_empty()
        && arg.chars().all(|c| {
            c.is_ascii_alphanumeric()
                || matches!(c, '_' | '@' | '%' | '+' | '=' | ':' | ',' | '.' | '/' | '-' | '\\')
        })
    {
        return arg.to_owned();
    }
    let escaped = arg.replace('\\', "\\\\").replace('"', "\\\"");
    format!("\"{escaped}\"")
}

/// Split a command line into arguments. Single quotes group literally, double quotes allow `\"`
/// and `\\` escapes, and a backslash outside quotes only escapes whitespace or quotes.
/// This keeps Windows paths such as `C:\Users\me\app.apk` intact.
pub fn split_args(input: &str) -> Vec<String> {
    let mut args = Vec::new();
    let mut current = String::new();
    let mut has_token = false;
    let mut quote: Option<char> = None;
    let mut chars = input.chars().peekable();

    while let Some(c) = chars.next() {
        match quote {
            Some('\'') => {
                if c == '\'' {
                    quote = None;
                } else {
                    current.push(c);
                }
            }
            Some('"') => {
                if c == '"' {
                    quote = None;
                } else if c == '\\' {
                    match chars.peek() {
                        Some('"') | Some('\\') => {
                            current.push(chars.next().unwrap());
                        }
                        _ => current.push(c),
                    }
                } else {
                    current.push(c);
                }
            }
            None => {
                if c == '\'' || c == '"' {
                    quote = Some(c);
                    has_token = true;
                } else if c == '\\' {
                    match chars.peek() {
                        Some(next) if next.is_whitespace() || *next == '\'' || *next == '"' => {
                            current.push(chars.next().unwrap());
                            has_token = true;
                        }
                        _ => {
                            current.push(c);
                            has_token = true;
                        }
                    }
                } else if c.is_whitespace() {
                    if has_token {
                        args.push(std::mem::take(&mut current));
                        has_token = false;
                    }
                } else {
                    current.push(c);
                    has_token = true;
                }
            }
            _ => unreachable!(),
        }
    }
    if has_token {
        args.push(current);
    }
    args
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_args_handles_quotes_and_windows_paths() {
        assert_eq!(split_args("devices -l"), vec!["devices", "-l"]);
        assert_eq!(
            split_args("shell \"hello world\" 'two words'"),
            vec!["shell", "hello world", "two words"]
        );
        assert_eq!(
            split_args(r#"push "C:\Users\me\My App\app.apk" /sdcard/Download/"#),
            vec!["push", r#"C:\Users\me\My App\app.apk"#, "/sdcard/Download/"]
        );
        assert_eq!(split_args(""), Vec::<String>::new());
    }
}
