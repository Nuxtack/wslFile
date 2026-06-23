//! Per-file operations: build an execution Plan or run directly (cppath / shell).
//!
//! Streaming operations (compress/extract/delete/chmod) return a `Plan`, handed to
//! `run::execute` to stream progress; cppath (copy path → clipboard) and shell
//! (open terminal) are direct Windows-side actions that need no streaming.
//!
//! Note: since WSL has no passwordless sudo by default, missing packages are
//! installed via `sudo -n` (non-interactive); if that fails we print a clear
//! manual command and walk down the fallback chain to the next format (decision 4).

use crate::path::{classify, split_parent_base, Resolved};
use crate::run::Plan;
use crate::wsl::run_bash_capture;
use crate::Result;
use std::path::{Path, PathBuf};

/// Resolve all input paths and ensure they belong to the same distro context (v1 limit).
fn resolve_all(paths: &[String]) -> Result<(Option<String>, Vec<Resolved>)> {
    if paths.is_empty() {
        return Err("No input path".into());
    }
    let resolved: Vec<Resolved> = paths.iter().map(|p| classify(p)).collect::<Result<Vec<_>>>()?;
    let first = resolved[0].distro.clone();
    if resolved.iter().any(|r| r.distro != first) {
        return Err("Selected items span different distros or mix drive/WSL; not supported in one go (v1).".into());
    }
    Ok((first, resolved))
}

/// i18n key for the operation (the GUI localizes the window title via `title.<key>`).
pub fn op_label(op: &str) -> String {
    if op.is_empty() {
        "empty".to_string()
    } else {
        op.to_string()
    }
}

/// Return the distro shared by these paths (None = default distro).
pub fn resolve_distro(paths: &[String]) -> Result<Option<String>> {
    let (d, _) = resolve_all(paths)?;
    Ok(d)
}

/// Linux tools this operation "would like to have" (for best speed/progress/format).
pub fn needed_tools(op: &str, paths: &[String]) -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    match op {
        "targz" => v.push("pigz".into()),
        "tarzst" | "tarzstfast" | "tarzstmax" => v.push("zstd".into()),
        "tarxz" => v.push("xz".into()),
        "extract" | "extractto" => {
            for p in paths {
                let lp = p.to_ascii_lowercase();
                if lp.ends_with(".zst") {
                    v.push("zstd".into());
                }
                if lp.ends_with(".zip") {
                    v.push("unzip".into());
                }
                if lp.ends_with(".xz") {
                    v.push("xz".into());
                }
                if lp.ends_with(".bz2") {
                    v.push("bzip2".into());
                }
            }
        }
        "paste" => {} // pv added below
        _ => return v,
    }
    // pv is used to display percentage progress
    if matches!(
        op,
        "targz" | "tarzst" | "tarzstfast" | "tarzstmax" | "tarxz" | "extract" | "extractto" | "paste"
    ) {
        v.push("pv".into());
    }
    v.sort();
    v.dedup();
    v
}

/// Within the given distro, return which of `tools` are not yet installed (not found by command -v).
pub fn missing_tools(distro: &Option<String>, tools: &[String]) -> Vec<String> {
    if tools.is_empty() {
        return vec![];
    }
    let script = "for t in \"$@\"; do command -v \"$t\" >/dev/null 2>&1 || printf '%s\\n' \"$t\"; done";
    match run_bash_capture(distro, script, tools) {
        Ok((_, out)) => out
            .lines()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect(),
        Err(_) => vec![],
    }
}

/// Open a visible WSL terminal window to interactively install missing packages (so the user can type the sudo password), and wait for completion.
pub fn install_tools_interactive(distro: &Option<String>, tools: &[String]) -> Result<i32> {
    // command name → apt package name (differ in a few cases)
    let pkgs: Vec<String> = tools
        .iter()
        .map(|t| match t.as_str() {
            "xz" => "xz-utils".to_string(),
            other => other.to_string(),
        })
        .collect();
    let list = pkgs.join(" ");
    let script = format!(
        "echo '====== wslFile: installing required packages ======'; \
         echo 'Installing: {list}'; echo; \
         sudo apt-get update && sudo apt-get install -y {list}; rc=$?; echo; \
         if [ \"$rc\" -eq 0 ]; then echo '✅ Installed. Closing in 3s…'; sleep 3; \
         else echo \"❌ Install failed (rc=$rc). Check network/permissions and retry. Press Enter to close.\"; read _; fi; \
         exit $rc"
    );

    use std::os::windows::process::CommandExt;
    use std::process::Command;
    const CREATE_NEW_CONSOLE: u32 = 0x0000_0010;
    let mut c = Command::new("wsl.exe");
    c.creation_flags(CREATE_NEW_CONSOLE);
    c.env("WSL_UTF8", "1");
    if let Some(d) = distro {
        c.arg("-d").arg(d);
    }
    c.arg("-e").arg("bash").arg("-lc").arg(&script);
    let st = c.spawn()?.wait()?;
    Ok(st.code().unwrap_or(-1))
}

