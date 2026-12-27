//! Amie-inspired 皮肤（存储 ID `amie`）的视觉令牌：暖白日历纸、16 圆角浮起卡、全胶囊按钮与事件块 10 圆角。

use crate::tokens::{
    EmptyStateStyle, FontWeightToken, InvertedSurfaceStyle, MetricLayout, MotifTokens, NumberStyle,
    PageHeaderStyle, ShapeTokens, StatusSymbolStyle, TypographyTokens,
};

pub const SHAPE: ShapeTokens = ShapeTokens {
    // 卡片 16、按钮/分段/标签/圆形勾选框全胶囊 999、事件块与菜单项 10（事件块左竖条随块圆角）。
    panel_radius: 16.,
    control_radius: 999.,
    segment_track_radius: 999.,
    segment_pill_radius: 999.,
    chip_radius: 999.,
    row_icon_radius: 10.,
    menu_radius: 16.,
    menu_item_radius: 10.,
    table_radius: 10.,
    toast_radius: 16.,
    checkbox_radius: 999.,
    // 周条 + 全天摘要横带高度：紧凑留白，把时间网格（≥6 个事件块）让给首屏。
    metrics_height: 68.,
    // 只有浮起物有柔影：Tab 胶囊与主卡 `black 6% y4 r16` + `black 4% y1 r2`。
    flat: false,
};

pub const MOTIF: MotifTokens = MotifTokens {
    status_symbol: StatusSymbolStyle::Semantic,
    empty_state: EmptyStateStyle::Icon,
    metric_layout: MetricLayout::AgendaBand,
    number_style: NumberStyle::Text,
    inverted_surface: InvertedSurfaceStyle::None,
    page_header: PageHeaderStyle::Agenda,
};

pub const TYPOGRAPHY: TypographyTokens = TypographyTokens {
    // 层级扁平：30 bold 页头 / 17 semibold 块标题 / 15 regular 正文 / 13 medium 次级 / 11 semibold 眉标。
    page_title_size: 30.,
    page_title_weight: FontWeightToken::Bold,
    detail_title_size: 22.,
    detail_title_weight: FontWeightToken::Semibold,
    detail_eyebrow: true,
    empty_title_size: 17.,
    empty_title_weight: FontWeightToken::Semibold,
    dialog_title_size: 20.,
    dialog_title_weight: FontWeightToken::Semibold,
};
