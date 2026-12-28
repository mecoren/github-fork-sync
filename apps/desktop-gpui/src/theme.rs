//! Linear 设计语言令牌与 GPUI Kit 主题接入。
//!
//! 色板、圆角与字号来自 Linear 风格规范（暖灰近黑画布、三档文字、7% 白描边、
//! 主题蓝沿用原应用的强调色，只给选中态 / 主按钮 / 进度强调）。GPUI Kit 的语义令牌由这里统一下发，
//! 让输入框、表格、滚动条、提示层等内置组件与自绘界面保持同一套视觉。

use std::{
    cell::{Cell, RefCell},
    time::Duration,
};

use gfs_settings::SkinPref;
use gpui_kit::component::{ActiveTheme, Theme, ThemeMode};
use gpui_kit::*;

use crate::skin::{
    self, AmieTokens, FeishuTokens, FigmaTokens, FrameworkTokens, IkeaTokens, MonzoTokens,
    MotifTokens, NomosTokens, PlaydateTokens, PlaystationTokens, ProcreateTokens, RemarkableTokens,
    ShapeTokens, TailscaleTokens, TeenageTokens, TypographyTokens,
};

// 布局常量统一放在 `gfs-state::layout`，状态机的表格宽度/名称列宽计算依赖它们。
pub use gfs_state::layout::{
    BASE_FONT, DETAILS_WIDTH, NAV_RAIL, NAV_WIDTH, PAGE_PADDING, STATUS_HEIGHT, TITLEBAR_HEIGHT,
};

/// 表格行高（图标 28 + 上下各 6）；Figma 皮肤按桌面端 Figma 规范收紧到 30px。
pub const ROW_HEIGHT: f32 = 40.;
pub fn row_height(palette: &Palette) -> f32 {
    if palette.amie.is_some() {
        // 68px 事件块净高 58px（<72 两行档），上下纸白间隙容纳现在线与圆点。
        return 72.;
    }
    if palette.monzo.is_some() {
        // Monzo LedgerRow：行高 ≥64pt（44 圆头像 + 上下留白）。
        return 64.;
    }
    if palette.playstation.is_some() {
        // 主机列表行：48px 图标块 + 上下 10pt 呼吸，保证针状进度条不挤文字。
        return 58.;
    }
    if palette.tailscale.is_some() {
        // 设备行：36pt 圆角 8 图标 + 15 名称与等宽地址两行，上下留白凑 56。
        return 56.;
    }
    if palette.procreate.is_some() {
        // 图库画笔行：34px 深色缩略图 + 15pt 名称 / 12pt 元信息，行高 56。
        return 56.;
    }
    if palette.ikea.is_some() {
        56.
    } else if palette.remarkable.is_some() {
        52.
    } else if palette.figma.is_some() {
        30.
    } else if palette.feishu.is_some()
        || palette.teenage.is_some()
        || palette.nomos.is_some()
        || palette.playdate.is_some()
    {
        44.
    } else {
        ROW_HEIGHT
    }
}
/// 表头高度。
pub const HEADER_HEIGHT: f32 = 36.;
/// 列表页工具栏高度。
pub const TOOLBAR_HEIGHT: f32 = 44.;

/// 表头高度：Apple 玻璃皮肤更宽松（44px），Figma 皮肤对齐 Tauri 的 52px，其余保持 36px。
pub fn header_height(palette: &Palette) -> f32 {
    if palette.amie.is_some() {
        return 36.;
    }
    if palette.procreate.is_some() {
        return 36.;
    }
    if palette.monzo.is_some()
        || palette.ikea.is_some()
        || palette.remarkable.is_some()
        || palette.playstation.is_some()
        || palette.tailscale.is_some()
    {
        40.
    } else if palette.glass_effect {
        44.
    } else if palette.framework.is_some() || palette.feishu.is_some() || palette.nomos.is_some() {
        40.
    } else if palette.figma.is_some() {
        52.
    } else {
        HEADER_HEIGHT
    }
}

/// 工具栏高度：Apple 玻璃皮肤 54px、Figma 皮肤 48px，其余皮肤保持 44px。
pub fn toolbar_height(palette: &Palette) -> f32 {
    if palette.amie.is_some() {
        return 44.;
    }
    if palette.procreate.is_some() {
        return 44.;
    }
    if palette.monzo.is_some() || palette.ikea.is_some() || palette.playstation.is_some() {
        48.
    } else if palette.remarkable.is_some() {
        44.
    } else if palette.glass_effect {
        54.
    } else if palette.figma.is_some()
        || palette.framework.is_some()
        || palette.feishu.is_some()
        || palette.nomos.is_some()
    {
        48.
    } else {
        TOOLBAR_HEIGHT
    }
}

/// Figma 皮肤的扩展色板：点阵画布、选框蓝底、五原件光标与七组产品图标块。
#[derive(Clone, Copy, Debug)]
pub struct FigmaSkin {
    pub dot: Hsla,
    pub select_tint: Hsla,
    pub measure: Hsla,
    pub lime: Hsla,
    pub row_sync: Hsla,
    pub cursor: [Hsla; 5],
    pub tile_bg: [Hsla; 7],
    pub tile_fg: [Hsla; 7],
    pub shadow: Hsla,
    pub shadow_ring: Hsla,
    pub frame_radius: f32,
    pub field_radius: f32,
}

impl FigmaSkin {
    /// 产品图标块按仓库 ID 稳定取色：浅底 + 同色系饱和前景。
    pub fn tile(&self, index: usize) -> (Hsla, Hsla) {
        let slot = index % self.tile_bg.len();
        (self.tile_bg[slot], self.tile_fg[slot])
    }

    /// 画布上的浮动阴影：`0 2 8` 主体 + `0 0 0.5` 细描边。
    pub fn float_shadow(&self) -> Vec<BoxShadow> {
        vec![
            BoxShadow::new(px(0.), px(2.), self.shadow).blur_radius(px(8.)),
            BoxShadow::new(px(0.), px(0.), self.shadow_ring).blur_radius(px(0.5)),
        ]
    }

    /// 画框的浅阴影：主体透明度约为浮动阴影的 75%。
    pub fn frame_shadow(&self) -> Vec<BoxShadow> {
        vec![
            BoxShadow::new(px(0.), px(2.), self.shadow.opacity(0.75)).blur_radius(px(8.)),
            BoxShadow::new(px(0.), px(0.), self.shadow_ring.opacity(0.8)).blur_radius(px(0.5)),
        ]
    }
}

/// Framework 皮肤的扩展色板：铝件表面、每屏唯一的工业橙与接触线阴影。
#[derive(Clone, Copy, Debug)]
pub struct FrameworkSkin {
    pub steel: Hsla,
    pub orange: Hsla,
    pub orange_ink: Hsla,
    pub orange_wash: Hsla,
    pub ok: Hsla,
    pub contact: Hsla,
}

impl FrameworkSkin {
    /// 全系统唯一允许的阴影：被拿起模块下方的 `0 1 0` 接触线。
    pub fn contact_shadow(&self) -> Vec<BoxShadow> {
        vec![BoxShadow::new(px(0.), px(1.), self.contact).blur_radius(px(0.))]
    }
}

/// Feishu 皮肤的扩展色板：清透青蓝三色品牌、浅底深字标签、光晕与纸面轻影。
#[derive(Clone, Copy, Debug)]
pub struct FeishuSkin {
    pub primary: Hsla,
    pub teal: Hsla,
    pub teal_ink: Hsla,
    pub indigo: Hsla,
    pub ai_lilac: Hsla,
    pub blue_wash: Hsla,
    pub blue_tint: Hsla,
    pub wathet: Hsla,
    pub teal_wash: Hsla,
    pub orange_wash: Hsla,
    pub orange_ink: Hsla,
    pub purple_wash: Hsla,
    pub purple_ink: Hsla,
    pub red_wash: Hsla,
    pub red_ink: Hsla,
    pub card_border: Hsla,
    pub line_soft: Hsla,
    pub aura_blue: Hsla,
    pub aura_teal: Hsla,
    pub aura_lilac: Hsla,
    pub card_shadow: Hsla,
    pub float_shadow: Hsla,
}

impl FeishuSkin {
    /// 白纸卡片轻影：`0 1 2 rgba(31,35,41,.06)`，不浮夸。
    pub fn card_shadow(&self) -> Vec<BoxShadow> {
        vec![BoxShadow::new(px(0.), px(1.), self.card_shadow).blur_radius(px(2.))]
    }

    /// 浮层投影（菜单 / Toast / 对话框）：`0 8 24`。
    pub fn float_shadow(&self) -> Vec<BoxShadow> {
        vec![BoxShadow::new(px(0.), px(8.), self.float_shadow).blur_radius(px(24.))]
    }
}

/// Teenage Engineering 皮肤的扩展色板：铝壳机身、发丝线、黑色点阵屏与四色编码器。
#[derive(Clone, Copy, Debug)]
pub struct TeenageSkin {
    pub body: Hsla,
    pub rule: Hsla,
    pub key: Hsla,
    pub key_edge: Hsla,
    pub key_white: Hsla,
    pub screen: Hsla,
    pub screen_ink: Hsla,
    pub screen_dim: Hsla,
    pub screen_off: Hsla,
    pub orange: Hsla,
    pub orange_ink: Hsla,
    pub blue: Hsla,
    pub green: Hsla,
    pub yellow: Hsla,
    pub red: Hsla,
}

/// IKEA 皮肤的扩展色板：纸面黄价签、黑框吊牌、装配说明书与购物清单。
#[derive(Clone, Copy, Debug)]
pub struct IkeaSkin {
    pub ink: Hsla,
    pub shelf: Hsla,
    pub line: Hsla,
    pub rule: Hsla,
    pub blue: Hsla,
    pub yellow: Hsla,
    pub on_yellow: Hsla,
    pub new: Hsla,
    pub pencil_wood: Hsla,
    pub pencil_tip: Hsla,
    pub pencil_lead: Hsla,
}

fn ikea_skin(tokens: IkeaTokens) -> IkeaSkin {
    let color = skin::color;
    IkeaSkin {
        ink: color(tokens.ink),
        shelf: color(tokens.shelf),
        line: color(tokens.line),
        rule: color(tokens.rule),
        blue: color(tokens.blue),
        yellow: color(tokens.yellow),
        on_yellow: color(tokens.on_yellow),
        new: color(tokens.new),
        pencil_wood: color(tokens.pencil_wood),
        pencil_tip: color(tokens.pencil_tip),
        pencil_lead: color(tokens.pencil_lead),
    }
}

/// Monzo 皮肤的扩展色板：热珊瑚实物卡、芯片与地平线、淡彩罐与玻璃胶囊。
#[derive(Clone, Copy, Debug)]
pub struct MonzoSkin {
    pub navy: Hsla,
    pub coral: Hsla,
    pub on_coral: Hsla,
    pub coral_ink: Hsla,
    pub coral_shadow: Hsla,
    pub card_rim: Hsla,
    pub card_sheen: Hsla,
    pub card_eyebrow: Hsla,
    pub chip_fill: Hsla,
    pub chip_line: Hsla,
    pub horizon: Hsla,
    pub bar_track: Hsla,
    pub segment_track: Hsla,
    pub glass_pill: Hsla,
    pub pot_peach: Hsla,
    pub pot_mint: Hsla,
    pub pot_lilac: Hsla,
    pub pot_ink: Hsla,
    pub pot_muted: Hsla,
    pub pot_cover: Hsla,
    pub dot_done: Hsla,
    pub avatar_bg: [Hsla; 6],
    pub float_shadow: Hsla,
}

impl MonzoSkin {
    /// 规范允许的唯一卡片投影：coral 25%、blur 24、下移 12。
    pub fn card_shadow(&self) -> Vec<BoxShadow> {
        vec![BoxShadow::new(px(0.), px(12.), self.coral_shadow).blur_radius(px(24.))]
    }

    /// 浮层 / Liquid Glass 胶囊的柔和浮起阴影（白卡不使用）。
    pub fn float_shadow(&self) -> Vec<BoxShadow> {
        vec![BoxShadow::new(px(0.), px(12.), self.float_shadow).blur_radius(px(32.))]
    }
}

