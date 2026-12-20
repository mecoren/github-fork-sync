package ai.githubforksync.mobile.theme

import androidx.compose.ui.graphics.Color
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertNotEquals
import kotlin.test.assertNull
import kotlin.test.assertTrue
import top.yukonga.miuix.kmp.theme.ColorSchemeMode
import top.yukonga.miuix.kmp.theme.ThemePaletteStyle

class ThemeTokensTest {
    @Test
    fun light_and_dark_palettes_use_miuix_native_accent() {
        val light = paletteForTest(dark = false)
        val dark = paletteForTest(dark = true)

        assertEquals(Color(0xFF3482FF), light.accent)
        assertEquals(Color(0xFF277AF7), dark.accent)
        assertEquals(Color(0xFFFFFFFF), light.card)
        assertEquals(Color(0xFF242424), dark.card)
        assertEquals(Color(0xFFF7F7F7), light.background)
        assertEquals(Color(0xFF101010), dark.background)
        assertNotEquals(light.ink, dark.ink)
        assertTrue(light.card != light.background)
    }

    @Test
    fun dark_theme_matches_reference_background_and_pure_black() {
        val dark = resolveThemeColors(top.yukonga.miuix.kmp.theme.darkColorScheme(), dark = true, pureBlack = false)
        assertEquals(Color(0xFF101010), dark.background)
        assertEquals(Color(0xFF101010), dark.surface)
        val pureBlack = resolveThemeColors(top.yukonga.miuix.kmp.theme.darkColorScheme(), dark = true, pureBlack = true)
        assertEquals(Color.Black, pureBlack.background)
        assertEquals(Color.Black, pureBlack.surface)
        val light = resolveThemeColors(top.yukonga.miuix.kmp.theme.lightColorScheme(), dark = false, pureBlack = true)
        assertEquals(Color.White, light.background)
        assertEquals(Color(0xFFF7F7F7), light.surface)
    }

    @Test
    fun custom_seed_color_uses_hex_and_falls_back_to_default() {
        val unset = UiPrefs(themeColor = CustomThemeColorIndex)
        assertEquals(Color(DefaultSeedColor), unset.seedColor())
        assertEquals("", unset.customColorHex())
        val custom = UiPrefs(themeColor = CustomThemeColorIndex, customColor = 0xFF123456)
        assertEquals(Color(0xFF123456), custom.seedColor())
        assertEquals("123456", custom.customColorHex())
    }

    @Test
    fun status_colors_map_to_semantic_tokens() {
        val dark = paletteForTest(dark = true)
        assertEquals(dark.warning, dark.status("behind"))
        assertEquals(dark.accent, dark.status("ahead"))
        assertEquals(dark.success, dark.status("latest"))
        assertEquals(dark.success, dark.status("synced"))
        assertEquals(dark.danger, dark.status("problem"))
        assertEquals(dark.faint, dark.status("unknown"))
    }

    @Test
    fun theme_controller_keeps_native_defaults_and_seed_modes() {
        val light = themeControllerFor(false, UiPrefs())
        assertEquals(ColorSchemeMode.Light, light.colorSchemeMode)
        assertEquals(Color(0xFF3482FF), light.lightColors.primary)

        val dark = themeControllerFor(true, UiPrefs())
        assertEquals(ColorSchemeMode.Dark, dark.colorSchemeMode)
        assertEquals(Color(0xFF277AF7), dark.darkColors.primary)

        val custom = themeControllerFor(false, UiPrefs(themeColor = 1))
        assertEquals(ColorSchemeMode.MonetLight, custom.colorSchemeMode)
        assertEquals(Color(0xFFF44336), custom.keyColor)

        val dynamic = themeControllerFor(false, UiPrefs(dynamicColor = true))
        assertEquals(ColorSchemeMode.MonetLight, dynamic.colorSchemeMode)
        assertNull(dynamic.keyColor)
    }

    @Test
    fun resolved_theme_honours_explicit_preferences() {
        assertTrue(resolvedDark("dark", systemDark = false))
        assertEquals(false, resolvedDark("light", systemDark = true))
        assertTrue(resolvedDark("system", systemDark = true))
        assertEquals(false, resolvedDark("system", systemDark = false))
    }

    @Test
    fun ui_prefs_metadata_matches_miuix_reference_options() {
        assertEquals(19, SeedColors.size)
        assertEquals(20, ThemeColorLabels.size)
        assertEquals(9, PaletteStyleLabels.size)
        assertEquals("默认", ThemeColorLabels.first())
        assertEquals("自定义", ThemeColorLabels.last())
        assertEquals("色调聚焦", PaletteStyleLabels.first())
        assertEquals("内容", PaletteStyleLabels.last())
        val prefs = UiPrefs(themeColor = CustomThemeColorIndex, customColor = 0xFFAABBCC)
        assertEquals("AABBCC", prefs.customColorHex())
        assertEquals(Color(0xFFAABBCC), prefs.seedColor())
        assertEquals(Color(0xFFF44336), UiPrefs(themeColor = 1).seedColor())
    }

    @Test
    fun theme_controller_covers_palette_style_and_dynamic_dark() {
        val styled = themeControllerFor(true, UiPrefs(themeColor = 1, paletteStyle = 4))
        assertEquals(ColorSchemeMode.MonetDark, styled.colorSchemeMode)
        assertEquals(ThemePaletteStyle.Rainbow, styled.paletteStyle)
        assertEquals(Color(0xFFF44336), styled.keyColor)

        val fallback = themeControllerFor(false, UiPrefs(themeColor = 1, paletteStyle = 99))
        assertEquals(ThemePaletteStyle.TonalSpot, fallback.paletteStyle)

        val dynamicDark = themeControllerFor(true, UiPrefs(dynamicColor = true, themeColor = 5))
        assertEquals(ColorSchemeMode.MonetDark, dynamicDark.colorSchemeMode)
        assertNull(dynamicDark.keyColor)
    }
}

/** 与 `LocalGfsTheme` 默认值同源的纯函数入口，便于单测校验令牌。 */
internal fun paletteForTest(dark: Boolean): GfsPalette {
    val base = if (dark) top.yukonga.miuix.kmp.theme.darkColorScheme() else top.yukonga.miuix.kmp.theme.lightColorScheme()
    return paletteFromMiuix(dark, resolveThemeColors(base, dark, pureBlack = false))
}
