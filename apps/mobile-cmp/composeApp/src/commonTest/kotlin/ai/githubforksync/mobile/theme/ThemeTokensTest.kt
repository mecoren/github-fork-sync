package ai.githubforksync.mobile.theme

import androidx.compose.ui.graphics.Color
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertNotEquals
import kotlin.test.assertTrue

class ThemeTokensTest {
    @Test
    fun light_and_dark_palettes_keep_c001apk_and_salt_player_identity() {
        val light = paletteForTest(dark = false)
        val dark = paletteForTest(dark = true)

        assertEquals(Color(0xFF3478F6), light.accent)
        assertEquals(Color(0xFF2F7CF6), dark.accent)
        assertEquals(Color(0xFFFFFFFF), light.card)
        assertEquals(Color(0xFF1C1C1E), dark.card)
        assertEquals(Color(0xFFF5F5F7), light.background)
        assertEquals(Color(0xFF000000), dark.background)
        assertNotEquals(light.ink, dark.ink)
        assertTrue(light.card != light.background)
        assertTrue(dark.card != dark.background)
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
    fun miuix_and_salt_palettes_share_primary_accent() {
        val lightMiuix = mobileMiuixColors(false)
        val darkMiuix = mobileMiuixColors(true)
        val salt = mobileSaltColors(false)
        assertEquals(Color(0xFF3478F6), lightMiuix.primary)
        assertEquals(Color(0xFF2F7CF6), darkMiuix.primary)
        assertEquals(lightMiuix.primary, salt.light.highlight)
        assertEquals(darkMiuix.primary, salt.dark.highlight)
    }

    @Test
    fun resolved_theme_honours_explicit_preferences() {
        assertTrue(resolvedDark("dark"))
        assertEquals(false, resolvedDark("light"))
    }
}

/** 与 `LocalGfsTheme` 默认值同源的纯函数入口，便于单测校验令牌。 */
internal fun paletteForTest(dark: Boolean): GfsPalette {
    val dynamic = mobileSaltColors(dark)
    return paletteFor(dark, if (dark) dynamic.dark else dynamic.light)
}
