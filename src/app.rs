//! ADBP application: state, background ADB jobs, and the egui interface.

use crate::catalog::{self, Tab};
use crate::model::{self, Built, CommandSpec, FieldKind, FieldSpec, FlagSpec, Risk};
use crate::runner::{self, RunEvent, RunHandle};
use crate::theme::{
    self, ACCENT, ACCENT_DARK, ACCENT_HOVER, ACCENT_INK, AMBER, AMBER_DIM, BG, BG_DEEP, BORDER,
    BORDER_BRIGHT, BORDER_SOFT, CARD, CARD_HOVER, CONSOLE_BG, DIM, HEADER, INPUT_BG, MUTED, RED,
    RED_DIM, SIDEBAR, SKY, SKY_DIM, SURFACE, TEXT, TEXT_SOFT, font_mono, font_semibold, font_ui,
    paint_icon_at,
};
use eframe::egui::{
    self, Align, Align2, CentralPanel, Color32, CornerRadius, CursorIcon, Frame, Id, Key, Label,
    Layout, Margin, Modifiers, Panel, Response, RichText, ScrollArea, Sense, Stroke, StrokeKind,
    TextEdit, Ui, pos2, vec2,
};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender};
use std::thread;
use std::time::{Duration, Instant};

const CONSOLE_OPEN_HEIGHT: f32 = 232.0;
const CONSOLE_BAR_HEIGHT: f32 = 44.0;
const MAX_OUTPUT_LINES: usize = 10_000;
const MAX_HISTORY: usize = 60;
const AUTO_DEVICE: &str = "__auto__";
#[cfg(not(target_os = "windows"))]
const PLATFORM_TOOLS_PAGE: &str = "https://developer.android.com/tools/releases/platform-tools";

// ---------------------------------------------------------------------------
// Persistent state & runtime-only types
// ---------------------------------------------------------------------------

#[derive(Serialize, Deserialize)]
#[serde(default)]
struct Persisted {
    adb_path: String,
    device: String,
    view: String,
    values: HashMap<String, String>,
    flags: HashMap<String, bool>,
    favorites: Vec<String>,
    console_open: bool,
}

impl Default for Persisted {
    fn default() -> Self {
        Self {
            adb_path: String::new(),
            device: String::new(),
            view: "start".to_owned(),
            values: HashMap::new(),
            flags: HashMap::new(),
            favorites: Vec::new(),
            console_open: true,
        }
    }
}

impl Persisted {
    fn load() -> Self {
        let Some(path) = config_file() else {
            return Self::default();
        };
        let Ok(text) = std::fs::read_to_string(path) else {
            return Self::default();
        };
        let mut state: Self = serde_json::from_str(&text).unwrap_or_default();
        let valid_ids: Vec<&str> = catalog::all().iter().map(|s| s.id).collect();
        state.favorites.retain(|id| valid_ids.contains(&id.as_str()));
        if state.view != "start"
            && state.view != "favorites"
            && catalog::tab(&state.view).is_none()
        {
            state.view = "start".to_owned();
        }
        state
    }

    fn save(&self) {
        let Some(path) = config_file() else { return };
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(path, json);
        }
    }
}

fn config_file() -> Option<PathBuf> {
    dirs::config_dir().map(|d| d.join("ADBP").join("state.json"))
}

#[derive(Clone, Debug)]
struct Device {
    serial: String,
    state: String,
    details: String,
}

impl Device {
    fn model(&self) -> String {
        self.details
            .split_whitespace()
            .find_map(|part| part.strip_prefix("model:"))
            .map(|m| m.replace('_', " "))
            .unwrap_or_else(|| self.serial.clone())
    }