fn monzo_skin(tokens: MonzoTokens) -> MonzoSkin {
    let color = skin::color;
    MonzoSkin {
        navy: color(skin::Rgba::rgb(0x091723)),
        coral: color(tokens.coral),
        on_coral: color(tokens.on_coral),
        coral_ink: color(tokens.coral_ink),
        coral_shadow: color(tokens.coral_shadow),
        card_rim: color(tokens.card_rim),
        card_sheen: color(tokens.card_sheen),
        card_eyebrow: color(tokens.card_eyebrow),
        chip_fill: color(tokens.chip_fill),
        chip_line: color(tokens.chip_line),
        horizon: color(tokens.horizon),
        bar_track: color(tokens.bar_track),
        segment_track: color(tokens.segment_track),
        glass_pill: color(tokens.glass_pill),
        pot_peach: color(tokens.pot_peach),
        pot_mint: color(tokens.pot_mint),
        pot_lilac: color(tokens.pot_lilac),
        pot_ink: color(tokens.pot_ink),
        pot_muted: color(tokens.pot_muted),
        pot_cover: color(tokens.pot_cover),
        dot_done: color(tokens.dot_done),
        avatar_bg: tokens.avatar_bg.map(color),
        float_shadow: color(tokens.float_shadow),
    }
}

/// PlayStation 皮肤的扩展色板：深海光场、玻璃面、焦点框、四键符号与 × 按键蓝。
#[derive(Clone, Copy, Debug)]
pub struct PlaystationSkin {
    pub abyss: Hsla,
    pub beam: Hsla,
    pub glass: Hsla,
    pub glass_rim: Hsla,
    pub glass_strong: Hsla,
    pub white: Hsla,
    pub mist: Hsla,
    pub ps_blue: Hsla,
    pub glow: Hsla,
    pub symbol_triangle: Hsla,
    pub symbol_circle: Hsla,
    pub symbol_cross: Hsla,
    pub symbol_square: Hsla,
    pub focus_ring: Hsla,
    pub focus_gap: Hsla,
    pub row_selected: Hsla,
    pub needle_dim: Hsla,
    pub bar_track: Hsla,
    pub tile: Hsla,
    pub tile_rim: Hsla,
    pub float_shadow: Hsla,
}

impl PlaystationSkin {
    /// 玻璃浮层的克制冷影（卡片与列表本身无投影）。
    pub fn float_shadow(&self) -> Vec<BoxShadow> {
        vec![BoxShadow::new(px(0.), px(10.), self.float_shadow).blur_radius(px(28.))]
    }
}

fn playstation_skin(tokens: PlaystationTokens) -> PlaystationSkin {
    let color = skin::color;
    PlaystationSkin {
        abyss: color(tokens.abyss),
        beam: color(tokens.beam),
        glass: color(tokens.glass),
        glass_rim: color(tokens.glass_rim),
        glass_strong: color(tokens.glass_strong),
        white: color(tokens.white),
        mist: color(tokens.mist),
        ps_blue: color(tokens.ps_blue),
        glow: color(tokens.glow),
        symbol_triangle: color(tokens.symbol_triangle),
        symbol_circle: color(tokens.symbol_circle),
        symbol_cross: color(tokens.symbol_cross),
        symbol_square: color(tokens.symbol_square),
        focus_ring: color(tokens.focus_ring),
        focus_gap: color(tokens.focus_gap),
        row_selected: color(tokens.row_selected),
        needle_dim: color(tokens.needle_dim),
        bar_track: color(tokens.bar_track),
        tile: color(tokens.tile),
        tile_rim: color(tokens.tile_rim),
        float_shadow: color(tokens.float_shadow),
    }
}

/// Tailscale 皮肤的扩展色板：暖白纸、白卡描边、蓝 / 绿语义色、点阵画布与近黑锚点。
#[derive(Clone, Copy, Debug)]
pub struct TailscaleSkin {
    pub ink0: Hsla,
    pub edge: Hsla,
    pub blue_wash: Hsla,
    pub blue_ink: Hsla,
    pub green: Hsla,
    pub anchor: Hsla,
    pub on_anchor: Hsla,
    pub grid_dot: Hsla,
    pub bar_track: Hsla,
    pub card_shadow_color: Hsla,
    pub float_shadow_color: Hsla,
}

impl TailscaleSkin {
    /// 规范允许的白卡轻影：`0 1 2 rgba(31,30,30,.05)`（暗色为黑 25%）。
    pub fn card_shadow(&self) -> Vec<BoxShadow> {
        vec![BoxShadow::new(px(0.), px(1.), self.card_shadow_color).blur_radius(px(2.))]
    }

    /// 浮层轻影：`0 6 18`，保持纸面的安静，不做大投影。
    pub fn float_shadow(&self) -> Vec<BoxShadow> {
        vec![BoxShadow::new(px(0.), px(6.), self.float_shadow_color).blur_radius(px(18.))]
    }
}

fn tailscale_skin(tokens: TailscaleTokens) -> TailscaleSkin {
    let color = skin::color;
    TailscaleSkin {
        ink0: color(tokens.ink0),
        edge: color(tokens.edge),
        blue_wash: color(tokens.blue_wash),
        blue_ink: color(tokens.blue_ink),
        green: color(tokens.green),
        anchor: color(tokens.anchor),
        on_anchor: color(tokens.on_anchor),
        grid_dot: color(tokens.grid_dot),
        bar_track: color(tokens.bar_track),
        card_shadow_color: color(tokens.card_shadow),
        float_shadow_color: color(tokens.float_shadow),
    }
}

/// Procreate 皮肤的扩展色板：两层黑、炭灰工具层、浮出面板与唯一选中蓝。
#[derive(Clone, Copy, Debug)]
pub struct ProcreateSkin {
    pub void: Hsla,
    pub bg: Hsla,
    pub chrome: Hsla,
    pub panel: Hsla,
    pub ink: Hsla,
    pub ink2: Hsla,
    pub ink3: Hsla,
    pub hair: Hsla,
    pub blue: Hsla,
    pub on_blue: Hsla,
    pub grid: Hsla,
    pub canvas_line: Hsla,
    pub canvas_ink2: Hsla,
    pub row_selected: Hsla,
    pub row_hover: Hsla,
    pub scale_track: Hsla,
    pub stroke: Hsla,
    pub dock: Hsla,
    pub knob_core: Hsla,
    pub float_shadow: Hsla,
}

impl ProcreateSkin {
    /// 浮出面板 / 对话框 / Toast 的轻柔影（画布与列表本身不加）。
    pub fn float_shadow(&self) -> Vec<BoxShadow> {
        vec![BoxShadow::new(px(0.), px(12.), self.float_shadow).blur_radius(px(32.))]
    }
}

fn procreate_skin(tokens: ProcreateTokens) -> ProcreateSkin {
    let color = skin::color;
    ProcreateSkin {
        void: color(tokens.void),
        bg: color(tokens.bg),
        chrome: color(tokens.chrome),
        panel: color(tokens.panel),
        ink: color(tokens.ink),
        ink2: color(tokens.ink2),
        ink3: color(tokens.ink3),
        hair: color(tokens.hair),
        blue: color(tokens.blue),
        on_blue: color(tokens.on_blue),
        grid: color(tokens.grid),
        canvas_line: color(tokens.canvas_line),
        canvas_ink2: color(tokens.canvas_ink2),
        row_selected: color(tokens.row_selected),
        row_hover: color(tokens.row_hover),
        scale_track: color(tokens.scale_track),
        stroke: color(tokens.stroke),
        dock: color(tokens.dock),
        knob_core: color(tokens.knob_core),
        float_shadow: color(tokens.float_shadow),
    }
}

/// Amie 皮肤的扩展色板：暖白纸、墨灰、珊瑚与六组事件粉彩（Hsla 化）。
#[derive(Clone, Copy, Debug)]
pub struct AmieSkin {
    pub paper: Hsla,
    pub card: Hsla,
    pub ink: Hsla,
    pub muted: Hsla,
    pub faint: Hsla,
    pub hairline: Hsla,
    pub edge_line: Hsla,
    pub coral: Hsla,
    pub coral_ink: Hsla,
    pub icon_bg: Hsla,
    pub card_shadow_color: Hsla,
    pub card_shadow_soft: Hsla,
    pub lift_shadow_color: Hsla,
    pub fill: [Hsla; 6],
    pub ink_on_fill: [Hsla; 6],
    pub edge: [Hsla; 6],
}

impl AmieSkin {
    /// 按榜单顺序循环的粉彩三件套：(fill, ink_on_fill, edge)。
    pub fn pastel(&self, index: usize) -> (Hsla, Hsla, Hsla) {
        let slot = index % 6;
        (self.fill[slot], self.ink_on_fill[slot], self.edge[slot])
    }

    /// 浮起物的双层柔影：`black 6% y4 r16` + `black 4% y1 r2`。
    pub fn card_shadow(&self) -> Vec<BoxShadow> {
        vec![
            BoxShadow::new(px(0.), px(4.), self.card_shadow_color).blur_radius(px(16.)),
            BoxShadow::new(px(0.), px(1.), self.card_shadow_soft).blur_radius(px(2.)),
        ]
    }

    /// 「拎起的块」浮起阴影：`black 12% y12 r22`。
    pub fn lift_shadow(&self) -> Vec<BoxShadow> {
        vec![BoxShadow::new(px(0.), px(12.), self.lift_shadow_color).blur_radius(px(22.))]
    }

    /// 键帽底部 1.5pt 深一档阴影边（无模糊）。
    pub fn key_edge_shadow(&self) -> Vec<BoxShadow> {
        vec![BoxShadow::new(px(0.), px(1.5), self.edge_line).blur_radius(px(0.))]
    }
}

fn amie_skin(tokens: AmieTokens) -> AmieSkin {
    let color = skin::color;
    AmieSkin {
        paper: color(tokens.paper),
        card: color(tokens.card),
        ink: color(tokens.ink),
        muted: color(tokens.muted),
        faint: color(tokens.faint),
        hairline: color(tokens.hairline),
        edge_line: color(tokens.edge_line),
        coral: color(tokens.coral),
        coral_ink: color(tokens.coral_ink),
        icon_bg: color(tokens.icon_bg),
        card_shadow_color: color(tokens.card_shadow),
        card_shadow_soft: color(tokens.card_shadow_soft),
        lift_shadow_color: color(tokens.lift_shadow),
        fill: tokens.fill.map(color),
        ink_on_fill: tokens.ink_on_fill.map(color),
        edge: tokens.edge.map(color),
    }
}

/// Nomos 皮肤的扩展色板：镀银表盘、磨砂镀层、印刷黑、石墨灰、回火蓝钢与日历红。
#[derive(Clone, Copy, Debug)]
pub struct NomosSkin {
    pub silver: Hsla,
    pub frosted: Hsla,
    pub print: Hsla,
    pub graphite: Hsla,
    pub blue: Hsla,
    pub red: Hsla,
    pub rule: Hsla,
    pub rule_soft: Hsla,
    pub stripe: Hsla,
}

/// Playdate 皮肤的扩展色板：明黄机身、1-bit 反射屏、丝印黑、机身暗部与像素黑。
#[derive(Clone, Copy, Debug)]
pub struct PlaydateSkin {
    pub body: Hsla,
    pub screen: Hsla,
    pub ink: Hsla,
    pub shade: Hsla,
    pub pixel: Hsla,
}

fn playdate_skin(tokens: PlaydateTokens) -> PlaydateSkin {
    let color = skin::color;
    PlaydateSkin {
        body: color(tokens.body),
        screen: color(tokens.screen),
        ink: color(tokens.ink),
        shade: color(tokens.shade),
        pixel: color(tokens.pixel),
    }
}

/// reMarkable-inspired 皮肤的扩展色板：纸、墨、石墨灰、荧光笔与 Folio 布面纹理。
#[derive(Clone, Copy, Debug)]
pub struct RemarkableSkin {
    pub paper: Hsla,
    pub sheet: Hsla,
    pub ink: Hsla,
    pub graphite: Hsla,
    pub highlighter: Hsla,
    pub dot: Hsla,
    pub rule: Hsla,
    pub hairline: Hsla,
    pub contact: Hsla,
    pub folio: Hsla,
    pub weave: Hsla,
    /// 荧光笔笔触起点 / 终点不透明度：亮色 0.58→0.82，暗色降到 0.30→0.42 保住浅墨字对比度。
    pub hl_alpha_start: f32,
    pub hl_alpha_end: f32,
}

