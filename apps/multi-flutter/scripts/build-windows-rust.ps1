# 构建 Flutter Windows 桌面端依赖的 Rust 动态库，并复制到 runner 输出目录。
#
# 由 windows/runner/CMakeLists.txt 的 POST_BUILD 调用；也可以在仓库根目录手动执行。
# 用法：
#   powershell -File scripts/build-windows-rust.ps1 -Profile release -OutDir <exe 目录>
param(
    [ValidateSet('debug', 'release')]
    [string]$Profile = 'release',
    [Parameter(Mandatory = $true)][string]$OutDir
)

$ErrorActionPreference = 'Stop'

$appDir = Split-Path -Parent $PSScriptRoot
$repoRoot = Split-Path -Parent (Split-Path -Parent $appDir)
$targetDir = Join-Path $repoRoot 'target'
$dll = Join-Path $targetDir "$Profile\gfs_ffi.dll"

$cargoArgs = @('build', '-p', 'gfs-ffi', '--target-dir', $targetDir)
if ($Profile -eq 'release') {
    $cargoArgs += '--release'
}

Push-Location $repoRoot
try {
    & cargo @cargoArgs
    if ($LASTEXITCODE -ne 0) {
        throw "cargo build 失败（exit $LASTEXITCODE）"
    }
} finally {
    Pop-Location
}

if (-not (Test-Path -LiteralPath $dll)) {
    throw "未找到 $dll"
}

New-Item -ItemType Directory -Force -Path $OutDir | Out-Null
Copy-Item -LiteralPath $dll -Destination (Join-Path $OutDir 'gfs_ffi.dll') -Force
Write-Output "gfs_ffi.dll -> $OutDir"
