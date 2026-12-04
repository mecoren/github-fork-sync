# Generates resources/app.ico from a simple fork mark drawn with GDI+.
# Run once when the icon changes; the ICO is committed with the sources.
Add-Type -AssemblyName System.Drawing

$size = 256
$bitmap = New-Object System.Drawing.Bitmap($size, $size)
$graphics = [System.Drawing.Graphics]::FromImage($bitmap)
$graphics.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
$graphics.Clear([System.Drawing.Color]::Transparent)

# Rounded base: 25% corner radius with transparent corners, matching the
# Windows 11 / Argus taskbar icon shape.
$radius = [int]($size * 0.25)
$diameter = $radius * 2
$background = New-Object System.Drawing.SolidBrush([System.Drawing.Color]::FromArgb(24, 24, 27))
# Two rectangles plus four corner circles form the rounded base. This avoids
# GraphicsPath.AddArc so Windows PowerShell 5.1 can run the script as well.
$graphics.FillRectangle($background, $radius, 0, $size - $diameter, $size)
$graphics.FillRectangle($background, 0, $radius, $size, $size - $diameter)
$graphics.FillEllipse($background, 0, 0, $diameter, $diameter)
$graphics.FillEllipse($background, $size - $diameter, 0, $diameter, $diameter)
$graphics.FillEllipse($background, 0, $size - $diameter, $diameter, $diameter)
$graphics.FillEllipse($background, $size - $diameter, $size - $diameter, $diameter, $diameter)

$white = New-Object System.Drawing.SolidBrush([System.Drawing.Color]::White)
$pen = New-Object System.Drawing.Pen([System.Drawing.Color]::White, 18)
$pen.StartCap = [System.Drawing.Drawing2D.LineCap]::Round
$pen.EndCap = [System.Drawing.Drawing2D.LineCap]::Round

# Fork: two source nodes, one destination node, and the joining lines.
$graphics.FillEllipse($white, 42, 42, 48, 48)
$graphics.FillEllipse($white, 166, 42, 48, 48)
$graphics.FillEllipse($white, 104, 166, 48, 48)
$graphics.DrawLine($pen, 66, 90, 66, 118)
$graphics.DrawLine($pen, 190, 90, 190, 118)
$graphics.DrawLine($pen, 66, 118, 128, 142)
$graphics.DrawLine($pen, 190, 118, 128, 142)

$graphics.Dispose()
$pen.Dispose()
$white.Dispose()
$background.Dispose()

$stream = New-Object System.IO.MemoryStream
$bitmap.Save($stream, [System.Drawing.Imaging.ImageFormat]::Png)
$bitmap.Dispose()
$png = $stream.ToArray()
$stream.Dispose()

$out = Join-Path $PSScriptRoot '..\resources\app.ico'
$file = [System.IO.File]::Create($out)
$writer = New-Object System.IO.BinaryWriter($file)
# ICONDIR
$writer.Write([UInt16]0)
$writer.Write([UInt16]1)
$writer.Write([UInt16]1)
# ICONDIRENTRY: 256 px is encoded as 0, PNG payload follows the 22-byte header.
$writer.Write([Byte]0)
$writer.Write([Byte]0)
$writer.Write([Byte]0)
$writer.Write([Byte]0)
$writer.Write([UInt16]1)
$writer.Write([UInt16]32)
$writer.Write([UInt32]$png.Length)
$writer.Write([UInt32]22)
$writer.Write($png)
$writer.Flush()
$writer.Dispose()
$file.Dispose()
Write-Output "wrote $out"
