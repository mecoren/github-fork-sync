@file:OptIn(androidx.compose.ui.text.ExperimentalTextApi::class)

package ai.githubforksync.mobile.theme

import com.sun.jna.platform.win32.Advapi32Util
import com.sun.jna.platform.win32.WinReg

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
