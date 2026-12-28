//! 框架无关的皮肤令牌。

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::fmt;
use std::str::FromStr;

use crate::color::{ColorScheme, Rgba};

pub const DEFAULT_SKIN_ID: &str = "default";
pub const NOTHING_SKIN_ID: &str = "nothing";
pub const APPLE_SKIN_ID: &str = "apple";
pub const FIGMA_SKIN_ID: &str = "figma";
pub const AMIE_SKIN_ID: &str = "amie";
pub const FRAMEWORK_SKIN_ID: &str = "framework";
pub const FEISHU_SKIN_ID: &str = "feishu";
pub const TEENAGE_SKIN_ID: &str = "teenage";
pub const NOMOS_SKIN_ID: &str = "nomos";
pub const IKEA_SKIN_ID: &str = "ikea";
pub const REMARKABLE_SKIN_ID: &str = "remarkable";
pub const PLAYDATE_SKIN_ID: &str = "playdate";
pub const MONZO_SKIN_ID: &str = "monzo";
pub const PLAYSTATION_SKIN_ID: &str = "playstation";
pub const PROCREATE_SKIN_ID: &str = "procreate";
pub const TAILSCALE_SKIN_ID: &str = "tailscale";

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
        } else if trimmed.eq_ignore_ascii_case(AMIE_SKIN_ID) {
            AMIE_SKIN_ID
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
        } else if trimmed.eq_ignore_ascii_case(IKEA_SKIN_ID) {
            IKEA_SKIN_ID
        } else if trimmed.eq_ignore_ascii_case(REMARKABLE_SKIN_ID) {
            REMARKABLE_SKIN_ID
        } else if trimmed.eq_ignore_ascii_case(PLAYDATE_SKIN_ID) {
            PLAYDATE_SKIN_ID
        } else if trimmed.eq_ignore_ascii_case(MONZO_SKIN_ID) {
            MONZO_SKIN_ID
        } else if trimmed.eq_ignore_ascii_case(PLAYSTATION_SKIN_ID) {
            PLAYSTATION_SKIN_ID
        } else if trimmed.eq_ignore_ascii_case(PROCREATE_SKIN_ID) {
            PROCREATE_SKIN_ID
        } else if trimmed.eq_ignore_ascii_case(TAILSCALE_SKIN_ID) {
            TAILSCALE_SKIN_ID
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
    /// 周条 + 全天摘要横带（Amie-inspired）。
    AgendaBand,
    CanvasBand,
    SlotStrip,
    DocCards,
    ScreenBoard,
    /// 银白表盘上的增长表盘带（Nomos-inspired）。
    DialBand,
    /// 点阵纸上的墨线折线与手写批注（reMarkable-inspired）。
    AnnotatedPage,
    /// 掌机反射屏：一块灰银 1-bit 屏上的像素柱图与反白状态条（Playdate-inspired）。
    PixelBoard,
    /// 满宽黄价签：巨号落后数与上架信息（IKEA-inspired）。
    PriceTag,
    /// 珊瑚实物卡 + 定高淡彩罐与账本汇总带（Monzo-inspired）。
    CoralLedger,
    /// 深海光场 + 主机主屏图标横排与角色英雄区（PlayStation-inspired）。
    HomeRow,
    /// 绘图板 + 压感笔触 + 侧栏刻度（Procreate-inspired）。
    BrushBoard,
    /// 暖白纸上的点阵拓扑画布：上游节点 —— Fork 节点 —— 近黑结果节点 + why 原句与包条（Tailscale-inspired）。
    TopologyBand,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NumberStyle {
    Text,
    DotMatrix,
    /// 5×7 像素点阵数字（Playdate-inspired）。
    Pixel,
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
    /// 字距眉标 + 30 Bold 页名 + 15 Regular 副标题（Amie-inspired）。
    Agenda,
    Document,
    Model,
    /// 铭文眉题 + 细体页名 + 日期窗（Nomos-inspired）。
    Dial,
    /// 一行小字抬头 + 下方单独占位的衬线大标题（reMarkable-inspired）。
    Notebook,
    /// 机身线稿大标题 + 像素日期 / 计数角标（Playdate-inspired）。
    Handheld,
    /// 门店大标题：日期眉题 + 粗体页名（IKEA-inspired）。
    Headline,
    /// 日期眉题 + 温暖粗体大标题 + 账本式组头（Monzo-inspired）。
    Ledger,
    /// 细而大的主机页名 + 全大写宽字距眉标（PlayStation-inspired）。
    Console,
    /// 图库小眉标 + 22 Semibold 页名 + 日期（Procreate-inspired）。
    Gallery,
    /// 等宽面包屑 + 30 Semibold 页名 + 日期与在线计数（Tailscale-inspired）。
    Breadcrumb,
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

/// reMarkable-inspired 皮肤的扩展令牌：暖灰纸、一页纸、墨、石墨灰与唯一一支荧光笔。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RemarkableTokens {
    /// 底 Paper `#EEEDE8`：墨水屏暖浅灰（暗色为夜读暗纸）。
    pub paper: Rgba,
    /// 面 Sheet `#F7F6F2`：一页纸，批注页、横线正文与书写页用纸。
    pub sheet: Rgba,
    /// 墨 Ink `#1C1C1A`：主文字、墨线、主按钮。
    pub ink: Rgba,
    /// 石墨 Graphite `#77756F`：说明、元信息、未选中。
    pub graphite: Rgba,
    /// 荧光笔 Highlighter `#EED65C`：只做字下 40% 涂抹，绝不写字、不做按钮。
    pub highlighter: Rgba,
    /// 点阵模板色（墨 16%）。
    pub dot: Rgba,
    /// 横线模板色（墨 9%）。
    pub rule: Rgba,
    /// 发丝分隔线（墨 10%）。
    pub hairline: Rgba,
    /// 纸的接触投影（墨 6%，y 1、r 0）。
    pub contact: Rgba,
    /// Folio 布面灰底，全 App 只在设置页封面用一次。
    pub folio: Rgba,
    /// Folio 编织经纬细纹色。
    pub weave: Rgba,
}

/// Playdate-inspired 皮肤的扩展令牌：明黄线稿机身 + 1-bit 反射屏。
///
/// 屏内只允许 `screen` 与 `pixel` 两色；机身上只允许 `ink`（丝印黑）与 `shade`
/// （极小面积按键侧壁 / 下沉）；暗色为「关机态」：机身变暗、反射屏不变。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlaydateTokens {
    /// 机身黄 `#FFC72C`（暗色为关机态暗机身）。
    pub body: Rgba,
    /// 反射屏灰银 `#B1AEA7`：屏的「白」像素，亮暗一致（反射屏不发光）。
    pub screen: Rgba,
    /// 丝印黑 `#1D1C18`：印在机身上的文字与 2pt 线稿描边（暗色为浅丝印）。
    pub ink: Rgba,
    /// 机身暗部黄 `#E2A700`：只用于按键侧壁等极小面积，不做大面积底。
    pub shade: Rgba,
    /// 像素黑 `#312F28`：屏内的「黑」像素（反白选中、A/B 键、柱图实心），亮暗一致。
    pub pixel: Rgba,
}

