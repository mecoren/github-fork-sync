//! Teenage Engineering 皮肤（存储 ID `teenage`）的视觉令牌：12/8/10 圆角、不见粗体的细字与点阵屏。

use crate::tokens::{
    EmptyStateStyle, FontWeightToken, InvertedSurfaceStyle, MetricLayout, MotifTokens, NumberStyle,
    PageHeaderStyle, ShapeTokens, StatusSymbolStyle, TypographyTokens,
};

pub const SHAPE: ShapeTokens = ShapeTokens {
    // tile 12、按键 8、屏幕 10、应用图标 8；全平，无胶囊大按钮。
    panel_radius: 12.,
    control_radius: 8.,
    segment_track_radius: 8.,
    segment_pill_radius: 6.,
    chip_radius: 4.,
    row_icon_radius: 8.,
    menu_radius: 10.,
    menu_item_radius: 6.,
    table_radius: 12.,
    toast_radius: 10.,
    checkbox_radius: 4.,
    metrics_height: 158.,
    flat: true,
};

pub const MOTIF: MotifTokens = MotifTokens {
    status_symbol: StatusSymbolStyle::Semantic,
    empty_state: EmptyStateStyle::Icon,
    metric_layout: MetricLayout::ScreenBoard,
    number_style: NumberStyle::Text,
    inverted_surface: InvertedSurfaceStyle::None,
    page_header: PageHeaderStyle::Model,
};

pub const TYPOGRAPHY: TypographyTokens = TypographyTokens {
    // 只用 Thin / Light，不出现 Medium / Semibold / Bold。
    page_title_size: 34.,
    page_title_weight: FontWeightToken::Thin,
    detail_title_size: 22.,
    detail_title_weight: FontWeightToken::Light,
    detail_eyebrow: true,
    empty_title_size: 22.,
    empty_title_weight: FontWeightToken::Light,
    dialog_title_size: 22.,
    dialog_title_weight: FontWeightToken::Light,
};
