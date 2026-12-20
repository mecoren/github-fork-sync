package ai.githubforksync.mobile.ui.components

import ai.githubforksync.mobile.core.ToastDto
import ai.githubforksync.mobile.theme.GfsIcon
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import top.yukonga.miuix.kmp.basic.Card
import top.yukonga.miuix.kmp.basic.CardDefaults
import top.yukonga.miuix.kmp.basic.Text
import top.yukonga.miuix.kmp.overlay.OverlayBottomSheet
import top.yukonga.miuix.kmp.overlay.OverlayDialog
import top.yukonga.miuix.kmp.theme.MiuixTheme

/** Miuix 原生底部抽屉：统一标题、拖拽把手、遮罩与返回关闭。 */
@Composable
fun GfsBottomSheet(
    onDismissRequest: () -> Unit,
    modifier: Modifier = Modifier,
    title: String? = null,
    startAction: @Composable (() -> Unit)? = null,
    endAction: @Composable (() -> Unit)? = null,
    content: @Composable () -> Unit,
) {
    OverlayBottomSheet(
        show = true,
        modifier = modifier,
        title = title,
        startAction = startAction,
        endAction = endAction,
        onDismissRequest = onDismissRequest,
        content = content,
    )
}

/** Miuix 原生确认对话框：标题与正文由对话框宿主排版，操作按钮走原生按钮。 */
@Composable
fun GfsConfirmDialog(
    title: String,
    message: String,
    confirmText: String,
    onConfirm: () -> Unit,
    onDismiss: () -> Unit,
    danger: Boolean = false,
) {
    OverlayDialog(
        show = true,
        title = title,
        summary = message,
        onDismissRequest = onDismiss,
    ) {
        Row(
            modifier = Modifier.fillMaxWidth().padding(top = 8.dp),
            horizontalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            GfsButton(
                text = "取消",
                tone = GfsButtonTone.Secondary,
                modifier = Modifier.weight(1f),
                onClick = onDismiss,
            )
            GfsButton(
                text = confirmText,
                tone = if (danger) GfsButtonTone.Danger else GfsButtonTone.Primary,
                modifier = Modifier.weight(1f),
                onClick = onConfirm,
            )
        }
    }
}

@Composable
fun GfsToast(
    toast: ToastDto,
    modifier: Modifier = Modifier,
) {
    val colors = MiuixTheme.colorScheme
    val (icon, color) = when (toast.kind) {
        "success" -> "circle-check" to colors.primary
        "error" -> "circle-x" to colors.error
        else -> "info" to colors.primary
    }
    Card(
        modifier = modifier.widthIn(max = 440.dp).fillMaxWidth(),
        cornerRadius = 16.dp,
        insideMargin = PaddingValues(horizontal = 14.dp, vertical = 12.dp),
        colors = CardDefaults.defaultColors(color = colors.surfaceContainerHigh),
    ) {
        Row(
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            GfsIcon(icon, 18.dp, color)
            Text(
                text = toast.text,
                style = MiuixTheme.textStyles.footnote1,
                color = colors.onSurface,
                maxLines = 3,
                modifier = Modifier.weight(1f),
            )
        }
    }
}
