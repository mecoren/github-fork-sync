# 截图矩阵：在隔离的 APPDATA 下按固定窗口尺寸采集各页面、主题与交互态。
# GPUI 与 Slint 共用同一脚本和同一组逻辑坐标；布局逐像素对等时，
# 同一坐标在两端应落在同一控件上。该脚本只用于本地验证，不参与应用构建。
#
# 用法：
#   powershell -File scripts/capture-matrix.ps1 -Exe <exe> -ProcessName <name> -OutDir <dir>
#   可选 -Only repos-dark,repos-light 只跑指定场景；运行期间会移动鼠标，请勿同时操作。
param(
    [Parameter(Mandatory = $true)][string]$Exe,
    [Parameter(Mandatory = $true)][string]$ProcessName,
    [Parameter(Mandatory = $true)][string]$OutDir,
    [string[]]$Only = @()
)
# 用 -File 调用时 "a,b,c" 是单个字符串，这里统一拆成数组。
if ($Only.Count -eq 1) { $Only = @($Only[0] -split ',' | Where-Object { $_ }) }

Add-Type -AssemblyName System.Drawing
Add-Type @'
using System;
using System.Runtime.InteropServices;
public static class MatrixNative {
    public delegate bool EnumProc(IntPtr hwnd, IntPtr lparam);
    [StructLayout(LayoutKind.Sequential)] public struct RECT { public int Left, Top, Right, Bottom; }
    [StructLayout(LayoutKind.Sequential)] public struct POINT { public int X, Y; }
    [DllImport("user32.dll")] public static extern bool SetProcessDpiAwarenessContext(IntPtr ctx);
    [DllImport("user32.dll")] public static extern bool EnumWindows(EnumProc cb, IntPtr lparam);
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr hwnd, out uint pid);
    [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr hwnd);
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr hwnd, out RECT rect);
    [DllImport("user32.dll")] public static extern bool GetClientRect(IntPtr hwnd, out RECT rect);
    [DllImport("user32.dll")] public static extern bool ClientToScreen(IntPtr hwnd, ref POINT point);
    [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr hwnd, IntPtr after, int x, int y, int cx, int cy, uint flags);
    [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
    [DllImport("user32.dll")] public static extern void mouse_event(uint flags, uint dx, uint dy, uint data, UIntPtr extra);
    [DllImport("user32.dll")] public static extern void keybd_event(byte key, byte scan, uint flags, UIntPtr extra);
    [DllImport("user32.dll")] public static extern uint GetDpiForWindow(IntPtr hwnd);
    [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr hwnd, IntPtr hdc, uint flags);
}
'@
# DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2 = -4；否则高 DPI 下坐标与截图被虚拟化。
[void][MatrixNative]::SetProcessDpiAwarenessContext([IntPtr](-4))

# 数据目录按场景隔离在 $OutDir 下，避免读写真实设置与 Token。
New-Item -ItemType Directory -Force -Path $OutDir | Out-Null
$exePath = [System.IO.Path]::GetFullPath($Exe)

function Get-MainHwnd([uint32]$TargetPid) {
    for ($attempt = 0; $attempt -lt 200; $attempt++) {
        $script:found = New-Object System.Collections.Generic.List[object]
        $cb = [MatrixNative+EnumProc]{
            param($h, $l)
            $owner = [uint32]0
            [void][MatrixNative]::GetWindowThreadProcessId($h, [ref]$owner)
            if ($owner -eq $TargetPid -and [MatrixNative]::IsWindowVisible($h)) {
                $r = New-Object MatrixNative+RECT
                [void][MatrixNative]::GetWindowRect($h, [ref]$r)
                $area = [Math]::Max(0, $r.Right - $r.Left) * [Math]::Max(0, $r.Bottom - $r.Top)
                $script:found.Add([pscustomobject]@{ Hwnd = $h; Area = $area })
            }
            return $true
        }
        [void][MatrixNative]::EnumWindows($cb, [IntPtr]::Zero)
        $best = $script:found | Sort-Object Area -Descending | Select-Object -First 1
        if ($best -and $best.Area -gt 10000) { return $best.Hwnd }
        Start-Sleep -Milliseconds 100
    }
    throw "main window not found for pid $TargetPid"
}

