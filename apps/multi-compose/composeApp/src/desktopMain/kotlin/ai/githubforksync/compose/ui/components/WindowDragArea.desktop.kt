package ai.githubforksync.compose.ui.components

import androidx.compose.foundation.layout.Box
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.input.pointer.PointerEventPass
import androidx.compose.ui.input.pointer.PointerEventType
import androidx.compose.ui.input.pointer.isPrimaryPressed
import androidx.compose.ui.input.pointer.pointerInput
import com.sun.jna.Native
import com.sun.jna.platform.win32.User32
import com.sun.jna.platform.win32.WinDef
import com.sun.jna.platform.win32.WinUser
import com.sun.jna.win32.W32APIOptions

private interface User32Ext : User32 {
    fun ReleaseCapture(): Boolean

    companion object {
        val INSTANCE: User32Ext = Native.load("user32", User32Ext::class.java, W32APIOptions.DEFAULT_OPTIONS)
    }
}

private const val WM_NCLBUTTONDOWN = 0x00A1
private const val HTCAPTION = 2

/**
 * Compose Multiplatform 1.13 不再提供 WindowDraggableArea，这里用 Win32 的
 * HTCAPTION 命中测试启动系统原生拖动（同时保留双击最大化等系统行为）。
 */
@Composable
actual fun WindowDragArea(modifier: Modifier, content: @Composable () -> Unit) {
    Box(
        modifier = modifier.pointerInput(Unit) {
            awaitPointerEventScope {
                while (true) {
                    val event = awaitPointerEvent(PointerEventPass.Main)
                    if (event.type == PointerEventType.Press &&
                        event.buttons.isPrimaryPressed &&
                        event.changes.none { it.isConsumed }
                    ) {
                        startNativeDrag()
                    }
                }
            }
        },
    ) {
        content()
    }
}

private fun startNativeDrag() {
    val hwnd = User32.INSTANCE.GetForegroundWindow() ?: return
    User32Ext.INSTANCE.ReleaseCapture()
    User32.INSTANCE.SendMessage(
        hwnd,
        WM_NCLBUTTONDOWN,
        WinDef.WPARAM(HTCAPTION.toLong()),
        WinDef.LPARAM(0),
    )
}
