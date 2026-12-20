package ai.githubforksync.mobile.theme

import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import top.yukonga.miuix.kmp.basic.CircularProgressIndicator
import top.yukonga.miuix.kmp.basic.ProgressIndicatorDefaults

/** Miuix 原生加载指示器，统一页面与按钮内的忙碌态。 */
@Composable
fun GfsSpinner(size: Dp = 18.dp, color: Color) {
    CircularProgressIndicator(
        modifier = Modifier.size(size),
        size = size,
        colors = ProgressIndicatorDefaults.progressIndicatorColors(
            foregroundColor = color,
            backgroundColor = color.copy(alpha = 0.2f),
        ),
    )
}
