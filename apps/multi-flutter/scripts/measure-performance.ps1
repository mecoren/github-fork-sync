# 测量启动到主窗口可见、空闲内存与 10 秒内存增长。
# GPUI 与 Flutter 使用同一流程；结果写入 JSON 供对比。
# 用法：
#   powershell -File scripts/measure-performance.ps1 -ProcessPath <exe> -AppName flutter-release
param(
    [Parameter(Mandatory = $true)][string]$ProcessPath,
    [Parameter(Mandatory = $true)][string]$AppName,
    [string]$Arguments = '--fixture --opaque-window',
    [string]$OutFile
)

Add-Type @'
using System;
using System.Runtime.InteropServices;
public static class GfsPerf {
    public delegate bool EnumProc(IntPtr hwnd, IntPtr lparam);
    [DllImport("user32.dll")] public static extern bool SetProcessDpiAwarenessContext(IntPtr ctx);
    [DllImport("user32.dll")] public static extern bool EnumWindows(EnumProc cb, IntPtr lparam);
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr hwnd, out uint pid);
    [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr hwnd);
    [StructLayout(LayoutKind.Sequential)] public struct RECT { public int Left, Top, Right, Bottom; }
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr hwnd, out RECT rect);
}
'@
[void][GfsPerf]::SetProcessDpiAwarenessContext([IntPtr](-4))

function Find-MainWindow {
    param([uint32]$TargetPid)
    $script:bestArea = 0
    $script:bestHwnd = [IntPtr]::Zero
    $cb = [GfsPerf+EnumProc]{
        param($h, $l)
        $owner = [uint32]0
        [void][GfsPerf]::GetWindowThreadProcessId($h, [ref]$owner)
        if ($owner -eq $TargetPid -and [GfsPerf]::IsWindowVisible($h)) {
            $r = New-Object GfsPerf+RECT
            [void][GfsPerf]::GetWindowRect($h, [ref]$r)
            $area = [Math]::Max(0, $r.Right - $r.Left) * [Math]::Max(0, $r.Bottom - $r.Top)
            if ($area -gt $script:bestArea) {
                $script:bestArea = $area
                $script:bestHwnd = $h
            }
        }
        return $true
    }
    [void][GfsPerf]::EnumWindows($cb, [IntPtr]::Zero)
    return $script:bestHwnd
}

$root = Split-Path -Parent (Split-Path -Parent (Split-Path -Parent $PSScriptRoot))
$stamp = Get-Date -Format 'yyyyMMdd-HHmmss'
$dir = Join-Path $root ".screenshots\perf-$AppName-$stamp"
$appData = Join-Path $dir 'appdata'
$localAppData = Join-Path $dir 'localappdata'
New-Item -ItemType Directory -Force -Path $appData, $localAppData | Out-Null
$env:APPDATA = $appData
$env:LOCALAPPDATA = $localAppData
$env:GFS_STATS_PATH = Join-Path $dir 'stats.jsonl'

if (-not $OutFile) { $OutFile = Join-Path $dir 'metrics.json' }

$stopwatch = [System.Diagnostics.Stopwatch]::StartNew()
$argList = $Arguments.Split(' ', [System.StringSplitOptions]::RemoveEmptyEntries)
$process = Start-Process -FilePath $ProcessPath -ArgumentList $argList -PassThru
$hwnd = [IntPtr]::Zero
for ($i = 0; $i -lt 3000; $i++) {
    Start-Sleep -Milliseconds 10
    $hwnd = Find-MainWindow -TargetPid ([uint32]$process.Id)
    if ($hwnd -ne [IntPtr]::Zero -and $script:bestArea -gt 10000) { break }
}
$startupMs = $stopwatch.Elapsed.TotalMilliseconds
Start-Sleep -Seconds 5
$process.Refresh()
$ws5 = $process.WorkingSet64
$pm5 = $process.PrivateMemorySize64
Start-Sleep -Seconds 5
$process.Refresh()
$ws10 = $process.WorkingSet64
$pm10 = $process.PrivateMemorySize64
$result = [ordered]@{
    app           = $AppName
    startup_ms    = [Math]::Round($startupMs, 1)
    working_set_5s_mb  = [Math]::Round($ws5 / 1MB, 2)
    private_5s_mb      = [Math]::Round($pm5 / 1MB, 2)
    working_set_10s_mb = [Math]::Round($ws10 / 1MB, 2)
    private_10s_mb     = [Math]::Round($pm10 / 1MB, 2)
    window_found  = ($hwnd -ne [IntPtr]::Zero)
}
$result | ConvertTo-Json | Set-Content -Path $OutFile -Encoding UTF8
Stop-Process -Id $process.Id -Force -ErrorAction SilentlyContinue
$result | Format-List
