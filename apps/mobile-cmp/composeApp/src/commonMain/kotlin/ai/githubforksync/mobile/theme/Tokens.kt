package ai.githubforksync.mobile.theme

import androidx.compose.ui.graphics.Color

/** 统一语义色板：Miuix 主题色与 SaltUI 颜色在此对齐后供自绘组件读取。 */
data class GfsPalette(
    val dark: Boolean,
    val ink: Color,
    val muted: Color,
    val faint: Color,
    val background: Color,
    val card: Color,
    val cardHigh: Color,
    val cardSoft: Color,
    val stroke: Color,
    val strokeStrong: Color,
    val accent: Color,
    val onAccent: Color,
    val success: Color,
    val warning: Color,
    val danger: Color,
    val onDanger: Color,
    val selectionTint: Color,
    val scrim: Color,
    val chipTrack: Color,
    val chipSelected: Color,
    val chipSelectedText: Color,
    val iconTile: Color,
)

fun GfsPalette.status(kind: String): Color = when (kind) {
    "behind" -> warning
    "ahead" -> accent
    "latest", "synced" -> success
    "problem" -> danger
    "checking" -> accent
    else -> faint
}