    fn picker_label(&self) -> String {
        let name = self.model();
        if self.state == "device" {
            format!("{name} · {}", self.serial)
        } else {
            format!("{name} · {} ({})", self.serial, self.state)
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ConsoleTab {
    Output,
    History,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum RunStatus {
    Idle,
    Running,
    Success,
    Failed,
    Cancelled,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum LineKind {
    Out,
    Err,
    Info,
}

#[derive(Clone)]
struct OutLine {
    kind: LineKind,
    text: String,
}

struct ConsoleState {
    open: bool,
    tab: ConsoleTab,
    running: bool,
    cancelling: bool,
    run_id: u64,
    title: String,
    preview: String,
    args: Vec<String>,
    spec_id: Option<String>,
    refresh_after: bool,
    status: RunStatus,
    lines: VecDeque<OutLine>,
    started: Option<Instant>,
    elapsed: Option<Duration>,
    exit_code: Option<i32>,
    redirect_target: Option<PathBuf>,
    handle: Option<RunHandle>,
    input: String,
    focus_input: bool,
}

impl Default for ConsoleState {
    fn default() -> Self {
        Self {
            open: true,
            tab: ConsoleTab::Output,
            running: false,
            cancelling: false,
            run_id: 0,
            title: String::new(),
            preview: String::new(),
            args: Vec::new(),
            spec_id: None,
            refresh_after: false,
            status: RunStatus::Idle,
            lines: VecDeque::new(),
            started: None,
            elapsed: None,
            exit_code: None,
            redirect_target: None,
            handle: None,
            input: String::new(),
            focus_input: false,
        }
    }
}

#[derive(Clone)]
struct HistoryEntry {
    label: String,
    preview: String,
    args: Vec<String>,
    spec_id: Option<String>,
    redirect_stdout: Option<PathBuf>,
    success: bool,
    exit_code: Option<i32>,
    duration_secs: f64,
}

struct PendingRun {
    spec: &'static CommandSpec,
    built: Built,
    label: String,
}

enum DownloadState {
    Idle,
    Working,
}

enum HostEvent {
    Version {
        path: String,
        result: Result<String, String>,
    },
    Devices {
        path: String,
        result: Result<Vec<Device>, String>,
    },
    DownloadFinished(Result<String, String>),
}

enum SetupAction {
    None,
    Download,
    Browse,
    Settings,
}

#[derive(Clone, Copy)]
enum Btn {
    Primary,
    Secondary,
    Danger,
    DangerSolid,
    Ghost,
}

// ---------------------------------------------------------------------------
// App state
// ---------------------------------------------------------------------------

pub struct AdbpApp {
    persisted: Persisted,
    dirty: bool,
    last_save: Instant,

    view: String,
    search: String,
    focus_search: bool,

    // ADB tool
    adb_path: String,
    adb_version: Option<String>,
    adb_error: Option<String>,
    adb_checking: bool,
    devices: Vec<Device>,
    devices_checking: bool,
    device_error: Option<String>,
    download: DownloadState,

    // Dialogs & transient UI
    show_settings: bool,
    setup_path_edit: String,
    setup_message: Option<(bool, String)>,
    pending_confirm: Option<PendingRun>,
    invalid_cmd: Option<String>,
    copied_flash: Option<(String, Instant)>,

    // Channels & processes
    ctx: egui::Context,
    run_tx: Sender<RunEvent>,
    run_rx: Receiver<RunEvent>,
    host_tx: Sender<HostEvent>,
    host_rx: Receiver<HostEvent>,
    next_run_id: u64,
    console: ConsoleState,
    history: VecDeque<HistoryEntry>,
}

impl AdbpApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        theme::configure(&cc.egui_ctx);
        let persisted = Persisted::load();
        let (run_tx, run_rx) = runner::channel();
        let (host_tx, host_rx) = runner::channel();
        let console_open = persisted.console_open;
        let mut console = ConsoleState::default();
        console.open = console_open;

        let mut app = Self {
            view: persisted.view.clone(),
            persisted,
            dirty: false,
            last_save: Instant::now(),
            search: String::new(),
            focus_search: false,
            adb_path: String::new(),
            adb_version: None,
            adb_error: None,
            adb_checking: false,
            devices: Vec::new(),
            devices_checking: false,
            device_error: None,
            download: DownloadState::Idle,
            show_settings: false,
            setup_path_edit: String::new(),
            setup_message: None,
            pending_confirm: None,
            invalid_cmd: None,
            copied_flash: None,
            ctx: cc.egui_ctx.clone(),
            run_tx,
            run_rx,
            host_tx,
            host_rx,
            next_run_id: 0,
            console,
            history: VecDeque::new(),
        };
        app.init_adb();
        app
    }

    fn init_adb(&mut self) {
        let stored = self.persisted.adb_path.trim().trim_matches('"').to_owned();
        let mut path = stored.clone();
        let stored_looks_like_path = stored.contains('/') || stored.contains('\\');
        let stored_ok = !stored.is_empty() && (!stored_looks_like_path || Path::new(&stored).is_file());
        if !stored_ok {
            path = find_adb().unwrap_or_default();
        }
        self.adb_path = path.clone();
        self.persisted.adb_path = path;
        self.setup_path_edit = self.adb_path.clone();
        self.check_version();
        self.refresh_devices();
    }

    fn mark_dirty(&mut self) {
        self.dirty = true;
    }

    fn save_if_needed(&mut self) {
        if self.dirty && self.last_save.elapsed() > Duration::from_millis(600) {
            self.save_now();
        }
    }

    fn save_now(&mut self) {
        self.persisted.view = self.view.clone();
        self.persisted.save();
        self.dirty = false;
        self.last_save = Instant::now();
    }

    fn shutdown(&mut self) {
        if let Some(handle) = self.console.handle.take() {
            handle.stop();
        }
        self.save_now();
    }

    fn set_view(&mut self, view: String) {
        self.view = view.clone();
        self.persisted.view = view;
        self.mark_dirty();
    }

    fn open_settings(&mut self) {
        self.setup_path_edit = self.adb_path.clone();
        self.setup_message = None;
        self.show_settings = true;
    }

    fn adb_ready(&self) -> bool {
        !self.adb_path.trim().is_empty() && self.adb_version.is_some()
    }

    fn short_adb_version(&self) -> String {
        self.adb_version
            .as_deref()
            .map(|v| v.split('-').next().unwrap_or(v).to_owned())
            .unwrap_or_else(|| "Not set".to_owned())
    }

    fn selected_serial(&self) -> Option<&str> {
        let choice = self.persisted.device.as_str();
        if choice.is_empty() || choice == AUTO_DEVICE {
            None
        } else {
            Some(choice)
        }
    }

    // -----------------------------------------------------------------------
    // ADB discovery, version check, device list, download
    // -----------------------------------------------------------------------

    fn apply_adb_path(&mut self, path: String) {
        let path = path.trim().trim_matches('"').to_owned();
        self.adb_path = path.clone();
        self.persisted.adb_path = path.clone();
        self.setup_path_edit = path;
        self.adb_version = None;
        self.adb_error = None;
        self.adb_checking = false;
        self.devices.clear();
        self.device_error = None;
        self.devices_checking = false;
        self.mark_dirty();
        self.check_version();
        self.refresh_devices();
    }

    fn check_version(&mut self) {
        if self.adb_path.trim().is_empty() {
            self.adb_checking = false;
            self.adb_version = None;
            self.adb_error = None;
            return;
        }
        self.adb_checking = true;
        self.adb_error = None;
        let path = self.adb_path.clone();
        let tx = self.host_tx.clone();
        let ctx = self.ctx.clone();
        thread::spawn(move || {
            let result = match runner::capture(&path, &["version"]) {
                Ok((out, err, true)) => parse_version(&out, &err)
                    .ok_or_else(|| "adb version returned no version line".to_owned()),
                Ok((out, err, false)) => Err(command_error("adb version", &out, &err)),
                Err(e) => Err(e),
            };
            let _ = tx.send(HostEvent::Version { path, result });
            ctx.request_repaint();
        });
    }

    fn refresh_devices(&mut self) {
        if self.adb_path.trim().is_empty() {
            self.devices_checking = false;
            self.devices.clear();
            self.reconcile_device_choice();
            return;
        }
        self.devices_checking = true;
        let path = self.adb_path.clone();
        let tx = self.host_tx.clone();
        let ctx = self.ctx.clone();
        thread::spawn(move || {
            let result = match runner::capture(&path, &["devices", "-l"]) {
                Ok((out, _, true)) => Ok(parse_devices(&out)),
                Ok((out, err, false)) => Err(command_error("adb devices -l", &out, &err)),
                Err(e) => Err(e),
            };
            let _ = tx.send(HostEvent::Devices { path, result });
            ctx.request_repaint();
        });
    }

    fn reconcile_device_choice(&mut self) {
        let choice = self.persisted.device.clone();
        if choice == AUTO_DEVICE {
            return;
        }
        let still_there = self.devices.iter().any(|d| d.serial == choice);
        if !still_there {
            let next = self
                .devices
                .first()
                .map(|d| d.serial.clone())
                .unwrap_or_default();
            if next != self.persisted.device {
                self.persisted.device = next;
                self.mark_dirty();
            }
        }
    }

    fn start_download(&mut self) {
        if matches!(self.download, DownloadState::Working) {
            return;
        }
        self.download = DownloadState::Working;
        self.setup_message = None;
        let tx = self.host_tx.clone();
        let ctx = self.ctx.clone();
        thread::spawn(move || {
            let result = download_platform_tools();
            let _ = tx.send(HostEvent::DownloadFinished(result));
            ctx.request_repaint();
        });
    }

    fn drain_host_events(&mut self) {
        while let Ok(ev) = self.host_rx.try_recv() {
            match ev {
                HostEvent::Version { path, result } => {
                    if path != self.adb_path {
                        continue;
                    }
                    self.adb_checking = false;
                    match result {
                        Ok(version) => {
                            self.adb_version = Some(version);
                            self.adb_error = None;
                        }
                        Err(err) => {
                            self.adb_version = None;
                            self.adb_error = Some(err);
                        }
                    }
                }
                HostEvent::Devices { path, result } => {
                    if path != self.adb_path {
                        continue;
                    }
                    self.devices_checking = false;
                    match result {
                        Ok(list) => {
                            self.devices = list;
                            self.device_error = None;
                        }
                        Err(err) => {
                            self.devices.clear();
                            self.device_error = Some(err);
                        }
                    }
                    self.reconcile_device_choice();
                }
                HostEvent::DownloadFinished(result) => match result {
                    Ok(path) => {
                        self.download = DownloadState::Idle;
                        self.setup_message = Some((
                            true,
                            "Platform Tools downloaded. ADB is being checked.".to_owned(),
                        ));
                        self.apply_adb_path(path);
                    }
                    Err(err) => {
                        self.download = DownloadState::Idle;
                        self.setup_message = Some((false, format!("Download failed: {err}")));
                    }
                },
            }
        }
    }

    // -----------------------------------------------------------------------
    // Command construction & execution
    // -----------------------------------------------------------------------

    fn field_key(spec_id: &str, field_id: &str) -> String {
        format!("{spec_id}.{field_id}")
    }

    fn flag_key(spec_id: &str, flag_id: &str) -> String {
        format!("{spec_id}.{flag_id}")
    }

    fn field_value(&self, spec: &CommandSpec, field: &FieldSpec) -> String {
        self.persisted
            .values
            .get(&Self::field_key(spec.id, field.id))
            .cloned()
            .unwrap_or_else(|| field.default.to_owned())
    }

    fn flag_value(&self, spec: &CommandSpec, flag: &FlagSpec) -> bool {
        self.persisted
            .flags
            .get(&Self::flag_key(spec.id, flag.id))
            .copied()
            .unwrap_or(flag.default_on)
    }

    fn set_field_value(&mut self, spec: &CommandSpec, field: &FieldSpec, value: String) {
        self.persisted
            .values
            .insert(Self::field_key(spec.id, field.id), value);
        self.mark_dirty();
    }

    fn set_flag_value(&mut self, spec: &CommandSpec, flag: &FlagSpec, value: bool) {
        self.persisted
            .flags
            .insert(Self::flag_key(spec.id, flag.id), value);
        self.mark_dirty();
    }

    fn build_for(&self, spec: &'static CommandSpec) -> Built {
        model::build(
            spec,
            |field| self.field_value(spec, field),
            |flag| self.flag_value(spec, flag),
            self.selected_serial(),
        )
    }

    fn args_with_serial(&self, mut command_args: Vec<String>) -> Vec<String> {
        let mut args = Vec::new();
        if let Some(serial) = self.selected_serial() {
            args.push("-s".to_owned());
            args.push(serial.to_owned());
        }
        args.append(&mut command_args);
        args
    }

    fn is_favorite(&self, id: &str) -> bool {
        self.persisted.favorites.iter().any(|f| f == id)
    }

    fn toggle_favorite(&mut self, id: &str) {
        if let Some(pos) = self.persisted.favorites.iter().position(|f| f == id) {
            self.persisted.favorites.remove(pos);
        } else {
            self.persisted.favorites.push(id.to_owned());
        }
        self.mark_dirty();
    }

    fn request_run(&mut self, spec: &'static CommandSpec, built: Built) {
        if !built.is_valid() {
            self.invalid_cmd = Some(spec.id.to_owned());
            self.console.open = true;
            self.persisted.console_open = true;
            self.console.tab = ConsoleTab::Output;
            if !self.console.running {
                self.console.lines.clear();
                self.console.status = RunStatus::Idle;
                self.console.elapsed = None;
                self.console.title.clear();
                self.console.preview.clear();
            }
            self.push_line(
                LineKind::Err,
                format!(
                    "{}: fill in required fields first ({}).",
                    spec.title,
                    built.missing.join(", ")
                ),
            );
            self.mark_dirty();
            return;
        }
        if self.adb_path.trim().is_empty() {
            self.open_settings();
            return;
        }
        self.invalid_cmd = None;
        let label = spec.title.to_owned();
        if spec.risk.needs_confirm() {
            self.pending_confirm = Some(PendingRun { spec, built, label });
            return;
        }
        self.execute_built(Some(spec), built, label);
    }

    fn execute_built(&mut self, spec: Option<&'static CommandSpec>, built: Built, label: String) {
        if self.adb_path.trim().is_empty() {
            self.open_settings();
            return;
        }
        // Replacing a running process: kill the old one and ignore its late events by run id.
        if let Some(handle) = self.console.handle.take() {
            handle.stop();
        }
        self.next_run_id = self.next_run_id.wrapping_add(1);
        let run_id = self.next_run_id;
        self.console.open = true;
        self.persisted.console_open = true;
        self.console.tab = ConsoleTab::Output;
        self.console.running = true;
        self.console.cancelling = false;
        self.console.run_id = run_id;
        self.console.title = label;
        self.console.preview = built.preview.clone();
        self.console.args = built.args.clone();
        self.console.spec_id = spec.map(|s| s.id.to_owned());
        self.console.refresh_after = spec.is_some_and(|s| s.refresh_devices_after);
        self.console.status = RunStatus::Running;
        self.console.lines.clear();
        self.console.started = Some(Instant::now());
        self.console.elapsed = None;
        self.console.exit_code = None;
        self.console.redirect_target = built.redirect_stdout.clone();
        self.console.input.clear();
        self.console.focus_input = spec.is_some_and(|s| matches!(s.id, "shell.interactive" | "lab.sqlite"));
        self.push_line(LineKind::Info, format!("$ {}", built.preview));
        self.mark_dirty();

        let tx = self.run_tx.clone();
        let ctx = self.ctx.clone();
        match runner::spawn(
            &self.adb_path,
            &built.args,
            built.redirect_stdout.clone(),
            run_id,
            tx,
            move || ctx.request_repaint(),
        ) {
            Ok(handle) => {
                self.console.handle = Some(handle);
            }
            Err(err) => {
                self.console.running = false;
                self.console.status = RunStatus::Failed;
                self.console.elapsed = Some(Duration::ZERO);
                self.console.handle = None;
                self.push_line(LineKind::Err, err);
            }
        }
    }

    fn stop_current(&mut self) {
        if let Some(handle) = &self.console.handle {
            if !self.console.cancelling {
                handle.stop();
                self.console.cancelling = true;
            }
        }
    }

    fn send_stdin(&mut self, line: String) {
        let sent = match &self.console.handle {
            Some(handle) => handle.send_input(&line),
            None => {
                self.push_line(LineKind::Err, "No running process accepts input.".to_owned());
                return;
            }
        };
        let shown = if line.is_empty() {
            "› (empty line)".to_owned()
        } else {
            format!("› {line}")
        };
        self.push_line(LineKind::Info, shown);
        if !sent {
            self.push_line(LineKind::Err, "Could not send input to the process.".to_owned());
        }
    }

    fn push_line(&mut self, kind: LineKind, text: String) {
        self.console.lines.push_back(OutLine { kind, text });
        while self.console.lines.len() > MAX_OUTPUT_LINES {
            self.console.lines.pop_front();
        }
    }

    fn clear_console(&mut self) {
        if self.console.running {
            return;
        }
        self.console.lines.clear();
        self.console.status = RunStatus::Idle;
        self.console.elapsed = None;
        self.console.exit_code = None;
        self.console.title.clear();
        self.console.preview.clear();
        self.console.args.clear();
        self.console.spec_id = None;
        self.console.redirect_target = None;
        self.console.input.clear();
    }

    fn drain_run_events(&mut self) {
        while let Ok(event) = self.run_rx.try_recv() {
            match event {
                RunEvent::Stdout { run_id, line } => {
                    if run_id == self.console.run_id && self.console.running {
                        self.push_line(LineKind::Out, line);
                    }
                }
                RunEvent::Stderr { run_id, line } => {
                    if run_id == self.console.run_id && self.console.running {
                        self.push_line(LineKind::Err, line);
                    }
                }
                RunEvent::Finished {
                    run_id,
                    exit_code,
                    success,
                    cancelled,
                    elapsed,
                } => {
                    if run_id != self.console.run_id || !self.console.running {
                        continue;
                    }
                    self.console.running = false;
                    self.console.cancelling = false;
                    self.console.handle = None;
                    self.console.elapsed = Some(elapsed);
                    self.console.exit_code = exit_code;
                    self.console.status = if cancelled {
                        RunStatus::Cancelled
                    } else if success {
                        RunStatus::Success
                    } else {
                        RunStatus::Failed
                    };

                    let redirect = self.console.redirect_target.clone();
                    if let Some(path) = &redirect {
                        if success {
                            self.push_line(
                                LineKind::Info,
                                format!("Saved command output to {}", path.display()),
                            );
                        } else {
                            self.push_line(
                                LineKind::Err,
                                "The command failed, so its output file may be empty.".to_owned(),
                            );
                        }
                    }
                    if cancelled {
                        self.push_line(LineKind::Info, "Stopped by user.".to_owned());
                    } else if !success {
                        self.push_line(
                            LineKind::Info,
                            format!(
                                "Process finished with exit code {}.",
                                exit_code.map(|c| c.to_string()).unwrap_or_else(|| "unknown".to_owned())
                            ),
                        );
                    }

                    let entry = HistoryEntry {
                        label: self.console.title.clone(),
                        preview: self.console.preview.clone(),
                        args: self.console.args.clone(),
                        spec_id: self.console.spec_id.clone(),
                        redirect_stdout: redirect,
                        success,
                        exit_code,
                        duration_secs: elapsed.as_secs_f64(),
                    };
                    self.history.push_front(entry);
                    while self.history.len() > MAX_HISTORY {
                        self.history.pop_back();
                    }

                    if success && self.console.refresh_after {
                        self.refresh_devices();
                    }
                }
            }
        }
    }

    fn run_quick_key(&mut self, keycode: &str) {
        if self.adb_path.trim().is_empty() {
            self.open_settings();
            return;
        }
        let args = self.args_with_serial(vec![
            "shell".to_owned(),
            format!("input keyevent {keycode}"),
        ]);
        let built = built_from_args(args);
        self.execute_built(None, built, format!("Quick action · {keycode}"));
    }

    fn rerun_history(&mut self, entry: &HistoryEntry) {
        let built = Built {
            args: entry.args.clone(),
            preview: entry.preview.clone(),
            missing: Vec::new(),
            redirect_stdout: entry.redirect_stdout.clone(),
        };
        let spec = entry.spec_id.as_deref().and_then(catalog::find);
        self.execute_built(spec, built, entry.label.clone());
    }

    // -----------------------------------------------------------------------
    // Root frame
    // -----------------------------------------------------------------------

    fn frame_ui(&mut self, ui: &mut Ui) {
        self.drain_host_events();
        self.drain_run_events();

        if ui.ctx().input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::F)) {
            self.focus_search = true;
        }

        let console_height = if self.console.open {
            CONSOLE_OPEN_HEIGHT
        } else {
            CONSOLE_BAR_HEIGHT
        };

        Panel::top("adbp_header")
            .exact_size(70.0)
            .show_separator_line(false)
            .frame(Frame::new().fill(HEADER).inner_margin(Margin::symmetric(16, 0)))
            .show(ui, |ui| self.header_bar(ui));

        Panel::left("adbp_sidebar")
            .exact_size(224.0)
            .resizable(false)
            .show_separator_line(false)
            .frame(Frame::new().fill(SIDEBAR).inner_margin(Margin::symmetric(12, 12)))
            .show(ui, |ui| self.sidebar(ui));

        Panel::bottom("adbp_console")
            .exact_size(console_height)
            .resizable(false)
            .show_separator_line(true)
            .frame(Frame::new().fill(CONSOLE_BG))
            .show(ui, |ui| self.console_panel(ui));

        CentralPanel::default()
            .frame(Frame::new().fill(BG).inner_margin(Margin::symmetric(22, 15)))
            .show(ui, |ui| self.main_panel(ui));

        self.show_settings_window(&self.ctx.clone());
        self.show_confirm_window(&self.ctx.clone());

        if self.console.running
            || self.adb_checking
            || self.devices_checking
            || matches!(self.download, DownloadState::Working)
        {
            ui.ctx().request_repaint_after(Duration::from_millis(90));
        }
        if let Some((_, when)) = &self.copied_flash {
            if when.elapsed() < Duration::from_millis(1600) {
                ui.ctx().request_repaint_after(Duration::from_millis(250));
            }
        }
        self.save_if_needed();
    }

    // -----------------------------------------------------------------------
    // Header & sidebar
    // -----------------------------------------------------------------------

    fn header_bar(&mut self, ui: &mut Ui) {
        ui.allocate_ui_with_layout(
            vec2(ui.available_width(), 70.0),
            Layout::left_to_right(Align::Center),
            |ui| {
                ui.allocate_ui_with_layout(
                    vec2(214.0, 70.0),
                    Layout::left_to_right(Align::Center),
                    |ui| brand(ui),
                );

                // Device selector
                let options: Vec<(String, String)> = self
                    .devices
                    .iter()
                    .map(|d| (d.serial.clone(), d.picker_label()))
                    .collect();
                let choice = self.persisted.device.clone();
                let selected_label = if choice == AUTO_DEVICE {
                    if let Some(first) = self.devices.first() {
                        format!("Auto — {}", first.model())
                    } else {
                        "Auto (no device)".to_owned()
                    }
                } else if let Some((_, label)) = options.iter().find(|(s, _)| *s == choice) {
                    label.clone()
                } else if self.devices.is_empty() {
                    "No device connected".to_owned()
                } else {
                    "Select a device".to_owned()
                };
                let has_device = !self.devices.is_empty();
                let mut new_choice = choice.clone();
                Frame::new()
                    .fill(INPUT_BG)
                    .stroke(Stroke::new(1.0, BORDER))
                    .corner_radius(CornerRadius::same(9))
                    .inner_margin(Margin::symmetric(10, 4))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 7.0;
                            theme::paint_icon(
                                ui,
                                theme::IconKind::Device,
                                16.0,
                                if has_device { ACCENT } else { MUTED },
                            );
                            egui::ComboBox::from_id_salt("top_device_picker")
                                .width(270.0)
                                .selected_text(
                                    RichText::new(selected_label)
                                        .font(font_semibold(12.3))
                                        .color(if has_device { TEXT } else { MUTED }),
                                )
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(
                                        &mut new_choice,
                                        AUTO_DEVICE.to_owned(),
                                        "Automatic (let ADB choose)",
                                    );
                                    for (serial, label) in &options {
                                        ui.selectable_value(&mut new_choice, serial.clone(), label);
                                    }
                                });
                        });
                    });
                if new_choice != choice {
                    self.persisted.device = new_choice;
                    self.mark_dirty();
                }
                ui.add_space(6.0);
                if !self.devices_checking {
                    if icon_button(ui, theme::IconKind::Refresh, "Refresh connected devices").clicked() {
                        self.refresh_devices();
                    }
                } else {
                    ui.add(egui::Spinner::new().size(16.0).color(SKY));
                }

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if text_button(ui, "ADB setup", Btn::Secondary).clicked() {
                        self.open_settings();
                    }
                    ui.add_space(4.0);
                    let (dot_color, label, tip) = if self.adb_path.trim().is_empty() {
                        (AMBER, "ADB not set".to_owned(), "Choose adb.exe or download Platform Tools".to_owned())
                    } else if self.adb_checking {
                        (SKY, "Checking ADB…".to_owned(), self.adb_path.clone())
                    } else if let Some(version) = &self.adb_version {
                        (ACCENT, format!("ADB {}", self.short_adb_version()), format!("{version}\n{}", self.adb_path))
                    } else {
                        (RED, "ADB error".to_owned(), self.adb_error.clone().unwrap_or_default())
                    };
                    let status = Frame::new()
                        .fill(Color32::from_rgb(10, 17, 30))
                        .stroke(Stroke::new(1.0, BORDER_SOFT))
                        .corner_radius(CornerRadius::same(9))
                        .inner_margin(Margin::symmetric(10, 7))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 6.0;
                                theme::dot(ui, dot_color, 7.0);
                                ui.add(Label::new(
                                    RichText::new(label).font(font_semibold(12.0)).color(TEXT_SOFT),
                                ));
                            });
                        })
                        .response
                        .interact(Sense::click())
                        .on_hover_text(tip)
                        .on_hover_cursor(CursorIcon::PointingHand);
                    if status.clicked() {
                        self.open_settings();
                    }
                });
            },
        );
    }

    fn sidebar(&mut self, ui: &mut Ui) {
        let footer_h = 128.0;
        let scroll_h = (ui.available_height() - footer_h).max(140.0);
        let mut new_view: Option<String> = None;

        ScrollArea::vertical()
            .id_salt("sidebar_nav")
            .max_height(scroll_h)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 3.0;
                if nav_item(ui, theme::IconKind::Home, "Start", None, self.view == "start").clicked() {
                    new_view = Some("start".to_owned());
                }
                let fav_count = self.persisted.favorites.len();
                if nav_item(
                    ui,
                    theme::IconKind::Star,
                    "Favorites",
                    Some(fav_count),
                    self.view == "favorites",
                )
                .clicked()
                {
                    new_view = Some("favorites".to_owned());
                }
                ui.add_space(9.0);
                ui.add(Label::new(
                    RichText::new("COMMAND TABS")
                        .font(font_semibold(9.8))
                        .color(DIM),
                ));
                ui.add_space(3.0);
                for tab in catalog::TABS {
                    let active = self.view == tab.id;
                    if nav_item(
                        ui,
                        tab.icon,
                        tab.title,
                        Some(catalog::count_for_tab(tab.id)),
                        active,
                    )
                    .clicked()
                    {
                        new_view = Some(tab.id.to_owned());
                    }
                }
            });

        if let Some(view) = new_view {
            self.search.clear();
            self.set_view(view);
        }

        ui.add_space(6.0);
        let mut open_setup = false;
        let (dot_color, title, detail) = if self.adb_path.trim().is_empty() {
            (AMBER, "ADB not set", "No adb executable selected.".to_owned())
        } else if self.adb_checking {
            (SKY, "Checking ADB…", self.adb_path.clone())
        } else if let Some(version) = &self.adb_version {
            (
                ACCENT,
                "ADB ready",
                format!("v{}\n{}", version, self.adb_path),
            )
        } else {
            (
                RED,
                "ADB error",
                self.adb_error
                    .clone()
                    .unwrap_or_else(|| "ADB did not respond.".to_owned()),
            )
        };
        Frame::new()
            .fill(Color32::from_rgb(14, 23, 39))
            .stroke(Stroke::new(1.0, BORDER_SOFT))
            .corner_radius(CornerRadius::same(10))
            .inner_margin(Margin::same(10))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    theme::dot(ui, dot_color, 7.0);
                    ui.add(Label::new(
                        RichText::new(title).font(font_semibold(11.5)).color(TEXT),
                    ));
                });
                ui.add_space(2.0);
                ui.add(
                    Label::new(RichText::new(truncate_chars(&detail, 92)).size(10.0).color(MUTED))
                        .wrap(),
                );
                if !self.adb_ready() && !self.adb_checking {
                    ui.add_space(5.0);
                    if text_button(ui, "Set up ADB", Btn::Secondary).clicked() {
                        open_setup = true;
                    }
                }
            });
        if open_setup {
            self.open_settings();
        }
        ui.add_space(5.0);
        ui.add(Label::new(
            RichText::new(format!(
                "{} commands · {} tabs",
                catalog::all().len(),
                catalog::TABS.len()
            ))
            .size(10.0)
            .color(DIM),
        ));
    }

    // -----------------------------------------------------------------------
    // Main panel & page headers
    // -----------------------------------------------------------------------

    fn main_panel(&mut self, ui: &mut Ui) {
        let query = self.search.trim().to_owned();
        if !query.is_empty() {
            let results: Vec<&'static CommandSpec> = catalog::all()
                .iter()
                .copied()
                .filter(|spec| catalog::matches_query(spec, &query))
                .collect();
            let n = results.len();
            self.page_header(
                ui,
                "Search results".to_owned(),
                format!(
                    "{n} command{} for \"{query}\" across all tabs.",
                    if n == 1 { "" } else { "s" }
                ),
                Some(format!("{n} found")),
            );
            ui.add_space(10.0);
            ScrollArea::vertical()
                .id_salt("search_results_scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    if results.is_empty() {
                        self.empty_search(ui);
                    } else {
                        self.command_grid(ui, &results, true);
                    }
                });
            return;
        }

        match self.view.as_str() {
            "start" => {
                self.page_header(
                    ui,
                    "Start".to_owned(),
                    "Connect a device, run a quick action, or open a command tab.".to_owned(),
                    None,
                );
                ui.add_space(10.0);
                ScrollArea::vertical()
                    .id_salt("start_scroll")
                    .auto_shrink([false, false])
                    .show(ui, |ui| self.start_page(ui));
            }
            "favorites" => {
                let specs: Vec<&'static CommandSpec> = catalog::all()
                    .iter()
                    .copied()
                    .filter(|spec| self.is_favorite(spec.id))
                    .collect();
                self.page_header(
                    ui,
                    "Favorites".to_owned(),
                    "Commands you pinned for quick access.".to_owned(),
                    Some(format!("{} pinned", specs.len())),
                );
                ui.add_space(10.0);
                ScrollArea::vertical()
                    .id_salt("favorites_scroll")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        if specs.is_empty() {
                            self.empty_favorites(ui);
                        } else {
                            self.command_grid(ui, &specs, true);
                        }
                    });
            }
            id => {
                let Some(tab) = catalog::tab(id).copied() else {
                    self.set_view("start".to_owned());
                    return;
                };
                let specs = catalog::for_tab(id);
                self.page_header(
                    ui,
                    tab.title.to_owned(),
                    tab.subtitle.to_owned(),
                    Some(format!(
                        "{} command{}",
                        specs.len(),
                        if specs.len() == 1 { "" } else { "s" }
                    )),
                );
                ui.add_space(10.0);
                ScrollArea::vertical()
                    .id_salt(("tab_scroll", tab.id))
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        self.command_grid(ui, &specs, false);
                    });
            }
        }
    }

    fn page_header(
        &mut self,
        ui: &mut Ui,
        title: String,
        subtitle: String,
        badge: Option<String>,
    ) {
        let search_id = Id::unique("adbp_global_search");
        let mut clear_clicked = false;
        let total_w = ui.available_width();
        ui.horizontal(|ui| {
            ui.allocate_ui_with_layout(
                vec2((total_w - 350.0).max(260.0), 60.0),
                Layout::top_down(Align::LEFT),
                |ui| {
                    ui.spacing_mut().item_spacing.y = 3.0;
                    ui.horizontal(|ui| {
                        ui.add(Label::new(
                            RichText::new(title).font(font_semibold(24.0)).color(TEXT),
                        ));
                        if let Some(badge) = &badge {
                            theme::pill(ui, badge, TEXT_SOFT, Color32::from_rgb(21, 33, 54));
                        }
                    });
                    ui.add(
                        Label::new(RichText::new(subtitle).size(12.3).color(MUTED)).wrap(),
                    );
                },
            );
            ui.with_layout(Layout::right_to_left(Align::TOP), |ui| {
                let search = Frame::new()
                    .fill(INPUT_BG)
                    .stroke(Stroke::new(1.0, BORDER))
                    .corner_radius(CornerRadius::same(10))
                    .inner_margin(Margin::symmetric(10, 6))
                    .show(ui, |ui| {
                        ui.set_width(330.0);
                        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            theme::paint_icon(ui, theme::IconKind::Search, 15.0, MUTED);
                            let resp = ui.add(
                                TextEdit::singleline(&mut self.search)
                                    .id(search_id)
                                    .frame(Frame::NONE)
                                    .hint_text(RichText::new("Search commands and flags…").color(DIM))
                                    .font(font_ui(12.5))
                                    .text_color(TEXT)
                                    .desired_width(210.0)
                                    .margin(Margin::ZERO),
                            );
                            if self.search.is_empty() {
                                ui.add(Label::new(
                                    RichText::new("Ctrl F").font(font_semibold(9.3)).color(DIM),
                                ));
                            } else if text_button(ui, "Clear", Btn::Ghost).clicked() {
                                clear_clicked = true;
                            }
                            resp
                        })
                        .inner
                    });
                if self.focus_search {
                    search.inner.request_focus();
                    self.focus_search = false;
                }
                if search.inner.has_focus()
                    && ui.input(|i| i.key_pressed(Key::Escape))
                {
                    clear_clicked = true;
                }
            });
        });
        if clear_clicked {
            self.search.clear();
        }
    }

    fn empty_search(&mut self, ui: &mut Ui) {
        let mut clear = false;
        Frame::new()
            .fill(CARD)
            .stroke(Stroke::new(1.0, BORDER_SOFT))
            .corner_radius(CornerRadius::same(14))
            .inner_margin(Margin::same(28))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.vertical_centered(|ui| {
                    theme::paint_icon(ui, theme::IconKind::Search, 34.0, MUTED);
                    ui.add_space(6.0);
                    ui.add(Label::new(
                        RichText::new("No commands match your search").font(font_semibold(16.0)).color(TEXT),
                    ));
                    ui.add(Label::new(
                        RichText::new("Try a package name, a command such as \"grant\" or \"logcat\", or a flag like \"-r\".")
                            .size(12.3)
                            .color(MUTED),
                    ));
                    ui.add_space(8.0);
                    if text_button(ui, "Clear search", Btn::Secondary).clicked() {
                        clear = true;
                    }
                });
            });
        if clear {
            self.search.clear();
        }
    }

    fn empty_favorites(&mut self, ui: &mut Ui) {
        let mut browse = false;
        Frame::new()
            .fill(CARD)
            .stroke(Stroke::new(1.0, BORDER_SOFT))
            .corner_radius(CornerRadius::same(14))
            .inner_margin(Margin::same(30))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.vertical_centered(|ui| {
                    theme::paint_icon(ui, theme::IconKind::Star, 34.0, AMBER);
                    ui.add_space(6.0);
                    ui.add(Label::new(
                        RichText::new("No favorites yet").font(font_semibold(16.0)).color(TEXT),
                    ));
                    ui.add(Label::new(
                        RichText::new("Tap the star on any command card to pin it here for quick access.")
                            .size(12.3)
                            .color(MUTED),
                    ));
                    ui.add_space(8.0);
                    if text_button(ui, "Browse commands", Btn::Primary).clicked() {
                        browse = true;
                    }
                });
            });
        if browse {
            self.set_view("devices".to_owned());
        }
    }

    // -----------------------------------------------------------------------
    // Start page
    // -----------------------------------------------------------------------

    fn start_page(&mut self, ui: &mut Ui) {
        let mut goto_view: Option<String> = None;
        let mut run_key: Option<&'static str> = None;
        let mut do_refresh = false;
        let mut do_browse = false;
        let mut do_download = false;
        let mut do_settings = false;
        let mut select_device: Option<String> = None;

        let adb_ready = self.adb_ready();
        let adb_checking = self.adb_checking;
        let adb_error = self.adb_error.clone();
        let devices = self.devices.clone();
        let devices_checking = self.devices_checking;
        let device_error = self.device_error.clone();
        let device_choice = self.persisted.device.clone();
        let download_working = matches!(self.download, DownloadState::Working);
        let adb_short = self.short_adb_version();
        let adb_path = self.adb_path.clone();
        let command_count = catalog::all().len();
        let tab_count = catalog::TABS.len();

        ScrollArea::vertical()
            .id_salt("start_page_inner")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                hero(ui, devices.len(), command_count, tab_count, &adb_short);
                ui.add_space(12.0);

                if !adb_ready && !adb_checking {
                    match setup_banner(ui, &adb_path, adb_error.as_deref(), download_working) {
                        SetupAction::Download => do_download = true,
                        SetupAction::Browse => do_browse = true,
                        SetupAction::Settings => do_settings = true,
                        SetupAction::None => {}
                    }
                    ui.add_space(12.0);
                }

                // Quick actions
                Frame::new()
                    .fill(CARD)
                    .stroke(Stroke::new(1.0, BORDER_SOFT))
                    .corner_radius(CornerRadius::same(14))
                    .inner_margin(Margin::same(16))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        section_heading(
                            ui,
                            "Quick actions",
                            Some("One-click key events for the selected device."),
                        );
                        ui.add_space(6.0);
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = vec2(7.0, 7.0);
                            for (label, keycode) in [
                                ("Home", "KEYCODE_HOME"),
                                ("Back", "KEYCODE_BACK"),
                                ("Recent apps", "KEYCODE_APP_SWITCH"),
                                ("Wake", "KEYCODE_WAKEUP"),
                                ("Volume up", "KEYCODE_VOLUME_UP"),
                                ("Volume down", "KEYCODE_VOLUME_DOWN"),
                            ] {
                                if text_button(ui, label, Btn::Secondary).clicked() {
                                    run_key = Some(keycode);
                                }
                            }
                            if text_button(ui, "Refresh devices", Btn::Ghost).clicked() {
                                do_refresh = true;
                            }
                        });
                    });
                ui.add_space(12.0);

                // Connected devices
                Frame::new()
                    .fill(CARD)
                    .stroke(Stroke::new(1.0, BORDER_SOFT))
                    .corner_radius(CornerRadius::same(14))
                    .inner_margin(Margin::same(16))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            section_heading(
                                ui,
                                "Connected devices",
                                Some("Pick the target that commands and quick actions use."),
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if devices_checking {
                                    ui.add(egui::Spinner::new().size(15.0).color(SKY));
                                } else if text_button(ui, "Refresh", Btn::Secondary).clicked() {
                                    do_refresh = true;
                                }
                            });
                        });
                        ui.add_space(8.0);

                        if devices.is_empty() && devices_checking {
                            ui.horizontal(|ui| {
                                ui.add(egui::Spinner::new().size(15.0).color(SKY));
                                ui.add(Label::new(
                                    RichText::new("Looking for connected devices…").size(12.3).color(MUTED),
                                ));
                            });
                        } else if devices.is_empty() {
                            ui.add(
                                Label::new(
                                    RichText::new(if adb_ready {
                                        "No devices found. Connect a phone with USB debugging on, or pair over Wi-Fi."
                                    } else {
                                        "Connect a device after ADB is ready."
                                    })
                                    .size(12.3)
                                    .color(TEXT_SOFT),
                                )
                                .wrap(),
                            );
                            if let Some(err) = &device_error {
                                ui.add_space(3.0);
                                ui.add(
                                    Label::new(RichText::new(truncate_chars(err, 240)).size(11.2).color(RED))
                                        .wrap(),
                                );
                            }
                            ui.add_space(8.0);
                            ui.horizontal(|ui| {
                                if text_button(ui, "Wireless setup", Btn::Secondary).clicked() {
                                    goto_view = Some("network".to_owned());
                                }
                                if text_button(ui, "Refresh", Btn::Secondary).clicked() {
                                    do_refresh = true;
                                }
                            });
                        } else {
                            for (idx, d) in devices.iter().enumerate() {
                                let selected = if device_choice == AUTO_DEVICE {
                                    false
                                } else if device_choice.is_empty() {
                                    idx == 0
                                } else {
                                    device_choice == d.serial
                                };
                                let row = Frame::new()
                                    .fill(if selected {
                                        Color32::from_rgb(17, 39, 37)
                                    } else {
                                        Color32::from_rgb(10, 17, 30)
                                    })
                                    .stroke(Stroke::new(
                                        1.0,
                                        if selected { Color32::from_rgb(38, 104, 80) } else { BORDER_SOFT },
                                    ))
                                    .corner_radius(CornerRadius::same(10))
                                    .inner_margin(Margin::symmetric(12, 9))
                                    .show(ui, |ui| {
                                        ui.horizontal(|ui| {
                                            theme::dot(
                                                ui,
                                                if d.state == "device" { ACCENT } else { AMBER },
                                                8.0,
                                            );
                                            ui.vertical(|ui| {
                                                ui.spacing_mut().item_spacing.y = 1.0;
                                                ui.add(Label::new(
                                                    RichText::new(d.model())
                                                        .font(font_semibold(13.0))
                                                        .color(TEXT),
                                                ));
                                                ui.add(Label::new(
                                                    RichText::new(&d.serial).font(font_mono(10.5)).color(MUTED),
                                                ));
                                            });
                                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                                let (fg, bg) = if d.state == "device" {
                                                    (ACCENT, Color32::from_rgb(20, 58, 43))
                                                } else {
                                                    (AMBER, AMBER_DIM)
                                                };
                                                theme::pill(ui, &d.state.to_uppercase(), fg, bg);
                                                if selected {
                                                    theme::pill(ui, "ACTIVE", TEXT_SOFT, Color32::from_rgb(21, 33, 54));
                                                }
                                            });
                                        });
                                    })
                                    .response
                                    .interact(Sense::click())
                                    .on_hover_text(format!("{} · {}\n{}", d.serial, d.state, d.details))
                                    .on_hover_cursor(CursorIcon::PointingHand);
                                if row.clicked() {
                                    select_device = Some(d.serial.clone());
                                }
                                if idx + 1 < devices.len() {
                                    ui.add_space(5.0);
                                }
                            }
                            if let Some(err) = &device_error {
                                ui.add_space(5.0);
                                ui.add(
                                    Label::new(RichText::new(truncate_chars(err, 240)).size(11.0).color(RED))
                                        .wrap(),
                                );
                            }
                        }
                    });
                ui.add_space(12.0);

                // Library tiles
                section_heading(
                    ui,
                    "Browse the library",
                    Some("Fourteen tabs group every command by what it does."),
                );
                ui.add_space(8.0);
                let mut index = 0;
                while index < catalog::TABS.len() {
                    ui.columns(3, |cols| {
                        for col in 0..3 {
                            if let Some(tab) = catalog::TABS.get(index + col) {
                                if category_tile(&mut cols[col], tab).clicked() {
                                    goto_view = Some(tab.id.to_owned());
                                }
                            }
                        }
                    });
                    index += 3;
                    if index < catalog::TABS.len() {
                        ui.add_space(9.0);
                    }
                }
                ui.add_space(4.0);
            });

        if let Some(serial) = select_device {
            self.persisted.device = serial;
            self.mark_dirty();
        }
        if do_refresh {
            self.refresh_devices();
        }
        if do_browse {
            let start_dir = Path::new(&self.adb_path).parent().map(|p| p.to_path_buf());
            if let Some(path) = pick_adb_file(start_dir) {
                self.apply_adb_path(path.to_string_lossy().into_owned());
            }
        }
        if do_download {
            self.start_download();
        }
        if do_settings {
            self.open_settings();
        }
        if let Some(view) = goto_view {
            self.set_view(view);
        }
        if let Some(code) = run_key {
            self.run_quick_key(code);
        }
    }

    // -----------------------------------------------------------------------
    // Command grid & cards
    // -----------------------------------------------------------------------

    fn command_grid(&mut self, ui: &mut Ui, specs: &[&'static CommandSpec], show_tab_chip: bool) {
        if specs.is_empty() {
            return;
        }
        let col_w = ((ui.available_width() - 18.0) / 2.0).max(220.0);
        let mut left: Vec<&'static CommandSpec> = Vec::new();
        let mut right: Vec<&'static CommandSpec> = Vec::new();
        let mut left_h = 0.0_f32;
        let mut right_h = 0.0_f32;
        for spec in specs {
            let h = estimate_card_height(spec, col_w);
            if left_h <= right_h {
                left.push(*spec);
                left_h += h;
            } else {
                right.push(*spec);
                right_h += h;
            }
        }
        ui.columns(2, |cols| {
            cols[0].spacing_mut().item_spacing.y = 14.0;
            cols[1].spacing_mut().item_spacing.y = 14.0;
            for spec in left {
                self.command_card(&mut cols[0], spec, show_tab_chip);
            }
            for spec in right {
                self.command_card(&mut cols[1], spec, show_tab_chip);
            }
        });
    }

    fn command_card(&mut self, ui: &mut Ui, spec: &'static CommandSpec, show_tab_chip: bool) {
        let fav = self.is_favorite(spec.id);
        let copied = self
            .copied_flash
            .as_ref()
            .is_some_and(|(id, t)| id == spec.id && t.elapsed() < Duration::from_millis(1500));
        let mut run_built: Option<Built> = None;
        let mut copy_clicked = false;
        let mut fav_clicked = false;
        let mut preview_for_copy = String::new();

        theme::card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());

            // Title + favorite star
            ui.horizontal(|ui| {
                ui.add(
                    Label::new(
                        RichText::new(spec.title)
                            .font(font_semibold(15.0))
                            .color(TEXT),
                    )
                    .wrap(),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let star = ui
                        .add(
                            egui::Button::new(
                                RichText::new(if fav { "★" } else { "☆" })
                                    .size(18.0)
                                    .color(if fav { AMBER } else { DIM }),
                            )
                            .frame(false),
                        )
                        .on_hover_text(if fav {
                            "Remove from favorites"
                        } else {
                            "Add to favorites"
                        })
                        .on_hover_cursor(CursorIcon::PointingHand);
                    if star.clicked() {
                        fav_clicked = true;
                    }
                });
            });

            // Chips row
            let has_chips = show_tab_chip
                || spec.long_running
                || spec.risk != Risk::Safe;
            if has_chips {
                ui.add_space(2.0);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(6.0, 4.0);
                    if show_tab_chip {
                        if let Some(tab) = catalog::tab(spec.tab) {
                            theme::pill(ui, &tab.title.to_uppercase(), TEXT_SOFT, Color32::from_rgb(23, 36, 58));
                        }
                    }
                    match spec.risk {
                        Risk::Destructive => {
                            theme::pill(ui, "CONFIRM", Color32::from_rgb(255, 170, 170), RED_DIM);
                        }
                        Risk::Caution => {
                            theme::pill(ui, "CHANGES DEVICE", AMBER, AMBER_DIM);
                        }
                        Risk::Safe => {}
                    }
                    if spec.long_running {
                        theme::pill(ui, "LIVE / WAITS", Color32::from_rgb(160, 210, 255), SKY_DIM);
                    }
                });
                ui.add_space(3.0);
            } else {
                ui.add_space(3.0);
            }

            ui.add(
                Label::new(RichText::new(spec.summary).size(12.4).color(TEXT_SOFT)).wrap(),
            );
            ui.add_space(2.0);
            ui.add(
                Label::new(
                    RichText::new(spec.syntax)
                        .font(font_mono(10.8))
                        .color(DIM),
                )
                .wrap(),
            );

            if !spec.notes.is_empty() {
                ui.add_space(7.0);
                Frame::new()
                    .fill(Color32::from_rgb(10, 18, 31))
                    .stroke(Stroke::new(1.0, BORDER_SOFT))
                    .corner_radius(CornerRadius::same(8))
                    .inner_margin(Margin::symmetric(10, 7))
                    .show(ui, |ui| {
                        ui.add(
                            Label::new(
                                RichText::new(spec.notes)
                                    .size(11.2)
                                    .color(Color32::from_rgb(166, 184, 211)),
                            )
                            .wrap(),
                        );
                    });
            }

            if !spec.fields.is_empty() {
                ui.add_space(8.0);
                self.render_fields(ui, spec);
            }
            if !spec.flags.is_empty() {
                ui.add_space(7.0);
                self.render_flags(ui, spec);
            }

            ui.add_space(8.0);
            ui.separator();
            ui.add_space(6.0);

            let built = self.build_for(spec);
            preview_for_copy = built.preview.clone();
            let show_missing = self.invalid_cmd.as_deref() == Some(spec.id) && !built.missing.is_empty();
            let missing_text = if built.missing.is_empty() {
                String::new()
            } else if show_missing {
                format!("Fill in: {}", built.missing.join(", "))
            } else {
                format!("Needs: {}", built.missing.join(", "))
            };
            let missing_color = if show_missing { RED } else { DIM };

            Frame::new()
                .fill(BG_DEEP)
                .stroke(Stroke::new(1.0, BORDER_SOFT))
                .corner_radius(CornerRadius::same(9))
                .inner_margin(Margin::symmetric(10, 8))
                .show(ui, |ui| {
                    ui.add(
                        Label::new(
                            RichText::new(&built.preview)
                                .font(font_mono(10.7))
                                .color(if show_missing {
                                    Color32::from_rgb(246, 190, 140)
                                } else {
                                    Color32::from_rgb(157, 186, 212)
                                }),
                        )
                        .wrap(),
                    );
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let run_style = if spec.risk == Risk::Destructive {
                                Btn::Danger
                            } else {
                                Btn::Primary
                            };
                            let run_label = if spec.long_running { "Start" } else { "Run" };
                            if text_button(ui, run_label, run_style)
                                .on_hover_text(if spec.risk == Risk::Destructive {
                                    "This command asks for confirmation first"
                                } else {
                                    "Run this command"
                                })
                                .clicked()
                            {
                                run_built = Some(built.clone());
                            }
                            if text_button(ui, if copied { "Copied" } else { "Copy" }, Btn::Ghost)
                                .on_hover_text("Copy this command")
                                .clicked()
                            {
                                copy_clicked = true;
                            }
                            if !missing_text.is_empty() {
                                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                                    ui.add(
                                        Label::new(
                                            RichText::new(&missing_text)
                                                .size(10.7)
                                                .color(missing_color),
                                        )
                                        .truncate(),
                                    )
                                    .on_hover_text(missing_text.clone());
                                });
                            }
                        });
                    });
                });
        });

        if fav_clicked {
            self.toggle_favorite(spec.id);
        }
        if copy_clicked {
            self.copied_flash = Some((spec.id.to_owned(), Instant::now()));
            ui.ctx().copy_text(preview_for_copy);
            ui.ctx().request_repaint_after(Duration::from_millis(1600));
        }
        if let Some(built) = run_built {
            self.request_run(spec, built);
        }
    }

    fn render_fields(&mut self, ui: &mut Ui, spec: &'static CommandSpec) {
        let mut index = 0;
        while index < spec.fields.len() {
            if index + 1 < spec.fields.len() {
                let first = &spec.fields[index];
                let second = &spec.fields[index + 1];
                ui.columns(2, |cols| {
                    self.render_field(&mut cols[0], spec, first);
                    self.render_field(&mut cols[1], spec, second);
                });
            } else {
                self.render_field(ui, spec, &spec.fields[index]);
            }
            index += 2;
        }
    }

    fn field_edit(&mut self, ui: &mut Ui, spec: &CommandSpec, field: &FieldSpec, value: &mut String, width: f32) {
        let font = if field.raw || field.kind == FieldKind::RawArgs {
            font_mono(11.8)
        } else {
            font_ui(12.5)
        };
        ui.add(
            TextEdit::singleline(value)
                .id(ui.make_persistent_id(("field", spec.id, field.id)))
                .hint_text(RichText::new(field.placeholder).color(DIM))
                .font(font)
                .text_color(TEXT)
                .desired_width(width)
                .margin(Margin::symmetric(8, 6)),
        );
    }

    fn render_field(&mut self, ui: &mut Ui, spec: &'static CommandSpec, field: &'static FieldSpec) {
        ui.spacing_mut().item_spacing.y = 3.0;
        ui.add(Label::new(
            RichText::new(field.label)
                .font(font_semibold(10.5))
                .color(MUTED),
        ));
        let mut value = self.field_value(spec, field);
        let before = value.clone();

        match field.kind {
            FieldKind::Text | FieldKind::RawArgs => {
                self.field_edit(ui, spec, field, &mut value, f32::INFINITY);
            }
            FieldKind::Select => {
                egui::ComboBox::from_id_salt(("select", spec.id, field.id))
                    .width(ui.available_width())
                    .selected_text(
                        RichText::new(field.choice_label(&value))
                            .font(font_ui(12.3))
                            .color(TEXT),
                    )
                    .show_ui(ui, |ui| {
                        for (choice_value, choice_label) in field.choices {
                            if ui
                                .selectable_label(value == *choice_value, *choice_label)
                                .clicked()
                            {
                                value = (*choice_value).to_owned();
                            }
                        }
                    });
            }
            FieldKind::File | FieldKind::Files | FieldKind::SaveFile => {
                let btn_label = match field.kind {
                    FieldKind::File | FieldKind::Files => "Browse",
                    FieldKind::SaveFile => "Save as",
                    _ => "Browse",
                };
                let btn_w = match field.kind {
                    FieldKind::SaveFile => 66.0,
                    _ => 62.0,
                };
                let edit_w = (ui.available_width() - btn_w - 6.0).max(64.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    self.field_edit(ui, spec, field, &mut value, edit_w);
                    if text_button(ui, btn_label, Btn::Secondary).clicked() {
                        if let Some(picked) = pick_for_field(spec, field, &value) {
                            value = picked;
                        }
                    }
                });
            }
            FieldKind::Path => {
                let edit_w = (ui.available_width() - 116.0).max(64.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 5.0;
                    self.field_edit(ui, spec, field, &mut value, edit_w);
                    if text_button(ui, "File", Btn::Secondary).clicked() {
                        if let Some(path) = rfd::FileDialog::new().set_title(field.label).pick_file() {
                            value = path.to_string_lossy().into_owned();
                        }
                    }
                    if text_button(ui, "Folder", Btn::Secondary).clicked() {
                        if let Some(path) = rfd::FileDialog::new().set_title(field.label).pick_folder() {
                            value = path.to_string_lossy().into_owned();
                        }
                    }
                });
            }
        }

        if value != before {
            self.set_field_value(spec, field, value);
        }
        if !field.hint.is_empty() {
            ui.add_space(1.0);
            ui.add(
                Label::new(RichText::new(field.hint).size(10.0).color(DIM)).wrap(),
            );
        }
    }

    fn render_flags(&mut self, ui: &mut Ui, spec: &'static CommandSpec) {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(4.0, 5.0);
            for flag in spec.flags {
                let mut on = self.flag_value(spec, flag);
                let flag_color = if on { TEXT } else { MUTED };
                let resp = ui.checkbox(
                    &mut on,
                    RichText::new(flag.label).size(11.3).color(flag_color),
                );
                if resp.changed() {
                    self.set_flag_value(spec, flag, on);
                }
            }
        });
    }

    // -----------------------------------------------------------------------
    // Console panel
    // -----------------------------------------------------------------------

    fn console_panel(&mut self, ui: &mut Ui) {
        let mut toggle_open = false;
        let mut stop_clicked = false;
        let mut copy_clicked = false;
        let mut clear_clicked = false;
        let mut tab_clicked: Option<ConsoleTab> = None;

        // Top bar
        Frame::new()
            .fill(Color32::from_rgb(8, 13, 23))
            .inner_margin(Margin::symmetric(12, 0))
            .show(ui, |ui| {
                ui.allocate_ui_with_layout(
                    vec2(ui.available_width(), CONSOLE_BAR_HEIGHT),
                    Layout::left_to_right(Align::Center),
                    |ui| {
                        if icon_button(
                            ui,
                            if self.console.open {
                                theme::IconKind::ChevronDown
                            } else {
                                theme::IconKind::ChevronRight
                            },
                            if self.console.open { "Collapse console" } else { "Expand console" },
                        )
                        .clicked()
                        {
                            toggle_open = true;
                        }
                        ui.add_space(2.0);
                        if seg_tab(ui, "Output", self.console.tab == ConsoleTab::Output).clicked() {
                            tab_clicked = Some(ConsoleTab::Output);
                        }
                        if seg_tab(ui, "History", self.console.tab == ConsoleTab::History).clicked() {
                            tab_clicked = Some(ConsoleTab::History);
                        }
                        ui.add_space(6.0);
                        match self.console.status {
                            RunStatus::Running => {
                                theme::pill(ui, "RUNNING", Color32::from_rgb(168, 216, 255), SKY_DIM);
                            }
                            RunStatus::Success => {
                                theme::pill(ui, "DONE", ACCENT, Color32::from_rgb(20, 58, 43));
                            }
                            RunStatus::Failed => {
                                theme::pill(ui, "FAILED", Color32::from_rgb(255, 170, 170), RED_DIM);
                            }
                            RunStatus::Cancelled => {
                                theme::pill(ui, "STOPPED", AMBER, AMBER_DIM);
                            }
                            RunStatus::Idle => {}
                        }
                        if self.console.status != RunStatus::Idle {
                            let elapsed = if self.console.running {
                                self.console.started.map(|t| t.elapsed()).unwrap_or_default()
                            } else {
                                self.console.elapsed.unwrap_or_default()
                            };
                            ui.add(Label::new(
                                RichText::new(format_duration(elapsed))
                                    .font(font_mono(10.5))
                                    .color(MUTED),
                            ));
                            if !self.console.running {
                                if let Some(code) = self.console.exit_code {
                                    ui.add(Label::new(
                                        RichText::new(format!("exit {code}"))
                                            .font(font_mono(10.0))
                                            .color(if code == 0 { MUTED } else { Color32::from_rgb(240, 142, 142) }),
                                    ));
                                }
                            }
                        }

                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if text_button(ui, "Clear", Btn::Ghost)
                                .on_hover_text(if self.console.running {
                                    "Stop the running command before clearing"
                                } else {
                                    "Clear console output"
                                })
                                .clicked()
                            {
                                clear_clicked = true;
                            }
                            if text_button(ui, "Copy", Btn::Ghost)
                                .on_hover_text("Copy console output")
                                .clicked()
                            {
                                copy_clicked = true;
                            }
                            if self.console.running {
                                let label = if self.console.cancelling { "Stopping…" } else { "Stop" };
                                if text_button(ui, label, Btn::Danger)
                                    .on_hover_text("Stop the running command")
                                    .clicked()
                                {
                                    stop_clicked = true;
                                }
                            }
                            if self.console.open && self.console.tab == ConsoleTab::Output && !self.console.preview.is_empty() {
                                let preview = self.console.preview.clone();
                                let avail = ui.available_width();
                                if avail > 70.0 {
                                    ui.add_sized(
                                        [avail, 20.0],
                                        Label::new(
                                            RichText::new(&preview)
                                                .font(font_mono(10.6))
                                                .color(MUTED),
                                        )
                                        .truncate(),
                                    )
                                    .on_hover_text(preview);
                                }
                            }
                        });
                    },
                );
            });

        if toggle_open {
            self.console.open = !self.console.open;
            self.persisted.console_open = self.console.open;
            self.mark_dirty();
        }
        if let Some(tab) = tab_clicked {
            self.console.tab = tab;
            if !self.console.open {
                self.console.open = true;
                self.persisted.console_open = true;
                self.mark_dirty();
            }
        }
        if stop_clicked {
            self.stop_current();
        }
        if copy_clicked {
            let text = if self.console.tab == ConsoleTab::History || self.console.lines.is_empty() {
                self.console.preview.clone()
            } else {
                self.console
                    .lines
                    .iter()
                    .map(|l| l.text.as_str())
                    .collect::<Vec<_>>()
                    .join("\n")
            };
            if !text.is_empty() {
                ui.ctx().copy_text(text);
            }
        }
        if clear_clicked {
            self.clear_console();
        }

        if !self.console.open {
            return;
        }

        // Body
        Frame::new()
            .fill(CONSOLE_BG)
            .inner_margin(Margin::symmetric(14, 6))
            .show(ui, |ui| {
                let input_h = if self.console.running { 36.0 } else { 0.0 };
                let body_h = (ui.available_height() - input_h).max(24.0);
                match self.console.tab {
                    ConsoleTab::Output => self.console_output(ui, body_h),
                    ConsoleTab::History => self.console_history(ui, body_h),
                }
                if self.console.running {
                    self.console_input_row(ui);
                }
            });
    }

    fn console_output(&mut self, ui: &mut Ui, height: f32) {
        if self.console.lines.is_empty() {
            ui.allocate_ui_with_layout(
                vec2(ui.available_width(), height),
                Layout::top_down(Align::Center),
                |ui| {
                    ui.add_space((height * 0.22).max(8.0));
                    theme::paint_icon(ui, theme::IconKind::Terminal, 24.0, Color32::from_rgb(55, 77, 107));
                    ui.add_space(5.0);
                    ui.add(Label::new(
                        RichText::new("No output yet. Press Run on any command card.")
                            .size(12.2)
                            .color(MUTED),
                    ));
                    ui.add(Label::new(
                        RichText::new("Try a read-only command such as Devices & Server → ADB version, or press Ctrl+F to search.")
                            .size(11.0)
                            .color(DIM),
                    ));
                },
            );
            return;
        }
        let lines = &self.console.lines;
        ScrollArea::both()
            .id_salt("console_output_scroll")
            .max_height(height)
            .auto_shrink([false, false])
            .stick_to_bottom(true)
            .show_rows(ui, 18.0, lines.len(), |ui, range| {
                ui.spacing_mut().item_spacing.y = 2.0;
                for idx in range {
                    if let Some(line) = lines.get(idx) {
                        let color = match line.kind {
                            LineKind::Out => Color32::from_rgb(212, 225, 242),
                            LineKind::Err => Color32::from_rgb(255, 139, 139),
                            LineKind::Info => Color32::from_rgb(126, 183, 227),
                        };
                        let text = if line.text.is_empty() { " " } else { &line.text };
                        ui.add(
                            Label::new(RichText::new(text).font(font_mono(11.6)).color(color))
                                .wrap_mode(egui::TextWrapMode::Extend),
                        );
                    }
                }
            });
    }

    fn console_history(&mut self, ui: &mut Ui, height: f32) {
        if self.history.is_empty() {
            ui.allocate_ui_with_layout(
                vec2(ui.available_width(), height),
                Layout::top_down(Align::Center),
                |ui| {
                    ui.add_space((height * 0.22).max(8.0));
                    ui.add(Label::new(
                        RichText::new("No commands have run yet.")
                            .size(12.2)
                            .color(MUTED),
                    ));
                    ui.add(Label::new(
                        RichText::new("Finished commands appear here so you can inspect or run them again.")
                            .size(11.0)
                            .color(DIM),
                    ));
                },
            );
            return;
        }

        let entries: Vec<HistoryEntry> = self.history.iter().cloned().collect();
        let mut rerun: Option<HistoryEntry> = None;
        let mut copy_text: Option<String> = None;
        ScrollArea::vertical()
            .id_salt("console_history_scroll")
            .max_height(height)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 6.0;
                for (idx, entry) in entries.iter().enumerate() {
                    Frame::new()
                        .fill(Color32::from_rgb(11, 19, 32))
                        .stroke(Stroke::new(1.0, BORDER_SOFT))
                        .corner_radius(CornerRadius::same(8))
                        .inner_margin(Margin::symmetric(10, 6))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                theme::dot(
                                    ui,
                                    if entry.success { ACCENT } else { RED },
                                    7.0,
                                );
                                let meta = format!(
                                    "{:.2}s{}",
                                    entry.duration_secs,
                                    entry
                                        .exit_code
                                        .map(|c| format!(" · exit {c}"))
                                        .unwrap_or_default()
                                );
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if text_button(ui, "Run again", Btn::Secondary).clicked() {
                                        rerun = Some(entry.clone());
                                    }
                                    if text_button(ui, "Copy", Btn::Ghost).clicked() {
                                        copy_text = Some(entry.preview.clone());
                                    }
                                    ui.add(Label::new(
                                        RichText::new(meta).font(font_mono(10.2)).color(MUTED),
                                    ));
                                    ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                                        ui.add(
                                            Label::new(
                                                RichText::new(&entry.preview)
                                                    .font(font_mono(11.0))
                                                    .color(TEXT_SOFT),
                                            )
                                            .truncate(),
                                        )
                                        .on_hover_text(&entry.preview);
                                    });
                                });
                            });
                        });
                    let _ = idx;
                }
            });
        if let Some(text) = copy_text {
            ui.ctx().copy_text(text);
        }
        if let Some(entry) = rerun {
            self.rerun_history(&entry);
        }
    }

    fn console_input_row(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            ui.add(Label::new(
                RichText::new("INPUT")
                    .font(font_semibold(9.8))
                    .color(MUTED),
            ));
            let send_w = 58.0;
            let edit_w = (ui.available_width() - send_w - 4.0).max(80.0);
            let resp = ui.add(
                TextEdit::singleline(&mut self.console.input)
                    .id(Id::unique("console_stdin"))
                    .hint_text(RichText::new("Send a line to the running command (shell, sqlite3)…").color(DIM))
                    .font(font_mono(11.6))
                    .text_color(TEXT)
                    .desired_width(edit_w)
                    .margin(Margin::symmetric(8, 5)),
            );
            let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
            if self.console.focus_input {
                resp.request_focus();
                self.console.focus_input = false;
            }
            let send = text_button(ui, "Send", Btn::Secondary).clicked();
            if enter || send {
                let line = std::mem::take(&mut self.console.input);
                self.send_stdin(line);
                resp.request_focus();
            }
        });
    }

    // -----------------------------------------------------------------------
    // Setup window & confirmation window
    // -----------------------------------------------------------------------

    fn show_settings_window(&mut self, ctx: &egui::Context) {
        if !self.show_settings {
            return;
        }
        let mut open = self.show_settings;
        let mut apply = false;
        let mut detect = false;
        let mut browse = false;
        let mut download = false;
        let mut refresh = false;
        let mut done = false;

        let checking = self.adb_checking;
        let version = self.adb_version.clone();
        let error = self.adb_error.clone();
        let current_path = self.adb_path.clone();
        let message = self.setup_message.clone();
        let working = matches!(self.download, DownloadState::Working);

        egui::Window::new("ADB setup")
            .open(&mut open)
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
            .default_width(620.0)
            .frame(
                Frame::new()
                    .fill(SURFACE)
                    .stroke(Stroke::new(1.0, BORDER))
                    .corner_radius(CornerRadius::same(16))
                    .inner_margin(Margin::same(22)),
            )
            .show(ctx, |ui| {
                ui.set_width(580.0);
                ui.horizontal(|ui| {
                    let (rect, _) = ui.allocate_exact_size(vec2(38.0, 38.0), Sense::hover());
                    ui.painter().rect_filled(rect, CornerRadius::same(10), ACCENT_DARK);
                    paint_icon_at(ui.painter(), rect.center(), 20.0, theme::IconKind::Terminal, ACCENT);
                    ui.add_space(4.0);
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 1.0;
                        ui.add(Label::new(
                            RichText::new("ADB setup").font(font_semibold(19.0)).color(TEXT),
                        ));
                        ui.add(Label::new(
                            RichText::new("Connect ADBP to Android SDK Platform Tools.")
                                .size(11.8)
                                .color(MUTED),
                        ));
                    });
                });
                ui.add_space(12.0);

                // Current status
                Frame::new()
                    .fill(BG_DEEP)
                    .stroke(Stroke::new(1.0, BORDER_SOFT))
                    .corner_radius(CornerRadius::same(10))
                    .inner_margin(Margin::same(12))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            let (dot_color, status_text) = if current_path.trim().is_empty() {
                                (AMBER, "No ADB executable selected".to_owned())
                            } else if checking {
                                (SKY, "Checking ADB executable…".to_owned())
                            } else if let Some(v) = &version {
                                (ACCENT, format!("ADB {v} is ready"))
                            } else {
                                (RED, "ADB executable did not respond".to_owned())
                            };
                            theme::dot(ui, dot_color, 8.0);
                            ui.add(Label::new(
                                RichText::new(status_text).font(font_semibold(12.3)).color(TEXT),
                            ));
                        });
                        if !current_path.trim().is_empty() {
                            ui.add_space(3.0);
                            ui.add(
                                Label::new(
                                    RichText::new(&current_path)
                                        .font(font_mono(10.6))
                                        .color(MUTED),
                                )
                                .wrap(),
                            );
                        }
                        if checking {
                            ui.add_space(6.0);
                            ui.horizontal(|ui| {
                                ui.add(egui::Spinner::new().size(14.0).color(SKY));
                                ui.add(Label::new(RichText::new("Running `adb version`…").size(11.2).color(MUTED)));
                            });
                        }
                        if let Some(err) = &error {
                            ui.add_space(4.0);
                            ui.add(
                                Label::new(RichText::new(truncate_chars(err, 320)).size(11.2).color(RED))
                                    .wrap(),
                            );
                        }
                    });

                ui.add_space(12.0);
                ui.add(Label::new(
                    RichText::new("Executable path")
                        .font(font_semibold(10.8))
                        .color(MUTED),
                ));
                ui.add_space(2.0);
                ui.add(
                    TextEdit::singleline(&mut self.setup_path_edit)
                        .id(Id::unique("setup_path_edit"))
                        .hint_text("C:\\platform-tools\\adb.exe or adb")
                        .font(font_mono(11.8))
                        .text_color(TEXT)
                        .desired_width(f32::INFINITY)
                        .margin(Margin::symmetric(9, 7)),
                );
                ui.add_space(4.0);
                ui.add(Label::new(
                    RichText::new("Use a full path to adb.exe, or just `adb` if it is on your PATH.")
                        .size(10.7)
                        .color(DIM),
                ));
                ui.add_space(8.0);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(7.0, 6.0);
                    if text_button(ui, "Use this path", Btn::Primary).clicked() {
                        apply = true;
                    }
                    if text_button(ui, "Auto-detect", Btn::Secondary).clicked() {
                        detect = true;
                    }
                    if text_button(ui, "Browse…", Btn::Secondary).clicked() {
                        browse = true;
                    }
                    #[cfg(target_os = "windows")]
                    {
                        if !working && text_button(ui, "Download Platform Tools", Btn::Secondary).clicked() {
                            download = true;
                        }
                    }
                    #[cfg(not(target_os = "windows"))]
                    {
                        if text_button(ui, "Open download page", Btn::Secondary).clicked() {
                            open_url(PLATFORM_TOOLS_PAGE);
                        }
                    }
                });

                if working {
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        ui.add(egui::Spinner::new().size(15.0).color(SKY));
                        ui.add(Label::new(
                            RichText::new("Downloading official Platform Tools and unpacking to LocalAppData…")
                                .size(11.5)
                                .color(SKY),
                        ));
                    });
                }
                if let Some((ok, text)) = &message {
                    ui.add_space(8.0);
                    Frame::new()
                        .fill(if *ok { Color32::from_rgb(14, 34, 29) } else { Color32::from_rgb(45, 22, 27) })
                        .stroke(Stroke::new(
                            1.0,
                            if *ok { Color32::from_rgb(35, 86, 65) } else { Color32::from_rgb(107, 46, 55) },
                        ))
                        .corner_radius(CornerRadius::same(8))
                        .inner_margin(Margin::symmetric(10, 8))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.add(
                                Label::new(
                                    RichText::new(text)
                                        .size(11.5)
                                        .color(if *ok { Color32::from_rgb(170, 235, 198) } else { Color32::from_rgb(255, 166, 166) }),
                                )
                                .wrap(),
                            );
                        });
                }

                ui.add_space(10.0);
                ui.add(
                    Label::new(
                        RichText::new(
                            "ADBP looks for adb on PATH, in common Android SDK folders, in C:\\adb\\platform-tools, and next to the app. ADB is bundled with Android SDK Platform Tools.",
                        )
                        .size(11.0)
                        .color(MUTED),
                    )
                    .wrap(),
                );
                if let Some(hint) = default_and_detected_hint() {
                    ui.add_space(4.0);
                    ui.add(Label::new(RichText::new(hint).size(10.6).color(DIM)).wrap());
                }

                ui.add_space(12.0);
                ui.separator();
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if text_button(ui, "Recheck ADB", Btn::Ghost).clicked() {
                        refresh = true;
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if text_button(ui, "Done", Btn::Primary).clicked() {
                            done = true;
                        }
                    });
                });
            });

        self.show_settings = open && !done;

        if apply {
            let path = self.setup_path_edit.trim().trim_matches('"').to_owned();
            if path.is_empty() {
                self.setup_message = Some((false, "Enter a path to adb, or use Auto-detect.".to_owned()));
            } else {
                self.apply_adb_path(path);
                self.setup_message = Some((true, "Path applied. Checking ADB…".to_owned()));
            }
        }
        if detect {
            match find_adb() {
                Some(path) => {
                    let shown = path.clone();
                    self.apply_adb_path(path);
                    self.setup_message = Some((true, format!("Found ADB at {shown}")));
                }
                None => {
                    self.setup_message = Some((
                        false,
                        "ADB was not found on PATH or in common folders. Use Browse or Download.".to_owned(),
                    ));
                }
            }
        }
        if browse {
            let start_dir = Path::new(&self.adb_path).parent().map(|p| p.to_path_buf());
            if let Some(path) = pick_adb_file(start_dir) {
                let shown = path.to_string_lossy().into_owned();
                self.apply_adb_path(shown);
                self.setup_message = Some((true, "Selected a new ADB path. Checking ADB…".to_owned()));
            }
        }
        if download {
            self.start_download();
        }
        if refresh {
            self.check_version();
            self.refresh_devices();
        }
    }

    fn show_confirm_window(&mut self, ctx: &egui::Context) {
        let Some(pending) = self.pending_confirm.take() else {
            return;
        };
        let mut action = 0_u8; // 1 = run, 2 = cancel
        egui::Window::new("Confirm command")
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
            .default_width(560.0)
            .frame(
                Frame::new()
                    .fill(SURFACE)
                    .stroke(Stroke::new(1.0, Color32::from_rgb(104, 44, 53)))
                    .corner_radius(CornerRadius::same(16))
                    .inner_margin(Margin::same(20)),
            )
            .show(ctx, |ui| {
                ui.set_width(520.0);
                ui.horizontal(|ui| {
                    let (rect, _) = ui.allocate_exact_size(vec2(36.0, 36.0), Sense::hover());
                    ui.painter().rect_filled(rect, CornerRadius::same(10), RED_DIM);
                    paint_icon_at(ui.painter(), rect.center(), 18.0, theme::IconKind::Shield, Color32::from_rgb(255, 165, 165));
                    ui.add_space(4.0);
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 1.0;
                        ui.add(Label::new(
                            RichText::new("This command needs confirmation")
                                .font(font_semibold(17.0))
                                .color(TEXT),
                        ));
                        ui.add(Label::new(
                            RichText::new("It can delete data, reset settings, or disconnect the device.")
                                .size(11.8)
                                .color(MUTED),
                        ));
                    });
                });
                ui.add_space(10.0);
                Frame::new()
                    .fill(Color32::from_rgb(12, 20, 34))
                    .stroke(Stroke::new(1.0, BORDER_SOFT))
                    .corner_radius(CornerRadius::same(10))
                    .inner_margin(Margin::same(12))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.add(Label::new(
                            RichText::new(pending.spec.title)
                                .font(font_semibold(13.5))
                                .color(TEXT),
                        ));
                        ui.add_space(2.0);
                        ui.add(
                            Label::new(RichText::new(pending.spec.summary).size(12.0).color(MUTED)).wrap(),
                        );
                        ui.add_space(8.0);
                        Frame::new()
                            .fill(BG_DEEP)
                            .stroke(Stroke::new(1.0, BORDER_SOFT))
                            .corner_radius(CornerRadius::same(7))
                            .inner_margin(Margin::symmetric(9, 7))
                            .show(ui, |ui| {
                                ui.add(
                                    Label::new(
                                        RichText::new(&pending.built.preview)
                                            .font(font_mono(11.0))
                                            .color(Color32::from_rgb(240, 192, 150)),
                                    )
                                    .wrap(),
                                );
                            });
                        if !pending.spec.notes.is_empty() {
                            ui.add_space(7.0);
                            ui.add(
                                Label::new(
                                    RichText::new(pending.spec.notes)
                                        .size(11.3)
                                        .color(TEXT_SOFT),
                                )
                                .wrap(),
                            );
                        }
                    });
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    ui.add(Label::new(
                        RichText::new("Check the exact command above before you continue.")
                            .size(11.0)
                            .color(DIM),
                    ));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if text_button(ui, "Run command", Btn::DangerSolid).clicked() {
                            action = 1;
                        }
                        if text_button(ui, "Cancel", Btn::Secondary).clicked() {
                            action = 2;
                        }
                    });
                });
            });

        if action == 0 && ctx.input(|i| i.key_pressed(Key::Escape)) {
            action = 2;
        }
        if action == 1 {
            self.execute_built(Some(pending.spec), pending.built, pending.label);
        } else if action == 0 {
            self.pending_confirm = Some(pending);
        }
    }
}

