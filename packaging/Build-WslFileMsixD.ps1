<#
.SYNOPSIS
    Frontend D packaging: build the COM DLL (panic=unwind) + GUI, produce a self-signed sparse MSIX.

.DESCRIPTION
    1) cargo build wslfile-shell (standalone workspace, panic=unwind) -> wslfile_shell.dll
    2) cargo build wslfile-gui (release) -> wslfile-gui.exe
    3) Copy both binaries to the external location (default %LOCALAPPDATA%\wslFile\app)
    4) Ensure a self-signed certificate exists (Subject == manifest Publisher), export the public .cer
    5) makeappx pack /nv (sparse) -> signtool sign /fd SHA256
    No administrator required and no explorer restart anywhere (only install needs that, see Install-WslFileMenuD.ps1).

.PARAMETER Publisher
    Certificate Subject; must match AppxManifest.xml's <Identity Publisher> character for character.
#>
[CmdletBinding()]
param(
    [string]$Publisher  = 'CN=wslFile Dev',
    [string]$StageDir   = (Join-Path $PSScriptRoot 'out\app'),
    [string]$OutDir      = (Join-Path $PSScriptRoot 'out')
)
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot -Parent

# ---- 0) Locate the Windows SDK's makeappx / signtool (newest 10.0.* x64 that has both) ----
$sdkBin = Get-ChildItem 'C:\Program Files (x86)\Windows Kits\10\bin' -Directory -EA SilentlyContinue |
    Where-Object { $_.Name -match '^10\.0\.\d+\.\d+$' } | Sort-Object Name -Descending |
    ForEach-Object { Join-Path $_.FullName 'x64' } |
    Where-Object { (Test-Path (Join-Path $_ 'makeappx.exe')) -and (Test-Path (Join-Path $_ 'signtool.exe')) } |
    Select-Object -First 1
if (-not $sdkBin) { throw "Windows SDK makeappx/signtool not found (install Windows SDK Signing Tools / 10.0.26100)." }
$makeappx = Join-Path $sdkBin 'makeappx.exe'
$signtool = Join-Path $sdkBin 'signtool.exe'
Write-Host "SDK: $sdkBin" -ForegroundColor Cyan

# ---- 1) Build the COM DLL (standalone workspace; its profile.release is already panic=unwind) ----
Write-Host "Building wslfile-shell (panic=unwind)..." -ForegroundColor Cyan
& cargo build --release --manifest-path (Join-Path $root 'crates\wslfile-shell\Cargo.toml')
if ($LASTEXITCODE) { throw "cargo build wslfile-shell failed ($LASTEXITCODE)" }
$dll = Join-Path $root 'crates\wslfile-shell\target\release\wslfile_shell.dll'
if (-not (Test-Path $dll)) { throw "not found: $dll" }

# ---- 2) Build the GUI (root workspace, release) ----
Write-Host "Building wslfile-gui (release)..." -ForegroundColor Cyan
Push-Location $root
try { & cargo build --release -p wslfile-gui; if ($LASTEXITCODE) { throw "cargo build wslfile-gui failed ($LASTEXITCODE)" } }
finally { Pop-Location }
$exe = Join-Path $root 'target\release\wslfile-gui.exe'
if (-not (Test-Path $exe)) { throw "not found: $exe" }

# ---- 3) Copy binaries into staging (dll/exe/ico live at this folder's root; copied to the live external location at install time) ----
New-Item -ItemType Directory -Force -Path $StageDir | Out-Null
Copy-Item $dll $StageDir -Force
Copy-Item $exe $StageDir -Force
Write-Host "staging: $StageDir" -ForegroundColor Cyan

