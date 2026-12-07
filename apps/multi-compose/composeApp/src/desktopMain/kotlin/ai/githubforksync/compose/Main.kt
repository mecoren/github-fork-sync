package ai.githubforksync.compose

import ai.githubforksync.compose.core.AppController
import ai.githubforksync.compose.core.BridgeConfig
import ai.githubforksync.compose.core.WindowBoundsDto
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.unit.DpSize
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.Window
import androidx.compose.ui.window.WindowPlacement
import androidx.compose.ui.window.application
import androidx.compose.ui.window.rememberWindowState
import java.awt.Dimension
import java.awt.Frame
import java.awt.event.ComponentAdapter
import java.awt.event.ComponentEvent
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch

fun main(args: Array<String>) {
    val config = parseArgs(args)
    val opaqueWindow = args.contains("--opaque-window")
    val persistBounds = !args.contains("--size")
    application {
        val windowSize = parseSize(args) ?: DpSize(1180.dp, 760.dp)
        val state = rememberWindowState(size = windowSize)
        Window(
            onCloseRequest = ::exitApplication,
            state = state,
            title = "GitHub Fork 同步",
            undecorated = true,
            transparent = true,
        ) {
            LaunchedEffect(Unit) {
                window.minimumSize = if (args.contains("--size")) {
                    Dimension(320, 480)
                } else {
                    Dimension(980, 640)
                }
                window.background = java.awt.Color(0, 0, 0, 0)
            }
            var isMaximized by remember {
                mutableStateOf(window.placement == WindowPlacement.Maximized)
            }
            val controller = remember { AppController(config) }
            val scope = rememberCoroutineScope()

            LaunchedEffect(controller) {
                if (!persistBounds) return@LaunchedEffect
                controller.windowBounds()?.let { bounds ->
                    window.setBounds(
                        bounds.x.toInt(),
                        bounds.y.toInt(),
                        bounds.width.toInt(),
                        bounds.height.toInt(),
                    )
                    if (bounds.maximized) {
                        window.placement = WindowPlacement.Maximized
                        isMaximized = true
                    }
                }
            }

            DisposableEffect(controller, window) {
                var saveJob: Job? = null
                fun save() {
                    if (!persistBounds) return
                    val maximized = window.placement == WindowPlacement.Maximized
                    controller.saveWindowBounds(
                        WindowBoundsDto(
                            x = window.x.toDouble(),
                            y = window.y.toDouble(),
                            width = window.width.toDouble(),
                            height = window.height.toDouble(),
                            maximized = maximized,
                        ),
                    )
                }
                fun scheduleSave() {
                    saveJob?.cancel()
                    saveJob = scope.launch {
                        delay(400)
                        save()
                    }
                }
                val listener = object : ComponentAdapter() {
                    override fun componentMoved(event: ComponentEvent?) = scheduleSave()
                    override fun componentResized(event: ComponentEvent?) = scheduleSave()
                }
                window.addComponentListener(listener)
                onDispose {
                    window.removeComponentListener(listener)
                    saveJob?.cancel()
                    save()
                    controller.close()
                }
            }

            DesktopApp(
                controller = controller,
                isMaximized = isMaximized,
                onMinimize = { window.extendedState = Frame.ICONIFIED },
                onToggleMaximize = {
                    isMaximized = !isMaximized
                    window.placement = if (isMaximized) {
                        WindowPlacement.Maximized
                    } else {
                        WindowPlacement.Floating
                    }
                },
                onClose = ::exitApplication,
                opaqueWindow = opaqueWindow,
            )
        }
    }
}

private fun parseSize(args: Array<String>): DpSize? {
    val index = args.indexOf("--size")
    val value = (if (index >= 0) args.getOrNull(index + 1) else null) ?: return null
    val parts = value.split("x", "X")
    if (parts.size != 2) return null
    val width = parts[0].toIntOrNull() ?: return null
    val height = parts[1].toIntOrNull() ?: return null
    return DpSize(width.dp, height.dp)
}

private fun parseArgs(args: Array<String>): BridgeConfig {
    fun value(flag: String): String? {
        val index = args.indexOf(flag)
        return if (index >= 0) args.getOrNull(index + 1) else null
    }

    return BridgeConfig(
        page = value("--page") ?: "repos",
        theme = value("--theme"),
        fixture = args.contains("--fixture"),
        viewportWidth = 1180.0,
    )
}
