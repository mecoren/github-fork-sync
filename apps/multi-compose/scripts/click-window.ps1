param(
    [Parameter(Mandatory = $true)][string]$ProcessName,
    [Parameter(Mandatory = $true)][int]$X,
    [Parameter(Mandatory = $true)][int]$Y,
    [ValidateSet("left", "right")][string]$Button = "left"
)

Add-Type @'
using System;
using System.Runtime.InteropServices;
public static class GfsClick {
    public delegate bool EnumProc(IntPtr hwnd, IntPtr lparam);
    [StructLayout(LayoutKind.Sequential)] public struct RECT { public int Left, Top, Right, Bottom; }
    [DllImport("user32.dll")] public static extern bool EnumWindows(EnumProc cb, IntPtr lparam);
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr hwnd, out uint pid);
    [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr hwnd);
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr hwnd, out RECT rect);
    [DllImport("user32.dll")] public static extern bool GetClientRect(IntPtr hwnd, out RECT rect);
    [DllImport("user32.dll")] public static extern bool ClientToScreen(IntPtr hwnd, ref POINT point);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hwnd);
    [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr hwnd, IntPtr after, int x, int y, int cx, int cy, uint flags);
    [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
    [DllImport("user32.dll")] public static extern void mouse_event(uint flags, uint dx, uint dy, uint data, UIntPtr extra);
    [StructLayout(LayoutKind.Sequential)] public struct POINT { public int X, Y; }
}
'@

$process = Get-Process -Name $ProcessName -ErrorAction Stop |
    Where-Object { $_.MainWindowTitle -ne "" } | Select-Object -First 1
if (-not $process) { throw "no visible window" }
$targetPid = [uint32]$process.Id
$best = [IntPtr]::Zero
$bestArea = 0
$cb = [GfsClick+EnumProc]{
    param($h, $l)
    $owner = [uint32]0
    [void][GfsClick]::GetWindowThreadProcessId($h, [ref]$owner)
    if ($owner -eq $targetPid -and [GfsClick]::IsWindowVisible($h)) {
        $r = New-Object GfsClick+RECT
        [void][GfsClick]::GetWindowRect($h, [ref]$r)
        $area = [Math]::Max(0, $r.Right - $r.Left) * [Math]::Max(0, $r.Bottom - $r.Top)
        if ($area -gt $script:bestArea) {
            $script:bestArea = $area
            $script:best = $h
        }
    }
    return $true
}
[void][GfsClick]::EnumWindows($cb, [IntPtr]::Zero)
if ($best -eq [IntPtr]::Zero) { throw "main window not found" }

$rect = New-Object GfsClick+RECT
[void][GfsClick]::GetWindowRect($best, [ref]$rect)
$client = New-Object GfsClick+RECT
[void][GfsClick]::GetClientRect($best, [ref]$client)
$origin = New-Object GfsClick+POINT
[void][GfsClick]::ClientToScreen($best, [ref]$origin)
$HWND_TOPMOST = [IntPtr](-1)
$SWP_NOMOVE = 0x0002
$SWP_NOSIZE = 0x0001
$SWP_SHOWWINDOW = 0x0040
[void][GfsClick]::SetWindowPos($best, $HWND_TOPMOST, 0, 0, 0, 0, $SWP_NOMOVE -bor $SWP_NOSIZE -bor $SWP_SHOWWINDOW)
[void][GfsClick]::SetForegroundWindow($best)
Start-Sleep -Milliseconds 700
[void][GfsClick]::SetCursorPos($origin.X + $X, $origin.Y + $Y)
Start-Sleep -Milliseconds 150

$down = if ($Button -eq "right") { 0x0008 } else { 0x0002 }
$up = if ($Button -eq "right") { 0x0010 } else { 0x0004 }
[GfsClick]::mouse_event($down, 0, 0, 0, [UIntPtr]::Zero)
Start-Sleep -Milliseconds 60
[GfsClick]::mouse_event($up, 0, 0, 0, [UIntPtr]::Zero)
Write-Output "clicked $Button at client $X,$Y (screen $($origin.X + $X),$($origin.Y + $Y))"
