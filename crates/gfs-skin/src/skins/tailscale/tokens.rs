//! Tailscale 皮肤（存储 ID `tailscale`）的视觉令牌：暖白纸、白卡 10 圆角、控制台式下划线 Tab 与拓扑画布指标带。

use crate::tokens::{
    EmptyStateStyle, FontWeightToken, InvertedSurfaceStyle, MetricLayout, MotifTokens, NumberStyle,
    PageHeaderStyle, ShapeTokens, StatusSymbolStyle, TypographyTokens,
};

pub const SHAPE: ShapeTokens = ShapeTokens {
    // 卡片 10 圆角、1px edge 描边；按钮 8 圆角；标签胶囊 4 圆角；行图标 8 圆角。
    // 分段是控制台式下划线 Tab，没有轨道与胶囊。
    panel_radius: 10.,
    control_radius: 8.,
    segment_track_radius: 0.,
    segment_pill_radius: 0.,
    chip_radius: 4.,
    row_icon_radius: 8.,
    menu_radius: 10.,
    menu_item_radius: 6.,
    table_radius: 10.,
    toast_radius: 10.,
    checkbox_radius: 4.,
    // 指标带 = Hero 拓扑卡：面包屑 + 点阵画布（触发 → 仓库 → 近黑结果节点）+ why 原句与包条。
    metrics_height: 224.,
    // 纸面安静：卡片仅 1px edge 与 0 1 2 的 5% 轻影，无大投影、无玻璃、无渐变。
    flat: true,
};

pub const MOTIF: MotifTokens = MotifTokens {
    status_symbol: StatusSymbolStyle::Semantic,
    empty_state: EmptyStateStyle::Icon,
    metric_layout: MetricLayout::TopologyBand,
    number_style: NumberStyle::Text,
    inverted_surface: InvertedSurfaceStyle::None,
    page_header: PageHeaderStyle::Breadcrumb,
};

pub const TYPOGRAPHY: TypographyTokens = TypographyTokens {
    // Inter 的 Windows 替身：Display 30 Semibold；标题 17 Semibold；正文 15/22。
    page_title_size: 30.,
    page_title_weight: FontWeightToken::Semibold,
    detail_title_size: 22.,
    detail_title_weight: FontWeightToken::Semibold,
    detail_eyebrow: true,
    empty_title_size: 17.,
    empty_title_weight: FontWeightToken::Semibold,
    dialog_title_size: 17.,
    dialog_title_weight: FontWeightToken::Semibold,
};
