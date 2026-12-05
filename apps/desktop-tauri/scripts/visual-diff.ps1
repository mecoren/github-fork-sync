param(
    [Parameter(Mandatory = $true)][string]$A,
    [Parameter(Mandatory = $true)][string]$B,
    [string]$Out = 'diff.png',
    [int]$Threshold = 10
)

# 逐像素对比两张截图（按较小尺寸对齐），阈值按通道最大差计算。
# 文本抗锯齿差异无法避免，报告只用于定位布局/配色/尺寸差异。
Add-Type -AssemblyName System.Drawing
Add-Type -ReferencedAssemblies System.Drawing @'
using System;
using System.Drawing;
using System.Drawing.Imaging;
using System.Runtime.InteropServices;
public static class ImgDiff {
    public static string Compare(string pathA, string pathB, string outPath, int threshold) {
        using (var a = new Bitmap(pathA))
        using (var b = new Bitmap(pathB)) {
            int w = Math.Min(a.Width, b.Width);
            int h = Math.Min(a.Height, b.Height);
            var rect = new Rectangle(0, 0, w, h);
            var da = a.LockBits(rect, ImageLockMode.ReadOnly, PixelFormat.Format32bppArgb);
            var db = b.LockBits(rect, ImageLockMode.ReadOnly, PixelFormat.Format32bppArgb);
            int stride = da.Stride;
            var bufA = new byte[stride * h];
            var bufB = new byte[db.Stride * h];
            Marshal.Copy(da.Scan0, bufA, 0, bufA.Length);
            Marshal.Copy(db.Scan0, bufB, 0, bufB.Length);
            a.UnlockBits(da);
            b.UnlockBits(db);

            var outBmp = new Bitmap(w, h, PixelFormat.Format32bppArgb);
            var dout = outBmp.LockBits(rect, ImageLockMode.WriteOnly, PixelFormat.Format32bppArgb);
            var bufOut = new byte[dout.Stride * h];
            long diff = 0;
            int minX = w, minY = h, maxX = -1, maxY = -1;
            for (int y = 0; y < h; y++) {
                int rowA = y * stride;
                int rowB = y * db.Stride;
                int rowOut = y * dout.Stride;
                for (int x = 0; x < w; x++) {
                    int ia = rowA + x * 4;
                    int ib = rowB + x * 4;
                    int dr = Math.Abs(bufA[ia + 2] - bufB[ib + 2]);
                    int dg = Math.Abs(bufA[ia + 1] - bufB[ib + 1]);
                    int dbb = Math.Abs(bufA[ia] - bufB[ib]);
                    int d = Math.Max(dr, Math.Max(dg, dbb));
                    int io = rowOut + x * 4;
                    if (d > threshold) {
                        diff++;
                        if (x < minX) minX = x;
                        if (y < minY) minY = y;
                        if (x > maxX) maxX = x;
                        if (y > maxY) maxY = y;
                        bufOut[io] = 0; bufOut[io + 1] = 0; bufOut[io + 2] = 255; bufOut[io + 3] = 255;
                    } else {
                        int gray = (bufA[ia] + bufA[ia + 1] + bufA[ia + 2]) / 3;
                        bufOut[io] = (byte)gray; bufOut[io + 1] = (byte)gray; bufOut[io + 2] = (byte)gray; bufOut[io + 3] = 255;
                    }
                }
            }
            Marshal.Copy(bufOut, 0, dout.Scan0, bufOut.Length);
            outBmp.UnlockBits(dout);
            outBmp.Save(outPath, ImageFormat.Png);
            outBmp.Dispose();
            double pct = 100.0 * diff / ((long)w * h);
            return string.Format("{0} px differ ({1:F3}%) of {2}x{3}; bbox {4},{5}-{6},{7}", diff, pct, w, h, minX, minY, maxX, maxY);
        }
    }
}
'@
$result = [ImgDiff]::Compare((Resolve-Path $A).Path, (Resolve-Path $B).Path, [System.IO.Path]::GetFullPath($Out), $Threshold)
Write-Output $result
