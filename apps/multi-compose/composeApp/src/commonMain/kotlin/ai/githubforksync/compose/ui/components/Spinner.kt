package ai.githubforksync.compose.ui.components

import ai.githubforksync.compose.theme.GfsMotion
import ai.githubforksync.compose.theme.prefersReducedMotion
import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.RepeatMode
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.tween
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import kotlin.math.cos
import kotlin.math.roundToInt
import kotlin.math.sin

/** GPUI Orbit 加载指示器：1200ms 线性旋转，8% 环宽、42% 绕行半径、34% 点半径。 */
@Composable
fun GfsSpinner(size: Dp = 16.dp, color: Color) {
    val reduced = prefersReducedMotion()
    val progress = if (reduced) {
        0f
    } else {
        val transition = rememberInfiniteTransition(label = "orbit")
        val angle by transition.animateFloat(
            initialValue = 0f,
            targetValue = 360f,
            animationSpec = infiniteRepeatable(
                animation = tween(GfsMotion.ORBIT_MS, easing = LinearEasing),
                repeatMode = RepeatMode.Restart,
            ),
            label = "orbit-angle",
        )
        angle
    }

    Canvas(Modifier.size(size)) {
        val side = this.size.minDimension
        val stroke = (side * 0.08f).roundToInt().coerceAtLeast(1).toFloat()
        val radius = (side - stroke) / 2f
        drawCircle(
            color = color.copy(alpha = 0.28f),
            radius = radius,
            center = center,
            style = Stroke(width = stroke, cap = StrokeCap.Round),
        )
        val orbit = radius * 0.42f
        val dotRadius = radius * 0.34f
        val radians = progress.toDouble() * kotlin.math.PI / 180.0
        val dot = Offset(
            x = center.x + (cos(radians) * orbit).toFloat(),
            y = center.y + (sin(radians) * orbit).toFloat(),
        )
        drawCircle(color = color, radius = dotRadius, center = dot)
    }
}
