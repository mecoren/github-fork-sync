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
pub const FEISHU_SKIN_ID: &str = "feishu";
pub const TEENAGE_SKIN_ID: &str = "teenage";
pub const NOMOS_SKIN_ID: &str = "nomos";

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
        } else if trimmed.eq_ignore_ascii_case(FEISHU_SKIN_ID) {
            FEISHU_SKIN_ID
        } else if trimmed.eq_ignore_ascii_case(TEENAGE_SKIN_ID) {
            TEENAGE_SKIN_ID
        } else if trimmed.eq_ignore_ascii_case(NOMOS_SKIN_ID) {
            NOMOS_SKIN_ID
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
    DocCards,
    ScreenBoard,
    /// 银白表盘上的增长表盘带（Nomos-inspired）。
    DialBand,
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
    Document,
    Model,
    /// 铭文眉题 + 细体页名 + 日期窗（Nomos-inspired）。
    Dial,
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
    Thin,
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

/// Feishu-inspired 皮肤的扩展令牌：清透青蓝三色品牌、浅底深字标签、光晕与纸面轻影。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FeishuTokens {
    /// 主蓝 `#3370FF`：链接、主按钮、选中态与数据。
    pub primary: Rgba,
    /// 青 `#00D6B9`：第二品牌色，只用于增长 / 成功与签名色条。
    pub teal: Rgba,
    /// 青深 `#00A28E`：增长 / 成功小字与标签文字。
    pub teal_ink: Rgba,
    /// 深靛 `#133C9A`：极少量大数字与卡片头文字。
    pub indigo: Rgba,
    /// AI 渐变的淡紫端 `#8E6CFF`。
    pub ai_lilac: Rgba,
    /// B50 高亮块 / 选中底 `#F0F4FF`。
    pub blue_wash: Rgba,
    /// B100 @提及胶囊底 `#E1EAFF`。
    pub blue_tint: Rgba,
    /// wathet 消息卡片头 `#EBF1FF`。
    pub wathet: Rgba,
    /// 青色标签底 `#D9F5F0`。
    pub teal_wash: Rgba,
    /// 橙色标签底 `#FFF1E5`。
    pub orange_wash: Rgba,
    /// 橙色标签字 `#DE7802`。
    pub orange_ink: Rgba,
    /// 紫色标签底 `#F2EDFF`。
    pub purple_wash: Rgba,
    /// 紫色标签字 `#7F3BF5`。
    pub purple_ink: Rgba,
    /// 红色标签底（异常 / 私有）。
    pub red_wash: Rgba,
    /// 红色标签字（异常 / 私有）。
    pub red_ink: Rgba,
    /// 白纸卡片描边 `#E4E6EA`。
    pub card_border: Rgba,
    /// 表格内行线 `#EFF0F1`。
    pub line_soft: Rgba,
    /// 顶部晨雾光晕：主蓝 18%。
    pub aura_blue: Rgba,
    /// 顶部晨雾光晕：青 22%。
    pub aura_teal: Rgba,
    /// 顶部晨雾光晕：淡紫。
    pub aura_lilac: Rgba,
    /// 白纸卡片轻影 `0 1 2 rgba(31,35,41,.06)`。
    pub card_shadow: Rgba,
    /// 浮层投影（菜单 / Toast / 对话框）。
    pub float_shadow: Rgba,
}

/// Teenage Engineering-inspired 皮肤的扩展令牌：铝壳机身、发丝线、点阵黑屏与四色编码器。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TeenageTokens {
    /// 机身灰 `#F5F5F5`：侧栏 / 页脚 / 动作条等机器块。
    pub body: Rgba,
    /// 发丝线 `#E5E5E5`。
    pub rule: Rgba,
    /// 白页上的灰键面 `#F5F5F5`（白键只放在机身条上）。
    pub key: Rgba,
    /// 按键 1.5pt 深一档下沿 `#CCCCCC`。
    pub key_edge: Rgba,
    /// 机身条上的白面按键。
    pub key_white: Rgba,
    /// 嵌入式黑色小屏 `#0F0E12`。
    pub screen: Rgba,
    /// 屏幕亮字 / 点阵亮起。
    pub screen_ink: Rgba,
    /// 屏幕次级小字。
    pub screen_dim: Rgba,
    /// 屏幕未亮像素（7% 白）。
    pub screen_off: Rgba,
    /// 唯一信号橙 `#F05A24`：动作键、LED、当前项。
    pub orange: Rgba,
    /// 橙色深一档 `#C8431A`：橙键下沿 / 橙色小字。
    pub orange_ink: Rgba,
    /// 编码器 1 蓝 `#0071BB`。
    pub blue: Rgba,
    /// 编码器 2 绿 `#006837`。
    pub green: Rgba,
    /// 屏内高亮黄 `#FAB413`。
    pub yellow: Rgba,
    /// 警示红 `#B81D13`（只作 ≤14pt 圆点 / 小字）。
    pub red: Rgba,
}

/// Nomos-inspired 皮肤的扩展令牌：镀银表盘、蓝钢指针、日历红点与表背波纹。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NomosTokens {
    /// 镀银表盘 `#F2F1EC`：全局底色，绝不用纯白。
    pub silver: Rgba,
    /// 磨砂镀层 `#FAF9F6`：输入框、浮层与副表盘。
    pub frosted: Rgba,
    /// 印刷黑 `#151515`：主文字、刻度与数字。
    pub print: Rgba,
    /// 石墨灰 `#6B6A66`：说明文字、单位与次级刻度。
    pub graphite: Rgba,
    /// 回火蓝 `#2A4B9B`：指针、选中短针、链接与唯一主行动。
    pub blue: Rgba,
    /// 日历红 `#D23A2A`：只做 ≤6pt 圆点，不写字。
    pub red: Rgba,
    /// 0.5pt 发丝线（印刷黑 18%）。
    pub rule: Rgba,
    /// 次级分隔（印刷黑 12%）。
    pub rule_soft: Rgba,
    /// 表背平行波纹带（≤5% 不透明度）。
    pub stripe: Rgba,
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
    /// 只有 Feishu-inspired 皮肤提供三色品牌 / 标签 / 光晕令牌。
    pub feishu: Option<[FeishuTokens; 2]>,
    /// 只有 Teenage Engineering-inspired 皮肤提供机身 / 屏幕 / 四色编码器令牌。
    pub teenage: Option<[TeenageTokens; 2]>,
    /// 只有 Nomos-inspired 皮肤提供表盘 / 蓝钢 / 日历红令牌。
    pub nomos: Option<[NomosTokens; 2]>,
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
    pub feishu: Option<FeishuTokens>,
    pub teenage: Option<TeenageTokens>,
    pub nomos: Option<NomosTokens>,
}
