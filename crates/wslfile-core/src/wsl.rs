//! Thin wrapper for interacting with `wsl.exe`.
//!
//! Key points:
//! - Always set `WSL_UTF8=1`, otherwise wsl.exe's stdout is garbled UTF-16LE.
//! - User input such as paths always goes through **bash positional
//!   parameters** (`$1`, `$2`, …), with the call form
//!   `wsl -d <d> -e bash -lc '<script>' _ <arg1> <arg2> ...`,
//!   avoiding the multi-layer quoting disaster of registry→cmd→wsl→bash.

use crate::Result;
use std::process::{Command, Stdio};

fn base_command(distro: &Option<String>) -> Command {
    let mut cmd = Command::new("wsl.exe");
    cmd.env("WSL_UTF8", "1");
    if let Some(d) = distro {
        cmd.arg("-d").arg(d);
    }
    cmd
}

/// Run `bash -lc <script> _ <args...>`, inheriting stdio directly (streamed to the current console).
/// Returns the exit code.
pub fn run_bash(distro: &Option<String>, script: &str, args: &[String]) -> Result<i32> {
    let mut cmd = base_command(distro);
    cmd.arg("-e").arg("bash").arg("-lc").arg(script).arg("_");
    for a in args {
        cmd.arg(a);
    }
    let status = cmd.status()?;
    Ok(status.code().unwrap_or(-1))
}

/// Same as `run_bash`, but captures stdout (returned trimmed); stderr is still inherited.
pub fn run_bash_capture(
    distro: &Option<String>,
    script: &str,
    args: &[String],
) -> Result<(i32, String)> {
    let mut cmd = base_command(distro);
    cmd.arg("-e").arg("bash").arg("-lc").arg(script).arg("_");
    for a in args {
        cmd.arg(a);
    }
    cmd.stdout(Stdio::piped());
    let out = cmd.output()?;
    let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
    Ok((out.status.code().unwrap_or(-1), s))
}
