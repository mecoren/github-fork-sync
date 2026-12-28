//! Procreate 皮肤（存储 ID `procreate`）的视觉令牌：13pt 浮出面板、6pt 画布、8pt 行图标与绘图板指标带。

use crate::tokens::{
    EmptyStateStyle, FontWeightToken, InvertedSurfaceStyle, MetricLayout, MotifTokens, NumberStyle,
    PageHeaderStyle, ShapeTokens, StatusSymbolStyle, TypographyTokens,
};

pub const SHAPE: ShapeTokens = ShapeTokens {
    // 浮出面板 13pt、画布 6pt（由 GPUI 画布原语固定）；行图标 / 工具键 8pt；勾选框 4pt。
    panel_radius: 13.,
    control_radius: 8.,
    segment_track_radius: 6.,
    segment_pill_radius: 6.,
    chip_radius: 6.,
    row_icon_radius: 8.,
    menu_radius: 13.,
    menu_item_radius: 8.,
    table_radius: 13.,
    toast_radius: 13.,
    checkbox_radius: 4.,
    // 指标带 = 左侧绘图板画布 + 右侧 3 行笔刷库列表（同一高度，桌面适配）。
    metrics_height: 252.,
    flat: true,
};

pub const MOTIF: MotifTokens = MotifTokens {
    // 状态语义保留小面积色点，主体仍是炭灰与唯一选中蓝。
    status_symbol: StatusSymbolStyle::Semantic,
    empty_state: EmptyStateStyle::Icon,
    metric_layout: MetricLayout::BrushBoard,
    number_style: NumberStyle::Text,
    inverted_surface: InvertedSurfaceStyle::None,
    page_header: PageHeaderStyle::Gallery,
};

pub const TYPOGRAPHY: TypographyTokens = TypographyTokens {
    // 系统字气质：页标题 22 semibold、详情名 28 bold、面板 / 对话框标题 15 semibold；
    // 大字只给数字与 28pt 详情名。
    page_title_size: 22.,
    page_title_weight: FontWeightToken::Semibold,
    detail_title_size: 28.,
    detail_title_weight: FontWeightToken::Bold,
    detail_eyebrow: false,
    empty_title_size: 16.,
    empty_title_weight: FontWeightToken::Semibold,
    dialog_title_size: 15.,
    dialog_title_weight: FontWeightToken::Semibold,
};