function Get-ClientInfo([IntPtr]$Hwnd) {
    $wr = New-Object MatrixNative+RECT
    [void][MatrixNative]::GetWindowRect($Hwnd, [ref]$wr)
    $cr = New-Object MatrixNative+RECT
    [void][MatrixNative]::GetClientRect($Hwnd, [ref]$cr)
    $p = New-Object MatrixNative+POINT
    [void][MatrixNative]::ClientToScreen($Hwnd, [ref]$p)
    [pscustomobject]@{
        Left    = $wr.Left
        Top     = $wr.Top
        Width   = $wr.Right - $wr.Left
        Height  = $wr.Bottom - $wr.Top
        ClientX = $p.X
        ClientY = $p.Y
        ClientW = $cr.Right
        ClientH = $cr.Bottom
        Scale   = [MatrixNative]::GetDpiForWindow($Hwnd) / 96.0
    }
}

# 把窗口放到固定位置，并让「客户区」等于「逻辑尺寸 × 缩放」的物理尺寸。
# 无边框窗口可能带不可见的非客户区边框，所以要先量出差值再设窗口尺寸。
function Set-WindowSize([IntPtr]$Hwnd, [int]$LogicalW, [int]$LogicalH) {
    $info = Get-ClientInfo $Hwnd
    $outerW = [int][Math]::Round($LogicalW * $info.Scale) + ($info.Width - $info.ClientW)
    $outerH = [int][Math]::Round($LogicalH * $info.Scale) + ($info.Height - $info.ClientH)
    [void][MatrixNative]::SetWindowPos($Hwnd, [IntPtr](-1), 40, 40, $outerW, $outerH, 0x0040)
    Start-Sleep -Milliseconds 700
}

# 只保存客户区：两端的无边框窗口可能带有不可见的缩放边框，裁掉后尺寸才可比。
function Save-ClientCapture([IntPtr]$Hwnd, [string]$Path) {
    # 窗口刚创建或刚调整时矩形可能暂时无效，重试几次再放弃。
    $info = $null
    for ($attempt = 0; $attempt -lt 10; $attempt++) {
        $info = Get-ClientInfo $Hwnd
        if ($info.ClientW -gt 0 -and $info.ClientH -gt 0 -and $info.Width -ge $info.ClientW -and $info.Height -ge $info.ClientH) { break }
        Start-Sleep -Milliseconds 300
    }
    if ($info.ClientW -le 0 -or $info.ClientH -le 0) {
        throw "window rect stayed invalid for hwnd $Hwnd ($($info.Width) x $($info.Height))"
    }
    $bitmap = New-Object System.Drawing.Bitmap($info.Width, $info.Height)
    $graphics = [System.Drawing.Graphics]::FromImage($bitmap)
    $hdc = $graphics.GetHdc()
    # 2 = PW_RENDERFULLCONTENT，GPU 合成窗口需要。
    [void][MatrixNative]::PrintWindow($Hwnd, $hdc, 2)
    $graphics.ReleaseHdc($hdc)
    $graphics.Dispose()
    $ox = $info.ClientX - $info.Left
    $oy = $info.ClientY - $info.Top
    if ($ox -ne 0 -or $oy -ne 0 -or $info.Width -ne $info.ClientW -or $info.Height -ne $info.ClientH) {
        $rect = New-Object System.Drawing.Rectangle($ox, $oy, $info.ClientW, $info.ClientH)
        $cropped = $bitmap.Clone($rect, $bitmap.PixelFormat)
        $bitmap.Dispose()
        $bitmap = $cropped
    }
    $full = [System.IO.Path]::GetFullPath($Path)
    $bitmap.Save($full, [System.Drawing.Imaging.ImageFormat]::Png)
    $bitmap.Dispose()
    Write-Output "wrote $Path ($($info.ClientW) x $($info.ClientH), scale $($info.Scale))"
}

# X/Y 为窗口逻辑坐标（相对客户区左上角）。
function Move-Mouse([IntPtr]$Hwnd, [double]$X, [double]$Y) {
    $info = Get-ClientInfo $Hwnd
    $sx = [int]($info.ClientX + $X * $info.Scale)
    $sy = [int]($info.ClientY + $Y * $info.Scale)
    [void][MatrixNative]::SetCursorPos($sx, $sy)
    Start-Sleep -Milliseconds 120
}

function Invoke-Click([IntPtr]$Hwnd, [double]$X, [double]$Y, [switch]$Right) {
    Move-Mouse $Hwnd $X $Y
    $down = if ($Right) { 0x0008 } else { 0x0002 }
    $up = if ($Right) { 0x0010 } else { 0x0004 }
    [MatrixNative]::mouse_event($down, 0, 0, 0, [UIntPtr]::Zero)
    Start-Sleep -Milliseconds 40
    [MatrixNative]::mouse_event($up, 0, 0, 0, [UIntPtr]::Zero)
    Start-Sleep -Milliseconds 500
}

