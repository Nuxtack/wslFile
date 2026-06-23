<div align="center">

# wslFile

**Linux फ़ाइल ऑपरेशन करें जो Windows नहीं कर सकता — सीधे File Explorer के राइट-क्लिक मेनू से।**

WSL + Linux कमांड द्वारा संचालित, एक छोटे नेटिव GUI के साथ जो लाइव प्रगति, गति और एक विस्तृत लॉग दिखाता है।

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
हिन्दी ·
[Deutsch](README.de.md) ·
[Italiano](README.it.md) ·
[Türkçe](README.tr.md)

<img src="../images/progress.png" alt="wslFile progress window" width="420">

<sub><i>प्रगति विंडो समय, गति, थ्रेड, CPU, आकार और संपीड़न अनुपात दिखाती है। UI आपकी Windows डिस्प्ले भाषा का अनुसरण करता है (यहाँ पारंपरिक चीनी दिखाई गई है)।</i></sub>

</div>

---

## wslFile क्यों?

यदि आप Windows के साथ **WSL** का उपयोग करते हैं, तो आप बार-बार ऐसी चीज़ों से टकराते हैं जो File Explorer बस नहीं कर सकता, क्योंकि उन्हें Linux सिमेंटिक्स की आवश्यकता होती है:

- यह किसी **Linux symlink** को सही ढंग से डिलीट नहीं कर सकता (यह उसका अनुसरण करता है, या मना कर देता है)।
- यह `tar` + मल्टी-कोर संपीड़न करके **`.tar.zst` / `.tar.gz` / `.tar.xz`** नहीं बना सकता।
- यह आपके द्वारा डाउनलोड की गई स्क्रिप्ट पर **executable bit** (`chmod +x`) सेट नहीं कर सकता।
- यह **Linux अनुमतियों, symlinks और विशेष फ़ाइलों** को संरक्षित रखते हुए फ़ाइलों को कॉपी/मूव नहीं कर सकता।

सामान्य उपाय यह है कि टर्मिनल में जाकर हाथ से `wsl tar ...`, `wsl chmod ...`, `wsl rm ...` टाइप किया जाए। **wslFile** इन सबको एक राइट-क्लिक में बदल देता है — और झपकते कर्सर के बजाय आपको एक असली प्रगति बार दिखाता है।

### उपयोग के परिदृश्य

- **आपने किसी Linux बिल्ड सर्वर से `release.tar.zst` डाउनलोड किया।** राइट-क्लिक → wslFile → *Extract here* (या *Extract to…*)। यदि `zstd` मौजूद नहीं है तो यह उसे अपने-आप इंस्टॉल करता है, एक्सट्रैक्शन प्रगति दिखाता है, और एक डबल-नेस्टेड `release/release/` फ़ोल्डर बनने से बचता है।
- **एक फ़ोल्डर में ऐसे Linux symlinks हैं जिन्हें Windows डिलीट करने से मना करता है।** राइट-क्लिक → wslFile → *Force delete (Linux)*। यह उन्हें सुरक्षित रूप से हटाता है (लिंक को डिलीट करता है, कभी उसका अनुसरण नहीं करता), समानांतर में, एक लाइव गणना के साथ।
- **आपने एक रिपॉज़िटरी क्लोन की और `./build.sh` कहता है "Permission denied"।** `build.sh` पर राइट-क्लिक → wslFile → *chmod +x*।
- **आप एक बड़े प्रोजेक्ट फ़ोल्डर को तेज़ी से आर्काइव करना चाहते हैं।** राइट-क्लिक → wslFile → *Compress* → *Fast .tar.zst (multi-core)*। यह सभी CPU कोर को पूरी तरह उपयोग में लाता है और MB/s + एक गति ग्राफ़ दिखाता है।
- **दो WSL distro के बीच (या WSL ↔ किसी Windows ड्राइव के बीच) अनुमतियों को बरकरार रखते हुए फ़ाइलें मूव करें।** स्रोत पर *Copy (WSL)* / *Cut (WSL)*, फिर गंतव्य में *Paste (WSL)* — यह एक `tar` पाइप का उपयोग करता है ताकि स्वामित्व, मोड और symlinks बने रहें।