/// IKEA-inspired 皮肤的扩展令牌：纸面黄价签、黑框吊牌、装配说明书与购物清单。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IkeaTokens {
    /// 印刷黑 `#111111`：文字、1.5pt 物件框线与价签数字。
    pub ink: Rgba,
    /// 货架浅灰 `#F5F5F5`：图标底、输入框底与行选中底。
    pub shelf: Rgba,
    /// 物件分隔线 `#DFDFDF`。
    pub line: Rgba,
    /// 购物清单横线 `#C9D7E6`。
    pub rule: Rgba,
    /// 唯一动作蓝 `#0058A3`：主按钮、链接与「今天」刻度。
    pub blue: Rgba,
    /// 黄价签满底 `#FFDB00`：每屏仅一块。
    pub yellow: Rgba,
    /// 黄价签上的固定墨色 `#111111`（暗色也不反相）。
    pub on_yellow: Rgba,
    /// 「新品」红字 `#CC0008`：只写小字，不做色块。
    pub new: Rgba,
    /// 小铅笔木身 `#E8C48A`。
    pub pencil_wood: Rgba,
    /// 小铅笔削尖木面 `#F2D9A8`。
    pub pencil_tip: Rgba,
    /// 小铅笔石墨尖 `#3A3A3A`。
    pub pencil_lead: Rgba,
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