impl RemarkableSkin {
    /// 纸的接触投影：规范 `0 1 0`，Ink 6%，模糊半径 0（纸几乎没有厚度）。
    pub fn paper_shadow(&self) -> Vec<BoxShadow> {
        vec![BoxShadow::new(px(0.), px(1.), self.contact).blur_radius(px(0.))]
    }
}

fn remarkable_skin(tokens: RemarkableTokens, dark: bool) -> RemarkableSkin {
    let color = skin::color;
    RemarkableSkin {
        paper: color(tokens.paper),
        sheet: color(tokens.sheet),
        ink: color(tokens.ink),
        graphite: color(tokens.graphite),
        highlighter: color(tokens.highlighter),
        dot: color(tokens.dot),
        rule: color(tokens.rule),
        hairline: color(tokens.hairline),
        contact: color(tokens.contact),
        folio: color(tokens.folio),
        weave: color(tokens.weave),
        hl_alpha_start: if dark { 0.33 } else { 0.58 },
        hl_alpha_end: if dark { 0.46 } else { 0.82 },
    }
}

fn nomos_skin(tokens: NomosTokens) -> NomosSkin {
    let color = skin::color;
    NomosSkin {
        silver: color(tokens.silver),
        frosted: color(tokens.frosted),
        print: color(tokens.print),
        graphite: color(tokens.graphite),
        blue: color(tokens.blue),
        red: color(tokens.red),
        rule: color(tokens.rule),
        rule_soft: color(tokens.rule_soft),
        stripe: color(tokens.stripe),
    }
}

fn teenage_skin(tokens: TeenageTokens) -> TeenageSkin {
    let color = skin::color;
    TeenageSkin {
        body: color(tokens.body),
        rule: color(tokens.rule),
        key: color(tokens.key),
        key_edge: color(tokens.key_edge),
        key_white: color(tokens.key_white),
        screen: color(tokens.screen),
        screen_ink: color(tokens.screen_ink),
        screen_dim: color(tokens.screen_dim),
        screen_off: color(tokens.screen_off),
        orange: color(tokens.orange),
        orange_ink: color(tokens.orange_ink),
        blue: color(tokens.blue),
        green: color(tokens.green),
        yellow: color(tokens.yellow),
        red: color(tokens.red),
    }
}

fn feishu_skin(tokens: FeishuTokens) -> FeishuSkin {
    let color = skin::color;
    FeishuSkin {
        primary: color(tokens.primary),
        teal: color(tokens.teal),
        teal_ink: color(tokens.teal_ink),
        indigo: color(tokens.indigo),
        ai_lilac: color(tokens.ai_lilac),
        blue_wash: color(tokens.blue_wash),
        blue_tint: color(tokens.blue_tint),
        wathet: color(tokens.wathet),
        teal_wash: color(tokens.teal_wash),
        orange_wash: color(tokens.orange_wash),
        orange_ink: color(tokens.orange_ink),
        purple_wash: color(tokens.purple_wash),
        purple_ink: color(tokens.purple_ink),
        red_wash: color(tokens.red_wash),
        red_ink: color(tokens.red_ink),
        card_border: color(tokens.card_border),
        line_soft: color(tokens.line_soft),
        aura_blue: color(tokens.aura_blue),
        aura_teal: color(tokens.aura_teal),
        aura_lilac: color(tokens.aura_lilac),
        card_shadow: color(tokens.card_shadow),
        float_shadow: color(tokens.float_shadow),
    }
}

fn framework_skin(tokens: FrameworkTokens) -> FrameworkSkin {
    let color = skin::color;
    FrameworkSkin {
        steel: color(tokens.steel),
        orange: color(tokens.orange),
        orange_ink: color(tokens.orange_ink),
        orange_wash: color(tokens.orange_wash),
        ok: color(tokens.ok),
        contact: color(tokens.contact),
    }
}

fn figma_skin(tokens: FigmaTokens) -> FigmaSkin {
    let color = skin::color;
    FigmaSkin {
        dot: color(tokens.dot),
        select_tint: color(tokens.select_tint),
        measure: color(tokens.measure),
        lime: color(tokens.lime),
        row_sync: color(tokens.row_sync),
        cursor: tokens.cursor.map(color),
        tile_bg: tokens.tile_bg.map(color),
        tile_fg: tokens.tile_fg.map(color),
        shadow: color(tokens.shadow),
        shadow_ring: color(tokens.shadow_ring),
        frame_radius: tokens.frame_radius,
        field_radius: tokens.field_radius,
    }
}

/// 中文与通用标签的强调字重。
///
/// 组件库会把请求 500 的「Segoe UI Variable Text」解析到 Semibold 命名实例，
/// 中文回退到微软雅黑时随之落到粗体；规范要求中文标题不超过 medium(500) 的
/// 轻盈观感，因此中文标签统一用常规字重，层次交给字号与颜色。
pub const LABEL_WEIGHT: FontWeight = FontWeight::NORMAL;
/// 数字与拉丁字母标题的强调字重（Segoe UI Variable Display）。
pub const TITLE_WEIGHT: FontWeight = FontWeight::MEDIUM;

thread_local! {
    /// 当前皮肤由 `apply` 写入；`Palette::current` 与缓存键都读取它。
    static ACTIVE_SKIN: RefCell<SkinPref> = RefCell::new(SkinPref::default());
}

/// CSS cubic-bezier 曲线在 `t` 处的取值。
/// 用于让分段控件的滑动与图标动效使用同一条缓动曲线。
pub fn bezier(x1: f32, y1: f32, x2: f32, y2: f32, t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    let curve = |a: f32, b: f32, s: f32| {
        let u = 1. - s;
        3. * u * u * s * a + 3. * u * s * s * b + s * s * s
    };
    // 二分求解 x(s) = t；这里用到的曲线在 x 方向单调。
    let (mut low, mut high) = (0f32, 1f32);
    for _ in 0..24 {
        let mid = (low + high) / 2.;
        if curve(x1, x2, mid) < t {
            low = mid;
        } else {
            high = mid;
        }
    }
    curve(y1, y2, (low + high) / 2.)
}

/// 减速入场曲线。
pub fn ease_out(t: f32) -> f32 {
    bezier(0.1, 0.9, 0.2, 1., t)
}

/// 页面/图标的入场曲线：起步快、收尾缓。
pub fn ease_enter(t: f32) -> f32 {
    bezier(0.33, 1., 0.68, 1., t)
}

/// 两个位置之间移动的曲线（分段控件滑动使用）。
pub fn ease_move(t: f32) -> f32 {
    bezier(0.33, 0., 0.1, 1., t)
}

/// 按比例混合两个颜色（按 alpha 加权）。
pub fn mix(from: Hsla, to: Hsla, t: f32) -> Hsla {
    let (a, b) = (
        gpui_kit::gpui::Rgba::from(from),
        gpui_kit::gpui::Rgba::from(to),
    );
    let t = t.clamp(0., 1.);
    let alpha = a.a + (b.a - a.a) * t;
    if alpha <= 0. {
        return gpui_kit::gpui::transparent_black();
    }
    let channel = |x: f32, y: f32| (x * a.a + (y * b.a - x * a.a) * t) / alpha;
    gpui_kit::gpui::Rgba {
        r: channel(a.r, b.r),
        g: channel(a.g, b.g),
        b: channel(a.b, b.b),
        a: alpha,
    }
    .into()
}

/// 组件语义色（共享 `ComponentColors` 的 GPUI 映射）：分段胶囊、输入框、导航、Toast、菜单。
#[derive(Clone, Copy, Debug)]
pub struct Components {
    pub choice_track: Hsla,
    pub choice_pill: Hsla,
    pub choice_pill_text: Hsla,
    pub choice_text: Hsla,
    pub choice_pill_border: Hsla,
    pub input_bg: Hsla,
    pub input_border: Hsla,
    pub input_focus_border: Hsla,
    pub nav_selected_bg: Hsla,
    pub nav_selected_fg: Hsla,
    pub nav_selected_border: Hsla,
    pub toast_bg: Hsla,
    pub toast_fg: Hsla,
    pub toast_border: Hsla,
    pub menu_bg: Hsla,
    pub menu_hover: Hsla,
    pub shadow: bool,
}

/// 把半透明顶层叠在不透明底层上，返回不透明合成色。
pub fn blend_over(base: Hsla, top: Hsla) -> Hsla {
    let (b, t) = (
        gpui_kit::gpui::Rgba::from(base),
        gpui_kit::gpui::Rgba::from(top),
    );
    if t.a <= 0. {
        return base;
    }
    if t.a >= 1. {
        return top;
    }
    gpui_kit::gpui::Rgba {
        r: t.r * t.a + b.r * (1. - t.a),
        g: t.g * t.a + b.g * (1. - t.a),
        b: t.b * t.a + b.b * (1. - t.a),
        a: 1.,
    }
    .into()
}

/// 顶部内受光描边：1px 顶部高光，模拟玻璃/卡片顶缘的镜面反射。
fn rim_highlight(color: Hsla) -> BoxShadow {
    BoxShadow {
        color,
        offset: point(px(0.), px(1.)),
        blur_radius: px(0.),
        spread_radius: px(0.),
        inset: true,
    }
}

/// 柔和投影：y 偏移与模糊半径按图 1 级内容层（y 8 / r 18）。
fn soft_shadow(color: Hsla, y: f32, blur: f32) -> BoxShadow {
    BoxShadow::new(px(0.), px(y), color).blur_radius(px(blur))
}

#[derive(Clone, Copy, Debug)]
pub struct Palette {
    /// 主文字（ink #EDEDEF / 亮色 #1B1B1F）。
    pub ink: Hsla,
    /// 次级文字（ink-2）。
    pub ink2: Hsla,
    /// 三级/时间戳文字（ink-3）。
    pub ink3: Hsla,
    /// 画布（暖灰近黑 #0E0E10，不是纯黑）。
    pub canvas: Hsla,
    /// 数据面板/命令面板底色（surface-1 #161618）。
    pub surface1: Hsla,
    /// 选中、按压（surface-2 #1D1D20）。
    pub surface2: Hsla,
    /// 7% 白描边（light 为 7% 黑）。
    pub hairline: Hsla,
    /// 12% 白描边，用于浮层边界与强调描边。
    pub hairline_strong: Hsla,
    /// 指针悬停的白色透明度层面。
    pub hover: Hsla,
    /// 按压色。
    pub press: Hsla,
    /// 次级控件底色（白 5%）。
    pub control: Hsla,
    pub control_hover: Hsla,
    /// 主题蓝（原应用强调色：亮色 #2B62EF / 暗色 #497EF7），只给选中态、唯一主按钮与进度强调。
    pub accent: Hsla,
    /// 可读的强调色文字（与原强调色同色）。
    pub accent_ink: Hsla,
    pub on_accent: Hsla,
    /// 唯一主按钮底色与文字；单色皮肤为反白胶囊。
    pub action: Hsla,
    pub on_action: Hsla,
    pub action_hover: Hsla,
    pub action_active: Hsla,
    /// 点阵未亮点与反白块（阶段二点阵/反白组件使用）。
    pub dot_off: Hsla,
    pub paper: Hsla,
    pub on_paper: Hsla,
    pub paper_dot_off: Hsla,
    pub red: Hsla,
    /// 当前解析的皮肤 ID、形状、图形与字体策略。
    pub skin: &'static str,
    pub shape: ShapeTokens,
    pub motif: MotifTokens,
    pub typography: TypographyTokens,
    /// 健康/已同步（ok #4CB782）。
    pub ok: Hsla,
    /// 落后/警告（warn #F0BF4C）。
    pub warn: Hsla,
    /// 异常/紧急（urgent #F2784B）。
    pub urgent: Hsla,
    pub on_urgent: Hsla,
    /// 不透明浮层面板色。
    pub flyout: Hsla,
    /// 通知/提示浮层色。
    pub tip: Hsla,
    /// 模态遮罩。
    pub scrim: Hsla,
    pub scroll_thumb: Hsla,
    pub scroll_thumb_hover: Hsla,
    /// 空气底与玻璃材质令牌；非玻璃皮肤回退为不透明表面且 `glass_effect = false`。
    pub air_ice: Hsla,
    pub air_silver: Hsla,
    pub air_mint: Hsla,
    pub layer: Hsla,
    pub layer_strong: Hsla,
    pub rim_top: Hsla,
    pub rim_bottom: Hsla,
    pub glass: Hsla,
    pub glass_strong: Hsla,
    pub glass_hover: Hsla,
    pub glass_press: Hsla,
    pub glass_rim_top: Hsla,
    pub glass_rim_bottom: Hsla,
    pub ink_rim_top: Hsla,
    pub ink_rim_bottom: Hsla,
    pub jade: Hsla,
    pub jade_wash: Hsla,
    pub ember: Hsla,
    pub ember_wash: Hsla,
    pub shadow: Hsla,
    pub shadow_strong: Hsla,
    pub glass_effect: bool,
    /// 内容层叠在空气底上的不透明合成色（表头/列缘等固定区域覆盖使用）。
    pub surface: Hsla,
    pub components: Components,
    /// Figma 皮肤扩展色板；其他皮肤为 `None`。
    pub amie: Option<AmieSkin>,
    pub figma: Option<FigmaSkin>,
    /// Framework 皮肤扩展色板；其他皮肤为 `None`。
    pub framework: Option<FrameworkSkin>,
    /// Feishu 皮肤扩展色板；其他皮肤为 `None`。
    pub feishu: Option<FeishuSkin>,
    /// Teenage Engineering 皮肤扩展色板；其他皮肤为 `None`。
    pub teenage: Option<TeenageSkin>,
    /// Nomos 皮肤扩展色板；其他皮肤为 `None`。
    pub nomos: Option<NomosSkin>,
    /// reMarkable-inspired 皮肤扩展色板；其他皮肤为 `None`。
    pub remarkable: Option<RemarkableSkin>,
    /// Playdate 皮肤扩展色板；其他皮肤为 `None`。
    pub playdate: Option<PlaydateSkin>,
    /// IKEA 皮肤扩展色板；其他皮肤为 `None`。
    pub ikea: Option<IkeaSkin>,
    /// Monzo 皮肤扩展色板；其他皮肤为 `None`。
    pub monzo: Option<MonzoSkin>,
    /// PlayStation 皮肤扩展色板；其他皮肤为 `None`。
    pub playstation: Option<PlaystationSkin>,
    /// Tailscale 皮肤扩展色板；其他皮肤为 `None`。
    pub tailscale: Option<TailscaleSkin>,
    /// Procreate 皮肤扩展色板；其他皮肤为 `None`。
    pub procreate: Option<ProcreateSkin>,
    pub dark: bool,
}

