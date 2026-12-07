package ai.githubforksync.compose.ui.components

import ai.githubforksync.compose.core.ToastDto
import com.moriafly.salt.ui.SaltTheme
import com.moriafly.salt.ui.Text
import ai.githubforksync.compose.theme.GfsIcon
import ai.githubforksync.compose.theme.GfsMetrics
import ai.githubforksync.compose.theme.LocalGfsTheme
import ai.githubforksync.compose.theme.LocalGfsType
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicText
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.unit.dp

/** 单槽 Toast：右下角、360px、5s 自动消失（由 Rust 的 deadline 驱动）。 */
@Composable
fun GfsToast(
    toast: ToastDto,
    modifier: Modifier = Modifier,
    width: androidx.compose.ui.unit.Dp = GfsMetrics.TOAST_WIDTH.dp,
) {
    val colors = SaltTheme.colors
    val shape = SaltTheme.shapes.large
    val (icon, color) = when (toast.kind) {
        "success" -> "circle-check" to colors.success
        "error" -> "circle-x" to colors.error
        else -> "info" to colors.highlight
    }
    Row(
        modifier = modifier
            .width(width)
            .shadow(12.dp, shape)
            .background(colors.popup, shape)
            .border(1.dp, colors.stroke, shape)
            .padding(14.dp),
        verticalAlignment = Alignment.Top,
        horizontalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        GfsIcon(name = icon, size = 16.dp, color = color)
        Text(
            text = toast.text,
            style = SaltTheme.textStyles.main,
            modifier = Modifier.fillMaxWidth(),
        )
    }
}
