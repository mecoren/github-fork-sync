//! Figma 皮肤（存储 ID `figma`）的视觉令牌：画布 + 检查器结构。

use crate::tokens::{
    EmptyStateStyle, FontWeightToken, InvertedSurfaceStyle, MetricLayout, MotifTokens, NumberStyle,
    PageHeaderStyle, ShapeTokens, StatusSymbolStyle, TypographyTokens,
};

pub const SHAPE: ShapeTokens = ShapeTokens {
    panel_radius: 16.,
    control_radius: 999.,
    segment_track_radius: 8.,
    segment_pill_radius: 6.,
    chip_radius: 5.,
    row_icon_radius: 5.,
    menu_radius: 12.,
    menu_item_radius: 5.,
    table_radius: 4.,
    toast_radius: 16.,
    checkbox_radius: 4.,
    metrics_height: 174.,
    flat: false,
};

pub const MOTIF: MotifTokens = MotifTokens {
    status_symbol: StatusSymbolStyle::Semantic,
    empty_state: EmptyStateStyle::Icon,
    metric_layout: MetricLayout::CanvasBand,
    number_style: NumberStyle::Text,
    inverted_surface: InvertedSurfaceStyle::None,
    page_header: PageHeaderStyle::Labeled,
};

pub const TYPOGRAPHY: TypographyTokens = TypographyTokens {
    page_title_size: 34.,
    page_title_weight: FontWeightToken::Light,
    detail_title_size: 20.,
    detail_title_weight: FontWeightToken::Normal,
    detail_eyebrow: true,
    empty_title_size: 15.,
    empty_title_weight: FontWeightToken::Medium,
    dialog_title_size: 15.,
    dialog_title_weight: FontWeightToken::Medium,
};
