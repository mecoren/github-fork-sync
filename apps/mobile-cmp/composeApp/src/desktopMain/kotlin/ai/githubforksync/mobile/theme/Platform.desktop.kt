@file:OptIn(androidx.compose.ui.text.ExperimentalTextApi::class)

package ai.githubforksync.mobile.theme

import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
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

@Composable
internal actual fun systemDarkTheme(): Boolean = remember { systemPrefersDark() }

internal actual fun prefersReducedMotion(): Boolean = false
