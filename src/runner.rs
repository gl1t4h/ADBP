//! Background ADB process execution with streamed output, stdin, cancel, and stdout redirection.

use std::io::{BufRead, BufReader, Read, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::{Duration, Instant};

#[derive(Debug)]
pub enum RunEvent {
    Stdout { run_id: u64, line: String },
    Stderr { run_id: u64, line: String },
    Finished {
        run_id: u64,
        exit_code: Option<i32>,
        success: bool,
        cancelled: bool,
        elapsed: Duration,
    },
}

pub struct RunHandle {
    pub cancel: Arc<AtomicBool>,
    pub stdin: Sender<String>,
}

impl RunHandle {
    pub fn stop(&self) {
        self.cancel.store(true, Ordering::SeqCst);
    }

    pub fn send_input(&self, line: &str) -> bool {
        self.stdin.send(line.to_owned()).is_ok()
    }
}

/// Start an ADB process. Returns a handle for stdin and cancellation.
/// Events are delivered on `tx`; `wake` is called after every event so the UI repaints promptly.
pub fn spawn(
    adb_path: &str,
    args: &[String],
    redirect_stdout: Option<PathBuf>,
    run_id: u64,
    tx: Sender<RunEvent>,
    wake: impl Fn() + Send + Sync + 'static,
) -> Result<RunHandle, String> {
    let mut cmd = Command::new(adb_path);
    cmd.args(args);
    cmd.stdin(Stdio::piped()).stderr(Stdio::piped());
    let redirected = redirect_stdout.is_some();
    if let Some(path) = redirect_stdout {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() && !parent.exists() {
                std::fs::create_dir_all(parent)
                    .map_err(|e| format!("Cannot create {}: {e}", parent.display()))?;
            }
        }
        let file = std::fs::File::create(&path)
            .map_err(|e| format!("Cannot create {}: {e}", path.display()))?;
        cmd.stdout(Stdio::from(file));
    } else {
        cmd.stdout(Stdio::piped());
    }
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }

    let mut child = cmd
        .spawn()
        .map_err(|e| format!("Could not start \"{adb_path}\": {e}"))?;

    let wake = Arc::new(wake);
    let cancel = Arc::new(AtomicBool::new(false));

    // stdin writer thread
    let (stdin_tx, stdin_rx) = mpsc::channel::<String>();
    if let Some(mut child_stdin) = child.stdin.take() {
        thread::spawn(move || {
            while let Ok(mut line) = stdin_rx.recv() {
                if line.ends_with('\u{4}') {
                    line.pop();
                }
                if !line.ends_with('\n') {
                    line.push('\n');
                }
                if child_stdin.write_all(line.as_bytes()).is_err() {
                    break;
                }
                let _ = child_stdin.flush();
            }
        });
    }

    // stdout/stderr reader threads
    let mut readers = Vec::new();
    if !redirected {
        if let Some(stdout) = child.stdout.take() {
            readers.push(spawn_reader(stdout, run_id, tx.clone(), wake.clone(), false));
        }
    }
    if let Some(stderr) = child.stderr.take() {
        readers.push(spawn_reader(stderr, run_id, tx.clone(), wake.clone(), true));
    }

    let wait_cancel = cancel.clone();
    thread::spawn(move || {
        let started = Instant::now();
        let mut cancelled = false;
        let mut exit_code = None;
        let mut success = false;

        loop {
            if wait_cancel.load(Ordering::SeqCst) {
                cancelled = true;
                let _ = child.kill();
            }
            match child.try_wait() {
                Ok(Some(status)) => {
                    exit_code = status.code();
                    success = status.success() && !cancelled;
                    break;
                }
                Ok(None) => thread::sleep(Duration::from_millis(35)),
                Err(err) => {
                    let _ = tx.send(RunEvent::Stderr {
                        run_id,
                        line: format!("Failed to wait for adb: {err}"),
                    });
                    wake();
                    break;
                }
            }
        }
        for reader in readers {
            let _ = reader.join();
        }
        let _ = tx.send(RunEvent::Finished {
            run_id,
            exit_code,
            success,
            cancelled,
            elapsed: started.elapsed(),
        });
        wake();
    });

    Ok(RunHandle {
        cancel,
        stdin: stdin_tx,
    })
}

fn spawn_reader<R: Read + Send + 'static>(
    reader: R,
    run_id: u64,
    tx: Sender<RunEvent>,
    wake: Arc<dyn Fn() + Send + Sync>,
    is_stderr: bool,
) -> thread::JoinHandle<()> {
    thread::spawn(move || {
        let mut reader = BufReader::new(reader);
        let mut buf = Vec::new();
        loop {
            buf.clear();
            match reader.read_until(b'\n', &mut buf) {
                Ok(0) => break,
                Ok(_) => {
                    let mut line = String::from_utf8_lossy(&buf).into_owned();
                    while line.ends_with('\n') || line.ends_with('\r') {
                        line.pop();
                    }
                    // Progress output often uses bare carriage returns. Keep the final segment.
                    if line.contains('\r') {
                        if let Some(last) = line.rsplit('\r').find(|s| !s.is_empty()) {
                            line = last.to_owned();
                        } else {
                            line.clear();
                        }
                    }
                    let event = if is_stderr {
                        RunEvent::Stderr { run_id, line }
                    } else {
                        RunEvent::Stdout { run_id, line }
                    };
                    if tx.send(event).is_err() {
                        break;
                    }
                    wake();
                }
                Err(_) => break,
            }
        }
    })
}

/// Run a short host command to completion and return stdout, stderr, and success.
/// Used for `adb version` and device discovery.
pub fn capture(program: &str, args: &[&str]) -> Result<(String, String, bool), String> {
    let mut cmd = Command::new(program);
    cmd.args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let output = cmd
        .output()
        .map_err(|e| format!("Could not start \"{program}\": {e}"))?;
    Ok((
        String::from_utf8_lossy(&output.stdout).into_owned(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
        output.status.success(),
    ))
}

/// A small channel pair helper for background discovery jobs.
pub fn channel<T>() -> (Sender<T>, Receiver<T>) {
    mpsc::channel()
}