# ---- 3b) Menu icons: three of them -- wslFile (default) / tar (compress) / untar (extract).
#         For each, prefer the project-root <name>.ico (non-empty); otherwise convert <name>.png to a multi-size .ico;
#         if tar/untar is missing, fall back to wslFile.ico (so the GetIcon path always resolves). ----
$fallbackIco = Join-Path $root 'crates\wslfile-gui\icons\icon.ico'
foreach ($name in 'wslFile','tar','untar') {
    $dst = Join-Path $StageDir "$name.ico"
    $icoSrc = Join-Path $root "$name.ico"
    $pngSrc = Join-Path $root "$name.png"
    if ((Test-Path $icoSrc) -and ((Get-Item $icoSrc).Length -gt 0)) {
        Copy-Item $icoSrc $dst -Force
        Write-Host "icon ${name}: $name.ico" -ForegroundColor Cyan
    } elseif (Test-Path $pngSrc) {
        Write-Host "icon ${name}: converting $name.png to a multi-size .ico" -ForegroundColor Cyan
        powershell.exe -NoProfile -ExecutionPolicy Bypass -File (Join-Path $PSScriptRoot 'Convert-PngToIco.ps1') -Png $pngSrc -Ico $dst | Out-Null
    } else {
        $fb = if ($name -eq 'wslFile') { $fallbackIco } else { Join-Path $StageDir 'wslFile.ico' }
        Copy-Item $fb $dst -Force
        Write-Host "icon ${name}: missing $name.png/.ico, falling back to $fb" -ForegroundColor Yellow
    }
}

# ---- 4) Self-signed certificate (Subject == Publisher): reuse existing or create new; export public .cer ----
New-Item -ItemType Directory -Force -Path $OutDir | Out-Null
$cert = Get-ChildItem Cert:\CurrentUser\My | Where-Object { $_.Subject -eq $Publisher } | Select-Object -First 1
if (-not $cert) {
    Write-Host "Creating self-signed certificate $Publisher ..." -ForegroundColor Cyan
    $cert = New-SelfSignedCertificate -Type Custom -Subject $Publisher `
        -KeyUsage DigitalSignature -KeyAlgorithm RSA -KeyLength 2048 -HashAlgorithm SHA256 `
        -NotAfter (Get-Date).AddYears(3) -CertStoreLocation 'Cert:\CurrentUser\My' `
        -FriendlyName 'wslFile self-sign (dev)' `
        -TextExtension @('2.5.29.37={text}1.3.6.1.5.5.7.3.3', '2.5.29.19={text}')
} else {
    Write-Host "Reusing existing certificate thumbprint=$($cert.Thumbprint)" -ForegroundColor Cyan
}
$cer = Join-Path $OutDir 'wslFile-Dev.cer'
Export-Certificate -Cert $cert -FilePath $cer | Out-Null

# ---- 5) Pack the sparse MSIX (/nv required: the external path is not inside the package) + sign ----
$msix = Join-Path $OutDir 'wslFile.msix'
$msixDir = Join-Path $root 'packaging\msix'
# Generate the package logo PNGs (Assets are not committed; *.png is gitignored)
powershell.exe -NoProfile -ExecutionPolicy Bypass -File (Join-Path $PSScriptRoot 'Generate-Assets.ps1') -OutDir (Join-Path $msixDir 'Assets') | Out-Null
Write-Host "makeappx pack ..." -ForegroundColor Cyan
& $makeappx pack /o /nv /d $msixDir /p $msix
if ($LASTEXITCODE) { throw "makeappx pack failed ($LASTEXITCODE)" }
Write-Host "signtool sign (SHA256)..." -ForegroundColor Cyan
& $signtool sign /fd SHA256 /sha1 $cert.Thumbprint $msix
if ($LASTEXITCODE) { throw "signtool sign failed ($LASTEXITCODE)" }
& $signtool verify /pa $msix | Out-Null

Write-Host ""
Write-Host "✅ Done." -ForegroundColor Green
Write-Host "   MSIX : $msix"
Write-Host "   Cert : $cer  (Subject=$Publisher)"
Write-Host "   Binaries: $StageDir  (wslfile_shell.dll + wslfile-gui.exe)"
Write-Host "   Next: pwsh -File `"$PSScriptRoot\Install-WslFileMenuD.ps1`"" -ForegroundColor Gray
