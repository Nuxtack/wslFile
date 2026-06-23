//! wslfile-gui — Tauri GUI frontend: every operation shows a progress bar + detail log + cancel.
//!
//! Launched by the right-click menu as `wslfile-gui.exe <op> <path...>`. After the frontend loads
//! it calls `start_job`, which runs after a debounce window (so Explorer's per-file launch on a
//! multi-selection is coalesced via single-instance into a single job, e.g. compressing multiple
//! files into one archive). In the background wslfile-core streams events to the frontend.

#![cfg_attr(all(not(debug_assertions), target_os = "windows"), windows_subsystem = "windows")]

use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::mpsc::{channel, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tauri::{Emitter, Manager};
use wslfile_core::ops;
use wslfile_core::run::{execute, OpEvent};

// Job phase: DEBOUNCE=waiting to coalesce a multi-selection, RUNNING=executing, DONE=finished
const PH_DEBOUNCE: u8 = 0;
const PH_RUNNING: u8 = 1;
const PH_DONE: u8 = 2;

#[derive(Clone, Serialize)]
struct JobInfo {
    op: String,
    title: String,
    targets: Vec<String>,
}

struct AppState {
    op: Mutex<String>,
    title: Mutex<String>,
    pending: Mutex<Vec<String>>,
    cancel: Arc<AtomicBool>,
    confirm_tx: Arc<Mutex<Option<Sender<bool>>>>,
    phase: AtomicU8,
    started: AtomicBool,
    /// Destination chosen by the user for "Extract to…" (Windows path); None for other operations.
    extractto_dest: Mutex<Option<String>>,
}

#[tauri::command]
fn get_job(state: tauri::State<AppState>) -> JobInfo {
    JobInfo {
        op: state.op.lock().unwrap().clone(),
        title: state.title.lock().unwrap().clone(),
        targets: state.pending.lock().unwrap().clone(),
    }
}

#[tauri::command]
fn cancel_op(state: tauri::State<AppState>) {
    state.cancel.store(true, Ordering::SeqCst);
}

#[tauri::command]
fn respond_confirm(state: tauri::State<AppState>, ok: bool) {
    if let Some(tx) = state.confirm_tx.lock().unwrap().take() {
        let _ = tx.send(ok);
    }
}

#[tauri::command]
fn start_job(app: tauri::AppHandle, state: tauri::State<AppState>) {
    if state.started.swap(true, Ordering::SeqCst) {
        return;
    }
    state.phase.store(PH_DEBOUNCE, Ordering::SeqCst);
    state.cancel.store(false, Ordering::SeqCst);
    let cancel = state.cancel.clone();
    let confirm_tx = state.confirm_tx.clone();
    std::thread::spawn(move || {
        // debounce: wait for Explorer's per-file launches of a multi-selection to accumulate via single-instance.
        std::thread::sleep(Duration::from_millis(450));
        let st = app.state::<AppState>();
        st.phase.store(PH_RUNNING, Ordering::SeqCst);
        let op = st.op.lock().unwrap().clone();
        let paths = st.pending.lock().unwrap().clone();
        let _ = app.emit("job:targets", paths.clone());
        run_job(app.clone(), op, paths, cancel, confirm_tx);
        app.state::<AppState>().phase.store(PH_DONE, Ordering::SeqCst);
    });
}

/// User settings (%LOCALAPPDATA%\wslFile\config.json).
/// JSON uses camelCase; missing fields fall back to Default (tolerates partial/legacy config files).
#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct Config {
    /// Automatically close the window when finished.
    auto_close: bool,
    /// Auto-close countdown in seconds (0 = never auto-close).
    auto_close_seconds: u32,
    /// Theme: "system" (follow Windows) / "light" / "dark".
    theme: String,
    /// Which distro to run C:\ (drvfs) files in; "" = WSL default distro.
    drive_distro: String,
    /// Whether to auto-open a terminal to install missing packages (zstd/pv, etc.).
    auto_install: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            auto_close: true,
            auto_close_seconds: 10,
            theme: "system".into(),
            drive_distro: String::new(),
            auto_install: true,
        }
    }
}

fn appdata_dir() -> Option<std::path::PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|p| std::path::Path::new(&p).join("wslFile"))
}

fn config_path() -> Option<std::path::PathBuf> {
    appdata_dir().map(|d| d.join("config.json"))
}

fn load_config() -> Config {
    if let Some(p) = config_path() {
        if let Ok(s) = std::fs::read_to_string(&p) {
            if let Ok(c) = serde_json::from_str::<Config>(&s) {
                return c;
            }
        }
    }
    // No config.json: migrate autoClose from the legacy autoclose.txt (everything else uses defaults).
    let mut c = Config::default();
    if let Some(old) = appdata_dir().map(|d| d.join("autoclose.txt")) {
        if let Ok(s) = std::fs::read_to_string(&old) {
            c.auto_close = s.trim() != "0";
        }
    }
    c
}