impl Palette {
    pub fn current(cx: &App) -> Self {
        thread_local! {
            static CACHE: Cell<Option<(&'static str, ThemeMode, Palette)>> =
                const { Cell::new(None) };
        }
        let skin = ACTIVE_SKIN.with(|active| active.borrow().clone());
        let resolved_id = gfs_skin::find(skin.as_str())
            .map(|spec| spec.id)
            .unwrap_or(gfs_skin::DEFAULT_SKIN_ID);
        let mode = cx.theme().mode;
        if let Some((cached_skin, cached_mode, palette)) = CACHE.get()
            && cached_skin == resolved_id
            && cached_mode == mode
        {
            return palette;
        }
        let palette = Self::resolve(skin, mode == ThemeMode::Dark);
        CACHE.set(Some((palette.skin, mode, palette)));
        palette
    }

    /// 纯函数解析：皮肤 × 明暗 → 共享令牌 → GPUI 颜色。
    pub fn resolve(skin: SkinPref, dark: bool) -> Self {
        let resolved = gfs_skin::resolve(skin.as_str(), skin::ColorScheme::from_dark(dark));
        let p = resolved.palette;
        let m = resolved.materials;
        let cp = resolved.components;
        let color = skin::color;
        let canvas = color(p.canvas);
        let layer = color(m.layer);
        let is_remarkable = resolved.remarkable.is_some();
        let is_amie = resolved.amie.is_some();
        let is_playstation = resolved.playstation.is_some();
        Self {
            ink: color(p.ink),
            ink2: color(p.ink2),
            ink3: color(p.ink3),
            canvas,
            surface1: color(p.surface1),
            surface2: color(p.surface2),
            hairline: color(p.hairline),
            hairline_strong: color(p.hairline_strong),
            hover: color(p.hover),
            press: color(p.press),
            control: color(p.control),
            control_hover: color(p.control_hover),
            accent: color(p.accent),
            accent_ink: color(p.accent_ink),
            on_accent: color(p.on_accent),
            action: color(p.action),
            on_action: color(p.on_action),
            action_hover: color(p.action_hover),
            action_active: color(p.action_active),
            dot_off: color(p.dot_off),
            paper: color(p.paper),
            on_paper: color(p.on_paper),
            paper_dot_off: color(p.paper_dot_off),
            red: color(p.red),
            skin: resolved.id,
            shape: resolved.shape,
            motif: resolved.motif,
            typography: resolved.typography,
            ok: color(p.ok),
            warn: color(p.warn),
            urgent: color(p.urgent),
            on_urgent: color(p.on_urgent),
            flyout: color(p.flyout),
            tip: color(p.tip),
            scrim: color(p.scrim),
            scroll_thumb: color(p.scroll_thumb),
            scroll_thumb_hover: color(p.scroll_thumb_hover),
            air_ice: color(m.air_ice),
            air_silver: color(m.air_silver),
            air_mint: color(m.air_mint),
            layer,
            layer_strong: color(m.layer_strong),
            rim_top: color(m.rim_top),
            rim_bottom: color(m.rim_bottom),
            glass: color(m.glass),
            glass_strong: color(m.glass_strong),
            glass_hover: color(m.glass_hover),
            glass_press: color(m.glass_press),
            glass_rim_top: color(m.glass_rim_top),
            glass_rim_bottom: color(m.glass_rim_bottom),
            ink_rim_top: color(m.ink_rim_top),
            ink_rim_bottom: color(m.ink_rim_bottom),
            jade: color(m.jade),
            jade_wash: color(m.jade_wash),
            ember: color(m.ember),
            ember_wash: color(m.ember_wash),
            shadow: color(m.shadow),
            shadow_strong: color(m.shadow_strong),
            glass_effect: m.glass_effect,
            surface: if is_amie || is_remarkable {
                canvas
            } else if is_playstation {
                // 列缘 / 表头覆盖使用不透明玻璃实面，避免半透明叠层透出底下的线。
                resolved
                    .playstation
                    .map_or(color(p.surface1), |ps| color(ps.glass_strong))
            } else if m.glass_effect {
                blend_over(canvas, layer)
            } else {
                color(p.surface1)
            },
            components: Components {
                choice_track: color(cp.choice_track),
                choice_pill: color(cp.choice_pill),
                choice_pill_text: color(cp.choice_pill_text),
                choice_text: color(cp.choice_text),
                choice_pill_border: color(cp.choice_pill_border),
                input_bg: color(cp.input_bg),
                input_border: color(cp.input_border),
                input_focus_border: color(cp.input_focus_border),
                nav_selected_bg: color(cp.nav_selected_bg),
                nav_selected_fg: color(cp.nav_selected_fg),
                nav_selected_border: color(cp.nav_selected_border),
                toast_bg: color(cp.toast_bg),
                toast_fg: color(cp.toast_fg),
                toast_border: color(cp.toast_border),
                menu_bg: color(cp.menu_bg),
                menu_hover: color(cp.menu_hover),
                shadow: cp.shadow,
            },
            amie: resolved.amie.map(amie_skin),
            figma: resolved.figma.map(figma_skin),
            framework: resolved.framework.map(framework_skin),
            feishu: resolved.feishu.map(feishu_skin),
            teenage: resolved.teenage.map(teenage_skin),
            nomos: resolved.nomos.map(nomos_skin),
            remarkable: resolved
                .remarkable
                .map(|tokens| remarkable_skin(tokens, dark)),
            playdate: resolved.playdate.map(playdate_skin),
            ikea: resolved.ikea.map(ikea_skin),
            monzo: resolved.monzo.map(monzo_skin),
            playstation: resolved.playstation.map(playstation_skin),
            tailscale: resolved.tailscale.map(tailscale_skin),
            procreate: resolved.procreate.map(procreate_skin),
            dark,
        }
    }

    /// 内容卡片圆角（Apple 26pt；其他皮肤保持各自 panel_radius）。
    pub fn card_radius(&self) -> f32 {
        self.shape.panel_radius
    }

    /// 卡片内 14pt 内边距下的同心 tile 圆角。
    pub fn tile_radius(&self) -> f32 {
        (self.shape.panel_radius - 14.).max(6.)
    }

    /// 卡片内 10pt 内边距下的同心 tile 圆角（指标 tile、图表槽）。
    pub fn tile_radius_lg(&self) -> f32 {
        (self.shape.panel_radius - 10.).max(8.)
    }

    /// 内容卡片：Apple 使用近白半透明层 + 受光描边 + 极轻投影；Figma 为白底 + 1px 发丝线；
    /// 其他皮肤保持不透明面板。
    pub fn card(&self, div: Div) -> Div {
        if self.amie.is_some() {
            // 暖白日历纸：时间网格直接印在纸底上，不套外层白卡（浮起卡由 paper_card 画）。
            return div;
        }
        if self.monzo.is_some() {
            // 白色圆角账本卡：22pt 圆角、无硬描边、无阴影，靠 #EEF1F5 底色差分层。
            return div.rounded(px(self.shape.panel_radius)).bg(self.surface1);
        }
        if let Some(procreate) = self.procreate {
            // 浮出面板 13pt 圆角 + 炭灰 / 白色面 + 发丝线，无投影（只有浮层带柔影）。
            return div
                .rounded(px(self.shape.panel_radius))
                .border_1()
                .border_color(procreate.hair)
                .bg(procreate.panel);
        }
        if let Some(ts) = self.tailscale {
            // 暖白纸上的白卡：10 圆角、1px edge 描边、唯一的 0 1 2 轻影（anchor 5%）。
            return div
                .rounded(px(self.shape.panel_radius))
                .border_1()
                .border_color(ts.edge)
                .bg(self.surface1)
                .shadow(ts.card_shadow());
        }
        if let Some(ps) = self.playstation {
            // 玻璃面：20pt 圆角、Glass 半透明底 + 1px 受光细边；无卡片投影。
            return div
                .rounded(px(self.shape.panel_radius))
                .border_1()
                .border_color(ps.glass_rim)
                .bg(ps.glass);
        }
        if self.ikea.is_some() {
            // 纸面物件：直角白纸 + 1.5pt 墨线框（以 2px 近似），无投影、无渐变。
            return div
                .rounded(px(self.shape.panel_radius))
                .border_2()
                .border_color(self.ink)
                .bg(self.surface1);
        }
        if self.playdate.is_some() {
            // 掌机语言：内容放进一块反射屏——银灰底 + 2pt 丝印墨描边 + 8pt 圆角，无模糊投影。
            return div
                .rounded(px(self.shape.panel_radius))
                .border_2()
                .border_color(self.ink)
                .bg(self.surface1);
        }
        if self.remarkable.is_some() {
            // 一页被认真写过的纸：页面本体直接印在 Paper 底上，模板只画在 Sheet 纸页内部。
            return div;
        }
        if self.nomos.is_some() {
            // 页面就是表盘：没有卡片、没有描边、没有阴影，内容直接印在镀银底色上。
            return div;
        }
        if self.teenage.is_some() {
            // 铝壳说明书：白页 / 机身块平涂 + 1px 发丝线 + tile 圆角 12，无投影。
            return div
                .rounded(px(self.shape.panel_radius))
                .border_1()
                .border_color(self.hairline)
                .bg(self.surface1);
        }
        if let Some(skin) = self.feishu {
            // 白纸卡片：白底 + 1px #E4E6EA 描边 + 圆角 12 + 极轻阴影。
            return div
                .rounded(px(self.shape.panel_radius))
                .border_1()
                .border_color(skin.card_border)
                .bg(self.surface1)
                .shadow(skin.card_shadow());
        }
        if self.framework.is_some() {
            // 工程纸面：sheet 底 + 发丝线描边 + 图纸面板圆角 12，不加投影。
            return div
                .rounded(px(self.shape.panel_radius))
                .border_1()
                .border_color(self.hairline)
                .bg(self.surface1);
        }
        if self.figma.is_some() {
            return div
                .rounded(px(self.shape.panel_radius))
                .border_1()
                .border_color(self.hairline)
                .bg(self.surface1);
        }
        if self.glass_effect {
            div.rounded(px(self.card_radius()))
                .bg(self.layer)
                .border_1()
                .border_color(self.rim_bottom)
                .shadow(vec![
                    soft_shadow(self.shadow, 8., 18.),
                    rim_highlight(self.rim_top),
                ])
        } else {
            div.rounded(px(self.card_radius()))
                .border_1()
                .border_color(self.hairline)
                .bg(self.surface1)
        }
    }

    /// 悬浮玻璃条（侧栏、操作条、弹层）：半透明玻璃染 + 受光描边 + 柔和阴影。
    pub fn glass_bar(&self, div: Div, radius: f32) -> Div {
        if self.glass_effect {
            div.rounded(px(radius))
                .bg(self.glass_strong)
                .border_1()
                .border_color(self.glass_rim_bottom)
                .shadow(vec![
                    soft_shadow(self.shadow, 6., 20.),
                    rim_highlight(self.glass_rim_top),
                ])
        } else {
            div.rounded(px(radius))
                .border_1()
                .border_color(self.hairline)
                .bg(self.surface1)
        }
    }

    /// 玻璃面控件（按钮、输入框、玻璃圆钮）：半透明浅面 + 顶部受光描边，不叠加投影。
    pub fn glass_control(&self, div: Div, radius: f32) -> Div {
        if self.glass_effect {
            div.rounded(px(radius))
                .bg(self.glass)
                .border_1()
                .border_color(self.glass_rim_bottom)
                .shadow(vec![rim_highlight(self.glass_rim_top)])
        } else {
            div.rounded(px(radius))
                .border_1()
                .border_color(self.hairline_strong)
                .bg(self.control)
        }
    }

    pub fn weight(&self, weight: skin::FontWeightToken) -> FontWeight {
        skin::weight(weight)
    }

    /// 状态语义色。默认皮肤保留彩色；单色皮肤回到点/环/描边的单色语言。
    pub fn status(&self, kind: gfs_model::StatusKind) -> Hsla {
        use gfs_model::StatusKind::*;
        match self.motif.status_symbol {
            skin::StatusSymbolStyle::Semantic => match kind {
                Behind => self.warn,
                Ahead => self.ink2,
                Latest | Synced => self.ok,
                Problem => self.urgent,
                Checking => self.accent_ink,
                Unknown => self.ink3,
            },
            skin::StatusSymbolStyle::Monochrome => match kind {
                Behind | Problem => self.ink,
                Ahead | Checking => self.ink2,
                Latest | Synced => self.ink2,
                Unknown => self.ink3,
            },
        }
    }

    /// 分区标题与禁用占位用的低对比文字。
    pub fn dim(&self) -> Hsla {
        self.ink3
    }
}

pub fn apply(skin: SkinPref, mode: ThemeMode, window: &mut Window, cx: &mut App) {
    ACTIVE_SKIN.with(|active| active.replace(skin.clone()));
    Theme::change(mode, Some(window), cx);
    let p = Palette::resolve(skin, mode == ThemeMode::Dark);
    let clear = gpui_kit::gpui::transparent_black();
    let theme = Theme::global_mut(cx);
    let mut tokens = theme.semantic_tokens();
    tokens.colors.background = p.canvas;
    tokens.colors.foreground = p.ink;
    tokens.colors.surface = p.surface1;
    tokens.colors.surface_foreground = p.ink;
    tokens.colors.primary = p.action;
    tokens.colors.primary_foreground = p.on_action;
    tokens.colors.secondary = p.control;
    tokens.colors.secondary_foreground = p.ink;
    tokens.colors.muted = p.surface1;
    tokens.colors.muted_foreground = p.ink2;
    tokens.colors.accent = p.surface2;
    tokens.colors.accent_foreground = p.ink;
    tokens.colors.destructive = p.urgent;
    tokens.colors.destructive_foreground = p.on_urgent;
    tokens.colors.border = p.hairline;
    tokens.colors.input = p.surface1;
    tokens.colors.ring = p.accent_ink;
    tokens.colors.selection = p.accent.opacity(0.28);
    tokens.typography.md.size = px(BASE_FONT);
    tokens.typography.md.line_height = px(BASE_FONT * 1.4);
    tokens.typography.sans = sans();
    tokens.typography.mono = mono();
    tokens.typography.mono_md.size = px(11.5);
    theme.apply_semantic_tokens(&tokens);

    theme.colors.background = p.canvas;
    theme.colors.foreground = p.ink;
    theme.colors.popover = p.flyout;
    theme.colors.popover_foreground = p.ink;
    theme.colors.input = p.surface1;
    theme.colors.group_box = p.surface1;
    theme.colors.list = p.surface1;
    theme.colors.list_active = p.surface2;
    theme.colors.list_hover = p.hover;
    theme.colors.link = p.accent_ink;
    theme.colors.link_hover = p.ink;
    // 表头透明、无斑马纹；单色皮肤加发丝线行分隔，其余只靠悬停/选中着色。
    theme.colors.table = clear;
    if p.teenage.is_some() {
        // TE 表头是机身灰键盘条，列名用小写细字。
        theme.colors.table_head = p.surface2;
        theme.colors.table_head_foreground = p.ink2;
    } else if let Some(playdate) = p.playdate {
        // 掌机屏内表头：与屏同色，反白状态条已在上方，不再铺第三色。
        theme.colors.table_head = playdate.screen;
        theme.colors.table_head_foreground = playdate.pixel;
    } else if p.tailscale.is_some() {
        // 控制台设备表表头：纸色底、12 Medium ink-2 列名。
        theme.colors.table_head = p.canvas;
        theme.colors.table_head_foreground = p.ink2;
    } else {
        theme.colors.table_head = clear;
        theme.colors.table_head_foreground = p.ink3;
    }
    theme.colors.table_hover = p.hover;
    // Framework 自己画行间横线：内置表格的 table_row_border 同时用于表头列缘竖线，
    // 设为透明以保持规格表「无竖线」。
    theme.colors.table_row_border = if p.framework.is_some()
        || p.feishu.is_some()
        || p.teenage.is_some()
        || p.nomos.is_some()
        || p.remarkable.is_some()
        || p.playdate.is_some()
        || p.ikea.is_some()
        || p.amie.is_some()
        || p.monzo.is_some()
        || p.playstation.is_some()
        || p.tailscale.is_some()
        || p.procreate.is_some()
    {
        clear
    } else if p.shape.flat {
        p.hairline
    } else {
        clear
    };
    // 屏内只有两色：掌机的行悬停 / 选中由控件的像素抖动自绘，不铺第三色。
    theme.colors.table_hover = if p.playdate.is_some() || p.playstation.is_some() {
        p.surface1
    } else if p.amie.is_some() {
        clear
    } else {
        p.hover
    };
    theme.colors.table_active = if p.playdate.is_some() || p.playstation.is_some() {
        p.surface1
    } else if p.amie.is_some() {
        clear
    } else {
        p.surface2
    };
    theme.colors.table_active_border = clear;
    if p.amie.is_some() || p.playstation.is_some() || p.procreate.is_some() {
        // Amie / PlayStation / Procreate 自绘选中框，不让表格画直角 focus 描边。
        theme.colors.ring = clear;
    }
    theme.colors.table_even = clear;
    theme.list.active_highlight = true;
    theme.colors.danger = p.urgent;
    theme.colors.danger_hover = p.urgent;
    theme.colors.danger_active = p.urgent.opacity(0.9);
    theme.colors.danger_foreground = p.on_urgent;
    theme.colors.title_bar = if p.shape.flat || p.amie.is_some() {
        p.canvas
    } else {
        clear
    };
    theme.colors.title_bar_border = if p.shape.flat { p.hairline } else { clear };
    theme.colors.overlay = p.scrim;
    theme.colors.button = p.control;
    theme.colors.button_hover = p.control_hover;
    theme.colors.button_active = p.press;
    theme.colors.button_foreground = p.ink;
    theme.radius = px(p.shape.control_radius);
    theme.radius_lg = px(p.shape.panel_radius);
    theme.shadow = !p.shape.flat;
    theme.tokens = theme.colors.into();
    Theme::sync_base(cx);
    install_scrollbar(&p, cx);
    // `Theme::change` 的刷新发生在上面这些令牌写入之前，这里补一次刷新，
    // 让切换皮肤时自绘界面与内置组件都按新色板重绘。
    cx.refresh_windows();
}

/// 细而安静的滚动条：透明轨道、4px 圆角滑块、悬停加宽到 6px 并始终可见。
fn install_scrollbar(palette: &Palette, cx: &mut App) {
    let normal = palette.scroll_thumb;
    let active = palette.scroll_thumb_hover;
    let none = gpui_kit::gpui::transparent_black();
    gpui_kit::base::Theme::global_mut(cx).scrollbar = gpui_kit::base::ScrollbarTheme::new()
        .with_mode(gpui_kit::base::ScrollbarMode::Always)
        .with_motion(
            gpui_kit::base::ScrollbarMotion::default()
                .with_enter(Duration::ZERO)
                .with_exit(Duration::ZERO)
                .with_expand(Duration::ZERO),
        )
        .with_styles(
            gpui_kit::base::ScrollbarStyles::default()
                .track(|style| style.bg(none).border_color(none).width(px(10.)))
                .track_hover(|style| style.bg(none).border_color(none).width(px(10.)))
                .track_active(|style| style.bg(none).border_color(none).width(px(10.)))
                .thumb(|style| {
                    style
                        .bg(normal)
                        .width(px(4.))
                        .inset(px(3.))
                        .radius(px(2.))
                        .min_length(px(17.))
                })
                .thumb_hover(|style| {
                    style
                        .bg(active)
                        .width(px(6.))
                        .inset(px(2.))
                        .radius(px(3.))
                        .min_length(px(17.))
                })
                .thumb_active(|style| {
                    style
                        .bg(active)
                        .width(px(6.))
                        .inset(px(2.))
                        .radius(px(3.))
                        .min_length(px(17.))
                }),
        );
}

pub fn sans() -> SharedString {
    "Segoe UI Variable Text".into()
}

/// 大标题与大数字的展示字体（Segoe UI Variable Display）。
pub fn display() -> SharedString {
    "Segoe UI Variable Display".into()
}

pub fn mono() -> SharedString {
    "Cascadia Mono".into()
}

pub fn line_height() -> DefiniteLength {
    relative(1.4)
}

thread_local! {
    static FONT_SCALE: Cell<f32> = const { Cell::new(1.0) };
}

pub fn set_font_scale(scale: f32) {
    FONT_SCALE.set(scale.clamp(0.8, 1.5));
}

pub fn font(size: f32) -> Pixels {
    px(size * FONT_SCALE.get())
}

pub fn tabular() -> FontFeatures {
    static FEATURES: std::sync::OnceLock<FontFeatures> = std::sync::OnceLock::new();
    FEATURES
        .get_or_init(|| FontFeatures(std::sync::Arc::new(vec![("tnum".into(), 1)])))
        .clone()
}

pub fn install_surface(cx: &mut App) {
    gpui_kit::base::Root::register_plugin(cx, |_, _| ProductSurface);
}

struct ProductSurface;

impl Render for ProductSurface {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

impl gpui_kit::base::RootPlugin for ProductSurface {
    fn prepare(&mut self, window: &mut Window, _: &mut Context<Self>) {
        // 根 rem 与组件库默认保持一致。
        window.set_rem_size(px(16.));
    }

