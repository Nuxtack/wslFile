<div align="center">

# wslFile

**做那些 Windows 做不到的 Linux 檔案操作 —— 直接從檔案總管右鍵選單啟動。**

由 WSL + Linux 指令驅動，搭配一個小巧的原生 GUI，即時顯示進度、速度與細節 log。

![license](https://img.shields.io/badge/license-MIT-blue) ![platform](https://img.shields.io/badge/platform-Windows%2010%2F11-0078d6) ![requires](https://img.shields.io/badge/requires-WSL2-4e3730) ![lang](https://img.shields.io/badge/i18n-13%20languages-success)

[English](../../README.md) ·
繁體中文 ·
[简体中文](README.zh-Hans.md) ·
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

<sub><i>進度視窗顯示時間、速度、執行緒、CPU、大小與壓縮率。介面會跟隨你的 Windows 顯示語言（此處顯示繁體中文）。</i></sub>

</div>

---

## 為什麼要用 wslFile？

如果你在 Windows 上同時使用 **WSL**，你會一再撞到檔案總管根本辦不到的事，因為這些操作需要 Linux 語意：

- 它無法正確刪除 **Linux symlink**（它會跟著連結走，或乾脆拒絕）。
- 它無法 `tar` + 多核壓縮成 **`.tar.zst` / `.tar.gz` / `.tar.xz`**。
- 它無法對你下載的腳本設定 **可執行位元**（`chmod +x`）。
- 它無法在保留 **Linux 權限、symlink 與特殊檔案** 的前提下複製／搬移檔案。

常見的變通辦法是開一個終端機，手動敲 `wsl tar ...`、`wsl chmod ...`、`wsl rm ...`。**wslFile** 把這一切變成一次右鍵 —— 而且給你一個真正的進度條，而不是一個閃爍的游標。

### 使用情境

- **你從 Linux 建置伺服器下載了 `release.tar.zst`。** 右鍵 → wslFile → *在此解壓*（或 *解壓到…*）。它會在缺少 `zstd` 時自動安裝、顯示解壓進度，並避免產生雙層巢狀的 `release/release/` 資料夾。
- **某個資料夾裡有 Windows 拒絕刪除的 Linux symlink。** 右鍵 → wslFile → *強制刪除（Linux）*。它會安全地移除它們（只刪連結本身，絕不跟著連結走），平行處理，並附即時計數。
- **你 clone 了一個 repo，但 `./build.sh` 顯示「Permission denied」。** 右鍵 `build.sh` → wslFile → *chmod +x*。
- **你想快速封存一個大型專案資料夾。** 右鍵 → wslFile → *壓縮* → *快速 .tar.zst（多核）*。它會吃滿所有 CPU 核心，並顯示 MB/s 與速度圖。
- **在兩個 WSL distro 之間（或 WSL ↔ Windows 磁碟之間）搬移檔案且權限完整保留。** 在來源上選 *複製（WSL）* / *剪下（WSL）*，再到目的地選 *貼上（WSL）* —— 它使用 `tar` pipe，讓擁有者、權限模式與 symlink 都能完整保留。

---

## 功能

- **壓縮** —— `.tar.zst`（快速 / 標準 / 最高）、`.tar.gz`、`.tar.xz`。預設多核（`zstd -T0` / `pigz` / `xz -T0`）。
- **在此解壓** 與 **解壓到…**（用原生資料夾選擇器指定目的地）。智慧攤平可避免雙層巢狀資料夾；壓縮檔被截斷時可部分還原。
- **強制刪除（Linux）** —— 移除 Windows 辦不到的東西：symlink、裝置節點、FIFO/socket、含非法字元或大小寫衝突的檔案。平行處理且 symlink 安全，並附即時進度計數。
- **複製 / 剪下 / 貼上** 透過 Linux `cp` / `mv` / `tar`-pipe —— 包含 **跨 distro**。
- **chmod +x**、**在此開啟 WSL 終端機**、**複製為 Linux 路徑**。
- **並行操作** —— 可同時啟動多個；每個都在自己的視窗執行。
- **即時 GUI** —— 進度 %、速度、執行緒數、CPU %、大小、壓縮率、速度／CPU 走勢迷你圖、細節 log、取消，以及可設定的自動關閉。
- **設定**（`config.json` + 齒輪面板）—— 參見 [設定](#設定)。
- **13 種語言**，自動跟隨你的系統語言：`en, zh-Hant, zh-Hans, ja, es, fr, pt, ru, ar, hi, de, it, tr`（阿拉伯文為 RTL）。

---

## 兩種前端（可擇一或兩者皆裝）

| | **前端 A** | **前端 D** |
|---|---|---|
| 機制 | 傳統 registry 選單（HKCU） | 自簽 sparse **MSIX** 中的 `IExplorerCommand` COM DLL |
| 出現位置 | **「顯示其他選項」** 之下（Shift+F10） | Windows 11 選單的 **頂層** |
| 是否需要管理員 | 否 | 一次，用於信任憑證 |
| 巢狀子選單 | 有（一個 *壓縮* 子選單） | 無 —— Win11 只允許一層串接，因此項目是平鋪的 |
| 最適合 | 快速安裝、Win10、免管理員 | 原生的 Win11 體驗 |

---

## 系統需求

- **Windows 10/11**，已安裝 **WSL2** 且至少有一個 distro。
- **WebView2 runtime**（Windows 11 內建；多數 Windows 10 已預裝）。
- 缺少的 Linux 工具（`zstd`、`pigz`、`pv`、`unzip`…）會在首次使用時自動安裝（系統會詢問你的 sudo 密碼）；若失敗，wslFile 會退回 `.tar.xz` 並告訴你如何解決。

---

## 安裝

### 前端 A —— 傳統選單（免管理員）

```powershell
cargo build --release
pwsh -File .\installer\Install-WslFileMenuA.ps1
# uninstall:  pwsh -File .\installer\Uninstall-WslFileMenuA.ps1
```

### 前端 D —— 頂層 Win11 選單（自簽 MSIX）

```powershell
# Build the DLL + GUI, create a self-signed cert, generate assets, pack + sign the sparse MSIX → packaging\out
pwsh -File .\packaging\Build-WslFileMsixD.ps1
# Trust the cert (one UAC prompt), register per-user, restart Explorer
pwsh -File .\packaging\Install-WslFileMenuD.ps1
# uninstall:  pwsh -File .\packaging\Uninstall-WslFileMenuD.ps1
```

> 自簽的 MSIX 必須在機器層級被信任（`LocalMachine\TrustedPeople`）—— 這一步需要管理員權限（單一 UAC 提示）。安裝後會重啟檔案總管，讓處理常式載入。若要為所有使用者部署，請在安裝腳本加上 `-Machine`（提權執行）。

---

## 如何使用

右鍵點一個 **檔案**、一個 **資料夾**，或 **資料夾內的空白處** → **wslFile** → 選一個動作：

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

任何有進度的操作都會開啟 GUI 視窗（如上圖所示）。瞬時動作（複製/剪下、複製路徑、開啟終端機）會靜默執行，不跳視窗。

---

## 設定

設定位於 `%LOCALAPPDATA%\wslFile\config.json` —— 直接編輯檔案，或點任一進度視窗中的 **⚙**：

```json
{
  "autoClose": true,
  "autoCloseSeconds": 10,
  "theme": "system",
  "driveDistro": "",
  "autoInstall": true
}
```

| Key | 意義 |
|---|---|
| `autoClose` / `autoCloseSeconds` | 完成後在 N 秒後自動關閉視窗（`0` = 永不）。 |
| `theme` | `system`（跟隨 Windows）/ `light` / `dark`。 |
| `driveDistro` | 由哪個 distro 執行針對 `C:\` 檔案的操作。留空 = WSL 預設。例如，若只有 `Ubuntu-26.04` 裝了 `zstd`，可設為 `Ubuntu-26.04`，以避免退回 `.tar.xz`。 |
| `autoInstall` | 自動安裝缺少的套件（開一個終端機輸入 sudo 密碼）。若關閉，wslFile 就直接使用退回方案。 |

---

## 架構（Cargo workspace）

| Crate | 輸出 | 角色 |
|---|---|---|
| `crates/wslfile-core` | lib（零外部相依） | 路徑/distro 解析 + 所有 Linux 操作與 bash-script 常數 |
| `crates/wslfile-cli` | `wslfile` | 測試／scripting 用的薄 CLI |
| `crates/wslfile-gui` | `wslfile-gui.exe` | Tauri v2 GUI —— 進度、細節、取消、設定 |
| `crates/wslfile-shell` | `wslfile_shell.dll` | 前端 D：`IExplorerCommand` in-process COM 處理常式（自成一個 workspace） |

WSL distro 是從 `\\wsl.localhost\<distro>\…` UNC 路徑解析而來（絕不靠 `wslpath` 猜測）；`C:\…` 透過 drvfs 映射到 `/mnt/c/…`。

## 從原始碼建置

需要 **Rust 1.96+**。前端 D 另需 **Windows SDK**（`makeappx.exe` + `signtool.exe`）。選單圖示以 `.ico` 形式 commit，並在存在時由專案根目錄的 `.png` 轉換而來（透過 `packaging/Convert-PngToIco.ps1`）；MSIX logo 則在建置時產生。

```powershell
cargo build --release                                   # core + cli + gui
cargo build --release --manifest-path crates\wslfile-shell\Cargo.toml   # shell DLL (panic=unwind)
```

---

## 程式碼簽章與安全性

前端 D 為了開發與內部分享而採 **自簽**。計畫是申請 **[SignPath Foundation](https://signpath.org/)**（為開源專案提供免費的 OV 程式碼簽章），讓發布的 MSIX 套件能被公眾信任。（Azure Trusted Signing 的公眾信任憑證並非在每個地區都能取得，包括台灣。）

## 限制

- 單次多選不能在同一個操作中混用不同的 WSL distro，或 Windows 磁碟 + WSL（v1）。
- 前端 D 的選單圖示會以 Win11 固定的 16-epx 槽位渲染；提高 Windows 顯示縮放可讓它們（以及選單其餘部分）變大。
- 跨兩個不同 distro 的 *解壓到…* 目前尚未支援。

## 路線圖

- [x] 前端 A —— registry 選單 + 安裝器
- [x] Tauri 進度 GUI
- [x] 複製 / 剪下 / 貼上（Linux 語意）
- [x] 前端 D —— IExplorerCommand DLL + 自簽 MSIX（頂層選單）
- [x] `config.json` 設定 + 設定面板 + 並行操作
- [ ] 開源發布 + SignPath Foundation 簽章

## 授權與致謝

MIT —— 參見 [LICENSE](../../LICENSE)。狀態列／選單圖示取自 [Lucide](https://lucide.dev/)（ISC）。以 [Tauri](https://tauri.app/)、[windows-rs](https://github.com/microsoft/windows-rs) 與 [rfd](https://github.com/PolyMeilex/rfd) 建置。