/// Build an execution plan for streaming operations.
pub fn plan_for(op: &str, paths: &[String]) -> Result<Plan> {
    let (distro, items) = resolve_all(paths)?;
    let title = op_label(op);

    match op {
        "targz" | "tarzst" | "tarzstfast" | "tarzstmax" | "tarxz" => {
            let fmt = match op {
                "targz" => "gz",
                "tarzst" => "zst",
                "tarzstfast" => "zstfast",
                "tarzstmax" => "zstmax",
                _ => "xz",
            };
            let (parent0, _) = split_parent_base(&items[0].linux_path);
            let mut bases = Vec::with_capacity(items.len());
            for it in &items {
                let (par, base) = split_parent_base(&it.linux_path);
                if par != parent0 {
                    return Err("Multi-selected items are not in the same folder; compression needs one parent folder (v1).".into());
                }
                bases.push(base);
            }
            let stem = if items.len() == 1 {
                bases[0].clone()
            } else {
                let (_, pb) = split_parent_base(&parent0);
                pb
            };
            let mut args = vec![fmt.to_string(), parent0, stem];
            args.extend(bases);
            Ok(Plan { distro, script: COMPRESS_SH.to_string(), args, has_progress: true, title })
        }
        "extract" => {
            let args = items.iter().map(|i| i.linux_path.clone()).collect();
            Ok(Plan { distro, script: EXTRACT_SH.to_string(), args, has_progress: true, title })
        }
        "rmforce" => {
            let args = items.iter().map(|i| i.linux_path.clone()).collect();
            Ok(Plan { distro, script: RMFORCE_SH.to_string(), args, has_progress: false, title })
        }
        "chmodx" => {
            let args = items.iter().map(|i| i.linux_path.clone()).collect();
            Ok(Plan { distro, script: CHMODX_SH.to_string(), args, has_progress: false, title })
        }
        "paste" => {
            let clip = clip_read()?;
            let dest = classify(&paths[0])?;
            let (src_parent, _) = split_parent_base(&clip.items[0]);
            let mut bases = Vec::with_capacity(clip.items.len());
            for it in &clip.items {
                let (par, b) = split_parent_base(it);
                if par != src_parent {
                    return Err("Source items are not in the same folder; paste needs one source parent (v1).".into());
                }
                bases.push(b);
            }
            // Cross-distro check: both ends are real WSL filesystems and the distros differ
            let cross =
                clip.distro.is_some() && dest.distro.is_some() && clip.distro != dest.distro;
            let (run_distro, kind, bdistro) = if cross {
                (clip.distro.clone(), "cross", dest.distro.clone().unwrap_or_default())
            } else {
                (clip.distro.clone().or(dest.distro.clone()), "local", String::new())
            };
            let title = if clip.op == "cut" {
                "Paste (move)".to_string()
            } else {
                "Paste (copy)".to_string()
            };
            let mut args = vec![
                clip.op.clone(),
                kind.to_string(),
                bdistro,
                dest.linux_path.clone(),
                src_parent,
            ];
            args.extend(bases);
            Ok(Plan { distro: run_distro, script: PASTE_SH.to_string(), args, has_progress: true, title })
        }
        other => Err(format!("plan_for: unsupported op: {other}").into()),
    }
}

/// Copy as a Linux path → Windows clipboard (clip.exe). Returns the copied string.
pub fn cppath(paths: &[String]) -> Result<String> {
    let (_distro, items) = resolve_all(paths)?;
    let joined = items
        .iter()
        .map(|i| {
            if i.linux_path.contains(' ') {
                format!("\"{}\"", i.linux_path)
            } else {
                i.linux_path.clone()
            }
        })
        .collect::<Vec<_>>()
        .join("\r\n");

    use std::io::Write;
    use std::process::{Command, Stdio};
    let mut child = Command::new("clip.exe").stdin(Stdio::piped()).spawn()?;
    child.stdin.as_mut().ok_or("Failed to write to clip.exe stdin")?.write_all(joined.as_bytes())?;
    child.wait()?;
    Ok(joined)
}

/// Open a new WSL terminal window at the target location (CREATE_NEW_CONSOLE, no dependency on Windows Terminal).
pub fn shell(paths: &[String]) -> Result<i32> {
    let (distro, items) = resolve_all(paths)?;
    let target = items[0].linux_path.clone();
    let (_rc, dir) = run_bash_capture(
        &distro,
        "if [ -d \"$1\" ]; then printf '%s' \"$1\"; else dirname -- \"$1\"; fi",
        &[target],
    )?;
    let dir = if dir.is_empty() { "~".to_string() } else { dir };

    use std::os::windows::process::CommandExt;
    use std::process::Command;
    const CREATE_NEW_CONSOLE: u32 = 0x0000_0010;
    let mut c = Command::new("wsl.exe");
    c.creation_flags(CREATE_NEW_CONSOLE);
    if let Some(d) = &distro {
        c.arg("-d").arg(d);
    }
    c.arg("--cd").arg(&dir);
    c.spawn()?;
    Ok(0)
}

// ---------------------------------------------------------------------------
// Copy / Cut / Paste (WSL clipboard)
// ---------------------------------------------------------------------------

fn clip_path() -> Result<PathBuf> {
    let base = std::env::var_os("LOCALAPPDATA").ok_or("%LOCALAPPDATA% not found")?;
    Ok(Path::new(&base).join("wslFile").join("clipboard"))
}

struct Clip {
    op: String,
    distro: Option<String>,
    items: Vec<String>,
}