/// Amie-inspired 皮肤的扩展令牌：暖白纸、墨灰骨架、珊瑚点缀与六组事件粉彩三件套。
///
/// 规则：块内文字永远用同色深墨（`ink`）或同色 65%–70% 墨；粉彩只长在事件块 / 贴纸 / 色环头像上，
/// 不铺到 chrome（标题栏、导航、工具栏、背景）上；`coral` 只给今天圆点、现在线与极小点缀。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AmieTokens {
    /// 纸 bg `#FBFAF7`（暗色为暖夜纸 `#1B1A18`）。
    pub paper: Rgba,
    /// 浮起卡 / 键帽面 `#FFFFFF`（暗色 `#252422`）。
    pub card: Rgba,
    /// 墨 `#1E1D1B`（暗色暖白 `#F4F2EC`）。
    pub ink: Rgba,
    /// 灰 muted `#8F8C86`。
    pub muted: Rgba,
    /// 更淡 faint `#C4C1BA`：周末日期、未选与分隔。
    pub faint: Rgba,
    /// 1px 发丝线 `#EDEBE6`。
    pub hairline: Rgba,
    /// 键帽底部 1.5pt 深一档阴影边 / 强分隔线。
    pub edge_line: Rgba,
    /// 珊瑚 `#FF5F57`：只给今天圆点、「现在」线与极小点缀。
    pub coral: Rgba,
    /// 需要珊瑚小字时的可读色（亮色 `#D9433B`、暗色 `#FF7B74`）。
    pub coral_ink: Rgba,
    /// 28pt 灰底圆角图标底 `#F3F1EC`（暗色 `#32302B`）。
    pub icon_bg: Rgba,
    /// 浮起卡第一层柔影 `black 6%`（配 y4 / r16）。
    pub card_shadow: Rgba,
    /// 浮起卡第二层柔影 `black 4%`（配 y1 / r2）。
    pub card_shadow_soft: Rgba,
    /// 拎起的块阴影 `black 12%`（配 y12 / r22）。
    pub lift_shadow: Rgba,
    /// 事件粉彩浅底，按榜单顺序循环：樱、橘、柠、薄荷、天、丁香。
    pub fill: [Rgba; 6],
    /// 事件粉彩同色深墨（亮色深墨 / 暗色同色系亮墨）：名称与倍数专用。
    pub ink_on_fill: [Rgba; 6],
    /// 事件粉彩饱和竖边：3pt 左竖条、拎起 1pt 40% 描边、色环弧段。
    pub edge: [Rgba; 6],
}

