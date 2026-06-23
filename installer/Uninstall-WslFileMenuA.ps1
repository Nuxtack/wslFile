<#
.SYNOPSIS
    Remove all registry entries (HKCU) for "wslFile" frontend A.
#>
[CmdletBinding()]
param()
$ErrorActionPreference = 'SilentlyContinue'

$targets = @(
    'HKCU:\Software\Classes\*\shell\WslFile',
    'HKCU:\Software\Classes\Directory\shell\WslFile',
    'HKCU:\Software\Classes\Directory\Background\shell\WslFile'
)
foreach ($t in $targets) {
    if (Test-Path -LiteralPath $t) {
        Remove-Item -LiteralPath $t -Recurse -Force
        Write-Host "Removed: $t" -ForegroundColor Yellow
    }
}
Write-Host "✅ Removed the 'wslFile' context menu (front-end A)." -ForegroundColor Green
