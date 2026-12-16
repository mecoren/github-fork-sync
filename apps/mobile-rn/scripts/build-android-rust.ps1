# Cross-compile the Rust bridge (gfs-ffi) into Android static libraries.
#
# Usage (from apps/mobile-rn):
#   powershell -ExecutionPolicy Bypass -File scripts/build-android-rust.ps1
#   ... -Abis arm64-v8a
#
# Prerequisites:
#   rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android
#   Android SDK + NDK 27.1 (or ANDROID_NDK_HOME)
# The file is intentionally ASCII-only so Windows PowerShell 5.1 can parse it.
param(
    [string[]]$Abis = @("arm64-v8a", "x86_64"),
    [string]$Profile = "mobile"
)

$ErrorActionPreference = "Stop"

# Gradle may pass "-Abis a,b" as one argument or as separate array elements.
$Abis = $Abis | ForEach-Object { $_ -split "," } | Where-Object { $_ }

$appDir = Split-Path -Parent $PSScriptRoot
$repoRoot = if ($env:GFS_REPO_ROOT) {
    $env:GFS_REPO_ROOT
} else {
    Split-Path -Parent (Split-Path -Parent $appDir)
}

function Resolve-AndroidSdk {
    if ($env:ANDROID_SDK_ROOT) { return $env:ANDROID_SDK_ROOT }
    if ($env:ANDROID_HOME) { return $env:ANDROID_HOME }
    $default = Join-Path $env:LOCALAPPDATA "Android\Sdk"
    if (Test-Path $default) { return $default }
    throw "Android SDK not found: set ANDROID_SDK_ROOT or ANDROID_HOME"
}

function Resolve-Ndk([string]$sdk) {
    if ($env:ANDROID_NDK_HOME) { return $env:ANDROID_NDK_HOME }
    $preferred = Join-Path $sdk "ndk\27.1.12297006"
    if (Test-Path $preferred) { return $preferred }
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

# aws-lc-sys (rustls backend) needs cmake/ninja; prefer the copies bundled with the SDK.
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

$rustRoot = Join-Path $appDir "android\app\src\main\rust"
$targetDir = Join-Path $repoRoot "target\mobile-rn"
$ar = Join-Path $toolchain "llvm-ar.exe"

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
    $env:AR_aarch64_linux_android = $ar
    $env:AR_armv7_linux_androideabi = $ar
    $env:AR_x86_64_linux_android = $ar
    # Android 15 requires 16 KB page alignment for native libraries.
    $env:CARGO_TARGET_AARCH64_LINUX_ANDROID_RUSTFLAGS = "-C link-arg=-Wl,-z,max-page-size=16384"
    $env:CARGO_TARGET_ARMV7_LINUX_ANDROIDEABI_RUSTFLAGS = "-C link-arg=-Wl,-z,max-page-size=16384"
    $env:CARGO_TARGET_X86_64_LINUX_ANDROID_RUSTFLAGS = "-C link-arg=-Wl,-z,max-page-size=16384"

    & cargo build --manifest-path (Join-Path $repoRoot "Cargo.toml") -p gfs-ffi --profile $Profile --target $target.Rust --target-dir $targetDir
    if ($LASTEXITCODE -ne 0) { throw "cargo build failed for $abi" }

    $library = Join-Path $targetDir "$($target.Rust)\$Profile\libgfs_ffi.a"
    if (-not (Test-Path $library)) { throw "missing output: $library" }
    $dest = Join-Path $rustRoot $abi
    New-Item -ItemType Directory -Force -Path $dest | Out-Null
    Copy-Item $library (Join-Path $dest "libgfs_ffi.a") -Force
    Write-Host "    -> $dest\libgfs_ffi.a"
}

Write-Host "done."
