package ai.githubforksync.compose.theme

import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.sp

internal expect fun gfsSansFamily(): FontFamily
internal expect fun gfsDisplayFamily(): FontFamily
internal expect fun gfsMonoFamily(): FontFamily

/** 字号整体缩放：GPUI 的 0.8–1.5 clamp 已由 Rust 设置层处理。 */
data class GfsType(val scale: Float = 1f) {
    fun style(
        size: Float,
        color: Color,
        weight: FontWeight = FontWeight.Normal,
        lineHeight: Float = 1.4f,
        family: FontFamily = gfsSansFamily(),
    ): TextStyle = TextStyle(
        color = color,
        fontSize = (size * scale).sp,
        lineHeight = (size * lineHeight * scale).sp,
        fontWeight = weight,
        fontFamily = family,
        fontFeatureSettings = "tnum",
    )

    fun display(size: Float, color: Color, weight: FontWeight = FontWeight.Normal): TextStyle =
        style(size = size, color = color, weight = weight, family = gfsDisplayFamily())

    fun mono(size: Float, color: Color, weight: FontWeight = FontWeight.Normal): TextStyle =
        style(size = size, color = color, weight = weight, family = gfsMonoFamily())

    fun metricNumber(size: Float, color: Color): TextStyle =
        display(size = size, color = color, weight = FontWeight(330))
}
