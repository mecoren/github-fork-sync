package ai.githubforksync.mobile.theme

import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.sp

internal expect fun gfsSansFamily(): FontFamily
internal expect fun gfsDisplayFamily(): FontFamily
internal expect fun gfsMonoFamily(): FontFamily

/** 字号整体缩放：只缩放文本，不改变控件高度与间距。 */
data class GfsType(val scale: Float = 1f) {
    private fun scaled(size: Float): Float = (size * scale).coerceAtLeast(1f)

    fun style(
        size: Float,
        color: Color,
        weight: FontWeight = FontWeight.Normal,
        lineHeight: Float = 1.4f,
        family: FontFamily = gfsSansFamily(),
    ): TextStyle = TextStyle(
        color = color,
        fontSize = scaled(size).sp,
        lineHeight = (size * lineHeight * scale).sp,
        fontWeight = weight,
        fontFamily = family,
        fontFeatureSettings = "tnum",
    )

    fun display(
        size: Float,
        color: Color,
        weight: FontWeight = FontWeight.SemiBold,
        lineHeight: Float = 1.25f,
    ): TextStyle = style(size = size, color = color, weight = weight, lineHeight = lineHeight, family = gfsDisplayFamily())

    fun mono(
        size: Float,
        color: Color,
        weight: FontWeight = FontWeight.Normal,
    ): TextStyle = style(size = size, color = color, weight = weight, lineHeight = 1.45f, family = gfsMonoFamily())

    fun metric(size: Float, color: Color): TextStyle =
        display(size = size, color = color, weight = FontWeight.SemiBold)
}
