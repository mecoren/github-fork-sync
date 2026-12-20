package ai.githubforksync.mobile.theme

import androidx.compose.ui.graphics.Color
import top.yukonga.miuix.kmp.theme.Colors
import top.yukonga.miuix.kmp.theme.lightColorScheme

/** 语义色板：强调色、页面底、卡片与文字全部取自 Miuix 原生主题色。 */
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

internal fun paletteFromMiuix(dark: Boolean, colors: Colors): GfsPalette {
    val success = if (dark) Color(0xFF30D158) else Color(0xFF34C759)
    val warning = if (dark) Color(0xFFFFD60A) else Color(0xFFFF9F0A)
    return GfsPalette(
        dark = dark,
        ink = colors.onSurface,
        muted = colors.onSurfaceVariantSummary,
        faint = colors.onSurfaceVariantActions,
        background = colors.surface,
        card = colors.surfaceContainer,
        cardHigh = colors.surfaceContainerHigh,
        cardSoft = colors.primary.copy(alpha = 0.12f),
        stroke = colors.dividerLine,
        strokeStrong = colors.outline,
        accent = colors.primary,
        onAccent = colors.onPrimary,
        success = success,
        warning = warning,
        danger = colors.error,
        onDanger = colors.onError,
        selectionTint = colors.primary.copy(alpha = if (dark) 0.20f else 0.10f),
        scrim = colors.windowDimming,
        chipTrack = colors.secondaryContainer,
        chipSelected = colors.surfaceContainer,
        chipSelectedText = colors.onSurface,
        iconTile = colors.primary.copy(alpha = if (dark) 0.22f else 0.12f),
    )
}

internal val DefaultGfsPalette: GfsPalette = paletteFromMiuix(false, lightColorScheme())
