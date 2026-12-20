package ai.githubforksync.mobile.theme

import java.util.prefs.Preferences

private const val NODE = "ai/githubforksync/mobile/ui"

private const val KEY_DYNAMIC_COLOR = "dynamic_color"
private const val KEY_PURE_BLACK = "pure_black"
private const val KEY_THEME_COLOR = "theme_color"
private const val KEY_CUSTOM_COLOR = "custom_color"
private const val KEY_PALETTE_STYLE = "palette_style"
private const val KEY_BOTTOM_BAR_HAPTICS = "bottom_bar_haptics"

private fun prefs(): Preferences = Preferences.userRoot().node(NODE)

actual fun loadUiPrefs(): UiPrefs = try {
    val storage = prefs()
    UiPrefs(
        dynamicColor = storage.getBoolean(KEY_DYNAMIC_COLOR, false),
        pureBlack = storage.getBoolean(KEY_PURE_BLACK, false),
        themeColor = storage.getInt(KEY_THEME_COLOR, 0),
        customColor = storage.getLong(KEY_CUSTOM_COLOR, 0L),
        paletteStyle = storage.getInt(KEY_PALETTE_STYLE, 0),
        bottomBarHaptics = storage.getBoolean(KEY_BOTTOM_BAR_HAPTICS, false),
    )
} catch (_: Throwable) {
    UiPrefs()
}

actual fun saveUiPrefs(prefs: UiPrefs) {
    try {
        prefs().apply {
            putBoolean(KEY_DYNAMIC_COLOR, prefs.dynamicColor)
            putBoolean(KEY_PURE_BLACK, prefs.pureBlack)
            putInt(KEY_THEME_COLOR, prefs.themeColor)
            putLong(KEY_CUSTOM_COLOR, prefs.customColor)
            putInt(KEY_PALETTE_STYLE, prefs.paletteStyle)
            putBoolean(KEY_BOTTOM_BAR_HAPTICS, prefs.bottomBarHaptics)
            flush()
        }
    } catch (_: Throwable) {
        // 桌面预览环境无法访问注册表时忽略持久化失败。
    }
}
