# Generate the MSIX package logo PNGs at build time (they are not committed; *.png is gitignored).
# These tiles are barely visible (the app uses AppListEntry="none"), so a simple branded "W" mark suffices.
# ASCII-only on purpose -- runs under powershell.exe (5.1) for reliable System.Drawing.
param([Parameter(Mandatory)][string]$OutDir)
Add-Type -AssemblyName System.Drawing

function New-Logo([string]$path, [int]$w, [int]$h) {
    $bmp = New-Object System.Drawing.Bitmap($w, $h)
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
    $g.TextRenderingHint = [System.Drawing.Text.TextRenderingHint]::AntiAlias
    $g.Clear([System.Drawing.Color]::FromArgb(255, 30, 90, 180))
    $fs = [int]([Math]::Max(8, $h * 0.55))
    $f = New-Object System.Drawing.Font('Segoe UI', $fs, [System.Drawing.FontStyle]::Bold, [System.Drawing.GraphicsUnit]::Pixel)
    $sf = New-Object System.Drawing.StringFormat
    $sf.Alignment = [System.Drawing.StringAlignment]::Center
    $sf.LineAlignment = [System.Drawing.StringAlignment]::Center
    $g.DrawString('W', $f, [System.Drawing.Brushes]::White, (New-Object System.Drawing.RectangleF(0, 0, $w, $h)), $sf)
    $g.Dispose()
    $bmp.Save($path, [System.Drawing.Imaging.ImageFormat]::Png)
    $bmp.Dispose()
}

New-Item -ItemType Directory -Force -Path $OutDir | Out-Null
New-Logo (Join-Path $OutDir 'StoreLogo.png') 50 50
New-Logo (Join-Path $OutDir 'Square150x150Logo.png') 150 150
New-Logo (Join-Path $OutDir 'Square44x44Logo.png') 44 44
Write-Host "generated MSIX assets in $OutDir"
