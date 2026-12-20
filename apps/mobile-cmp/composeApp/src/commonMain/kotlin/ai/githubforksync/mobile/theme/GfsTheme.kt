package ai.githubforksync.mobile.theme

import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.remember
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.Density
import top.yukonga.miuix.kmp.theme.ColorSchemeMode
import top.yukonga.miuix.kmp.theme.Colors
import top.yukonga.miuix.kmp.theme.LocalContentColor
import top.yukonga.miuix.kmp.theme.MiuixTheme
import top.yukonga.miuix.kmp.theme.ThemeController
import top.yukonga.miuix.kmp.theme.ThemePaletteStyle

data class GfsThemeData(
    val dark: Boolean,
    val palette: GfsPalette,
)

internal expect fun systemPrefersDark(): Boolean

/** 组合环境下的系统深色状态：Android 跟随 Configuration/uiMode 变化实时重绘。 */
@Composable
internal expect fun systemDarkTheme(): Boolean

val LocalGfsTheme = staticCompositionLocalOf {
    GfsThemeData(dark = false, palette = DefaultGfsPalette)
}

private val PaletteStyles = listOf(
    ThemePaletteStyle.TonalSpot,
    ThemePaletteStyle.Neutral,
    ThemePaletteStyle.Vibrant,
    ThemePaletteStyle.Expressive,
    ThemePaletteStyle.Rainbow,
    ThemePaletteStyle.FruitSalad,
    ThemePaletteStyle.Monochrome,
    ThemePaletteStyle.Fidelity,
    ThemePaletteStyle.Content,
)

internal fun themeControllerFor(dark: Boolean, prefs: UiPrefs): ThemeController {
    val useSeed = !prefs.dynamicColor && prefs.themeColor != 0
    val nativeDefault = !prefs.dynamicColor && prefs.themeColor == 0
    val mode = when {
        nativeDefault && dark -> ColorSchemeMode.Dark
        nativeDefault -> ColorSchemeMode.Light
        dark -> ColorSchemeMode.MonetDark
        else -> ColorSchemeMode.MonetLight
    }
    return ThemeController(
        colorSchemeMode = mode,
        keyColor = if (useSeed) prefs.seedColor() else null,
        paletteStyle = PaletteStyles.getOrElse(prefs.paletteStyle) { ThemePaletteStyle.TonalSpot },
    )
}

/** 暗色页面底与卡片面：#101010（纯黑时 #000000）。 */
internal fun resolveThemeColors(base: Colors, dark: Boolean, pureBlack: Boolean): Colors = if (dark) {
    base.copy(
        background = if (pureBlack) Color.Black else Color(0xFF101010),
        surface = if (pureBlack) Color.Black else Color(0xFF101010),
    )
} else {
    base
}

/** 以 Miuix 原生色板为唯一来源；外观偏好变化时重建 ThemeController。 */
@Composable
fun GfsTheme(
    dark: Boolean,
    fontScale: Float,
    uiPrefs: UiPrefs = UiPrefs(),
    content: @Composable () -> Unit,
) {
    val controller = remember(
        dark,
        uiPrefs.dynamicColor,
        uiPrefs.themeColor,
        uiPrefs.customColor,
        uiPrefs.paletteStyle,
    ) {
        themeControllerFor(dark, uiPrefs)
    }
    // 外层 controller 提供 LocalColorSchemeMode 等原生上下文，内层覆盖纯黑/暗色页面底。
    MiuixTheme(controller = controller) {
        val colors = resolveThemeColors(MiuixTheme.colorScheme, dark, uiPrefs.pureBlack)
        MiuixTheme(colors = colors) {
            val palette = paletteFromMiuix(dark, MiuixTheme.colorScheme)
            val density = LocalDensity.current
            val scale = fontScale.coerceIn(0.8f, 1.5f)
            val scaledDensity = remember(density, scale) {
                Density(density.density, density.fontScale * scale)
            }
            CompositionLocalProvider(
                LocalGfsTheme provides GfsThemeData(dark = dark, palette = palette),
                LocalDensity provides scaledDensity,
                LocalContentColor provides palette.ink,
                content = content,
            )
        }
    }
}

/** 响应系统亮暗切换的 `ThemePref` 解析；显式亮/暗主题不受系统影响。 */
@Composable
fun isDarkTheme(theme: String): Boolean = when (theme) {
    "dark" -> true
    "light" -> false
    else -> systemDarkTheme()
}

/** 非组合环境下的解析（启动前/单测）；与 `isDarkTheme` 使用同一口径。 */
fun resolvedDark(theme: String, systemDark: Boolean = systemPrefersDark()): Boolean = when (theme) {
    "dark" -> true
    "light" -> false
    else -> systemDark
}
