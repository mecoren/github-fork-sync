"""按截图坐标点击应用窗口，用于与 capture-window.ps1 配合做交互冒烟。

用法: python -I scripts/ui-click.py <process> <x> <y> [left|right|double]
x/y 是窗口截图（capture-window.ps1 的物理像素图）内的坐标。
"""

import ctypes
import sys
import time
from ctypes import wintypes

LEFTDOWN = 0x0002
LEFTUP = 0x0004
RIGHTDOWN = 0x0008
RIGHTUP = 0x0010
DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2 = -4


class RECT(ctypes.Structure):
    _fields_ = [("left", wintypes.LONG), ("top", wintypes.LONG), ("right", wintypes.LONG), ("bottom", wintypes.LONG)]


def main() -> None:
    process, x, y = sys.argv[1], int(sys.argv[2]), int(sys.argv[3])
    button = sys.argv[4] if len(sys.argv) > 4 else "left"
    user32 = ctypes.windll.user32
    user32.SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2)

    # 找到该进程最大的可见窗口（Tauri 还有一个 14x14 的辅助窗口）。
    import subprocess

    output = subprocess.check_output(["tasklist", "/FI", f"IMAGENAME eq {process}.exe", "/FO", "CSV", "/NH"], text=True)
    pids = {int(line.split(",")[1].strip('"')) for line in output.splitlines() if line.startswith('"')}
    target_pid = next(iter(pids)) if pids else None
    if target_pid is None:
        raise SystemExit(f"process {process} not running")

    best = [ctypes.c_void_p(0), 0]
    EnumProc = ctypes.WINFUNCTYPE(ctypes.c_bool, wintypes.HWND, wintypes.LPARAM)

    def visit(hwnd, _):
        pid = wintypes.DWORD()
        user32.GetWindowThreadProcessId(hwnd, ctypes.byref(pid))
        if pid.value == target_pid and user32.IsWindowVisible(hwnd):
            rect = RECT()
            user32.GetWindowRect(hwnd, ctypes.byref(rect))
            area = (rect.right - rect.left) * (rect.bottom - rect.top)
            if area > best[1]:
                best[0] = hwnd
                best[1] = area
        return True

    user32.EnumWindows(EnumProc(visit), 0)
    hwnd, area = best
    if not hwnd or area <= 0:
        raise SystemExit("no visible window")
    rect = RECT()
    user32.GetWindowRect(hwnd, ctypes.byref(rect))
    # Python 进程是 DPI-unaware，GetWindowRect 返回 96-DPI 虚拟坐标；
    # 截图是物理像素，因此把窗口原点放大到物理坐标后再加图片内偏移。
    dpi = user32.GetDpiForWindow(hwnd)
    scale = dpi / 96.0 if dpi else 1.0
    # Python 是 DPI-unaware：GetWindowRect 与 SetCursorPos 都用 96-DPI 虚拟坐标。
    # 截图是物理像素，因此图片内偏移要先除以缩放比再加窗口虚拟原点。
    screen_x = int(round(rect.left + x / scale))
    screen_y = int(round(rect.top + y / scale))
    point_hwnd = user32.WindowFromPoint(wintypes.POINT(screen_x, screen_y))
    point_pid = wintypes.DWORD()
    user32.GetWindowThreadProcessId(point_hwnd, ctypes.byref(point_pid))
    root_hwnd = user32.GetAncestor(point_hwnd, 2)  # GA_ROOT
    print(
        f"target hwnd={hwnd} rect_origin={rect.left},{rect.top} scale={scale} "
        f"point_window={point_hwnd} pid={point_pid.value} root={root_hwnd}"
    )
    # 临时置顶，避免控制台/其它窗口挡住点击位置。
    HWND_TOPMOST = -1
    SWP_NOMOVE = 0x0002
    SWP_NOSIZE = 0x0001
    user32.SetWindowPos(hwnd, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE)
    user32.SetForegroundWindow(hwnd)
    user32.SetCursorPos(screen_x, screen_y)
    time.sleep(0.2)
    if button == "left":
        user32.mouse_event(LEFTDOWN, 0, 0, 0, 0)
        user32.mouse_event(LEFTUP, 0, 0, 0, 0)
    elif button == "right":
        user32.mouse_event(RIGHTDOWN, 0, 0, 0, 0)
        user32.mouse_event(RIGHTUP, 0, 0, 0, 0)
    elif button == "double":
        for _ in range(2):
            user32.mouse_event(LEFTDOWN, 0, 0, 0, 0)
            user32.mouse_event(LEFTUP, 0, 0, 0, 0)
            time.sleep(0.08)
    print(
        f"clicked {button} at image({x},{y}) -> screen({screen_x},{screen_y}); "
        f"window rect {rect.left},{rect.top} {rect.right-rect.left}x{rect.bottom-rect.top}"
    )


if __name__ == "__main__":
    main()
