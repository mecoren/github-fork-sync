# Build, verify and collect mobile-cmp release artifacts.
# Usage:
#   powershell -File scripts/release.ps1 -Bump patch -Build
#   powershell -File scripts/release.ps1 -Channel beta -BetaNumber 1 -Build -RequireSigning
param(
    [ValidateSet("none", "build", "patch", "minor", "major")]
    [string]$Bump = "none",
    [ValidateSet("beta", "stable")]
    [string]$Channel = "stable",
    [string]$BetaNumber = "1",
    [switch]$Build,
    [switch]$SkipTests,
    [switch]$RequireSigning
)

$ErrorActionPreference = "Stop"
$scriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$appRoot = (Resolve-Path (Join-Path $scriptDir "..")).Path
$repoRoot = (Resolve-Path (Join-Path $appRoot "../..")).Path
Set-Location $appRoot

if (-not $env:JAVA_HOME) {
    throw "JAVA_HOME is not set. JDK 25 is required by SaltUI JVM artifacts."
}
$javaExe = Join-Path $env:JAVA_HOME "bin/java.exe"
if (-not (Test-Path $javaExe)) {
    throw "JAVA_HOME does not contain bin/java.exe: $env:JAVA_HOME"
}
$previousErrorAction = $ErrorActionPreference
$ErrorActionPreference = "Continue"
$javaVersion = (& $javaExe -version 2>&1 | Out-String)
$ErrorActionPreference = $previousErrorAction
if ($javaVersion -notmatch '"25\.') {
    throw "JDK 25 is required. Current java -version:`n$javaVersion"
}

$versionFile = Join-Path $appRoot "version.properties"
function Read-Version {
    $map = @{}
    foreach ($line in Get-Content $versionFile) {
        if ($line -match '^\s*([A-Z_]+)\s*=\s*(.+?)\s*$') {
            $map[$Matches[1]] = $Matches[2]
        }
    }
    if (-not $map.ContainsKey("VERSION_NAME") -or -not $map.ContainsKey("VERSION_CODE")) {
        throw "version.properties must define VERSION_NAME and VERSION_CODE"
    }
    return @{
        Name = $map["VERSION_NAME"]
        Code = [int]$map["VERSION_CODE"]
    }
}

function Write-Version([string]$name, [int]$code) {
    $content = @(
        "# mobile-cmp version source; maintained by scripts/release.ps1.",
        "VERSION_NAME=$name",
        "VERSION_CODE=$code"
    )
    Set-Content -Path $versionFile -Value $content -Encoding ASCII
}

$version = Read-Version
switch ($Bump) {
    "patch" {
        $parts = $version.Name.Split(".")
        if ($parts.Length -ne 3) { throw "VERSION_NAME must be MAJOR.MINOR.PATCH" }
        $version.Name = "$($parts[0]).$($parts[1]).$([int]$parts[2] + 1)"
        $version.Code += 1
        Write-Version $version.Name $version.Code
    }
    "minor" {
        $parts = $version.Name.Split(".")
        if ($parts.Length -ne 3) { throw "VERSION_NAME must be MAJOR.MINOR.PATCH" }
        $version.Name = "$($parts[0]).$([int]$parts[1] + 1).0"
        $version.Code += 1
        Write-Version $version.Name $version.Code
    }
    "major" {
        $parts = $version.Name.Split(".")
        if ($parts.Length -ne 3) { throw "VERSION_NAME must be MAJOR.MINOR.PATCH" }
        $version.Name = "$([int]$parts[0] + 1).0.0"
        $version.Code += 1
        Write-Version $version.Name $version.Code
    }
    "build" {
        $version.Code += 1
        Write-Version $version.Name $version.Code
    }
}

$baseName = $version.Name
$displayVersion = if ($Channel -eq "beta") { "$baseName-beta.$BetaNumber" } else { $baseName }
Write-Host "mobile-cmp version: $displayVersion (code $($version.Code)), channel=$Channel"

function Find-SigningValue([string]$envName, [string]$localKey) {
    $value = [Environment]::GetEnvironmentVariable("MOBILE_CMP_$envName")
    if (-not $value) {
        $localFile = Join-Path $appRoot "local.properties"
        if (Test-Path $localFile) {
            foreach ($line in Get-Content $localFile) {
                if ($line -match "^\s*mobileCmp\.$([Regex]::Escape($localKey))\s*=\s*(.+?)\s*$") {
                    $value = $Matches[1]
                    break
                }
            }
        }
    }
    return $value
}

$keystore = Find-SigningValue "KEYSTORE_PATH" "KEYSTORE_PATH"
if ($RequireSigning -and -not $keystore) {
    throw "MOBILE_CMP_KEYSTORE_PATH (or local.properties mobileCmp.KEYSTORE_PATH) is required for signed release."
}
if (-not $keystore) {
    Write-Warning "No release keystore configured; Gradle falls back to the local debug key. Do not distribute this artifact as a production release."
    $env:MOBILE_CMP_KEYSTORE_PATH = ""
} elseif (-not (Test-Path $keystore)) {
    throw "Release keystore not found: $keystore"
} else {
    $env:MOBILE_CMP_KEYSTORE_PATH = (Resolve-Path $keystore).Path
}

