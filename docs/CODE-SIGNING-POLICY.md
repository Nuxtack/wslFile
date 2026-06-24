# Code Signing Policy

This document describes how release artifacts of **wslFile** are signed, in line
with the requirements of the [SignPath Foundation](https://signpath.org/) free
code signing program for open-source projects.

## What is signed

The Windows shell-extension package — the **front-end D** sparse MSIX, which
contains `wslfile_shell.dll` and `wslfile-gui.exe` — is the artifact intended
for public distribution and signing. Only binaries built from the source in this
repository are signed.

## Roles

wslFile is currently maintained by a single author, **Yuanpro**
([github.com/Nuxtack](https://github.com/Nuxtack)), who holds all signing roles:

- **Author** — produces the build to be signed.
- **Reviewer** — verifies that the build matches the tagged source.
- **Approver** — approves the signing request.

If additional maintainers join the project, these roles will be assigned to
distinct people and this document will be updated accordingly.

## Security practices

- All accounts used for development and signing (GitHub, SignPath) are protected
  with **multi-factor authentication (MFA)**.
- Only artifacts built from this repository's reviewed source are signed; no
  third-party or pre-built binaries are ever signed.
- Releases are published on the project's
  [GitHub Releases](https://github.com/Nuxtack/wslFile/releases) page.

## Signing status

- **Today:** public release builds are **self-signed** for development and
  internal distribution. Installing them requires trusting the development
  certificate once (see the install instructions in the README).
- **Planned:** once approved, public release builds will be signed by the
  **SignPath Foundation**, so they are trusted without any manual certificate
  step. (Azure Trusted Signing's public-trust certificates are not available in
  every region — including Taiwan — which is why the SignPath Foundation is
  used.)