/// Monzo-inspired 皮肤的扩展令牌：热珊瑚实物卡、卡面芯片、账本柱图、玻璃胶囊与淡彩罐。
///
/// 规则：整块珊瑚只出现在 CoralCard（及详情主按钮 / 发送圆键等小面积主行动），珊瑚上只放白字；
/// 白卡无硬框无投影，靠 `#EEF1F5` 底色差分层；文字用深海军蓝不用纯黑，不用等宽字体。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MonzoTokens {
    /// 热珊瑚 `#FF4F40`：实物卡与点状强调的固定色，亮暗一致。
    pub coral: Rgba,
    /// 珊瑚上的文字色 `#FFFFFF`（珊瑚上只放白字）。
    pub on_coral: Rgba,
    /// 浅底上可读珊瑚小字（亮 `#D93829` / 暗 `#FF8A7E`）。
    pub coral_ink: Rgba,
    /// 珊瑚卡唯一柔影：coral 25%（配 y12 / blur 24）。
    pub coral_shadow: Rgba,
    /// 珊瑚卡 1pt 内描边：白 18%。
    pub card_rim: Rgba,
    /// 珊瑚卡左上哑光斜向高光起点：白 10%。
    pub card_sheen: Rgba,
    /// 珊瑚卡 eyebrow 小字：白 75%。
    pub card_eyebrow: Rgba,
    /// 卡芯片底：白 22%。
    pub chip_fill: Rgba,
    /// 卡芯片内 0.75pt 分格细线：白 40%。
    pub chip_line: Rgba,
    /// 卡内图表地平线：白 30%。
    pub horizon: Rgba,
    /// 趋势柱非当前柱：海军蓝 16%（暗色为浅蓝白 15%）。
    pub bar_track: Rgba,
    /// 分段轨道底：淡蓝灰 `#E7ECF3`（暗色 `#0E1D2A`）。
    pub segment_track: Rgba,
    /// Liquid Glass 选中淡胶囊：海军蓝 8%（暗色白 9%）。
    pub glass_pill: Rgba,
    /// 淡彩罐 · 桃 `#FFD9C7`（暗色深陶土）。
    pub pot_peach: Rgba,
    /// 淡彩罐 · 薄荷 `#CDEEE9`（暗色深薄荷）。
    pub pot_mint: Rgba,
    /// 淡彩罐 · 淡紫 `#E4DDFB`（暗色深紫）。
    pub pot_lilac: Rgba,
    /// 罐卡标题与图标墨色：海军蓝 `#091723`（暗色浅墨）。
    pub pot_ink: Rgba,
    /// 罐卡副标色。
    pub pot_muted: Rgba,
    /// 罐卡右上角 52pt 封面图标色：海军蓝 6%（暗色白 6%）。
    pub pot_cover: Rgba,
    /// Streak 点阵已过的日子：海军蓝 `#091723`（暗色浅蓝白）。
    pub dot_done: Rgba,
    /// 圆头像六色淡彩底：桃杏 / 柔粉 / 黄绿 / 薄荷 / 雾蓝 / 卡其。
    pub avatar_bg: [Rgba; 6],
    /// 浮层与玻璃胶囊柔影色。
    pub float_shadow: Rgba,
}

/// PlayStation-inspired 皮肤的扩展令牌：深海蓝光场、玻璃面、白色焦点框、四键符号与蓝色 × 按键。
///
/// 规则：四色符号只出现在 × 按键 / 按键提示 / 四键菱形 / 信息卡标题；白色焦点框一屏只有一个；
/// 符号透明度 ≤ 90%；PS Blue 整面只在主行动与进度等小面积出现（全屏 ≤ 5%）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlaystationTokens {
    /// 深海底 Abyss `#030817`（亮色为浅海雾 `#E9F0F9`），绝不用纯黑。
    pub abyss: Rgba,
    /// 顶部冷光束 Beam `#0A3A8C`（亮色为 `#6FA8F0`），自顶部中心渐隐。
    pub beam: Rgba,
    /// 玻璃面 Glass `#0F1C36` @72%（亮色为白 90%）。
    pub glass: Rgba,
    /// 玻璃面的受光细边（白 16% / 墨 12%）。
    pub glass_rim: Rgba,
    /// 更实的玻璃面（浮层 / 选中 / 输入台）：暗色 `#0D1A32`、亮色 `#FFFFFF`。
    pub glass_strong: Rgba,
    /// 字 · White `#F4F7FB`（亮色为深海军蓝 `#07162E`）。
    pub white: Rgba,
    /// 次级 · Mist `#8E9BB4`（亮色 `#566884`）。
    pub mist: Rgba,
    /// 强调 · PS Blue `#0070D1`：主按钮、进度与选中曲线。
    pub ps_blue: Rgba,
    /// 亮蓝 · Glow `#3C9BFF`：深底上需要被读出的蓝色数字。
    pub glow: Rgba,
    /// △ `#3FD1A8`。
    pub symbol_triangle: Rgba,
    /// ○ `#FF5A6E`。
    pub symbol_circle: Rgba,
    /// × `#7FA8FF`。
    pub symbol_cross: Rgba,
    /// □ `#F08BD0`。
    pub symbol_square: Rgba,
    /// 焦点框颜色：2pt 白框（亮色为墨框）。
    pub focus_ring: Rgba,
    /// 焦点框与内容之间的 3pt 间隙底（暗色 Abyss / 亮色浅海雾）。
    pub focus_gap: Rgba,
    /// 列表选中行底色（白 7% / 墨 6%）。
    pub row_selected: Rgba,
    /// 针状序列非末根：PS Blue 55%。
    pub needle_dim: Rgba,
    /// 3pt 进度条轨道：白 10%（亮色墨 10%）。
    pub bar_track: Rgba,
    /// 首页图标横排方块玻璃底（白 8% / 墨 6%）。
    pub tile: Rgba,
    /// 玻璃块内微光描边。
    pub tile_rim: Rgba,
    /// 浮层柔影色。
    pub float_shadow: Rgba,
}

