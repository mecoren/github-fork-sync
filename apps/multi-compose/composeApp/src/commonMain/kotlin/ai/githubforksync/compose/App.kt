package ai.githubforksync.compose

import ai.githubforksync.compose.core.AppController
import ai.githubforksync.compose.core.defaultBridgeConfig
import ai.githubforksync.compose.platform.applyDesktopWindowTheme
import ai.githubforksync.compose.theme.GfsTheme
import ai.githubforksync.compose.theme.resolvedDark
import ai.githubforksync.compose.ui.desktop.DesktopShell
import ai.githubforksync.compose.ui.mobile.MobileShell
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.delay

@Composable
fun App() {
    val controller = remember { AppController(defaultBridgeConfig()) }
    DisposableEffect(controller) {
        onDispose { controller.close() }
    }
    App(controller)
}

/** 一套代码按窗口宽度分档：桌面三栏 / 平板图标栏 / 手机底栏。 */
@Composable
fun App(controller: AppController) {
    val meta by controller.meta.collectAsState()
    val rows by controller.rows.collectAsState()
    val dark = remember(meta.theme) { resolvedDark(meta.theme) }

    GfsTheme(dark = dark, fontScale = meta.fontScale.toFloat()) {
        BoxWithConstraints {
            if (maxWidth >= 980.dp) {
                DesktopShell(
                    controller = controller,
                    meta = meta,
                    rows = rows,
                    isMaximized = false,
                    onMinimize = {},
                    onToggleMaximize = {},
                    onClose = {},
                )
            } else {
                MobileShell(controller = controller, meta = meta, rows = rows)
            }
        }
    }
}

@Composable
fun DesktopApp(
    controller: AppController,
    isMaximized: Boolean,
    onMinimize: () -> Unit,
    onToggleMaximize: () -> Unit,
    onClose: () -> Unit,
    opaqueWindow: Boolean = false,
) {
    val meta by controller.meta.collectAsState()
    val rows by controller.rows.collectAsState()
    val dark = remember(meta.theme) { resolvedDark(meta.theme) }
    val currentIsMaximized by rememberUpdatedState(isMaximized)
    val currentMinimize by rememberUpdatedState(onMinimize)
    val currentToggleMaximize by rememberUpdatedState(onToggleMaximize)
    val currentClose by rememberUpdatedState(onClose)

    LaunchedEffect(dark, opaqueWindow) {
        delay(120)
        applyDesktopWindowTheme(dark, opaqueWindow)
    }

    GfsTheme(dark = dark, fontScale = meta.fontScale.toFloat()) {
        BoxWithConstraints {
            if (maxWidth >= 980.dp) {
                DesktopShell(
                    controller = controller,
                    meta = meta,
                    rows = rows,
                    isMaximized = currentIsMaximized,
                    onMinimize = { currentMinimize() },
                    onToggleMaximize = { currentToggleMaximize() },
                    onClose = { currentClose() },
                )
            } else {
                MobileShell(controller = controller, meta = meta, rows = rows)
            }
        }
    }
}