impl eframe::App for AdbpApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        self.frame_ui(ui);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.shutdown();
    }
}

// ---------------------------------------------------------------------------
// Background helper functions
// ---------------------------------------------------------------------------

fn parse_version(stdout: &str, stderr: &str) -> Option<String> {
    let combined = format!("{stdout}\n{stderr}");
    combined
        .lines()
        .map(str::trim)
        .find_map(|line| line.strip_prefix("Version ").map(|v| v.trim().to_owned()))
}

fn command_error(what: &str, stdout: &str, stderr: &str) -> String {
    let detail = [stderr.trim(), stdout.trim()]
        .into_iter()
        .find(|s| !s.is_empty())
        .unwrap_or("unknown error");
    let cleaned: String = detail
        .lines()
        .take(4)
        .collect::<Vec<_>>()
        .join(" ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    format!("{what} failed: {}", truncate_chars(&cleaned, 240))
}

fn parse_devices(out: &str) -> Vec<Device> {
    let mut devices = Vec::new();
    for raw in out.lines() {
        let line = raw.trim();
        if line.is_empty()
            || line.starts_with("List of devices")
            || line.starts_with('*')
            || line.starts_with("adb")
            || line.starts_with("adb.exe")
        {
            continue;
        }
        let mut parts = line.split_whitespace();
        let Some(serial) = parts.next() else { continue };
        let Some(state) = parts.next() else { continue };
        if serial.contains(':') && serial.parse::<u16>().is_ok() && state == "file" {
            continue;
        }
        let details = parts.collect::<Vec<_>>().join(" ");
        devices.push(Device {
            serial: serial.to_owned(),
            state: state.to_owned(),
            details,
        });
    }
    devices
}

fn find_adb() -> Option<String> {
    let exe = if cfg!(target_os = "windows") { "adb.exe" } else { "adb" };

    if let Ok(p) = std::env::var("ADB_PATH") {
        if Path::new(&p).is_file() {
            return Some(p);
        }
    }
    if let Some(paths) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&paths) {
            let candidate = dir.join(exe);
            if candidate.is_file() {
                return Some(candidate.to_string_lossy().into_owned());
            }
        }
    }

    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        candidates.push(PathBuf::from(&local).join("Android").join("Sdk").join("platform-tools").join(exe));
        candidates.push(PathBuf::from(&local).join("ADBP").join("platform-tools").join(exe));
    }
    if let Ok(home) = std::env::var("USERPROFILE") {
        candidates.push(
            PathBuf::from(&home)
                .join("AppData")
                .join("Local")
                .join("Android")
                .join("Sdk")
                .join("platform-tools")
                .join(exe),
        );
    }
    for p in [
        "C:/adb/platform-tools/adb.exe",
        "C:/platform-tools/adb.exe",
        "C:/Android/platform-tools/adb.exe",
        "C:/Android/Sdk/platform-tools/adb.exe",
    ] {
        candidates.push(PathBuf::from(p));
    }
    #[cfg(not(target_os = "windows"))]
    {
        for p in ["/usr/local/bin/adb", "/usr/bin/adb", "/opt/android-sdk/platform-tools/adb"] {
            candidates.push(PathBuf::from(p));
        }
        if let Ok(home) = std::env::var("HOME") {
            candidates.push(PathBuf::from(&home).join("Android/Sdk/platform-tools/adb"));
            candidates.push(PathBuf::from(&home).join("Library/Android/sdk/platform-tools/adb"));
        }
    }
    if let Ok(exe_path) = std::env::current_exe() {
        if let Some(dir) = exe_path.parent() {
            candidates.push(dir.join("platform-tools").join(exe));
            candidates.push(dir.join(exe));
            if let Some(parent) = dir.parent() {
                candidates.push(parent.join("platform-tools").join(exe));
            }
        }
    }
    candidates
        .into_iter()
        .find(|p| p.is_file())
        .map(|p| p.to_string_lossy().into_owned())
}

