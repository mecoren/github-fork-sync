# 捕获 Flutter 窗口客户区。Impeller 使用 DXGI 交换链，PrintWindow 可能返回全黑，
# 因此这里把窗口置前后用 BitBlt 从屏幕复制客户区（仅用于本地验证）。
param(
    [Parameter(Mandatory = $true)][string]$ProcessName,
    [Parameter(Mandatory = $true)][string]$OutFile
)

Add-Type -AssemblyName System.Drawing
Add-Type @'
using System;
using System.Runtime.InteropServices;
public static class GfsCap {
    public delegate bool EnumProc(IntPtr hwnd, IntPtr lparam);
    [StructLayout(LayoutKind.Sequential)] public struct RECT { public int Left, Top, Right, Bottom; }
    [StructLayout(LayoutKind.Sequential)] public struct POINT { public int X, Y; }
    [DllImport("user32.dll")] public static extern bool SetProcessDpiAwarenessContext(IntPtr ctx);
    [DllImport("user32.dll")] public static extern bool EnumWindows(EnumProc cb, IntPtr lparam);
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr hwnd, out uint pid);
    [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr hwnd);
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr hwnd, out RECT rect);
    [DllImport("user32.dll")] public static extern bool GetClientRect(IntPtr hwnd, out RECT rect);
    [DllImport("user32.dll")] public static extern bool ClientToScreen(IntPtr hwnd, ref POINT point);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hwnd);
    [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr hwnd, IntPtr after, int x, int y, int cx, int cy, uint flags);
}
'@
$HWND_TOPMOST = [IntPtr](-1)
$HWND_NOTOPMOST = [IntPtr](-2)
$SWP_NOMOVE = 0x0002
$SWP_NOSIZE = 0x0001
$SWP_SHOWWINDOW = 0x0040
[void][GfsCap]::SetProcessDpiAwarenessContext([IntPtr](-4))

$process = Get-Process -Name $ProcessName -ErrorAction Stop | Where-Object { $_.MainWindowTitle -ne "" } | Select-Object -First 1
if (-not $process) { throw "no visible $ProcessName window" }
$targetPid = [uint32]$process.Id
$bestHwnd = [IntPtr]::Zero
$bestArea = 0
$cb = [GfsCap+EnumProc]{
    param($h, $l)
    $owner = [uint32]0
    [void][GfsCap]::GetWindowThreadProcessId($h, [ref]$owner)
    if ($owner -eq $targetPid -and [GfsCap]::IsWindowVisible($h)) {
        $r = New-Object GfsCap+RECT
        [void][GfsCap]::GetWindowRect($h, [ref]$r)
        $area = [Math]::Max(0, $r.Right - $r.Left) * [Math]::Max(0, $r.Bottom - $r.Top)
        if ($area -gt $script:bestArea) {
            $script:bestArea = $area
            $script:bestHwnd = $h
        }
    }
    return $true
}
[void][GfsCap]::EnumWindows($cb, [IntPtr]::Zero)
if ($bestHwnd -eq [IntPtr]::Zero) { throw "main window not found" }

[void][GfsCap]::SetWindowPos($bestHwnd, $HWND_TOPMOST, 0, 0, 0, 0, $SWP_NOMOVE -bor $SWP_NOSIZE -bor $SWP_SHOWWINDOW)
[void][GfsCap]::SetForegroundWindow($bestHwnd)
Start-Sleep -Milliseconds 700

$client = New-Object GfsCap+RECT
[void][GfsCap]::GetClientRect($bestHwnd, [ref]$client)
$origin = New-Object GfsCap+POINT
[void][GfsCap]::ClientToScreen($bestHwnd, [ref]$origin)
$width = $client.Right - $client.Left
$height = $client.Bottom - $client.Top

$bitmap = New-Object System.Drawing.Bitmap($width, $height)
$graphics = [System.Drawing.Graphics]::FromImage($bitmap)
$graphics.CopyFromScreen($origin.X, $origin.Y, 0, 0, (New-Object System.Drawing.Size($width, $height)))
$graphics.Dispose()
$full = [System.IO.Path]::GetFullPath($OutFile)
New-Item -ItemType Directory -Force -Path (Split-Path -Parent $full) | Out-Null
$bitmap.Save($full, [System.Drawing.Imaging.ImageFormat]::Png)
$bitmap.Dispose()
[void][GfsCap]::SetWindowPos($bestHwnd, $HWND_NOTOPMOST, 0, 0, 0, 0, $SWP_NOMOVE -bor $SWP_NOSIZE)
Write-Output "wrote $OutFile ($width x $height)"
