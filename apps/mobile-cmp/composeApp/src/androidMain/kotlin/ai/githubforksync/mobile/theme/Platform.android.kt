package ai.githubforksync.mobile.theme

import android.animation.ValueAnimator
import android.content.res.Configuration
import android.content.res.Resources
import android.os.Build

internal actual fun systemPrefersDark(): Boolean {
    val mode = Resources.getSystem().configuration.uiMode and Configuration.UI_MODE_NIGHT_MASK
    return mode == Configuration.UI_MODE_NIGHT_YES
}

internal actual fun prefersReducedMotion(): Boolean =
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
        !ValueAnimator.areAnimatorsEnabled()
    } else {
        false
    }
