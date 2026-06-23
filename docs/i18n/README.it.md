<div align="center">

# wslFile

**Esegui le operazioni sui file Linux che Windows non può — direttamente dal menu contestuale di Esplora file.**

Basato su WSL + comandi Linux, con una piccola GUI nativa che mostra avanzamento in tempo reale, velocità e un registro dettagliato.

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
[Deutsch](README.de.md) ·
Italiano ·
[Türkçe](README.tr.md)

<img src="../images/progress.png" alt="wslFile progress window" width="420">

<sub><i>La finestra di avanzamento mostra tempo, velocità, thread, CPU, dimensione e rapporto di compressione. L'interfaccia segue la lingua di visualizzazione di Windows (qui è mostrato il cinese tradizionale).</i></sub>

</div>

---

## Perché wslFile?

Se usi **WSL** insieme a Windows, ti imbatti continuamente in cose che Esplora file semplicemente non sa fare, perché richiedono la semantica di Linux:

- Non riesce a eliminare correttamente un **symlink Linux** (lo segue, oppure si rifiuta).
- Non riesce a eseguire `tar` + compressione multi-core verso **`.tar.zst` / `.tar.gz` / `.tar.xz`**.
- Non riesce a impostare il **bit eseguibile** (`chmod +x`) su uno script che hai scaricato.
- Non riesce a copiare/spostare file preservando **permessi Linux, symlink e file speciali**.

La soluzione abituale è aprire un terminale e digitare a mano `wsl tar ...`, `wsl chmod ...`, `wsl rm ...`. **wslFile** trasforma tutto questo in un clic destro — e ti mostra una vera barra di avanzamento invece di un cursore lampeggiante.

### Scenari d'uso

