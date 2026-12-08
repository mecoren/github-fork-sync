package ai.githubforksync.compose.theme

import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

/** 与 `apps/desktop-gpui/src/theme.rs`、`crates/gfs-state/src/layout.rs` 同源的尺寸。 */
object GfsMetrics {
    const val TITLEBAR_HEIGHT = 48f
    const val NAV_WIDTH = 184f
    const val NAV_RAIL = 48f
    const val NAV_ITEM_HEIGHT = 36f
    const val NAV_INDICATOR_WIDTH = 3f
    const val NAV_INDICATOR_HEIGHT = 16f
    const val DETAILS_WIDTH = 348f
    const val DETAILS_MIN = 300f
    const val DETAILS_MAX = 560f
    /** 与 gfs-state 的 `status_bar_height` 同一公式：14 + 12×1.4×scale。 */
    fun statusBarHeight(fontScale: Float): Dp =
        (14f + 12f * 1.4f * fontScale.coerceAtLeast(0.01f)).dp
    const val PAGE_PADDING = 24f
    const val CARD_RADIUS = 8f
    const val ROW_HEIGHT = 36f
    const val HEADER_HEIGHT = 56f
    const val METRICS_HEIGHT = 78f
    const val PAGE_HEADER_HEIGHT = 48f
    const val TOOLBAR_HEIGHT = 48f
    const val BASE_FONT = 13f
    const val SELECT_WIDTH = 36f
    const val DEFAULT_NAME_WIDTH = 280f
    const val NAME_MIN_WIDTH = 180f
    const val NAME_MAX_WIDTH = 900f
    const val CELL_PADDING = 10f
    const val CAPTION_WIDTH = 46f
    const val CAPTION_HEIGHT = 32f
    const val SEARCH_HEIGHT = 32f
    const val DIALOG_WIDTH = 440f
    const val TOAST_WIDTH = 360f
    const val TOAST_RIGHT = 20f
    const val TOAST_BOTTOM = 42f
    const val MENU_WIDTH = 250f
    const val MENU_ROW_HEIGHT = 30f
    const val MENU_PADDING = 4f
    const val SEGMENT_FULL_WIDTH = 940f
    const val SEGMENT_WITHOUT_COUNTS_WIDTH = 700f
    const val COMPACT_ACTIONS_WIDTH = 980f
    const val SCROLLBAR_TRACK = 10f
    const val SCROLLBAR_THUMB = 4f
    const val SCROLLBAR_THUMB_HOVER = 6f
    const val SCROLLBAR_MIN_LENGTH = 17f
}
