//! wslfile — thin CLI for testing / scripting / headless use (shares wslfile-core with the GUI).
//!
//! Usage: wslfile <op> [--yes] <path...>
//! ops: resolve | targz | tarzst | tarxz | extract | rmforce | chmodx | cppath | shell

use std::io::{self, BufRead, Write};
use std::process::exit;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use wslfile_core::ops;
use wslfile_core::run::{execute, OpEvent};

fn main() {
    let argv: Vec<String> = std::env::args().collect();
    if argv.len() < 2 {
        usage();
        exit(2);
    }
    let op = argv[1].clone();

    let mut yes = false;
    let mut paths: Vec<String> = Vec::new();
    for a in &argv[2..] {
        match a.as_str() {
            "--yes" | "-y" => yes = true,
            "-h" | "--help" => {
                usage();
                exit(0);
            }
            _ => paths.push(a.clone()),
        }
    }

    match op.as_str() {
        "resolve" => {
            for p in &paths {
                match wslfile_core::classify(p) {
                    Ok(r) => println!(
                        "{p}\n  distro = {:?}\n  origin = {:?}\n  linux  = {}",
                        r.distro, r.origin, r.linux_path
                    ),
                    Err(e) => println!("{p}\n  ERROR: {e}"),
                }
            }
            exit(0);
        }
        "deps" => {
            // Debug: wslfile deps <op> <path...> — only prints the required/missing packages, does not install
            if paths.is_empty() {
                eprintln!("Usage: wslfile deps <op> <path...>");
                exit(2);
            }
            let subop = paths[0].clone();
            let subpaths = paths[1..].to_vec();
            let want = ops::needed_tools(&subop, &subpaths);
            println!("op={subop}\nrequired tools: {:?}", want);
            match ops::resolve_distro(&subpaths) {
                Ok(distro) => {
                    println!("distro: {:?}", distro);
                    println!("missing tools: {:?}", ops::missing_tools(&distro, &want));
                }
                Err(e) => println!("resolve_distro error: {e}"),
            }
            exit(0);
        }
        "copy" | "cut" => match ops::clip_store(&paths, &op) {
            Ok(n) => {
                let lbl = if op == "cut" { "Cut" } else { "Copied" };
                eprintln!("[wslFile] {lbl} {n} item(s) to the WSL clipboard");
                exit(0);
            }
            Err(e) => fail(e),
        },
        "cppath" => match ops::cppath(&paths) {
            Ok(s) => {
                eprintln!("[wslFile] Copied Linux path to clipboard:\n{s}");
                exit(0);
            }
            Err(e) => fail(e),
        },
        "shell" => match ops::shell(&paths) {
            Ok(c) => exit(c),
            Err(e) => fail(e),
        },
        "rmforce" => {
            if !yes && !confirm_delete(&paths) {
                eprintln!("[wslFile] Cancelled");
                exit(1);
            }
            run_streaming("rmforce", &paths);
        }
        "targz" | "tarzst" | "tarzstfast" | "tarzstmax" | "tarxz" | "extract" | "chmodx"
        | "paste" => run_streaming(&op, &paths),
        other => {
            eprintln!("[wslFile] Unknown op: {other}\n");
            usage();
            exit(2);
        }
    }
}

fn run_streaming(op: &str, paths: &[String]) -> ! {
    // Pre-check: if packages are missing, open a terminal for interactive install (requires sudo password)
    if let Ok(distro) = ops::resolve_distro(paths) {
        let want = ops::needed_tools(op, paths);
        if !want.is_empty() {
            let missing = ops::missing_tools(&distro, &want);
            if !missing.is_empty() {
                eprintln!(
                    "[wslFile] Missing packages: {}; opening a terminal to install (enter your sudo password in the popup)…",
                    missing.join(" ")
                );
                let _ = ops::install_tools_interactive(&distro, &missing);
            }
        }
    }
    match ops::plan_for(op, paths) {
        Ok(plan) => {
            let cancel = Arc::new(AtomicBool::new(false));
            let code = execute(&plan, cancel, |ev| match ev {
                OpEvent::Log(s) => {
                    if s.trim() == "[wslfile:clipclear]" {
                        ops::clip_clear();
                    } else {
                        eprintln!("{s}");
                    }
                }
                OpEvent::Progress(p) => {
                    eprint!("\r[{p:>3}%]");
                    let _ = io::stderr().flush();
                }
                OpEvent::Done(_) => eprintln!(),
            });
            exit(code);
        }
        Err(e) => fail(e),
    }
}

fn fail(e: Box<dyn std::error::Error>) -> ! {
    eprintln!("[wslFile] Error: {e}");
    exit(1);
}

fn usage() {
    eprintln!(
        "Usage: wslfile <op> [--yes] <path...>\n\
         ops: resolve targz tarzst tarxz extract rmforce chmodx cppath shell"
    );
}

fn confirm_delete(paths: &[String]) -> bool {
    eprintln!("⚠ About to force-delete the following {} item(s) (including symlinks; cannot be undone):", paths.len());
    for p in paths.iter().take(10) {
        eprintln!("   {p}");
    }
    if paths.len() > 10 {
        eprintln!("   …({} total)", paths.len());
    }
    eprint!("Delete? type y to confirm: ");
    io::stderr().flush().ok();
    let mut line = String::new();
    io::stdin().lock().read_line(&mut line).ok();
    line.trim().eq_ignore_ascii_case("y")
}
