//! Nothing 皮肤（存储 ID `nothing`）的视觉令牌。

use crate::tokens::{
    EmptyStateStyle, FontWeightToken, InvertedSurfaceStyle, MetricLayout, MotifTokens, NumberStyle,
    PageHeaderStyle, ShapeTokens, StatusSymbolStyle, TypographyTokens,
};

pub const SHAPE: ShapeTokens = ShapeTokens {
    panel_radius: 26.,
    control_radius: 999.,
    segment_track_radius: 999.,
    segment_pill_radius: 999.,
    chip_radius: 999.,
    row_icon_radius: 999.,
    menu_radius: 16.,
    menu_item_radius: 8.,
    table_radius: 4.,
    toast_radius: 999.,
    checkbox_radius: 4.,
    metrics_height: 116.,
    flat: true,
};

pub const MOTIF: MotifTokens = MotifTokens {
    status_symbol: StatusSymbolStyle::Monochrome,
    empty_state: EmptyStateStyle::DotDisc,
    metric_layout: MetricLayout::WidgetTiles,
    number_style: NumberStyle::DotMatrix,
    inverted_surface: InvertedSurfaceStyle::Paper,
    page_header: PageHeaderStyle::Labeled,
};

pub const TYPOGRAPHY: TypographyTokens = TypographyTokens {
    page_title_size: 28.,
    page_title_weight: FontWeightToken::Light,
    detail_title_size: 20.,
    detail_title_weight: FontWeightToken::Light,
    detail_eyebrow: true,
    empty_title_size: 22.,
    empty_title_weight: FontWeightToken::Light,
    dialog_title_size: 20.,
    dialog_title_weight: FontWeightToken::Light,
};