/// Procreate-inspired 皮肤的扩展令牌：两层黑、炭灰工具层、浮出面板与唯一选中蓝。
///
/// 规则：画布永远比周围更黑（`void` 比 `bg` / `chrome` / `panel` 都深）；蓝只出现在
/// 「当前选中的那一个东西」及其同源颜色圆点 / 选中笔触上；不使用彩虹色或发光。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProcreateTokens {
    /// 画布最深黑 `#050506`，亮暗两套保持一致。
    pub void: Rgba,
    /// 页面 / 桌面底 `#0E0E10`（亮色为浅灰工作台 `#E8E8EC`）。
    pub bg: Rgba,
    /// 工具层炭灰 `#1C1C1E`（亮色 `#F2F2F4`）。
    pub chrome: Rgba,
    /// 浮出面板 `#2A2A2D`（亮色 `#FFFFFF`）。
    pub panel: Rgba,
    /// 主文字 `#F2F2F2`。
    pub ink: Rgba,
    /// 次级文字 `#9A9A9F`。
    pub ink2: Rgba,
    /// 未选中图标 / 轨道 `#5A5A5F`。
    pub ink3: Rgba,
    /// 分隔线 / 画布外缘发丝线（白 8%）。
    pub hair: Rgba,
    /// 选中 / 当前颜色 / 主按钮蓝 `#2F7BF5`。
    pub blue: Rgba,
    /// 蓝底与选中行上的文字：纯白。
    pub on_blue: Rgba,
    /// 空画布绘图参考线（白 8%，画布恒黑所以两套一致）。
    pub grid: Rgba,
    /// 画布 6pt 圆角描边（白 12%）。
    pub canvas_line: Rgba,
    /// 画布内次级文字（白 45%）。
    pub canvas_ink2: Rgba,
    /// 选中笔刷行 / 图层行整行蓝底。
    pub row_selected: Rgba,
    /// 列表行悬停（白 6% / 亮色墨 6%）。
    pub row_hover: Rgba,
    /// 侧栏刻度轨道。
    pub scale_track: Rgba,
    /// 未选中笔触预览白 `#F2F2F2`。
    pub stroke: Rgba,
    /// 底部悬浮工具组底（炭灰 / 亮色浅灰）。
    pub dock: Rgba,
    /// 变换框角钮与当前颜色圆点白芯。
    pub knob_core: Rgba,
    /// 浮层柔影色。
    pub float_shadow: Rgba,
}