fn default_and_detected_hint() -> Option<String> {
    let mut parts = Vec::new();
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        parts.push(PathBuf::from(local).join("ADBP").join("platform-tools").join("adb.exe").to_string_lossy().into_owned());
    }
    if let Some(found) = find_adb() {
        parts.push(format!("Detected now: {found}"));
    }
    if parts.is_empty() {
        None
    } else {
        Some(parts.join(" · "))
    }
}

#[cfg(target_os = "windows")]
fn download_platform_tools() -> Result<String, String> {
    const SCRIPT: &str = r#"$ErrorActionPreference = 'Stop'; $ProgressPreference = 'SilentlyContinue'; [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12; $dir = Join-Path $env:LOCALAPPDATA 'ADBP'; New-Item -ItemType Directory -Force -Path $dir | Out-Null; $zip = Join-Path $env:TEMP 'adbp-platform-tools.zip'; Invoke-WebRequest -Uri 'https://dl.google.com/android/repository/platform-tools-latest-windows.zip' -OutFile $zip -UseBasicParsing; Expand-Archive -LiteralPath $zip -DestinationPath $dir -Force; Remove-Item -LiteralPath $zip -Force -ErrorAction SilentlyContinue; $adb = Join-Path $dir 'platform-tools\adb.exe'; if (Test-Path -LiteralPath $adb) { Write-Output $adb } else { throw 'adb.exe was not found after extraction' }"#;
    let (stdout, stderr, ok) = runner::capture(
        "powershell.exe",
        &["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", SCRIPT],
    )?;
    if !ok {
        return Err(truncate_chars(
            &[stderr.trim(), stdout.trim()]
                .into_iter()
                .find(|s| !s.is_empty())
                .unwrap_or("PowerShell download failed")
                .replace(['\r', '\n'], " "),
            300,
        ));
    }
    let line = stdout
        .lines()
        .rev()
        .map(str::trim)
        .find(|l| !l.is_empty() && Path::new(l).is_file())
        .ok_or_else(|| "Download finished, but adb.exe was not found.".to_owned())?;
    Ok(line.to_owned())
}

