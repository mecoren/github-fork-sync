//! reMarkable 启发皮肤（存储 ID `remarkable`）的视觉令牌：纸直角 / 2pt、墨线、Light 排版。

use crate::tokens::{
    EmptyStateStyle, FontWeightToken, InvertedSurfaceStyle, MetricLayout, MotifTokens, NumberStyle,
    PageHeaderStyle, ShapeTokens, StatusSymbolStyle, TypographyTokens,
};

pub const SHAPE: ShapeTokens = ShapeTokens {
    // 纸不是卡片：直角或 2pt 圆角；按钮保留 4pt 纸切小圆角；分段无轨道无胶囊。
    panel_radius: 2.,
    control_radius: 4.,
    segment_track_radius: 0.,
    segment_pill_radius: 0.,
    chip_radius: 2.,
    row_icon_radius: 2.,
    menu_radius: 2.,
    menu_item_radius: 2.,
    table_radius: 0.,
    toast_radius: 2.,
    checkbox_radius: 1.,
    // 桌面批注页高度：让下方页缩略图表格仍露出至少 5–6 行。
    metrics_height: 196.,
    flat: true,
};

pub const MOTIF: MotifTokens = MotifTokens {
    // 墨水屏灰度：状态只用点、环、空心方的单色语言。
    status_symbol: StatusSymbolStyle::Monochrome,
    empty_state: EmptyStateStyle::Icon,
    metric_layout: MetricLayout::AnnotatedPage,
    number_style: NumberStyle::Text,
    inverted_surface: InvertedSurfaceStyle::None,
    page_header: PageHeaderStyle::Notebook,
};

pub const TYPOGRAPHY: TypographyTokens = TypographyTokens {
    // 大标题 Light，正文 Regular；不用 Medium / Semibold / Bold。
    page_title_size: 32.,
    page_title_weight: FontWeightToken::Light,
    detail_title_size: 26.,
    detail_title_weight: FontWeightToken::Light,
    detail_eyebrow: false,
    empty_title_size: 20.,
    empty_title_weight: FontWeightToken::Light,
    dialog_title_size: 20.,
    dialog_title_weight: FontWeightToken::Light,
};
