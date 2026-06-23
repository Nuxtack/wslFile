<div align="center">

# wslFile

**Erledige die Linux-Dateioperationen, die Windows nicht kann — direkt aus dem Rechtsklick-Menü des Datei-Explorers.**

Angetrieben von WSL + Linux-Befehlen, mit einer kleinen nativen GUI, die Live-Fortschritt, Geschwindigkeit und ein Detailprotokoll anzeigt.

![license](https://img.shields.io/badge/license-MIT-blue) ![platform](https://img.shields.io/badge/platform-Windows%2010%2F11-0078d6) ![requires](https://img.shields.io/badge/requires-WSL2-4e3730) ![lang](https://img.shields.io/badge/i18n-13%20languages-success)

[English](../../README.md) ·
[繁體中文](README.zh-Hant.md) ·
[简体中文](README.zh-Hans.md) ·
[日本語](README.ja.md) ·
[Español](README.es.md) ·
[Français](README.fr.md) ·
[Português](README.pt.md) ·
[Русский](README.ru.md) ·
[العربية](README.ar.md) ·
[हिन्दी](README.hi.md) ·
Deutsch ·
[Italiano](README.it.md) ·
[Türkçe](README.tr.md)

<img src="../images/progress.png" alt="wslFile progress window" width="420">

<sub><i>Das Fortschrittsfenster zeigt Zeit, Geschwindigkeit, Threads, CPU, Größe und Kompressionsrate. Die Oberfläche folgt der Anzeigesprache von Windows (hier in Traditionellem Chinesisch dargestellt).</i></sub>

</div>

---

## Warum wslFile?

Wenn du **WSL** parallel zu Windows verwendest, stößt du ständig auf Dinge, die der Datei-Explorer schlicht nicht kann, weil sie Linux-Semantik erfordern:

- Er kann einen **Linux-Symlink** nicht korrekt löschen (er folgt ihm oder verweigert es).
- Er kann nicht `tar` + Mehrkern-Kompression nach **`.tar.zst` / `.tar.gz` / `.tar.xz`** ausführen.
- Er kann das **Ausführbar-Bit** (`chmod +x`) eines heruntergeladenen Skripts nicht setzen.
- Er kann Dateien nicht kopieren/verschieben, während **Linux-Berechtigungen, Symlinks und Spezialdateien** erhalten bleiben.

Der übliche Behelf ist, in ein Terminal zu wechseln und `wsl tar ...`, `wsl chmod ...`, `wsl rm ...` von Hand einzutippen. **wslFile** verwandelt all das in einen Rechtsklick — und zeigt dir einen echten Fortschrittsbalken statt eines blinkenden Cursors.

### Anwendungsszenarien

- **Du hast `release.tar.zst` von einem Linux-Build-Server heruntergeladen.** Rechtsklick → wslFile → *Hier entpacken* (oder *Entpacken nach…*). Es installiert `zstd` automatisch, falls es fehlt, zeigt den Entpackfortschritt und vermeidet einen doppelt verschachtelten Ordner `release/release/`.
- **Ein Ordner enthält Linux-Symlinks, die Windows zu löschen verweigert.** Rechtsklick → wslFile → *Erzwungenes Löschen (Linux)*. Es entfernt sie sicher (löscht den Link, folgt ihm nie), parallel und mit einer Live-Zählung.
- **Du hast ein Repository geklont und `./build.sh` meldet „Permission denied“.** Rechtsklick auf `build.sh` → wslFile → *chmod +x*.
- **Du möchtest einen großen Projektordner schnell archivieren.** Rechtsklick → wslFile → *Komprimieren* → *Schnell .tar.zst (Mehrkern)*. Es lastet alle CPU-Kerne aus und zeigt MB/s + ein Geschwindigkeitsdiagramm.
- **Dateien zwischen zwei WSL-Distributionen (oder WSL ↔ einem Windows-Laufwerk) mit erhaltenen Berechtigungen verschieben.** *Kopieren (WSL)* / *Ausschneiden (WSL)* an der Quelle, dann *Einfügen (WSL)* am Ziel — es verwendet eine `tar`-Pipe, sodass Besitzrechte, Modi und Symlinks erhalten bleiben.

---

## Funktionen

- **Komprimieren** — `.tar.zst` (Schnell / Normal / Max), `.tar.gz`, `.tar.xz`. Standardmäßig mehrkernfähig (`zstd -T0` / `pigz` / `xz -T0`).
- **Hier entpacken** und **Entpacken nach…** (Ziel über den nativen Ordnerauswähler festlegen). Smart-Flatten vermeidet doppelt verschachtelte Ordner; teilweise Wiederherstellung, falls ein Archiv abgeschnitten ist.
- **Erzwungenes Löschen (Linux)** — entfernt, was Windows nicht kann: Symlinks, Geräteknoten, FIFOs/Sockets, Dateien mit unzulässigen Zeichen oder Groß-/Kleinschreibungs-Kollisionen. Parallel und symlink-sicher, mit einer Live-Fortschrittszählung.
- **Kopieren / Ausschneiden / Einfügen** über Linux-`cp` / `mv` / `tar`-Pipe — einschließlich **distributionsübergreifend**.
- **chmod +x**, **WSL-Terminal hier öffnen**, **Als Linux-Pfad kopieren**.
- **Gleichzeitige Operationen** — starte mehrere auf einmal; jede läuft in ihrem eigenen Fenster.
- **Live-GUI** — Fortschritt in %, Geschwindigkeit, Thread-Anzahl, CPU %, Größe, Kompressionsrate, eine Geschwindigkeits-/CPU-Sparkline, ein Detailprotokoll, Abbrechen und konfigurierbares automatisches Schließen.
- **Einstellungen** (`config.json` + ein Zahnrad-Panel) — siehe [Konfiguration](#konfiguration).
- **13 Sprachen**, die automatisch deiner Systemsprache folgen: `en, zh-Hant, zh-Hans, ja, es, fr, pt, ru, ar, hi, de, it, tr` (Arabisch ist RTL).

---

## Zwei Frontends (installiere eines oder beide)

| | **Frontend A** | **Frontend D** |
|---|---|---|
| Mechanismus | Klassisches Registry-Menü (HKCU) | `IExplorerCommand`-COM-DLL in einer selbstsignierten Sparse-**MSIX** |
| Wo es erscheint | Unter **„Weitere Optionen anzeigen“** (Umschalt+F10) | **Oberste Ebene** des Windows-11-Menüs |
| Admin erforderlich | Nein | Einmalig, um dem Zertifikat zu vertrauen |
| Verschachtelte Untermenüs | Ja (ein Untermenü *Komprimieren*) | Nein — Win11 erlaubt nur eine Kaskadenebene, daher sind die Einträge flach |
| Am besten für | Schnelle Installation, Win10, kein Admin | Das native Win11-Erlebnis |

---

## Voraussetzungen

- **Windows 10/11** mit **WSL2** und mindestens einer installierten Distribution.
- **WebView2-Runtime** (in Windows 11 integriert; auf den meisten Windows-10-Systemen vorinstalliert).
- Fehlende Linux-Tools (`zstd`, `pigz`, `pv`, `unzip`, …) werden bei der ersten Verwendung automatisch installiert (du wirst nach deinem sudo-Passwort gefragt); schlägt das fehl, weicht wslFile auf `.tar.xz` aus und erklärt dir, wie du das Problem behebst.

---

## Installation

### Frontend A — klassisches Menü (kein Admin)

```powershell
cargo build --release
pwsh -File .\installer\Install-WslFileMenuA.ps1
# uninstall:  pwsh -File .\installer\Uninstall-WslFileMenuA.ps1
```

### Frontend D — Win11-Menü auf oberster Ebene (selbstsigniertes MSIX)

```powershell
# Build the DLL + GUI, create a self-signed cert, generate assets, pack + sign the sparse MSIX → packaging\out
pwsh -File .\packaging\Build-WslFileMsixD.ps1
# Trust the cert (one UAC prompt), register per-user, restart Explorer
pwsh -File .\packaging\Install-WslFileMenuD.ps1
# uninstall:  pwsh -File .\packaging\Uninstall-WslFileMenuD.ps1
```

> Ein selbstsigniertes MSIX muss auf Maschinenebene vertraut werden (`LocalMachine\TrustedPeople`) — dieser eine Schritt erfordert Admin-Rechte (eine einzelne UAC-Abfrage). Nach der Installation wird der Explorer neu gestartet, damit der Handler geladen wird. Für eine Bereitstellung für alle Benutzer füge dem Installationsskript `-Machine` hinzu (mit erhöhten Rechten).

---

## Verwendung

Rechtsklicke eine **Datei**, einen **Ordner** oder den **leeren Bereich innerhalb eines Ordners** → **wslFile** → wähle eine Aktion:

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

Alles mit Fortschritt öffnet das GUI-Fenster (oben gezeigt). Sofortige Aktionen (Kopieren/Ausschneiden, Pfad kopieren, Terminal öffnen) laufen ohne Fenster im Hintergrund.

---

## Konfiguration

Die Einstellungen liegen in `%LOCALAPPDATA%\wslFile\config.json` — bearbeite die Datei oder klicke auf das **⚙** in einem beliebigen Fortschrittsfenster:

```json
{
  "autoClose": true,
  "autoCloseSeconds": 10,
  "theme": "system",
  "driveDistro": "",
  "autoInstall": true
}
```

| Schlüssel | Bedeutung |
|---|---|
| `autoClose` / `autoCloseSeconds` | Das Fenster nach Abschluss nach N Sekunden automatisch schließen (`0` = nie). |
| `theme` | `system` (Windows folgen) / `light` / `dark`. |
| `driveDistro` | Welche Distribution Operationen auf `C:\`-Dateien ausführt. Leer = WSL-Standard. Setze z. B. `Ubuntu-26.04`, wenn nur diese `zstd` hat, um das Ausweichen auf `.tar.xz` zu vermeiden. |
| `autoInstall` | Fehlende Pakete automatisch installieren (öffnet ein Terminal für das sudo-Passwort). Wenn deaktiviert, verwendet wslFile einfach die Ausweichlösung. |

---

## Architektur (Cargo-Workspace)

| Crate | Ausgabe | Rolle |
|---|---|---|
| `crates/wslfile-core` | lib (keine externen Abhängigkeiten) | Pfad-/Distributions-Auflösung + alle Linux-Operationen und bash-Skript-Konstanten |
| `crates/wslfile-cli` | `wslfile` | Schlanke CLI zum Testen / Skripten |
| `crates/wslfile-gui` | `wslfile-gui.exe` | Tauri v2 GUI — Fortschritt, Detail, Abbrechen, Einstellungen |
| `crates/wslfile-shell` | `wslfile_shell.dll` | Frontend D: `IExplorerCommand` In-Process-COM-Handler (eigener Workspace) |

Die WSL-Distribution wird aus dem UNC-Pfad `\\wsl.localhost\<distro>\…` ermittelt (nie über `wslpath` geraten); `C:\…` wird über drvfs auf `/mnt/c/…` abgebildet.

## Aus dem Quellcode bauen

Benötigt **Rust 1.96+**. Frontend D benötigt zusätzlich das **Windows SDK** (`makeappx.exe` + `signtool.exe`). Menü-Icons sind als `.ico` eingecheckt und werden aus den `.png`-Dateien im Projektstamm (über `packaging/Convert-PngToIco.ps1`) konvertiert, sofern vorhanden; MSIX-Logos werden zur Build-Zeit generiert.

```powershell
cargo build --release                                   # core + cli + gui
cargo build --release --manifest-path crates\wslfile-shell\Cargo.toml   # shell DLL (panic=unwind)
```

---

## Codesignierung & Sicherheit

Frontend D ist für die Entwicklung und interne Weitergabe **selbstsigniert**. Geplant ist eine Bewerbung bei der **[SignPath Foundation](https://signpath.org/)** (kostenlose OV-Codesignierung für Open-Source-Projekte), damit veröffentlichte MSIX-Pakete öffentlich vertrauenswürdig sind. (Die Zertifikate mit öffentlichem Vertrauen von Azure Trusted Signing sind nicht in jeder Region verfügbar, darunter auch Taiwan.)

## Einschränkungen

- Eine einzelne Mehrfachauswahl kann in einer einzigen Operation nicht verschiedene WSL-Distributionen oder ein Windows-Laufwerk + WSL mischen (v1).
- Die Menü-Icons von Frontend D werden im festen 16-epx-Slot von Win11 gerendert; erhöhe die Windows-Anzeigeskalierung, um sie (und den Rest des Menüs) größer zu machen.
- *Entpacken nach…* über zwei verschiedene Distributionen hinweg wird noch nicht unterstützt.

## Roadmap

- [x] Frontend A — Registry-Menü + Installer
- [x] Tauri-Fortschritts-GUI
- [x] Kopieren / Ausschneiden / Einfügen (Linux-Semantik)
- [x] Frontend D — IExplorerCommand-DLL + selbstsigniertes MSIX (Menü auf oberster Ebene)
- [x] `config.json`-Einstellungen + Einstellungs-Panel + gleichzeitige Operationen
- [ ] Open-Source-Veröffentlichung + Signierung durch SignPath Foundation

## Lizenz & Danksagungen

MIT — siehe [LICENSE](../../LICENSE). Statistik-/Menü-Icons von [Lucide](https://lucide.dev/) (ISC). Erstellt mit [Tauri](https://tauri.app/), [windows-rs](https://github.com/microsoft/windows-rs) und [rfd](https://github.com/PolyMeilex/rfd).
