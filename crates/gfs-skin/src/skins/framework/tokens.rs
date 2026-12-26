//! Framework 皮肤（存储 ID `framework`）的视觉令牌：冷白工程纸、分级圆角与工程字。

use crate::tokens::{
    EmptyStateStyle, FontWeightToken, InvertedSurfaceStyle, MetricLayout, MotifTokens, NumberStyle,
    PageHeaderStyle, ShapeTokens, StatusSymbolStyle, TypographyTokens,
};

pub const SHAPE: ShapeTokens = ShapeTokens {
    // 图纸面板 12、槽位 6、标签 4、模块 6-8、按钮与螺丝 999。
    panel_radius: 12.,
    control_radius: 999.,
    segment_track_radius: 6.,
    segment_pill_radius: 4.,
    chip_radius: 4.,
    row_icon_radius: 6.,
    menu_radius: 8.,
    menu_item_radius: 4.,
    table_radius: 4.,
    toast_radius: 8.,
    checkbox_radius: 4.,
    metrics_height: 140.,
    flat: true,
};

pub const MOTIF: MotifTokens = MotifTokens {
    status_symbol: StatusSymbolStyle::Semantic,
    empty_state: EmptyStateStyle::Icon,
    metric_layout: MetricLayout::SlotStrip,
    number_style: NumberStyle::Text,
    inverted_surface: InvertedSurfaceStyle::None,
    page_header: PageHeaderStyle::Labeled,
};

pub const TYPOGRAPHY: TypographyTokens = TypographyTokens {
    page_title_size: 28.,
    page_title_weight: FontWeightToken::Semibold,
    detail_title_size: 17.,
    detail_title_weight: FontWeightToken::Semibold,
    detail_eyebrow: true,
    empty_title_size: 17.,
    empty_title_weight: FontWeightToken::Semibold,
    dialog_title_size: 17.,
    dialog_title_weight: FontWeightToken::Semibold,
};
