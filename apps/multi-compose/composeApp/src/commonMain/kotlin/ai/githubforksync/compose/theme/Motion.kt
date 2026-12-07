package ai.githubforksync.compose.theme

import androidx.compose.animation.core.CubicBezierEasing
import androidx.compose.animation.core.Easing

/** 与 `apps/desktop-gpui/src/theme.rs` 和 ui 组件相同的动效时长与曲线。 */
object GfsMotion {
    const val PAGE_ENTER_MS = 160
    const val NAV_INDICATOR_MS = 220
    const val DETAILS_MS = 200
    const val SEGMENT_MS = 250
    const val SPIN_360_MS = 620
    const val SPIN_60_MS = 420
    const val SWING_MS = 460
    const val NUDGE_MS = 420
    const val POP_MS = 320
    const val BLINK_MS = 240
    const val ENTER_MS = 260
    const val ORBIT_MS = 1200
    const val TOAST_MS = 5000

    val easeOut = CubicBezierEasing(0.1f, 0.9f, 0.2f, 1f)
    val easeEnter = CubicBezierEasing(0.33f, 1f, 0.68f, 1f)
    val easeMove = CubicBezierEasing(0.33f, 0f, 0.1f, 1f)
    val easeOutCubic: Easing = Easing { t -> easeOutCubic(t) }
}
