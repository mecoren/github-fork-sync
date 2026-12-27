//! Playdate 启发皮肤（存储 ID `playdate`）的视觉令牌：8pt 屏圆角 / 4pt 反白条 / 2pt 线稿与像素字。
//!
//! 规范只有一套浅色（明黄机身 + 反射屏）；暗色按规范「关机态」处理：机身变暗、屏不变
//! （反射屏本来就不发光），因此 `screen` / `pixel` 两色在亮暗两套里完全一致。

use crate::tokens::{
    EmptyStateStyle, FontWeightToken, InvertedSurfaceStyle, MetricLayout, MotifTokens, NumberStyle,
    PageHeaderStyle, ShapeTokens, StatusSymbolStyle, TypographyTokens,
};

pub const SHAPE: ShapeTokens = ShapeTokens {
    // 屏 8pt 圆角；反白选中与菜单行 4pt；键帽 8pt；全平，阴影只用抖动硬投影，不用模糊。
    panel_radius: 8.,
    control_radius: 8.,
    segment_track_radius: 8.,
    segment_pill_radius: 4.,
    chip_radius: 4.,
    row_icon_radius: 4.,
    menu_radius: 8.,
    menu_item_radius: 4.,
    table_radius: 8.,
    toast_radius: 8.,
    checkbox_radius: 2.,
    // 桌面状态屏高度：反白状态条 + 像素柱图 + 列表入口。
    metrics_height: 188.,
    flat: true,
};

pub const MOTIF: MotifTokens = MotifTokens {
    // 屏内 1-bit：状态用像素黑 / 抖动的单色语言，不出现第三色相。
    status_symbol: StatusSymbolStyle::Monochrome,
    empty_state: EmptyStateStyle::Icon,
    metric_layout: MetricLayout::PixelBoard,
    number_style: NumberStyle::Pixel,
    inverted_surface: InvertedSurfaceStyle::None,
    page_header: PageHeaderStyle::Handheld,
};

pub const TYPOGRAPHY: TypographyTokens = TypographyTokens {
    // 中文只用 Semibold / Regular；屏内不出现 Light / Thin（1-bit 画不出细线）。
    page_title_size: 30.,
    page_title_weight: FontWeightToken::Semibold,
    detail_title_size: 24.,
    detail_title_weight: FontWeightToken::Semibold,
    detail_eyebrow: false,
    empty_title_size: 22.,
    empty_title_weight: FontWeightToken::Semibold,
    dialog_title_size: 22.,
    dialog_title_weight: FontWeightToken::Semibold,
};
