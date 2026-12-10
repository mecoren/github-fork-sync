# Captures a Rune window at physical DPI without activating it.
# Usage: powershell -File scripts/capture-window.ps1 -ProcessName github-fork-sync-rune -Out shot.png
param(
    [string]$ProcessName = 'github-fork-sync-rune',
    [Parameter(Mandatory = $true)][string]$Out
)

Add-Type -AssemblyName System.Drawing
Add-Type @'
using System;
using System.Runtime.InteropServices;
public static class RuneCapture {
    [StructLayout(LayoutKind.Sequential)] public struct RECT { public int Left, Top, Right, Bottom; }
    [DllImport("user32.dll")] public static extern bool SetProcessDpiAwarenessContext(IntPtr ctx);
    [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr hwnd, IntPtr hdc, uint flags);
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr hwnd, out RECT rect);
}
'@
# Physical pixels: without this the bitmap is logical while PrintWindow renders at 1.75x.
[void][RuneCapture]::SetProcessDpiAwarenessContext([IntPtr](-4))

$process = Get-Process -Name $ProcessName -ErrorAction Stop | Where-Object { $_.MainWindowHandle -ne 0 } | Select-Object -First 1
if (-not $process) { throw "no window for $ProcessName" }
$hwnd = $process.MainWindowHandle
$rect = New-Object RuneCapture+RECT
[void][RuneCapture]::GetWindowRect($hwnd, [ref]$rect)
$width = [Math]::Max(1, $rect.Right - $rect.Left)
$height = [Math]::Max(1, $rect.Bottom - $rect.Top)
$bitmap = New-Object System.Drawing.Bitmap($width, $height)
$graphics = [System.Drawing.Graphics]::FromImage($bitmap)
$hdc = $graphics.GetHdc()
# 2 = PW_RENDERFULLCONTENT, needed for GPU-composited windows.
[void][RuneCapture]::PrintWindow($hwnd, $hdc, 2)
$graphics.ReleaseHdc($hdc)
$graphics.Dispose()
$bitmap.Save([System.IO.Path]::GetFullPath($Out))
$bitmap.Dispose()
Write-Output "wrote $Out ($width x $height)"
