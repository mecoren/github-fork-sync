package ai.githubforksync.mobile.theme

import androidx.compose.animation.core.CubicBezierEasing
import androidx.compose.animation.core.Easing
import androidx.compose.animation.core.LinearEasing

/** Miuix 原生动效节奏为主，保留 Flutter/GPUI 的关键时长以便对齐状态反馈。 */
object GfsMotion {
    const val PAGE_ENTER_MS = 180
    const val DETAILS_MS = 240
    const val SEGMENT_MS = 220
    const val SHEET_MS = 260
    const val ORBIT_MS = 1200
    const val TOAST_MS = 5000

    val easeMove = CubicBezierEasing(0.33f, 0f, 0.1f, 1f)
    val easeOut = CubicBezierEasing(0.1f, 0.9f, 0.2f, 1f)
    val orbitEasing: Easing = LinearEasing
}