fn save_config(c: &Config) {
    if let Some(p) = config_path() {
        if let Some(d) = p.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        if let Ok(s) = serde_json::to_string_pretty(c) {
            let _ = std::fs::write(&p, s);
        }
    }
}

#[tauri::command]
fn get_config() -> Config {
    load_config()
}

#[tauri::command]
fn set_config(cfg: Config) {
    save_config(&cfg);
}

/// List the available WSL distro names (for the settings panel dropdown).
#[tauri::command]
fn list_distros() -> Vec<String> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    match std::process::Command::new("wsl.exe")
        .args(["-l", "-q"])
        .env("WSL_UTF8", "1")
        .creation_flags(CREATE_NO_WINDOW)
        .output()
    {
        Ok(o) => String::from_utf8_lossy(&o.stdout)
            .lines()
            .map(|l| l.trim().trim_end_matches('\r').to_string())
            .filter(|l| !l.is_empty())
            .collect(),
        Err(_) => vec![],
    }
}

fn reg_dword(path: &str, name: &str) -> Option<u32> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let out = std::process::Command::new("reg")
        .args(["query", path, "/v", name])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .ok()?;
    let s = String::from_utf8_lossy(&out.stdout);
    let tok = s.split_whitespace().find(|t| t.starts_with("0x"))?;
    u32::from_str_radix(tok.trim_start_matches("0x"), 16).ok()
}

/// Theme: a config override (light/dark) takes precedence; otherwise follow the Windows app theme.
#[tauri::command]
fn get_theme() -> String {
    match load_config().theme.as_str() {
        "light" => return "light".into(),
        "dark" => return "dark".into(),
        _ => {}
    }
    match reg_dword(
        r"HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
        "AppsUseLightTheme",
    ) {
        Some(0) => "dark".into(),
        Some(_) => "light".into(),
        None => "dark".into(),
    }
}

/// Read the Windows accent color (DWM AccentColor is ABGR) → "#rrggbb".
#[tauri::command]
fn get_accent() -> Option<String> {
    let v = reg_dword(r"HKCU\Software\Microsoft\Windows\DWM", "AccentColor")?;
    let (r, g, b) = (v & 0xFF, (v >> 8) & 0xFF, (v >> 16) & 0xFF);
    Some(format!("#{r:02x}{g:02x}{b:02x}"))
}

fn paths_from_argv(argv: &[String]) -> Vec<String> {
    if argv.len() < 2 {
        return vec![];
    }
    argv[2..]
        .iter()
        .filter(|a| !a.starts_with("--"))
        .cloned()
        .collect()
}

fn main() {
    let argv: Vec<String> = std::env::args().collect();
    let op = if argv.len() >= 2 { argv[1].clone() } else { String::new() };
    let title = ops::op_label(&op);
    let initial = paths_from_argv(&argv);

    // "Extract to…": first pick the destination with the native Windows folder picker; on cancel, exit silently without opening a window.
    // (Frontend D passes all archives in at once, so the picker is only shown once.)
    let mut extractto_dest: Option<String> = None;
    if op == "extractto" {
        if initial.is_empty() {
            return;
        }
        match rfd::FileDialog::new().set_title("wslFile").pick_folder() {
            Some(p) => extractto_dest = Some(p.to_string_lossy().into_owned()),
            None => return,
        }
    }

    // Whether to run as a "standalone window" (not attached to single-instance):
    //  - the --new flag is present (a parallel job spun off by a busy main instance)
    //  - extractto (frontend D passes all paths in one shot, so no coalescing is needed; also avoids a second instance re-showing the folder picker)
    let standalone = op == "extractto" || argv.iter().any(|a| a == "--new");

    // Instant operations that need no progress/confirmation: complete silently and never open a window (on success).
    // Only on failure do we fall through to the GUI below so the window can display the error.
    match op.as_str() {
        "copy" | "cut" => {
            if ops::clip_store(&initial, &op).is_ok() {
                return;
            }
        }
        "cppath" => {
            if ops::cppath(&initial).is_ok() {
                return;
            }
        }
        "shell" => {
            if ops::shell(&initial).is_ok() {
                return;
            }
        }
        _ => {}
    }

    let state = AppState {
        op: Mutex::new(op),
        title: Mutex::new(title),
        pending: Mutex::new(initial),
        cancel: Arc::new(AtomicBool::new(false)),
        confirm_tx: Arc::new(Mutex::new(None)),
        phase: AtomicU8::new(PH_DEBOUNCE),
        started: AtomicBool::new(false),
        extractto_dest: Mutex::new(extractto_dest),
    };

    let mut builder = tauri::Builder::default();
    if !standalone {
        builder = builder.plugin(tauri_plugin_single_instance::init(|app, argv, _cwd| {
            // Second instance and "still in debounce, same op" → coalesce the multi-selection into one job (e.g. compress multiple files into one archive).
            // Otherwise (busy / already finished / different op) → spawn a separate "standalone parallel window" (--new),
            // instead of ignoring it or hijacking the same window → multiple operations can run at once.
            let st = app.state::<AppState>();
            let new_op = argv.get(1).cloned().unwrap_or_default();
            let new_paths = paths_from_argv(&argv);
            let phase = st.phase.load(Ordering::SeqCst);
            let same = *st.op.lock().unwrap() == new_op;
            if phase == PH_DEBOUNCE && same {
                let mut pend = st.pending.lock().unwrap();
                for p in new_paths {
                    if !pend.contains(&p) {
                        pend.push(p);
                    }
                }
                let _ = app.emit("job:targets", pend.clone());
                if let Some(w) = app.get_webview_window("main") {
                    let _ = w.set_focus();
                }
            } else if let Ok(exe) = std::env::current_exe() {
                let mut c = std::process::Command::new(exe);
                c.arg(&new_op);
                for p in &new_paths {
                    c.arg(p);
                }
                c.arg("--new");
                let _ = c.spawn();
            }
        }));
    }
    builder
        .manage(state)
        .invoke_handler(tauri::generate_handler![
            get_job,
            cancel_op,
            respond_confirm,
            start_job,
            get_config,
            set_config,
            list_distros,
            get_theme,
            get_accent
        ])
        .run(tauri::generate_context!())
        .expect("failed to run tauri application");
}

