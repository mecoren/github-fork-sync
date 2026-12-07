@file:OptIn(androidx.compose.ui.text.ExperimentalTextApi::class)

package ai.githubforksync.compose.theme

import androidx.compose.ui.text.font.FontFamily
import com.sun.jna.platform.win32.Advapi32Util
import com.sun.jna.platform.win32.WinReg

internal actual fun gfsSansFamily(): FontFamily = FontFamily("Segoe UI Variable Text")

internal actual fun gfsDisplayFamily(): FontFamily = FontFamily("Segoe UI Variable Display")

internal actual fun gfsMonoFamily(): FontFamily = FontFamily("Cascadia Mono")

internal actual fun systemPrefersDark(): Boolean = try {
    Advapi32Util.registryGetIntValue(
        WinReg.HKEY_CURRENT_USER,
        "Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize",
        "AppsUseLightTheme",
    ) == 0
} catch (_: Throwable) {
    false
}

internal actual fun prefersReducedMotion(): Boolean = false