if (-not $Build) {
    Write-Host "Version metadata updated. Pass -Build to run verification and packaging."
    exit 0
}

if (-not $SkipTests) {
    Write-Host "==> Desktop JNI + unit tests + Android lint"
    & powershell -NoProfile -ExecutionPolicy Bypass -File (Join-Path $scriptDir "build-desktop-jni.ps1")
    if ($LASTEXITCODE -ne 0) { throw "build-desktop-jni.ps1 failed" }
    & (Join-Path $appRoot "gradlew.bat") ":composeApp:desktopTest" ":composeApp:lintDebug" "--console=plain"
    if ($LASTEXITCODE -ne 0) { throw "Gradle checks failed" }
}

Write-Host "==> Android JNI (arm64-v8a, x86_64)"
& powershell -NoProfile -ExecutionPolicy Bypass -File (Join-Path $scriptDir "build-android-jni.ps1")
if ($LASTEXITCODE -ne 0) { throw "build-android-jni.ps1 failed" }

Write-Host "==> Android release APK + AAB"
& (Join-Path $appRoot "gradlew.bat") ":composeApp:assembleRelease" ":composeApp:bundleRelease" `
    "-Pchannel=$Channel" "-PbetaNumber=$BetaNumber" "--console=plain"
if ($LASTEXITCODE -ne 0) { throw "Gradle release build failed" }

$apk = Get-ChildItem (Join-Path $appRoot "composeApp/build/outputs/apk/release") -Filter "*.apk" -ErrorAction SilentlyContinue |
    Sort-Object LastWriteTime -Descending | Select-Object -First 1
$aab = Get-ChildItem (Join-Path $appRoot "composeApp/build/outputs/bundle/release") -Filter "*.aab" -ErrorAction SilentlyContinue |
    Sort-Object LastWriteTime -Descending | Select-Object -First 1
if (-not $apk) { throw "Release APK not found under composeApp/build/outputs/apk/release" }
if (-not $aab) { throw "Release AAB not found under composeApp/build/outputs/bundle/release" }

$dist = Join-Path $appRoot "dist"
New-Item -ItemType Directory -Force -Path $dist | Out-Null
$apkOut = Join-Path $dist "github-fork-sync-mobile-$displayVersion-android.apk"
$aabOut = Join-Path $dist "github-fork-sync-mobile-$displayVersion-android.aab"
Copy-Item $apk.FullName $apkOut -Force
Copy-Item $aab.FullName $aabOut -Force

function Find-BuildTool([string]$name) {
    $sdk = if ($env:ANDROID_HOME) { $env:ANDROID_HOME } else { Join-Path $env:LOCALAPPDATA "Android/Sdk" }
    if (-not (Test-Path $sdk)) { return $null }
    $tool = Get-ChildItem (Join-Path $sdk "build-tools") -Directory -ErrorAction SilentlyContinue |
        Sort-Object Name -Descending |
        ForEach-Object { Join-Path $_.FullName $name } |
        Where-Object { Test-Path $_ } |
        Select-Object -First 1
    return $tool
}

$apksigner = Find-BuildTool "apksigner.bat"
if ($apksigner) {
    Write-Host "==> Verify APK signature"
    & $apksigner verify --verbose $apkOut
    if ($LASTEXITCODE -ne 0) { throw "apksigner verify failed" }
} else {
    Write-Warning "apksigner not found; skipped APK signature verification."
}

function Get-Sha256([string]$path) {
    return (Get-FileHash -Algorithm SHA256 -Path $path).Hash.ToLowerInvariant()
}
$apkHash = Get-Sha256 $apkOut
$aabHash = Get-Sha256 $aabOut
Set-Content -Path "$apkOut.sha256" -Value "$apkHash  $(Split-Path -Leaf $apkOut)" -Encoding ASCII
Set-Content -Path "$aabOut.sha256" -Value "$aabHash  $(Split-Path -Leaf $aabOut)" -Encoding ASCII

$commit = "unknown"
try {
    Push-Location $repoRoot
    $commit = (& git rev-parse --short HEAD 2>$null | Out-String).Trim()
    Pop-Location
} catch { Pop-Location -ErrorAction SilentlyContinue }

$info = [ordered]@{
    app = "mobile-cmp"
    versionName = $displayVersion
    baseVersion = $baseName
    versionCode = $version.Code
    channel = $Channel
    commit = $commit
    builtAt = (Get-Date).ToUniversalTime().ToString("yyyy-MM-ddTHH:mm:ssZ")
    apk = [ordered]@{
        file = (Split-Path -Leaf $apkOut)
        bytes = (Get-Item $apkOut).Length
        sha256 = $apkHash
    }
    aab = [ordered]@{
        file = (Split-Path -Leaf $aabOut)
        bytes = (Get-Item $aabOut).Length
        sha256 = $aabHash
    }
}
$info | ConvertTo-Json -Depth 5 | Set-Content -Path (Join-Path $dist "build-info.json") -Encoding UTF8

Write-Host "==> Artifacts"
Write-Host "  $apkOut ($((Get-Item $apkOut).Length) bytes)"
Write-Host "  $aabOut ($((Get-Item $aabOut).Length) bytes)"
Write-Host "  sha256(apk) = $apkHash"
Write-Host "  sha256(aab) = $aabHash"
