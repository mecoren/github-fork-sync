# 构建 Compose 端 Android JNI 动态库并复制到 jniLibs。
# 用法：powershell -File scripts/build-android-jni.ps1 [-Ndk <ndk 目录>] [-Abis "arm64-v8a,x86_64"]

param(
    [string]$Ndk = "",
    [string]$Abis = "arm64-v8a,x86_64"
)

$ErrorActionPreference = "Stop"
$scriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$repoRoot = Resolve-Path (Join-Path $scriptDir "../../..")
$appRoot = Resolve-Path (Join-Path $scriptDir "..")

if (-not $Ndk) {
    $sdk = if ($env:ANDROID_HOME) { $env:ANDROID_HOME } else { Join-Path $env:LOCALAPPDATA "Android/Sdk" }
    $Ndk = Get-ChildItem (Join-Path $sdk "ndk") -Directory |
        Sort-Object Name -Descending |
        Select-Object -First 1 -ExpandProperty FullName
}
if (-not $Ndk -or -not (Test-Path $Ndk)) {
    throw "找不到 Android NDK；请通过 -Ndk 指定"
}

$toolchain = Join-Path $Ndk "toolchains/llvm/prebuilt/windows-x86_64/bin"
$targets = @{
    "arm64-v8a" = @{ Target = "aarch64-linux-android"; Cc = "aarch64-linux-android24-clang.cmd" }
    "x86_64"    = @{ Target = "x86_64-linux-android"; Cc = "x86_64-linux-android24-clang.cmd" }
}

Push-Location $repoRoot
try {
    foreach ($abi in $Abis.Split(",")) {
        $spec = $targets[$abi.Trim()]
        if (-not $spec) { throw "不支持的 ABI: $abi" }
        Write-Host "==> $abi ($($spec.Target))"
        $env:CC_aarch64_linux_android = Join-Path $toolchain $targets["arm64-v8a"].Cc
        $env:AR_aarch64_linux_android = Join-Path $toolchain "llvm-ar.exe"
        $env:CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER = $env:CC_aarch64_linux_android
        $env:CC_x86_64_linux_android = Join-Path $toolchain $targets["x86_64"].Cc
        $env:AR_x86_64_linux_android = Join-Path $toolchain "llvm-ar.exe"
        $env:CARGO_TARGET_X86_64_LINUX_ANDROID_LINKER = $env:CC_x86_64_linux_android
        cargo build -p gfs-jni --target $spec.Target --profile mobile
        if ($LASTEXITCODE -ne 0) { throw "cargo build 失败: $abi" }

        $source = Join-Path $repoRoot "target/$($spec.Target)/mobile/libgfs_jni.so"
        $destDir = Join-Path $appRoot "composeApp/src/androidMain/jniLibs/$abi"
        New-Item -ItemType Directory -Force -Path $destDir | Out-Null
        Copy-Item $source (Join-Path $destDir "libgfs_jni.so") -Force
        Write-Host "    copied -> $destDir"
    }
}
finally {
    Pop-Location
}
