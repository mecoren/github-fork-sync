package ai.githubforksync.mobile.theme

import android.content.res.Configuration
import android.content.res.Resources
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.runtime.Composable

internal actual fun systemPrefersDark(): Boolean {
    val mode = Resources.getSystem().configuration.uiMode and Configuration.UI_MODE_NIGHT_MASK
    return mode == Configuration.UI_MODE_NIGHT_YES
}

@Composable
internal actual fun systemDarkTheme(): Boolean = isSystemInDarkTheme()
