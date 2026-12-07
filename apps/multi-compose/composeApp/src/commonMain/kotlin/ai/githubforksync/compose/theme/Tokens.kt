package ai.githubforksync.compose.theme

import androidx.compose.ui.graphics.Color
import kotlin.math.pow

/** 自绘组件读取的语义色；颜色值来自 SaltUI 的 SaltTheme.colors。 */
data class GfsPalette(
    val ink: Color,
    val muted: Color,
    val faint: Color,
    val background: Color,
    val layer: Color,
    val layerStrong: Color,
    val stroke: Color,
    val strokeStrong: Color,
    val hover: Color,
    val hoverStrong: Color,
    val press: Color,
    val control: Color,
    val controlHover: Color,
    val controlChecked: Color,
    val controlEdge: Color,
    val surface: Color,
    val accent: Color,
    val onAccent: Color,
    val success: Color,
    val warning: Color,
    val danger: Color,
    val onDanger: Color,
    val tip: Color,
    val flyout: Color,
    val scrollThumb: Color,
    val scrollThumbHover: Color,
    val dark: Boolean,
)

fun GfsPalette.status(kind: String): Color = when (kind) {
    "behind" -> warning
    "ahead" -> accent
    "latest", "synced" -> success
    "problem" -> danger
    "checking" -> accent
    else -> faint
}

/** 与 GPUI 的 ease_out_cubic 相同。 */
fun easeOutCubic(t: Float): Float = 1f - (1f - t).pow(3)
