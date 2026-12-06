# 外部响应测量：用 PrintWindow(PW_RENDERFULLCONTENT) 读取应用「当前已呈现的帧」，
# 比较指定区域的像素签名。不依赖应用内部埋点，对 GPUI 与 Slint 一视同仁。
#
# 分辨率受限于一次 PrintWindow 的耗时（本机 2065×1330 的窗口约 31ms），
# 所以结果适合比较两端量级、检出「≥ 一个采样周期没有新帧」的卡顿，
# 不适合精确到单帧间隔；更细的帧间隔由各端内部统计补充。
#   -Scenario click  : 注入点击 → 探针区域（页面内容，而非按钮自身的按下态）发生变化的时间
#   -Scenario scroll : 脚本化滚轮滚动期间，表格区域没有新帧的采样点（卡顿）
# 该脚本只用于本地验证，不参与应用构建。
#
# 用法：
#   powershell -File scripts/measure-frames.ps1 -Exe <exe> -Scenario click  -OutFile <json>
#   powershell -File scripts/measure-frames.ps1 -Exe <exe> -Scenario scroll -OutFile <json>
# 运行期间会移动鼠标并点击，请勿同时操作。
param(
    [Parameter(Mandatory = $true)][string]$Exe,
    [Parameter(Mandatory = $true)][ValidateSet('click', 'scroll')][string]$Scenario,
    [Parameter(Mandatory = $true)][string]$OutFile,
    [string]$Arguments = '--fixture --opaque-window',
    [int]$Runs = 20,
    [int]$Notches = 120
)

Add-Type @'
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Threading;

public static class FrameProbe {
    public delegate bool EnumProc(IntPtr hwnd, IntPtr lparam);
    [StructLayout(LayoutKind.Sequential)] public struct RECT { public int Left, Top, Right, Bottom; }
    [StructLayout(LayoutKind.Sequential)] public struct POINT { public int X, Y; }
    [StructLayout(LayoutKind.Sequential)]
    public struct BITMAPINFO {
        public int size, width, height;
        public ushort planes, bitCount;
        public uint compression, sizeImage;
        public int xPels, yPels;
        public uint clrUsed, clrImportant, colors;
    }
    public class ClickStats { public int Runs; public double Min, Median, P95, Max; }
    public class ScrollStats {
        public int Samples, Changed, Stalls;
        public double SamplingHz, CaptureMs, FirstFrameMs, LongestFreezeMs, LastFrameMs;
    }

    [DllImport("user32.dll")] public static extern bool SetProcessDpiAwarenessContext(IntPtr ctx);
    [DllImport("user32.dll")] private static extern bool EnumWindows(EnumProc cb, IntPtr lparam);
    [DllImport("user32.dll")] private static extern uint GetWindowThreadProcessId(IntPtr hwnd, out uint pid);
    [DllImport("user32.dll")] private static extern bool IsWindowVisible(IntPtr hwnd);
    [DllImport("user32.dll")] private static extern bool GetWindowRect(IntPtr hwnd, out RECT rect);
    [DllImport("user32.dll")] private static extern bool GetClientRect(IntPtr hwnd, out RECT rect);
    [DllImport("user32.dll")] private static extern bool ClientToScreen(IntPtr hwnd, ref POINT point);
    [DllImport("user32.dll")] private static extern bool SetWindowPos(IntPtr hwnd, IntPtr after, int x, int y, int cx, int cy, uint flags);
    [DllImport("user32.dll")] private static extern bool SetForegroundWindow(IntPtr hwnd);
    [DllImport("user32.dll")] private static extern bool SetCursorPos(int x, int y);
    [DllImport("user32.dll")] private static extern void mouse_event(uint flags, int dx, int dy, int data, UIntPtr extra);
    [DllImport("user32.dll")] public static extern uint GetDpiForWindow(IntPtr hwnd);
    [DllImport("kernel32.dll")] private static extern bool QueryPerformanceCounter(out long value);
    [DllImport("kernel32.dll")] private static extern bool QueryPerformanceFrequency(out long value);
    [DllImport("user32.dll")] private static extern IntPtr GetDC(IntPtr hwnd);
    [DllImport("user32.dll")] private static extern bool PrintWindow(IntPtr hwnd, IntPtr hdc, uint flags);
    [DllImport("gdi32.dll")] private static extern IntPtr CreateCompatibleDC(IntPtr hdc);
    [DllImport("gdi32.dll")] private static extern IntPtr CreateDIBSection(IntPtr hdc, ref BITMAPINFO bmi, uint usage, out IntPtr bits, IntPtr section, uint offset);
    [DllImport("gdi32.dll")] private static extern IntPtr SelectObject(IntPtr hdc, IntPtr obj);
    [DllImport("gdi32.dll")] private static extern bool GdiFlush();

