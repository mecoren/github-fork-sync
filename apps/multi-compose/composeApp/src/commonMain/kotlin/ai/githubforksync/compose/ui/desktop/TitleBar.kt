package ai.githubforksync.compose.ui.desktop

import ai.githubforksync.compose.core.MetaSnapshot
import ai.githubforksync.compose.theme.GfsIcon
import ai.githubforksync.compose.theme.GfsMetrics
import ai.githubforksync.compose.theme.LocalGfsTheme
import ai.githubforksync.compose.theme.LocalGfsType
import ai.githubforksync.compose.ui.components.GfsTooltip
import ai.githubforksync.compose.ui.components.WindowDragArea
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsHoveredAsState
import androidx.compose.foundation.interaction.collectIsPressedAsState
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.text.BasicText
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.pointer.PointerIcon
import androidx.compose.ui.input.pointer.pointerHoverIcon
import androidx.compose.ui.unit.dp
import com.moriafly.salt.ui.SaltTheme

/**
 * Salt Player 风格：没有贯穿整窗的标题栏，内容区顶部只保留右上角窗口按钮，
 * 侧栏自己包含 App 图标与折叠按钮。
 */
@Composable
fun ContentTopBar(
    meta: MetaSnapshot,
    onThemeToggle: () -> Unit,
    onMinimize: () -> Unit,
    onToggleMaximize: () -> Unit,
    onClose: () -> Unit,
    isMaximized: Boolean,
) {
    val palette = LocalGfsTheme.current.palette
    val type = LocalGfsType.current
    Box(
        Modifier
            .fillMaxWidth()
            .height(GfsMetrics.TITLEBAR_HEIGHT.dp)
            .background(SaltTheme.colors.subBackground),
    ) {
        WindowDragArea(Modifier.fillMaxSize()) {
            Box(Modifier.fillMaxSize())
        }
        Row(
            modifier = Modifier.fillMaxSize(),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Spacer(Modifier.weight(1f))
            CaptionCluster(
                isMaximized = isMaximized,
                onThemeToggle = onThemeToggle,
                onMinimize = onMinimize,
                onToggleMaximize = onToggleMaximize,
                onClose = onClose,
            )
        }
    }
}

@Composable
private fun CaptionCluster(
    isMaximized: Boolean,
    onThemeToggle: () -> Unit,
    onMinimize: () -> Unit,
    onToggleMaximize: () -> Unit,
    onClose: () -> Unit,
) {
    Column(
        modifier = Modifier.fillMaxHeight().width((GfsMetrics.CAPTION_WIDTH * 4f).dp),
        horizontalAlignment = Alignment.End,
    ) {
        Row(Modifier.height(GfsMetrics.CAPTION_HEIGHT.dp)) {
            GfsTooltip(text = "切换主题") {
                CaptionButton(icon = "contrast", onClick = onThemeToggle)
            }
            CaptionButton(icon = "window-minimize", onClick = onMinimize)
            CaptionButton(
                icon = if (isMaximized) "window-restore" else "window-maximize",
                onClick = onToggleMaximize,
            )
            CaptionButton(icon = "window-close", danger = true, onClick = onClose)
        }
        Spacer(Modifier.weight(1f))
    }
}

@Composable
private fun CaptionButton(
    icon: String,
    danger: Boolean = false,
    onClick: () -> Unit,
) {
    val palette = LocalGfsTheme.current.palette
    val interaction = remember { MutableInteractionSource() }
    val hovered by interaction.collectIsHoveredAsState()
    val pressed by interaction.collectIsPressedAsState()
    val background = when {
        pressed -> if (danger) palette.danger else SaltTheme.colors.text.copy(alpha = 0.10f)
        hovered -> if (danger) palette.danger else SaltTheme.colors.text.copy(alpha = 0.06f)
        else -> Color.Transparent
    }
    val foreground = if (danger && (hovered || pressed)) palette.onDanger else palette.ink

    Box(
        modifier = Modifier
            .width(GfsMetrics.CAPTION_WIDTH.dp)
            .height(GfsMetrics.CAPTION_HEIGHT.dp)
            .background(background)
            .clickable(
                interactionSource = interaction,
                indication = null,
                onClick = onClick,
            )
            .pointerHoverIcon(PointerIcon.Default),
        contentAlignment = Alignment.Center,
    ) {
        GfsIcon(name = icon, size = 14.dp, color = foreground)
    }
}
