package ai.githubforksync.mobile.theme

import androidx.compose.material.LocalContentColor
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.remember
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.graphics.Color
import com.moriafly.salt.ui.SaltColors
import com.moriafly.salt.ui.SaltConfigs
import com.moriafly.salt.ui.SaltDynamicColors
import com.moriafly.salt.ui.SaltTheme
import top.yukonga.miuix.kmp.theme.Colors
import top.yukonga.miuix.kmp.theme.MiuixTheme
import top.yukonga.miuix.kmp.theme.darkColorScheme
import top.yukonga.miuix.kmp.theme.lightColorScheme

data class GfsThemeData(
    val dark: Boolean,
    val palette: GfsPalette,
)

internal expect fun systemPrefersDark(): Boolean

internal expect fun prefersReducedMotion(): Boolean

val LocalGfsTheme = staticCompositionLocalOf {
    GfsThemeData(dark = false, palette = paletteFor(false, mobileSaltColors(false).light))
}

val LocalGfsType = staticCompositionLocalOf { GfsType() }

val LocalGfsFontScale = staticCompositionLocalOf { 1f }

/** 以 Miuix 主题为主、SaltUI 为组件的融合主题；两份色板保持同一语义。 */
@Composable
fun GfsTheme(
    dark: Boolean,
    fontScale: Float,
    content: @Composable () -> Unit,
) {
    val miuixColors = remember(dark) { mobileMiuixColors(dark) }
    val saltDynamic = remember(dark) { mobileSaltColors(dark) }
    MiuixTheme(colors = miuixColors) {
        SaltTheme(
            configs = SaltConfigs.default(isDarkTheme = dark),
            dynamicColors = saltDynamic,
        ) {
            val salt = SaltTheme.colors
            val theme = remember(dark, salt) {
                GfsThemeData(dark = dark, palette = paletteFor(dark, salt))
            }
            val scale = fontScale.coerceIn(0.8f, 1.5f)
            CompositionLocalProvider(
                LocalGfsTheme provides theme,
                LocalGfsType provides GfsType(scale),
                LocalGfsFontScale provides scale,
                LocalContentColor provides theme.palette.ink,
                content = content,
            )
        }
    }
}

fun mobileMiuixColors(dark: Boolean): Colors = if (dark) {
    darkColorScheme().copy(
        primary = Color(0xFF2F7CF6),
        primaryVariant = Color(0xFF2F7CF6),
        onPrimaryVariant = Color(0xFFAECDFF),
        background = Color.Black,
        onBackground = Color(0xFFF2F2F7),
        surface = Color.Black,
        onSurface = Color(0xFFF2F2F7),
        surfaceContainer = Color(0xFF1C1C1E),
        onSurfaceContainer = Color(0xFFF2F2F7),
        surfaceContainerHigh = Color(0xFF2C2C2E),
        surfaceContainerHighest = Color(0xFF3A3A3C),
        onSurfaceSecondary = Color(0xCCEBEBF5),
        onSurfaceVariantSummary = Color(0x99EBEBF5),
        onSurfaceVariantActions = Color(0x66EBEBF5),
        outline = Color(0xFF38383A),
        dividerLine = Color(0xFF38383A),
    )
} else {
    lightColorScheme().copy(
        primary = Color(0xFF3478F6),
        primaryVariant = Color(0xFF3478F6),
        background = Color(0xFFF5F5F7),
        onBackground = Color(0xFF111113),
        surface = Color(0xFFF5F5F7),
        onSurface = Color(0xFF111113),
        surfaceContainer = Color.White,
        onSurfaceContainer = Color(0xFF111113),
        surfaceContainerHigh = Color(0xFFF0F0F0),
        surfaceContainerHighest = Color(0xFFE5E5EA),
        onSurfaceSecondary = Color(0xCC3C3C43),
        onSurfaceVariantSummary = Color(0xFF8A8A8E),
        onSurfaceVariantActions = Color(0x996C6C70),
        outline = Color(0xFFE5E5EA),
        dividerLine = Color(0xFFE5E5EA),
    )
}

fun mobileSaltColors(dark: Boolean): SaltDynamicColors = SaltDynamicColors(
    light = SaltColors(
        highlight = Color(0xFF3478F6),
        text = Color(0xFF111113),
        subText = Color(0xFF8A8A8E),
        background = Color(0xFFF5F5F7),
        subBackground = Color(0xFFFFFFFF),
        popup = Color(0xFFFFFFFF),
        stroke = Color(0x1F000000),
        onHighlight = Color(0xFFFFFFFF),
        success = Color(0xFF34C759),
        warning = Color(0xFFFF9F0A),
        error = Color(0xFFFF3B30),
    ),
    dark = SaltColors(
        highlight = Color(0xFF2F7CF6),
        text = Color(0xFFF2F2F7),
        subText = Color(0xFF98989F),
        background = Color(0xFF000000),
        subBackground = Color(0xFF1C1C1E),
        popup = Color(0xFF242424),
        stroke = Color(0x26FFFFFF),
        onHighlight = Color(0xFFFFFFFF),
        success = Color(0xFF30D158),
        warning = Color(0xFFFFD60A),
        error = Color(0xFFFF453A),
    ),
)

internal fun paletteFor(dark: Boolean, colors: SaltColors): GfsPalette {
    val stroke = if (dark) Color(0xFF38383A) else Color(0xFFE5E5EA)
    val cardHigh = if (dark) Color(0xFF2C2C2E) else Color(0xFFF0F0F0)
    return GfsPalette(
        dark = dark,
        ink = colors.text,
        muted = colors.subText,
        faint = colors.subText.copy(alpha = 0.66f),
        background = colors.background,
        card = colors.subBackground,
        cardHigh = cardHigh,
        cardSoft = colors.highlight.copy(alpha = 0.12f),
        stroke = stroke,
        strokeStrong = if (dark) Color(0xFF48484A) else Color(0xFFD1D1D6),
        accent = colors.highlight,
        onAccent = colors.onHighlight,
        success = colors.success,
        warning = colors.warning,
        danger = colors.error,
        onDanger = Color.White,
        selectionTint = colors.highlight.copy(alpha = if (dark) 0.20f else 0.10f),
        scrim = Color(0x66000000),
        chipTrack = if (dark) Color(0xFF2C2C2E) else Color(0xFFE8E8ED),
        chipSelected = colors.subBackground,
        chipSelectedText = colors.text,
        iconTile = colors.highlight.copy(alpha = if (dark) 0.22f else 0.12f),
    )
}

/** `ThemePref::System` 的解析；与 GPUI 一样只在启动/切换时读取。 */
fun resolvedDark(theme: String): Boolean = when (theme) {
    "dark" -> true
    "light" -> false
    else -> systemPrefersDark()
}
