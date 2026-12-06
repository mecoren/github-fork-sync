# 输入到可见重绘延迟：把指针移动到导航项上，轮询该像素第一次变化的耗时。
# 同一流程可用于 GPUI 与 Flutter；结果是端到端（输入→合成呈现）的近似值。
# 用法：
#   powershell -File scripts/measure-input-latency.ps1 -ProcessPath <exe> -AppName flutter
param(
    [Parameter(Mandatory = $true)][string]$ProcessPath,
    [Parameter(Mandatory = $true)][string]$AppName,
    [string]$Arguments = '--fixture --opaque-window',
    [string]$OutFile,
    [double]$TargetX = 92,
    [double]$TargetY = 154,
    [int]$Samples = 15
)

Add-Type @'
using System;
using System.Runtime.InteropServices;
public static class GfsLat {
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
    [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
    [DllImport("user32.dll")] public static extern uint GetDpiForWindow(IntPtr hwnd);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hwnd);
    [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr hwnd, IntPtr after, int x, int y, int cx, int cy, uint flags);
    [DllImport("user32.dll")] public static extern IntPtr GetDC(IntPtr hwnd);
    [DllImport("user32.dll")] public static extern int ReleaseDC(IntPtr hwnd, IntPtr hdc);
    [DllImport("gdi32.dll")] public static extern uint GetPixel(IntPtr hdc, int x, int y);
}
'@
[void][GfsLat]::SetProcessDpiAwarenessContext([IntPtr](-4))

function Find-MainWindow([uint32]$TargetPid) {
    for ($attempt = 0; $attempt -lt 300; $attempt++) {
        $script:found = New-Object System.Collections.Generic.List[object]
        $cb = [GfsLat+EnumProc]{
            param($h, $l)
            $owner = [uint32]0
            [void][GfsLat]::GetWindowThreadProcessId($h, [ref]$owner)
            if ($owner -eq $TargetPid -and [GfsLat]::IsWindowVisible($h)) {
                $r = New-Object GfsLat+RECT
                [void][GfsLat]::GetWindowRect($h, [ref]$r)
                $area = [Math]::Max(0, $r.Right - $r.Left) * [Math]::Max(0, $r.Bottom - $r.Top)
                $script:found.Add([pscustomobject]@{ Hwnd = $h; Area = $area })
            }
            return $true
        }
        [void][GfsLat]::EnumWindows($cb, [IntPtr]::Zero)
        $best = $script:found | Sort-Object Area -Descending | Select-Object -First 1
        if ($best -and $best.Area -gt 10000) { return $best.Hwnd }
        Start-Sleep -Milliseconds 100
    }
    throw "main window not found"
}

function Read-Pixel([int]$x, [int]$y) {
    $screenDc = [GfsLat]::GetDC([IntPtr]::Zero)
    try { return [GfsLat]::GetPixel($screenDc, $x, $y) } finally { [void][GfsLat]::ReleaseDC([IntPtr]::Zero, $screenDc) }
}

function Color-Distance([uint32]$a, [uint32]$b) {
    $ar = $a -band 0xFF; $ag = ($a -shr 8) -band 0xFF; $ab = ($a -shr 16) -band 0xFF
    $br = $b -band 0xFF; $bg = ($b -shr 8) -band 0xFF; $bb = ($b -shr 16) -band 0xFF
    return [Math]::Abs($ar - $br) + [Math]::Abs($ag - $bg) + [Math]::Abs($ab - $bb)
}

$root = Split-Path -Parent (Split-Path -Parent (Split-Path -Parent $PSScriptRoot))
$stamp = Get-Date -Format 'yyyyMMdd-HHmmss'
$dir = Join-Path $root ".screenshots\perf-input-$AppName-$stamp"
New-Item -ItemType Directory -Force -Path (Join-Path $dir 'appdata'), (Join-Path $dir 'localappdata') | Out-Null
$env:APPDATA = Join-Path $dir 'appdata'
$env:LOCALAPPDATA = Join-Path $dir 'localappdata'
if (-not $OutFile) { $OutFile = Join-Path $dir 'input-latency.json' }

$argList = $Arguments.Split(' ', [System.StringSplitOptions]::RemoveEmptyEntries)
$process = Start-Process -FilePath $ProcessPath -ArgumentList $argList -PassThru
try {
    $hwnd = Find-MainWindow ([uint32]$process.Id)
    # hover 只发给最顶层窗口；把被测窗口置顶，避免被其他应用遮挡。
    [void][GfsLat]::SetWindowPos($hwnd, [IntPtr](-1), 0, 0, 0, 0, 0x0003 -bor 0x0040)
    [void][GfsLat]::SetForegroundWindow($hwnd)
    Start-Sleep -Seconds 6
    $client = New-Object GfsLat+RECT
    [void][GfsLat]::GetClientRect($hwnd, [ref]$client)
    $origin = New-Object GfsLat+POINT
    [void][GfsLat]::ClientToScreen($hwnd, [ref]$origin)
    $scale = [Math]::Round([GfsLat]::GetDpiForWindow($hwnd) / 96.0, 3)
    $tx = [int]($origin.X + $TargetX * $scale)
    $ty = [int]($origin.Y + $TargetY * $scale)
    $coldX = [int]($origin.X + 600 * $scale)
    $coldY = [int]($origin.Y + 500 * $scale)

    $values = New-Object System.Collections.Generic.List[double]
    for ($i = 0; $i -lt $Samples; $i++) {
        [void][GfsLat]::SetCursorPos($coldX, $coldY)
        Start-Sleep -Milliseconds 700
        $baseline = Read-Pixel $tx $ty
        [void][GfsLat]::SetCursorPos($tx, $ty)
        $watch = [System.Diagnostics.Stopwatch]::StartNew()
        $changed = $false
        while ($watch.Elapsed.TotalMilliseconds -lt 200) {
            $now = Read-Pixel $tx $ty
            if ((Color-Distance $baseline $now) -gt 12) { $changed = $true; break }
        }
        if ($changed) {
            $values.Add($watch.Elapsed.TotalMilliseconds)
        }
    }
    if ($values.Count -eq 0) { throw "hover 未检测到像素变化（坐标 $tx,$ty）" }
    $sorted = $values | Sort-Object
    $p50 = $sorted[[int][Math]::Floor($sorted.Count * 0.5)]
    $p95 = $sorted[[Math]::Min($sorted.Count - 1, [int][Math]::Ceiling($sorted.Count * 0.95) - 1)]
    $result = [ordered]@{
        app        = $AppName
        samples    = $sorted.Count
        p50_ms     = [Math]::Round($p50, 1)
        p95_ms     = [Math]::Round($p95, 1)
        max_ms     = [Math]::Round(($sorted | Measure-Object -Maximum).Maximum, 1)
        min_ms     = [Math]::Round(($sorted | Measure-Object -Minimum).Minimum, 1)
        scale      = $scale
        target     = "$tx,$ty"
    }
    $result | ConvertTo-Json | Set-Content -Path $OutFile -Encoding UTF8
    $result | Format-List
} finally {
    if (-not $process.HasExited) { Stop-Process -Id $process.Id -Force -ErrorAction SilentlyContinue }
}
