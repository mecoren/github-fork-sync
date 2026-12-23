//! 皮肤定义：色板、形状令牌与图形策略。
//!
//! 皮肤只描述视觉，不参与状态机与布局计算。`Default` 的色板仍由
//! `resources/theme.json` 提供；`Mono` 色板与 `apps/multi-nsh` 已落地的
//! Nothing-inspired 令牌保持数值一致（仅借鉴设计语言，不建立应用间依赖）。

use gfs_settings::SkinPref;

pub type SkinId = SkinPref;

/// 可换肤的形状令牌。所有字段都是视觉值，不参与 `gfs-state` 的宽高计算。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShapeTokens {
    /// 数据面板、详情栏、对话框、设置分组。
    pub panel_radius: f32,
    /// 按钮、输入框、浏览器选择、分段轨道。
    pub control_radius: f32,
    /// 分段控件轨道与选中滑块。
    pub segment_track_radius: f32,
    pub segment_pill_radius: f32,
    /// 属性 chip、标签、Token 当前徽标。
    pub chip_radius: f32,
    /// 列表行左侧图标块。
    pub row_icon_radius: f32,
    /// 令牌菜单、表头/行右键菜单、子菜单容器。
    pub menu_radius: f32,
    /// 菜单项与子菜单项。
    pub menu_item_radius: f32,
    /// 表格表头命中层与数据行。
    pub table_radius: f32,
    /// Toast 胶囊。
    pub toast_radius: f32,
    /// 16px 复选框。
    pub checkbox_radius: f32,
    /// 概览指标区高度。
    pub metrics_height: f32,
    /// 是否禁用投影（自绘浮层与 GPUI Kit 主题都遵守）。
    pub flat: bool,
}

/// 默认皮肤：与当前 Linear 风格逐项一致。
pub const DEFAULT_SHAPE: ShapeTokens = ShapeTokens {
    panel_radius: 14.,
    control_radius: 8.,
    segment_track_radius: 9.,
    segment_pill_radius: 7.,
    chip_radius: 6.,
    row_icon_radius: 7.,
    menu_radius: 12.,
    menu_item_radius: 6.,
    table_radius: 6.,
    toast_radius: 12.,
    checkbox_radius: 4.,
    metrics_height: 96.,
    flat: false,
};

/// 单色皮肤：26px widget、999px 胶囊、无阴影。
pub const MONO_SHAPE: ShapeTokens = ShapeTokens {
    panel_radius: 26.,
    control_radius: 999.,
    segment_track_radius: 999.,
    segment_pill_radius: 999.,
    chip_radius: 999.,
    row_icon_radius: 999.,
    menu_radius: 16.,
    menu_item_radius: 8.,
    table_radius: 4.,
    toast_radius: 999.,
    checkbox_radius: 4.,
    metrics_height: 116.,
    flat: true,
};

