//! Monzo 皮肤（存储 ID `monzo`）的视觉令牌：圆角白卡、胶囊控件、正圆头像与珊瑚实物卡指标带。

use crate::tokens::{
    EmptyStateStyle, FontWeightToken, InvertedSurfaceStyle, MetricLayout, MotifTokens, NumberStyle,
    PageHeaderStyle, ShapeTokens, StatusSymbolStyle, TypographyTokens,
};

pub const SHAPE: ShapeTokens = ShapeTokens {
    // 卡片 22pt、珊瑚卡自身 20pt（由 GPUI 组件固定）；按钮、分段、chip、输入框全胶囊；
    // 行图标与勾选框都是正圆，没有直角。
    panel_radius: 22.,
    control_radius: 999.,
    segment_track_radius: 999.,
    segment_pill_radius: 999.,
    chip_radius: 999.,
    row_icon_radius: 999.,
    menu_radius: 22.,
    menu_item_radius: 12.,
    table_radius: 22.,
    toast_radius: 18.,
    checkbox_radius: 999.,
    // 指标带 = 高 248 的 1.586:1 珊瑚卡 + 右侧定高 136 Pots 与 96 汇总卡（136+16+96=248）。
    metrics_height: 248.,
    // 白卡不加阴影也不加硬框；只有珊瑚实物卡与浮层自带柔影。
    flat: true,
};

pub const MOTIF: MotifTokens = MotifTokens {
    status_symbol: StatusSymbolStyle::Semantic,
    empty_state: EmptyStateStyle::Icon,
    metric_layout: MetricLayout::CoralLedger,
    number_style: NumberStyle::Text,
    inverted_surface: InvertedSurfaceStyle::None,
    page_header: PageHeaderStyle::Ledger,
};

pub const TYPOGRAPHY: TypographyTokens = TypographyTokens {
    // 温暖粗体展示字：中文苹方 Heavy 28–34 的 Windows 替身（Segoe UI Variable Display Bold + 雅黑回退）。
    page_title_size: 32.,
    page_title_weight: FontWeightToken::Bold,
    detail_title_size: 28.,
    detail_title_weight: FontWeightToken::Bold,
    detail_eyebrow: true,
    empty_title_size: 20.,
    empty_title_weight: FontWeightToken::Bold,
    dialog_title_size: 22.,
    dialog_title_weight: FontWeightToken::Bold,
};
