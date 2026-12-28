//! PlayStation 皮肤的形状 / 图形 / 字体令牌。
//!
//! 玻璃面 20pt 圆角、按钮与选中胶囊 999、全大写宽字距小标签、细而大的 30–32 Light 页名。

use crate::tokens::{
    EmptyStateStyle, FontWeightToken, InvertedSurfaceStyle, MetricLayout, MotifTokens, NumberStyle,
    PageHeaderStyle, ShapeTokens, StatusSymbolStyle, TypographyTokens,
};

pub const SHAPE: ShapeTokens = ShapeTokens {
    // 玻璃卡片 20pt；主按钮、分段、chip、菜单项与 Toast 全胶囊；图标块 12pt；无硬投影。
    panel_radius: 20.,
    control_radius: 999.,
    segment_track_radius: 999.,
    segment_pill_radius: 999.,
    chip_radius: 999.,
    row_icon_radius: 12.,
    menu_radius: 18.,
    menu_item_radius: 999.,
    table_radius: 20.,
    toast_radius: 999.,
    checkbox_radius: 999.,
    // 指标带 = 图标横排（Home Row）+ 紧凑英雄区（× 按键大数字 + 针状序列）。
    metrics_height: 256.,
    // 玻璃面靠半透明与受光细边分层，不使用卡片投影或渐变。
    flat: true,
};

pub const MOTIF: MotifTokens = MotifTokens {
    status_symbol: StatusSymbolStyle::Semantic,
    empty_state: EmptyStateStyle::Icon,
    metric_layout: MetricLayout::HomeRow,
    number_style: NumberStyle::Text,
    inverted_surface: InvertedSurfaceStyle::None,
    page_header: PageHeaderStyle::Console,
};

pub const TYPOGRAPHY: TypographyTokens = TypographyTokens {
    // 细而大的字：标题与数字一律 Light，不用粗体；仅极小标签用 Medium。
    page_title_size: 32.,
    page_title_weight: FontWeightToken::Light,
    detail_title_size: 32.,
    detail_title_weight: FontWeightToken::Light,
    detail_eyebrow: true,
    empty_title_size: 22.,
    empty_title_weight: FontWeightToken::Light,
    dialog_title_size: 22.,
    dialog_title_weight: FontWeightToken::Light,
};
