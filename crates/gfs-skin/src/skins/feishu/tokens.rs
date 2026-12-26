//! Feishu 皮肤（存储 ID `feishu`）的视觉令牌：白纸卡片、分级圆角与文档字。

use crate::tokens::{
    EmptyStateStyle, FontWeightToken, InvertedSurfaceStyle, MetricLayout, MotifTokens, NumberStyle,
    PageHeaderStyle, ShapeTokens, StatusSymbolStyle, TypographyTokens,
};

pub const SHAPE: ShapeTokens = ShapeTokens {
    // 卡片 12、标签 4、按钮 / 输入框 8、头像 / 图标 10、菜单 10。
    panel_radius: 12.,
    control_radius: 8.,
    segment_track_radius: 8.,
    segment_pill_radius: 6.,
    chip_radius: 4.,
    row_icon_radius: 10.,
    menu_radius: 10.,
    menu_item_radius: 6.,
    table_radius: 4.,
    toast_radius: 10.,
    checkbox_radius: 4.,
    metrics_height: 104.,
    flat: true,
};

pub const MOTIF: MotifTokens = MotifTokens {
    status_symbol: StatusSymbolStyle::Semantic,
    empty_state: EmptyStateStyle::Icon,
    metric_layout: MetricLayout::DocCards,
    number_style: NumberStyle::Text,
    inverted_surface: InvertedSurfaceStyle::None,
    page_header: PageHeaderStyle::Document,
};

pub const TYPOGRAPHY: TypographyTokens = TypographyTokens {
    // Doc H1 26/34 Semibold；H2 20/28 与 H3 16/24 按桌面密度收敛。
    page_title_size: 26.,
    page_title_weight: FontWeightToken::Semibold,
    detail_title_size: 18.,
    detail_title_weight: FontWeightToken::Semibold,
    detail_eyebrow: true,
    empty_title_size: 16.,
    empty_title_weight: FontWeightToken::Medium,
    dialog_title_size: 18.,
    dialog_title_weight: FontWeightToken::Semibold,
};
