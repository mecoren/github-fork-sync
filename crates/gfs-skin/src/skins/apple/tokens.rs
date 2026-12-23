//! Apple-inspired「Liquid Glass」视觉令牌：空气底 + 近白内容卡片 + 墨色玻璃控制层。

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
    row_icon_radius: 10.,
    menu_radius: 20.,
    menu_item_radius: 12.,
    table_radius: 8.,
    toast_radius: 999.,
    checkbox_radius: 6.,
    metrics_height: 108.,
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
    page_title_size: 30.,
    page_title_weight: FontWeightToken::Bold,
    detail_title_size: 28.,
    detail_title_weight: FontWeightToken::Bold,
    detail_eyebrow: false,
    empty_title_size: 30.,
    empty_title_weight: FontWeightToken::Bold,
    dialog_title_size: 20.,
    dialog_title_weight: FontWeightToken::Bold,
};
