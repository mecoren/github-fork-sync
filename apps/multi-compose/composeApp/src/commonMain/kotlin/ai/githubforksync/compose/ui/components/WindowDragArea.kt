package ai.githubforksync.compose.ui.components

import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier

/** 桌面端窗口拖动区；移动端为空实现。 */
@Composable
expect fun WindowDragArea(modifier: Modifier = Modifier, content: @Composable () -> Unit)