    private static long freq;
    static FrameProbe() {
        long value;
        QueryPerformanceFrequency(out value);
        freq = value != 0 ? value : 1;
    }

    public static double Now() {
        long value;
        QueryPerformanceCounter(out value);
        return value * 1000.0 / freq;
    }

    public static double[] Sorted(double[] values) { double[] copy = (double[])values.Clone(); Array.Sort(copy); return copy; }

    // 最近秩百分位；p 取 0.5 / 0.95 / 0.99。
    public static double Percentile(double[] sorted, double p) {
        if (sorted.Length == 0) return 0;
        int rank = Math.Max(0, (int)Math.Ceiling(p * sorted.Length) - 1);
        return sorted[rank];
    }

    public static IntPtr FindMainWindow(uint pid, int timeoutMs) {
        Stopwatch watch = Stopwatch.StartNew();
        while (watch.ElapsedMilliseconds < timeoutMs) {
            IntPtr best = IntPtr.Zero;
            long bestArea = 0;
            EnumWindows(delegate(IntPtr h, IntPtr l) {
                uint owner;
                GetWindowThreadProcessId(h, out owner);
                if (owner == pid && IsWindowVisible(h)) {
                    RECT r;
                    GetWindowRect(h, out r);
                    long area = Math.Max(0, r.Right - r.Left) * Math.Max(0, r.Bottom - r.Top);
                    if (area > bestArea) { bestArea = area; best = h; }
                }
                return true;
            }, IntPtr.Zero);
            if (best != IntPtr.Zero && bestArea > 10000) return best;
            Thread.Sleep(10);
        }
        return IntPtr.Zero;
    }

    // 把窗口置顶并放到固定位置，让「客户区」等于「逻辑尺寸 × 缩放」的物理尺寸。
    // 无边框窗口可能带不可见的非客户区边框，所以要先量出差值再设窗口尺寸。
    public static void PlaceWindow(IntPtr hwnd, int x, int y, int logicalW, int logicalH) {
        RECT wr;
        GetWindowRect(hwnd, out wr);
        RECT cr;
        GetClientRect(hwnd, out cr);
        double scale = GetDpiForWindow(hwnd) / 96.0;
        int extraW = (wr.Right - wr.Left) - cr.Right;
        int extraH = (wr.Bottom - wr.Top) - cr.Bottom;
        // HWND_TOPMOST = -1，SWP_SHOWWINDOW = 0x40
        SetWindowPos(hwnd, (IntPtr)(-1), x, y, (int)Math.Round(logicalW * scale) + extraW, (int)Math.Round(logicalH * scale) + extraH, 0x0040);
        SetForegroundWindow(hwnd);
        Thread.Sleep(700);
    }

    public static ClickStats StatsOf(double[] values) {
        List<double> ok = new List<double>();
        foreach (double v in values) if (v >= 0) ok.Add(v);
        double[] sorted = ok.ToArray();
        Array.Sort(sorted);
        ClickStats s = new ClickStats();
        s.Runs = sorted.Length;
        if (sorted.Length == 0) return s;
        s.Min = sorted[0];
        s.Median = Percentile(sorted, 0.5);
        s.P95 = Percentile(sorted, 0.95);
        s.Max = sorted[sorted.Length - 1];
        return s;
    }

    public class Grabber {
        private IntPtr hwnd, mem, bits;
        private int width, height, stride;
        // 客户区左上角在窗口矩形内的偏移（无边框窗口的不可见边框）与窗口矩形原点。
        private int clientX, clientY, windowX, windowY;
        private double scale;

        public Grabber(IntPtr window) {
            hwnd = window;
            RECT wr;
            GetWindowRect(hwnd, out wr);
            RECT cr;
            GetClientRect(hwnd, out cr);
            POINT origin = new POINT();
            ClientToScreen(hwnd, ref origin);
            windowX = wr.Left;
            windowY = wr.Top;
            clientX = origin.X - wr.Left;
            clientY = origin.Y - wr.Top;
            scale = GetDpiForWindow(hwnd) / 96.0;
            width = wr.Right - wr.Left;
            height = wr.Bottom - wr.Top;
            stride = width * 4;
            IntPtr screen = GetDC(IntPtr.Zero);
            mem = CreateCompatibleDC(screen);
            BITMAPINFO bmi = new BITMAPINFO();
            bmi.size = 40;
            bmi.width = width;
            bmi.height = height;
            bmi.planes = 1;
            bmi.bitCount = 32;
            IntPtr bitmap = CreateDIBSection(screen, ref bmi, 0, out bits, IntPtr.Zero, 0);
            SelectObject(mem, bitmap);
        }

