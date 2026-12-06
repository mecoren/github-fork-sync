# DPI-aware window capture for parity checks.
# PowerShell is DPI-unaware, so the window rect is scaled back to physical pixels
# using GetDpiForWindow. The largest top-level window of the process is used,
# because .NET's MainWindowHandle can point at Tauri's 14x14 helper window.
#
# Usage: powershell -File scripts/capture-window.ps1 -ProcessName github-fork-sync-tauri -Out shot.png
param(
    [string]$ProcessName = 'github-fork-sync-tauri',
    [string]$Out = 'window.png'
)

Add-Type @'
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
public static class WinCapDpi {
    public delegate bool EnumProc(IntPtr hwnd, IntPtr lparam);
    [DllImport("user32.dll")] public static extern bool EnumWindows(EnumProc proc, IntPtr lparam);
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr hwnd, out uint pid);
    [DllImport("user32.dll")] public static extern uint GetDpiForWindow(IntPtr hwnd);
    [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr hwnd, IntPtr hdc, uint flags);
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr hwnd, out RECT rect);
    [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr hwnd);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hwnd);
    [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
    [StructLayout(LayoutKind.Sequential)] public struct RECT { public int Left, Top, Right, Bottom; }

    public static IntPtr LargestWindow(uint pid) {
        IntPtr best = IntPtr.Zero;
        long bestArea = 0;
        EnumWindows((hwnd, lparam) => {
            uint windowPid;
            GetWindowThreadProcessId(hwnd, out windowPid);
            if (windowPid == pid && IsWindowVisible(hwnd)) {
                RECT rect;
                GetWindowRect(hwnd, out rect);
                long area = (long)(rect.Right - rect.Left) * (rect.Bottom - rect.Top);
                if (area > bestArea) {
                    bestArea = area;
                    best = hwnd;
                }
            }
            return true;
        }, IntPtr.Zero);
        return best;
    }
}
'@

Add-Type -AssemblyName System.Drawing

$process = Get-Process -Name $ProcessName -ErrorAction Stop | Select-Object -First 1
# 启动瞬间可能只有 14x14 的辅助窗口，轮询等待真正的主窗口。
$hwnd = [IntPtr]::Zero
for ($i = 0; $i -lt 100; $i++) {
    $hwnd = [WinCapDpi]::LargestWindow([uint32]$process.Id)
    if ($hwnd -ne [IntPtr]::Zero) {
        $probe = New-Object WinCapDpi+RECT
        [void][WinCapDpi]::GetWindowRect($hwnd, [ref]$probe)
        if (($probe.Right - $probe.Left) -gt 200 -and ($probe.Bottom - $probe.Top) -gt 200) { break }
    }
    Start-Sleep -Milliseconds 100
}
if ($hwnd -eq [IntPtr]::Zero) { throw "no visible window for $ProcessName" }
# 激活窗口并把指针移到角落，避免 hover 状态影响对比。
[void][WinCapDpi]::SetForegroundWindow($hwnd)
[void][WinCapDpi]::SetCursorPos(3, 3)
Start-Sleep -Milliseconds 300
$rect = New-Object WinCapDpi+RECT
[void][WinCapDpi]::GetWindowRect($hwnd, [ref]$rect)
$dpi = [WinCapDpi]::GetDpiForWindow($hwnd)
$scale = if ($dpi -gt 0) { $dpi / 96.0 } else { 1.0 }
$width = [Math]::Max(1, [Math]::Round(($rect.Right - $rect.Left) * $scale))
$height = [Math]::Max(1, [Math]::Round(($rect.Bottom - $rect.Top) * $scale))
$bitmap = New-Object System.Drawing.Bitmap($width, $height)
$graphics = [System.Drawing.Graphics]::FromImage($bitmap)
$hdc = $graphics.GetHdc()
# 2 = PW_RENDERFULLCONTENT, needed for GPU-composited windows.
[void][WinCapDpi]::PrintWindow($hwnd, $hdc, 2)
$graphics.ReleaseHdc($hdc)
$graphics.Dispose()
$full = [System.IO.Path]::GetFullPath($Out)
$bitmap.Save($full, [System.Drawing.Imaging.ImageFormat]::Png)
$bitmap.Dispose()
Write-Output "wrote $Out ($width x $height, dpi=$dpi)"
