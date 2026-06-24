<div align="center">

# wslFile

**Do the Linux file operations Windows can't — right from the File Explorer right-click menu.**

Powered by WSL + Linux commands, with a small native GUI that shows live progress, speed, and a detail log.

![license](https://img.shields.io/badge/license-MIT-blue) ![platform](https://img.shields.io/badge/platform-Windows%2010%2F11-0078d6) ![requires](https://img.shields.io/badge/requires-WSL2-4e3730) ![lang](https://img.shields.io/badge/i18n-13%20languages-success)

English ·
[繁體中文](docs/i18n/README.zh-Hant.md) ·
[简体中文](docs/i18n/README.zh-Hans.md) ·
[日本語](docs/i18n/README.ja.md) ·
[Español](docs/i18n/README.es.md) ·
[Français](docs/i18n/README.fr.md) ·
[Português](docs/i18n/README.pt.md) ·
[Русский](docs/i18n/README.ru.md) ·
[العربية](docs/i18n/README.ar.md) ·
[हिन्दी](docs/i18n/README.hi.md) ·
[Deutsch](docs/i18n/README.de.md) ·
[Italiano](docs/i18n/README.it.md) ·
[Türkçe](docs/i18n/README.tr.md)

<img src="docs/images/progress.png" alt="wslFile progress window" width="420">

<sub><i>The progress window shows time, speed, threads, CPU, size, and compression ratio. The UI follows your Windows display language (Traditional Chinese shown here).</i></sub>

</div>

---

## Why wslFile?

If you use **WSL** alongside Windows, you keep hitting things File Explorer simply can't do, because they need Linux semantics:

- It can't delete a **Linux symlink** correctly (it follows it, or refuses).
- It can't `tar` + multi-core compress to **`.tar.zst` / `.tar.gz` / `.tar.xz`**.
- It can't set the **executable bit** (`chmod +x`) on a script you downloaded.
- It can't copy/move files while preserving **Linux permissions, symlinks, and special files**.

The usual workaround is to drop into a terminal and type `wsl tar ...`, `wsl chmod ...`, `wsl rm ...` by hand. **wslFile** turns all of that into a right-click — and shows you a real progress bar instead of a blinking cursor.

### Usage scenarios

- **You downloaded `release.tar.zst` from a Linux build server.** Right-click → wslFile → *Extract here* (or *Extract to…*). It auto-installs `zstd` if missing, shows extraction progress, and avoids creating a double-nested `release/release/` folder.
- **A folder has Linux symlinks Windows refuses to delete.** Right-click → wslFile → *Force delete (Linux)*. It removes them safely (deletes the link, never follows it), in parallel, with a live count.
- **You cloned a repo and `./build.sh` says "Permission denied".** Right-click `build.sh` → wslFile → *chmod +x*.
- **You want to archive a big project folder fast.** Right-click → wslFile → *Compress* → *Fast .tar.zst (multi-core)*. It saturates all CPU cores and shows MB/s + a speed graph.
- **Move files between two WSL distros (or WSL ↔ a Windows drive) with permissions intact.** *Copy (WSL)* / *Cut (WSL)* on the source, then *Paste (WSL)* in the destination — it uses a `tar` pipe so ownership, modes, and symlinks survive.

---

## Features

- **Compress** — `.tar.zst` (Fast / Normal / Max), `.tar.gz`, `.tar.xz`. Multi-core by default (`zstd -T0` / `pigz` / `xz -T0`).
- **Extract here** and **Extract to…** (choose the destination with the native folder picker). Smart-flatten avoids double-nested folders; partial recovery if an archive is truncated.
- **Force delete (Linux)** — removes what Windows can't: symlinks, device nodes, FIFO/sockets, files with illegal characters or case collisions. Parallel and symlink-safe, with a live progress count.
- **Copy / Cut / Paste** via Linux `cp` / `mv` / `tar`-pipe — including **cross-distro**.
- **chmod +x**, **Open WSL terminal here**, **Copy as Linux path**.
- **Concurrent operations** — start several at once; each runs in its own window.
- **Live GUI** — progress %, speed, thread count, CPU %, size, compression ratio, a speed/CPU sparkline, a detail log, cancel, and configurable auto-close.
- **Settings** (`config.json` + a gear panel) — see [Configuration](#configuration).
- **13 languages**, following your system language automatically: `en, zh-Hant, zh-Hans, ja, es, fr, pt, ru, ar, hi, de, it, tr` (Arabic is RTL).

---

## Two front-ends (install either or both)

| | **Front-end A** | **Front-end D** |
|---|---|---|
| Mechanism | Legacy registry menu (HKCU) | `IExplorerCommand` COM DLL in a self-signed sparse **MSIX** |
| Where it appears | Under **“Show more options”** (Shift+F10) | **Top level** of the Windows 11 menu |
| Admin needed | No | Once, to trust the cert |
| Nested submenus | Yes (a *Compress* submenu) | No — Win11 allows one cascade level, so items are flat |
| Best for | Quick install, Win10, no admin | The native Win11 experience |

---

## Requirements

- **Windows 10/11** with **WSL2** and at least one distro installed.
- **WebView2 runtime** (built into Windows 11; preinstalled on most Windows 10).
- Missing Linux tools (`zstd`, `pigz`, `pv`, `unzip`, …) are auto-installed on first use (you’ll be asked for your sudo password); if that fails, wslFile falls back to `.tar.xz` and tells you how to fix it.

---

## Install

### Front-end A — legacy menu (no admin)

```powershell
cargo build --release
pwsh -File .\installer\Install-WslFileMenuA.ps1
# uninstall:  pwsh -File .\installer\Uninstall-WslFileMenuA.ps1
```

### Front-end D — top-level Win11 menu (self-signed MSIX)

```powershell
# Build the DLL + GUI, create a self-signed cert, generate assets, pack + sign the sparse MSIX → packaging\out
pwsh -File .\packaging\Build-WslFileMsixD.ps1
# Trust the cert (one UAC prompt), register per-user, restart Explorer
pwsh -File .\packaging\Install-WslFileMenuD.ps1
# uninstall:  pwsh -File .\packaging\Uninstall-WslFileMenuD.ps1
```

> A self-signed MSIX must be trusted at machine level (`LocalMachine\TrustedPeople`) — that one step needs admin (a single UAC prompt). After install, Explorer is restarted so the handler loads. For all-users deployment add `-Machine` to the install script (elevated).

---

## How to use

Right-click a **file**, a **folder**, or the **empty space inside a folder** → **wslFile** → pick an action:

```
wslFile ▸
  Fast compress .tar.zst (multi-core)
  Normal compress .tar.zst
  Max compress .tar.zst
  Compress to .tar.gz
  Compress to .tar.xz
  ──────────────
  Extract here          (on an archive)
  Extract to…           (on an archive — opens a folder picker)
  Open WSL terminal here
  Copy as Linux path
  ──────────────
  Copy (WSL) / Cut (WSL) / Paste (WSL)
  ──────────────
  chmod +x
  ⚠ Force delete (Linux)
```

Anything with progress opens the GUI window (shown above). Instant actions (copy/cut, copy-path, open-terminal) run silently with no window.

---

## Configuration

Settings live in `%LOCALAPPDATA%\wslFile\config.json` — edit the file, or click the **⚙** in any progress window:

```json
{
  "autoClose": true,
  "autoCloseSeconds": 10,
  "theme": "system",
  "driveDistro": "",
  "autoInstall": true
}
```

| Key | Meaning |
|---|---|
| `autoClose` / `autoCloseSeconds` | Auto-close the window when done, after N seconds (`0` = never). |
| `theme` | `system` (follow Windows) / `light` / `dark`. |
| `driveDistro` | Which distro runs operations on `C:\` files. Empty = WSL default. Set e.g. `Ubuntu-26.04` if only it has `zstd`, to avoid falling back to `.tar.xz`. |
| `autoInstall` | Auto-install missing packages (open a terminal for the sudo password). If off, wslFile just uses the fallback. |

---

## Architecture (Cargo workspace)

| Crate | Output | Role |
|---|---|---|
| `crates/wslfile-core` | lib (zero external deps) | Path/distro resolution + all Linux operations and bash-script constants |
| `crates/wslfile-cli` | `wslfile` | Thin CLI for testing / scripting |
| `crates/wslfile-gui` | `wslfile-gui.exe` | Tauri v2 GUI — progress, detail, cancel, settings |
| `crates/wslfile-shell` | `wslfile_shell.dll` | Front-end D: `IExplorerCommand` in-process COM handler (its own workspace) |

The WSL distro is parsed from the `\\wsl.localhost\<distro>\…` UNC path (never guessed via `wslpath`); `C:\…` maps to `/mnt/c/…` via drvfs.

## Building from source

Needs **Rust 1.96+**. Front-end D also needs the **Windows SDK** (`makeappx.exe` + `signtool.exe`). Menu icons are committed as `.ico` and converted from the project-root `.png` (via `packaging/Convert-PngToIco.ps1`) when present; MSIX logos are generated at build time.

```powershell
cargo build --release                                   # core + cli + gui
cargo build --release --manifest-path crates\wslfile-shell\Cargo.toml   # shell DLL (panic=unwind)
```

---

## Code signing & security

Front-end D is **self-signed** for development and internal sharing. The plan is to apply to **[SignPath Foundation](https://signpath.org/)** (free OV code signing for open-source projects) so released MSIX packages are publicly trusted. (Azure Trusted Signing’s public-trust certificates are not available in every region, including Taiwan.) See the **[Code Signing Policy](docs/CODE-SIGNING-POLICY.md)** for roles and security practices.

wslFile **collects no data** and makes **no network connections** — see the **[Privacy Policy](PRIVACY.md)**.

## Limitations

- One multi-selection can’t mix different WSL distros, or a Windows drive + WSL, in a single operation (v1).
- Front-end D menu icons render at the fixed Win11 16-epx slot; raise Windows display scaling to make them (and the rest of the menu) larger.
- *Extract to…* across two different distros is not supported yet.

## Roadmap

- [x] Front-end A — registry menu + installer
- [x] Tauri progress GUI
- [x] Copy / Cut / Paste (Linux semantics)
- [x] Front-end D — IExplorerCommand DLL + self-signed MSIX (top-level menu)
- [x] `config.json` settings + settings panel + concurrent operations
- [ ] Open-source release + SignPath Foundation signing

## License & credits

MIT — see [LICENSE](LICENSE). Stat/menu icons from [Lucide](https://lucide.dev/) (ISC). Built with [Tauri](https://tauri.app/), [windows-rs](https://github.com/microsoft/windows-rs), and [rfd](https://github.com/PolyMeilex/rfd).
