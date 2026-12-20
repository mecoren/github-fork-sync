package ai.githubforksync.mobile

import ai.githubforksync.mobile.core.AppController
import ai.githubforksync.mobile.core.BridgeConfig
import ai.githubforksync.mobile.core.CoreCommand
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.remember
import androidx.compose.ui.unit.DpSize
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.Window
import androidx.compose.ui.window.application
import androidx.compose.ui.window.rememberWindowState
import java.awt.Dimension
import kotlinx.coroutines.delay

/** 桌面预览入口：仅用于移动布局视觉验收与单测驱动，不是发布目标。 */
fun main(args: Array<String>) {
    val size = parseSize(args) ?: DpSize(420.dp, 900.dp)
    val config = parseArgs(args)
    application {
        val state = rememberWindowState(size = size)
        Window(
            onCloseRequest = ::exitApplication,
            state = state,
            title = "Fork 同步 · mobile-cmp 预览",
        ) {
            LaunchedEffect(Unit) {
                window.minimumSize = Dimension(320, 480)
            }
            val controller = remember { AppController(config) }
            DisposableEffect(controller) {
                onDispose { controller.close() }
            }
            // 仅桌面预览验收使用：关闭 fixture 初始选中的详情，直接查看列表。
            LaunchedEffect(controller) {
                if (args.contains("--list-preview")) {
                    delay(250)
                    controller.dispatch(CoreCommand.ToggleDetails)
                }
            }
            MobileCmpApp(controller)
        }
    }
}

private fun parseSize(args: Array<String>): DpSize? {
    val index = args.indexOf("--size")
    val value = args.getOrNull(index + 1) ?: return null
    val parts = value.lowercase().split("x")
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
        page = value("--page") ?: "",
        theme = value("--theme"),
        fixture = args.contains("--fixture"),
        viewportWidth = 390.0,
    )
}
