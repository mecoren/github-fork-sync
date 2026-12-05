# Captures the top-level window of a process, DPI-aware, optionally restoring
# and resizing it first. Usage:
#   powershell -File scripts/capture-window.ps1 -ProcessName github-fork-sync-iced `
#     -Out shot.png -Width 1770 -Height 1140 -X 80 -Y 60
param(
    [string]$ProcessName = 'github-fork-sync-iced',
    [string]$Out = 'window.png',
    [int]$Width = 0,
    [int]$Height = 0,
    [int]$X = 80,
    [int]$Y = 60
)

Add-Type -AssemblyName System.Drawing
Add-Type @'
using System;
using System.Runtime.InteropServices;
public static class WinCap {
    [StructLayout(LayoutKind.Sequential)] public struct RECT { public int Left, Top, Right, Bottom; }
    [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
    [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr hwnd, IntPtr hdc, uint flags);
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr hwnd, out RECT rect);
    [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr hwnd, int cmd);
    [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr hwnd, IntPtr after, int x, int y, int cx, int cy, uint flags);
}
'@
[void][WinCap]::SetProcessDPIAware()

$process = Get-Process -Name $ProcessName -ErrorAction Stop | Where-Object { $_.MainWindowHandle -ne 0 -and $_.MainWindowTitle -ne '' } | Select-Object -First 1
if (-not $process) { throw "no window for $ProcessName" }
$hwnd = $process.MainWindowHandle
if ($Width -gt 0 -and $Height -gt 0) {
    [void][WinCap]::ShowWindow($hwnd, 9) # SW_RESTORE
    [void][WinCap]::SetWindowPos($hwnd, [IntPtr]::Zero, $X, $Y, $Width, $Height, 0x0004) # SWP_NOZORDER
    Start-Sleep -Milliseconds 900
}
$rect = New-Object WinCap+RECT
[void][WinCap]::GetWindowRect($hwnd, [ref]$rect)
$width = [Math]::Max(1, $rect.Right - $rect.Left)
$height = [Math]::Max(1, $rect.Bottom - $rect.Top)
$bitmap = New-Object System.Drawing.Bitmap($width, $height)
$graphics = [System.Drawing.Graphics]::FromImage($bitmap)
$hdc = $graphics.GetHdc()
[void][WinCap]::PrintWindow($hwnd, $hdc, 2) # PW_RENDERFULLCONTENT
$graphics.ReleaseHdc($hdc)
$graphics.Dispose()
$full = [System.IO.Path]::GetFullPath($Out)
$bitmap.Save($full, [System.Drawing.Imaging.ImageFormat]::Png)
$bitmap.Dispose()
Write-Output "wrote $Out ${width}x${height}"
