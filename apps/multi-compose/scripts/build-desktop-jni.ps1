# 构建 Windows JNI 并复制到 Compose 可分发资源目录。
$ErrorActionPreference = "Stop"
$scriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$repoRoot = Resolve-Path (Join-Path $scriptDir "../../..")
$appRoot = Resolve-Path (Join-Path $scriptDir "..")
Push-Location $repoRoot
try {
    cargo build -p gfs-jni --release
    if ($LASTEXITCODE -ne 0) { throw "cargo build 失败" }
    $dest = Join-Path $appRoot "desktop-resources/windows"
    New-Item -ItemType Directory -Force -Path $dest | Out-Null
    Copy-Item (Join-Path $repoRoot "target/release/gfs_jni.dll") (Join-Path $dest "gfs_jni.dll") -Force
    Write-Host "copied -> $dest/gfs_jni.dll"
}
finally { Pop-Location }