function Invoke-Drag([IntPtr]$Hwnd, [double]$X1, [double]$Y1, [double]$X2, [double]$Y2) {
    Move-Mouse $Hwnd $X1 $Y1
    $info = Get-ClientInfo $Hwnd
    [MatrixNative]::mouse_event(0x0002, 0, 0, 0, [UIntPtr]::Zero)
    for ($step = 1; $step -le 12; $step++) {
        $x = [int]($info.ClientX + ($X1 + ($X2 - $X1) * $step / 12.0) * $info.Scale)
        $y = [int]($info.ClientY + ($Y1 + ($Y2 - $Y1) * $step / 12.0) * $info.Scale)
        [void][MatrixNative]::SetCursorPos($x, $y)
        Start-Sleep -Milliseconds 30
    }
    [MatrixNative]::mouse_event(0x0004, 0, 0, 0, [UIntPtr]::Zero)
    Start-Sleep -Milliseconds 600
}

# 发送一个带 Ctrl 的按键，例如 Ctrl+B / Ctrl+1。
function Invoke-DoubleClick([IntPtr]$Hwnd, [double]$X, [double]$Y) {
    Move-Mouse $Hwnd $X $Y
    [MatrixNative]::mouse_event(0x0002, 0, 0, 0, [UIntPtr]::Zero)
    Start-Sleep -Milliseconds 40
    [MatrixNative]::mouse_event(0x0004, 0, 0, 0, [UIntPtr]::Zero)
    Start-Sleep -Milliseconds 80
    [MatrixNative]::mouse_event(0x0002, 0, 0, 0, [UIntPtr]::Zero)
    Start-Sleep -Milliseconds 40
    [MatrixNative]::mouse_event(0x0004, 0, 0, 0, [UIntPtr]::Zero)
    Start-Sleep -Milliseconds 700
}

function Invoke-CtrlKey([byte]$Key) {
    [MatrixNative]::keybd_event(0x11, 0, 0, [UIntPtr]::Zero)
    Start-Sleep -Milliseconds 30
    [MatrixNative]::keybd_event($Key, 0, 0, [UIntPtr]::Zero)
    Start-Sleep -Milliseconds 30
    [MatrixNative]::keybd_event($Key, 0, 2, [UIntPtr]::Zero)
    [MatrixNative]::keybd_event(0x11, 0, 2, [UIntPtr]::Zero)
    Start-Sleep -Milliseconds 700
}

# 场景使用的逻辑坐标，按 GPUI 的布局常量推算（默认 1180×760，导航展开 184，详情栏 348）。
$navX = 12 + 184 / 2
$toolbarY = 48 + 12 + 32 + 12 + 78 + 12 + 24
$detailsW = 348
$tableRight = 1180 - 12 - $detailsW
$toggleX = $tableRight - 12 - 16
# 表格宽 624 < 980 时检查/同步退化为 32px 图标按钮。
$syncX = $tableRight - 12 - 32 - 12 - 16
$checkX = $syncX - 40
$headerY = $toolbarY + 24 + 26
$statusHeaderX = 12 + 184 + 36 + 280 + 65
$rowX = 12 + 184 + 36 + 140
$rowY = $toolbarY + 24 + 52 + 75
# 导航是整列（一直到底部），底部 Token 入口中心 = 窗口高 − 8 − 36/2。
$tokenFooterY = 760 - 8 - 18

function Start-Scenario([string]$Name, [string]$Arguments, [int]$SettleMs, [scriptblock]$Body) {
    if ($Only.Count -gt 0 -and $Only -notcontains $Name) { return }
    Write-Output "== $Name =="
    # 每个场景用全新的数据目录：应用会把 --page、详情栏开关等立刻写回设置，
    # 共用目录会让后面的场景停在上一场景留下的状态。
    $env:APPDATA = Join-Path $OutDir "appdata-$Name"
    $env:LOCALAPPDATA = Join-Path $OutDir "localappdata-$Name"
    Remove-Item -Recurse -Force $env:APPDATA, $env:LOCALAPPDATA -ErrorAction SilentlyContinue
    New-Item -ItemType Directory -Force -Path $env:APPDATA, $env:LOCALAPPDATA | Out-Null
    $process = Start-Process -FilePath $exePath -ArgumentList $Arguments -PassThru
    try {
        $hwnd = Get-MainHwnd ([uint32]$process.Id)
        Set-WindowSize $hwnd 1180 760
        # 启动 Toast 5 秒后消失；默认等它消失再截，避免时间相关的差异。
        Start-Sleep -Milliseconds $SettleMs
        & $Body $hwnd
    } finally {
        if (-not $process.HasExited) { Stop-Process -Id $process.Id -Force -ErrorAction SilentlyContinue }
    }
}

