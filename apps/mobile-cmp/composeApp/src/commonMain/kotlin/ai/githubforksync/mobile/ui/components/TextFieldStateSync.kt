package ai.githubforksync.mobile.ui.components

import androidx.compose.foundation.text.input.TextFieldState
import androidx.compose.foundation.text.input.setTextAndPlaceCursorAtEnd
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow

/**
 * 外部 String 与 Miuix 新版 TextFieldState 的同步（用于搜索框）。
 *
 * 输入事件与父级状态刷新存在帧级竞态：父级回传的旧值可能晚于用户的新输入到达。
 * 因此记录最近一次由输入框上报的文本；回传值与当前文本互为前缀时视为过期回声，
 * 只应用真正的外部变更（例如清空搜索）。
 */
@Composable
internal fun SyncTextFieldState(
    state: TextFieldState,
    value: String,
    onValueChange: (String) -> Unit,
) {
    var lastReported by remember { mutableStateOf(value) }
    val latestOnValueChange by rememberUpdatedState(onValueChange)
    LaunchedEffect(state) {
        snapshotFlow { state.text.toString() }.collect { text ->
            if (text != lastReported) {
                lastReported = text
                latestOnValueChange(text)
            }
        }
    }
    LaunchedEffect(value) {
        if (value == lastReported) return@LaunchedEffect
        val current = state.text.toString()
        if (value == current) {
            lastReported = value
            return@LaunchedEffect
        }
        val staleEcho = value.isNotEmpty() &&
            (value.startsWith(current) || current.startsWith(value))
        if (!staleEcho) {
            state.setTextAndPlaceCursorAtEnd(value)
            lastReported = value
        }
    }
}
