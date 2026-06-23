# Convert a PNG to a multi-size .ico (each size is a PNG-compressed entry; supported by
# Windows shell since Vista). By default auto-trims the transparent border and scales the
# artwork to fill the canvas, so small context-menu icons don't look undersized.
# NOTE: ASCII-only on purpose -- runs under powershell.exe (5.1) which misreads UTF-8 .ps1.
param(
    [Parameter(Mandatory)][string]$Png,
    [Parameter(Mandatory)][string]$Ico,
    [int[]]$Sizes = @(16, 20, 24, 32, 48, 64, 128, 256),
    [double]$Fill = 0.98,
    [int]$AlphaTrim = 128,   # trim to SOLID content (>=128), ignoring faint halos that bloat the bbox
    [switch]$NoTrim
)
Add-Type -AssemblyName System.Drawing

# load, force 32bpp ARGB
$orig = [System.Drawing.Image]::FromFile($Png)
$src = New-Object System.Drawing.Bitmap($orig.Width, $orig.Height, [System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
$g0 = [System.Drawing.Graphics]::FromImage($src); $g0.DrawImage($orig, 0, 0, $orig.Width, $orig.Height); $g0.Dispose()
$orig.Dispose()
$W = $src.Width; $H = $src.Height

# find non-transparent bounding box via LockBits (fast alpha scan)
$minX = $W; $minY = $H; $maxX = -1; $maxY = -1
if (-not $NoTrim) {
    $rect = New-Object System.Drawing.Rectangle(0, 0, $W, $H)
    $bd = $src.LockBits($rect, [System.Drawing.Imaging.ImageLockMode]::ReadOnly, [System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
    $stride = $bd.Stride
    $buf = New-Object byte[] ($stride * $H)
    [System.Runtime.InteropServices.Marshal]::Copy($bd.Scan0, $buf, 0, $buf.Length)
    $src.UnlockBits($bd)
    for ($y = 0; $y -lt $H; $y++) {
        $row = $y * $stride
        for ($x = 0; $x -lt $W; $x++) {
            if ($buf[$row + $x * 4 + 3] -ge $AlphaTrim) {
                if ($x -lt $minX) { $minX = $x }; if ($x -gt $maxX) { $maxX = $x }
                if ($y -lt $minY) { $minY = $y }; if ($y -gt $maxY) { $maxY = $y }
            }
        }
    }
}
if ($maxX -lt 0) { $minX = 0; $minY = 0; $maxX = $W - 1; $maxY = $H - 1 }
$bw = $maxX - $minX + 1; $bh = $maxY - $minY + 1
Write-Host ("trim bbox: {0},{1} {2}x{3} (src {4}x{5})" -f $minX, $minY, $bw, $bh, $W, $H)
$srcRect = New-Object System.Drawing.Rectangle($minX, $minY, $bw, $bh)

# render each size: scale the cropped artwork to fill, centered
$entries = @()
foreach ($s in $Sizes) {
    $bmp = New-Object System.Drawing.Bitmap($s, $s, [System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
    $g.PixelOffsetMode = [System.Drawing.Drawing2D.PixelOffsetMode]::HighQuality
    $g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::HighQuality
    $g.CompositingQuality = [System.Drawing.Drawing2D.CompositingQuality]::HighQuality
    $scale = ($s * $Fill) / [Math]::Max($bw, $bh)
    $dw = [Math]::Round($bw * $scale); $dh = [Math]::Round($bh * $scale)
    $dx = [int](($s - $dw) / 2); $dy = [int](($s - $dh) / 2)
    $destRect = New-Object System.Drawing.Rectangle($dx, $dy, $dw, $dh)
    $g.DrawImage($src, $destRect, $srcRect, [System.Drawing.GraphicsUnit]::Pixel)
    $g.Dispose()
    $ms = New-Object System.IO.MemoryStream
    $bmp.Save($ms, [System.Drawing.Imaging.ImageFormat]::Png)
    $entries += , @{ Size = $s; Bytes = $ms.ToArray() }
    $bmp.Dispose(); $ms.Dispose()
}
$src.Dispose()

# assemble ICO
$out = New-Object System.IO.MemoryStream
$bwr = New-Object System.IO.BinaryWriter($out)
$bwr.Write([uint16]0); $bwr.Write([uint16]1); $bwr.Write([uint16]$entries.Count)
$offset = 6 + 16 * $entries.Count
foreach ($e in $entries) {
    $dim = if ($e.Size -ge 256) { 0 } else { $e.Size }
    $bwr.Write([byte]$dim); $bwr.Write([byte]$dim); $bwr.Write([byte]0); $bwr.Write([byte]0)
    $bwr.Write([uint16]1); $bwr.Write([uint16]32)
    $bwr.Write([uint32]$e.Bytes.Length); $bwr.Write([uint32]$offset)
    $offset += $e.Bytes.Length
}
foreach ($e in $entries) { $bwr.Write($e.Bytes) }
$bwr.Flush()
[System.IO.File]::WriteAllBytes($Ico, $out.ToArray())
$bwr.Dispose(); $out.Dispose()
Write-Host "wrote $Ico ($($entries.Count) sizes, fill=$Fill)"
