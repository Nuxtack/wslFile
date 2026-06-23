<div align="center">

# wslFile

**Faça as operações de ficheiros Linux que o Windows não consegue — diretamente no menu de contexto do Explorador de Ficheiros.**

Funciona com WSL + comandos Linux, com uma pequena GUI nativa que mostra o progresso em tempo real, a velocidade e um registo detalhado.

![license](https://img.shields.io/badge/license-MIT-blue) ![platform](https://img.shields.io/badge/platform-Windows%2010%2F11-0078d6) ![requires](https://img.shields.io/badge/requires-WSL2-4e3730) ![lang](https://img.shields.io/badge/i18n-13%20languages-success)

[English](../../README.md) ·
[繁體中文](README.zh-Hant.md) ·
[简体中文](README.zh-Hans.md) ·
[日本語](README.ja.md) ·
[Español](README.es.md) ·
[Français](README.fr.md) ·
Português ·
[Русский](README.ru.md) ·
[العربية](README.ar.md) ·
[हिन्दी](README.hi.md) ·
[Deutsch](README.de.md) ·
[Italiano](README.it.md) ·
[Türkçe](README.tr.md)

<img src="../images/progress.png" alt="wslFile progress window" width="420">

<sub><i>A janela de progresso mostra o tempo, a velocidade, os threads, o CPU, o tamanho e a taxa de compressão. A interface segue o idioma de visualização do Windows (aqui mostrado em chinês tradicional).</i></sub>

</div>

---

## Porquê o wslFile?

Se usa **WSL** juntamente com o Windows, depara-se constantemente com coisas que o Explorador de Ficheiros simplesmente não consegue fazer, porque precisam de semântica Linux:

- Não consegue eliminar corretamente um **symlink Linux** (segue-o, ou recusa-se).
- Não consegue fazer `tar` + compressão multinúcleo para **`.tar.zst` / `.tar.gz` / `.tar.xz`**.
- Não consegue definir o **bit de execução** (`chmod +x`) num script que descarregou.
- Não consegue copiar/mover ficheiros preservando **permissões Linux, symlinks e ficheiros especiais**.

A solução habitual é abrir um terminal e escrever `wsl tar ...`, `wsl chmod ...`, `wsl rm ...` à mão. O **wslFile** transforma tudo isto num clique direito — e mostra-lhe uma verdadeira barra de progresso em vez de um cursor a piscar.

### Cenários de utilização

- **Descarregou `release.tar.zst` de um servidor de build Linux.** Clique direito → wslFile → *Extrair aqui* (ou *Extrair para…*). Instala automaticamente o `zstd` se estiver em falta, mostra o progresso da extração e evita criar uma pasta com aninhamento duplo `release/release/`.
- **Uma pasta tem symlinks Linux que o Windows se recusa a eliminar.** Clique direito → wslFile → *Eliminação forçada (Linux)*. Remove-os de forma segura (elimina o link, nunca o segue), em paralelo, com uma contagem em tempo real.
- **Clonou um repositório e `./build.sh` diz "Permission denied".** Clique direito em `build.sh` → wslFile → *chmod +x*.
- **Quer arquivar rapidamente uma pasta de projeto grande.** Clique direito → wslFile → *Comprimir* → *Rápido .tar.zst (multinúcleo)*. Satura todos os núcleos do CPU e mostra MB/s + um gráfico de velocidade.
- **Mover ficheiros entre duas distros WSL (ou WSL ↔ uma unidade Windows) com as permissões intactas.** *Copiar (WSL)* / *Recortar (WSL)* na origem, depois *Colar (WSL)* no destino — usa um pipe `tar` para que a propriedade, os modos e os symlinks sobrevivam.

---

## Funcionalidades

- **Comprimir** — `.tar.zst` (Rápido / Normal / Máximo), `.tar.gz`, `.tar.xz`. Multinúcleo por predefinição (`zstd -T0` / `pigz` / `xz -T0`).
- **Extrair aqui** e **Extrair para…** (escolha o destino com o seletor de pastas nativo). O smart-flatten evita pastas com aninhamento duplo; recuperação parcial se um arquivo estiver truncado.
- **Eliminação forçada (Linux)** — remove o que o Windows não consegue: symlinks, nós de dispositivos, FIFO/sockets, ficheiros com caracteres ilegais ou colisões de maiúsculas/minúsculas. Paralela e segura para symlinks, com uma contagem de progresso em tempo real.
- **Copiar / Recortar / Colar** via `cp` / `mv` / pipe `tar` do Linux — incluindo **entre distros**.
- **chmod +x**, **Abrir terminal WSL aqui**, **Copiar como caminho Linux**.
- **Operações simultâneas** — inicie várias ao mesmo tempo; cada uma corre na sua própria janela.
- **GUI em tempo real** — progresso %, velocidade, número de threads, CPU %, tamanho, taxa de compressão, um sparkline de velocidade/CPU, um registo detalhado, cancelamento e fecho automático configurável.
- **Definições** (`config.json` + um painel de engrenagem) — ver [Configuração](#configuração).
- **13 idiomas**, seguindo automaticamente o idioma do seu sistema: `en, zh-Hant, zh-Hans, ja, es, fr, pt, ru, ar, hi, de, it, tr` (o árabe é RTL).

---

## Dois front-ends (instale um ou ambos)

| | **Front-end A** | **Front-end D** |
|---|---|---|
| Mecanismo | Menu de registo legado (HKCU) | DLL COM `IExplorerCommand` num **MSIX** esparso autoassinado |
| Onde aparece | Em **"Mostrar mais opções"** (Shift+F10) | **Nível superior** do menu do Windows 11 |
| Necessita de administrador | Não | Uma vez, para confiar no certificado |
| Submenus aninhados | Sim (um submenu *Comprimir*) | Não — o Win11 permite um nível de cascata, por isso os itens são planos |
| Melhor para | Instalação rápida, Win10, sem administrador | A experiência nativa do Win11 |

---

## Requisitos

- **Windows 10/11** com **WSL2** e pelo menos uma distro instalada.
- **WebView2 runtime** (integrado no Windows 11; pré-instalado na maioria dos Windows 10).
- As ferramentas Linux em falta (`zstd`, `pigz`, `pv`, `unzip`, …) são instaladas automaticamente na primeira utilização (ser-lhe-á pedida a sua palavra-passe de sudo); se isso falhar, o wslFile recorre ao `.tar.xz` e diz-lhe como resolver.

---

## Instalação

### Front-end A — menu legado (sem administrador)

```powershell
cargo build --release
pwsh -File .\installer\Install-WslFileMenuA.ps1
# uninstall:  pwsh -File .\installer\Uninstall-WslFileMenuA.ps1
```

### Front-end D — menu de nível superior do Win11 (MSIX autoassinado)

```powershell
# Build the DLL + GUI, create a self-signed cert, generate assets, pack + sign the sparse MSIX → packaging\out
pwsh -File .\packaging\Build-WslFileMsixD.ps1
# Trust the cert (one UAC prompt), register per-user, restart Explorer
pwsh -File .\packaging\Install-WslFileMenuD.ps1
# uninstall:  pwsh -File .\packaging\Uninstall-WslFileMenuD.ps1
```

> Um MSIX autoassinado tem de ser confiável ao nível da máquina (`LocalMachine\TrustedPeople`) — esse único passo necessita de administrador (um único pedido UAC). Após a instalação, o Explorador é reiniciado para que o handler seja carregado. Para uma implementação para todos os utilizadores, adicione `-Machine` ao script de instalação (com elevação).

---

## Como usar

Clique direito num **ficheiro**, numa **pasta** ou no **espaço vazio dentro de uma pasta** → **wslFile** → escolha uma ação:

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

Tudo o que tem progresso abre a janela da GUI (mostrada acima). As ações instantâneas (copiar/recortar, copiar-caminho, abrir-terminal) correm silenciosamente, sem janela.

---

## Configuração

As definições residem em `%LOCALAPPDATA%\wslFile\config.json` — edite o ficheiro, ou clique no **⚙** em qualquer janela de progresso:

```json
{
  "autoClose": true,
  "autoCloseSeconds": 10,
  "theme": "system",
  "driveDistro": "",
  "autoInstall": true
}
```

| Chave | Significado |
|---|---|
| `autoClose` / `autoCloseSeconds` | Fechar a janela automaticamente ao concluir, após N segundos (`0` = nunca). |
| `theme` | `system` (seguir o Windows) / `light` / `dark`. |
| `driveDistro` | Qual a distro que executa as operações em ficheiros `C:\`. Vazio = predefinição do WSL. Defina, por exemplo, `Ubuntu-26.04` se só esta tiver o `zstd`, para evitar recorrer ao `.tar.xz`. |
| `autoInstall` | Instalar automaticamente os pacotes em falta (abre um terminal para a palavra-passe de sudo). Se desligado, o wslFile usa apenas o recurso alternativo. |

---

## Arquitetura (workspace Cargo)

| Crate | Saída | Papel |
|---|---|---|
| `crates/wslfile-core` | lib (zero dependências externas) | Resolução de caminho/distro + todas as operações Linux e constantes de bash-script |
| `crates/wslfile-cli` | `wslfile` | CLI fina para testes / scripting |
| `crates/wslfile-gui` | `wslfile-gui.exe` | GUI Tauri v2 — progresso, detalhe, cancelamento, definições |
| `crates/wslfile-shell` | `wslfile_shell.dll` | Front-end D: handler COM in-process `IExplorerCommand` (o seu próprio workspace) |

A distro WSL é analisada a partir do caminho UNC `\\wsl.localhost\<distro>\…` (nunca adivinhada via `wslpath`); `C:\…` mapeia para `/mnt/c/…` via drvfs.

## Compilar a partir do código-fonte

Necessita de **Rust 1.96+**. O Front-end D também necessita do **Windows SDK** (`makeappx.exe` + `signtool.exe`). Os ícones do menu são incluídos como `.ico` e convertidos a partir do `.png` na raiz do projeto (via `packaging/Convert-PngToIco.ps1`) quando presentes; os logótipos MSIX são gerados no momento da compilação.

```powershell
cargo build --release                                   # core + cli + gui
cargo build --release --manifest-path crates\wslfile-shell\Cargo.toml   # shell DLL (panic=unwind)
```

---

## Assinatura de código e segurança

O Front-end D é **autoassinado** para desenvolvimento e partilha interna. O plano é candidatar-se à **[SignPath Foundation](https://signpath.org/)** (assinatura de código OV gratuita para projetos open-source) para que os pacotes MSIX lançados sejam publicamente confiáveis. (Os certificados de confiança pública do Azure Trusted Signing não estão disponíveis em todas as regiões, incluindo Taiwan.)

## Limitações

- Uma seleção múltipla não pode misturar diferentes distros WSL, ou uma unidade Windows + WSL, numa única operação (v1).
- Os ícones do menu do Front-end D são renderizados no slot fixo de 16-epx do Win11; aumente a escala de visualização do Windows para os tornar (e ao resto do menu) maiores.
- *Extrair para…* entre duas distros diferentes ainda não é suportado.

## Roteiro

- [x] Front-end A — menu de registo + instalador
- [x] GUI de progresso Tauri
- [x] Copiar / Recortar / Colar (semântica Linux)
- [x] Front-end D — DLL IExplorerCommand + MSIX autoassinado (menu de nível superior)
- [x] Definições `config.json` + painel de definições + operações simultâneas
- [ ] Lançamento open-source + assinatura pela SignPath Foundation

## Licença e créditos

MIT — ver [LICENSE](../../LICENSE). Ícones de estatísticas/menu da [Lucide](https://lucide.dev/) (ISC). Construído com [Tauri](https://tauri.app/), [windows-rs](https://github.com/microsoft/windows-rs) e [rfd](https://github.com/PolyMeilex/rfd).
