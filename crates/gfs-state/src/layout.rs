//! 各端共享的视觉布局常量（GPUI 为基准）。
//!
//! 状态机用它推算表格可用宽度、名称列宽与详情栏宽度上下限；各 UI 端直接
//! re-export 这些常量做渲染，避免每个端各复制一份字面量导致漂移。

/// 标题栏高度。
pub const TITLEBAR_HEIGHT: f32 = 48.;
/// 侧边导航展开时的宽度。
pub const NAV_WIDTH: f32 = 184.;
/// 侧边导航收起成图标栏时的宽度。
pub const NAV_RAIL: f32 = 48.;
/// 页面内容四周的内边距。
pub const PAGE_PADDING: f32 = 12.;
/// 卡片圆角。
pub const CARD_RADIUS: f32 = 8.;
/// 表格行高。
pub const ROW_HEIGHT: f32 = 30.;
/// 表格表头高度。
pub const HEADER_HEIGHT: f32 = 52.;
/// 状态栏高度（设计基准；实际渲染由内边距推导，用 [`status_bar_height`]）。
pub const STATUS_HEIGHT: f32 = 30.;
/// 分段控件显示完整标签、计数与图标的最小表格宽度（按字号缩放）。
pub const SEGMENT_FULL_WIDTH: f32 = 940.;
/// 分段控件保留标签、隐藏计数的最小表格宽度（按字号缩放）。
pub const SEGMENT_WITHOUT_COUNTS_WIDTH: f32 = 700.;
/// 指标带高度。
pub const METRICS_HEIGHT: f32 = 78.;
/// 正文字号。
pub const BASE_FONT: f32 = 13.;
/// 列表页工具栏高度。
pub const TOOLBAR_HEIGHT: f32 = 48.;
/// 标题栏窗口按钮宽度。
pub const CAPTION_WIDTH: f32 = 46.;
/// 标题栏窗口按钮高度。
pub const CAPTION_HEIGHT: f32 = 32.;
/// 导航项高度。
pub const NAV_ITEM_HEIGHT: f32 = 36.;
/// 导航项间距。
pub const NAV_ITEM_GAP: f32 = 4.;
/// 默认行高倍数（GPUI 的 line-height 1.4）。
pub const LINE_HEIGHT: f32 = 1.4;
/// 详情栏的默认宽度。
pub const DETAILS_WIDTH: f32 = 348.;
/// 详情栏允许的最小宽度。
pub const DETAILS_MIN_WIDTH: f32 = 300.;
/// 详情栏允许的最大宽度。
pub const DETAILS_MAX_WIDTH: f32 = 560.;
/// 表格最左侧选择列的宽度（固定，不可拖动）。
pub const SELECT_WIDTH: f32 = 36.;
/// 名称列的默认宽度。
pub const DEFAULT_NAME_WIDTH: f32 = 280.;
/// 名称列的最小宽度。
pub const NAME_MIN_WIDTH: f32 = 180.;
/// 名称列的最大宽度。
pub const NAME_MAX_WIDTH: f32 = 900.;
/// 表格单元格左右两侧的内边距。
pub const CELL_PADDING: f32 = 10.;

/// 状态栏实际高度：12px 正文行高（1.4）加上下内边距 6+8，随字号缩放。
///
/// GPUI 的状态栏没有固定高度，由内容撑开；各端排版表格可用高度时必须用同一公式，
/// 否则 110%/125% 字号下页面与表格会差出若干像素。
pub fn status_bar_height(font_scale: f32) -> f32 {
    14. + 12. * LINE_HEIGHT * font_scale.max(0.01)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_bar_height_matches_gpui_padding_and_line_box() {
        assert!((status_bar_height(1.) - 30.8).abs() < 1e-4);
        assert!((status_bar_height(1.25) - 35.).abs() < 1e-4);
    }

    #[test]
    fn segment_thresholds_keep_expected_order() {
        const { assert!(SEGMENT_WITHOUT_COUNTS_WIDTH < SEGMENT_FULL_WIDTH) };
    }
}
