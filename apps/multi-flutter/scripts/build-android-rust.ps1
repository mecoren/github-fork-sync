# Cross-compile the Rust bridge into Android jniLibs.
#
# Usage (from apps/mobile-flutter):
#   powershell -ExecutionPolicy Bypass -File scripts/build-android-rust.ps1
#   ... -Abis arm64-v8a
#
# Prerequisite: rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android
# This file is intentionally ASCII-only so Windows PowerShell 5.1 can parse it.
param(
    [string[]]$Abis = @("arm64-v8a", "armeabi-v7a", "x86_64"),
    [string]$Profile = "mobile"
)

$ErrorActionPreference = "Stop"

# Gradle 以单个逗号字符串传入 ABI 列表；同时兼容直接传数组或单个值。
$Abis = $Abis | ForEach-Object { $_ -split "," } | Where-Object { $_ }

$appDir = Split-Path -Parent $PSScriptRoot
$repoRoot = Split-Path -Parent (Split-Path -Parent $appDir)

function Resolve-AndroidSdk {
    if ($env:ANDROID_SDK_ROOT) { return $env:ANDROID_SDK_ROOT }
    if ($env:ANDROID_HOME) { return $env:ANDROID_HOME }
    $default = Join-Path $env:LOCALAPPDATA "Android\Sdk"
    if (Test-Path $default) { return $default }
    throw "Android SDK not found: set ANDROID_SDK_ROOT or ANDROID_HOME"
}

function Resolve-Ndk([string]$sdk) {
    if ($env:ANDROID_NDK_HOME) { return $env:ANDROID_NDK_HOME }
    $ndkRoot = Join-Path $sdk "ndk"
    if (-not (Test-Path $ndkRoot)) { throw "NDK not found: install NDK or set ANDROID_NDK_HOME" }
    $latest = Get-ChildItem $ndkRoot -Directory |
        Sort-Object { [version]($_.Name -replace "[^0-9.]", "") } |
        Select-Object -Last 1
    return $latest.FullName
}

$sdk = Resolve-AndroidSdk
$ndk = Resolve-Ndk $sdk
$toolchain = Join-Path $ndk "toolchains\llvm\prebuilt\windows-x86_64\bin"
if (-not (Test-Path $toolchain)) { throw "NDK toolchain missing: $toolchain" }

# aws-lc-sys needs cmake/ninja; prefer the copies bundled with the Android SDK.
$cmakeRoot = Join-Path $sdk "cmake"
if (Test-Path $cmakeRoot) {
    $cmakeBin = Get-ChildItem $cmakeRoot -Directory |
        Sort-Object Name | Select-Object -Last 1 |
        ForEach-Object { Join-Path $_.FullName "bin" }
    if (Test-Path $cmakeBin) { $env:PATH = "$cmakeBin;$env:PATH" }
}

$targets = @{
    "arm64-v8a"   = @{ Rust = "aarch64-linux-android";   Clang = "aarch64-linux-android24-clang.cmd" }
    "armeabi-v7a" = @{ Rust = "armv7-linux-androideabi"; Clang = "armv7a-linux-androideabi24-clang.cmd" }
    "x86_64"      = @{ Rust = "x86_64-linux-android";    Clang = "x86_64-linux-android24-clang.cmd" }
}

$jniRoot = Join-Path $appDir "android\app\src\main\jniLibs"

foreach ($abi in $Abis) {
    if (-not $targets.ContainsKey($abi)) { throw "Unknown ABI: $abi" }
    $target = $targets[$abi]
    $clang = Join-Path $toolchain $target.Clang
    if (-not (Test-Path $clang)) { throw "NDK compiler not found: $clang" }

    Write-Host "==> building $abi ($($target.Rust))"
    $env:CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER = $clang
    $env:CARGO_TARGET_ARMV7_LINUX_ANDROIDEABI_LINKER = $clang
    $env:CARGO_TARGET_X86_64_LINUX_ANDROID_LINKER = $clang
    $env:CC_aarch64_linux_android = $clang
    $env:CC_armv7_linux_androideabi = $clang
    $env:CC_x86_64_linux_android = $clang
    $ar = Join-Path $toolchain "llvm-ar.exe"
    $env:AR_aarch64_linux_android = $ar
    $env:AR_armv7_linux_androideabi = $ar
    $env:AR_x86_64_linux_android = $ar

    & cargo build -p gfs-ffi --profile $Profile --target $target.Rust --target-dir (Join-Path $repoRoot "target\android")
    if ($LASTEXITCODE -ne 0) { throw "cargo build failed for $abi" }

    $so = Join-Path $repoRoot "target\android\$($target.Rust)\$Profile\libgfs_ffi.so"
    if (-not (Test-Path $so)) { throw "missing output: $so" }
    $dest = Join-Path $jniRoot $abi
    New-Item -ItemType Directory -Force -Path $dest | Out-Null
    Copy-Item $so (Join-Path $dest "libgfs_ffi.so") -Force
    Write-Host "    -> $dest\libgfs_ffi.so"
}

Write-Host "done."
