# 测试辅助：找到 Dioxus 主窗口、置顶、按窗口内物理像素坐标点击、发送键盘。
# 该脚本只用于本地验证，不参与应用构建。
param(
    [string]$ProcessName = 'github-fork-sync-dioxus',
    [string]$Action = 'find',
    [int]$X = 0,
    [int]$Y = 0,
    [int]$X2 = 0,
    [int]$Y2 = 0
)

Add-Type @'
using System;
using System.Text;
using System.Runtime.InteropServices;
public static class UiDriveNative {
    public delegate bool EnumProc(IntPtr hwnd, IntPtr lparam);
    [DllImport("user32.dll")] public static extern bool SetProcessDpiAwarenessContext(IntPtr ctx);
    [DllImport("user32.dll")] public static extern bool EnumWindows(EnumProc cb, IntPtr lparam);
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr hwnd, out uint pid);
    [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr hwnd);
    [StructLayout(LayoutKind.Sequential)] public struct RECT { public int Left, Top, Right, Bottom; }
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr hwnd, out RECT rect);
    [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr hwnd, IntPtr after, int x, int y, int cx, int cy, uint flags);
    [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
    [DllImport("user32.dll")] public static extern void mouse_event(uint flags, uint dx, uint dy, int data, UIntPtr extra);
    [DllImport("user32.dll")] public static extern uint GetDpiForWindow(IntPtr hwnd);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hwnd);
}
'@
[void][UiDriveNative]::SetProcessDpiAwarenessContext([IntPtr](-4))

function Get-MainHwnd {
    param([string]$Name)
    $process = Get-Process -Name $Name -ErrorAction Stop | Select-Object -First 1
    $targetPid = [uint32]$process.Id
    for ($attempt = 0; $attempt -lt 50; $attempt++) {
        $script:found = New-Object System.Collections.Generic.List[object]
        $cb = [UiDriveNative+EnumProc]{
            param($h, $l)
            $owner = [uint32]0
            [void][UiDriveNative]::GetWindowThreadProcessId($h, [ref]$owner)
            if ($owner -eq $targetPid -and [UiDriveNative]::IsWindowVisible($h)) {
                $r = New-Object UiDriveNative+RECT
                [void][UiDriveNative]::GetWindowRect($h, [ref]$r)
                $area = [Math]::Max(0, $r.Right - $r.Left) * [Math]::Max(0, $r.Bottom - $r.Top)
                $script:found.Add([pscustomobject]@{ Hwnd = $h; Area = $area; Left = $r.Left; Top = $r.Top })
            }
            return $true
        }
        [void][UiDriveNative]::EnumWindows($cb, [IntPtr]::Zero)
        $best = $script:found | Sort-Object Area -Descending | Select-Object -First 1
        if ($best -and $best.Area -gt 10000) {
            Write-Host "main window: hwnd=$($best.Hwnd) area=$($best.Area) origin=$($best.Left),$($best.Top)"
            return $best.Hwnd
        }
        Start-Sleep -Milliseconds 200
    }
    return [IntPtr]::Zero
}

function Set-TopMost {
    param([IntPtr]$Hwnd, [bool]$On = $true)
    $after = if ($On) { [IntPtr](-1) } else { [IntPtr](-2) }
    $flags = 0x0001 -bor 0x0002
    [void][UiDriveNative]::SetWindowPos($Hwnd, $after, 0, 0, 0, 0, $flags)
}

function Invoke-MouseAt {
    param([IntPtr]$Hwnd, [int]$X, [int]$Y, [bool]$Right = $false)
    $rect = New-Object UiDriveNative+RECT
    [void][UiDriveNative]::GetWindowRect($Hwnd, [ref]$rect)
    $screenX = $rect.Left + $X
    $screenY = $rect.Top + $Y
    Set-TopMost -Hwnd $Hwnd -On $true
    Start-Sleep -Milliseconds 200
    [void][UiDriveNative]::SetCursorPos($screenX, $screenY)
    Start-Sleep -Milliseconds 120
    if ($Right) {
        [UiDriveNative]::mouse_event(0x0008, 0, 0, 0, [UIntPtr]::Zero)
        [UiDriveNative]::mouse_event(0x0010, 0, 0, 0, [UIntPtr]::Zero)
    } else {
        [UiDriveNative]::mouse_event(0x0002, 0, 0, 0, [UIntPtr]::Zero)
        [UiDriveNative]::mouse_event(0x0004, 0, 0, 0, [UIntPtr]::Zero)
    }
    Start-Sleep -Milliseconds 500
    Set-TopMost -Hwnd $Hwnd -On $false
    Write-Output "clicked window $X,$Y (screen physical $screenX,$screenY, right=$Right)"
}

