# Capture a fixture screenshot from a connected Android device/emulator.
# Usage: powershell -File scripts/capture-screenshots.ps1 -Name repos-dark -Theme dark -Page repos
param(
    [string]$Name = "repos-dark",
    [ValidateSet("dark", "light")]
    [string]$Theme = "dark",
    [ValidateSet("repos", "tokens", "settings")]
    [string]$Page = "repos",
    [switch]$NoFixture,
    [int]$WaitSeconds = 3
)

$ErrorActionPreference = "Stop"
$appDir = Split-Path -Parent $PSScriptRoot
$repoRoot = Split-Path -Parent (Split-Path -Parent $appDir)
$outDir = Join-Path $repoRoot ".screenshots\verify-rn"
New-Item -ItemType Directory -Force -Path $outDir | Out-Null

$adb = (Get-Command adb -ErrorAction Stop).Source
$fixture = if ($NoFixture) { "false" } else { "true" }
$remote = "/sdcard/gfs-$Name.png"

& $adb shell am force-stop ai.githubforksync.rn
& $adb shell am start -n ai.githubforksync.rn/.MainActivity `
    --ez fixture $fixture --es theme $Theme --es page $Page | Out-Null
Start-Sleep -Seconds $WaitSeconds
& $adb shell screencap -p $remote
& $adb pull $remote (Join-Path $outDir "$Name.png") | Out-Null
& $adb shell rm $remote
Write-Host "saved: $(Join-Path $outDir "$Name.png")"
