<div align="center">

# wslFile

**直接从文件资源管理器右键菜单，完成 Windows 做不到的 Linux 文件操作。**

由 WSL + Linux 命令驱动，配有一个小巧的原生 GUI，实时显示进度、速度和详细日志。

![license](https://img.shields.io/badge/license-MIT-blue) ![platform](https://img.shields.io/badge/platform-Windows%2010%2F11-0078d6) ![requires](https://img.shields.io/badge/requires-WSL2-4e3730) ![lang](https://img.shields.io/badge/i18n-13%20languages-success)

[English](../../README.md) ·
[繁體中文](README.zh-Hant.md) ·
简体中文 ·
[日本語](README.ja.md) ·
[Español](README.es.md) ·
[Français](README.fr.md) ·
[Português](README.pt.md) ·
[Русский](README.ru.md) ·
[العربية](README.ar.md) ·
[हिन्दी](README.hi.md) ·
[Deutsch](README.de.md) ·
[Italiano](README.it.md) ·
[Türkçe](README.tr.md)

<img src="../images/progress.png" alt="wslFile progress window" width="420">

<sub><i>进度窗口显示时间、速度、线程数、CPU、大小和压缩比。界面会跟随你的 Windows 显示语言（此处显示的是繁体中文）。</i></sub>

</div>

---

## 为什么选择 wslFile？

如果你在使用 Windows 的同时也用 **WSL**，你会不断遇到文件资源管理器根本做不到的事，因为这些操作需要 Linux 语义：

- 它无法正确删除 **Linux 符号链接**（要么跟随它，要么直接拒绝）。
- 它无法 `tar` + 多核压缩成 **`.tar.zst` / `.tar.gz` / `.tar.xz`**。
- 它无法给你下载的脚本设置**可执行位**（`chmod +x`）。
- 它无法在保留 **Linux 权限、符号链接和特殊文件**的前提下复制/移动文件。

常见的变通办法是打开终端，手动输入 `wsl tar ...`、`wsl chmod ...`、`wsl rm ...`。**wslFile** 把这一切变成右键点击 —— 并且给你一个真正的进度条，而不是闪烁的光标。

### 使用场景

- **你从 Linux 构建服务器下载了 `release.tar.zst`。** 右键 → wslFile → *在此解压*（或 *解压到…*）。它会在缺失时自动安装 `zstd`，显示解压进度，并避免创建双层嵌套的 `release/release/` 文件夹。
- **某个文件夹里有 Windows 拒绝删除的 Linux 符号链接。** 右键 → wslFile → *强制删除（Linux）*。它会安全地移除它们（只删除链接本身，绝不跟随），并行处理，附带实时计数。
- **你克隆了一个仓库，运行 `./build.sh` 却提示 “Permission denied”。** 右键点击 `build.sh` → wslFile → *chmod +x*。
- **你想快速归档一个大型项目文件夹。** 右键 → wslFile → *压缩* → *快速 .tar.zst（多核）*。它会吃满所有 CPU 核心，并显示 MB/s 和速度曲线图。
- **在两个 WSL 发行版之间（或 WSL ↔ Windows 磁盘之间）移动文件并保留权限。** 在源端 *复制（WSL）* / *剪切（WSL）*，然后在目标端 *粘贴（WSL）* —— 它使用 `tar` 管道，因此所有权、模式和符号链接都得以保留。

---

## 功能

- **压缩** —— `.tar.zst`（快速 / 普通 / 最高）、`.tar.gz`、`.tar.xz`。默认多核（`zstd -T0` / `pigz` / `xz -T0`）。
- **在此解压** 和 **解压到…**（用原生文件夹选择器选择目标位置）。智能扁平化可避免双层嵌套文件夹；归档被截断时支持部分恢复。
- **强制删除（Linux）** —— 移除 Windows 做不到的东西：符号链接、设备节点、FIFO/套接字、含非法字符或大小写冲突的文件。并行且对符号链接安全，附带实时进度计数。
- **复制 / 剪切 / 粘贴** —— 通过 Linux `cp` / `mv` / `tar` 管道实现，包括**跨发行版**。
- **chmod +x**、**在此打开 WSL 终端**、**复制为 Linux 路径**。
- **并发操作** —— 可同时启动多个操作；每个都在自己的窗口中运行。
- **实时 GUI** —— 进度百分比、速度、线程数、CPU %、大小、压缩比、速度/CPU 迷你折线图、详细日志、取消按钮，以及可配置的自动关闭。
- **设置**（`config.json` + 齿轮面板）—— 参见[配置](#配置)。
- **13 种语言**，自动跟随你的系统语言：`en, zh-Hant, zh-Hans, ja, es, fr, pt, ru, ar, hi, de, it, tr`（阿拉伯语为 RTL）。

---

## 两种前端（可安装其一或两者）

| | **前端 A** | **前端 D** |
|---|---|---|
| 机制 | 传统注册表菜单（HKCU） | 自签名稀疏 **MSIX** 中的 `IExplorerCommand` COM DLL |
| 出现位置 | 在 **“显示更多选项”** 下（Shift+F10） | Windows 11 菜单的**顶层** |
| 是否需要管理员 | 否 | 一次，用于信任证书 |
| 嵌套子菜单 | 是（一个 *压缩* 子菜单） | 否 —— Win11 只允许一级级联，所以菜单项是扁平的 |
| 最适合 | 快速安装、Win10、无需管理员 | 原生 Win11 体验 |

---

## 系统要求

- **Windows 10/11**，已安装 **WSL2** 且至少安装了一个发行版。
- **WebView2 运行时**（Windows 11 内置；大多数 Windows 10 已预装）。
- 缺失的 Linux 工具（`zstd`、`pigz`、`pv`、`unzip` …）会在首次使用时自动安装（系统会要求你输入 sudo 密码）；如果安装失败，wslFile 会退回到 `.tar.xz` 并告诉你如何修复。

---

## 安装

### 前端 A —— 传统菜单（无需管理员）

```powershell
cargo build --release
pwsh -File .\installer\Install-WslFileMenuA.ps1
# uninstall:  pwsh -File .\installer\Uninstall-WslFileMenuA.ps1
```

### 前端 D —— 顶层 Win11 菜单（自签名 MSIX）

```powershell
# Build the DLL + GUI, create a self-signed cert, generate assets, pack + sign the sparse MSIX → packaging\out
pwsh -File .\packaging\Build-WslFileMsixD.ps1
# Trust the cert (one UAC prompt), register per-user, restart Explorer
pwsh -File .\packaging\Install-WslFileMenuD.ps1
# uninstall:  pwsh -File .\packaging\Uninstall-WslFileMenuD.ps1
```

> 自签名 MSIX 必须在机器级别（`LocalMachine\TrustedPeople`）被信任 —— 这一步需要管理员权限（一次 UAC 提示）。安装后会重启资源管理器以便加载处理程序。若要面向所有用户部署，请在安装脚本中加上 `-Machine`（需提权）。

---

## 如何使用

右键点击一个**文件**、一个**文件夹**，或**文件夹内的空白处** → **wslFile** → 选择一个操作：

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

任何带进度的操作都会打开 GUI 窗口（如上图所示）。瞬时操作（复制/剪切、复制路径、打开终端）则静默运行，不弹出窗口。

---

## 配置

设置保存在 `%LOCALAPPDATA%\wslFile\config.json` —— 直接编辑该文件，或点击任意进度窗口中的 **⚙**：

```json
{
  "autoClose": true,
  "autoCloseSeconds": 10,
  "theme": "system",
  "driveDistro": "",
  "autoInstall": true
}
```

| 键 | 含义 |
|---|---|
| `autoClose` / `autoCloseSeconds` | 完成后在 N 秒后自动关闭窗口（`0` = 永不关闭）。 |
| `theme` | `system`（跟随 Windows）/ `light` / `dark`。 |
| `driveDistro` | 由哪个发行版来执行对 `C:\` 文件的操作。留空 = WSL 默认发行版。例如可设为 `Ubuntu-26.04`，如果只有它装了 `zstd`，以避免退回到 `.tar.xz`。 |
| `autoInstall` | 自动安装缺失的软件包（会打开终端以输入 sudo 密码）。若关闭，wslFile 将直接使用退回方案。 |

---

## 架构（Cargo 工作区）

| Crate | 输出 | 角色 |
|---|---|---|
| `crates/wslfile-core` | lib（零外部依赖） | 路径/发行版解析 + 所有 Linux 操作及 bash 脚本常量 |
| `crates/wslfile-cli` | `wslfile` | 用于测试 / 脚本编写的薄 CLI |
| `crates/wslfile-gui` | `wslfile-gui.exe` | Tauri v2 GUI —— 进度、详情、取消、设置 |
| `crates/wslfile-shell` | `wslfile_shell.dll` | 前端 D：`IExplorerCommand` 进程内 COM 处理程序（独立工作区） |

WSL 发行版从 `\\wsl.localhost\<distro>\…` UNC 路径解析得出（绝不通过 `wslpath` 猜测）；`C:\…` 经由 drvfs 映射到 `/mnt/c/…`。

## 从源码构建

需要 **Rust 1.96+**。前端 D 还需要 **Windows SDK**（`makeappx.exe` + `signtool.exe`）。菜单图标以 `.ico` 形式提交，并在存在时由项目根目录的 `.png` 转换而来（通过 `packaging/Convert-PngToIco.ps1`）；MSIX 徽标在构建时生成。

```powershell
cargo build --release                                   # core + cli + gui
cargo build --release --manifest-path crates\wslfile-shell\Cargo.toml   # shell DLL (panic=unwind)
```

---

## 代码签名与安全

前端 D 在开发和内部分享阶段是**自签名**的。计划是向 **[SignPath Foundation](https://signpath.org/)**（为开源项目提供免费的 OV 代码签名）申请，使发布的 MSIX 包获得公开信任。（Azure Trusted Signing 的公开信任证书并非在每个地区都可用，包括台湾。）

## 限制

- 单次多选无法在同一个操作中混合不同的 WSL 发行版，或混合 Windows 磁盘 + WSL（v1）。
- 前端 D 的菜单图标在 Win11 固定的 16-epx 槽位渲染；提高 Windows 显示缩放可以让它们（以及菜单的其余部分）变大。
- 暂不支持跨两个不同发行版的 *解压到…*。

## 路线图

- [x] 前端 A —— 注册表菜单 + 安装器
- [x] Tauri 进度 GUI
- [x] 复制 / 剪切 / 粘贴（Linux 语义）
- [x] 前端 D —— IExplorerCommand DLL + 自签名 MSIX（顶层菜单）
- [x] `config.json` 设置 + 设置面板 + 并发操作
- [ ] 开源发布 + SignPath Foundation 签名

## 许可证与致谢

MIT —— 参见 [LICENSE](../../LICENSE)。统计/菜单图标来自 [Lucide](https://lucide.dev/)（ISC）。基于 [Tauri](https://tauri.app/)、[windows-rs](https://github.com/microsoft/windows-rs) 和 [rfd](https://github.com/PolyMeilex/rfd) 构建。