function Click-WindowPhysical {
    param([IntPtr]$Hwnd, [int]$X, [int]$Y)
    Invoke-MouseAt -Hwnd $Hwnd -X $X -Y $Y -Right $false
}

function DoubleClick-WindowPhysical {
    param([IntPtr]$Hwnd, [int]$X, [int]$Y)
    $rect = New-Object UiDriveNative+RECT
    [void][UiDriveNative]::GetWindowRect($Hwnd, [ref]$rect)
    Set-TopMost -Hwnd $Hwnd -On $true
    Start-Sleep -Milliseconds 200
    [void][UiDriveNative]::SetCursorPos($rect.Left + $X, $rect.Top + $Y)
    Start-Sleep -Milliseconds 120
    for ($i = 0; $i -lt 2; $i++) {
        [UiDriveNative]::mouse_event(0x0002, 0, 0, 0, [UIntPtr]::Zero)
        [UiDriveNative]::mouse_event(0x0004, 0, 0, 0, [UIntPtr]::Zero)
        Start-Sleep -Milliseconds 60
    }
    Start-Sleep -Milliseconds 500
    Set-TopMost -Hwnd $Hwnd -On $false
    Write-Output "double-clicked window $X,$Y"
}

function Send-Keys {
    param([IntPtr]$Hwnd, [string]$Keys)
    Add-Type -AssemblyName System.Windows.Forms
    [void][UiDriveNative]::SetForegroundWindow($Hwnd)
    Start-Sleep -Milliseconds 300
    [System.Windows.Forms.SendKeys]::SendWait($Keys)
    Start-Sleep -Milliseconds 500
    Write-Output "sent keys: $Keys"
}

function Drag-WindowPhysical {
    param([IntPtr]$Hwnd, [int]$X1, [int]$Y1, [int]$X2, [int]$Y2)
    $rect = New-Object UiDriveNative+RECT
    [void][UiDriveNative]::GetWindowRect($Hwnd, [ref]$rect)
    Set-TopMost -Hwnd $Hwnd -On $true
    Start-Sleep -Milliseconds 200
    [void][UiDriveNative]::SetCursorPos($rect.Left + $X1, $rect.Top + $Y1)
    Start-Sleep -Milliseconds 120
    [UiDriveNative]::mouse_event(0x0002, 0, 0, 0, [UIntPtr]::Zero)
    for ($step = 1; $step -le 12; $step++) {
        $x = [int]($X1 + ($X2 - $X1) * $step / 12.0)
        $y = [int]($Y1 + ($Y2 - $Y1) * $step / 12.0)
        [void][UiDriveNative]::SetCursorPos($rect.Left + $x, $rect.Top + $y)
        Start-Sleep -Milliseconds 30
    }
    [UiDriveNative]::mouse_event(0x0004, 0, 0, 0, [UIntPtr]::Zero)
    Start-Sleep -Milliseconds 500
    Set-TopMost -Hwnd $Hwnd -On $false
    Write-Output "dragged window $X1,$Y1 -> $X2,$Y2"
}

