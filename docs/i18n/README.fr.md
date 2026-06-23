<div align="center">

# wslFile

**Réalisez les opérations de fichiers Linux que Windows ne sait pas faire — directement depuis le menu contextuel de l'Explorateur de fichiers.**

Propulsé par WSL + des commandes Linux, avec une petite interface graphique native qui affiche en direct la progression, la vitesse et un journal détaillé.

![license](https://img.shields.io/badge/license-MIT-blue) ![platform](https://img.shields.io/badge/platform-Windows%2010%2F11-0078d6) ![requires](https://img.shields.io/badge/requires-WSL2-4e3730) ![lang](https://img.shields.io/badge/i18n-13%20languages-success)

[English](../../README.md) ·
[繁體中文](README.zh-Hant.md) ·
[简体中文](README.zh-Hans.md) ·
[日本語](README.ja.md) ·
[Español](README.es.md) ·
Français ·
[Português](README.pt.md) ·
[Русский](README.ru.md) ·
[العربية](README.ar.md) ·
[हिन्दी](README.hi.md) ·
[Deutsch](README.de.md) ·
[Italiano](README.it.md) ·
[Türkçe](README.tr.md)

<img src="../images/progress.png" alt="wslFile progress window" width="420">

<sub><i>La fenêtre de progression affiche le temps, la vitesse, les threads, le CPU, la taille et le taux de compression. L'interface suit la langue d'affichage de votre Windows (chinois traditionnel ici).</i></sub>

</div>

---

## Pourquoi wslFile ?

Si vous utilisez **WSL** en parallèle de Windows, vous vous heurtez sans cesse à des choses que l'Explorateur de fichiers ne sait tout simplement pas faire, parce qu'elles requièrent la sémantique Linux :

- Il ne peut pas supprimer correctement un **lien symbolique Linux** (soit il le suit, soit il refuse).
- Il ne peut pas faire de `tar` + compression multicœur vers **`.tar.zst` / `.tar.gz` / `.tar.xz`**.
- Il ne peut pas positionner le **bit exécutable** (`chmod +x`) sur un script que vous avez téléchargé.
- Il ne peut pas copier/déplacer des fichiers en préservant les **permissions Linux, les liens symboliques et les fichiers spéciaux**.

La solution de contournement habituelle consiste à ouvrir un terminal et à taper `wsl tar ...`, `wsl chmod ...`, `wsl rm ...` à la main. **wslFile** transforme tout cela en un clic droit — et vous montre une véritable barre de progression au lieu d'un curseur clignotant.

### Scénarios d'utilisation

- **Vous avez téléchargé `release.tar.zst` depuis un serveur de build Linux.** Clic droit → wslFile → *Extraire ici* (ou *Extraire vers…*). Il installe automatiquement `zstd` s'il manque, affiche la progression de l'extraction et évite de créer un dossier doublement imbriqué `release/release/`.
- **Un dossier contient des liens symboliques Linux que Windows refuse de supprimer.** Clic droit → wslFile → *Suppression forcée (Linux)*. Il les retire en toute sécurité (supprime le lien, ne le suit jamais), en parallèle, avec un décompte en direct.
- **Vous avez cloné un dépôt et `./build.sh` affiche « Permission denied ».** Clic droit sur `build.sh` → wslFile → *chmod +x*.
- **Vous voulez archiver rapidement un gros dossier de projet.** Clic droit → wslFile → *Compresser* → *.tar.zst rapide (multicœur)*. Il sature tous les cœurs du CPU et affiche les Mo/s + un graphique de vitesse.
- **Déplacer des fichiers entre deux distributions WSL (ou WSL ↔ un lecteur Windows) en conservant les permissions.** *Copier (WSL)* / *Couper (WSL)* sur la source, puis *Coller (WSL)* dans la destination — il utilise un canal `tar` pour que la propriété, les modes et les liens symboliques survivent.

---

## Fonctionnalités

- **Compresser** — `.tar.zst` (Rapide / Normal / Max), `.tar.gz`, `.tar.xz`. Multicœur par défaut (`zstd -T0` / `pigz` / `xz -T0`).
- **Extraire ici** et **Extraire vers…** (choisissez la destination avec le sélecteur de dossier natif). Le smart-flatten évite les dossiers doublement imbriqués ; récupération partielle si une archive est tronquée.
- **Suppression forcée (Linux)** — retire ce que Windows ne peut pas : liens symboliques, nœuds de périphérique, FIFO/sockets, fichiers avec des caractères illégaux ou des collisions de casse. En parallèle et sûre pour les liens symboliques, avec un décompte de progression en direct.
- **Copier / Couper / Coller** via les commandes Linux `cp` / `mv` / canal `tar` — y compris **entre distributions**.
- **chmod +x**, **Ouvrir un terminal WSL ici**, **Copier comme chemin Linux**.
- **Opérations concurrentes** — lancez-en plusieurs à la fois ; chacune s'exécute dans sa propre fenêtre.
- **Interface en direct** — progression %, vitesse, nombre de threads, CPU %, taille, taux de compression, un sparkline vitesse/CPU, un journal détaillé, l'annulation et une fermeture automatique configurable.
- **Paramètres** (`config.json` + un panneau en forme d'engrenage) — voir [Configuration](#configuration).
- **13 langues**, suivant automatiquement la langue de votre système : `en, zh-Hant, zh-Hans, ja, es, fr, pt, ru, ar, hi, de, it, tr` (l'arabe est en RTL).

---

## Deux interfaces (installez l'une ou les deux)

| | **Interface A** | **Interface D** |
|---|---|---|
| Mécanisme | Menu de registre classique (HKCU) | DLL COM `IExplorerCommand` dans un **MSIX** sparse auto-signé |
| Où elle apparaît | Sous **« Afficher plus d'options »** (Maj+F10) | Au **niveau supérieur** du menu de Windows 11 |
| Admin requis | Non | Une fois, pour faire confiance au certificat |
| Sous-menus imbriqués | Oui (un sous-menu *Compresser*) | Non — Win11 n'autorise qu'un niveau de cascade, les éléments sont donc à plat |
| Idéal pour | Installation rapide, Win10, sans admin | L'expérience native de Win11 |

---

## Prérequis

- **Windows 10/11** avec **WSL2** et au moins une distribution installée.
- **Runtime WebView2** (intégré à Windows 11 ; préinstallé sur la plupart des Windows 10).
- Les outils Linux manquants (`zstd`, `pigz`, `pv`, `unzip`, …) sont installés automatiquement à la première utilisation (votre mot de passe sudo vous sera demandé) ; en cas d'échec, wslFile se rabat sur `.tar.xz` et vous indique comment résoudre le problème.

---

## Installation

### Interface A — menu classique (sans admin)

```powershell
cargo build --release
pwsh -File .\installer\Install-WslFileMenuA.ps1
# uninstall:  pwsh -File .\installer\Uninstall-WslFileMenuA.ps1
```

### Interface D — menu de niveau supérieur Win11 (MSIX auto-signé)

```powershell
# Build the DLL + GUI, create a self-signed cert, generate assets, pack + sign the sparse MSIX → packaging\out
pwsh -File .\packaging\Build-WslFileMsixD.ps1
# Trust the cert (one UAC prompt), register per-user, restart Explorer
pwsh -File .\packaging\Install-WslFileMenuD.ps1
# uninstall:  pwsh -File .\packaging\Uninstall-WslFileMenuD.ps1
```

> Un MSIX auto-signé doit faire l'objet d'une confiance au niveau de la machine (`LocalMachine\TrustedPeople`) — cette unique étape requiert des droits admin (une seule invite UAC). Après l'installation, l'Explorateur est redémarré pour que le gestionnaire se charge. Pour un déploiement tous-utilisateurs, ajoutez `-Machine` au script d'installation (en mode élevé).

---

## Comment l'utiliser

Faites un clic droit sur un **fichier**, un **dossier** ou l'**espace vide à l'intérieur d'un dossier** → **wslFile** → choisissez une action :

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

Tout ce qui comporte une progression ouvre la fenêtre GUI (montrée ci-dessus). Les actions instantanées (copier/couper, copier-chemin, ouvrir-terminal) s'exécutent silencieusement, sans fenêtre.

---

## Configuration

Les paramètres résident dans `%LOCALAPPDATA%\wslFile\config.json` — modifiez le fichier, ou cliquez sur le **⚙** dans n'importe quelle fenêtre de progression :

```json
{
  "autoClose": true,
  "autoCloseSeconds": 10,
  "theme": "system",
  "driveDistro": "",
  "autoInstall": true
}
```

| Clé | Signification |
|---|---|
| `autoClose` / `autoCloseSeconds` | Ferme automatiquement la fenêtre à la fin, après N secondes (`0` = jamais). |
| `theme` | `system` (suit Windows) / `light` / `dark`. |
| `driveDistro` | Quelle distribution exécute les opérations sur les fichiers de `C:\`. Vide = distribution WSL par défaut. Définissez par ex. `Ubuntu-26.04` si seule celle-ci a `zstd`, pour éviter de se rabattre sur `.tar.xz`. |
| `autoInstall` | Installe automatiquement les paquets manquants (ouvre un terminal pour le mot de passe sudo). S'il est désactivé, wslFile utilise simplement la solution de repli. |

---

## Architecture (espace de travail Cargo)

| Crate | Sortie | Rôle |
|---|---|---|
| `crates/wslfile-core` | lib (zéro dépendance externe) | Résolution chemin/distribution + toutes les opérations Linux et les constantes de scripts bash |
| `crates/wslfile-cli` | `wslfile` | CLI légère pour les tests / le scripting |
| `crates/wslfile-gui` | `wslfile-gui.exe` | Interface Tauri v2 — progression, détail, annulation, paramètres |
| `crates/wslfile-shell` | `wslfile_shell.dll` | Interface D : gestionnaire COM in-process `IExplorerCommand` (son propre espace de travail) |

La distribution WSL est analysée à partir du chemin UNC `\\wsl.localhost\<distro>\…` (jamais deviné via `wslpath`) ; `C:\…` correspond à `/mnt/c/…` via drvfs.

## Compilation depuis les sources

Requiert **Rust 1.96+**. L'interface D nécessite aussi le **Windows SDK** (`makeappx.exe` + `signtool.exe`). Les icônes de menu sont versionnées au format `.ico` et converties depuis les `.png` à la racine du projet (via `packaging/Convert-PngToIco.ps1`) lorsqu'ils sont présents ; les logos MSIX sont générés au moment de la compilation.

```powershell
cargo build --release                                   # core + cli + gui
cargo build --release --manifest-path crates\wslfile-shell\Cargo.toml   # shell DLL (panic=unwind)
```

---

## Signature de code et sécurité

L'interface D est **auto-signée** pour le développement et le partage interne. Le projet prévoit de candidater auprès de **[SignPath Foundation](https://signpath.org/)** (signature de code OV gratuite pour les projets open source) afin que les paquets MSIX publiés soient publiquement approuvés. (Les certificats à confiance publique d'Azure Trusted Signing ne sont pas disponibles dans toutes les régions, y compris Taïwan.)

## Limitations

- Une même sélection multiple ne peut pas mélanger différentes distributions WSL, ni un lecteur Windows + WSL, dans une seule opération (v1).
- Les icônes de menu de l'interface D s'affichent dans l'emplacement Win11 fixe de 16 epx ; augmentez la mise à l'échelle de l'affichage de Windows pour les agrandir (ainsi que le reste du menu).
- *Extraire vers…* entre deux distributions différentes n'est pas encore pris en charge.

## Feuille de route

- [x] Interface A — menu de registre + installeur
- [x] GUI de progression Tauri
- [x] Copier / Couper / Coller (sémantique Linux)
- [x] Interface D — DLL IExplorerCommand + MSIX auto-signé (menu de niveau supérieur)
- [x] Paramètres `config.json` + panneau de paramètres + opérations concurrentes
- [ ] Publication open source + signature SignPath Foundation

## Licence et crédits

MIT — voir [LICENSE](../../LICENSE). Icônes de statistiques/menu de [Lucide](https://lucide.dev/) (ISC). Construit avec [Tauri](https://tauri.app/), [windows-rs](https://github.com/microsoft/windows-rs) et [rfd](https://github.com/PolyMeilex/rfd).
