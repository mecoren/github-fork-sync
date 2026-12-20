# 采集 Android 模拟器/真机滚动帧耗时（需先安装 debug 或 release APK）。
# 用法：powershell -File scripts/perf-check.ps1 [-Samples "apps/mobile-cmp/dist/github-fork-sync-mobile-0.2.1-android.apk"]
param(
    [string]$Samples = "",
    [int]$SwipeCount = 6
)

$ErrorActionPreference = "Stop"
$scriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$appRoot = (Resolve-Path (Join-Path $scriptDir "..")).Path
$package = "ai.githubforksync.mobile"

& adb shell am force-stop $package
# 清空沙盒，确保每次从 fixture 初始状态（详情抽屉打开）开始。
& adb shell pm clear $package | Out-Null
& adb logcat -c
& adb shell am start -W -n "$package/.MainActivity" --ez fixture true --ez frameStats true | Out-Null
Start-Sleep -Seconds 4
# 关闭 fixture 初始详情抽屉，进入仓库列表。
& adb shell input keyevent 4
Start-Sleep -Seconds 1
for ($i = 0; $i -lt $SwipeCount; $i++) {
    & adb shell input swipe 270 880 270 340 180
    Start-Sleep -Milliseconds 900
}

$lines = & adb logcat -d -s GfsFramePerf:I | Select-String "frame_ms="
$frames = @()
foreach ($line in $lines) {
    if ($line.Line -match "frame_ms=([0-9.]+)") {
        $frames += [double]$Matches[1]
    }
}
if ($frames.Count -eq 0) {
    throw "未采集到帧数据；请确认 APK 已安装且应用在前台。"
}
$sorted = $frames | Sort-Object
function Percentile([double[]]$values, [double]$p) {
    $index = [Math]::Min($values.Length - 1, [Math]::Ceiling($values.Length * $p) - 1)
    return $values[[Math]::Max(0, $index)]
}
$p50 = Percentile $sorted 0.50
$p95 = Percentile $sorted 0.95
$p99 = Percentile $sorted 0.99
$avg = ($frames | Measure-Object -Average).Average
$result = [ordered]@{
    frames = $frames.Count
    avg_ms = [Math]::Round($avg, 2)
    p50_ms = [Math]::Round($p50, 2)
    p95_ms = [Math]::Round($p95, 2)
    p99_ms = [Math]::Round($p99, 2)
    over_16_7ms = ($frames | Where-Object { $_ -gt 16.7 }).Count
}
$outDir = Join-Path $appRoot "dist"
New-Item -ItemType Directory -Force -Path $outDir | Out-Null
$result | ConvertTo-Json | Set-Content -Path (Join-Path $outDir "frame-stats.json") -Encoding UTF8
Write-Host ($result | ConvertTo-Json -Compress)