#[cfg(not(target_os = "windows"))]
fn download_platform_tools() -> Result<String, String> {
    Err("Automatic download is available on Windows. Use the official Platform Tools page, then choose adb with Browse.".to_owned())
}

#[cfg(not(target_os = "windows"))]
fn open_url(url: &str) {
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("open").arg(url).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let _ = std::process::Command::new("xdg-open").arg(url).spawn();
}

fn pick_adb_file(start_dir: Option<PathBuf>) -> Option<PathBuf> {
    let mut dialog = rfd::FileDialog::new().set_title("Choose the ADB executable");
    if let Some(dir) = start_dir {
        if dir.is_dir() {
            dialog = dialog.set_directory(dir);
        }
    }
    #[cfg(target_os = "windows")]
    {
        dialog = dialog.add_filter("adb.exe", &["exe"]);
    }
    dialog.pick_file()
}

fn pick_for_field(spec: &CommandSpec, field: &FieldSpec, current: &str) -> Option<String> {
    let label = field.label;
    match field.kind {
        FieldKind::File => {
            let mut dialog = rfd::FileDialog::new().set_title(label);
            if field.id == "apk" {
                dialog = dialog.add_filter("Android package", &["apk", "apks", "xapk", "apkm"]);
            } else if spec.id == "system.sideload" {
                dialog = dialog.add_filter("OTA package", &["zip"]);
            }
            dialog.pick_file().map(|p| p.to_string_lossy().into_owned())
        }
        FieldKind::Files => {
            let mut dialog = rfd::FileDialog::new().set_title(label);
            if field.id == "apks" {
                dialog = dialog.add_filter("Android package", &["apk", "apks", "xapk", "apkm"]);
            }
            dialog.pick_files().map(|paths| {
                paths
                    .iter()
                    .map(|p| p.to_string_lossy().into_owned())
                    .collect::<Vec<_>>()
                    .join(";")
            })
        }
        FieldKind::SaveFile => {
            let mut dialog = rfd::FileDialog::new().set_title(label);
            if spec.id == "display.screenshot_pc" {
                dialog = dialog.add_filter("PNG image", &["png"]);
            } else if spec.id == "logs.bugreport" {
                dialog = dialog.add_filter("Bug report", &["zip"]);
            }
            let trimmed = current.trim();
            if !trimmed.is_empty() {
                if let Some(name) = Path::new(trimmed).file_name().and_then(|n| n.to_str()) {
                    dialog = dialog.set_file_name(name);
                }
            }
            dialog.save_file().map(|p| p.to_string_lossy().into_owned())
        }
        _ => None,
    }
}

