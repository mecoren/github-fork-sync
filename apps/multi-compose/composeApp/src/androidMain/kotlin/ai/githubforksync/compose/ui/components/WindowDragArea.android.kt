package ai.githubforksync.compose.ui.components

import androidx.compose.foundation.layout.Box
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier

@Composable
actual fun WindowDragArea(modifier: Modifier, content: @Composable () -> Unit) {
    Box(modifier) {
        content()
    }
}
