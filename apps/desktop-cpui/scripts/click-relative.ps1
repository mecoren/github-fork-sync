param([double]$X, [double]$Y, [string]$ProcessName = 'github-fork-sync-cpui', [switch]$Right, [switch]$Hover)
Add-Type @'
using System;
using System.Runtime.InteropServices;
public static class ClickRel {
  public delegate bool EnumProc(IntPtr hwnd, IntPtr lparam);
  [DllImport("user32.dll")] public static extern bool SetProcessDpiAwarenessContext(IntPtr ctx);
  [DllImport("user32.dll")] public static extern bool EnumWindows(EnumProc cb, IntPtr lparam);
  [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr hwnd, out uint pid);
  [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr hwnd);
  [StructLayout(LayoutKind.Sequential)] public struct RECT { public int Left, Top, Right, Bottom; }
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr hwnd, out RECT rect);
  [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hwnd);
  [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr hwnd, uint msg, UIntPtr wparam, IntPtr lparam);
  [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr hwnd, IntPtr after, int x, int y, int cx, int cy, uint flags);
  [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr hwnd, int cmd);
  [DllImport("user32.dll")] public static extern bool ScreenToClient(IntPtr hwnd, ref POINT point);
  [StructLayout(LayoutKind.Sequential)] public struct POINT { public int X, Y; }
  [DllImport("user32.dll")] public static extern bool BringWindowToTop(IntPtr hwnd);
  [DllImport("user32.dll")] public static extern void mouse_event(uint flags, uint dx, uint dy, uint data, UIntPtr extra);
}
'@
[void][ClickRel]::SetProcessDpiAwarenessContext([IntPtr](-4))
$proc = Get-Process -Name $ProcessName | Select-Object -First 1
$pidTarget = [uint32]$proc.Id
$best = [IntPtr]::Zero; $area = 0
$cb = [ClickRel+EnumProc]{ param($h,$l); $o=[uint32]0; [void][ClickRel]::GetWindowThreadProcessId($h,[ref]$o); if ($o -eq $pidTarget -and [ClickRel]::IsWindowVisible($h)) { $r=New-Object ClickRel+RECT; [void][ClickRel]::GetWindowRect($h,[ref]$r); $a=($r.Right-$r.Left)*($r.Bottom-$r.Top); if ($a -gt $script:area) { $script:area=$a; $script:best=$h } }; return $true }
[void][ClickRel]::EnumWindows($cb,[IntPtr]::Zero)
$h = $script:best
[void][ClickRel]::ShowWindow($h, 9)
[void][ClickRel]::SetWindowPos($h, [IntPtr](-1), 0, 0, 0, 0, 0x0001 -bor 0x0002 -bor 0x0040)
Start-Sleep -Milliseconds 150
$ok = [ClickRel]::SetForegroundWindow($h)
[void][ClickRel]::BringWindowToTop($h)
Start-Sleep -Milliseconds 300
[void][ClickRel]::SetWindowPos($h, [IntPtr](-2), 0, 0, 0, 0, 0x0001 -bor 0x0002 -bor 0x0040)
Write-Output "foreground=$ok"
$r = New-Object ClickRel+RECT; [void][ClickRel]::GetWindowRect($h,[ref]$r)
$scale = ($r.Right - $r.Left) / 1180.0
$px = $r.Left + [int]($X * $scale)
$py = $r.Top + [int]($Y * $scale)
[void][ClickRel]::SetCursorPos($px,$py)
Start-Sleep -Milliseconds 120
if ($Hover) {
  Write-Output "hovered $X,$Y -> $px,$py (scale $scale)"
} elseif ($Right) {
  [ClickRel]::mouse_event(0x0008,0,0,0,[UIntPtr]::Zero)
Start-Sleep -Milliseconds 60
  [ClickRel]::mouse_event(0x0010,0,0,0,[UIntPtr]::Zero)
} else {
  [ClickRel]::mouse_event(0x0002,0,0,0,[UIntPtr]::Zero)
  Start-Sleep -Milliseconds 100
  [ClickRel]::mouse_event(0x0004,0,0,0,[UIntPtr]::Zero)
}
Write-Output "clicked $X,$Y -> $px,$py (scale $scale)"