fn built_from_args(args: Vec<String>) -> Built {
    let mut preview = String::from("adb");
    for arg in &args {
        preview.push(' ');
        preview.push_str(&model::preview_quote(arg));
    }
    Built {
        args,
        preview,
        missing: Vec::new(),
        redirect_stdout: None,
    }
}

// ---------------------------------------------------------------------------
// Small formatting helpers
// ---------------------------------------------------------------------------

fn truncate_chars(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        text.to_owned()
    } else {
        let mut out: String = text.chars().take(max.saturating_sub(1)).collect();
        out.push('…');
        out
    }
}

fn format_duration(d: Duration) -> String {
    let secs = d.as_secs_f32();
    if secs < 0.05 {
        "<0.05s".to_owned()
    } else if secs < 60.0 {
        format!("{secs:.2}s")
    } else {
        format!("{}m {:02}s", (secs / 60.0) as u64, (secs % 60.0) as u64)
    }
}

fn estimate_card_height(spec: &CommandSpec, col_w: f32) -> f32 {
    let text_w = (col_w - 34.0).max(180.0);
    let chars_per_line = (text_w / 6.4).max(24.0);
    let mut h = 156.0;
    if spec.risk != Risk::Safe || spec.long_running {
        h += 24.0;
    }
    let summary_lines = (spec.summary.chars().count() as f32 / chars_per_line).ceil().max(1.0);
    h += (summary_lines - 1.0) * 16.0;
    h += spec.fields.len().div_ceil(2) as f32 * 59.0;
    if !spec.flags.is_empty() {
        let total_chars: usize = spec.flags.iter().map(|f| f.label.chars().count() + 6).sum();
        let rows = (total_chars as f32 / (chars_per_line * 0.92)).ceil().max(1.0);
        h += rows * 23.0 + 6.0;
    }
    if !spec.notes.is_empty() {
        let note_lines = (spec.notes.chars().count() as f32 / chars_per_line).ceil().max(1.0);
        h += 22.0 + note_lines * 14.5;
    }
    let preview_lines = (spec.template.chars().count() as f32 / (chars_per_line * 0.78)).ceil().max(1.0);
    h += preview_lines * 13.0;
    h
}

