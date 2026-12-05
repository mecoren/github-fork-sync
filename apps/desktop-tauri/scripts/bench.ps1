param(
    [Parameter(Mandatory = $true)][string]$Exe,
    [string]$ProcessName = '',
    [string]$Args = '--fixture',
    [int]$Runs = 3,
    [int]$IdleMs = 8000,
    [int]$TimeoutSeconds = 30
)

# 启动/内存基准：两版用同一方法测量，内存统计包含子进程（WebView2 多进程）。
# 启动口径：进程启动 → 出现 >200x200 的可见主窗口（Tauri 还有一个 14x14 的辅助窗口，
# 不能使用 .NET 的 MainWindowHandle）。GPUI 的窗口在创建时即显示，Tauri 在首帧后显示，
# 两者口径略有差异，报告中注明。
$ErrorActionPreference = 'Stop'
$exePath = (Resolve-Path $Exe).Path
if ([string]::IsNullOrEmpty($ProcessName)) {
    $ProcessName = [System.IO.Path]::GetFileNameWithoutExtension($exePath)
}

Add-Type @'
using System;
using System.Runtime.InteropServices;
public static class BenchWin {
    public delegate bool EnumProc(IntPtr hwnd, IntPtr lparam);
    [DllImport("user32.dll")] public static extern bool EnumWindows(EnumProc proc, IntPtr lparam);
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr hwnd, out uint pid);
    [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr hwnd);
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr hwnd, out RECT rect);
    [StructLayout(LayoutKind.Sequential)] public struct RECT { public int Left, Top, Right, Bottom; }
    public static bool HasMainWindow(uint pid) {
        bool found = false;
        EnumWindows((hwnd, lparam) => {
            uint windowPid;
            GetWindowThreadProcessId(hwnd, out windowPid);
            if (windowPid == pid && IsWindowVisible(hwnd)) {
                RECT rect;
                GetWindowRect(hwnd, out rect);
                if ((rect.Right - rect.Left) > 200 && (rect.Bottom - rect.Top) > 200) { found = true; }
            }
            return !found;
        }, IntPtr.Zero);
        return found;
    }
}
'@

function Get-ProcessTree([int]$RootId) {
    $all = Get-CimInstance Win32_Process | Select-Object ProcessId, ParentProcessId
    $ids = New-Object System.Collections.Generic.List[int]
    $ids.Add($RootId)
    $changed = $true
    while ($changed) {
        $changed = $false
        foreach ($proc in $all) {
            if ($ids.Contains([int]$proc.ParentProcessId) -and -not $ids.Contains([int]$proc.ProcessId)) {
                $ids.Add([int]$proc.ProcessId)
                $changed = $true
            }
        }
    }
    return $ids
}

function Stop-AppTree([int]$RootId) {
    $ids = Get-ProcessTree $RootId
    foreach ($id in $ids) {
        Stop-Process -Id $id -Force -ErrorAction SilentlyContinue
    }
}

$results = @()
for ($run = 1; $run -le $Runs; $run++) {
    $argList = @()
    if (-not [string]::IsNullOrWhiteSpace($Args)) {
        $argList = $Args.Split(' ', [System.StringSplitOptions]::RemoveEmptyEntries)
    }
    $startedAt = Get-Date
    $process = Start-Process -FilePath $exePath -ArgumentList $argList -PassThru
    $startupMs = $null
    $deadline = $startedAt.AddSeconds($TimeoutSeconds)
    while ((Get-Date) -lt $deadline) {
        Start-Sleep -Milliseconds 10
        $current = Get-Process -Id $process.Id -ErrorAction SilentlyContinue
        if (-not $current) { break }
        if ([BenchWin]::HasMainWindow([uint32]$process.Id)) {
            $startupMs = [math]::Round(((Get-Date) - $startedAt).TotalMilliseconds, 1)
            break
        }
    }
    if ($null -eq $startupMs) {
        Write-Warning "run ${run}: window not detected within $TimeoutSeconds s"
    }
    Start-Sleep -Milliseconds $IdleMs
    $ids = Get-ProcessTree $process.Id
    $procs = Get-Process -Id $ids -ErrorAction SilentlyContinue
    $private = ($procs | Measure-Object -Property PrivateMemorySize64 -Sum).Sum
    $working = ($procs | Measure-Object -Property WorkingSet64 -Sum).Sum
    $results += [pscustomobject]@{
        run       = $run
        startupMs = $startupMs
        privateMB = [math]::Round($private / 1MB, 1)
        workSetMB = [math]::Round($working / 1MB, 1)
        processes = @($procs).Count
    }
    Stop-AppTree $process.Id
    Start-Sleep -Seconds 2
}

$results | Format-Table -AutoSize
$median = $results | Sort-Object startupMs | Select-Object -Skip ([math]::Floor($results.Count / 2)) -First 1
Write-Output ("median startup: {0} ms, private: {1} MB, working set: {2} MB, processes: {3}" -f `
    $median.startupMs, $median.privateMB, $median.workSetMB, $median.processes)
