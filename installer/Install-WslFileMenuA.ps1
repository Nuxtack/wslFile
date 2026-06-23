<#
.SYNOPSIS
    Install "wslFile" frontend A (classic registry cascading menu) into HKCU (no admin required).

.DESCRIPTION
    Uses ExtendedSubCommandsKey under HKCU\Software\Classes to build a nested
    "wslFile" context menu for:
      *                      (all files)
      Directory              (folders)
      Directory\Background    (folder empty background, uses %V)
    Each item invokes wslfile.exe.
    The menu appears under Win11's "Show more options" (Shift+F10).
    (Written via the .NET Microsoft.Win32.Registry API to avoid the PowerShell provider's wildcard issue with '*'.)

.PARAMETER ExePath
    Path to wslfile.exe. Defaults to looking in target\release, then target\debug.
#>
[CmdletBinding()]
param(
    [string]$ExePath
)
$ErrorActionPreference = 'Stop'

# ---- Locate wslfile.exe ----
function Resolve-Exe {
    param([string]$p)
    if ($p) {
        if (Test-Path -LiteralPath $p) { return (Resolve-Path -LiteralPath $p).Path }
        throw "Specified ExePath does not exist: $p"
    }
    $root = Split-Path $PSScriptRoot -Parent
    foreach ($cand in @("$root\target\release\wslfile-gui.exe", "$root\target\debug\wslfile-gui.exe")) {
        if (Test-Path -LiteralPath $cand) { return (Resolve-Path -LiteralPath $cand).Path }
    }
    throw "wslfile-gui.exe not found; run 'cargo build --release' first or specify -ExePath."
}

$script:exe  = Resolve-Exe $ExePath
$script:icon = "$script:exe,0"
$script:hkcu = [Microsoft.Win32.Registry]::CurrentUser
Write-Host "Using executable: $script:exe" -ForegroundColor Cyan

# ---- Follow the system language; load the menu labels from the matching locale file (fall back to en) ----
function Resolve-Locale {
    $supported = @('en','zh-Hant','zh-Hans','ja','es','fr','pt','ru','ar','hi','de','it','tr')
    $cands = @()
    try { $cands += (Get-UICulture).Name } catch {}
    try { $cands += (Get-Culture).Name } catch {}
    foreach ($c in $cands) {
        if (-not $c) { continue }
        $lc = $c.ToLower()
        if ($lc.StartsWith('zh')) { if ($lc -match 'tw|hant|hk|mo') { return 'zh-Hant' } else { return 'zh-Hans' } }
        $base = ($lc -split '-')[0]
        $hit = $supported | Where-Object { $_.ToLower() -eq $lc -or $_.ToLower() -eq $base } | Select-Object -First 1
        if ($hit) { return $hit }
    }
    return 'en'
}
$root = Split-Path $PSScriptRoot -Parent
$locDir = Join-Path $root 'crates\wslfile-gui\ui\locales'
$code = Resolve-Locale
$locFile = Join-Path $locDir "$code.json"
if (-not (Test-Path -LiteralPath $locFile)) { $code = 'en'; $locFile = Join-Path $locDir 'en.json' }
$script:M = (Get-Content -LiteralPath $locFile -Raw -Encoding UTF8 | ConvertFrom-Json).menu
Write-Host "Menu language: $code" -ForegroundColor Cyan

# ---- Helper functions ----
# Build the command each menu item runs: launch the GUI directly (windowed, no console); the GUI shows progress/details.
function Get-Cmd {
    param([string]$op, [string]$ph)
    return "`"$script:exe`" $op `"$ph`""
}

function Set-Str  { param($key, $name, $val) $key.SetValue($name, $val, [Microsoft.Win32.RegistryValueKind]::String) }
function Set-Dword{ param($key, $name, $val) $key.SetValue($name, [int]$val, [Microsoft.Win32.RegistryValueKind]::DWord) }

function New-Leaf {
    param(
        [string]$ParentRel, [string]$Name, [string]$MuiVerb, [string]$Command,
        [bool]$SepBefore = $false, [bool]$MultiSingle = $false
    )
    $k = $script:hkcu.CreateSubKey("$ParentRel\$Name")
    Set-Str $k 'MUIVerb' $MuiVerb
    Set-Str $k 'Icon'    $script:icon
    if ($SepBefore)   { Set-Dword $k 'CommandFlags' 32 }   # 0x20 ECF_SEPARATORBEFORE
    if ($MultiSingle) { Set-Str   $k 'MultiSelectModel' 'Single' }
    $c = $script:hkcu.CreateSubKey("$ParentRel\$Name\command")
    $c.SetValue('', $Command, [Microsoft.Win32.RegistryValueKind]::String)   # (Default) value
    $c.Close(); $k.Close()
}

function New-WslMenu {
    param([string]$AnchorRel, [string]$AnchorHkcr, [string]$Ph, [string]$Context)  # file | dir | back

    # Delete the entire old subtree before rebuilding, to avoid leftover items causing duplicates
    try { $script:hkcu.DeleteSubKeyTree($AnchorRel, $false) } catch {}
    $a = $script:hkcu.CreateSubKey($AnchorRel)
    Set-Str $a 'MUIVerb' $script:M.root
    Set-Str $a 'Icon'    $script:icon
    Set-Str $a 'ExtendedSubCommandsKey' $AnchorHkcr
    # Note: the anchor's (Default) must be empty -> a newly created key is unset by default, so no action needed.
    $a.Close()

    $shellRel = "$AnchorRel\shell"

    # --- Nested "Compress" submenu ---
    $cmpRel = "$shellRel\1compress"
    $c = $script:hkcu.CreateSubKey($cmpRel)
    Set-Str $c 'MUIVerb' $script:M.compress
    Set-Str $c 'Icon'    $script:icon
    Set-Str $c 'ExtendedSubCommandsKey' "$AnchorHkcr\shell\1compress"
    $c.Close()
    $cmpShell = "$cmpRel\shell"
    New-Leaf $cmpShell '1zstfast' $script:M.zstFast   (Get-Cmd 'tarzstfast' $Ph)
    New-Leaf $cmpShell '2zst'     $script:M.zstNormal (Get-Cmd 'tarzst'     $Ph)
    New-Leaf $cmpShell '3zstmax'  $script:M.zstMax    (Get-Cmd 'tarzstmax'  $Ph)
    New-Leaf $cmpShell '4gz'      $script:M.gz        (Get-Cmd 'targz'      $Ph)
    New-Leaf $cmpShell '5xz'      $script:M.xz        (Get-Cmd 'tarxz'      $Ph)

    if ($Context -ne 'back') {
        New-Leaf $shellRel '2extract' $script:M.extract (Get-Cmd 'extract' $Ph)
    }

    New-Leaf $shellRel '3shell'  $script:M.shell  (Get-Cmd 'shell' $Ph) $true
    New-Leaf $shellRel '4cppath' $script:M.cppath (Get-Cmd 'cppath' $Ph)

    # Copy / Cut / Paste (WSL)
    if ($Context -ne 'back') {
        New-Leaf $shellRel '5copy' $script:M.copy (Get-Cmd 'copy' $Ph) $true
        New-Leaf $shellRel '6cut'  $script:M.cut  (Get-Cmd 'cut'  $Ph)
    }
    if ($Context -ne 'file') {
        New-Leaf $shellRel '7paste' $script:M.paste (Get-Cmd 'paste' $Ph) ($Context -eq 'back')
    }

    if ($Context -ne 'back') {
        New-Leaf $shellRel '8chmodx'  $script:M.chmodx  (Get-Cmd 'chmodx' $Ph) $true
        New-Leaf $shellRel '9rmforce' $script:M.rmforce (Get-Cmd 'rmforce' $Ph) $true $true
    }
}

# ---- Install to all three roots ----
New-WslMenu 'Software\Classes\*\shell\WslFile'                   '*\shell\WslFile'                   '%1' 'file'
New-WslMenu 'Software\Classes\Directory\shell\WslFile'           'Directory\shell\WslFile'           '%1' 'dir'
New-WslMenu 'Software\Classes\Directory\Background\shell\WslFile' 'Directory\Background\shell\WslFile' '%V' 'back'

Write-Host ""
Write-Host "✅ Installed the 'wslFile' context menu (front-end A)." -ForegroundColor Green
Write-Host "   Test: right-click a file/folder → Show more options (Shift+F10) → wslFile" -ForegroundColor Gray
Write-Host "   Remove: pwsh -File `"$PSScriptRoot\Uninstall-WslFileMenuA.ps1`"" -ForegroundColor Gray