// ---------------------------------------------------------------------------
// Custom-painted widgets
// ---------------------------------------------------------------------------

fn text_button(ui: &mut Ui, label: &str, kind: Btn) -> Response {
    let font = font_semibold(12.0);
    let (base_fg, fill, hover_fill, hover_fg, border) = match kind {
        Btn::Primary => (ACCENT_INK, ACCENT, ACCENT_HOVER, ACCENT_INK, None),
        Btn::Secondary => (
            TEXT,
            Color32::from_rgb(22, 34, 55),
            Color32::from_rgb(29, 45, 72),
            Color32::WHITE,
            Some((BORDER, ACCENT)),
        ),
        Btn::Danger => (
            Color32::from_rgb(255, 184, 184),
            Color32::from_rgb(60, 25, 33),
            Color32::from_rgb(92, 35, 45),
            Color32::WHITE,
            Some((Color32::from_rgb(112, 48, 58), RED)),
        ),
        Btn::DangerSolid => (
            Color32::from_rgb(32, 8, 12),
            Color32::from_rgb(244, 105, 110),
            Color32::from_rgb(255, 137, 142),
            Color32::from_rgb(32, 8, 12),
            None,
        ),
        Btn::Ghost => (MUTED, Color32::TRANSPARENT, CARD_HOVER, TEXT, None),
    };
    let measure = ui.painter().layout_no_wrap(label.to_owned(), font.clone(), base_fg);
    let width = (measure.size().x + 22.0).max(54.0);
    let height = 30.0;
    let (rect, resp) = ui.allocate_exact_size(vec2(width, height), Sense::click());
    let hovered = resp.hovered();
    let cr = CornerRadius::same(8);
    if hovered && hover_fill != Color32::TRANSPARENT {
        ui.painter().rect_filled(rect, cr, hover_fill);
    } else if fill != Color32::TRANSPARENT {
        ui.painter().rect_filled(rect, cr, fill);
    }
    if let Some((bc, hover_bc)) = border {
        ui.painter().rect_stroke(
            rect,
            cr,
            Stroke::new(1.0, if hovered { hover_bc } else { bc }),
            StrokeKind::Inside,
        );
    }
    let fg_now = if hovered { hover_fg } else { base_fg };
    let galley = ui.painter().layout_no_wrap(label.to_owned(), font, fg_now);
    ui.painter().galley(rect.center() - galley.size() / 2.0, galley, fg_now);
    resp.on_hover_cursor(CursorIcon::PointingHand)
}