/// Convert bash [wslfile:…] marker lines into the corresponding GUI events (shared by compress/extract/cleanup).
fn emit_log_marker(app: &tauri::AppHandle, s: String) {
    if s.trim() == "[wslfile:clipclear]" {
        ops::clip_clear();
    } else if let Some(rest) = s.strip_prefix("[wslfile:total] ") {
        if let Ok(t) = rest.trim().parse::<u64>() {
            let _ = app.emit("job:meta", serde_json::json!({ "total": t }));
        }
    } else if let Some(rest) = s.strip_prefix("[wslfile:stats] ") {
        let (mut i, mut o) = (0u64, 0u64);
        for tok in rest.split_whitespace() {
            if let Some(v) = tok.strip_prefix("in=") {
                i = v.parse().unwrap_or(0);
            } else if let Some(v) = tok.strip_prefix("out=") {
                o = v.parse().unwrap_or(0);
            }
        }
        let _ = app.emit("job:stats", serde_json::json!({ "inp": i, "out": o }));
    } else if let Some(rest) = s.strip_prefix("[wslfile:threads] ") {
        let (mut used, mut avail) = (0u32, 0u32);
        for tok in rest.split_whitespace() {
            if let Some(v) = tok.strip_prefix("used=") {
                used = v.parse().unwrap_or(0);
            } else if let Some(v) = tok.strip_prefix("avail=") {
                avail = v.parse().unwrap_or(0);
            }
        }
        let _ = app.emit("job:threads", serde_json::json!({ "used": used, "avail": avail }));
    } else if let Some(rest) = s.strip_prefix("[wslfile:cpu] ") {
        if let Ok(p) = rest.trim().parse::<u32>() {
            let _ = app.emit("job:cpu", serde_json::json!(p.min(100)));
        }
    } else if let Some(rest) = s.strip_prefix("[wslfile:phase] ") {
        let _ = app.emit("job:phase", serde_json::json!(rest.trim()));
    } else if let Some(rest) = s.strip_prefix("[wslfile:delitotal] ") {
        if let Ok(n) = rest.trim().parse::<u64>() {
            let _ = app.emit("job:delitotal", serde_json::json!(n));
        }
    } else if let Some(rest) = s.strip_prefix("[wslfile:delcount] ") {
        if let Ok(n) = rest.trim().parse::<u64>() {
            let _ = app.emit("job:delcount", serde_json::json!(n));
        }
    } else {
        let _ = app.emit("job:log", s);
    }
}