impl Default for ShapeTokens {
    fn default() -> Self {
        DEFAULT_SHAPE
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatusSymbolStyle {
    /// 默认皮肤的彩色语义状态符号。
    Semantic,
    /// 单色点/环/描边方块状态符号。
    Monochrome,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EmptyStateStyle {
    Icon,
    DotDisc,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MetricLayout {
    InlinePanel,
    WidgetTiles,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NumberStyle {
    Text,
    DotMatrix,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InvertedSurfaceStyle {
    None,
    Paper,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PageHeaderStyle {
    /// 默认皮肤：仅标题与元信息。
    Plain,
    /// 单色皮肤：等宽英文眉题 + 标题 + `( N )` 计数。
    Labeled,
}

/// 图形策略：组件层按这些稳定枚举选择绘制方式，页面不判断皮肤 ID。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MotifTokens {
    pub status_symbol: StatusSymbolStyle,
    pub empty_state: EmptyStateStyle,
    pub metric_layout: MetricLayout,
    pub number_style: NumberStyle,
    pub inverted_surface: InvertedSurfaceStyle,
    pub page_header: PageHeaderStyle,
}

pub const DEFAULT_MOTIFS: MotifTokens = MotifTokens {
    status_symbol: StatusSymbolStyle::Semantic,
    empty_state: EmptyStateStyle::Icon,
    metric_layout: MetricLayout::InlinePanel,
    number_style: NumberStyle::Text,
    inverted_surface: InvertedSurfaceStyle::None,
    page_header: PageHeaderStyle::Plain,
};

pub const MONO_MOTIFS: MotifTokens = MotifTokens {
    status_symbol: StatusSymbolStyle::Monochrome,
    empty_state: EmptyStateStyle::DotDisc,
    metric_layout: MetricLayout::WidgetTiles,
    number_style: NumberStyle::DotMatrix,
    inverted_surface: InvertedSurfaceStyle::Paper,
    page_header: PageHeaderStyle::Labeled,
};

impl Default for MotifTokens {
    fn default() -> Self {
        DEFAULT_MOTIFS
    }
}

pub const fn shape(skin: SkinId) -> ShapeTokens {
    match skin {
        SkinPref::Default => DEFAULT_SHAPE,
        SkinPref::Mono => MONO_SHAPE,
    }
}

pub const fn motifs(skin: SkinId) -> MotifTokens {
    match skin {
        SkinPref::Default => DEFAULT_MOTIFS,
        SkinPref::Mono => MONO_MOTIFS,
    }
}

/// 单色皮肤的十六进制色值；解析交给 `theme::parse_css_color`。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MonoColors {
    pub canvas: &'static str,
    pub tile: &'static str,
    pub tile2: &'static str,
    pub rule: &'static str,
    pub ink: &'static str,
    pub ink2: &'static str,
    pub ink3: &'static str,
    pub dot_off: &'static str,
    pub red: &'static str,
    pub paper: &'static str,
    pub on_paper: &'static str,
    pub paper_dot_off: &'static str,
    pub hover: &'static str,
    pub press: &'static str,
    pub scroll_thumb: &'static str,
    pub scroll_thumb_hover: &'static str,
}

pub const MONO_DARK: MonoColors = MonoColors {
    canvas: "#000000",
    tile: "#181818",
    tile2: "#232323",
    rule: "#2C2C2C",
    ink: "#FFFFFF",
    ink2: "#B1B3B3",
    ink3: "#6F7070",
    dot_off: "#2A2A2A",
    red: "#E5162F",
    paper: "#F4F4F4",
    on_paper: "#000000",
    paper_dot_off: "#D8D9D9",
    hover: "#202020",
    press: "#2F2F2F",
    scroll_thumb: "#3C3C3C",
    scroll_thumb_hover: "#6F7070",
};

pub const MONO_LIGHT: MonoColors = MonoColors {
    canvas: "#F4F4F4",
    tile: "#FFFFFF",
    tile2: "#EDEDED",
    rule: "#D8D9D9",
    ink: "#0A0A0A",
    ink2: "#595A5A",
    ink3: "#6F7070",
    dot_off: "#D8D9D9",
    red: "#C8102E",
    paper: "#181818",
    on_paper: "#F4F4F4",
    paper_dot_off: "#2A2A2A",
    hover: "#EDEDED",
    press: "#DEDEDE",
    scroll_thumb: "#B1B3B3",
    scroll_thumb_hover: "#6F7070",
};

pub const fn mono_colors(dark: bool) -> MonoColors {
    if dark { MONO_DARK } else { MONO_LIGHT }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_shape_matches_the_existing_linear_values() {
        assert_eq!(shape(SkinPref::Default).panel_radius, 14.);
        assert_eq!(shape(SkinPref::Default).control_radius, 8.);
        assert_eq!(shape(SkinPref::Default).chip_radius, 6.);
        assert_eq!(shape(SkinPref::Default).metrics_height, 96.);
        assert!(!shape(SkinPref::Default).flat);
    }

    #[test]
    fn mono_shape_uses_widgets_capsules_and_no_shadow() {
        let shape = shape(SkinPref::Mono);
        assert_eq!(shape.panel_radius, 26.);
        assert_eq!(shape.control_radius, 999.);
        assert_eq!(shape.segment_pill_radius, 999.);
        assert_eq!(shape.menu_radius, 16.);
        assert!(shape.flat);
    }

    #[test]
    fn mono_palette_flips_oled_and_paper_modes() {
        assert_eq!(mono_colors(true).canvas, "#000000");
        assert_eq!(mono_colors(false).canvas, "#F4F4F4");
        assert_eq!(mono_colors(true).paper, "#F4F4F4");
        assert_eq!(mono_colors(false).paper, "#181818");
        assert_eq!(mono_colors(true).red, "#E5162F");
        assert_eq!(mono_colors(false).red, "#C8102E");
    }
}
