<div align="center">

# wslFile

**Windows'un yapamadığı Linux dosya işlemlerini yapın — doğrudan Dosya Gezgini sağ tık menüsünden.**

WSL + Linux komutları ile çalışır; canlı ilerlemeyi, hızı ve ayrıntılı bir günlüğü gösteren küçük yerel bir arayüze sahiptir.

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
[Italiano](README.it.md) ·
Türkçe

<img src="../images/progress.png" alt="wslFile ilerleme penceresi" width="420">

<sub><i>İlerleme penceresi süreyi, hızı, iş parçacıklarını, CPU'yu, boyutu ve sıkıştırma oranını gösterir. Arayüz, Windows görüntüleme dilinizi takip eder (burada Geleneksel Çince gösterilmektedir).</i></sub>

</div>

---

## Neden wslFile?

Windows ile birlikte **WSL** kullanıyorsanız, Linux semantiği gerektirdikleri için Dosya Gezgini'nin basitçe yapamadığı şeylerle sürekli karşılaşırsınız:

- Bir **Linux symlink**'ini doğru şekilde silemez (ya onu takip eder ya da reddeder).
- `tar` yapıp çok çekirdekli olarak **`.tar.zst` / `.tar.gz` / `.tar.xz`** biçimine sıkıştıramaz.
- İndirdiğiniz bir betiğin **çalıştırma bitini** (`chmod +x`) ayarlayamaz.
- Dosyaları **Linux izinlerini, symlink'leri ve özel dosyaları** koruyarak kopyalayamaz/taşıyamaz.

Her zamanki çözüm, bir terminale girip elle `wsl tar ...`, `wsl chmod ...`, `wsl rm ...` yazmaktır. **wslFile** tüm bunları bir sağ tıka dönüştürür — ve yanıp sönen bir imleç yerine size gerçek bir ilerleme çubuğu gösterir.

### Kullanım senaryoları

- **Bir Linux derleme sunucusundan `release.tar.zst` indirdiniz.** Sağ tık → wslFile → *Buraya çıkar* (veya *Şuraya çıkar…*). Eksikse `zstd`'yi otomatik kurar, çıkarma ilerlemesini gösterir ve iç içe çift bir `release/release/` klasörü oluşturmaktan kaçınır.
- **Bir klasörde Windows'un silmeyi reddettiği Linux symlink'leri var.** Sağ tık → wslFile → *Zorla sil (Linux)*. Bunları güvenli bir şekilde (bağlantıyı siler, asla takip etmez), paralel olarak ve canlı bir sayaç ile kaldırır.
- **Bir depoyu klonladınız ve `./build.sh` "Permission denied" diyor.** `build.sh` üzerine sağ tık → wslFile → *chmod +x*.
- **Büyük bir proje klasörünü hızlıca arşivlemek istiyorsunuz.** Sağ tık → wslFile → *Sıkıştır* → *Hızlı .tar.zst (çok çekirdekli)*. Tüm CPU çekirdeklerini doldurur ve MB/s + bir hız grafiği gösterir.
- **İki WSL dağıtımı arasında (veya WSL ↔ bir Windows sürücüsü arasında) dosyaları izinleri bozulmadan taşıyın.** Kaynakta *Kopyala (WSL)* / *Kes (WSL)*, ardından hedefte *Yapıştır (WSL)* — sahipliğin, modların ve symlink'lerin korunması için bir `tar` borusu kullanır.

---

## Özellikler

