<#
.SYNOPSIS
    Uninstall frontend D: remove the MSIX (and the all-users provision), optionally remove the self-signed cert, restart explorer.
#>
[CmdletBinding()]
param(
    [string]$Publisher = 'CN=wslFile Dev',
    [switch]$Machine,
    [switch]$RemoveCert,
    [switch]$NoRestart
)
$ErrorActionPreference = 'SilentlyContinue'

Write-Host "Removing MSIX package..." -ForegroundColor Cyan
if ($Machine) {
    Get-AppxProvisionedPackage -Online | Where-Object { $_.DisplayName -like '*wslFile*' -or $_.PackageName -like 'dev.wslfile.shell*' } |
        ForEach-Object { Remove-AppxProvisionedPackage -Online -PackageName $_.PackageName | Out-Null }
    Get-AppxPackage -AllUsers dev.wslfile.shell | ForEach-Object { Remove-AppxPackage -Package $_.PackageFullName -AllUsers }
} else {
    Get-AppxPackage dev.wslfile.shell | Remove-AppxPackage
}

if ($RemoveCert) {
    Write-Host "Removing self-signed certificate $Publisher ..." -ForegroundColor Cyan
    foreach ($store in 'Cert:\CurrentUser\TrustedPeople','Cert:\LocalMachine\TrustedPeople','Cert:\CurrentUser\My') {
        Get-ChildItem $store | Where-Object { $_.Subject -eq $Publisher } | Remove-Item
    }
}

if (-not $NoRestart) {
    Write-Host "Restarting explorer.exe..." -ForegroundColor Cyan
    Stop-Process -Name explorer -Force
    Start-Sleep -Milliseconds 800
    if (-not (Get-Process explorer)) { Start-Process explorer.exe }
}
Write-Host "✅ Frontend D uninstalled." -ForegroundColor Green