fn clip_read() -> Result<Clip> {
    let p = clip_path()?;
    let s = std::fs::read_to_string(&p)
        .map_err(|_| "Clipboard is empty. Use Copy (WSL) or Cut (WSL) first.")?;
    let mut it = s.lines();
    let op = it.next().unwrap_or("").trim().to_string();
    let d = it.next().unwrap_or("").trim().to_string();
    let distro = if d.is_empty() { None } else { Some(d) };
    let items: Vec<String> = it.map(|l| l.to_string()).filter(|l| !l.is_empty()).collect();
    if op.is_empty() || items.is_empty() {
        return Err("Clipboard is empty. Use Copy (WSL) or Cut (WSL) first.".into());
    }
    Ok(Clip { op, distro, items })
}

/// Store the selected items in the WSL clipboard (op = "copy" or "cut"). Returns the item count and whether it was a cut.
pub fn clip_store(paths: &[String], op: &str) -> Result<usize> {
    let (distro, items) = resolve_all(paths)?;
    let p = clip_path()?;
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d)?;
    }
    let mut s = String::new();
    s.push_str(op);
    s.push('\n');
    s.push_str(distro.as_deref().unwrap_or(""));
    s.push('\n');
    for it in &items {
        s.push_str(&it.linux_path);
        s.push('\n');
    }
    std::fs::write(&p, s)?;
    Ok(items.len())
}

/// Clear the clipboard (called after a successful cut+paste).
pub fn clip_clear() {
    if let Ok(p) = clip_path() {
        let _ = std::fs::remove_file(p);
    }
}

// ---------------------------------------------------------------------------
// Linux-side bash scripts (paths passed as positional args, avoiding quoting disasters)
// ---------------------------------------------------------------------------

// Compress: try a multi-threaded compressor based on fmt; missing tools are auto-installed via sudo -n, falling back if that fails.
// Progress: if pv is present, `tar | pv -n | compressor`; pv prints an integer percentage to stderr.
// Args: $1=fmt(gz|zst|xz)  $2=parent dir  $3=stem  $4..=base names
const COMPRESS_SH: &str = r#"
set -u
set -o pipefail
__cpu_sampler(){
  local cpu u n s idle iow irq sq st cur_i cur_t dt di pt=0 pi=0
  while :; do
    read -r cpu u n s idle iow irq sq st _ < /proc/stat
    cur_i=$(( idle + iow )); cur_t=$(( u+n+s+idle+iow+irq+sq+st ))
    if [ "$pt" -ne 0 ]; then
      dt=$(( cur_t - pt )); di=$(( cur_i - pi ))
      [ "$dt" -gt 0 ] && echo "[wslfile:cpu] $(( (100*(dt-di))/dt ))" 1>&2
    fi
    pt=$cur_t; pi=$cur_i
    sleep 0.5
  done
}
__cpu_sampler & __CPU_PID=$!
trap 'kill $__CPU_PID 2>/dev/null' EXIT
fmt="$1"; parent="$2"; stem="$3"; shift 3

have(){ command -v "$1" >/dev/null 2>&1; }
ensure(){
  have "$1" && return 0
  echo "[wslFile] '$1' not installed, auto-installing…" 1>&2
  if sudo -n apt-get install -y "$1" >/dev/null 2>&1; then return 0; fi
  echo "[wslFile] Cannot auto-install '$1' (WSL needs a sudo password). Run in WSL: sudo apt-get install -y $1" 1>&2
  return 1
}

prog=""; ext=""
zprog=""
case "$fmt" in
  zstfast) zprog="zstd -T0 -12";;
  zst)     zprog="zstd -T0 -19";;
  zstmax)  zprog="zstd -T0 -19 --long=27";;
esac
case "$fmt" in
  zst|zstfast|zstmax)
    if   ensure zstd; then prog="$zprog"; ext="tar.zst"
    elif ensure xz;   then echo "[wslFile] Falling back to .tar.xz" 1>&2; prog="xz -6 -T0"; ext="tar.xz"
    elif ensure pigz; then echo "[wslFile] Falling back to .tar.gz" 1>&2; prog="pigz -6";   ext="tar.gz"
    else prog="gzip"; ext="tar.gz"; fi ;;
  xz)
    if   ensure xz;   then prog="xz -6 -T0"; ext="tar.xz"
    elif ensure pigz; then echo "[wslFile] Falling back to .tar.gz" 1>&2; prog="pigz -6"; ext="tar.gz"
    else prog="gzip"; ext="tar.gz"; fi ;;
  *)
    if have pigz; then prog="pigz -6"; ext="tar.gz"
    else prog="gzip"; ext="tar.gz"; fi ;;
esac

# Report the thread count (multi-threaded compressors saturate all cores; plain gzip is single-threaded)
NPROC=$(nproc 2>/dev/null || echo 1)
case "$prog" in zstd*|pigz*|xz*) used=$NPROC;; *) used=1;; esac
echo "[wslfile:threads] used=$used avail=$NPROC" 1>&2

# pv (progress, optional)
PV=""
if have pv; then PV="pv -n -i 0.5"
elif sudo -n apt-get install -y pv >/dev/null 2>&1; then PV="pv -n -i 0.5"; fi