- **Hai scaricato `release.tar.zst` da un server di build Linux.** Clic destro → wslFile → *Estrai qui* (oppure *Estrai in…*). Installa automaticamente `zstd` se manca, mostra l'avanzamento dell'estrazione ed evita di creare una cartella `release/release/` annidata due volte.
- **Una cartella contiene symlink Linux che Windows si rifiuta di eliminare.** Clic destro → wslFile → *Eliminazione forzata (Linux)*. Li rimuove in sicurezza (elimina il collegamento, senza mai seguirlo), in parallelo, con un conteggio in tempo reale.
- **Hai clonato un repository e `./build.sh` dice "Permission denied".** Clic destro su `build.sh` → wslFile → *chmod +x*.
- **Vuoi archiviare rapidamente una grande cartella di progetto.** Clic destro → wslFile → *Comprimi* → *Veloce .tar.zst (multi-core)*. Satura tutti i core della CPU e mostra MB/s + un grafico della velocità.
- **Sposta file tra due distro WSL (o WSL ↔ un'unità Windows) con i permessi intatti.** *Copia (WSL)* / *Taglia (WSL)* sull'origine, poi *Incolla (WSL)* nella destinazione — usa una pipe `tar`, così proprietà, modalità e symlink sopravvivono.

---

## Funzionalità

- **Comprimi** — `.tar.zst` (Veloce / Normale / Max), `.tar.gz`, `.tar.xz`. Multi-core per impostazione predefinita (`zstd -T0` / `pigz` / `xz -T0`).
- **Estrai qui** ed **Estrai in…** (scegli la destinazione con il selettore di cartelle nativo). Lo smart-flatten evita le cartelle annidate due volte; recupero parziale se un archivio è troncato.
- **Eliminazione forzata (Linux)** — rimuove ciò che Windows non può: symlink, nodi di dispositivo, FIFO/socket, file con caratteri illegali o collisioni di maiuscole/minuscole. In parallelo e sicuro per i symlink, con un conteggio di avanzamento in tempo reale.
- **Copia / Taglia / Incolla** tramite `cp` / `mv` / pipe `tar` di Linux — incluso il **cross-distro**.
- **chmod +x**, **Apri terminale WSL qui**, **Copia come percorso Linux**.
- **Operazioni concorrenti** — avviane diverse contemporaneamente; ciascuna viene eseguita nella propria finestra.
- **GUI in tempo reale** — % di avanzamento, velocità, numero di thread, % di CPU, dimensione, rapporto di compressione, uno sparkline velocità/CPU, un registro dettagliato, annullamento e chiusura automatica configurabile.
- **Impostazioni** (`config.json` + un pannello a forma di ingranaggio) — vedi [Configurazione](#configurazione).
- **13 lingue**, che seguono automaticamente la lingua di sistema: `en, zh-Hant, zh-Hans, ja, es, fr, pt, ru, ar, hi, de, it, tr` (l'arabo è RTL).

---

## Due front-end (installane uno o entrambi)

| | **Front-end A** | **Front-end D** |
|---|---|---|
| Meccanismo | Menu del registro legacy (HKCU) | DLL COM `IExplorerCommand` in un **MSIX** sparse autofirmato |
| Dove appare | Sotto **"Mostra altre opzioni"** (Shift+F10) | **Primo livello** del menu di Windows 11 |
| Serve l'admin | No | Una volta, per considerare attendibile il certificato |
| Sottomenu annidati | Sì (un sottomenu *Comprimi*) | No — Win11 consente un solo livello di cascata, quindi le voci sono piatte |
| Ideale per | Installazione rapida, Win10, senza admin | L'esperienza nativa di Win11 |

---

## Requisiti

- **Windows 10/11** con **WSL2** e almeno una distro installata.
- **Runtime WebView2** (integrato in Windows 11; preinstallato sulla maggior parte dei Windows 10).
- Gli strumenti Linux mancanti (`zstd`, `pigz`, `pv`, `unzip`, …) vengono installati automaticamente al primo utilizzo (ti verrà chiesta la password sudo); se l'operazione fallisce, wslFile ripiega su `.tar.xz` e ti spiega come risolvere.

---

## Installazione

### Front-end A — menu legacy (senza admin)

```powershell
cargo build --release
pwsh -File .\installer\Install-WslFileMenuA.ps1
# uninstall:  pwsh -File .\installer\Uninstall-WslFileMenuA.ps1
```

### Front-end D — menu di primo livello di Win11 (MSIX autofirmato)

```powershell
# Build the DLL + GUI, create a self-signed cert, generate assets, pack + sign the sparse MSIX → packaging\out
pwsh -File .\packaging\Build-WslFileMsixD.ps1
# Trust the cert (one UAC prompt), register per-user, restart Explorer
pwsh -File .\packaging\Install-WslFileMenuD.ps1
# uninstall:  pwsh -File .\packaging\Uninstall-WslFileMenuD.ps1
```

> Un MSIX autofirmato deve essere considerato attendibile a livello di macchina (`LocalMachine\TrustedPeople`) — quell'unico passaggio richiede l'admin (un singolo prompt UAC). Dopo l'installazione, Explorer viene riavviato in modo che il gestore venga caricato. Per una distribuzione per tutti gli utenti aggiungi `-Machine` allo script di installazione (con privilegi elevati).

---

## Come si usa

Fai clic destro su un **file**, una **cartella** o lo **spazio vuoto dentro una cartella** → **wslFile** → scegli un'azione:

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

Qualsiasi cosa con avanzamento apre la finestra GUI (mostrata sopra). Le azioni istantanee (copia/taglia, copia-percorso, apri-terminale) vengono eseguite silenziosamente, senza finestra.

---

## Configurazione

Le impostazioni risiedono in `%LOCALAPPDATA%\wslFile\config.json` — modifica il file, oppure clicca sull'**⚙** in una qualsiasi finestra di avanzamento:

```json
{
  "autoClose": true,
  "autoCloseSeconds": 10,
  "theme": "system",
  "driveDistro": "",
  "autoInstall": true
}
```

| Chiave | Significato |
|---|---|
| `autoClose` / `autoCloseSeconds` | Chiude automaticamente la finestra al termine, dopo N secondi (`0` = mai). |
| `theme` | `system` (segue Windows) / `light` / `dark`. |
| `driveDistro` | Quale distro esegue le operazioni sui file `C:\`. Vuoto = predefinita di WSL. Imposta ad es. `Ubuntu-26.04` se solo questa ha `zstd`, per evitare il ripiego su `.tar.xz`. |
| `autoInstall` | Installa automaticamente i pacchetti mancanti (apre un terminale per la password sudo). Se disattivato, wslFile usa semplicemente il ripiego. |

---

## Architettura (workspace Cargo)

| Crate | Output | Ruolo |
|---|---|---|
| `crates/wslfile-core` | lib (zero dipendenze esterne) | Risoluzione percorso/distro + tutte le operazioni Linux e le costanti degli script bash |
| `crates/wslfile-cli` | `wslfile` | CLI leggera per test / scripting |
| `crates/wslfile-gui` | `wslfile-gui.exe` | GUI Tauri v2 — avanzamento, dettaglio, annullamento, impostazioni |
| `crates/wslfile-shell` | `wslfile_shell.dll` | Front-end D: gestore COM in-process `IExplorerCommand` (workspace proprio) |

La distro WSL viene ricavata dal percorso UNC `\\wsl.localhost\<distro>\…` (mai indovinata tramite `wslpath`); `C:\…` viene mappato su `/mnt/c/…` tramite drvfs.

## Compilazione dai sorgenti

Richiede **Rust 1.96+**. Il Front-end D richiede anche il **Windows SDK** (`makeappx.exe` + `signtool.exe`). Le icone del menu sono incluse come `.ico` e convertite dal `.png` nella radice del progetto (tramite `packaging/Convert-PngToIco.ps1`) quando presente; i logo MSIX vengono generati in fase di build.

```powershell
cargo build --release                                   # core + cli + gui
cargo build --release --manifest-path crates\wslfile-shell\Cargo.toml   # shell DLL (panic=unwind)
```

---

## Firma del codice e sicurezza

Il Front-end D è **autofirmato** per lo sviluppo e la condivisione interna. Il piano è di candidarsi a **[SignPath Foundation](https://signpath.org/)** (firma del codice OV gratuita per progetti open-source) in modo che i pacchetti MSIX rilasciati siano considerati attendibili pubblicamente. (I certificati a fiducia pubblica di Azure Trusted Signing non sono disponibili in ogni regione, inclusa Taiwan.)

## Limitazioni

- Una singola selezione multipla non può mescolare distro WSL diverse, o un'unità Windows + WSL, in un'unica operazione (v1).
- Le icone del menu del Front-end D vengono visualizzate nello slot fisso da 16-epx di Win11; aumenta la scala di visualizzazione di Windows per renderle (e il resto del menu) più grandi.
- *Estrai in…* tra due distro diverse non è ancora supportato.

## Roadmap

- [x] Front-end A — menu del registro + installer
- [x] GUI di avanzamento Tauri
- [x] Copia / Taglia / Incolla (semantica Linux)
- [x] Front-end D — DLL IExplorerCommand + MSIX autofirmato (menu di primo livello)
- [x] Impostazioni `config.json` + pannello impostazioni + operazioni concorrenti
- [ ] Rilascio open-source + firma SignPath Foundation

## Licenza e riconoscimenti

MIT — vedi [LICENSE](../../LICENSE). Icone delle statistiche/del menu da [Lucide](https://lucide.dev/) (ISC). Realizzato con [Tauri](https://tauri.app/), [windows-rs](https://github.com/microsoft/windows-rs) e [rfd](https://github.com/PolyMeilex/rfd).