---

## विशेषताएँ

- **Compress** — `.tar.zst` (Fast / Normal / Max), `.tar.gz`, `.tar.xz`। डिफ़ॉल्ट रूप से मल्टी-कोर (`zstd -T0` / `pigz` / `xz -T0`)।
- **Extract here** और **Extract to…** (नेटिव फ़ोल्डर पिकर से गंतव्य चुनें)। स्मार्ट-फ़्लैटन डबल-नेस्टेड फ़ोल्डरों से बचाता है; यदि कोई आर्काइव अधूरा हो तो आंशिक रिकवरी।
- **Force delete (Linux)** — वह हटाता है जो Windows नहीं कर सकता: symlinks, डिवाइस नोड, FIFO/sockets, अवैध वर्णों या केस-टकराव वाली फ़ाइलें। समानांतर और symlink-सुरक्षित, एक लाइव प्रगति गणना के साथ।
- **Copy / Cut / Paste** Linux `cp` / `mv` / `tar`-पाइप के माध्यम से — **क्रॉस-distro** सहित।
- **chmod +x**, **Open WSL terminal here**, **Copy as Linux path**।
- **समवर्ती ऑपरेशन** — एक साथ कई शुरू करें; हर एक अपनी ही विंडो में चलता है।
- **लाइव GUI** — प्रगति %, गति, थ्रेड संख्या, CPU %, आकार, संपीड़न अनुपात, एक गति/CPU स्पार्कलाइन, एक विस्तृत लॉग, रद्द करना, और कॉन्फ़िगर करने योग्य ऑटो-क्लोज़।
- **Settings** (`config.json` + एक गियर पैनल) — देखें [कॉन्फ़िगरेशन](#कॉन्फ़िगरेशन)।
- **13 भाषाएँ**, आपकी सिस्टम भाषा का स्वतः अनुसरण करते हुए: `en, zh-Hant, zh-Hans, ja, es, fr, pt, ru, ar, hi, de, it, tr` (अरबी RTL है)।

---

## दो फ़्रंट-एंड (कोई एक या दोनों इंस्टॉल करें)

| | **फ़्रंट-एंड A** | **फ़्रंट-एंड D** |
|---|---|---|
| तंत्र | लेगेसी registry मेनू (HKCU) | एक सेल्फ़-साइन्ड स्पार्स **MSIX** में `IExplorerCommand` COM DLL |
| यह कहाँ दिखता है | **“Show more options”** के अंतर्गत (Shift+F10) | Windows 11 मेनू के **शीर्ष स्तर** पर |
| एडमिन आवश्यक | नहीं | एक बार, सर्ट पर भरोसा करने के लिए |
| नेस्टेड सबमेनू | हाँ (एक *Compress* सबमेनू) | नहीं — Win11 एक कैस्केड स्तर की अनुमति देता है, इसलिए आइटम सपाट हैं |
| किसके लिए सर्वोत्तम | त्वरित इंस्टॉल, Win10, बिना एडमिन | नेटिव Win11 अनुभव |

---

## आवश्यकताएँ

- **Windows 10/11** जिसमें **WSL2** और कम-से-कम एक distro इंस्टॉल हो।
- **WebView2 runtime** (Windows 11 में अंतर्निहित; अधिकांश Windows 10 पर पहले से इंस्टॉल)।
- अनुपस्थित Linux टूल (`zstd`, `pigz`, `pv`, `unzip`, …) पहले उपयोग पर स्वतः इंस्टॉल हो जाते हैं (आपसे आपका sudo पासवर्ड पूछा जाएगा); यदि वह विफल होता है, तो wslFile `.tar.xz` पर वापस लौट जाता है और आपको बताता है कि इसे कैसे ठीक करें।

---

## इंस्टॉल

### फ़्रंट-एंड A — लेगेसी मेनू (बिना एडमिन)

```powershell
cargo build --release
pwsh -File .\installer\Install-WslFileMenuA.ps1
# uninstall:  pwsh -File .\installer\Uninstall-WslFileMenuA.ps1
```

### फ़्रंट-एंड D — शीर्ष-स्तरीय Win11 मेनू (सेल्फ़-साइन्ड MSIX)

```powershell
# Build the DLL + GUI, create a self-signed cert, generate assets, pack + sign the sparse MSIX → packaging\out
pwsh -File .\packaging\Build-WslFileMsixD.ps1
# Trust the cert (one UAC prompt), register per-user, restart Explorer
pwsh -File .\packaging\Install-WslFileMenuD.ps1
# uninstall:  pwsh -File .\packaging\Uninstall-WslFileMenuD.ps1
```

> एक सेल्फ़-साइन्ड MSIX पर मशीन स्तर (`LocalMachine\TrustedPeople`) पर भरोसा किया जाना चाहिए — उस एक चरण के लिए एडमिन चाहिए (एक अकेला UAC प्रॉम्प्ट)। इंस्टॉल के बाद, Explorer को पुनः आरंभ किया जाता है ताकि हैंडलर लोड हो जाए। सभी उपयोगकर्ताओं के लिए परिनियोजन हेतु इंस्टॉल स्क्रिप्ट में `-Machine` जोड़ें (एलिवेटेड)।

---

## उपयोग कैसे करें

किसी **फ़ाइल**, किसी **फ़ोल्डर**, या किसी **फ़ोल्डर के अंदर खाली जगह** पर राइट-क्लिक करें → **wslFile** → एक क्रिया चुनें:

```
wslFile ▸
  Fast compress .tar.zst (multi-core)
  Normal compress .tar.zst
  Max compress .tar.zst
  Compress to .tar.gz
  Compress to .tar.xz
  ──────────────
  Extract here          (किसी आर्काइव पर)
  Extract to…           (किसी आर्काइव पर — एक फ़ोल्डर पिकर खोलता है)
  Open WSL terminal here
  Copy as Linux path
  ──────────────
  Copy (WSL) / Cut (WSL) / Paste (WSL)
  ──────────────
  chmod +x
  ⚠ Force delete (Linux)
```

प्रगति वाली कोई भी चीज़ GUI विंडो खोलती है (ऊपर दिखाई गई)। तत्काल क्रियाएँ (copy/cut, copy-path, open-terminal) बिना किसी विंडो के मौन रूप से चलती हैं।

---

## कॉन्फ़िगरेशन

सेटिंग्स `%LOCALAPPDATA%\wslFile\config.json` में रहती हैं — फ़ाइल को संपादित करें, या किसी भी प्रगति विंडो में **⚙** पर क्लिक करें:

```json
{
  "autoClose": true,
  "autoCloseSeconds": 10,
  "theme": "system",
  "driveDistro": "",
  "autoInstall": true
}
```

| Key | अर्थ |
|---|---|
| `autoClose` / `autoCloseSeconds` | काम पूरा होने पर, N सेकंड बाद विंडो को स्वतः बंद करें (`0` = कभी नहीं)। |
| `theme` | `system` (Windows का अनुसरण करें) / `light` / `dark`। |
| `driveDistro` | कौन-सा distro `C:\` फ़ाइलों पर ऑपरेशन चलाता है। खाली = WSL डिफ़ॉल्ट। उदा. `Ubuntu-26.04` सेट करें यदि केवल उसी में `zstd` है, ताकि `.tar.xz` पर वापस लौटने से बचा जा सके। |
| `autoInstall` | अनुपस्थित पैकेज स्वतः इंस्टॉल करें (sudo पासवर्ड के लिए एक टर्मिनल खोलें)। यदि बंद है, तो wslFile केवल फ़ॉलबैक का उपयोग करता है। |

---

## आर्किटेक्चर (Cargo workspace)

| Crate | आउटपुट | भूमिका |
|---|---|---|
| `crates/wslfile-core` | lib (शून्य बाहरी deps) | पथ/distro समाधान + सभी Linux ऑपरेशन और bash-स्क्रिप्ट स्थिरांक |
| `crates/wslfile-cli` | `wslfile` | परीक्षण / स्क्रिप्टिंग के लिए पतला CLI |
| `crates/wslfile-gui` | `wslfile-gui.exe` | Tauri v2 GUI — प्रगति, विवरण, रद्द करना, सेटिंग्स |
| `crates/wslfile-shell` | `wslfile_shell.dll` | फ़्रंट-एंड D: `IExplorerCommand` इन-प्रोसेस COM हैंडलर (इसका अपना workspace) |

WSL distro को `\\wsl.localhost\<distro>\…` UNC पथ से पार्स किया जाता है (कभी `wslpath` के ज़रिए अनुमान नहीं लगाया जाता); `C:\…` drvfs के माध्यम से `/mnt/c/…` से मैप होता है।

## स्रोत से बिल्ड करना

**Rust 1.96+** चाहिए। फ़्रंट-एंड D को **Windows SDK** की भी ज़रूरत है (`makeappx.exe` + `signtool.exe`)। मेनू आइकन `.ico` के रूप में कमिट किए जाते हैं और मौजूद होने पर प्रोजेक्ट-रूट के `.png` से (via `packaging/Convert-PngToIco.ps1`) परिवर्तित किए जाते हैं; MSIX लोगो बिल्ड समय पर जनरेट होते हैं।

```powershell
cargo build --release                                   # core + cli + gui
cargo build --release --manifest-path crates\wslfile-shell\Cargo.toml   # shell DLL (panic=unwind)
```

---

## कोड साइनिंग और सुरक्षा

फ़्रंट-एंड D विकास और आंतरिक साझाकरण के लिए **सेल्फ़-साइन्ड** है। योजना यह है कि **[SignPath Foundation](https://signpath.org/)** (ओपन-सोर्स प्रोजेक्ट्स के लिए मुफ़्त OV कोड साइनिंग) में आवेदन किया जाए ताकि रिलीज़ की गई MSIX पैकेज सार्वजनिक रूप से भरोसेमंद हों। (Azure Trusted Signing के सार्वजनिक-भरोसे वाले सर्टिफ़िकेट हर क्षेत्र में उपलब्ध नहीं हैं, ताइवान सहित।)

## सीमाएँ

- एक मल्टी-सिलेक्शन में एक ही ऑपरेशन में विभिन्न WSL distro, या एक Windows ड्राइव + WSL को मिलाया नहीं जा सकता (v1)।
- फ़्रंट-एंड D के मेनू आइकन Win11 के निश्चित 16-epx स्लॉट पर रेंडर होते हैं; उन्हें (और बाकी मेनू को) बड़ा करने के लिए Windows डिस्प्ले स्केलिंग बढ़ाएँ।
- दो भिन्न distro के बीच *Extract to…* अभी समर्थित नहीं है।

## रोडमैप

- [x] फ़्रंट-एंड A — registry मेनू + इंस्टॉलर
- [x] Tauri प्रगति GUI
- [x] Copy / Cut / Paste (Linux सिमेंटिक्स)
- [x] फ़्रंट-एंड D — IExplorerCommand DLL + सेल्फ़-साइन्ड MSIX (शीर्ष-स्तरीय मेनू)
- [x] `config.json` सेटिंग्स + सेटिंग्स पैनल + समवर्ती ऑपरेशन
- [ ] ओपन-सोर्स रिलीज़ + SignPath Foundation साइनिंग

## लाइसेंस और श्रेय

MIT — देखें [LICENSE](../../LICENSE)। Stat/मेनू आइकन [Lucide](https://lucide.dev/) (ISC) से। [Tauri](https://tauri.app/), [windows-rs](https://github.com/microsoft/windows-rs), और [rfd](https://github.com/PolyMeilex/rfd) के साथ बनाया गया।
