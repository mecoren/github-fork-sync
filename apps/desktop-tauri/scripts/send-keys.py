"""向应用窗口发送组合键，用于键盘快捷键冒烟。

用法: python -I scripts/send-keys.py <process> <combo>
combo 支持: ctrl+b / ctrl+f / ctrl+1 / ctrl+2 / ctrl+3 / esc
"""

import ctypes
import subprocess
import sys
import time
from ctypes import wintypes

KEYEVENTF_KEYUP = 0x0002


def main() -> None:
    process, combo = sys.argv[1], sys.argv[2].lower()
    user32 = ctypes.windll.user32
    output = subprocess.check_output(
        ["tasklist", "/FI", f"IMAGENAME eq {process}.exe", "/FO", "CSV", "/NH"], text=True
    )
    pids = {int(line.split(",")[1].strip('"')) for line in output.splitlines() if line.startswith('"')}
    if not pids:
        raise SystemExit(f"process {process} not running")
    pid = next(iter(pids))

    class RECT(ctypes.Structure):
        _fields_ = [("left", wintypes.LONG), ("top", wintypes.LONG), ("right", wintypes.LONG), ("bottom", wintypes.LONG)]

    best = [ctypes.c_void_p(0), 0]
    EnumProc = ctypes.WINFUNCTYPE(ctypes.c_bool, wintypes.HWND, wintypes.LPARAM)

    def visit(hwnd, _):
        window_pid = wintypes.DWORD()
        user32.GetWindowThreadProcessId(hwnd, ctypes.byref(window_pid))
        if window_pid.value == pid and user32.IsWindowVisible(hwnd):
            rect = RECT()
            user32.GetWindowRect(hwnd, ctypes.byref(rect))
            area = (rect.right - rect.left) * (rect.bottom - rect.top)
            if area > best[1]:
                best[0] = hwnd
                best[1] = area
        return True

    user32.EnumWindows(EnumProc(visit), 0)
    hwnd = best[0]
    if not hwnd:
        raise SystemExit("no window")
    user32.SetForegroundWindow(hwnd)
    user32.SetFocus(hwnd)
    time.sleep(0.2)

    keys = {
        "ctrl+b": [0x11, 0x42],
        "ctrl+f": [0x11, 0x46],
        "ctrl+1": [0x11, 0x31],
        "ctrl+2": [0x11, 0x32],
        "ctrl+3": [0x11, 0x33],
        "esc": [0x1B],
    }[combo]
    for key in keys:
        user32.keybd_event(key, 0, 0, 0)
        time.sleep(0.03)
    for key in reversed(keys):
        user32.keybd_event(key, 0, KEYEVENTF_KEYUP, 0)
        time.sleep(0.03)
    print(f"sent {combo} to {process}")


if __name__ == "__main__":
    main()
