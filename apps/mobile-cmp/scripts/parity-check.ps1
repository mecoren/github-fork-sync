# Repeatable parity/quality report for mobile-cmp.
# Usage: powershell -File scripts/parity-check.ps1 [-SkipGradle] [-RequireApk]
param(
    [switch]$SkipGradle,
    [switch]$RequireApk
)

$ErrorActionPreference = "Stop"
$scriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$appRoot = (Resolve-Path (Join-Path $scriptDir "..")).Path
$repoRoot = (Resolve-Path (Join-Path $appRoot "../..")).Path
Set-Location $appRoot

$checks = New-Object System.Collections.Generic.List[object]
function Add-Check([string]$name, [bool]$passed, [string]$detail) {
    $checks.Add([pscustomobject]@{ Name = $name; Passed = $passed; Detail = $detail })
}

$versionMap = @{}
foreach ($line in Get-Content (Join-Path $appRoot "version.properties")) {
    if ($line -match '^\s*([A-Z_]+)\s*=\s*(.+?)\s*$') { $versionMap[$Matches[1]] = $Matches[2] }
}
$versionText = "$($versionMap['VERSION_NAME']) ($($versionMap['VERSION_CODE']))"

$gradleChecks = $true
$gradleDetail = "skipped"
if (-not $SkipGradle) {
    if (-not $env:JAVA_HOME) { throw "JAVA_HOME must point to JDK 25" }
    & (Join-Path $appRoot "gradlew.bat") ":composeApp:desktopTest" ":composeApp:lintDebug" "--console=plain"
    if ($LASTEXITCODE -ne 0) {
        $gradleChecks = $false
        $gradleDetail = "gradlew desktopTest/lintDebug failed (exit $LASTEXITCODE)"
    } else {
        $gradleDetail = "desktopTest + lintDebug passed"
    }
}
Add-Check "Gradle tests and lint" $gradleChecks $gradleDetail

$xmlFiles = Get-ChildItem (Join-Path $appRoot "composeApp/build/test-results/desktopTest") -Filter "*.xml" -ErrorAction SilentlyContinue
$tests = 0; $failures = 0; $errors = 0
foreach ($file in $xmlFiles) {
    [xml]$xml = Get-Content $file.FullName
    $tests += [int]$xml.testsuite.tests
    $failures += [int]$xml.testsuite.failures
    $errors += [int]$xml.testsuite.errors
}
Add-Check "Unit test results" ($tests -gt 0 -and $failures -eq 0 -and $errors -eq 0) "$tests tests, $failures failures, $errors errors"

$sourceFiles = (Get-ChildItem (Join-Path $appRoot "composeApp/src/commonMain/kotlin/ai/githubforksync/mobile") -Recurse -Filter "*.kt").FullName
$miuixImports = (Select-String -Path $sourceFiles -Pattern "top\.yukonga\.miuix" -ErrorAction SilentlyContinue | Measure-Object).Count
$glassImports = (Select-String -Path $sourceFiles -Pattern "top\.yukonga\.miuix\.kmp\.glass" -ErrorAction SilentlyContinue | Measure-Object).Count
$saltImports = (Select-String -Path $sourceFiles -Pattern "com\.moriafly\.salt" -ErrorAction SilentlyContinue | Measure-Object).Count
Add-Check "Miuix-only OS4 UI" ($miuixImports -gt 0 -and $glassImports -gt 0 -and $saltImports -eq 0) "miuix refs=$miuixImports, glass refs=$glassImports, salt refs=$saltImports"

$requiredScreens = @(
    "ui/pages/ReposPage.kt", "ui/pages/DetailPanel.kt", "ui/pages/ColumnsSheet.kt",
    "ui/pages/TokensPage.kt", "ui/pages/SettingsPage.kt", "ui/pages/ThemeSettingsPage.kt",
    "ui/pages/AboutPage.kt", "ui/shell/MobileShell.kt"
)
$missing = @()
foreach ($rel in $requiredScreens) {
    if (-not (Test-Path (Join-Path $appRoot "composeApp/src/commonMain/kotlin/ai/githubforksync/mobile/$rel"))) { $missing += $rel }
}
Add-Check "Flutter parity screens" ($missing.Count -eq 0) $(if ($missing.Count -eq 0) { "all screens present" } else { "missing: $($missing -join ', ')" })

$jniLibs = @("arm64-v8a/libgfs_jni.so", "x86_64/libgfs_jni.so")
$missingJni = @()
foreach ($rel in $jniLibs) {
    if (-not (Test-Path (Join-Path $appRoot "composeApp/src/androidMain/jniLibs/$rel"))) { $missingJni += $rel }
}
Add-Check "Android JNI libraries" ($missingJni.Count -eq 0) $(if ($missingJni.Count -eq 0) { "arm64-v8a + x86_64 present" } else { "missing: $($missingJni -join ', ')" })

$apk = Get-ChildItem (Join-Path $appRoot "dist") -Filter "*.apk" -ErrorAction SilentlyContinue | Sort-Object LastWriteTime -Descending | Select-Object -First 1
$apkPassed = ($null -ne $apk) -and (-not $RequireApk -or $apk.Length -gt 0)
Add-Check "Release APK artifact" $apkPassed $(if ($apk) { "$($apk.Name), $($apk.Length) bytes" } else { "not built yet (run scripts/release.ps1 -Build)" })
$jniOk = $true
if ($apk) {
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    $zip = [System.IO.Compression.ZipFile]::OpenRead($apk.FullName)
    $entries = $zip.Entries | ForEach-Object { $_.FullName }
    $zip.Dispose()
    $apkAbis = @("lib/arm64-v8a/libgfs_jni.so", "lib/x86_64/libgfs_jni.so")
    $jniOk = ($apkAbis | Where-Object { $entries -notcontains $_ }).Count -eq 0
}
Add-Check "APK contains JNI for both ABIs" ($null -eq $apk -or $jniOk) $(if ($apk) { "checked APK contents" } else { "no APK to inspect" })

$passed = ($checks | Where-Object { -not $_.Passed }).Count -eq 0
$reportDir = Join-Path $appRoot "dist"
New-Item -ItemType Directory -Force -Path $reportDir | Out-Null
$reportPath = Join-Path $reportDir "mobile-cmp-report.md"
$lines = @(
    "# mobile-cmp parity report",
    "",
    "- Generated: $((Get-Date).ToUniversalTime().ToString('yyyy-MM-ddTHH:mm:ssZ'))",
    "- Version: $versionText",
    "- Result: $(if ($passed) { 'PASS' } else { 'FAIL' })",
    "",
    "| Check | Result | Detail |",
    "|---|---|---|"
)
foreach ($check in $checks) {
    $lines += "| $($check.Name) | $(if ($check.Passed) { 'PASS' } else { 'FAIL' }) | $($check.Detail) |"
}
$lines += @(
    "",
    "## Flutter parity matrix",
    "",
    "Functional parity is verified by unit tests plus desktop preview screenshots and Android fixture smoke checks recorded in `prd/mobile-cmp/verification.md`.",
    ""
)
Set-Content -Path $reportPath -Value $lines -Encoding UTF8
Write-Host "Report: $reportPath"
foreach ($check in $checks) {
    Write-Host ("[{0}] {1} - {2}" -f $(if ($check.Passed) { "PASS" } else { "FAIL" }), $check.Name, $check.Detail)
}
if (-not $passed) { exit 1 }
