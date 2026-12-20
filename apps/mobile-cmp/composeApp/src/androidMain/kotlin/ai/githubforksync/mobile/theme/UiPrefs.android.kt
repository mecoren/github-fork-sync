package ai.githubforksync.mobile.theme

import android.content.Context
import ai.githubforksync.mobile.platform.AndroidPlatformContext

private const val PREFS_NAME = "gfs_ui_prefs"
private const val KEY_DYNAMIC_COLOR = "dynamic_color"
private const val KEY_PURE_BLACK = "pure_black"
private const val KEY_THEME_COLOR = "theme_color"
private const val KEY_CUSTOM_COLOR = "custom_color"
private const val KEY_PALETTE_STYLE = "palette_style"
private const val KEY_BOTTOM_BAR_HAPTICS = "bottom_bar_haptics"

private fun prefs(): android.content.SharedPreferences? =
    AndroidPlatformContext.application?.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)

actual fun loadUiPrefs(): UiPrefs {
    val storage = prefs() ?: return UiPrefs()
    return UiPrefs(
        dynamicColor = storage.getBoolean(KEY_DYNAMIC_COLOR, false),
        pureBlack = storage.getBoolean(KEY_PURE_BLACK, false),
        themeColor = storage.getInt(KEY_THEME_COLOR, 0),
        customColor = storage.getLong(KEY_CUSTOM_COLOR, 0L),
        paletteStyle = storage.getInt(KEY_PALETTE_STYLE, 0),
        bottomBarHaptics = storage.getBoolean(KEY_BOTTOM_BAR_HAPTICS, false),
    )
}

actual fun saveUiPrefs(prefs: UiPrefs) {
    val storage = prefs() ?: return
    storage.edit()
        .putBoolean(KEY_DYNAMIC_COLOR, prefs.dynamicColor)
        .putBoolean(KEY_PURE_BLACK, prefs.pureBlack)
        .putInt(KEY_THEME_COLOR, prefs.themeColor)
        .putLong(KEY_CUSTOM_COLOR, prefs.customColor)
        .putInt(KEY_PALETTE_STYLE, prefs.paletteStyle)
        .putBoolean(KEY_BOTTOM_BAR_HAPTICS, prefs.bottomBarHaptics)
        .apply()
}