    fn style(&self, surface: &mut Stateful<Div>, _: &mut Window, _: &mut App) {
        // sans 回退链：先 Segoe UI，再中文/日文回退；数字开启表格数字。
        surface.text_style().font_fallbacks = Some(FontFallbacks::from_fonts(vec![
            "Segoe UI".to_owned(),
            "Microsoft YaHei UI".to_owned(),
            "Yu Gothic UI".to_owned(),
            "Meiryo".to_owned(),
            "Segoe UI Symbol".to_owned(),
        ]));
        surface.text_style().font_features = Some(tabular());
        surface.text_style().line_height = Some(line_height());
    }
}

#[cfg(test)]
mod tests {
    use super::Palette;
    use gfs_settings::SkinPref;
    use gpui_kit::Hsla;

    fn parse(value: &str) -> Hsla {
        gpui_kit::component::try_parse_color(value).unwrap()
    }

    /// 共享默认皮肤必须继续与 `theme.json` 基线一致（其他端仍读取该文件）。
    #[test]
    fn shared_default_palette_matches_theme_json() {
        let json: serde_json::Value =
            serde_json::from_str(include_str!("../resources/theme.json")).unwrap();
        let dark = Palette::resolve(SkinPref::default(), true);
        let light = Palette::resolve(SkinPref::default(), false);
        assert_eq!(
            dark.canvas,
            parse(json["dark"]["window-bg"].as_str().unwrap())
        );
        assert_eq!(
            dark.surface1,
            parse(json["dark"]["surface-1"].as_str().unwrap())
        );
        assert_eq!(
            dark.surface2,
            parse(json["dark"]["surface-2"].as_str().unwrap())
        );
        assert_eq!(dark.ink, parse(json["dark"]["ink"].as_str().unwrap()));
        assert_eq!(dark.accent, parse(json["dark"]["accent"].as_str().unwrap()));
        assert_eq!(
            light.accent,
            parse(json["light"]["accent"].as_str().unwrap())
        );
        assert_eq!(light.ink, parse(json["light"]["ink"].as_str().unwrap()));
        assert!(dark.skin == gfs_skin::DEFAULT_SKIN_ID);
    }

