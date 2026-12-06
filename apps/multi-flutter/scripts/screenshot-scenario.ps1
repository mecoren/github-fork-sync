# 通过应用自身的离屏截图模式生成固定逻辑尺寸的 PNG。
# 用法：
#   powershell -File scripts/screenshot-scenario.ps1 -Name repos-dark -Size 1180x760 -Page repos -Theme dark
# 说明：截图由 Flutter 的 RepaintBoundary 渲染，不受屏幕尺寸、DPI 或窗口遮挡影响。
param(
    [Parameter(Mandatory = $true)][string]$Name,
    [string]$Size = '1180x760',
    [string]$Page = 'repos',
    [ValidateSet('dark', 'light', 'system')][string]$Theme = 'dark',
    [switch]$Fixture = $true,
    [switch]$OpaqueWindow = $true
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent (Split-Path -Parent (Split-Path -Parent $PSScriptRoot))
$app = Join-Path $root 'apps\multi-flutter'
$exe = Join-Path $app 'build\windows\x64\runner\Debug\github-fork-sync-flutter.exe'
if (-not (Test-Path -LiteralPath $exe)) {
    throw "未找到 $exe，请先执行 flutter build windows --debug"
}

$outDir = Join-Path $root ".screenshots\verify-flutter\scenarios"
$shot = Join-Path $outDir "$Name.png"
$data = Join-Path $outDir "data-$Name"
Remove-Item -LiteralPath $shot -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force -Path $outDir, (Join-Path $data 'appdata'), (Join-Path $data 'localappdata') | Out-Null

$env:APPDATA = Join-Path $data 'appdata'
$env:LOCALAPPDATA = Join-Path $data 'localappdata'

$args = @('--screenshot', $shot, '--size', $Size, '--page', $Page, '--theme', $Theme)
if ($Fixture) { $args += '--fixture' }
if ($OpaqueWindow) { $args += '--opaque-window' }

$process = Start-Process -FilePath $exe -ArgumentList $args -PassThru
try {
    for ($i = 0; $i -lt 300; $i++) {
        Start-Sleep -Milliseconds 100
        if (Test-Path -LiteralPath $shot) { break }
        if ($process.HasExited) { throw "应用提前退出（exit $($process.ExitCode)）" }
    }
    if (-not (Test-Path -LiteralPath $shot)) { throw "等待截图超时：$shot" }
    Write-Output "wrote $shot"
} finally {
    if (-not $process.HasExited) {
        Stop-Process -Id $process.Id -Force -ErrorAction SilentlyContinue
    }
}
