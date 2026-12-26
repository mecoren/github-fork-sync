//! 框架无关的皮肤令牌。

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::fmt;
use std::str::FromStr;

use crate::color::{ColorScheme, Rgba};

pub const DEFAULT_SKIN_ID: &str = "default";
pub const NOTHING_SKIN_ID: &str = "nothing";
pub const APPLE_SKIN_ID: &str = "apple";
pub const FIGMA_SKIN_ID: &str = "figma";
pub const FRAMEWORK_SKIN_ID: &str = "framework";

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
        } else if trimmed.eq_ignore_ascii_case(APPLE_SKIN_ID) {
            APPLE_SKIN_ID
        } else if trimmed.eq_ignore_ascii_case(FIGMA_SKIN_ID) {
            FIGMA_SKIN_ID
        } else if trimmed.eq_ignore_ascii_case(FRAMEWORK_SKIN_ID) {
            FRAMEWORK_SKIN_ID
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
    CanvasBand,
    SlotStrip,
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
    Semibold,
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

/// Figma-inspired 皮肤的扩展令牌：点阵画布、选框、多人光标、五原件与七组产品图标块。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FigmaTokens {
    /// 画布点阵颜色。
    pub dot: Rgba,
    /// 选中行 / 导航选中底色。
    pub select_tint: Rgba,
    /// 红色测距线 / 危险语义。
    pub measure: Rgba,
    /// 唯一允许大面积平涂的亮色。
    pub lime: Rgba,
    /// 勾选行底色。
    pub row_sync: Rgba,
    /// 五原件：红、橙、紫、蓝、绿（光标、名牌、排名）。
    pub cursor: [Rgba; 5],
    /// 产品图标块浅底：蓝、紫、粉、绿、橙、靛、石板。
    pub tile_bg: [Rgba; 7],
    /// 产品图标块饱和前景。
    pub tile_fg: [Rgba; 7],
    /// 浮动阴影主体色。
    pub shadow: Rgba,
    /// 浮动阴影描边色。
    pub shadow_ring: Rgba,
    /// 画框圆角。
    pub frame_radius: f32,
    /// 属性字段 / 尺寸标签圆角。
    pub field_radius: f32,
}

/// Framework-inspired 皮肤的扩展令牌：工程纸上的墨线、铝件与唯一一处工业橙。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FrameworkTokens {
    /// 铝件表面（平涂，不进控件与文字）。
    pub steel: Rgba,
    /// 工业橙：每屏唯一「当前 / 被换上的那一件」。
    pub orange: Rgba,
    /// 橙色小字专用（≥4.5:1 于 paper），不做填充。
    pub orange_ink: Rgba,
    /// 橙件所在行 / 槽的浅底。
    pub orange_wash: Rgba,
    /// 唯一语义色：有货 / 兼容 / 已装好。
    pub ok: Rgba,
    /// 被拿起模块下方的接触线阴影 `0 1 0`。
    pub contact: Rgba,
}

/// 玻璃 / 空气材质令牌；非玻璃皮肤使用不透明回退。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MaterialTokens {
    /// 是否允许渲染空气渐变、背景模糊与玻璃高光。
    pub glass_effect: bool,
    pub air_ice: Rgba,
    pub air_silver: Rgba,
    pub air_mint: Rgba,
    pub layer: Rgba,
    pub layer_strong: Rgba,
    pub rim_top: Rgba,
    pub rim_bottom: Rgba,
    pub glass: Rgba,
    pub glass_strong: Rgba,
    pub glass_hover: Rgba,
    pub glass_press: Rgba,
    pub glass_rim_top: Rgba,
    pub glass_rim_bottom: Rgba,
    pub ink_rim_top: Rgba,
    pub ink_rim_bottom: Rgba,
    pub jade: Rgba,
    pub jade_wash: Rgba,
    pub ember: Rgba,
    pub ember_wash: Rgba,
    pub shadow: Rgba,
    pub shadow_strong: Rgba,
}

impl MaterialTokens {
    /// 归档到不透明表面：没有空气材质与玻璃效果的皮肤仍可在 Rune 中渲染。
    pub fn from_palette(p: &ResolvedPalette, flat: bool) -> Self {
        let clear = p.canvas.with_alpha(0);
        let shadow = if flat {
            clear
        } else {
            Rgba::rgb_with_alpha(0x000000, 26)
        };
        Self {
            glass_effect: false,
            air_ice: p.canvas,
            air_silver: p.canvas,
            air_mint: p.canvas,
            layer: p.surface1,
            layer_strong: p.surface2,
            rim_top: p.hairline,
            rim_bottom: p.hairline_strong,
            glass: p.surface1,
            glass_strong: p.surface1,
            glass_hover: p.control_hover,
            glass_press: p.press,
            glass_rim_top: p.hairline,
            glass_rim_bottom: p.hairline_strong,
            ink_rim_top: p.hairline_strong,
            ink_rim_bottom: p.hairline,
            jade: p.ok,
            jade_wash: p.ok.with_alpha(31),
            ember: p.urgent,
            ember_wash: p.urgent.with_alpha(31),
            shadow,
            shadow_strong: if flat {
                clear
            } else {
                Rgba::rgb_with_alpha(0x000000, 64)
            },
        }
    }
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
    /// 只有带空气/玻璃材质的皮肤（如 Apple）显式提供；其余由色板回退。
    pub materials: Option<[MaterialTokens; 2]>,
    /// 只有 Figma-inspired 皮肤提供点阵画布与五原件令牌。
    pub figma: Option<[FigmaTokens; 2]>,
    /// 只有 Framework-inspired 皮肤提供墨线 / 橙色警示令牌。
    pub framework: Option<[FrameworkTokens; 2]>,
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
    pub materials: MaterialTokens,
    pub figma: Option<FigmaTokens>,
    pub framework: Option<FrameworkTokens>,
}