cd "$parent" || { echo "[wslFile] Cannot enter: $parent" 1>&2; exit 1; }
out="$stem.$ext"
if [ -e "$out" ]; then n=1; while [ -e "$stem ($n).$ext" ]; do n=$((n+1)); done; out="$stem ($n).$ext"; fi
trap 'rm -f -- "$out" 2>/dev/null' INT TERM
echo "[wslFile] Preparing: calculating total size…" 1>&2
total=$(du -sb -c -- "$@" 2>/dev/null | tail -1 | cut -f1)
[ -n "$total" ] && echo "[wslfile:total] $total" 1>&2
echo "[wslFile] Compressing → $parent/$out  ($prog)" 1>&2
if [ -n "$PV" ] && [ -n "$total" ] && [ "$total" -gt 0 ] 2>/dev/null; then
  tar -cf - -- "$@" | $PV -s "$total" | $prog > "$out"
else
  tar -cf - -- "$@" | $prog > "$out"
fi
rc=$?
if [ $rc -ne 0 ]; then
  rm -f -- "$out"; echo "[wslFile] Compression failed (rc=$rc), partial file removed" 1>&2
else
  comp=$(stat -c%s -- "$out" 2>/dev/null)
  echo "[wslfile:stats] in=${total:-0} out=${comp:-0}" 1>&2
  echo "[wslFile] ✅ Done:$parent/$out" 1>&2
fi
exit $rc
"#;

// Extract: measure read progress with pv (tar auto-detects compression from stdin); without pv, use tar -xv to show activity.
// Smart-flatten: extract into a temp dir first; if there is a single top-level directory, move it straight out (no extra nesting);
// only wrap in one layer when there are multiple top-level entries (guards against tar bombs). A raw single file extracts straight alongside.
/// "Extract to…": extract into the destination folder the user picks via the native Windows picker.
pub fn plan_extract_to(paths: &[String], dest_win: &str) -> Result<Plan> {
    let (arc_distro, items) = resolve_all(paths)?;
    let dest = classify(dest_win)?;
    // Run distro: both ends are WSL and differ → not supported in v1; otherwise pick the non-default end.
    let run_distro = match (&arc_distro, &dest.distro) {
        (Some(a), Some(b)) if a != b => {
            return Err("Extract-to across different WSL distros is not supported yet (choose a local drive or the same distro).".into());
        }
        (Some(a), _) => Some(a.clone()),
        (None, d) => d.clone(),
    };
    let mut args = vec![dest.linux_path.clone()];
    args.extend(items.iter().map(|i| i.linux_path.clone()));
    Ok(Plan {
        distro: run_distro,
        script: EXTRACTTO_SH.to_string(),
        args,
        has_progress: true,
        title: op_label("extractto"),
    })
}

/// Build a "clean up extraction temp dirs" execution plan (run after cancel, streaming delete progress delitotal/delcount).
/// `args` are the original Plan's positional args: extract→each archive path; extractto→[dest, archives…].
/// Returns None if there is no temp to clean (or this is not an extract-type op).
pub fn cleanup_plan(distro: &Option<String>, op: &str, args: &[String], pid: u32) -> Option<Plan> {
    let dirs: Vec<String> = match op {
        "extractto" => args.first().cloned().into_iter().collect(), // temp lives inside dest
        "extract" => {
            let mut d: Vec<String> = args.iter().map(|a| split_parent_base(a).0).collect();
            d.sort();
            d.dedup();
            d
        }
        _ => return None,
    };
    if dirs.is_empty() {
        return None;
    }
    // CLEANUP_SH args: $1=PID (only clean temp dirs named for this process, so parallel jobs don't interfere), the rest=parent dirs.
    let mut a = vec![pid.to_string()];
    a.extend(dirs);
    Some(Plan {
        distro: distro.clone(),
        script: CLEANUP_SH.to_string(),
        args: a,
        has_progress: false,
        title: "cleanup".to_string(),
    })
}

// Clean up leftover extraction temp dirs (.wslfile-extract.*), with delete progress (like RMFORCE: count + parallel delete).
// Args = the parent dirs to scan; within them, .wslfile-extract.* is expanded into the actual deletion targets.
const CLEANUP_SH: &str = r#"
set -u
P=128
PID="$1"; shift
targets=()
for d in "$@"; do
  for t in "$d"/.wslfile-extract."$PID".*; do
    [ -e "$t" ] && targets+=("$t")
  done
done
if [ "${#targets[@]}" -eq 0 ]; then echo "[wslFile] No leftover temp to clean." 1>&2; exit 0; fi
echo "[wslfile:phase] counting" 1>&2
total=0
for t in "${targets[@]}"; do
  n=$(find "$t" -mindepth 1 ! -type d 2>/dev/null | wc -l); total=$((total+n))
done
echo "[wslfile:delitotal] $total" 1>&2
echo "[wslfile:phase] cleaning" 1>&2
rc=0
for t in "${targets[@]}"; do
  echo "[wslFile] Cleaning leftover temp: $t" 1>&2
  find "$t" -mindepth 1 ! -type d -print0 2>/dev/null \
    | xargs -0 -r -n 256 -P "$P" sh -c 'k=$#; rm -f "$@" 2>/dev/null; echo "[wslfile:delcount] $k" 1>&2' _
  rm -rf -- "$t" 2>/dev/null || rc=$?