/// Tailscale-inspired 皮肤的扩展令牌：暖白纸、白卡描边、蓝 / 绿两处语义色、点阵画布与近黑锚点。
///
/// 规则：蓝只给可点 / 活跃链路 / 主按钮与选中 Tab，绿只给在线（这里 = 已最新 / 同步正常）；
/// 其余全用暖灰；每屏恰好一个近黑锚点（结果节点或终端块）；等宽只排 ASCII 的地址、数字、日期与命令。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TailscaleTokens {
    /// 标题与大数字 `#1F1E1E`（暗色 `#F7F4F2`）。
    pub ink0: Rgba,
    /// 卡片描边与连线 `#DAD6D5`（暗色 `#474442`）。
    pub edge: Rgba,
    /// blue-50 `#F0F5FF`：选中行 / 菜单当前项淡底（暗色 `#222B3F`）。
    pub blue_wash: Rgba,
    /// 浅底上可读的蓝小字 `#3D5FB8`（暗色 `#9DB4EA`）。
    pub blue_ink: Rgba,
    /// 在线 / 最新绿 `#1EA672`（暗色 `#38BC8A`）。
    pub green: Rgba,
    /// 近黑锚点 `#1F1E1E`（暗色 `#0F0E0E`）：结果节点与终端块。
    pub anchor: Rgba,
    /// 近黑上的文字色 `#FFFFFF`（暗色 `#F5F2F0`）。
    pub on_anchor: Rgba,
    /// 拓扑画布 12pt 点阵：edge 50%（暗色 55%）。
    pub grid_dot: Rgba,
    /// 包条过去柱：ink-2 35%。
    pub bar_track: Rgba,
    /// 白卡唯一轻影 `0 1 2`（anchor 5%；暗色黑 25%）。
    pub card_shadow: Rgba,
    /// 浮层轻影色。
    pub float_shadow: Rgba,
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
    /// 只有 Amie-inspired 皮肤提供暖白纸 / 珊瑚 / 六组事件粉彩令牌。
    pub amie: Option<[AmieTokens; 2]>,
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
    /// 只有 reMarkable-inspired 皮肤提供纸 / 墨 / 荧光笔与模板令牌。
    pub remarkable: Option<[RemarkableTokens; 2]>,
    /// 只有 Playdate-inspired 皮肤提供机身 / 反射屏 / 1-bit 像素令牌。
    pub playdate: Option<[PlaydateTokens; 2]>,
    /// 只有 IKEA-inspired 皮肤提供价签 / 吊牌 / 清单令牌。
    pub ikea: Option<[IkeaTokens; 2]>,
    /// 只有 Monzo-inspired 皮肤提供热珊瑚卡 / 账本 / 淡彩罐令牌。
    pub monzo: Option<[MonzoTokens; 2]>,
    /// 只有 PlayStation-inspired 皮肤提供深海光场 / 焦点框 / 四键符号令牌。
    pub playstation: Option<[PlaystationTokens; 2]>,
    /// 只有 Procreate-inspired 皮肤提供两层黑 / 浮出面板 / 选中蓝令牌。
    pub procreate: Option<[ProcreateTokens; 2]>,
    /// 只有 Tailscale-inspired 皮肤提供暖白纸 / 蓝绿语义 / 点阵画布与近黑锚点令牌。
    pub tailscale: Option<[TailscaleTokens; 2]>,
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
    pub amie: Option<AmieTokens>,
    pub figma: Option<FigmaTokens>,
    pub framework: Option<FrameworkTokens>,
    pub feishu: Option<FeishuTokens>,
    pub teenage: Option<TeenageTokens>,
    pub nomos: Option<NomosTokens>,
    pub remarkable: Option<RemarkableTokens>,
    pub playdate: Option<PlaydateTokens>,
    pub ikea: Option<IkeaTokens>,
    pub monzo: Option<MonzoTokens>,
    pub playstation: Option<PlaystationTokens>,
    pub procreate: Option<ProcreateTokens>,
    pub tailscale: Option<TailscaleTokens>,
}