fn icon_button(ui: &mut Ui, icon: theme::IconKind, tooltip: &str) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(32.0, 30.0), Sense::click());
    let hovered = resp.hovered();
    let cr = CornerRadius::same(8);
    ui.painter()
        .rect_filled(rect, cr, if hovered { CARD_HOVER } else { INPUT_BG });
    ui.painter().rect_stroke(
        rect,
        cr,
        Stroke::new(1.0, if hovered { BORDER_BRIGHT } else { BORDER }),
        StrokeKind::Inside,
    );
    paint_icon_at(
        ui.painter(),
        rect.center(),
        15.0,
        icon,
        if hovered { TEXT } else { TEXT_SOFT },
    );
    resp.on_hover_text(tooltip).on_hover_cursor(CursorIcon::PointingHand)
}

fn seg_tab(ui: &mut Ui, label: &str, active: bool) -> Response {
    let font = font_semibold(11.5);
    let galley = ui.painter().layout_no_wrap(label.to_owned(), font.clone(), TEXT);
    let width = (galley.size().x + 18.0).max(54.0);
    let (rect, resp) = ui.allocate_exact_size(vec2(width, 26.0), Sense::click());
    let cr = CornerRadius::same(7);
    if active {
        ui.painter().rect_filled(rect, cr, Color32::from_rgb(24, 43, 66));
        ui.painter().rect_filled(
            egui::Rect::from_min_size(pos2(rect.left() + 8.0, rect.bottom() - 2.0), vec2(rect.width() - 16.0, 2.0)),
            CornerRadius::same(1),
            ACCENT,
        );
    } else if resp.hovered() {
        ui.painter().rect_filled(rect, cr, Color32::from_rgb(16, 27, 44));
    }
    let fg = if active { TEXT } else if resp.hovered() { TEXT_SOFT } else { MUTED };
    let galley = ui.painter().layout_no_wrap(label.to_owned(), font, fg);
    ui.painter().galley(rect.center() - galley.size() / 2.0, galley, fg);
    resp.on_hover_cursor(CursorIcon::PointingHand)
}

fn nav_item(
    ui: &mut Ui,
    icon: theme::IconKind,
    title: &str,
    count: Option<usize>,
    active: bool,
) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 33.0), Sense::click());
    let hovered = resp.hovered();
    let cr = CornerRadius::same(8);
    if active {
        ui.painter()
            .rect_filled(rect, cr, Color32::from_rgb(18, 40, 37));
    } else if hovered {
        ui.painter()
            .rect_filled(rect, cr, Color32::from_rgb(18, 28, 46));
    }
    if active {
        ui.painter().rect_filled(
            egui::Rect::from_min_size(pos2(rect.left(), rect.top() + 7.0), vec2(3.0, rect.height() - 14.0)),
            CornerRadius::same(2),
            ACCENT,
        );
    }
    let icon_color = if active {
        ACCENT
    } else if hovered {
        TEXT
    } else {
        MUTED
    };
    paint_icon_at(
        ui.painter(),
        pos2(rect.left() + 21.0, rect.center().y),
        15.0,
        icon,
        icon_color,
    );
    let text_color = if active || hovered { TEXT } else { TEXT_SOFT };
    ui.painter().text(
        pos2(rect.left() + 36.0, rect.center().y),
        Align2::LEFT_CENTER,
        title,
        font_semibold(12.0),
        text_color,
    );
    if let Some(count) = count {
        let fg = if active { ACCENT } else { MUTED };
        let galley = ui
            .painter()
            .layout_no_wrap(count.to_string(), font_semibold(10.0), fg);
        let badge_w = (galley.size().x + 12.0).max(24.0);
        let badge_rect = egui::Rect::from_center_size(
            pos2(rect.right() - 5.0 - badge_w / 2.0, rect.center().y),
            vec2(badge_w, 18.0),
        );
        ui.painter().rect_filled(
            badge_rect,
            CornerRadius::same(5),
            if active {
                Color32::from_rgb(24, 66, 50)
            } else {
                Color32::from_rgb(15, 24, 40)
            },
        );
        ui.painter()
            .galley(badge_rect.center() - galley.size() / 2.0, galley, fg);
    }
    resp.on_hover_cursor(CursorIcon::PointingHand)
}

fn brand(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(vec2(36.0, 36.0), Sense::hover());
    ui.painter()
        .rect_filled(rect, CornerRadius::same(10), Color32::from_rgb(17, 45, 37));
    ui.painter().rect_stroke(
        rect,
        CornerRadius::same(10),
        Stroke::new(1.0, Color32::from_rgb(42, 112, 85)),
        StrokeKind::Inside,
    );
    paint_icon_at(ui.painter(), rect.center(), 20.0, theme::IconKind::Terminal, ACCENT);
    ui.add_space(8.0);
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        ui.add(Label::new(
            RichText::new("ADBP").font(font_semibold(19.0)).color(TEXT),
        ));
        ui.add(Label::new(
            RichText::new("Android Debug Bridge Panel")
                .font(font_ui(10.2))
                .color(MUTED),
        ));
    });
}

fn section_heading(ui: &mut Ui, title: &str, subtitle: Option<&str>) {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 2.0;
        ui.add(Label::new(
            RichText::new(title).font(font_semibold(15.0)).color(TEXT),
        ));
        if let Some(sub) = subtitle {
            ui.add(Label::new(RichText::new(sub).size(11.5).color(MUTED)));
        }
    });
}

fn stat_tile(ui: &mut Ui, label: &str, value: &str, color: Color32) {
    Frame::new()
        .fill(Color32::from_rgb(10, 21, 30))
        .stroke(Stroke::new(1.0, Color32::from_rgb(31, 58, 65)))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.add(Label::new(
                RichText::new(label).font(font_semibold(9.4)).color(MUTED),
            ));
            ui.add(Label::new(
                RichText::new(value).font(font_semibold(19.0)).color(color),
            ));
        });
}

fn hero(ui: &mut Ui, device_count: usize, command_count: usize, tab_count: usize, adb_value: &str) {
    Frame::new()
        .fill(Color32::from_rgb(14, 31, 38))
        .stroke(Stroke::new(1.0, Color32::from_rgb(31, 68, 62)))
        .corner_radius(CornerRadius::same(18))
        .inner_margin(Margin::same(22))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.columns(2, |cols| {
                cols[0].vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 7.0;
                    theme::pill(
                        ui,
                        "ANDROID DEBUG BRIDGE · COMMAND CENTER",
                        ACCENT,
                        Color32::from_rgb(20, 52, 42),
                    );
                    ui.add_space(2.0);
                    ui.add(
                        Label::new(
                            RichText::new("Every ADB command.\nOne click away.")
                                .font(font_semibold(28.0))
                                .color(TEXT),
                        )
                        .wrap(),
                    );
                    ui.add(
                        Label::new(
                            RichText::new(
                                "Pick a tab, adjust a few fields, and press Run. No terminal syntax to remember.",
                            )
                            .size(12.8)
                            .color(Color32::from_rgb(181, 207, 205)),
                        )
                        .wrap(),
                    );
                });
                cols[1].columns(2, |tiles| {
                    stat_tile(&mut tiles[0], "CONNECTED DEVICES", &device_count.to_string(), ACCENT);
                    stat_tile(&mut tiles[1], "COMMAND BUTTONS", &command_count.to_string(), SKY);
                    tiles[0].add_space(8.0);
                    tiles[1].add_space(8.0);
                    stat_tile(&mut tiles[0], "COMMAND TABS", &tab_count.to_string(), AMBER);
                    stat_tile(&mut tiles[1], "ADB VERSION", adb_value, Color32::from_rgb(190, 168, 255));
                });
            });
        });
}

fn setup_banner(
    ui: &mut Ui,
    adb_path: &str,
    adb_error: Option<&str>,
    download_working: bool,
) -> SetupAction {
    let mut action = SetupAction::None;
    Frame::new()
        .fill(Color32::from_rgb(34, 27, 15))
        .stroke(Stroke::new(1.0, Color32::from_rgb(98, 72, 28)))
        .corner_radius(CornerRadius::same(14))
        .inner_margin(Margin::same(16))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(vec2(34.0, 34.0), Sense::hover());
                ui.painter().rect_filled(rect, CornerRadius::same(9), Color32::from_rgb(66, 48, 18));
                paint_icon_at(ui.painter(), rect.center(), 18.0, theme::IconKind::Download, AMBER);
                ui.add_space(3.0);
                ui.add(Label::new(
                    RichText::new("ADB is not ready yet")
                        .font(font_semibold(15.5))
                        .color(Color32::from_rgb(255, 219, 153)),
                ));
            });
            ui.add_space(5.0);
            let text = if adb_path.trim().is_empty() {
                "ADBP could not find adb on PATH or in common Android SDK folders. Download the official Platform Tools, or point ADBP to an existing adb.exe.".to_owned()
            } else if let Some(err) = adb_error {
                format!("ADBP found `{adb_path}`, but it did not answer: {}", truncate_chars(err, 230))
            } else {
                "ADBP has a path, but ADB has not answered yet. Open ADB setup to check it.".to_owned()
            };
            ui.add(
                Label::new(RichText::new(text).size(12.2).color(Color32::from_rgb(232, 209, 166)))
                    .wrap(),
            );
            ui.add_space(9.0);
            if download_working {
                ui.horizontal(|ui| {
                    ui.add(egui::Spinner::new().size(15.0).color(AMBER));
                    ui.add(Label::new(
                        RichText::new("Downloading official Platform Tools from Google…")
                            .size(12.0)
                            .color(Color32::from_rgb(255, 219, 153)),
                    ));
                });
            } else {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(7.0, 6.0);
                    #[cfg(target_os = "windows")]
                    if text_button(ui, "Download ADB", Btn::Primary).clicked() {
                        action = SetupAction::Download;
                    }
                    #[cfg(not(target_os = "windows"))]
                    if text_button(ui, "Open download page", Btn::Primary).clicked() {
                        open_url(PLATFORM_TOOLS_PAGE);
                    }
                    if text_button(ui, "Browse for adb", Btn::Secondary).clicked() {
                        action = SetupAction::Browse;
                    }
                    if text_button(ui, "ADB setup", Btn::Ghost).clicked() {
                        action = SetupAction::Settings;
                    }
                });
            }
        });
    action
}

fn category_tile(ui: &mut Ui, tab: &Tab) -> Response {
    let resp = Frame::new()
        .fill(CARD)
        .stroke(Stroke::new(1.0, BORDER_SOFT))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::same(13))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.set_min_height(98.0);
            ui.spacing_mut().item_spacing.y = 4.0;
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(vec2(30.0, 30.0), Sense::hover());
                ui.painter()
                    .rect_filled(rect, CornerRadius::same(8), Color32::from_rgb(20, 48, 42));
                paint_icon_at(ui.painter(), rect.center(), 16.0, tab.icon, ACCENT);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    theme::pill(
                        ui,
                        &format!("{} cmds", catalog::count_for_tab(tab.id)),
                        TEXT_SOFT,
                        Color32::from_rgb(21, 33, 54),
                    );
                });
            });
            ui.add_space(2.0);
            ui.add(Label::new(
                RichText::new(tab.title)
                    .font(font_semibold(13.3))
                    .color(TEXT),
            ));
            ui.add(
                Label::new(RichText::new(tab.subtitle).size(11.0).color(MUTED)).wrap(),
            );
        })
        .response
        .interact(Sense::click());
    resp.on_hover_cursor(CursorIcon::PointingHand)
}