- **Sıkıştır** — `.tar.zst` (Hızlı / Normal / Maks), `.tar.gz`, `.tar.xz`. Varsayılan olarak çok çekirdekli (`zstd -T0` / `pigz` / `xz -T0`).
- **Buraya çıkar** ve **Şuraya çıkar…** (hedefi yerel klasör seçici ile belirleyin). Akıllı düzleştirme iç içe çift klasörlerden kaçınır; bir arşiv kesilirse kısmi kurtarma sağlar.
- **Zorla sil (Linux)** — Windows'un yapamadığını kaldırır: symlink'ler, aygıt düğümleri, FIFO/soketler, geçersiz karakterli veya büyük/küçük harf çakışması olan dosyalar. Paralel ve symlink açısından güvenli, canlı bir ilerleme sayacı ile.
- **Kopyala / Kes / Yapıştır** — Linux `cp` / `mv` / `tar`-borusu ile — **dağıtımlar arası** dahil.
- **chmod +x**, **Burada WSL terminali aç**, **Linux yolu olarak kopyala**.
- **Eşzamanlı işlemler** — birkaç tanesini aynı anda başlatın; her biri kendi penceresinde çalışır.
- **Canlı arayüz** — ilerleme %, hız, iş parçacığı sayısı, CPU %, boyut, sıkıştırma oranı, bir hız/CPU mini grafiği, ayrıntılı günlük, iptal ve yapılandırılabilir otomatik kapatma.
- **Ayarlar** (`config.json` + bir dişli paneli) — bkz. [Yapılandırma](#yapılandırma).
- **13 dil**, sistem dilinizi otomatik olarak takip eder: `en, zh-Hant, zh-Hans, ja, es, fr, pt, ru, ar, hi, de, it, tr` (Arapça RTL'dir).

---

## İki ön uç (birini veya her ikisini kurun)

| | **Ön uç A** | **Ön uç D** |
|---|---|---|
| Mekanizma | Eski kayıt defteri menüsü (HKCU) | Kendinden imzalı seyrek bir **MSIX** içinde `IExplorerCommand` COM DLL |
| Nerede görünür | **"Diğer seçenekleri göster"** altında (Shift+F10) | Windows 11 menüsünün **en üst düzeyinde** |
| Yönetici gerekli mi | Hayır | Bir kez, sertifikaya güvenmek için |
| İç içe alt menüler | Evet (bir *Sıkıştır* alt menüsü) | Hayır — Win11 tek kademeli açılıma izin verir, bu yüzden öğeler düzdür |
| En uygun | Hızlı kurulum, Win10, yönetici yok | Yerel Win11 deneyimi |

---

## Gereksinimler

- **WSL2** ve en az bir dağıtımın kurulu olduğu **Windows 10/11**.
- **WebView2 runtime** (Windows 11'de yerleşiktir; çoğu Windows 10'da önceden kuruludur).
- Eksik Linux araçları (`zstd`, `pigz`, `pv`, `unzip`, …) ilk kullanımda otomatik kurulur (sudo parolanız istenir); bu başarısız olursa, wslFile `.tar.xz` biçimine geri döner ve nasıl düzelteceğinizi söyler.

---

## Kurulum

### Ön uç A — eski menü (yönetici yok)

```powershell
cargo build --release
pwsh -File .\installer\Install-WslFileMenuA.ps1
# uninstall:  pwsh -File .\installer\Uninstall-WslFileMenuA.ps1
```

### Ön uç D — en üst düzey Win11 menüsü (kendinden imzalı MSIX)

```powershell
# Build the DLL + GUI, create a self-signed cert, generate assets, pack + sign the sparse MSIX → packaging\out
pwsh -File .\packaging\Build-WslFileMsixD.ps1
# Trust the cert (one UAC prompt), register per-user, restart Explorer
pwsh -File .\packaging\Install-WslFileMenuD.ps1
# uninstall:  pwsh -File .\packaging\Uninstall-WslFileMenuD.ps1
```

> Kendinden imzalı bir MSIX, makine düzeyinde (`LocalMachine\TrustedPeople`) güvenilir kılınmalıdır — bu tek adım yönetici gerektirir (tek bir UAC istemi). Kurulumdan sonra, işleyicinin yüklenmesi için Gezgin yeniden başlatılır. Tüm kullanıcılar için dağıtımda kurulum betiğine `-Machine` ekleyin (yükseltilmiş).

---

## Nasıl kullanılır

Bir **dosya**, bir **klasör** veya **bir klasörün içindeki boş alana** sağ tıklayın → **wslFile** → bir eylem seçin:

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

İlerlemesi olan her şey GUI penceresini açar (yukarıda gösterilmiştir). Anlık eylemler (kopyala/kes, yolu kopyala, terminal aç) pencere olmadan sessizce çalışır.

---

## Yapılandırma

Ayarlar `%LOCALAPPDATA%\wslFile\config.json` konumunda bulunur — dosyayı düzenleyin veya herhangi bir ilerleme penceresindeki **⚙** simgesine tıklayın:

```json
{
  "autoClose": true,
  "autoCloseSeconds": 10,
  "theme": "system",
  "driveDistro": "",
  "autoInstall": true
}
```

| Anahtar | Anlamı |
|---|---|
| `autoClose` / `autoCloseSeconds` | İş bittiğinde pencereyi N saniye sonra otomatik kapat (`0` = asla). |
| `theme` | `system` (Windows'u takip et) / `light` / `dark`. |
| `driveDistro` | `C:\` dosyalarındaki işlemleri hangi dağıtımın çalıştıracağı. Boş = WSL varsayılanı. `.tar.xz` biçimine geri dönmekten kaçınmak için, yalnızca onda `zstd` varsa örneğin `Ubuntu-26.04` olarak ayarlayın. |
| `autoInstall` | Eksik paketleri otomatik kur (sudo parolası için bir terminal aç). Kapalıysa, wslFile yalnızca geri dönüş seçeneğini kullanır. |

---

## Mimari (Cargo workspace)

| Crate | Çıktı | Rol |
|---|---|---|
| `crates/wslfile-core` | lib (sıfır harici bağımlılık) | Yol/dağıtım çözümleme + tüm Linux işlemleri ve bash betiği sabitleri |
| `crates/wslfile-cli` | `wslfile` | Test / betikleme için ince CLI |
| `crates/wslfile-gui` | `wslfile-gui.exe` | Tauri v2 GUI — ilerleme, ayrıntı, iptal, ayarlar |
| `crates/wslfile-shell` | `wslfile_shell.dll` | Ön uç D: `IExplorerCommand` süreç içi COM işleyicisi (kendi workspace'i) |

WSL dağıtımı `\\wsl.localhost\<distro>\…` UNC yolundan ayrıştırılır (asla `wslpath` ile tahmin edilmez); `C:\…`, drvfs aracılığıyla `/mnt/c/…` ile eşlenir.

## Kaynaktan derleme

**Rust 1.96+** gerektirir. Ön uç D ayrıca **Windows SDK** (`makeappx.exe` + `signtool.exe`) gerektirir. Menü simgeleri `.ico` olarak işlenir ve mevcut olduğunda proje kök dizinindeki `.png`'den (`packaging/Convert-PngToIco.ps1` aracılığıyla) dönüştürülür; MSIX logoları derleme sırasında üretilir.

```powershell
cargo build --release                                   # core + cli + gui
cargo build --release --manifest-path crates\wslfile-shell\Cargo.toml   # shell DLL (panic=unwind)
```

---

## Kod imzalama ve güvenlik

Ön uç D, geliştirme ve dahili paylaşım için **kendinden imzalıdır**. Plan, yayınlanan MSIX paketlerinin kamuoyunca güvenilir olması için **[SignPath Foundation](https://signpath.org/)**'a (açık kaynak projeleri için ücretsiz OV kod imzalama) başvurmaktır. (Azure Trusted Signing'in kamu güveni sertifikaları, Tayvan dahil her bölgede mevcut değildir.)

## Sınırlamalar

- Tek bir çoklu seçim, tek bir işlemde farklı WSL dağıtımlarını veya bir Windows sürücüsü + WSL'i karıştıramaz (v1).
- Ön uç D menü simgeleri sabit Win11 16-epx yuvasında işlenir; bunları (ve menünün geri kalanını) büyütmek için Windows görüntüleme ölçeklendirmesini yükseltin.
- İki farklı dağıtım arasında *Şuraya çıkar…* henüz desteklenmiyor.

## Yol haritası

- [x] Ön uç A — kayıt defteri menüsü + yükleyici
- [x] Tauri ilerleme GUI'si
- [x] Kopyala / Kes / Yapıştır (Linux semantiği)
- [x] Ön uç D — IExplorerCommand DLL + kendinden imzalı MSIX (en üst düzey menü)
- [x] `config.json` ayarları + ayarlar paneli + eşzamanlı işlemler
- [ ] Açık kaynak yayını + SignPath Foundation imzalama

## Lisans ve teşekkürler

MIT — bkz. [LICENSE](../../LICENSE). İstatistik/menü simgeleri [Lucide](https://lucide.dev/) kaynağından (ISC). [Tauri](https://tauri.app/), [windows-rs](https://github.com/microsoft/windows-rs) ve [rfd](https://github.com/PolyMeilex/rfd) ile geliştirilmiştir.
