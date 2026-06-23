<div align="center">

# wslFile

**Windows ではできない Linux のファイル操作を — ファイルエクスプローラーの右クリックメニューから直接実行。**

WSL + Linux コマンドを活用し、進捗・速度・詳細ログをリアルタイムに表示する小さなネイティブ GUI を備えています。

![license](https://img.shields.io/badge/license-MIT-blue) ![platform](https://img.shields.io/badge/platform-Windows%2010%2F11-0078d6) ![requires](https://img.shields.io/badge/requires-WSL2-4e3730) ![lang](https://img.shields.io/badge/i18n-13%20languages-success)

[English](../../README.md) ·
[繁體中文](README.zh-Hant.md) ·
[简体中文](README.zh-Hans.md) ·
日本語 ·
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

<sub><i>進捗ウィンドウには、経過時間・速度・スレッド数・CPU・サイズ・圧縮率が表示されます。UI は Windows の表示言語に従います（ここでは繁体字中国語を表示）。</i></sub>

</div>

---

## なぜ wslFile か？

Windows と並行して **WSL** を使っていると、Linux のセマンティクスが必要なために、ファイルエクスプローラーでは到底できない場面に何度もぶつかります。

- **Linux のシンボリックリンク** を正しく削除できない（リンク先をたどってしまうか、削除を拒否する）。
- `tar` ＋マルチコア圧縮で **`.tar.zst` / `.tar.gz` / `.tar.xz`** を作成できない。
- ダウンロードしたスクリプトに **実行ビット**（`chmod +x`）を設定できない。
- **Linux のパーミッション・シンボリックリンク・特殊ファイル** を保ったままファイルをコピー／移動できない。

よくある回避策は、ターミナルを開いて `wsl tar ...`、`wsl chmod ...`、`wsl rm ...` を手で打つことです。**wslFile** はそれらをすべて右クリック操作に変え、点滅するカーソルの代わりに本物の進捗バーを見せてくれます。

### 利用シーン

- **Linux ビルドサーバーから `release.tar.zst` をダウンロードした。** 右クリック → wslFile → *ここに展開*（または *指定先に展開…*）。`zstd` が無ければ自動インストールし、展開の進捗を表示し、`release/release/` のような二重ネストフォルダーの作成を回避します。
- **Windows が削除を拒否する Linux シンボリックリンクがフォルダーにある。** 右クリック → wslFile → *強制削除 (Linux)*。安全に削除し（リンク自体を削除し、決してたどらない）、並列処理でリアルタイムにカウントを表示します。
- **リポジトリをクローンしたら `./build.sh` が「Permission denied」と言う。** `build.sh` を右クリック → wslFile → *chmod +x*。
- **大きなプロジェクトフォルダーを素早くアーカイブしたい。** 右クリック → wslFile → *圧縮* → *高速 .tar.zst（マルチコア）*。すべての CPU コアを使い切り、MB/s と速度グラフを表示します。
- **2 つの WSL ディストロ間（または WSL ↔ Windows ドライブ）で、パーミッションを保ったままファイルを移動する。** ソース側で *コピー (WSL)* ／ *切り取り (WSL)* し、宛先で *貼り付け (WSL)*。`tar` パイプを使うため、所有者・モード・シンボリックリンクが保持されます。

---

## 機能

- **圧縮** — `.tar.zst`（高速 / 標準 / 最大）、`.tar.gz`、`.tar.xz`。既定でマルチコア（`zstd -T0` / `pigz` / `xz -T0`）。
- **ここに展開** と **指定先に展開…**（ネイティブのフォルダー選択ダイアログで宛先を選択）。スマートフラット化により二重ネストフォルダーを回避。アーカイブが途中で切れていても部分復旧します。
- **強制削除 (Linux)** — Windows では消せないものを削除します。シンボリックリンク、デバイスノード、FIFO／ソケット、不正な文字や大文字小文字の衝突を含むファイル。並列かつシンボリックリンク安全で、リアルタイムの進捗カウント付き。
- **コピー / 切り取り / 貼り付け** — Linux の `cp` / `mv` / `tar` パイプ経由で、**ディストロをまたぐ** 操作にも対応。
- **chmod +x**、**ここで WSL ターミナルを開く**、**Linux パスとしてコピー**。
- **同時操作** — 一度に複数を開始でき、それぞれが独自のウィンドウで実行されます。
- **リアルタイム GUI** — 進捗 %、速度、スレッド数、CPU %、サイズ、圧縮率、速度／CPU のスパークライン、詳細ログ、キャンセル、設定可能な自動クローズ。
- **設定**（`config.json` ＋ギアパネル）— [設定](#設定)を参照。
- **13 言語**、システム言語に自動的に追従：`en, zh-Hant, zh-Hans, ja, es, fr, pt, ru, ar, hi, de, it, tr`（アラビア語は RTL）。

---

## 2 つのフロントエンド（どちらか、または両方をインストール）

| | **フロントエンド A** | **フロントエンド D** |
|---|---|---|
| 仕組み | レガシーレジストリメニュー（HKCU） | 自己署名のスパース **MSIX** 内の `IExplorerCommand` COM DLL |
| 表示される場所 | **「その他のオプションを表示」**（Shift+F10）の下 | Windows 11 メニューの **最上位** |
| 管理者権限の要否 | 不要 | 証明書を信頼させるために 1 回のみ必要 |
| ネストしたサブメニュー | あり（*圧縮* サブメニュー） | なし — Win11 はカスケード 1 階層のみ許可するため、項目はフラット |
| 向いている用途 | 手早いインストール、Win10、管理者権限なし | ネイティブな Win11 体験 |

---

## 必要環境

- **Windows 10/11** に **WSL2** と少なくとも 1 つのディストロがインストールされていること。
- **WebView2 runtime**（Windows 11 には標準搭載。ほとんどの Windows 10 にもプリインストール済み）。
- 不足している Linux ツール（`zstd`、`pigz`、`pv`、`unzip` など）は初回使用時に自動インストールされます（sudo パスワードの入力を求められます）。それが失敗した場合、wslFile は `.tar.xz` にフォールバックし、解決方法を案内します。

---

## インストール

### フロントエンド A — レガシーメニュー（管理者権限なし）

```powershell
cargo build --release
pwsh -File .\installer\Install-WslFileMenuA.ps1
# uninstall:  pwsh -File .\installer\Uninstall-WslFileMenuA.ps1
```

### フロントエンド D — 最上位の Win11 メニュー（自己署名 MSIX）

```powershell
# Build the DLL + GUI, create a self-signed cert, generate assets, pack + sign the sparse MSIX → packaging\out
pwsh -File .\packaging\Build-WslFileMsixD.ps1
# Trust the cert (one UAC prompt), register per-user, restart Explorer
pwsh -File .\packaging\Install-WslFileMenuD.ps1
# uninstall:  pwsh -File .\packaging\Uninstall-WslFileMenuD.ps1
```

> 自己署名 MSIX はマシンレベル（`LocalMachine\TrustedPeople`）で信頼させる必要があり — そのステップだけは管理者権限が必要です（UAC プロンプトが 1 回）。インストール後、ハンドラーが読み込まれるよう Explorer が再起動されます。全ユーザー向けに展開するには、インストールスクリプトに `-Machine` を付けて（昇格して）実行してください。

---

## 使い方

**ファイル**、**フォルダー**、または **フォルダー内の空き領域** を右クリック → **wslFile** → アクションを選択：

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

進捗を伴う操作はすべて GUI ウィンドウ（上記参照）を開きます。即時アクション（コピー／切り取り、パスのコピー、ターミナルを開く）はウィンドウを出さずに静かに実行されます。

---

## 設定

設定は `%LOCALAPPDATA%\wslFile\config.json` にあります — ファイルを編集するか、任意の進捗ウィンドウで **⚙** をクリックしてください：

```json
{
  "autoClose": true,
  "autoCloseSeconds": 10,
  "theme": "system",
  "driveDistro": "",
  "autoInstall": true
}
```

| キー | 意味 |
|---|---|
| `autoClose` / `autoCloseSeconds` | 完了後 N 秒でウィンドウを自動クローズ（`0` = しない）。 |
| `theme` | `system`（Windows に追従）/ `light` / `dark`。 |
| `driveDistro` | `C:\` のファイルに対する操作を実行するディストロ。空 = WSL の既定。例えば `zstd` を持つのが `Ubuntu-26.04` だけの場合、`.tar.xz` へのフォールバックを避けるためにこれを指定します。 |
| `autoInstall` | 不足しているパッケージを自動インストール（sudo パスワード用にターミナルを開く）。オフの場合、wslFile はフォールバックを使うだけです。 |

---

## アーキテクチャ（Cargo ワークスペース）

| Crate | 出力 | 役割 |
|---|---|---|
| `crates/wslfile-core` | lib（外部依存ゼロ） | パス／ディストロの解決 ＋ すべての Linux 操作と bash スクリプト定数 |
| `crates/wslfile-cli` | `wslfile` | テスト／スクリプティング用の薄い CLI |
| `crates/wslfile-gui` | `wslfile-gui.exe` | Tauri v2 GUI — 進捗、詳細、キャンセル、設定 |
| `crates/wslfile-shell` | `wslfile_shell.dll` | フロントエンド D：`IExplorerCommand` インプロセス COM ハンドラー（独自のワークスペース） |

WSL ディストロは `\\wsl.localhost\<distro>\…` UNC パスから解析されます（`wslpath` による推測は決して行いません）。`C:\…` は drvfs 経由で `/mnt/c/…` にマッピングされます。

## ソースからのビルド

**Rust 1.96+** が必要です。フロントエンド D にはさらに **Windows SDK**（`makeappx.exe` ＋ `signtool.exe`）が必要です。メニューアイコンは `.ico` としてコミットされており、プロジェクトルートの `.png` から（`packaging/Convert-PngToIco.ps1` 経由で）変換されます（存在する場合）。MSIX ロゴはビルド時に生成されます。

```powershell
cargo build --release                                   # core + cli + gui
cargo build --release --manifest-path crates\wslfile-shell\Cargo.toml   # shell DLL (panic=unwind)
```

---

## コード署名とセキュリティ

フロントエンド D は、開発および内部共有のために **自己署名** されています。計画としては、**[SignPath Foundation](https://signpath.org/)**（オープンソースプロジェクト向けの無料 OV コード署名）に申請し、リリース版 MSIX パッケージが公的に信頼されるようにすることです。（Azure Trusted Signing の公的信頼証明書は、台湾を含めすべての地域で利用できるわけではありません。）

## 制限事項

- 1 回の複数選択で、異なる WSL ディストロや、Windows ドライブ ＋ WSL を、単一の操作内に混在させることはできません（v1）。
- フロントエンド D のメニューアイコンは Win11 の固定 16-epx スロットでレンダリングされます。Windows の表示スケールを上げると、アイコン（およびメニュー全体）を大きくできます。
- 異なる 2 つのディストロにまたがる *指定先に展開…* はまだサポートされていません。

## ロードマップ

- [x] フロントエンド A — レジストリメニュー ＋ インストーラー
- [x] Tauri 進捗 GUI
- [x] コピー / 切り取り / 貼り付け（Linux セマンティクス）
- [x] フロントエンド D — IExplorerCommand DLL ＋ 自己署名 MSIX（最上位メニュー）
- [x] `config.json` 設定 ＋ 設定パネル ＋ 同時操作
- [ ] オープンソースリリース ＋ SignPath Foundation 署名

## ライセンスとクレジット

MIT — [LICENSE](../../LICENSE) を参照。統計／メニューアイコンは [Lucide](https://lucide.dev/)（ISC）より。[Tauri](https://tauri.app/)、[windows-rs](https://github.com/microsoft/windows-rs)、[rfd](https://github.com/PolyMeilex/rfd) で構築。