    #[test]
    fn monzo_palette_resolves_hot_coral_and_navy_ledger() {
        let light = Palette::resolve(SkinPref::new("monzo"), false);
        assert_eq!(light.skin, "monzo");
        assert_eq!(light.canvas, parse("#EEF1F5"));
        assert_eq!(light.surface1, parse("#FFFFFF"));
        assert_eq!(light.ink, parse("#091723"));
        assert_eq!(light.ink2, parse("#6B7585"));
        assert_eq!(light.shape.panel_radius, 22.);
        assert_eq!(light.shape.control_radius, 999.);
        assert_eq!(super::row_height(&light), 64.);
        assert_eq!(super::header_height(&light), 40.);
        assert_eq!(super::toolbar_height(&light), 48.);
        assert_eq!(light.action, parse("#091723"));
        assert_eq!(light.on_action, parse("#FFFFFF"));
        assert_eq!(
            light.components.nav_selected_bg,
            crate::skin::color(gfs_skin::Rgba::rgb_with_alpha(0x091723, 20))
        );
        assert_eq!(light.components.choice_pill, parse("#091723"));
        assert_eq!(light.components.input_bg, parse("#FFFFFF"));
        let monzo = light.monzo.expect("monzo skin tokens");
        assert_eq!(monzo.coral, parse("#FF4F40"));
        assert_eq!(monzo.on_coral, parse("#FFFFFF"));
        assert_eq!(monzo.navy, parse("#091723"));
        assert_eq!(monzo.pot_peach, parse("#FFD9C7"));
        assert_eq!(monzo.pot_mint, parse("#CDEEE9"));
        assert_eq!(monzo.pot_lilac, parse("#E4DDFB"));
        assert_eq!(monzo.card_shadow().len(), 1);
        assert_eq!(monzo.float_shadow().len(), 1);
        assert!(!crate::ui::monzo::sans().to_lowercase().contains("mono"));
        assert!(!crate::ui::monzo::display().to_lowercase().contains("mono"));

        let dark = Palette::resolve(SkinPref::new("monzo"), true);
        assert_eq!(dark.canvas, parse("#0B1823"));
        assert_eq!(dark.surface1, parse("#132433"));
        assert_eq!(dark.ink, parse("#F3F6FA"));
        assert_eq!(
            dark.monzo.expect("dark monzo tokens").coral,
            parse("#FF4F40")
        );
        assert!(Palette::resolve(SkinPref::default(), false).monzo.is_none());
        assert!(
            Palette::resolve(SkinPref::new("ikea"), false)
                .monzo
                .is_none()
        );
    }

    #[test]
    fn playstation_palette_resolves_abyss_glass_and_focus_ring() {
        let dark = Palette::resolve(SkinPref::new("playstation"), true);
        assert_eq!(dark.skin, "playstation");
        assert_eq!(dark.canvas, parse("#030817"));
        assert_eq!(dark.ink, parse("#F4F7FB"));
        assert_eq!(dark.ink2, parse("#8E9BB4"));
        assert_eq!(dark.action, parse("#0070D1"));
        assert_eq!(dark.on_action, parse("#F4F7FB"));
        assert_eq!(dark.shape.panel_radius, 20.);
        assert_eq!(dark.shape.control_radius, 999.);
        assert_eq!(super::row_height(&dark), 58.);
        assert_eq!(super::header_height(&dark), 40.);
        assert_eq!(super::toolbar_height(&dark), 48.);
        assert_eq!(dark.components.nav_selected_bg, parse("#F4F7FB"));
        assert_eq!(dark.components.nav_selected_fg, parse("#030817"));
        let ps = dark.playstation.expect("playstation tokens");
        assert_eq!(ps.abyss, parse("#030817"));
        assert_eq!(ps.beam, parse("#0A3A8C"));
        assert_eq!(ps.ps_blue, parse("#0070D1"));
        assert_eq!(ps.glow, parse("#3C9BFF"));
        assert_eq!(ps.symbol_triangle, parse("#3FD1A8"));
        assert_eq!(ps.symbol_circle, parse("#FF5A6E"));
        assert_eq!(ps.symbol_cross, parse("#7FA8FF"));
        assert_eq!(ps.symbol_square, parse("#F08BD0"));
        assert_eq!(ps.focus_ring, parse("#F4F7FB"));
        assert_eq!(ps.float_shadow().len(), 1);
        assert!(
            !crate::ui::playstation::sans()
                .to_lowercase()
                .contains("mono")
        );
        assert!(
            !crate::ui::playstation::display()
                .to_lowercase()
                .contains("mono")
        );

        let light = Palette::resolve(SkinPref::new("playstation"), false);
        assert_eq!(light.canvas, parse("#E9F0F9"));
        assert_eq!(light.ink, parse("#07162E"));
        assert_eq!(
            light
                .playstation
                .expect("light playstation tokens")
                .focus_ring,
            parse("#07162E")
        );
        assert!(
            Palette::resolve(SkinPref::default(), true)
                .playstation
                .is_none()
        );
    }

    #[test]
    fn procreate_palette_resolves_two_blacks_and_selection_blue() {
        let dark = Palette::resolve(SkinPref::new("procreate"), true);
        assert_eq!(dark.skin, "procreate");
        assert_eq!(dark.canvas, parse("#0E0E10"));
        assert_eq!(dark.surface1, parse("#1C1C1E"));
        assert_eq!(dark.surface2, parse("#2A2A2D"));
        assert_eq!(dark.ink, parse("#F2F2F2"));
        assert_eq!(dark.ink2, parse("#9A9A9F"));
        assert_eq!(dark.ink3, parse("#5A5A5F"));
        assert_eq!(dark.accent, parse("#2F7BF5"));
        assert_eq!(dark.action, parse("#2F7BF5"));
        assert_eq!(dark.on_action, parse("#FFFFFF"));
        assert_eq!(dark.shape.panel_radius, 13.);
        assert_eq!(dark.shape.control_radius, 8.);
        assert_eq!(dark.shape.metrics_height, 252.);
        assert_eq!(super::row_height(&dark), 56.);
        assert_eq!(super::header_height(&dark), 36.);
        assert_eq!(super::toolbar_height(&dark), 44.);
        assert_eq!(dark.components.nav_selected_bg, parse("#2F7BF5"));
        assert_eq!(dark.components.nav_selected_fg, parse("#FFFFFF"));
        let p = dark.procreate.expect("procreate tokens");
        assert_eq!(p.void, parse("#050506"));
        assert_eq!(p.bg, parse("#0E0E10"));
        assert_eq!(p.chrome, parse("#1C1C1E"));
        assert_eq!(p.panel, parse("#2A2A2D"));
        assert_eq!(p.blue, parse("#2F7BF5"));
        assert_eq!(p.stroke, parse("#F2F2F2"));
        assert_eq!(p.row_selected, parse("#2F7BF5"));
        assert_eq!(p.float_shadow().len(), 1);
        assert!(!crate::ui::procreate::sans().to_lowercase().contains("mono"));
        assert!(
            !crate::ui::procreate::display()
                .to_lowercase()
                .contains("mono")
        );

        let light = Palette::resolve(SkinPref::new("procreate"), false);
        assert_eq!(light.canvas, parse("#E8E8EC"));
        assert_eq!(light.surface2, parse("#FFFFFF"));
        let light_p = light.procreate.expect("light procreate tokens");
        assert_eq!(light_p.void, parse("#050506"));
        assert_eq!(light_p.blue, parse("#2F7BF5"));
        assert!(
            Palette::resolve(SkinPref::default(), true)
                .procreate
                .is_none()
        );
    }

    #[test]
    fn nothing_skin_resolves_oled_and_paper_palettes() {
        let dark = Palette::resolve(SkinPref::nothing(), true);
        assert_eq!(dark.canvas, parse("#000000"));
        assert_eq!(dark.surface1, parse("#181818"));
        assert_eq!(dark.surface2, parse("#232323"));
        assert_eq!(dark.ink, parse("#FFFFFF"));
        assert_eq!(dark.action, parse("#F4F4F4"));
        assert_eq!(dark.on_action, parse("#000000"));
        assert_eq!(dark.accent, dark.ink);
        assert_eq!(dark.red, parse("#E5162F"));
        assert_eq!(dark.shape.panel_radius, 26.);
        assert_eq!(dark.shape.control_radius, 999.);
        assert!(dark.shape.flat);

        let light = Palette::resolve(SkinPref::nothing(), false);
        assert_eq!(light.canvas, parse("#F4F4F4"));
        assert_eq!(light.surface1, parse("#FFFFFF"));
        assert_eq!(light.ink, parse("#0A0A0A"));
        assert_eq!(light.action, parse("#181818"));
        assert_eq!(light.red, parse("#C8102E"));
    }

    #[test]
    fn apple_skin_exposes_liquid_glass_materials() {
        let light = Palette::resolve(SkinPref::new("apple"), false);
        assert!(light.glass_effect);
        assert_eq!(light.card_radius(), 26.);
        assert_eq!(light.tile_radius(), 12.);
        assert_eq!(light.tile_radius_lg(), 16.);
        assert_eq!(light.components.choice_pill_text, parse("#FFFFFF"));
        assert_eq!(light.components.choice_text, parse("#63636A"));
        assert_eq!(light.air_ice, parse("#E4ECF4"));
        // 卡片 layer 是白 @0.90，叠在空气底上得到不透明合成面。
        assert_ne!(light.surface, light.surface1);
        let dark = Palette::resolve(SkinPref::new("apple"), true);
        assert!(dark.glass_effect);
        assert_eq!(dark.components.choice_pill_text, parse("#111114"));
        assert_eq!(dark.air_ice, parse("#121B29"));

        // 其他皮肤不走玻璃材质，保持不透明 surface。
        for skin in [SkinPref::default(), SkinPref::nothing()] {
            let p = Palette::resolve(skin, false);
            assert!(!p.glass_effect);
            assert_eq!(p.surface, p.surface1);
        }
    }

    #[test]
    fn blend_over_composites_translucent_layer_on_opaque_base() {
        let base = parse("#F3F4F6");
        let top = parse("#FFFFFF").opacity(0.5);
        let mixed = super::blend_over(base, top);
        let approx = parse("#F9F9FA");
        let (a, b) = (
            gpui_kit::gpui::Rgba::from(mixed),
            gpui_kit::gpui::Rgba::from(approx),
        );
        assert!((a.r - b.r).abs() < 0.02 && (a.g - b.g).abs() < 0.02 && (a.b - b.b).abs() < 0.02);
        assert_eq!(super::blend_over(base, base.opacity(0.)), base);
        assert_eq!(super::blend_over(base, parse("#111114")), parse("#111114"));
    }

