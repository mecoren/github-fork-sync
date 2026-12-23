//! 框架无关的皮肤令牌。

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::fmt;
use std::str::FromStr;

use crate::color::{ColorScheme, Rgba};

pub const DEFAULT_SKIN_ID: &str = "default";
pub const NOTHING_SKIN_ID: &str = "nothing";

/// 开放字符串皮肤 ID：未知 ID 原样保留，渲染端回退默认皮肤。
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct SkinPref(String);

impl SkinPref {
    pub fn new(id: impl Into<String>) -> Self {
        let id = id.into();
        let trimmed = id.trim();
        let canonical = if trimmed.is_empty() || trimmed.eq_ignore_ascii_case(DEFAULT_SKIN_ID) {
            DEFAULT_SKIN_ID
        } else if trimmed.eq_ignore_ascii_case(NOTHING_SKIN_ID) {
            NOTHING_SKIN_ID
        } else {
            return Self(trimmed.to_owned());
        };
        Self(canonical.to_owned())
    }

    pub fn default_skin() -> Self {
        Self::new(DEFAULT_SKIN_ID)
    }

    pub fn nothing() -> Self {
        Self::new(NOTHING_SKIN_ID)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn is_default(&self) -> bool {
        self.0 == DEFAULT_SKIN_ID
    }
}

impl Default for SkinPref {
    fn default() -> Self {
        Self::default_skin()
    }
}

impl fmt::Display for SkinPref {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl FromStr for SkinPref {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::new(value))
    }
}

impl Serialize for SkinPref {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for SkinPref {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(Self::new(value))
    }
}

/// 可换肤的形状令牌；只描述视觉圆角与高度，不参与布局计算。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShapeTokens {
    pub panel_radius: f32,
    pub control_radius: f32,
    pub segment_track_radius: f32,
    pub segment_pill_radius: f32,
    pub chip_radius: f32,
    pub row_icon_radius: f32,
    pub menu_radius: f32,
    pub menu_item_radius: f32,
    pub table_radius: f32,
    pub toast_radius: f32,
    pub checkbox_radius: f32,
    pub metrics_height: f32,
    pub flat: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatusSymbolStyle {
    Semantic,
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
    Plain,
    Labeled,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MotifTokens {
    pub status_symbol: StatusSymbolStyle,
    pub empty_state: EmptyStateStyle,
    pub metric_layout: MetricLayout,
    pub number_style: NumberStyle,
    pub inverted_surface: InvertedSurfaceStyle,
    pub page_header: PageHeaderStyle,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FontWeightToken {
    Light,
    Normal,
    Medium,
    Bold,
}

/// 标题层级的字号与字重；各端映射为自己的字体单位。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TypographyTokens {
    pub page_title_size: f32,
    pub page_title_weight: FontWeightToken,
    pub detail_title_size: f32,
    pub detail_title_weight: FontWeightToken,
    pub detail_eyebrow: bool,
    pub empty_title_size: f32,
    pub empty_title_weight: FontWeightToken,
    pub dialog_title_size: f32,
    pub dialog_title_weight: FontWeightToken,
}

/// 语义色板；由皮肤包按明暗各自给出。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ResolvedPalette {
    pub canvas: Rgba,
    pub surface1: Rgba,
    pub surface2: Rgba,
    pub hairline: Rgba,
    pub hairline_strong: Rgba,
    pub ink: Rgba,
    pub ink2: Rgba,
    pub ink3: Rgba,
    pub hover: Rgba,
    pub press: Rgba,
    pub control: Rgba,
    pub control_hover: Rgba,
    pub accent: Rgba,
    pub accent_ink: Rgba,
    pub on_accent: Rgba,
    pub action: Rgba,
    pub on_action: Rgba,
    pub action_hover: Rgba,
    pub action_active: Rgba,
    pub dot_off: Rgba,
    pub paper: Rgba,
    pub on_paper: Rgba,
    pub paper_dot_off: Rgba,
    pub red: Rgba,
    pub ok: Rgba,
    pub warn: Rgba,
    pub urgent: Rgba,
    pub on_urgent: Rgba,
    pub flyout: Rgba,
    pub tip: Rgba,
    pub scrim: Rgba,
    pub scroll_thumb: Rgba,
    pub scroll_thumb_hover: Rgba,
}

/// 常见组件的语义颜色，避免用 `flat` 充当多组件风格开关。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ComponentColors {
    pub choice_track: Rgba,
    pub choice_pill: Rgba,
    pub choice_pill_text: Rgba,
    pub choice_text: Rgba,
    pub choice_pill_border: Rgba,
    pub input_bg: Rgba,
    pub input_border: Rgba,
    pub input_focus_border: Rgba,
    pub nav_selected_bg: Rgba,
    pub nav_selected_fg: Rgba,
    pub nav_selected_border: Rgba,
    pub toast_bg: Rgba,
    pub toast_fg: Rgba,
    pub toast_border: Rgba,
    pub menu_bg: Rgba,
    pub menu_hover: Rgba,
    pub shadow: bool,
}

/// 皮肤包规格：每套皮肤提供两套明暗色板与同一组视觉令牌。
#[derive(Clone, Copy, Debug)]
pub struct SkinSpec {
    pub id: &'static str,
    pub name: &'static str,
    pub order: u16,
    pub shape: ShapeTokens,
    pub motif: MotifTokens,
    pub typography: TypographyTokens,
    /// 索引 = `ColorScheme::index()`：0 亮色、1 暗色。
    pub palettes: [ResolvedPalette; 2],
    pub components: [ComponentColors; 2],
}

/// 解析后的皮肤；各端在渲染前将颜色转为自己的类型。
#[derive(Clone, Copy, Debug)]
pub struct ResolvedSkin {
    pub id: &'static str,
    pub name: &'static str,
    pub scheme: ColorScheme,
    pub palette: ResolvedPalette,
    pub components: ComponentColors,
    pub shape: ShapeTokens,
    pub motif: MotifTokens,
    pub typography: TypographyTokens,
}
