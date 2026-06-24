# Privacy Policy

**wslFile does not collect, store, or transmit any personal data.**

- **No telemetry, no analytics, no usage tracking.** wslFile contains no
  reporting or "phone-home" code of any kind.
- **No network connections.** wslFile makes no outbound network requests. It
  only invokes local WSL / Linux commands (`tar`, `cp`, `mv`, `rm`, `chmod`, …)
  on the files and folders you explicitly select from the File Explorer menu.
- **No accounts, no cloud.** There is nothing to sign in to, and nothing is
  uploaded anywhere.
- **Local-only settings.** Your preferences are stored in a single local file,
  `%LOCALAPPDATA%\wslFile\config.json`, on your own machine. The clipboard used
  by Copy / Cut / Paste is likewise a local file under `%LOCALAPPDATA%\wslFile\`.

Because wslFile collects no data, there is nothing to request, export, or delete
from any server. Uninstalling the app and removing the `%LOCALAPPDATA%\wslFile\`
folder removes everything it ever stored on your machine.

Questions or concerns: please open an issue at
<https://github.com/Nuxtack/wslFile/issues>.
