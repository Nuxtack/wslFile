<div align="center">

# wslFile

**Realiza las operaciones de archivos de Linux que Windows no puede — directamente desde el menú contextual del Explorador de archivos.**

Impulsado por WSL + comandos de Linux, con una pequeña interfaz gráfica nativa que muestra el progreso en vivo, la velocidad y un registro de detalles.

![license](https://img.shields.io/badge/license-MIT-blue) ![platform](https://img.shields.io/badge/platform-Windows%2010%2F11-0078d6) ![requires](https://img.shields.io/badge/requires-WSL2-4e3730) ![lang](https://img.shields.io/badge/i18n-13%20languages-success)

[English](../../README.md) ·
[繁體中文](README.zh-Hant.md) ·
[简体中文](README.zh-Hans.md) ·
[日本語](README.ja.md) ·
Español ·
[Français](README.fr.md) ·
[Português](README.pt.md) ·
[Русский](README.ru.md) ·
[العربية](README.ar.md) ·
[हिन्दी](README.hi.md) ·
[Deutsch](README.de.md) ·
[Italiano](README.it.md) ·
[Türkçe](README.tr.md)

<img src="../images/progress.png" alt="wslFile progress window" width="420">

<sub><i>La ventana de progreso muestra el tiempo, la velocidad, los hilos, la CPU, el tamaño y la relación de compresión. La interfaz sigue el idioma de visualización de Windows (aquí se muestra en chino tradicional).</i></sub>

</div>

---

## ¿Por qué wslFile?

Si usas **WSL** junto con Windows, no dejas de toparte con cosas que el Explorador de archivos simplemente no puede hacer, porque requieren la semántica de Linux:

- No puede eliminar correctamente un **enlace simbólico de Linux** (lo sigue o se niega).
- No puede hacer `tar` + comprimir con varios núcleos a **`.tar.zst` / `.tar.gz` / `.tar.xz`**.
- No puede establecer el **bit de ejecución** (`chmod +x`) en un script que descargaste.
- No puede copiar/mover archivos preservando los **permisos de Linux, los enlaces simbólicos y los archivos especiales**.

La solución habitual es abrir una terminal y escribir `wsl tar ...`, `wsl chmod ...`, `wsl rm ...` a mano. **wslFile** convierte todo eso en un clic derecho — y te muestra una barra de progreso real en lugar de un cursor parpadeante.

### Escenarios de uso

- **Descargaste `release.tar.zst` de un servidor de compilación de Linux.** Clic derecho → wslFile → *Extraer aquí* (o *Extraer en…*). Instala automáticamente `zstd` si falta, muestra el progreso de la extracción y evita crear una carpeta doblemente anidada `release/release/`.
- **Una carpeta tiene enlaces simbólicos de Linux que Windows se niega a eliminar.** Clic derecho → wslFile → *Eliminación forzada (Linux)*. Los elimina de forma segura (borra el enlace, nunca lo sigue), en paralelo, con un recuento en vivo.
- **Clonaste un repositorio y `./build.sh` dice «Permiso denegado».** Clic derecho en `build.sh` → wslFile → *chmod +x*.
- **Quieres archivar rápidamente una carpeta de proyecto grande.** Clic derecho → wslFile → *Comprimir* → *Rápido .tar.zst (varios núcleos)*. Satura todos los núcleos de la CPU y muestra MB/s + un gráfico de velocidad.
- **Mueve archivos entre dos distribuciones de WSL (o WSL ↔ una unidad de Windows) con los permisos intactos.** *Copiar (WSL)* / *Cortar (WSL)* en el origen, luego *Pegar (WSL)* en el destino — usa una tubería `tar` para que la propiedad, los modos y los enlaces simbólicos sobrevivan.

---

## Características

- **Comprimir** — `.tar.zst` (Rápido / Normal / Máximo), `.tar.gz`, `.tar.xz`. Varios núcleos de forma predeterminada (`zstd -T0` / `pigz` / `xz -T0`).
- **Extraer aquí** y **Extraer en…** (elige el destino con el selector de carpetas nativo). El aplanamiento inteligente evita carpetas doblemente anidadas; recuperación parcial si un archivo está truncado.
- **Eliminación forzada (Linux)** — elimina lo que Windows no puede: enlaces simbólicos, nodos de dispositivo, FIFO/sockets, archivos con caracteres ilegales o colisiones de mayúsculas/minúsculas. En paralelo y seguro para enlaces simbólicos, con un recuento de progreso en vivo.
- **Copiar / Cortar / Pegar** mediante `cp` / `mv` / tubería `tar` de Linux — incluyendo **entre distribuciones**.
- **chmod +x**, **Abrir terminal de WSL aquí**, **Copiar como ruta de Linux**.
- **Operaciones concurrentes** — inicia varias a la vez; cada una se ejecuta en su propia ventana.
- **Interfaz en vivo** — % de progreso, velocidad, número de hilos, % de CPU, tamaño, relación de compresión, una minigráfica de velocidad/CPU, un registro de detalles, cancelar y cierre automático configurable.
- **Configuración** (`config.json` + un panel de engranaje) — consulta [Configuración](#configuración).
- **13 idiomas**, siguiendo automáticamente el idioma de tu sistema: `en, zh-Hant, zh-Hans, ja, es, fr, pt, ru, ar, hi, de, it, tr` (el árabe es RTL).

---

## Dos interfaces (instala una o ambas)

| | **Interfaz A** | **Interfaz D** |
|---|---|---|
| Mecanismo | Menú heredado del registro (HKCU) | DLL COM `IExplorerCommand` en un **MSIX** disperso autofirmado |
| Dónde aparece | Bajo **«Mostrar más opciones»** (Mayús+F10) | **Nivel superior** del menú de Windows 11 |
| Requiere administrador | No | Una vez, para confiar en el certificado |
| Submenús anidados | Sí (un submenú *Comprimir*) | No — Win11 permite un nivel de cascada, así que los elementos están planos |
| Ideal para | Instalación rápida, Win10, sin administrador | La experiencia nativa de Win11 |

---

## Requisitos

- **Windows 10/11** con **WSL2** y al menos una distribución instalada.
- **Runtime de WebView2** (integrado en Windows 11; preinstalado en la mayoría de Windows 10).
- Las herramientas de Linux que falten (`zstd`, `pigz`, `pv`, `unzip`, …) se instalan automáticamente en el primer uso (se te pedirá tu contraseña de sudo); si eso falla, wslFile recurre a `.tar.xz` y te indica cómo solucionarlo.

---

## Instalación

### Interfaz A — menú heredado (sin administrador)

```powershell
cargo build --release
pwsh -File .\installer\Install-WslFileMenuA.ps1
# uninstall:  pwsh -File .\installer\Uninstall-WslFileMenuA.ps1
```

### Interfaz D — menú de nivel superior de Win11 (MSIX autofirmado)

```powershell
# Build the DLL + GUI, create a self-signed cert, generate assets, pack + sign the sparse MSIX → packaging\out
pwsh -File .\packaging\Build-WslFileMsixD.ps1
# Trust the cert (one UAC prompt), register per-user, restart Explorer
pwsh -File .\packaging\Install-WslFileMenuD.ps1
# uninstall:  pwsh -File .\packaging\Uninstall-WslFileMenuD.ps1
```

> Un MSIX autofirmado debe ser de confianza a nivel de máquina (`LocalMachine\TrustedPeople`) — ese único paso requiere administrador (un solo aviso de UAC). Tras la instalación, el Explorador se reinicia para que el controlador se cargue. Para una implementación para todos los usuarios, añade `-Machine` al script de instalación (con privilegios elevados).

---

## Cómo usar

Haz clic derecho en un **archivo**, una **carpeta** o el **espacio vacío dentro de una carpeta** → **wslFile** → elige una acción:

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

Cualquier cosa con progreso abre la ventana de la interfaz gráfica (mostrada arriba). Las acciones instantáneas (copiar/cortar, copiar ruta, abrir terminal) se ejecutan en silencio sin ventana.

---

## Configuración

La configuración reside en `%LOCALAPPDATA%\wslFile\config.json` — edita el archivo o haz clic en el **⚙** de cualquier ventana de progreso:

```json
{
  "autoClose": true,
  "autoCloseSeconds": 10,
  "theme": "system",
  "driveDistro": "",
  "autoInstall": true
}
```

| Clave | Significado |
|---|---|
| `autoClose` / `autoCloseSeconds` | Cierra automáticamente la ventana al terminar, tras N segundos (`0` = nunca). |
| `theme` | `system` (seguir a Windows) / `light` / `dark`. |
| `driveDistro` | Qué distribución ejecuta las operaciones en los archivos de `C:\`. Vacío = predeterminada de WSL. Establece, p. ej., `Ubuntu-26.04` si solo esa tiene `zstd`, para evitar recurrir a `.tar.xz`. |
| `autoInstall` | Instala automáticamente los paquetes que falten (abre una terminal para la contraseña de sudo). Si está desactivado, wslFile simplemente usa la alternativa. |

---

## Arquitectura (espacio de trabajo de Cargo)

| Crate | Salida | Función |
|---|---|---|
| `crates/wslfile-core` | lib (sin dependencias externas) | Resolución de rutas/distribuciones + todas las operaciones de Linux y constantes de scripts de bash |
| `crates/wslfile-cli` | `wslfile` | CLI ligera para pruebas / scripting |
| `crates/wslfile-gui` | `wslfile-gui.exe` | Interfaz gráfica Tauri v2 — progreso, detalle, cancelar, configuración |
| `crates/wslfile-shell` | `wslfile_shell.dll` | Interfaz D: controlador COM `IExplorerCommand` en proceso (su propio espacio de trabajo) |

La distribución de WSL se analiza a partir de la ruta UNC `\\wsl.localhost\<distro>\…` (nunca se adivina con `wslpath`); `C:\…` se asigna a `/mnt/c/…` mediante drvfs.

## Compilar desde el código fuente

Requiere **Rust 1.96+**. La interfaz D también requiere el **Windows SDK** (`makeappx.exe` + `signtool.exe`). Los iconos del menú se incluyen como `.ico` y se convierten desde el `.png` de la raíz del proyecto (mediante `packaging/Convert-PngToIco.ps1`) cuando están presentes; los logotipos de MSIX se generan en tiempo de compilación.

```powershell
cargo build --release                                   # core + cli + gui
cargo build --release --manifest-path crates\wslfile-shell\Cargo.toml   # shell DLL (panic=unwind)
```

---

## Firma de código y seguridad

La interfaz D está **autofirmada** para desarrollo y uso compartido interno. El plan es solicitar la **[SignPath Foundation](https://signpath.org/)** (firma de código OV gratuita para proyectos de código abierto) para que los paquetes MSIX publicados sean de confianza pública. (Los certificados de confianza pública de Azure Trusted Signing no están disponibles en todas las regiones, incluida Taiwán.)

## Limitaciones

- Una sola selección múltiple no puede mezclar distintas distribuciones de WSL, ni una unidad de Windows + WSL, en una única operación (v1).
- Los iconos del menú de la interfaz D se renderizan en la ranura fija de 16 epx de Win11; aumenta la escala de visualización de Windows para hacerlos (y el resto del menú) más grandes.
- *Extraer en…* entre dos distribuciones distintas aún no está soportado.

## Hoja de ruta

- [x] Interfaz A — menú del registro + instalador
- [x] Interfaz gráfica de progreso Tauri
- [x] Copiar / Cortar / Pegar (semántica de Linux)
- [x] Interfaz D — DLL IExplorerCommand + MSIX autofirmado (menú de nivel superior)
- [x] Configuración de `config.json` + panel de configuración + operaciones concurrentes
- [ ] Lanzamiento de código abierto + firma con SignPath Foundation

## Licencia y créditos

MIT — consulta [LICENSE](../../LICENSE). Iconos de estadísticas/menú de [Lucide](https://lucide.dev/) (ISC). Construido con [Tauri](https://tauri.app/), [windows-rs](https://github.com/microsoft/windows-rs) y [rfd](https://github.com/PolyMeilex/rfd).
