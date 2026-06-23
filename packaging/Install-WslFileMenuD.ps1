<#
.SYNOPSIS
    Install frontend D (top-level Win11 context menu): deploy binaries + trust the self-signed cert + register the sparse MSIX + restart explorer.

.DESCRIPTION
    1) Stop explorer (release the live DLL file lock), copy the staged binaries to the live external location
    2) Trust the self-signed cert -- this MUST be at machine level (LocalMachine\TrustedPeople); CurrentUser does not work (0x800B0109).
       This step needs administrator (once per machine): if already elevated, import directly; otherwise prompt UAC once (unless -NoElevate).
    3) Add-AppxPackage -ExternalLocation (per user); or -Machine via Stage+Provision (needs elevation)
    4) Restart explorer (the MSIX shell ext only loads after a restart)

.NOTES
    Restarting explorer closes all currently open File Explorer windows. Publisher must match the packaging certificate.
#>
[CmdletBinding()]
param(
    [string]$Msix        = (Join-Path $PSScriptRoot 'out\wslFile.msix'),
    [string]$Cer         = (Join-Path $PSScriptRoot 'out\wslFile-Dev.cer'),
    [string]$StageDir    = (Join-Path $PSScriptRoot 'out\app'),
    [string]$ExternalDir = (Join-Path $env:LOCALAPPDATA 'wslFile\app'),
    [switch]$Machine,
    [switch]$NoElevate,
    [switch]$NoRestart
)
$ErrorActionPreference = 'Stop'

foreach ($p in @($Msix, $Cer)) { if (-not (Test-Path $p)) { throw "not found: $p (run Build-WslFileMsixD.ps1 first)." } }
if (-not (Test-Path (Join-Path $StageDir 'wslfile_shell.dll'))) {
    throw "staging is missing wslfile_shell.dll: $StageDir (run Build-WslFileMsixD.ps1 first)."
}

function Test-Admin {
    ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()
    ).IsInRole([Security.Principal.WindowsBuiltinRole]::Administrator)
}

# ---- 1) Stop explorer to release the lock, copy staging -> live external location ----
New-Item -ItemType Directory -Force -Path $ExternalDir | Out-Null
Write-Host "Stopping explorer to release the file lock, deploying binaries to $ExternalDir ..." -ForegroundColor Cyan
Stop-Process -Name explorer -Force -EA SilentlyContinue
Start-Sleep -Milliseconds 300
$copied = $false
for ($i = 0; $i -lt 40 -and -not $copied; $i++) {
    try {
        Copy-Item (Join-Path $StageDir '*') $ExternalDir -Recurse -Force -EA Stop
        $copied = $true
    } catch { Start-Sleep -Milliseconds 150; Stop-Process -Name explorer -Force -EA SilentlyContinue }
}
if (-not $copied) { throw "could not copy binaries to $ExternalDir (the DLL is still in use)." }

# ---- 2) Trust the cert at machine level (needs administrator, once) ----
$thumb = (Get-PfxCertificate $Cer).Thumbprint
$trusted = Get-ChildItem Cert:\LocalMachine\TrustedPeople -EA SilentlyContinue | Where-Object { $_.Thumbprint -eq $thumb }
if ($trusted) {
    Write-Host "Certificate is already machine-trusted (thumbprint=$thumb)." -ForegroundColor Cyan
} elseif (Test-Admin) {
    Write-Host "Importing certificate into LocalMachine\TrustedPeople..." -ForegroundColor Cyan
    Import-Certificate -FilePath $Cer -CertStoreLocation 'Cert:\LocalMachine\TrustedPeople' | Out-Null
} elseif (-not $NoElevate) {
    Write-Host "Administrator required to trust the self-signed certificate -> triggering UAC once..." -ForegroundColor Yellow
    $cmd = "Import-Certificate -FilePath '$Cer' -CertStoreLocation 'Cert:\LocalMachine\TrustedPeople' | Out-Null"
    Start-Process pwsh -Verb RunAs -Wait -ArgumentList '-NoProfile','-ExecutionPolicy','Bypass','-Command',$cmd
    $trusted = Get-ChildItem Cert:\LocalMachine\TrustedPeople -EA SilentlyContinue | Where-Object { $_.Thumbprint -eq $thumb }
    if (-not $trusted) { throw "certificate is still untrusted (UAC cancelled?). Run as administrator:`n  Import-Certificate -FilePath '$Cer' -CertStoreLocation 'Cert:\LocalMachine\TrustedPeople'" }
} else {
    throw "certificate is untrusted and not elevated. Run once as administrator:`n  Import-Certificate -FilePath '$Cer' -CertStoreLocation 'Cert:\LocalMachine\TrustedPeople'"
}

# ---- 3) Register the MSIX ----
if ($Machine) {
    if (-not (Test-Admin)) { throw "-Machine (all users) requires administrator." }
    Write-Host "Stage + Provision (all users)..." -ForegroundColor Cyan
    Add-AppxPackage -Stage $Msix -ExternalLocation $ExternalDir
    Add-AppxProvisionedPackage -Online -PackagePath $Msix -SkipLicense | Out-Null
} else {
    Write-Host "Registering MSIX (per user, no administrator)..." -ForegroundColor Cyan
    Add-AppxPackage -Path $Msix -ExternalLocation $ExternalDir
}
$pkg = Get-AppxPackage dev.wslfile.shell
if ($pkg) { Write-Host "✅ Registered: $($pkg.PackageFullName)" -ForegroundColor Green } else { Write-Warning "Package not found; registration may have failed." }

# ---- 4) Restart explorer so the shell ext loads ----
if ($NoRestart) {
    Write-Host "(Skipped explorer restart; the menu appears only after explorer restarts)" -ForegroundColor Yellow
    if (-not (Get-Process explorer -EA SilentlyContinue)) { Start-Process explorer.exe }
} else {
    Write-Host "Restarting explorer.exe..." -ForegroundColor Cyan
    Stop-Process -Name explorer -Force -EA SilentlyContinue
    Start-Sleep -Milliseconds 600
    if (-not (Get-Process explorer -EA SilentlyContinue)) { Start-Process explorer.exe }
}
Write-Host ""
Write-Host "Test: right-click a file / folder / folder background -> the top level should show 'wslFile'." -ForegroundColor Gray
Write-Host "Remove: pwsh -File `"$PSScriptRoot\Uninstall-WslFileMenuD.ps1`"" -ForegroundColor Gray
