//! Nomos 皮肤（存储 ID `nomos`）的视觉令牌：发丝线、0–2pt 控件圆角与细体排版。

use crate::tokens::{
    EmptyStateStyle, FontWeightToken, InvertedSurfaceStyle, MetricLayout, MotifTokens, NumberStyle,
    PageHeaderStyle, ShapeTokens, StatusSymbolStyle, TypographyTokens,
};

pub const SHAPE: ShapeTokens = ShapeTokens {
    // 表盘没有卡片圆角：控件只用 0–2pt 或完整胶囊/圆；图标按 22% 圆角（26px → 6）。
    panel_radius: 2.,
    control_radius: 999.,
    segment_track_radius: 0.,
    segment_pill_radius: 0.,
    chip_radius: 2.,
    row_icon_radius: 6.,
    menu_radius: 2.,
    menu_item_radius: 2.,
    table_radius: 0.,
    toast_radius: 2.,
    checkbox_radius: 1.,
    metrics_height: 236.,
    flat: true,
};

pub const MOTIF: MotifTokens = MotifTokens {
    // 红只做 ≤6pt 圆点；状态符号回到点 / 环 / 空心方的单色语言。
    status_symbol: StatusSymbolStyle::Monochrome,
    empty_state: EmptyStateStyle::Icon,
    metric_layout: MetricLayout::DialBand,
    number_style: NumberStyle::Text,
    inverted_surface: InvertedSurfaceStyle::None,
    page_header: PageHeaderStyle::Dial,
};

pub const TYPOGRAPHY: TypographyTokens = TypographyTokens {
    // 细而不弱：页名 34 Light、详情 24 Light、对话框 20 Light，整页最粗只到 Medium。
    page_title_size: 34.,
    page_title_weight: FontWeightToken::Light,
    detail_title_size: 24.,
    detail_title_weight: FontWeightToken::Light,
    detail_eyebrow: true,
    empty_title_size: 18.,
    empty_title_weight: FontWeightToken::Light,
    dialog_title_size: 20.,
    dialog_title_weight: FontWeightToken::Light,
};