    #[test]
    fn figma_skin_maps_canvas_and_inspector_tokens() {
        let light = Palette::resolve(SkinPref::new("figma"), false);
        assert!(light.figma.is_some());
        assert_eq!(light.canvas, parse("#FFFFFF"));
        assert_eq!(light.surface1, parse("#FFFFFF"));
        assert_eq!(light.surface2, parse("#F5F5F5"));
        assert_eq!(light.hairline, parse("#E6E6E6"));
        assert_eq!(light.ink, parse("#000000"));
        assert_eq!(light.ink2, parse("#5E5E5E"));
        assert_eq!(light.ink3, parse("#9A9A9A"));
        assert_eq!(light.accent, parse("#0D99FF"));
        assert_eq!(light.action, parse("#000000"));
        assert_eq!(light.on_action, parse("#FFFFFF"));
        assert_eq!(light.ok, parse("#24CB71"));
        assert_eq!(light.warn, parse("#FF7237"));
        assert_eq!(light.urgent, parse("#FF3737"));
        assert_eq!(light.shape.panel_radius, 16.);
        assert_eq!(light.shape.control_radius, 999.);
        assert_eq!(light.shape.metrics_height, 174.);
        assert_eq!(light.components.choice_track, parse("#F5F5F5"));
        assert_eq!(light.components.choice_pill, parse("#FFFFFF"));
        assert_eq!(light.components.nav_selected_bg, parse("#E5F4FF"));
        assert_eq!(light.typography.page_title_size, 34.);
        assert!(light.typography.detail_eyebrow);
        assert!(!light.glass_effect);
        let figma = light.figma.unwrap();
        assert_eq!(figma.dot, parse("#D4D4D4"));
        assert_eq!(figma.select_tint, parse("#E5F4FF"));
        assert_eq!(figma.cursor[2], parse("#874FFF"));
        assert_eq!(figma.tile(0), (parse("#E5F4FF"), parse("#0D99FF")));
        assert_eq!(figma.tile(7), figma.tile(0));
        assert_eq!(figma.frame_radius, 12.);

        let dark = Palette::resolve(SkinPref::new("figma"), true);
        assert_eq!(dark.canvas, parse("#111111"));
        assert_eq!(dark.surface2, parse("#1A1A1A"));
        assert_eq!(dark.ink, parse("#F5F5F5"));
        assert_eq!(dark.action, parse("#F5F5F5"));
        assert_eq!(dark.on_action, parse("#000000"));
        assert_eq!(dark.components.choice_pill, parse("#333333"));
        assert_eq!(dark.components.nav_selected_bg, parse("#0F2F47"));
        assert_eq!(dark.figma.unwrap().dot, parse("#333333"));
    }

    #[test]
    fn framework_skin_maps_engineering_paper_and_orange_tokens() {
        let light = Palette::resolve(SkinPref::new("framework"), false);
        assert_eq!(light.skin, "framework");
        assert_eq!(light.canvas, parse("#F4F6F8"));
        assert_eq!(light.surface1, parse("#FFFFFF"));
        assert_eq!(light.surface2, parse("#E9EDF1"));
        assert_eq!(light.hairline, parse("#E1E5EA"));
        assert_eq!(light.hairline_strong, parse("#B9C0C8"));
        assert_eq!(light.ink, parse("#15181C"));
        assert_eq!(light.ink2, parse("#565D66"));
        assert_eq!(light.ink3, parse("#8A929B"));
        assert_eq!(light.accent, parse("#15181C"));
        assert_eq!(light.action, parse("#15181C"));
        assert_eq!(light.on_action, parse("#FFFFFF"));
        assert_eq!(light.urgent, parse("#15181C"));
        assert_eq!(light.ok, parse("#2E8B57"));
        assert!(light.shape.flat);
        assert_eq!(light.shape.panel_radius, 12.);
        assert_eq!(light.shape.control_radius, 999.);
        assert_eq!(light.shape.metrics_height, 140.);
        assert_eq!(light.components.choice_pill_border, parse("#15181C"));
        assert_eq!(light.components.input_focus_border, parse("#15181C"));
        assert_eq!(light.components.nav_selected_border, parse("#15181C"));
        assert!(!light.glass_effect);
        let framework = light.framework.expect("framework tokens");
        assert_eq!(framework.steel, parse("#D3D8DE"));
        assert_eq!(framework.orange, parse("#F45A27"));
        assert_eq!(framework.orange_ink, parse("#C8431A"));
        assert_eq!(framework.orange_wash, parse("#FDEBE3"));
        assert_eq!(framework.ok, parse("#2E8B57"));
        assert_eq!(super::row_height(&light), 40.);
        assert_eq!(super::header_height(&light), 40.);
        assert_eq!(super::toolbar_height(&light), 48.);

        let dark = Palette::resolve(SkinPref::new("framework"), true);
        assert_eq!(dark.canvas, parse("#101214"));
        assert_eq!(dark.surface1, parse("#181B1F"));
        assert_eq!(dark.surface2, parse("#0C0E10"));
        assert_eq!(dark.ink, parse("#EEF1F4"));
        assert_eq!(dark.action, parse("#EEF1F4"));
        assert_eq!(dark.on_action, parse("#101214"));
        assert_eq!(dark.components.choice_pill, parse("#181B1F"));
        assert_eq!(dark.framework.unwrap().orange_wash, parse("#3A1C10"));

        assert!(
            Palette::resolve(SkinPref::new("figma"), false)
                .framework
                .is_none()
        );
        assert!(
            Palette::resolve(SkinPref::default(), false)
                .framework
                .is_none()
        );
    }

    #[test]
    fn feishu_skin_maps_morning_mist_and_tag_tokens() {
        let light = Palette::resolve(SkinPref::new("feishu"), false);
        assert_eq!(light.skin, "feishu");
        assert_eq!(light.canvas, parse("#F7F9FC"));
        assert_eq!(light.surface1, parse("#FFFFFF"));
        assert_eq!(light.surface2, parse("#F0F2F5"));
        assert_eq!(light.hairline, parse("#DEE0E3"));
        assert_eq!(light.ink, parse("#1F2329"));
        assert_eq!(light.ink2, parse("#646A73"));
        assert_eq!(light.ink3, parse("#8F959E"));
        assert_eq!(light.accent, parse("#3370FF"));
        assert_eq!(light.action, parse("#3370FF"));
        assert_eq!(light.on_action, parse("#FFFFFF"));
        assert_eq!(light.ok, parse("#00A28E"));
        assert_eq!(light.warn, parse("#DE7802"));
        assert_eq!(light.urgent, parse("#F54A45"));
        assert_eq!(light.shape.panel_radius, 12.);
        assert_eq!(light.shape.control_radius, 8.);
        assert_eq!(light.shape.metrics_height, 104.);
        assert_eq!(light.components.input_focus_border, parse("#3370FF"));
        assert_eq!(light.components.nav_selected_bg, parse("#F0F4FF"));
        assert_eq!(light.typography.page_title_size, 26.);
        assert!(!light.glass_effect);
        let feishu = light.feishu.expect("feishu tokens");
        assert_eq!(feishu.primary, parse("#3370FF"));
        assert_eq!(feishu.teal_ink, parse("#00A28E"));
        assert_eq!(feishu.indigo, parse("#133C9A"));
        assert_eq!(feishu.blue_wash, parse("#F0F4FF"));
        assert_eq!(feishu.blue_tint, parse("#E1EAFF"));
        assert_eq!(feishu.wathet, parse("#EBF1FF"));
        assert_eq!(feishu.teal_wash, parse("#D9F5F0"));
        assert_eq!(feishu.orange_wash, parse("#FFF1E5"));
        assert_eq!(feishu.orange_ink, parse("#DE7802"));
        assert_eq!(feishu.purple_wash, parse("#F2EDFF"));
        assert_eq!(feishu.purple_ink, parse("#7F3BF5"));
        assert_eq!(feishu.card_border, parse("#E4E6EA"));
        assert_eq!(feishu.line_soft, parse("#EFF0F1"));
        assert_eq!(super::row_height(&light), 44.);
        assert_eq!(super::header_height(&light), 40.);
        assert_eq!(super::toolbar_height(&light), 48.);

        let dark = Palette::resolve(SkinPref::new("feishu"), true);
        assert_eq!(dark.canvas, parse("#0F1216"));
        assert_eq!(dark.surface1, parse("#171B21"));
        assert_eq!(dark.ink, parse("#EDEFF2"));
        assert_eq!(dark.action, parse("#3370FF"));
        assert_eq!(dark.on_action, parse("#FFFFFF"));
        assert_eq!(dark.feishu.unwrap().blue_wash, parse("#16233F"));

        assert!(
            Palette::resolve(SkinPref::new("framework"), false)
                .feishu
                .is_none()
        );
        assert!(
            Palette::resolve(SkinPref::default(), false)
                .feishu
                .is_none()
        );
    }

    #[test]
    fn teenage_skin_maps_aluminium_screen_and_encoder_tokens() {
        let light = Palette::resolve(SkinPref::new("teenage"), false);
        assert_eq!(light.skin, "teenage");
        assert_eq!(light.canvas, parse("#FFFFFF"));
        assert_eq!(light.surface1, parse("#FFFFFF"));
        assert_eq!(light.surface2, parse("#F5F5F5"));
        assert_eq!(light.hairline, parse("#E5E5E5"));
        assert_eq!(light.hairline_strong, parse("#CCCCCC"));
        assert_eq!(light.ink, parse("#0F0E12"));
        assert_eq!(light.ink2, parse("#767676"));
        assert_eq!(light.ink3, parse("#B2B2B2"));
        assert_eq!(light.accent, parse("#0F0E12"));
        assert_eq!(light.action, parse("#F05A24"));
        assert_eq!(light.on_action, parse("#FFFFFF"));
        assert_eq!(light.ok, parse("#006837"));
        assert_eq!(light.urgent, parse("#B81D13"));
        assert!(light.shape.flat);
        assert_eq!(light.shape.panel_radius, 12.);
        assert_eq!(light.shape.control_radius, 8.);
        assert_eq!(light.shape.metrics_height, 158.);
        assert_eq!(super::row_height(&light), 44.);
        assert_eq!(super::header_height(&light), 36.);
        assert_eq!(super::toolbar_height(&light), 44.);
        assert_eq!(light.components.input_bg, parse("#F5F5F5"));
        assert_eq!(light.components.input_focus_border, parse("#0F0E12"));
        assert_eq!(light.typography.page_title_size, 34.);
        assert!(!light.glass_effect);
        let teenage = light.teenage.expect("teenage tokens");
        assert_eq!(teenage.body, parse("#F5F5F5"));
        assert_eq!(teenage.rule, parse("#E5E5E5"));
        assert_eq!(teenage.key_edge, parse("#CCCCCC"));
        assert_eq!(teenage.screen, parse("#0F0E12"));
        assert_eq!(teenage.screen_ink, parse("#F5F5F2"));
        assert_eq!(teenage.orange, parse("#F05A24"));
        assert_eq!(teenage.orange_ink, parse("#C8431A"));
        assert_eq!(teenage.blue, parse("#0071BB"));
        assert_eq!(teenage.green, parse("#006837"));
        assert_eq!(teenage.yellow, parse("#FAB413"));
        assert_eq!(teenage.red, parse("#B81D13"));
        assert_eq!(teenage.screen_off, parse("#FFFFFF12"));

        let dark = Palette::resolve(SkinPref::new("teenage"), true);
        assert_eq!(dark.canvas, parse("#0F0E12"));
        assert_eq!(dark.surface1, parse("#17161B"));
        assert_eq!(dark.ink, parse("#F5F5F2"));
        assert_eq!(dark.action, parse("#F05A24"));
        let dark_teenage = dark.teenage.expect("teenage dark tokens");
        assert_eq!(dark_teenage.body, parse("#1E1C22"));
        assert_eq!(dark_teenage.screen, parse("#08070A"));
        assert_eq!(dark_teenage.orange, parse("#FF6B33"));
        assert_eq!(dark_teenage.blue, parse("#4BA8E8"));

        assert!(
            Palette::resolve(SkinPref::new("feishu"), false)
                .teenage
                .is_none()
        );
        assert!(
            Palette::resolve(SkinPref::default(), false)
                .teenage
                .is_none()
        );
    }