        // 客户区逻辑矩形 → 窗口位图内的物理矩形。
        private RECT ToBitmap(double x, double y, double w, double h) {
            RECT r = new RECT();
            r.Left = clientX + (int)Math.Round(x * scale);
            r.Top = clientY + (int)Math.Round(y * scale);
            r.Right = clientX + (int)Math.Round((x + w) * scale);
            r.Bottom = clientY + (int)Math.Round((y + h) * scale);
            return r;
        }

        // 取一帧（应用当前已呈现的画面），按 step 隔点采样算出区域签名。
        // GDI 调用是批处理的，读像素前必须 GdiFlush，否则读到上一帧。
        public long Frame(RECT r, int step, out double seenAt, out double costMs) {
            double start = Now();
            PrintWindow(hwnd, mem, 2);
            GdiFlush();
            costMs = Now() - start;
            seenAt = start + costMs / 2;
            long sig = 1;
            for (int row = r.Top; row < r.Bottom; row += step)
                for (int col = r.Left; col < r.Right; col += step)
                    sig = unchecked(sig * 31 + Marshal.ReadInt32(bits, (height - 1 - row) * stride + col * 4));
            return sig;
        }

        // 轮询直到签名变化；返回变化被观察到的时刻（ms），超时返回 -1。
        public double WaitChange(RECT r, int step, ref long last, uint timeoutMs) {
            double limit = Now() + timeoutMs;
            do {
                double seenAt, cost;
                long sig = Frame(r, step, out seenAt, out cost);
                if (sig != last) {
                    last = sig;
                    return seenAt;
                }
            } while (Now() < limit);
            return -1;
        }

        // 依次点击 targets（客户区逻辑坐标），等待探针区域（中心 px/py，16×16）像素变化的
        // 第一帧；返回每次「注入点击 → 观察到变化」的毫秒数，-1 表示超时。
        public double[] Clicks(double[] xs, double[] ys, double[] pxs, double[] pys, int runs) {
            double[] result = new double[runs];
            for (int i = 0; i < runs; i++) {
                int k = i % xs.Length;
                RECT hit = ToBitmap(xs[k] - 0.5, ys[k] - 0.5, 1, 1);
                RECT probe = ToBitmap(pxs[k] - 8, pys[k] - 8, 16, 16);
                SetCursorPos(windowX + (hit.Left + hit.Right) / 2, windowY + (hit.Top + hit.Bottom) / 2);
                Thread.Sleep(250); // 等悬停反馈稳定
                double seenAt, cost;
                long last = Frame(probe, 2, out seenAt, out cost);
                double t0 = Now();
                mouse_event(0x0002, 0, 0, 0, UIntPtr.Zero);
                mouse_event(0x0004, 0, 0, 0, UIntPtr.Zero);
                double seen = WaitChange(probe, 2, ref last, 2000);
                result[i] = seen < 0 ? -1 : seen - t0;
                Thread.Sleep(400); // 等页面切换/主题切换后的动画结束
            }
            return result;
        }

        // 在客户区 (x, y) 处按 intervalMs 的间隔滚动 notches 格，每取一帧检查 (bx,by,bw,bh)
        // 区域的签名。活动窗口 = 第一格滚轮 → 最后一格滚轮后 settleMs；其中没有新帧的
        // 采样点记为卡顿。之后继续采样直到画面停止变化，记录滑行结束时间。
        public ScrollStats Scroll(double x, double y, double bx, double by, double bw, double bh, int notches, int intervalMs, int settleMs) {
            RECT block = ToBitmap(bx, by, bw, bh);
            RECT at = ToBitmap(x, y, 0, 0);
            SetCursorPos(windowX + at.Left, windowY + at.Top);
            Thread.Sleep(250);
            ScrollStats s = new ScrollStats();
            s.FirstFrameMs = -1;
            s.LastFrameMs = -1;
            double seenAt, cost;
            long last = Frame(block, 6, out seenAt, out cost);
            s.CaptureMs = cost;
            double loopStart = Now();
            double start = -1;
            double lastWheel = loopStart - intervalMs;
            int sent = 0;
            double freezeStart = -1;
            while (true) {
                double now = Now();
                // 采样一次约 31ms，比 intervalMs 长，这里把落下的格数补发，保持滚动速度。
                while (sent < notches && now - lastWheel >= intervalMs) {
                    mouse_event(0x0800, 0, 0, -120, UIntPtr.Zero);
                    if (sent == 0) start = now;
                    lastWheel += intervalMs;
                    sent++;
                }
                bool active = sent > 0 && now <= lastWheel + settleMs;
                bool done = sent >= notches && now > lastWheel + settleMs;
                if (done && now > lastWheel + settleMs + 2000) break;
                long sig = Frame(block, 6, out seenAt, out cost);
                bool changed = sig != last;
                if (changed) {
                    last = sig;
                    if (s.FirstFrameMs < 0 && start >= 0) s.FirstFrameMs = seenAt - start;
                    s.LastFrameMs = start >= 0 ? seenAt - start : s.LastFrameMs;
                    freezeStart = -1;
                }
                else if (freezeStart < 0) freezeStart = seenAt;
                if (active) {
                    s.Samples++;
                    if (changed) s.Changed++;
                    else {
                        s.Stalls++;
                        double freeze = now - freezeStart;
                        if (freeze > s.LongestFreezeMs) s.LongestFreezeMs = freeze;
                    }
                }
                // 滚轮发完且画面已连续两帧不变，则滑行结束。
                if (sent >= notches && now > lastWheel + settleMs && freezeStart > 0 && now - freezeStart > 60) break;
            }
            s.SamplingHz = 1000.0 / Math.Max(1, s.CaptureMs);
            return s;
        }
    }
}
'@
# DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2 = -4；否则高 DPI 下坐标被虚拟化。
[void][FrameProbe]::SetProcessDpiAwarenessContext([IntPtr](-4))

