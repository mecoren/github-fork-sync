package ai.githubforksync.compose.theme

import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.remember
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.graphics.Color
import com.moriafly.salt.ui.SaltColors
import com.moriafly.salt.ui.SaltDynamicColors
import com.moriafly.salt.ui.SaltConfigs
import com.moriafly.salt.ui.SaltTheme

data class GfsThemeData(
    val dark: Boolean,
    val palette: GfsPalette,
)

internal expect fun systemPrefersDark(): Boolean

internal expect fun prefersReducedMotion(): Boolean

val LocalGfsTheme = staticCompositionLocalOf {
    GfsThemeData(dark = false, palette = SaltColors.defaultLight().toGfsPalette(false))
}

val LocalGfsType = staticCompositionLocalOf { GfsType() }

val LocalGfsFontScale = staticCompositionLocalOf { 1f }

/**
 * SaltUI 是当前的视觉基准。颜色全部取自 `SaltTheme.colors`；GfsPalette 只是
 * 既有自绘组件（表格、导航、标题栏）读取 Salt 令牌的适配层。
 */
@Composable
fun GfsTheme(
    dark: Boolean,
    fontScale: Float,
    content: @Composable () -> Unit,
) {
    SaltTheme(
        configs = SaltConfigs.default(isDarkTheme = dark),
        dynamicColors = SaltPlayerColors,
    ) {
        val colors = SaltTheme.colors
        val theme = remember(dark, colors) {
            GfsThemeData(
                dark = dark,
                palette = colors.toGfsPalette(dark),
            )
        }
        CompositionLocalProvider(
            LocalGfsTheme provides theme,
            LocalGfsType provides GfsType(fontScale.coerceIn(0.8f, 1.5f)),
            LocalGfsFontScale provides fontScale.coerceIn(0.8f, 1.5f),
            content = content,
        )
    }
}

/** Salt Player 桌面/移动端使用的近白底、蓝色高亮、无重描边配色。 */
private val SaltPlayerColors = SaltDynamicColors(
    light = SaltColors(
        highlight = Color(0xFF3478F6),
        text = Color(0xFF1C1C1E),
        subText = Color(0xFF8A8A8E),
        background = Color(0xFFF5F5F7),
        subBackground = Color(0xFFFFFFFF),
        popup = Color(0xFFFFFFFF),
        stroke = Color(0x14000000),
        onHighlight = Color(0xFFFFFFFF),
        success = Color(0xFF34C759),
        warning = Color(0xFFFF9F0A),
        error = Color(0xFFFF3B30),
    ),
    dark = SaltColors(
        highlight = Color(0xFF0A84FF),
        text = Color(0xFFFFFFFF),
        subText = Color(0xFF98989F),
        background = Color(0xFF1C1C1E),
        subBackground = Color(0xFF2C2C2E),
        popup = Color(0xFF2C2C2E),
        stroke = Color(0x33FFFFFF),
        onHighlight = Color(0xFFFFFFFF),
        success = Color(0xFF30D158),
        warning = Color(0xFFFFD60A),
        error = Color(0xFFFF453A),
    ),
)

fun SaltColors.toGfsPalette(dark: Boolean): GfsPalette {
    val translucent = subText.copy(alpha = 0.08f)
    return GfsPalette(
        ink = text,
        muted = subText,
        faint = subText.copy(alpha = 0.6f),
        background = background,
        layer = subBackground,
        layerStrong = subBackground,
        stroke = stroke,
        strokeStrong = subText.copy(alpha = 0.25f),
        hover = highlight.copy(alpha = 0.08f),
        hoverStrong = highlight.copy(alpha = 0.14f),
        press = highlight.copy(alpha = 0.18f),
        control = subBackground,
        controlHover = translucent,
        controlChecked = popup,
        controlEdge = stroke,
        surface = subBackground,
        accent = highlight,
        onAccent = onHighlight,
        success = success,
        warning = warning,
        danger = error,
        onDanger = Color.White,
        tip = popup,
        flyout = popup,
        scrollThumb = subText.copy(alpha = 0.25f),
        scrollThumbHover = subText.copy(alpha = 0.4f),
        dark = dark,
    )
}

/** `ThemePref::System` 的解析；与 GPUI 一样只在启动/切换时读取。 */
fun resolvedDark(theme: String): Boolean = when (theme) {
    "dark" -> true
    "light" -> false
    else -> systemPrefersDark()
}
