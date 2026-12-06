# 捕获指定进程的顶层窗口（不激活窗口）。
# 与 GPUI 的 capture-window.ps1 相比，本脚本显式声明 Per-Monitor V2 DPI 感知，
# 否则在高 DPI 下 GetWindowRect 返回虚拟化尺寸，PrintWindow 会裁掉右侧/底部。
param(
    [string]$ProcessName = 'github-fork-sync-dioxus',
    [string]$OutFile = 'window.png'
)

Add-Type -AssemblyName System.Drawing
Add-Type @'
using System;
using System.Runtime.InteropServices;
public static class WinCapDpi {
    public delegate bool EnumProc(IntPtr hwnd, IntPtr lparam);
    [DllImport("user32.dll")] public static extern bool SetProcessDpiAwarenessContext(IntPtr ctx);
    [DllImport("user32.dll")] public static extern bool EnumWindows(EnumProc cb, IntPtr lparam);
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr hwnd, out uint pid);
    [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr hwnd);
    [StructLayout(LayoutKind.Sequential)] public struct RECT { public int Left, Top, Right, Bottom; }
    [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr hwnd, IntPtr hdc, uint flags);
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr hwnd, out RECT rect);
}
'@

# DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2 = -4
[void][WinCapDpi]::SetProcessDpiAwarenessContext([IntPtr](-4))

$process = Get-Process -Name $ProcessName -ErrorAction Stop | Select-Object -First 1
if (-not $process) { throw "no process for $ProcessName" }
$targetPid = [uint32]$process.Id
# Dioxus/winit 可能为 IME、tooltip 等创建额外的顶层窗口；选择面积最大的可见窗口。
$bestHwnd = [IntPtr]::Zero
$bestArea = 0
$cb = [WinCapDpi+EnumProc]{
    param($h, $l)
    $owner = [uint32]0
    [void][WinCapDpi]::GetWindowThreadProcessId($h, [ref]$owner)
    if ($owner -eq $targetPid -and [WinCapDpi]::IsWindowVisible($h)) {
        $r = New-Object WinCapDpi+RECT
        [void][WinCapDpi]::GetWindowRect($h, [ref]$r)
        $area = [Math]::Max(0, $r.Right - $r.Left) * [Math]::Max(0, $r.Bottom - $r.Top)
        if ($area -gt $script:bestArea) {
            $script:bestArea = $area
            $script:bestHwnd = $h
        }
    }
    return $true
}
[void][WinCapDpi]::EnumWindows($cb, [IntPtr]::Zero)
$hwnd = $script:bestHwnd
if ($hwnd -eq [IntPtr]::Zero) { throw "no visible window for $ProcessName" }
$rect = New-Object WinCapDpi+RECT
[void][WinCapDpi]::GetWindowRect($hwnd, [ref]$rect)
$width = [Math]::Max(1, $rect.Right - $rect.Left)
$height = [Math]::Max(1, $rect.Bottom - $rect.Top)
$bitmap = New-Object System.Drawing.Bitmap($width, $height)
$graphics = [System.Drawing.Graphics]::FromImage($bitmap)
$hdc = $graphics.GetHdc()
# 2 = PW_RENDERFULLCONTENT，GPU 合成窗口需要。
[void][WinCapDpi]::PrintWindow($hwnd, $hdc, 2)
$graphics.ReleaseHdc($hdc)
$graphics.Dispose()
$full = [System.IO.Path]::GetFullPath($OutFile)
$bitmap.Save($full, [System.Drawing.Imaging.ImageFormat]::Png)
$bitmap.Dispose()
Write-Output "wrote $OutFile ($width x $height)"

