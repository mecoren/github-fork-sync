package ai.githubforksync.compose.platform

import com.sun.jna.Library
import com.sun.jna.Native
import com.sun.jna.Pointer
import com.sun.jna.Structure
import com.sun.jna.platform.win32.Advapi32Util
import com.sun.jna.platform.win32.User32
import com.sun.jna.platform.win32.WinDef.HWND
import com.sun.jna.platform.win32.WinReg
import com.sun.jna.ptr.IntByReference

private const val DWMWA_USE_IMMERSIVE_DARK_MODE = 20
private const val DWMWA_WINDOW_CORNER_PREFERENCE = 33
private const val DWMWA_SYSTEMBACKDROP_TYPE = 38
private const val DWMWCP_ROUND = 2
private const val DWMSBT_NONE = 1
private const val DWMSBT_MAINWINDOW = 2

private interface DwmApi : Library {
    fun DwmSetWindowAttribute(hwnd: HWND, attribute: Int, value: Pointer, size: Int): Int
    fun DwmExtendFrameIntoClientArea(hwnd: HWND, margins: Margins): Int

    companion object {
        val INSTANCE: DwmApi = Native.load("dwmapi", DwmApi::class.java)
    }
}

@Structure.FieldOrder("left", "right", "top", "bottom")
class Margins : Structure() {
    @JvmField var left: Int = -1
    @JvmField var right: Int = -1
    @JvmField var top: Int = -1
    @JvmField var bottom: Int = -1
}

private fun windowsBuild(): Int = runCatching {
    Advapi32Util.registryGetStringValue(
        WinReg.HKEY_LOCAL_MACHINE,
        "SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion",
        "CurrentBuildNumber",
    ).toIntOrNull() ?: 0
}.getOrDefault(0)

actual fun applyDesktopWindowTheme(dark: Boolean, opaque: Boolean) {
    val hwnd = User32.INSTANCE.FindWindow(null, "GitHub Fork 同步") ?: return
    val value = IntByReference(if (dark) 1 else 0)
    DwmApi.INSTANCE.DwmSetWindowAttribute(
        hwnd,
        DWMWA_USE_IMMERSIVE_DARK_MODE,
        value.pointer,
        Int.SIZE_BYTES,
    )
    val round = IntByReference(DWMWCP_ROUND)
    DwmApi.INSTANCE.DwmSetWindowAttribute(
        hwnd,
        DWMWA_WINDOW_CORNER_PREFERENCE,
        round.pointer,
        Int.SIZE_BYTES,
    )

    // Mica 只在 Windows 11 22H2 及以上可用；内容本身仍是不透明窗口底色。
    val mica = !opaque && windowsBuild() >= 22621
    if (mica) {
        DwmApi.INSTANCE.DwmExtendFrameIntoClientArea(hwnd, Margins())
    }
    val backdrop = IntByReference(if (mica) DWMSBT_MAINWINDOW else DWMSBT_NONE)
    DwmApi.INSTANCE.DwmSetWindowAttribute(
        hwnd,
        DWMWA_SYSTEMBACKDROP_TYPE,
        backdrop.pointer,
        Int.SIZE_BYTES,
    )
}
