# 比较两张同尺寸窗口截图，输出差异百分比并保存热力图。
# 文字栅格化差异会计入，因此该数值用于回归趋势与人工并排检查的辅助。
# 使用纯 PowerShell + LockBits，兼容 Windows PowerShell 5.1 与 PowerShell 7。
param(
    [Parameter(Mandatory = $true)][string]$Reference,
    [Parameter(Mandatory = $true)][string]$Candidate,
    [Parameter(Mandatory = $true)][string]$OutFile
)

Add-Type -AssemblyName System.Drawing

$ref = [System.IO.Path]::GetFullPath($Reference)
$cand = [System.IO.Path]::GetFullPath($Candidate)
$out = [System.IO.Path]::GetFullPath($OutFile)

$a = [System.Drawing.Bitmap]::FromFile($ref)
$b = [System.Drawing.Bitmap]::FromFile($cand)
try {
    $w = [Math]::Min($a.Width, $b.Width)
    $h = [Math]::Min($a.Height, $b.Height)
    $diff = New-Object System.Drawing.Bitmap($w, $h)
    try {
        $rect = New-Object System.Drawing.Rectangle(0, 0, $w, $h)
        $da = $a.LockBits($rect, [System.Drawing.Imaging.ImageLockMode]::ReadOnly, [System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
        $db = $b.LockBits($rect, [System.Drawing.Imaging.ImageLockMode]::ReadOnly, [System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
        $dd = $diff.LockBits($rect, [System.Drawing.Imaging.ImageLockMode]::WriteOnly, [System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
        try {
            $rowBytes = $w * 4
            $ra = New-Object byte[] $rowBytes
            $rb = New-Object byte[] $rowBytes
            $rd = New-Object byte[] $rowBytes
            [long]$different = 0
            for ($y = 0; $y -lt $h; $y++) {
                [System.Runtime.InteropServices.Marshal]::Copy([IntPtr]($da.Scan0.ToInt64() + $y * $da.Stride), $ra, 0, $rowBytes)
                [System.Runtime.InteropServices.Marshal]::Copy([IntPtr]($db.Scan0.ToInt64() + $y * $db.Stride), $rb, 0, $rowBytes)
                for ($x = 0; $x -lt $w; $x++) {
                    $i = $x * 4
                    $d = [Math]::Abs($ra[$i] - $rb[$i]) + [Math]::Abs($ra[$i + 1] - $rb[$i + 1]) + [Math]::Abs($ra[$i + 2] - $rb[$i + 2])
                    if ($d -gt 24) { $different++ }
                    $v = [byte][Math]::Min(255, $d)
                    $rd[$i] = $v
                    $rd[$i + 1] = [byte]($v / 2)
                    $rd[$i + 2] = 0
                    $rd[$i + 3] = 255
                }
                [System.Runtime.InteropServices.Marshal]::Copy($rd, 0, [IntPtr]($dd.Scan0.ToInt64() + $y * $dd.Stride), $rowBytes)
            }
            $diff.Save($out, [System.Drawing.Imaging.ImageFormat]::Png)
            $total = [long]$w * [long]$h
            $percent = if ($total -eq 0) { 0 } else { [Math]::Round(100.0 * $different / $total, 3) }
            Write-Output "diff_percent=$percent different_pixels=$different total_pixels=$total"
        } finally {
            $a.UnlockBits($da)
            $b.UnlockBits($db)
            $diff.UnlockBits($dd)
        }
    } finally {
        $diff.Dispose()
    }
} finally {
    $a.Dispose()
    $b.Dispose()
}

