//! IKEA 皮肤（存储 ID `ikea`）的视觉令牌：直角物件、胶囊按钮 / chip / 输入框与大号粗体排版。

use crate::tokens::{
    EmptyStateStyle, FontWeightToken, InvertedSurfaceStyle, MetricLayout, MotifTokens, NumberStyle,
    PageHeaderStyle, ShapeTokens, StatusSymbolStyle, TypographyTokens,
};

pub const SHAPE: ShapeTokens = ShapeTokens {
    // 价签、吊牌、说明书、便签与图标底全部 0 圆角；只有按钮、chip、输入框是完整胶囊。
    panel_radius: 0.,
    control_radius: 999.,
    segment_track_radius: 999.,
    segment_pill_radius: 999.,
    chip_radius: 999.,
    row_icon_radius: 0.,
    menu_radius: 0.,
    menu_item_radius: 0.,
    table_radius: 0.,
    toast_radius: 0.,
    checkbox_radius: 0.,
    metrics_height: 190.,
    flat: true,
};

pub const MOTIF: MotifTokens = MotifTokens {
    // 红色只做「新品 / 落后」小字与状态符号；数据高亮交给动作蓝。
    status_symbol: StatusSymbolStyle::Semantic,
    empty_state: EmptyStateStyle::Icon,
    metric_layout: MetricLayout::PriceTag,
    number_style: NumberStyle::Text,
    inverted_surface: InvertedSurfaceStyle::None,
    page_header: PageHeaderStyle::Headline,
};

pub const TYPOGRAPHY: TypographyTokens = TypographyTokens {
    // 门店大标题：字号悬殊、粗体品名，中文标题 Heavy/Bold。
    page_title_size: 34.,
    page_title_weight: FontWeightToken::Bold,
    detail_title_size: 26.,
    detail_title_weight: FontWeightToken::Bold,
    detail_eyebrow: true,
    empty_title_size: 20.,
    empty_title_weight: FontWeightToken::Bold,
    dialog_title_size: 22.,
    dialog_title_weight: FontWeightToken::Bold,
};
