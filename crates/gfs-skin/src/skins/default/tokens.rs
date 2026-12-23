//! 默认皮肤的视觉令牌（Linear 风格）。

use crate::tokens::{
    EmptyStateStyle, FontWeightToken, InvertedSurfaceStyle, MetricLayout, MotifTokens, NumberStyle,
    PageHeaderStyle, ShapeTokens, StatusSymbolStyle, TypographyTokens,
};

pub const SHAPE: ShapeTokens = ShapeTokens {
    panel_radius: 14.,
    control_radius: 8.,
    segment_track_radius: 9.,
    segment_pill_radius: 7.,
    chip_radius: 6.,
    row_icon_radius: 7.,
    menu_radius: 12.,
    menu_item_radius: 6.,
    table_radius: 6.,
    toast_radius: 12.,
    checkbox_radius: 4.,
    metrics_height: 96.,
    flat: false,
};

pub const MOTIF: MotifTokens = MotifTokens {
    status_symbol: StatusSymbolStyle::Semantic,
    empty_state: EmptyStateStyle::Icon,
    metric_layout: MetricLayout::InlinePanel,
    number_style: NumberStyle::Text,
    inverted_surface: InvertedSurfaceStyle::None,
    page_header: PageHeaderStyle::Plain,
};

pub const TYPOGRAPHY: TypographyTokens = TypographyTokens {
    page_title_size: 26.,
    page_title_weight: FontWeightToken::Normal,
    detail_title_size: 16.,
    detail_title_weight: FontWeightToken::Normal,
    detail_eyebrow: false,
    empty_title_size: 14.5,
    empty_title_weight: FontWeightToken::Normal,
    dialog_title_size: 15.,
    dialog_title_weight: FontWeightToken::Normal,
};