$exePath = [System.IO.Path]::GetFullPath($Exe)
$OutFile = [System.IO.Path]::GetFullPath($OutFile)
# 数据目录隔离在输出文件旁，避免读写真实设置与 Token。
$dataRoot = Join-Path ([System.IO.Path]::GetDirectoryName($OutFile)) "appdata-frames-$Scenario"
# 每次运行都从全新的数据目录开始：应用会立刻持久化页面、主题、导航折叠等状态，
# 复用目录会让下一次运行从上一次的终态开始，点击序列就不再成立。
if (Test-Path $dataRoot) { Remove-Item -Recurse -Force $dataRoot }
$env:APPDATA = Join-Path $dataRoot 'appdata'
$env:LOCALAPPDATA = Join-Path $dataRoot 'localappdata'
New-Item -ItemType Directory -Force -Path $env:APPDATA, $env:LOCALAPPDATA | Out-Null

$process = Start-Process -FilePath $exePath -ArgumentList ($Arguments -split ' ') -PassThru
try {
    $hwnd = [FrameProbe]::FindMainWindow([uint32]$process.Id, 20000)
    if ($hwnd -eq [IntPtr]::Zero) { throw "main window not found for $exePath" }
    # 客户区固定为 1180×760 逻辑像素，与截图矩阵同一尺寸。
    [FrameProbe]::PlaceWindow($hwnd, 40, 40, 1180, 760)
    Start-Sleep -Milliseconds 1500 # 等 fixture 载入与首帧稳定
    $grabber = New-Object FrameProbe+Grabber($hwnd)

    $result = [ordered]@{
        app      = [System.IO.Path]::GetFileNameWithoutExtension($exePath)
        scenario = $Scenario
        scale    = [FrameProbe]::GetDpiForWindow($hwnd) / 96.0
    }

    if ($Scenario -eq 'click') {
        # 三个目标轮流点击：主题切换不换页；导航两项必须交替点才会在
        # 仓库 ↔ 令牌之间切换页面。结果再按序号拆回各自的序列。
        $names = @('theme', 'nav-tokens', 'nav-repos')
        # 标题栏主题切换按钮是右上角四个 46px 按钮中最左边的一个；
        # 导航第 1、2 项（36px 行高 + 4px 间距，顶部内边距 8）。
        # 探针放在指标带的大数字上：令牌页同处是空白卡片底，仓库页是字形笔画，
        # 主题切换时卡片底色也会变，所以三种点击都能检出。
        $xs = @((1180 - 46 * 4 + 23), 104, 104)
        $ys = @(16, 154, 114)
        $values = $grabber.Clicks([double[]]$xs, [double[]]$ys, [double[]]@(452, 452, 452), [double[]]@(140, 140, 140), 3 * $Runs)
        $clicks = [ordered]@{}
        for ($k = 0; $k -lt $names.Count; $k++) {
            $series = for ($i = $k; $i -lt $values.Length; $i += $names.Count) { $values[$i] }
            $clicks[$names[$k]] = [FrameProbe]::StatsOf([double[]]$series)
        }
        $result['clicks'] = $clicks
        $result['raw'] = $values
    }
    else {
        # 指针停在表格行上，检查名称列的文字区域；每 16ms 一格、共 $Notches 格。
        $result['scroll'] = $grabber.Scroll(432, 355, 236, 330, 100, 100, $Notches, 16, 120)
    }

    $result | ConvertTo-Json -Depth 4 | Set-Content -Path $OutFile -Encoding UTF8
    $result | ConvertTo-Json -Depth 4 | Write-Output
}
finally {
    Stop-Process -Id $process.Id -Force -ErrorAction SilentlyContinue
}