fn run_job(
    app: tauri::AppHandle,
    op: String,
    paths: Vec<String>,
    cancel: Arc<AtomicBool>,
    confirm_tx: Arc<Mutex<Option<Sender<bool>>>>,
) {
    let log = |s: String| {
        let _ = app.emit("job:log", s);
    };
    let done = |c: i32| {
        let _ = app.emit("job:done", c);
    };

    if op.is_empty() || paths.is_empty() {
        log("Use wslFile from the File Explorer right-click menu.".into());
        done(0);
        return;
    }

    let cfg = load_config();

    // Pre-check: if packages are missing, open a terminal for interactive install (can be disabled in settings). drvfs files use the configured driveDistro.
    if let Ok(distro0) = ops::resolve_distro(&paths) {
        let distro = distro0.or_else(|| {
            let d = cfg.drive_distro.trim();
            if d.is_empty() { None } else { Some(d.to_string()) }
        });
        let want = ops::needed_tools(&op, &paths);
        if !want.is_empty() {
            let missing = ops::missing_tools(&distro, &want);
            if !missing.is_empty() {
                if cfg.auto_install {
                    log(format!(
                        "Missing packages detected: {}. Opening a terminal to install — enter your sudo password in the popup…",
                        missing.join(" ")
                    ));
                    match ops::install_tools_interactive(&distro, &missing) {
                        Ok(0) => log("✅ Packages installed, continuing…".into()),
                        Ok(rc) => log(format!("Package install did not complete (rc={rc}); continuing with available tools/fallback…")),
                        Err(e) => log(format!("Could not open install terminal: {e}; continuing with fallback…")),
                    }
                } else {
                    log(format!(
                        "Missing packages: {} (auto-install disabled in settings); continuing with fallback…",
                        missing.join(" ")
                    ));
                }
            }
        }
    }

    // Force-delete requires confirmation in the GUI first
    if op == "rmforce" {
        let (tx, rx) = channel::<bool>();
        *confirm_tx.lock().unwrap() = Some(tx);
        let _ = app.emit("job:confirm", serde_json::json!({ "targets": paths }));
        let ok = rx.recv().unwrap_or(false);
        if !ok {
            log("Delete cancelled.".into());
            done(1);
            return;
        }
    }

    match op.as_str() {
        "copy" | "cut" => match ops::clip_store(&paths, &op) {
            Ok(n) => {
                let lbl = if op == "cut" { "Cut" } else { "Copied" };
                log(format!(
                    "{lbl} {n} item(s) to the WSL clipboard.\nTarget folder → right-click → wslFile → Paste (WSL)."
                ));
                done(0);
            }
            Err(e) => {
                log(format!("Error: {e}"));
                done(1);
            }
        },
        "cppath" => match ops::cppath(&paths) {
            Ok(s) => {
                log(format!("Copied Linux path to clipboard:\n{s}"));
                done(0);
            }
            Err(e) => {
                log(format!("Error: {e}"));
                done(1);
            }
        },
        "shell" => match ops::shell(&paths) {
            Ok(_) => {
                log("Opened WSL terminal.".into());
                done(0);
            }
            Err(e) => {
                log(format!("Error: {e}"));
                done(1);
            }
        },
        _ => {
            let plan_res = if op == "extractto" {
                match app.state::<AppState>().extractto_dest.lock().unwrap().clone() {
                    Some(d) => ops::plan_extract_to(&paths, &d),
                    None => Err("No destination folder selected.".into()),
                }
            } else {
                ops::plan_for(&op, &paths)
            };
            match plan_res {
            Ok(mut plan) => {
                // drvfs (C:\) paths have no distro → apply the configured driveDistro (if any).
                if plan.distro.is_none() {
                    let d = cfg.drive_distro.trim();
                    if !d.is_empty() {
                        plan.distro = Some(d.to_string());
                    }
                }
                let app2 = app.clone();
                let code = execute(&plan, cancel, move |ev| match ev {
                    OpEvent::Log(s) => emit_log_marker(&app2, s),
                    OpEvent::Progress(p) => {
                        let _ = app2.emit("job:progress", p);
                    }
                    OpEvent::Done(c) => {
                        let _ = app2.emit("job:done", c);
                    }
                });
                // Cancel (code 130): first run the "with progress" temp cleanup (taskkill /F kills too fast for the bash trap to fire),
                // then emit the final Done(130). On cancel, run.rs deliberately does not emit Done, leaving it to be emitted here after cleanup.
                if code == 130 {
                    if let Some(cp) = ops::cleanup_plan(&plan.distro, &op, &plan.args, std::process::id()) {
                        let app3 = app.clone();
                        let nocancel = Arc::new(AtomicBool::new(false));
                        execute(&cp, nocancel, move |ev| match ev {
                            OpEvent::Log(s) => emit_log_marker(&app3, s),
                            OpEvent::Progress(p) => {
                                let _ = app3.emit("job:progress", p);
                            }
                            OpEvent::Done(_) => {}
                        });
                    }
                    let _ = app.emit("job:done", 130);
                }
            }
            Err(e) => {
                log(format!("Error: {e}"));
                done(1);
            }
            }
        }
    }
}
