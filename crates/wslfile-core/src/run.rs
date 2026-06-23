//! Streaming execution + progress parsing + cancellation.
//!
//! `execute` launches `wsl.exe -d <d> -e bash -lc <script> _ <args...>`,
//! streaming stdout/stderr line by line to `on_event`; when stderr is a pure
//! number (the percentage from pv -n) and plan.has_progress is set, it is
//! turned into a Progress event. Polling the cancel flag aborts immediately.

use std::io::{BufRead, BufReader, Read};
use std::os::windows::process::CommandExt;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, RecvTimeoutError, Sender};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Streaming event.
pub enum OpEvent {
    Log(String),
    Progress(u8),
    Done(i32),
}

/// Execution plan for a single operation (distro + bash script + positional args).
pub struct Plan {
    pub distro: Option<String>,
    pub script: String,
    pub args: Vec<String>,
    pub has_progress: bool,
    pub title: String,
}

struct Line {
    text: String,
    is_err: bool,
}

fn stream<R: Read + Send + 'static>(r: R, tx: Sender<Line>, is_err: bool) {
    let br = BufReader::new(r);
    for line in br.lines() {
        match line {
            Ok(t) => {
                if tx.send(Line { text: t, is_err }).is_err() {
                    break;
                }
            }
            Err(_) => break,
        }
    }
}

fn is_pct(s: &str) -> Option<u8> {
    let t = s.trim();
    if !t.is_empty() && t.bytes().all(|b| b.is_ascii_digit()) {
        t.parse::<u32>().ok().map(|v| v.min(100) as u8)
    } else {
        None
    }
}

fn kill_tree(child: &mut Child) {
    let pid = child.id();
    let _ = Command::new("taskkill")
        .args(["/F", "/T", "/PID", &pid.to_string()])
        .creation_flags(CREATE_NO_WINDOW)
        .output();
    let _ = child.kill();
}

/// Execute the plan, streaming events to `on_event`, and return the exit code.
pub fn execute(plan: &Plan, cancel: Arc<AtomicBool>, mut on_event: impl FnMut(OpEvent)) -> i32 {
    let mut cmd = Command::new("wsl.exe");
    cmd.env("WSL_UTF8", "1");
    // Pass this process's PID into WSL (only carried in via WSLENV), so the extraction temp dir is named by PID → concurrent jobs don't interfere with each other.
    cmd.env("WSLFILE_PID", std::process::id().to_string());
    cmd.env("WSLENV", "WSLFILE_PID");
    if let Some(d) = &plan.distro {
        cmd.arg("-d").arg(d);
    }
    cmd.arg("-e").arg("bash").arg("-lc").arg(&plan.script).arg("_");
    for a in &plan.args {
        cmd.arg(a);
    }
    cmd.stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .creation_flags(CREATE_NO_WINDOW);

    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) => {
            on_event(OpEvent::Log(format!("[wslFile] Failed to launch wsl.exe: {e}")));
            on_event(OpEvent::Done(-1));
            return -1;
        }
    };

    let (tx, rx) = channel::<Line>();
    let out = child.stdout.take().unwrap();
    let err = child.stderr.take().unwrap();
    let txo = tx.clone();
    let h1 = thread::spawn(move || stream(out, txo, false));
    let h2 = thread::spawn(move || stream(err, tx, true));

    loop {
        match rx.recv_timeout(Duration::from_millis(100)) {
            Ok(line) => {
                if plan.has_progress && line.is_err {
                    if let Some(p) = is_pct(&line.text) {
                        on_event(OpEvent::Progress(p));
                        continue;
                    }
                }
                if !line.text.trim().is_empty() {
                    on_event(OpEvent::Log(line.text));
                }
            }
            Err(RecvTimeoutError::Timeout) => {
                if cancel.load(Ordering::SeqCst) {
                    kill_tree(&mut child);
                    let _ = child.wait();
                    on_event(OpEvent::Log("[wslFile] Cancelled — cleaning up temporary files…".into()));
                    // Don't emit Done here: the caller (GUI) first runs temp-file cleanup (with progress), then emits the final Done(130).
                    return 130;
                }
            }
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }

    let _ = h1.join();
    let _ = h2.join();
    let code = child.wait().ok().and_then(|s| s.code()).unwrap_or(-1);
    on_event(OpEvent::Done(code));
    code
}