$hwnd = Get-MainHwnd -Name $ProcessName
if ($hwnd -eq [IntPtr]::Zero) { throw "main window not found" }
switch ($Action) {
    'find' { Write-Output "hwnd=$hwnd" }
    'tokens' { Click-WindowPhysical -Hwnd $hwnd -X 87 -Y 265 }
    'settings' { Click-WindowPhysical -Hwnd $hwnd -X 87 -Y 329 }
    'repos' { Click-WindowPhysical -Hwnd $hwnd -X 87 -Y 197 }
    'sync' { Click-WindowPhysical -Hwnd $hwnd -X 1328 -Y 387 }
    'check' { Click-WindowPhysical -Hwnd $hwnd -X 1233 -Y 387 }
    'check-wide' { Click-WindowPhysical -Hwnd $hwnd -X 1853 -Y 382 }
    'sync-wide' { Click-WindowPhysical -Hwnd $hwnd -X 1924 -Y 382 }
    'details-wide' { Click-WindowPhysical -Hwnd $hwnd -X 1994 -Y 382 }
    'details' { Click-WindowPhysical -Hwnd $hwnd -X 1390 -Y 387 }
    'menu-header' { Invoke-MouseAt -Hwnd $hwnd -X 988 -Y 431 -Right $true }
    'menu-row' { Invoke-MouseAt -Hwnd $hwnd -X 1008 -Y 718 -Right $true }
    'token-footer' { Click-WindowPhysical -Hwnd $hwnd -X 87 -Y 1288 }
    'theme' { Click-WindowPhysical -Hwnd $hwnd -X 1788 -Y 28 }
    'dialog-cancel' { Click-WindowPhysical -Hwnd $hwnd -X 1178 -Y 778 }
    'dialog-confirm' { Click-WindowPhysical -Hwnd $hwnd -X 1295 -Y 778 }
    'resize-name' { Drag-WindowPhysical -Hwnd $hwnd -X1 890 -Y1 431 -X2 1000 -Y2 431 }
    'drag-description' { Drag-WindowPhysical -Hwnd $hwnd -X1 1526 -Y1 470 -X2 1000 -Y2 470 }
    'splitter' { Drag-WindowPhysical -Hwnd $hwnd -X1 1435 -Y1 800 -X2 1330 -Y2 800 }
    'row-checkbox' { Click-WindowPhysical -Hwnd $hwnd -X 374 -Y 540 }
    'dblclick-name-edge' { DoubleClick-WindowPhysical -Hwnd $hwnd -X 896 -Y 431 }
    'dblclick-at' { DoubleClick-WindowPhysical -Hwnd $hwnd -X $X -Y $Y }
    'focus-search' { Click-WindowPhysical -Hwnd $hwnd -X 1125 -Y 42 }
    'type-rust' { Send-Keys -Hwnd $hwnd -Keys 'rust' }
    'key-escape' { Send-Keys -Hwnd $hwnd -Keys '{ESC}' }
    'key-space' { Send-Keys -Hwnd $hwnd -Keys ' ' }
    'key-down' { Send-Keys -Hwnd $hwnd -Keys '{DOWN}' }
    'key-ctrl-f' { Send-Keys -Hwnd $hwnd -Keys '^f' }
    'key-ctrl-a' { Send-Keys -Hwnd $hwnd -Keys '^a' }
    'key-ctrl-1' { Send-Keys -Hwnd $hwnd -Keys '^1' }
    'key-ctrl-2' { Send-Keys -Hwnd $hwnd -Keys '^2' }
    'key-ctrl-3' { Send-Keys -Hwnd $hwnd -Keys '^3' }
    'key-alt-f4' { Send-Keys -Hwnd $hwnd -Keys '%{F4}' }
    'hover' {
        $rect = New-Object UiDriveNative+RECT
        [void][UiDriveNative]::GetWindowRect($hwnd, [ref]$rect)
        Set-TopMost -Hwnd $hwnd -On $true
        [void][UiDriveNative]::SetCursorPos($rect.Left + $X, $rect.Top + $Y)
        Start-Sleep -Milliseconds 700
        Write-Output "hovered window $X,$Y (topmost kept)"
    }
    'click-at' { Click-WindowPhysical -Hwnd $hwnd -X $X -Y $Y }
    'click-fast' {
        $rect = New-Object UiDriveNative+RECT
        [void][UiDriveNative]::GetWindowRect($hwnd, [ref]$rect)
        Set-TopMost -Hwnd $hwnd -On $true
        [void][UiDriveNative]::SetCursorPos($rect.Left + $X, $rect.Top + $Y)
        Start-Sleep -Milliseconds 100
        [UiDriveNative]::mouse_event(0x0002, 0, 0, 0, [UIntPtr]::Zero)
        [UiDriveNative]::mouse_event(0x0004, 0, 0, 0, [UIntPtr]::Zero)
        Start-Sleep -Milliseconds 80
        Write-Output "clicked fast $X,$Y"
    }
    'drag-at' { Drag-WindowPhysical -Hwnd $hwnd -X1 $X -Y1 $Y -X2 $X2 -Y2 $Y2 }
    'wheel-down' {
        $rect = New-Object UiDriveNative+RECT
        [void][UiDriveNative]::GetWindowRect($hwnd, [ref]$rect)
        Set-TopMost -Hwnd $hwnd -On $true
        [void][UiDriveNative]::SetCursorPos($rect.Left + $X, $rect.Top + $Y)
        Start-Sleep -Milliseconds 100
        $ticks = if ($X2 -gt 0) { $X2 } else { 30 }
        for ($i = 0; $i -lt $ticks; $i++) {
            [UiDriveNative]::mouse_event(0x0800, 0, 0, -120, [UIntPtr]::Zero)
            Start-Sleep -Milliseconds 16
        }
        Start-Sleep -Milliseconds 400
        Write-Output "wheeled down $ticks ticks at $X,$Y"
    }
    default { Write-Output "unknown action: $Action" }
}