done
[ $rc -eq 0 ] && echo "[wslFile] ✅ Temp cleaned" 1>&2
exit $rc
"#;

// Extract to a given destination: same as EXTRACT_SH, but the output dir is fixed to the first arg $DEST (instead of alongside the file).
const EXTRACTTO_SH: &str = r#"
set -u
set -o pipefail
have(){ command -v "$1" >/dev/null 2>&1; }
__cpu_sampler(){
  local cpu u n s idle iow irq sq st cur_i cur_t dt di pt=0 pi=0
  while :; do
    read -r cpu u n s idle iow irq sq st _ < /proc/stat
    cur_i=$(( idle + iow )); cur_t=$(( u+n+s+idle+iow+irq+sq+st ))
    if [ "$pt" -ne 0 ]; then
      dt=$(( cur_t - pt )); di=$(( cur_i - pi ))
      [ "$dt" -gt 0 ] && echo "[wslfile:cpu] $(( (100*(dt-di))/dt ))" 1>&2
    fi
    pt=$cur_t; pi=$cur_i
    sleep 0.5
  done
}
__cpu_sampler & __CPU_PID=$!
trap 'kill $__CPU_PID 2>/dev/null' EXIT

PV=""
if have pv; then PV=1; elif sudo -n apt-get install -y pv >/dev/null 2>&1; then PV=1; fi

DEST="$1"; shift
mkdir -p -- "$DEST" || { echo "[wslFile] Cannot create destination directory: $DEST" 1>&2; exit 1; }

free_name(){
  local d="$1" b="$2" n
  if [ ! -e "$d/$b" ]; then printf '%s' "$d/$b"; return; fi
  n=1; while [ -e "$d/$b ($n)" ]; do n=$((n+1)); done; printf '%s' "$d/$b ($n)"
}

