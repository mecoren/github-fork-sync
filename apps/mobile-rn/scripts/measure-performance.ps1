# Measure cold start, PSS and gfxinfo on a connected Android device/emulator.
# Usage: powershell -File scripts/measure-performance.ps1 [-Runs 5]
param(
    [int]$Runs = 5,
    [int]$WaitSeconds = 5
)

$ErrorActionPreference = "Stop"
$appDir = Split-Path -Parent $PSScriptRoot
$repoRoot = Split-Path -Parent (Split-Path -Parent $appDir)
$outDir = Join-Path $repoRoot ".screenshots\verify-rn"
New-Item -ItemType Directory -Force -Path $outDir | Out-Null
$adb = (Get-Command adb -ErrorAction Stop).Source
$package = "ai.githubforksync.rn"
$activity = "$package/.MainActivity"

$starts = @()
$pss = @()

for ($index = 1; $index -le $Runs; $index++) {
    & $adb shell am force-stop $package | Out-Null
    Start-Sleep -Milliseconds 500
    $output = (& $adb shell am start -W -n $activity `
        --ez fixture true --es theme dark --es page repos 2>&1 | Out-String)
    $total = [regex]::Match($output, "TotalTime:\s*(\d+)").Groups[1].Value
    $wait = [regex]::Match($output, "WaitTime:\s*(\d+)").Groups[1].Value
    $starts += [pscustomobject]@{
        run = $index
        total_ms = if ($total) { [int]$total } else { $null }
        wait_ms = if ($wait) { [int]$wait } else { $null }
    }
    Start-Sleep -Seconds $WaitSeconds
    $mem = (& $adb shell dumpsys meminfo $package | Out-String)
    $match = [regex]::Match($mem, "TOTAL\s+(\d+)")
    if ($match.Success) {
        $pss += [int]$match.Groups[1].Value
    }
}

# Scroll the repository list and read frame stats.
& $adb shell dumpsys gfxinfo $package reset | Out-Null
Start-Sleep -Milliseconds 300
1..6 | ForEach-Object {
    & $adb shell input swipe 670 2200 670 900 260 | Out-Null
    Start-Sleep -Milliseconds 250
    & $adb shell input swipe 670 900 670 2200 260 | Out-Null
    Start-Sleep -Milliseconds 250
}
$gfx = (& $adb shell dumpsys gfxinfo $package | Out-String)
$janky = [regex]::Match($gfx, "Janky frames:\s*(\d+)\s*\(([\d.]+)%\)")
$p50 = [regex]::Match($gfx, "50th percentile:\s*(\d+)ms")
$p90 = [regex]::Match($gfx, "90th percentile:\s*(\d+)ms")
$p95 = [regex]::Match($gfx, "95th percentile:\s*(\d+)ms")
$p99 = [regex]::Match($gfx, "99th percentile:\s*(\d+)ms")

function Median([int[]]$values) {
    if ($values.Count -eq 0) { return $null }
    $sorted = $values | Sort-Object
    $middle = [int][math]::Floor($sorted.Count / 2)
    if ($sorted.Count % 2 -eq 1) { return $sorted[$middle] }
    return [math]::Round(($sorted[$middle - 1] + $sorted[$middle]) / 2)
}

$summary = [pscustomobject]@{
    package = $package
    runs = $Runs
    cold_start_total_ms = @($starts | ForEach-Object { $_.total_ms } | Where-Object { $_ -ne $null })
    cold_start_wait_ms = @($starts | ForEach-Object { $_.wait_ms } | Where-Object { $_ -ne $null })
    cold_start_median_ms = Median @($starts | ForEach-Object { $_.total_ms } | Where-Object { $_ -ne $null })
    pss_kb = $pss
    pss_median_kb = Median $pss
    janky_frames = if ($janky.Success) { [int]$janky.Groups[1].Value } else { $null }
    janky_percent = if ($janky.Success) { [double]$janky.Groups[2].Value } else { $null }
    frame_p50_ms = if ($p50.Success) { [int]$p50.Groups[1].Value } else { $null }
    frame_p90_ms = if ($p90.Success) { [int]$p90.Groups[1].Value } else { $null }
    frame_p95_ms = if ($p95.Success) { [int]$p95.Groups[1].Value } else { $null }
    frame_p99_ms = if ($p99.Success) { [int]$p99.Groups[1].Value } else { $null }
    device = (& $adb shell getprop ro.product.model | Out-String).Trim()
    api = (& $adb shell getprop ro.build.version.sdk | Out-String).Trim()
}

$path = Join-Path $outDir "performance.json"
$summary | ConvertTo-Json -Depth 4 | Set-Content -Encoding UTF8 $path
$summary | Format-List
Write-Host "saved: $path"