    #[test]
    fn nomos_skin_maps_silver_dial_and_blue_steel_tokens() {
        let light = Palette::resolve(SkinPref::new("nomos"), false);
        assert_eq!(light.skin, "nomos");
        assert_eq!(light.canvas, parse("#F2F1EC"));
        assert_eq!(light.surface1, parse("#FAF9F6"));
        assert_eq!(light.surface2, parse("#E9E7E0"));
        assert_eq!(light.ink, parse("#151515"));
        assert_eq!(light.ink2, parse("#6B6A66"));
        assert_eq!(light.accent, parse("#2A4B9B"));
        assert_eq!(light.action, parse("#2A4B9B"));
        assert_eq!(light.on_action, parse("#F2F1EC"));
        assert_eq!(light.red, parse("#D23A2A"));
        assert!(light.shape.flat);
        assert_eq!(light.shape.panel_radius, 2.);
        assert_eq!(light.shape.control_radius, 999.);
        assert_eq!(light.shape.metrics_height, 236.);
        assert_eq!(light.typography.page_title_size, 34.);
        assert_eq!(
            light.typography.page_title_weight,
            crate::skin::FontWeightToken::Light
        );
        assert_eq!(super::row_height(&light), 44.);
        assert_eq!(super::header_height(&light), 40.);
        assert_eq!(super::toolbar_height(&light), 48.);
        assert_eq!(light.components.input_bg, parse("#FAF9F6"));
        assert_eq!(light.components.input_focus_border, parse("#2A4B9B"));
        assert!(!light.glass_effect);
        let nomos = light.nomos.expect("nomos tokens");
        assert_eq!(nomos.silver, parse("#F2F1EC"));
        assert_eq!(nomos.frosted, parse("#FAF9F6"));
        assert_eq!(nomos.print, parse("#151515"));
        assert_eq!(nomos.graphite, parse("#6B6A66"));
        assert_eq!(nomos.blue, parse("#2A4B9B"));
        assert_eq!(nomos.red, parse("#D23A2A"));
        assert_eq!(nomos.rule, parse("#1515152E"));
        assert_eq!(nomos.rule_soft, parse("#1515151F"));
        assert_eq!(nomos.stripe, parse("#15151508"));

        let dark = Palette::resolve(SkinPref::new("nomos"), true);
        assert_eq!(dark.canvas, parse("#161615"));
        assert_eq!(dark.surface1, parse("#1D1D1B"));
        assert_eq!(dark.ink, parse("#F1EFE8"));
        assert_eq!(dark.accent, parse("#8FA8E0"));
        assert_eq!(dark.nomos.unwrap().blue, parse("#8FA8E0"));

        assert!(
            Palette::resolve(SkinPref::new("teenage"), false)
                .nomos
                .is_none()
        );
        assert!(Palette::resolve(SkinPref::default(), false).nomos.is_none());
    }

    #[test]
    fn default_skin_action_keeps_the_existing_accent_button() {
        let dark = Palette::resolve(SkinPref::default(), true);
        assert_eq!(dark.action, parse("#497EF7"));
        assert_eq!(dark.on_action, dark.on_accent);
        assert_eq!(dark.accent_ink, dark.accent);
        assert!(!dark.shape.flat);
        assert_eq!(dark.shape.panel_radius, 14.);
    }

    #[test]
    fn remarkable_skin_maps_paper_ink_and_highlighter_tokens() {
        let light = Palette::resolve(SkinPref::new("remarkable"), false);
        assert_eq!(light.skin, "remarkable");
        assert_eq!(light.canvas, parse("#EEEDE8"));
        assert_eq!(light.surface1, parse("#F7F6F2"));
        assert_eq!(light.ink, parse("#1C1C1A"));
        assert_eq!(light.ink2, parse("#77756F"));
        assert_eq!(light.accent, parse("#1C1C1A"));
        assert_eq!(light.accent_ink, parse("#1C1C1A"));
        assert_eq!(light.action, parse("#1C1C1A"));
        assert_eq!(light.on_action, parse("#F7F6F2"));
        assert_eq!(light.urgent, parse("#1C1C1A"));
        assert_eq!(light.shape.panel_radius, 2.);
        assert_eq!(light.shape.control_radius, 4.);
        assert!(light.shape.flat);
        let skin = light.remarkable.expect("remarkable skin");
        assert_eq!(skin.highlighter, parse("#EED65C"));
        assert_eq!(skin.dot, parse("#1C1C1A29"));
        assert_eq!(skin.rule, parse("#1C1C1A17"));
        assert_eq!(skin.hairline, parse("#1C1C1A1A"));
        assert_eq!(skin.contact, parse("#1C1C1A0F"));
        assert!((skin.hl_alpha_start - 0.58).abs() < 1e-6);
        assert!((skin.hl_alpha_end - 0.82).abs() < 1e-6);
        assert_eq!(skin.paper_shadow().len(), 1);
        assert!(light.surface == light.canvas);

        let dark = Palette::resolve(SkinPref::new("remarkable"), true);
        let dark_skin = dark.remarkable.expect("dark remarkable skin");
        assert!((dark_skin.hl_alpha_end - 0.46).abs() < 1e-6);
        assert_eq!(dark.canvas, parse("#22211F"));
        assert_eq!(dark.ink, parse("#ECEAE2"));

        assert!(
            Palette::resolve(SkinPref::default(), false)
                .remarkable
                .is_none()
        );
        assert!(
            Palette::resolve(SkinPref::new("nomos"), false)
                .remarkable
                .is_none()
        );
        assert_eq!(super::row_height(&light), 52.);
        assert_eq!(super::header_height(&light), 40.);
        assert_eq!(super::toolbar_height(&light), 44.);
    }

    #[test]
    fn ikea_skin_maps_price_tag_and_notepad_tokens() {
        let light = Palette::resolve(SkinPref::new("ikea"), false);
        assert_eq!(light.skin, "ikea");
        assert_eq!(light.canvas, parse("#FFFFFF"));
        assert_eq!(light.surface2, parse("#F5F5F5"));
        assert_eq!(light.hairline, parse("#DFDFDF"));
        assert_eq!(light.hairline_strong, parse("#111111"));
        assert_eq!(light.ink, parse("#111111"));
        assert_eq!(light.ink2, parse("#484848"));
        assert_eq!(light.ink3, parse("#767676"));
        assert_eq!(light.action, parse("#0058A3"));
        assert_eq!(light.on_action, parse("#FFFFFF"));
        assert_eq!(light.urgent, parse("#CC0008"));
        assert_eq!(light.components.choice_pill, parse("#111111"));
        assert_eq!(light.components.input_bg, parse("#F5F5F5"));
        assert_eq!(light.components.menu_bg, parse("#FFFFFF"));
        assert!(!light.components.shadow);
        let ikea = light.ikea.expect("ikea tokens");
        assert_eq!(ikea.ink, parse("#111111"));
        assert_eq!(ikea.shelf, parse("#F5F5F5"));
        assert_eq!(ikea.line, parse("#DFDFDF"));
        assert_eq!(ikea.rule, parse("#C9D7E6"));
        assert_eq!(ikea.blue, parse("#0058A3"));
        assert_eq!(ikea.yellow, parse("#FFDB00"));
        assert_eq!(ikea.on_yellow, parse("#111111"));
        assert_eq!(ikea.new, parse("#CC0008"));
        assert_eq!(ikea.pencil_wood, parse("#E8C48A"));
        assert_eq!(ikea.pencil_tip, parse("#F2D9A8"));
        assert_eq!(ikea.pencil_lead, parse("#3A3A3A"));
        assert_eq!(light.card_radius(), 0.);
        assert_eq!(super::row_height(&light), 56.);
        assert_eq!(super::header_height(&light), 40.);
        assert_eq!(super::toolbar_height(&light), 48.);

        let dark = Palette::resolve(SkinPref::new("ikea"), true);
        assert_eq!(dark.canvas, parse("#1A1917"));
        assert_eq!(dark.ink, parse("#F2EFE6"));
        assert_eq!(dark.action, parse("#0058A3"));
        let dark_ikea = dark.ikea.expect("dark ikea tokens");
        assert_eq!(dark_ikea.yellow, parse("#FFDB00"));
        assert_eq!(dark_ikea.on_yellow, parse("#111111"));
        assert_eq!(dark_ikea.blue, parse("#4C9AD6"));
        assert_eq!(dark_ikea.new, parse("#FF5F55"));

        assert!(Palette::resolve(SkinPref::default(), false).ikea.is_none());
        assert!(
            Palette::resolve(SkinPref::new("nomos"), false)
                .ikea
                .is_none()
        );
        assert!(
            Palette::resolve(SkinPref::new("playdate"), false)
                .ikea
                .is_none()
        );
    }

    #[test]
    fn playdate_skin_maps_yellow_body_and_reflective_screen_tokens() {
        let light = Palette::resolve(SkinPref::new("playdate"), false);
        assert_eq!(light.skin, "playdate");
        assert_eq!(light.canvas, parse("#FFC72C"));
        assert_eq!(light.surface1, parse("#B1AEA7"));
        assert_eq!(light.ink, parse("#1D1C18"));
        assert_eq!(light.ink2, parse("#1D1C18"));
        assert_eq!(light.action, parse("#1D1C18"));
        assert_eq!(light.on_action, parse("#FFC72C"));
        assert_eq!(light.accent, parse("#312F28"));
        assert_eq!(light.urgent, parse("#1D1C18"));
        assert!(light.shape.flat);
        assert_eq!(light.shape.panel_radius, 8.);
        assert_eq!(super::row_height(&light), 44.);
        assert_eq!(crate::ui::widgets::control_height(&light), 34.);
        let pd = light.playdate.expect("playdate tokens");
        assert_eq!(pd.body, parse("#FFC72C"));
        assert_eq!(pd.screen, parse("#B1AEA7"));
        assert_eq!(pd.ink, parse("#1D1C18"));
        assert_eq!(pd.shade, parse("#E2A700"));
        assert_eq!(pd.pixel, parse("#312F28"));

        // 暗色 = 关机态：机身变暗，反射屏与像素黑保持不变。
        let dark = Palette::resolve(SkinPref::new("playdate"), true);
        assert_eq!(dark.canvas, parse("#322A16"));
        assert_eq!(dark.surface1, parse("#B1AEA7"));
        let dark_pd = dark.playdate.expect("playdate dark tokens");
        assert_eq!(dark_pd.screen, parse("#B1AEA7"));
        assert_eq!(dark_pd.pixel, parse("#312F28"));
        assert!(
            Palette::resolve(SkinPref::new("default"), false)
                .playdate
                .is_none()
        );
    }

    #[test]
    fn amie_skin_maps_warm_paper_and_pastel_tokens() {
        let light = Palette::resolve(SkinPref::new("amie"), false);
        assert_eq!(light.skin, "amie");
        assert_eq!(light.canvas, parse("#FBFAF7"));
        assert_eq!(light.surface1, parse("#FFFFFF"));
        assert_eq!(light.ink, parse("#1E1D1B"));
        assert_eq!(light.ink2, parse("#8F8C86"));
        assert_eq!(light.accent, parse("#FF5F57"));
        assert_eq!(light.action, parse("#1E1D1B"));
        assert_eq!(light.on_action, parse("#FFFFFF"));
        assert_eq!(super::row_height(&light), 72.);
        assert_eq!(super::header_height(&light), 36.);
        assert_eq!(super::toolbar_height(&light), 44.);
        assert_eq!(crate::ui::widgets::control_height(&light), 34.);
        assert_eq!(light.surface, light.canvas);

        let amie = light.amie.expect("amie tokens");
        assert_eq!(amie.paper, parse("#FBFAF7"));
        assert_eq!(amie.card, parse("#FFFFFF"));
        assert_eq!(amie.coral, parse("#FF5F57"));
        assert_eq!(amie.muted, parse("#8F8C86"));
        let (fill, ink, edge) = amie.pastel(4);
        assert_eq!(fill, parse("#DFEDFF"));
        assert_eq!(ink, parse("#1E63C4"));
        assert_eq!(edge, parse("#4C9BFF"));
        assert_eq!(amie.pastel(6), amie.pastel(0));
        assert_eq!(amie.pastel(5).0, parse("#ECE6FF"));
        assert_eq!(amie.card_shadow().len(), 2);
        assert_eq!(amie.lift_shadow().len(), 1);

        let dark = Palette::resolve(SkinPref::new("amie"), true);
        assert_eq!(dark.canvas, parse("#1B1A18"));
        assert_eq!(dark.action, parse("#F4F2EC"));
        let dark_amie = dark.amie.expect("dark amie tokens");
        assert_eq!(dark_amie.pastel(4).0, parse("#1B2C44"));
        assert_eq!(dark_amie.pastel(4).2, parse("#4C9BFF"));

        assert!(
            Palette::resolve(SkinPref::new("default"), false)
                .amie
                .is_none()
        );
    }
}