rc=0
for arc in "$@"; do
  dir="$DEST"; base=$(basename -- "$arc")
  find "$dir" -maxdepth 1 -name '.wslfile-extract.*' -mmin +60 -exec rm -rf {} + 2>/dev/null   # remove stale (>60min) orphan temp dirs, leaving in-flight ones alone
  kind=tar; dec=""; tcat="cat"
  case "$base" in
    *.tar.gz)  stem="${base%.tar.gz}";  tcat="gzip -dc";;
    *.tgz)     stem="${base%.tgz}";     tcat="gzip -dc";;
    *.tar.zst) stem="${base%.tar.zst}"; tcat="zstd -dc";;
    *.tar.xz)  stem="${base%.tar.xz}";  tcat="xz -dc";;
    *.tar.bz2) stem="${base%.tar.bz2}"; tcat="bzip2 -dc";;
    *.tar)     stem="${base%.tar}";     tcat="cat";;
    *.zip)     stem="${base%.zip}";   kind=zip;;
    *.gz)      stem="${base%.gz}";    kind=raw; dec="gzip -dc";;
    *.xz)      stem="${base%.xz}";    kind=raw; dec="xz -dc";;
    *.zst)     stem="${base%.zst}";   kind=raw; dec="zstd -dc";;
    *)         echo "[wslFile] Unknown archive format: $base" 1>&2; rc=2; continue;;
  esac

  case "$base" in
    *.zst) have zstd  || sudo -n apt-get install -y zstd  >/dev/null 2>&1 || { echo "[wslFile] Needs zstd: sudo apt-get install -y zstd" 1>&2; rc=3; continue; };;
    *.zip) have unzip || sudo -n apt-get install -y unzip >/dev/null 2>&1 || { echo "[wslFile] Needs unzip: sudo apt-get install -y unzip" 1>&2; rc=3; continue; };;
  esac

  size=$(stat -c%s -- "$arc" 2>/dev/null)
  [ -n "$size" ] && echo "[wslfile:total] $size" 1>&2
  echo "[wslfile:threads] used=1 avail=$(nproc 2>/dev/null || echo 1)" 1>&2
  echo "[wslFile] Extracting: $base → $DEST" 1>&2

  if [ "$kind" = raw ]; then
    final=$(free_name "$dir" "$stem")
    if [ -n "$PV" ] && [ -n "$size" ]; then pv -n -s "$size" "$arc" | $dec > "$final"; rc=$?
    else $dec -- "$arc" > "$final"; rc=$?; fi
    if [ $rc -eq 0 ]; then
      outsz=$(stat -c%s -- "$final" 2>/dev/null)
      echo "[wslfile:stats] in=${size:-0} out=${outsz:-0}" 1>&2
      echo "[wslFile] ✅ Done:$final" 1>&2
    else echo "[wslFile] Extraction failed (rc=$rc)" 1>&2; rm -f -- "$final"; fi
    continue
  fi

  tmp="$dir/.wslfile-extract.${WSLFILE_PID:-$$}.$RANDOM"
  mkdir -p -- "$tmp" || { rc=1; continue; }
  if [ "$kind" = zip ]; then
    unzip -q -- "$arc" -d "$tmp"; rc=$?
  else
    if [ -n "$PV" ] && [ -n "$size" ]; then
      pv -n -s "$size" "$arc" | $tcat | tar -x -C "$tmp"; rc=$?
    else
      tar -x --checkpoint=50000 "--checkpoint-action=echo=[wslFile] Extracting… (install pv in WSL for a progress bar)" -C "$tmp" -f "$arc"; rc=$?
    fi
  fi
  if [ $rc -ne 0 ]; then
    echo "[wslFile] ⚠ Extraction incomplete (rc=$rc). The archive is likely incomplete or corrupt." 1>&2
    if [ -n "$(ls -A "$tmp" 2>/dev/null)" ]; then
      pfinal=$(free_name "$dir" "$stem (incomplete)")
      if mv -- "$tmp" "$pfinal" 2>/dev/null; then echo "[wslFile] Recoverable partial content kept at: $pfinal" 1>&2; else rm -rf -- "$tmp"; fi
    else rm -rf -- "$tmp"; fi
    continue
  fi

  shopt -s dotglob nullglob
  entries=("$tmp"/*)
  shopt -u dotglob nullglob
  if [ "${#entries[@]}" -eq 1 ] && [ -d "${entries[0]}" ]; then
    name=$(basename -- "${entries[0]}")
    final=$(free_name "$dir" "$name")
    mv -- "${entries[0]}" "$final" && rmdir -- "$tmp"
  else
    final=$(free_name "$dir" "$stem")
    mv -- "$tmp" "$final"
  fi
  echo "[wslfile:stats] in=${size:-0} out=0" 1>&2
  echo "[wslFile] ✅ Done:$final" 1>&2
done
exit $rc
"#;

const EXTRACT_SH: &str = r#"
set -u
set -o pipefail
have(){ command -v "$1" >/dev/null 2>&1; }
__cpu_sampler(){
  local cpu u n s idle iow irq sq st cur_i cur_t dt di pt=0 pi=0
  while :; do
    read -r cpu u n s idle iow irq sq st _ < /proc/stat
    cur_i=$(( idle + iow )); cur_t=$(( u+n+s+idle+iow+irq+sq+st ))
    if [ "$pt" -ne 0 ]; then
      dt=$(( cur_t - pt )); di=$(( cur_i - pi ))
      [ "$dt" -gt 0 ] && echo "[wslfile:cpu] $(( (100*(dt-di))/dt ))" 1>&2
    fi
    pt=$cur_t; pi=$cur_i
    sleep 0.5
  done
}
__cpu_sampler & __CPU_PID=$!
trap 'kill $__CPU_PID 2>/dev/null' EXIT

PV=""
if have pv; then PV=1; elif sudo -n apt-get install -y pv >/dev/null 2>&1; then PV=1; fi

free_name(){ # $1=dir $2=base → print a non-conflicting full path
  local d="$1" b="$2" n
  if [ ! -e "$d/$b" ]; then printf '%s' "$d/$b"; return; fi
  n=1; while [ -e "$d/$b ($n)" ]; do n=$((n+1)); done; printf '%s' "$d/$b ($n)"
}

rc=0
for arc in "$@"; do
  dir=$(dirname -- "$arc"); base=$(basename -- "$arc")
  find "$dir" -maxdepth 1 -name '.wslfile-extract.*' -mmin +60 -exec rm -rf {} + 2>/dev/null   # remove stale (>60min) orphan temp dirs, leaving in-flight ones alone
  kind=tar; dec=""; tcat="cat"
  case "$base" in
    *.tar.gz)  stem="${base%.tar.gz}";  tcat="gzip -dc";;
    *.tgz)     stem="${base%.tgz}";     tcat="gzip -dc";;
    *.tar.zst) stem="${base%.tar.zst}"; tcat="zstd -dc";;
    *.tar.xz)  stem="${base%.tar.xz}";  tcat="xz -dc";;
    *.tar.bz2) stem="${base%.tar.bz2}"; tcat="bzip2 -dc";;
    *.tar)     stem="${base%.tar}";     tcat="cat";;
    *.zip)     stem="${base%.zip}";   kind=zip;;
    *.gz)      stem="${base%.gz}";    kind=raw; dec="gzip -dc";;
    *.xz)      stem="${base%.xz}";    kind=raw; dec="xz -dc";;
    *.zst)     stem="${base%.zst}";   kind=raw; dec="zstd -dc";;
    *)         echo "[wslFile] Unknown archive format: $base" 1>&2; rc=2; continue;;
  esac

  # Ensure the needed extraction tool
  case "$base" in
    *.zst) have zstd  || sudo -n apt-get install -y zstd  >/dev/null 2>&1 || { echo "[wslFile] Needs zstd: sudo apt-get install -y zstd" 1>&2; rc=3; continue; };;
    *.zip) have unzip || sudo -n apt-get install -y unzip >/dev/null 2>&1 || { echo "[wslFile] Needs unzip: sudo apt-get install -y unzip" 1>&2; rc=3; continue; };;
  esac

  size=$(stat -c%s -- "$arc" 2>/dev/null)
  [ -n "$size" ] && echo "[wslfile:total] $size" 1>&2
  echo "[wslfile:threads] used=1 avail=$(nproc 2>/dev/null || echo 1)" 1>&2
  echo "[wslFile] Extracting: $base" 1>&2

  if [ "$kind" = raw ]; then
    final=$(free_name "$dir" "$stem")
    if [ -n "$PV" ] && [ -n "$size" ]; then pv -n -s "$size" "$arc" | $dec > "$final"; rc=$?
    else $dec -- "$arc" > "$final"; rc=$?; fi
    if [ $rc -eq 0 ]; then
      outsz=$(stat -c%s -- "$final" 2>/dev/null)
      echo "[wslfile:stats] in=${size:-0} out=${outsz:-0}" 1>&2
      echo "[wslFile] ✅ Done:$final" 1>&2
    else echo "[wslFile] Extraction failed (rc=$rc)" 1>&2; rm -f -- "$final"; fi
    continue
  fi

  tmp="$dir/.wslfile-extract.${WSLFILE_PID:-$$}.$RANDOM"
  mkdir -p -- "$tmp" || { rc=1; continue; }
  if [ "$kind" = zip ]; then
    unzip -q -- "$arc" -d "$tmp"; rc=$?
  else
    if [ -n "$PV" ] && [ -n "$size" ]; then
      pv -n -s "$size" "$arc" | $tcat | tar -x -C "$tmp"; rc=$?
    else
      # No pv: show activity via coarse-grained checkpoints (one line every ~25MB), avoiding per-file listing that would slow it down.
      tar -x --checkpoint=50000 "--checkpoint-action=echo=[wslFile] Extracting… (install pv in WSL for a progress bar)" -C "$tmp" -f "$arc"; rc=$?
    fi
  fi
  if [ $rc -ne 0 ]; then
    echo "[wslFile] ⚠ Extraction incomplete (rc=$rc). The archive is likely incomplete or corrupt (download/copy unfinished, or source truncated)." 1>&2
    if [ -n "$(ls -A "$tmp" 2>/dev/null)" ]; then
      pfinal=$(free_name "$dir" "$stem (incomplete)")
      if mv -- "$tmp" "$pfinal" 2>/dev/null; then
        echo "[wslFile] Recoverable partial content kept at: $pfinal" 1>&2
      else rm -rf -- "$tmp"; fi
    else
      rm -rf -- "$tmp"
    fi
    continue
  fi

  # Smart-flatten
  shopt -s dotglob nullglob
  entries=("$tmp"/*)
  shopt -u dotglob nullglob
  if [ "${#entries[@]}" -eq 1 ] && [ -d "${entries[0]}" ]; then
    name=$(basename -- "${entries[0]}")
    final=$(free_name "$dir" "$name")
    mv -- "${entries[0]}" "$final" && rmdir -- "$tmp"
  else
    final=$(free_name "$dir" "$stem")
    mv -- "$tmp" "$final"
  fi
  echo "[wslfile:stats] in=${size:-0} out=0" 1>&2
  echo "[wslFile] ✅ Done:$final" 1>&2
done
exit $rc
"#;

// Safe delete: symlink→rm (never -r), file→rm -f, real dir→rm -rf; always strip trailing slashes.
// Use Linux rm to force-delete (handles every Linux special file Windows can't: symlinks, device nodes,
// FIFOs/sockets, names with illegal characters or case collisions…). Folders use find|xargs parallel delete for speed (drvfs).
// Safety: test -L first (a symlink only rm's the link itself, never follows into the target). Reports deleted counts live.
const RMFORCE_SH: &str = r#"
set -u
P=128
# First pass: quickly count total items (readdir is cheap on drvfs) → used as the percentage denominator
echo "[wslfile:phase] counting" 1>&2
total=0
for p in "$@"; do
  q="$p"; while [ "${q%/}" != "$q" ]; do q="${q%/}"; done
  if [ -L "$q" ]; then total=$((total+1))
  elif [ -d "$q" ]; then n=$(find "$q" -mindepth 1 ! -type d 2>/dev/null | wc -l); total=$((total+n))
  elif [ -e "$q" ]; then total=$((total+1)); fi
done
echo "[wslfile:delitotal] $total" 1>&2
# Second pass: delete (folders use find|xargs with high parallelism to overlap drvfs latency)
echo "[wslfile:phase] deleting" 1>&2
rc=0
for p in "$@"; do
  while [ "${p%/}" != "$p" ]; do p="${p%/}"; done
  if [ -L "$p" ]; then
    rm -f -- "$p" || rc=$?; echo "[wslfile:delcount] 1" 1>&2; echo "[wslFile] Deleted link: $p" 1>&2
  elif [ -d "$p" ]; then
    echo "[wslFile] Deleting folder (parallel P=$P): $p" 1>&2
    find "$p" -mindepth 1 ! -type d -print0 2>/dev/null \
      | xargs -0 -r -n 256 -P "$P" sh -c 'k=$#; rm -f "$@" 2>/dev/null; echo "[wslfile:delcount] $k" 1>&2' _
    rm -rf -- "$p" 2>/dev/null || rc=$?
    echo "[wslFile] Deleted folder: $p" 1>&2
  elif [ -e "$p" ]; then
    rm -f -- "$p" || rc=$?; echo "[wslfile:delcount] 1" 1>&2; echo "[wslFile] Deleted: $p" 1>&2
  else
    echo "[wslFile] Not found, skipped: $p" 1>&2
  fi
done
[ $rc -eq 0 ] && echo "[wslFile] ✅ Done" 1>&2
exit $rc
"#;

const CHMODX_SH: &str = r#"
set -u
echo "[wslfile:phase] processing" 1>&2
chmod +x -- "$@"
rc=$?
if [ $rc -eq 0 ]; then echo "[wslFile] ✅ chmod +x done" 1>&2; else echo "[wslFile] chmod failed (rc=$rc)" 1>&2; fi
exit $rc
"#;

// Paste: use tar to preserve all attributes (including symlinks/permissions/device nodes).
// local: same distro or involving a Windows drive → mv within one distro (cut on the same filesystem = instant) or tar-pipe (copy / cross-filesystem, with pv progress).
// cross: source distro packs → pipe through wsl.exe to unpack in the destination distro (WSL interop).
// Always extract into a temp dir at the destination, then move out with collision-safe naming (never overwriting existing files). Only delete the source and clear the clipboard on a successful cut.
// Args: $1=mode(copy|cut) $2=kind(local|cross) $3=dest distro (cross only) $4=dest dir $5=source parent dir $6..=source base names
const PASTE_SH: &str = r#"
set -u
set -o pipefail
mode="$1"; kind="$2"; bdistro="$3"; dest="$4"; parent="$5"; shift 5
free_name(){ local d="$1" b="$2" n; if [ ! -e "$d/$b" ]; then printf '%s' "$d/$b"; return; fi; n=1; while [ -e "$d/$b ($n)" ]; do n=$((n+1)); done; printf '%s' "$d/$b ($n)"; }
lbl=$([ "$mode" = cut ] && echo moving || echo copying)
echo "[wslfile:phase] $lbl" 1>&2
PV=""; command -v pv >/dev/null 2>&1 && PV="pv -n -i 0.5"
rc=0

if [ "$kind" = cross ]; then
  total=$( (cd "$parent" && du -sb -c -- "$@") 2>/dev/null | tail -1 | cut -f1); [ -n "$total" ] && echo "[wslfile:total] $total" 1>&2
  BSCRIPT='d="$1"; mkdir -p -- "$d"; t="$d/.wslfile-paste.$$.$RANDOM"; mkdir -p -- "$t"; tar -xpf - -C "$t"; r=$?; if [ $r -eq 0 ]; then shopt -s dotglob nullglob; for e in "$t"/*; do n=$(basename -- "$e"); o="$d/$n"; if [ -e "$o" ]; then i=1; while [ -e "$d/$n ($i)" ]; do i=$((i+1)); done; o="$d/$n ($i)"; fi; mv -- "$e" "$o"; done; shopt -u dotglob nullglob; rmdir -- "$t" 2>/dev/null; fi; exit $r'
  if [ -n "$PV" ] && [ -n "$total" ]; then
    tar -C "$parent" -cpf - -- "$@" | $PV -s "$total" | wsl.exe -d "$bdistro" --cd / -e bash -lc "$BSCRIPT" _ "$dest"; rc=$?
  else
    tar -C "$parent" -cpf - -- "$@" | wsl.exe -d "$bdistro" --cd / -e bash -lc "$BSCRIPT" _ "$dest"; rc=$?
  fi
  if [ "$mode" = cut ] && [ $rc -eq 0 ]; then ( cd "$parent" && rm -rf -- "$@" 2>/dev/null ); echo "[wslfile:clipclear]" 1>&2; fi
else
  mkdir -p -- "$dest" 2>/dev/null
  [ -d "$dest" ] || { echo "[wslFile] Destination is not a folder: $dest" 1>&2; exit 1; }
  sd=$(stat -c%d -- "$parent" 2>/dev/null); dd=$(stat -c%d -- "$dest" 2>/dev/null)
  if [ "$mode" = cut ] && [ -n "$sd" ] && [ "$sd" = "$dd" ]; then
    cd "$parent" || exit 1
    for b in "$@"; do f=$(free_name "$dest" "$b"); mv -- "$b" "$f" || rc=$?; echo "[wslFile] Moved: $b" 1>&2; done
    [ $rc -eq 0 ] && echo "[wslfile:clipclear]" 1>&2
  else
    total=$(cd "$parent" && du -sb -c -- "$@" 2>/dev/null | tail -1 | cut -f1); [ -n "$total" ] && echo "[wslfile:total] $total" 1>&2
    tmp="$dest/.wslfile-paste.$$.$RANDOM"; mkdir -p -- "$tmp" || exit 1
    cd "$parent" || exit 1
    if [ -n "$PV" ] && [ -n "$total" ]; then
      tar -cpf - -- "$@" | $PV -s "$total" | tar -xpf - -C "$tmp"; rc=$?
    else
      tar -cpf - -- "$@" | tar -xpf - -C "$tmp"; rc=$?
    fi
    if [ $rc -eq 0 ]; then
      shopt -s dotglob nullglob
      for e in "$tmp"/*; do n=$(basename -- "$e"); f=$(free_name "$dest" "$n"); mv -- "$e" "$f"; done
      shopt -u dotglob nullglob
      rmdir -- "$tmp" 2>/dev/null
      if [ "$mode" = cut ]; then (cd "$parent" && rm -rf -- "$@" 2>/dev/null); echo "[wslfile:clipclear]" 1>&2; fi
    else
      rm -rf -- "$tmp" 2>/dev/null
    fi
  fi
fi
[ $rc -eq 0 ] && echo "[wslFile] ✅ Done: $dest" 1>&2 || echo "[wslFile] Failed (rc=$rc)" 1>&2
exit $rc
"#;