function Save-Shot([IntPtr]$Hwnd, [string]$Name) {
    Save-ClientCapture $Hwnd (Join-Path $OutDir "$Name.png")
}

$fixture = '--fixture --opaque-window'

Start-Scenario 'repos-dark' "$fixture --theme dark" 6500 { param($h) Save-Shot $h 'repos-dark' }
Start-Scenario 'repos-light' "$fixture --theme light" 6500 { param($h) Save-Shot $h 'repos-light' }
Start-Scenario 'repos-dark-toast' "$fixture --theme dark" 1500 { param($h) Save-Shot $h 'repos-dark-toast' }
Start-Scenario 'tokens-dark' "$fixture --theme dark --page tokens" 6500 { param($h) Save-Shot $h 'tokens-dark' }
Start-Scenario 'tokens-light' "$fixture --theme light --page tokens" 6500 { param($h) Save-Shot $h 'tokens-light' }
Start-Scenario 'settings-dark' "$fixture --theme dark --page settings" 6500 { param($h) Save-Shot $h 'settings-dark' }
Start-Scenario 'settings-light' "$fixture --theme light --page settings" 6500 { param($h) Save-Shot $h 'settings-light' }
Start-Scenario 'repos-dark-nodetails' "$fixture --theme dark" 6500 {
    param($h)
    Invoke-Click $h $toggleX $toolbarY
    Save-Shot $h 'repos-dark-nodetails'
}
Start-Scenario 'repos-light-nodetails' "$fixture --theme light" 6500 {
    param($h)
    Invoke-Click $h $toggleX $toolbarY
    Save-Shot $h 'repos-light-nodetails'
}
Start-Scenario 'repos-dark-rail' "$fixture --theme dark" 6500 {
    param($h)
    Invoke-Click $h 24 26
    Save-Shot $h 'repos-dark-rail'
}
Start-Scenario 'repos-dark-page2' "$fixture --theme dark" 6500 {
    param($h)
    Invoke-Click $h 100 154
    Save-Shot $h 'repos-dark-page2'
}
Start-Scenario 'repos-dark-theme' "$fixture --theme dark" 6500 {
    param($h)
    # 第一次点击只负责激活窗口；主题从 system → dark → light，第二次才是可见切换。
    Invoke-Click $h 300 24
    Invoke-Click $h (1180 - 46 * 4 + 23) 16
    Invoke-Click $h (1180 - 46 * 4 + 23) 16
    Save-Shot $h 'repos-dark-theme'
}
Start-Scenario 'repos-dark-max' "$fixture --theme dark" 6500 {
    param($h)
    Invoke-Click $h 300 24
    Invoke-DoubleClick $h 850 24
    Save-Shot $h 'repos-dark-max'
}
Start-Scenario 'repos-dark-wide' "$fixture --theme dark" 6500 {
    param($h)
    Set-WindowSize $h 1600 900
    Save-Shot $h 'repos-dark-wide'
}
Start-Scenario 'repos-dark-narrow' "$fixture --theme dark" 6500 {
    param($h)
    Set-WindowSize $h 980 640
    Save-Shot $h 'repos-dark-narrow'
}
Start-Scenario 'repos-dark-header-menu' "$fixture --theme dark" 6500 {
    param($h)
    Invoke-Click $h $statusHeaderX $headerY -Right
    Save-Shot $h 'repos-dark-header-menu'
}
Start-Scenario 'repos-dark-row-menu' "$fixture --theme dark" 6500 {
    param($h)
    Invoke-Click $h $rowX $rowY -Right
    Save-Shot $h 'repos-dark-row-menu'
}
Start-Scenario 'repos-dark-dialog' "$fixture --theme dark" 6500 {
    param($h)
    Invoke-Click $h $syncX $toolbarY
    Save-Shot $h 'repos-dark-dialog'
}
Start-Scenario 'repos-dark-token-menu' "$fixture --theme dark" 6500 {
    param($h)
    Invoke-Click $h $navX $tokenFooterY
    Save-Shot $h 'repos-dark-token-menu'
}
Start-Scenario 'repos-dark-scrolled' "$fixture --theme dark" 6500 {
    param($h)
    Move-Mouse $h $rowX $rowY
    [MatrixNative]::mouse_event(0x0800, 0, 0, [uint32]::MaxValue - 5, [UIntPtr]::Zero)
    Start-Sleep -Milliseconds 900
    Save-Shot $h 'repos-dark-scrolled'
}
# —— 令牌页与设置页的交互态（功能验证；坐标按 GPUI 布局常量推算）
$tokenCardY = 48 + 56 + 203.1 + 29
$editX = 1091
$revealX = 1047
$deleteX = 1135
$addSaveX = 1038
$addSaveY = 48 + 56 + 109 + 16
Start-Scenario 'tokens-edit-dark' "$fixture --theme dark --page tokens" 3500 {
    param($h)
    Invoke-Click $h 300 24
    Invoke-Click $h $editX $tokenCardY
    Save-Shot $h 'tokens-edit-dark'
}
Start-Scenario 'tokens-edit-saved-dark' "$fixture --theme dark --page tokens" 3500 {
    param($h)
    Invoke-Click $h 300 24
    Invoke-Click $h $editX $tokenCardY
    Invoke-Click $h $addSaveX $addSaveY
    Save-Shot $h 'tokens-edit-saved-dark'
}
Start-Scenario 'tokens-reveal-dark' "$fixture --theme dark --page tokens" 3500 {
    param($h)
    Invoke-Click $h 300 24
    Invoke-Click $h $revealX $tokenCardY
    Save-Shot $h 'tokens-reveal-dark'
}
Start-Scenario 'tokens-delete-dialog-dark' "$fixture --theme dark --page tokens" 3500 {
    param($h)
    Invoke-Click $h 300 24
    Invoke-Click $h $deleteX $tokenCardY
    Save-Shot $h 'tokens-delete-dialog-dark'
}
Start-Scenario 'settings-scale125-dark' "$fixture --theme dark --page settings" 3500 {
    param($h)
    Invoke-Click $h 300 24
    Invoke-Click $h 1122 213.5
    Save-Shot $h 'settings-scale125-dark'
}
Start-Scenario 'tokens-scale110-dark' "$fixture --theme dark --page settings" 3500 {
    param($h)
    Invoke-Click $h 300 24
    Invoke-Click $h 1069 213.5
    Invoke-CtrlKey 0x32
    Save-Shot $h 'tokens-scale110-dark'
}
Start-Scenario 'tokens-delete-confirmed-dark' "$fixture --theme dark --page tokens" 3500 {
    param($h)
    Invoke-Click $h 300 24
    Invoke-Click $h $deleteX $tokenCardY
    Invoke-Click $h 765 419
    Save-Shot $h 'tokens-delete-confirmed-dark'
}
Start-Scenario 'repos-dark-tooltip' "$fixture --theme dark" 6500 {
    param($h)
    Invoke-Click $h 300 24
    Move-Mouse $h (1180 - 46 * 4 + 23) 16
    Start-Sleep -Milliseconds 1500
    Save-Shot $h 'repos-dark-tooltip'
}
Start-Scenario 'settings-scale110-dark' "$fixture --theme dark --page settings" 3500 {
    param($h)
    Invoke-Click $h 300 24
    Invoke-Click $h 1069 213.5
    Save-Shot $h 'settings-scale110-dark'
}
Start-Scenario 'settings-theme-light-dark' "$fixture --theme dark --page settings" 3500 {
    param($h)
    Invoke-Click $h 300 24
    Invoke-Click $h 1069 136.5
    Save-Shot $h 'settings-theme-light-dark'
}
Start-Scenario 'settings-concurrency2-dark' "$fixture --theme dark --page settings" 3500 {
    param($h)
    Invoke-Click $h 300 24
    Invoke-Click $h 1075 290.5
    Save-Shot $h 'settings-concurrency2-dark'
}
Start-Scenario 'no-token-dark' '--opaque-window --theme dark' 2500 { param($h) Save-Shot $h 'no-token-dark' }
Start-Scenario 'no-token-tokens-dark' '--opaque-window --theme dark --page tokens' 2500 { param($h) Save-Shot $h 'no-token-tokens-dark' }
Write-Output 'done'
