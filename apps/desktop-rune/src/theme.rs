//! Rune 端「空气感玻璃」设计令牌：空气底色、近白内容面、墨色文字、玉色正向信号、
//! 同心圆角与系统字体排版。颜色值与 `resources/theme.json` 一一对应。

use std::sync::OnceLock;

use gfs_model::StatusKind;
use gfs_settings::ThemePref;
use rune::Color;
use rune::tok::TextStyle;
use serde_json::Value;

// Rune 端保留与 gfs-state 相同的导航/详情宽度基准，表格可用宽度才能与状态机一致；
// 圆角、行高、页面边距与字号层级按空气感玻璃语言单独定义。
pub use gfs_state::layout::{DETAILS_WIDTH, LINE_HEIGHT, NAV_RAIL, NAV_WIDTH};

pub const TITLEBAR_HEIGHT: f32 = 60.;
/// 卡片侧边距 16pt；app.rs 把它折算进传给 gfs-state 的视口宽度，避免列宽算出滚动条。
pub const PAGE_PADDING: f32 = 16.;
/// 内容卡片 26pt；内层 tile 按「外圆角 − 内边距」取 12/16pt（同心圆角）。
pub const CARD_RADIUS: f32 = 26.;
pub const TILE_RADIUS: f32 = 12.;
pub const TILE_RADIUS_LG: f32 = 16.;
pub const ROW_HEIGHT: f32 = 38.;
pub const HEADER_HEIGHT: f32 = 56.;
pub const METRICS_HEIGHT: f32 = 108.;
pub const STATUS_HEIGHT: f32 = 36.;
pub const TOOLBAR_HEIGHT: f32 = 56.;
pub const BASE_FONT: f32 = 13.;

/// 系统字体只使用常规/中等/半粗/粗四档；层级由字重与墨色/钛色对比完成。
pub const WEIGHT_NORMAL: f32 = 400.0;
pub const WEIGHT_MEDIUM: f32 = 500.0;
pub const WEIGHT_SEMIBOLD: f32 = 600.0;
pub const WEIGHT_BOLD: f32 = 700.0;

fn design() -> &'static Value {
    static DESIGN: OnceLock<Value> = OnceLock::new();
    DESIGN.get_or_init(|| {
        serde_json::from_str(include_str!("../resources/theme.json")).expect("theme.json")
    })
}

/// sRGB 0..1 → 线性 0..1（Rune 的 Color 存线性光）。
pub fn srgb_decode(c: f32) -> f32 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

/// 线性 0..1 → sRGB 0..1。
pub fn srgb_encode(c: f32) -> f32 {
    if c <= 0.003_130_8 {
        c * 12.92
    } else {
        1.055 * c.powf(1. / 2.4) - 0.055
    }
}

pub fn parse_css_color(value: &str) -> Color {
    let value = value.trim();
    if let Some(hex) = value.strip_prefix('#')
        && (hex.len() == 6 || hex.len() == 8)
        && let Ok(rgba) = u32::from_str_radix(hex, 16)
    {
        // #rrggbbaa 与 GPUI 的 theme.json 写法一致（如 hairline #00000012）。
        let (rgb, alpha) = if hex.len() == 8 {
            (rgba >> 8, (rgba & 0xff) as f32 / 255.)
        } else {
            (rgba, 1.)
        };
        return Color {
            r: srgb_decode(((rgb >> 16) & 0xff) as f32 / 255.),
            g: srgb_decode(((rgb >> 8) & 0xff) as f32 / 255.),
            b: srgb_decode((rgb & 0xff) as f32 / 255.),
            a: alpha,
        };
    }
    if let Some(inner) = value
        .strip_prefix("rgb(")
        .or_else(|| value.strip_prefix("rgba("))
        .and_then(|inner| inner.strip_suffix(')'))
    {
        let (channels, alpha) = match inner.split_once('/') {
            Some((channels, alpha)) => (channels, alpha.trim()),
            None => (inner, "1"),
        };
        let parts: Vec<f32> = channels
            .split(|ch: char| ch == ',' || ch.is_ascii_whitespace())
            .filter(|part| !part.is_empty())
            .filter_map(|part| part.parse::<f32>().ok())
            .collect();
        if parts.len() >= 3 {
            return Color {
                r: srgb_decode(parts[0] / 255.),
                g: srgb_decode(parts[1] / 255.),
                b: srgb_decode(parts[2] / 255.),
                a: alpha.parse::<f32>().unwrap_or(1.),
            };
        }
    }
    Color::TRANSPARENT
}

pub fn token(name: &str, dark: bool) -> Color {
    let design = design();
    let value = design[if dark { "dark" } else { "light" }][name]
        .as_str()
        .or_else(|| design["light"][name].as_str())
        .unwrap_or("#000000");
    parse_css_color(value)
}

/// 同色不同强度（描边均为黑色/白色）时，叠出 `over` 所需的独立颜色。
fn remainder(under: Color, over: Color) -> Color {
    let uncovered = 1. - under.a;
    if uncovered <= f32::EPSILON {
        return over;
    }
    Color {
        a: 1. - (1. - over.a) / uncovered,
        ..over
    }
}

/// `over` 叠在 `base` 之上，返回不预乘的合成色（在 sRGB 空间合成，与 CSS 一致）。
pub fn blend(base: Color, over: Color) -> Color {
    let out_a = over.a + base.a * (1. - over.a);
    if out_a <= f32::EPSILON {
        return Color::TRANSPARENT;
    }
    let channel = |b: f32, o: f32| {
        let (b, o) = (srgb_encode(b), srgb_encode(o));
        srgb_decode((o * over.a + b * base.a * (1. - over.a)) / out_a)
    };
    Color {
        r: channel(base.r, over.r),
        g: channel(base.g, over.g),
        b: channel(base.b, over.b),
        a: out_a,
    }
}

pub fn mix(from: Color, to: Color, t: f32) -> Color {
    let t = t.clamp(0., 1.);
    let alpha = from.a + (to.a - from.a) * t;
    if alpha <= 0. {
        return Color::TRANSPARENT;
    }
    let channel = |x: f32, y: f32| {
        let (x, y) = (srgb_encode(x), srgb_encode(y));
        srgb_decode((x * from.a + (y * to.a - x * from.a) * t) / alpha)
    };
    Color {
        r: channel(from.r, to.r),
        g: channel(from.g, to.g),
        b: channel(from.b, to.b),
        a: alpha,
    }
}

/// CSS cubic-bezier 曲线在 `t` 处的取值（与 GPUI 的 `bezier` 相同）。
pub fn bezier(x1: f32, y1: f32, x2: f32, y2: f32, t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    let curve = |a: f32, b: f32, s: f32| {
        let u = 1. - s;
        3. * u * u * s * a + 3. * u * s * s * b + s * s * s
    };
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

pub fn ease_out(t: f32) -> f32 {
    bezier(0.1, 0.9, 0.2, 1., t)
}

pub fn ease_enter(t: f32) -> f32 {
    bezier(0.33, 1., 0.68, 1., t)
}

pub fn ease_move(t: f32) -> f32 {
    bezier(0.33, 0., 0.1, 1., t)
}

#[derive(Clone, Copy, Debug)]
pub struct Palette {
    /// 主文字与主操作胶囊（浅色 #111114 / 深色 #F2F3F5）。
    pub ink: Color,
    /// 墨色胶囊上的文字。
    pub on_ink: Color,
    /// 次级文字（钛色）。
    pub muted: Color,
    /// 三级文字（钛色 2）。
    pub faint: Color,
    /// 空气底色。
    pub background: Color,
    pub air_ice: Color,
    pub air_silver: Color,
    pub air_mint: Color,
    /// 内容卡片填充（白 @ 0.90，深色近黑 @ 0.90）。
    pub layer: Color,
    pub layer_strong: Color,
    /// 与空气底色预合成后的不透明内容面（固定表头/行底）。
    pub surface: Color,
    /// 卡片内层 tile。
    pub tile: Color,
    pub hair: Color,
    pub stroke: Color,
    pub stroke_strong: Color,
    /// 内容卡片顶部→底部的受光描边。
    pub rim_top: Color,
    pub rim_bottom: Color,
    /// 普通玻璃面与悬停/按压状态。
    pub glass: Color,
    pub glass_strong: Color,
    pub glass_hover: Color,
    pub glass_press: Color,
    pub glass_rim_top: Color,
    pub glass_rim_bottom: Color,
    /// 墨色玻璃主操作胶囊的受光描边。
    pub ink_rim_top: Color,
    pub ink_rim_bottom: Color,
    /// 段落胶囊/表格工具的轨道底色。
    pub track: Color,
    pub hover: Color,
    pub hover_strong: Color,
    pub press: Color,
    pub control: Color,
    pub control_hover: Color,
    pub control_press: Color,
    pub control_checked: Color,
    pub control_edge: Color,
    pub accent: Color,
    pub on_accent: Color,
    /// 玉色只表示正向数据：最新/已同步、成功结果。
    pub jade: Color,
    pub jade_wash: Color,
    pub success: Color,
    /// 兼容旧字段；「落后」等中性提醒使用钛色/墨色，不引入额外色相。
    pub warning: Color,
    /// 余烬色只用于错误与破坏性操作。
    pub ember: Color,
    pub ember_wash: Color,
    pub danger: Color,
    pub on_danger: Color,
    pub tip: Color,
    pub flyout: Color,
    pub scrim: Color,
    pub scroll_thumb: Color,
    pub scroll_thumb_hover: Color,
    pub shadow: Color,
    pub shadow_strong: Color,
    pub dark: bool,
}

impl Palette {
    pub fn build(dark: bool) -> Self {
        let background = token("window-bg", dark);
        let layer = token("surface", dark);
        let glass = token("glass", dark);
        let control = token("control", dark);
        Self {
            ink: token("ink", dark),
            on_ink: token("on-ink", dark),
            muted: token("titanium", dark),
            faint: token("titanium-2", dark),
            background,
            air_ice: token("air-ice", dark),
            air_silver: token("air-silver", dark),
            air_mint: token("air-mint", dark),
            layer,
            layer_strong: token("surface-strong", dark),
            surface: blend(background, layer).alpha(1.),
            tile: token("tile", dark),
            hair: token("hair", dark),
            stroke: token("stroke", dark),
            stroke_strong: token("stroke-strong", dark),
            rim_top: token("rim-top", dark),
            rim_bottom: token("rim-bottom", dark),
            glass,
            glass_strong: token("glass-strong", dark),
            glass_hover: token("control-hover", dark),
            glass_press: token("control-press", dark),
            glass_rim_top: token("glass-rim-top", dark),
            glass_rim_bottom: token("glass-rim-bottom", dark),
            ink_rim_top: token("ink-rim-top", dark),
            ink_rim_bottom: token("ink-rim-bottom", dark),
            track: token("track", dark),
            hover: token("hover", dark),
            hover_strong: token("hover-strong", dark),
            press: token("press", dark),
            control,
            control_hover: token("control-hover", dark),
            control_press: token("control-press", dark),
            control_checked: token("control-checked", dark),
            control_edge: remainder(token("stroke", dark), token("stroke-strong", dark)),
            accent: token("accent", dark),
            on_accent: token("on-accent", dark),
            jade: token("jade", dark),
            jade_wash: token("jade-wash", dark),
            success: token("success", dark),
            warning: token("warning", dark),
            ember: token("ember", dark),
            ember_wash: token("ember-wash", dark),
            danger: token("danger", dark),
            on_danger: token("on-danger", dark),
            tip: token("tip", dark),
            flyout: token("flyout", dark),
            scrim: token("scrim", dark),
            scroll_thumb: token("scroll-thumb", dark),
            scroll_thumb_hover: token("scroll-thumb-hover", dark),
            shadow: token("shadow", dark),
            shadow_strong: token("shadow-strong", dark),
            dark,
        }
    }

    /// 状态色与 GPUI 的 `Palette::status` 一致：落后用警告黄、异常用危险橙、
    /// 最新/已同步用成功绿、检查中用主题蓝，其余用钛色层级。
    pub fn status(&self, kind: StatusKind) -> Color {
        use StatusKind::*;
        match kind {
            Behind => self.warning,
            Ahead => self.muted,
            Latest | Synced => self.jade,
            Problem => self.ember,
            Checking => self.accent,
            Unknown => self.faint,
        }
    }

    /// 正向数据（最新/已同步）允许使用玉色浅底胶囊；其他状态保持中性。
    pub fn is_positive(kind: StatusKind) -> bool {
        matches!(kind, StatusKind::Latest | StatusKind::Synced)
    }

    pub fn flyout_opaque(&self) -> Color {
        blend(self.background, self.flyout).alpha(1.)
    }

    pub fn tip_opaque(&self) -> Color {
        blend(self.background, self.tip).alpha(1.)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ThemeState {
    pub dark: bool,
    pub palette: Palette,
    pub scale: f32,
}

impl ThemeState {
    pub fn new(dark: bool, scale: f32) -> Self {
        Self {
            dark,
            palette: Palette::build(dark),
            scale: scale.clamp(0.8, 1.5),
        }
    }

    pub fn font(&self, base: f32) -> f32 {
        base * self.scale
    }

    /// 正文行高沿用 1.4 倍；标题、数字使用各自的光学行高。
    pub fn text(&self, size: f32, weight: f32) -> TextStyle {
        let size = self.font(size);
        TextStyle::new(size, weight).lh(size * LINE_HEIGHT)
    }

    pub fn text_tabular(&self, size: f32, weight: f32) -> TextStyle {
        self.text(size, weight).features("'tnum' 1")
    }

    pub fn mono(&self, size: f32, weight: f32) -> TextStyle {
        let size = self.font(size);
        TextStyle::new(size, weight).mono().lh(size * LINE_HEIGHT)
    }
}

/// 页面统一的文字样式：系统字体 + 字重对比 + 表格数字使用 tnum。
#[derive(Clone, Copy)]
pub struct TextStyles {
    pub state: ThemeState,
}

impl TextStyles {
    pub fn new(state: ThemeState) -> Self {
        Self { state }
    }

    pub fn plain(&self, size: f32) -> TextStyle {
        self.state.text_tabular(size, WEIGHT_NORMAL)
    }

    pub fn medium(&self, size: f32) -> TextStyle {
        self.state.text_tabular(size, WEIGHT_MEDIUM)
    }

    pub fn semibold(&self, size: f32) -> TextStyle {
        self.state.text_tabular(size, WEIGHT_SEMIBOLD)
    }

    pub fn bold(&self, size: f32) -> TextStyle {
        self.state.text_tabular(size, WEIGHT_BOLD)
    }

    pub fn label(&self, size: f32) -> TextStyle {
        self.medium(size)
    }

    /// 大标题（页面主标题）：30pt 粗体、系统 display 光学尺寸、行高 1.12。
    pub fn display(&self, size: f32) -> TextStyle {
        self.display_weight(size, WEIGHT_BOLD)
    }

    pub fn display_weight(&self, size: f32, weight: f32) -> TextStyle {
        let size = self.state.font(size);
        TextStyle::new(size, weight)
            .family(rune::tok::Family::Named(DISPLAY))
            .optical_size(size)
            .lh(size * 1.12)
            .features("'tnum' 1")
    }

    pub fn display_line(&self, size: f32, line: f32) -> TextStyle {
        let size = self.state.font(size);
        TextStyle::new(size, WEIGHT_SEMIBOLD)
            .family(rune::tok::Family::Named(DISPLAY))
            .optical_size(size)
            .lh(self.state.font(line))
            .features("'tnum' 1")
    }

    /// 数据主数字：半粗、紧字距、等宽数字（与中文混排时不加负字距，以免挤压 CJK）。
    pub fn hero(&self, size: f32) -> TextStyle {
        let size = self.state.font(size);
        TextStyle::new(size, WEIGHT_SEMIBOLD)
            .optical_size(size)
            .tracking(-size * 0.018)
            .lh(size * 1.08)
            .features("'tnum' 1")
    }

    pub fn title(&self, size: f32) -> TextStyle {
        let size = self.state.font(size);
        self.state
            .text_tabular(size, WEIGHT_SEMIBOLD)
            .lh(size * 1.3)
    }

    pub fn body(&self, size: f32) -> TextStyle {
        let size = self.state.font(size);
        self.state.text_tabular(size, WEIGHT_NORMAL).lh(size * 1.45)
    }

    pub fn mono(&self, size: f32) -> TextStyle {
        self.state.mono(size, WEIGHT_NORMAL)
    }
}

/// 与 GPUI 一致：`System` 只在启动时解析一次。
pub fn resolve_dark(pref: ThemePref, system_dark: bool) -> bool {
    match pref {
        ThemePref::Dark => true,
        ThemePref::Light => false,
        ThemePref::System => system_dark,
    }
}

/// Windows 系统字体栈：西文 Segoe UI Variable、中文 Microsoft YaHei UI 自动回退，
/// 与设计规范「系统字体、不引入 Web Font」一致。
pub const SANS: &str = "\"Segoe UI Variable Text\", \"Segoe UI\", \"Microsoft YaHei UI\", \"Yu Gothic UI\", \"Meiryo\", \"Segoe UI Symbol\"";
pub const DISPLAY: &str = "\"Segoe UI Variable Display\", \"Segoe UI Variable Text\", \"Segoe UI\", \"Microsoft YaHei UI\"";
pub const MONO: &str = "\"Cascadia Mono\", \"Cascadia Code\", \"Consolas\"";

/// 简版主题，供早期骨架使用；页面实现后改用 [`ThemeState`]。
pub fn theme(dark: bool) -> rune::tok::Theme {
    rune::tok::theme(dark)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_design_colors() {
        let color = parse_css_color("rgb(255 255 255 / 0.5)");
        assert!((color.r - 1.).abs() < 1e-5);
        assert!((color.a - 0.5).abs() < 1e-5);
        let color = parse_css_color("#1a9e6f");
        assert!((srgb_encode(color.g) - 0x9e as f32 / 255.).abs() < 1e-4);
        let color = parse_css_color("#00000012");
        assert!((color.r - 0.).abs() < 1e-5);
        assert!((color.a - 0x12 as f32 / 255.).abs() < 1e-5);
    }

    #[test]
    fn palette_matches_gpui_theme_colors() {
        fn rgb(color: Color) -> (u8, u8, u8) {
            let byte = |c: f32| (srgb_encode(c) * 255.).round() as u8;
            (byte(color.r), byte(color.g), byte(color.b))
        }
        let light = Palette::build(false);
        assert_eq!(rgb(light.accent), (0x2b, 0x62, 0xef));
        assert_eq!(rgb(light.background), (0xf6, 0xf6, 0xf7));
        assert_eq!(rgb(light.ink), (0x1b, 0x1b, 0x1f));
        assert_eq!(rgb(light.tile), (0xef, 0xef, 0xf2));
        assert_eq!(rgb(light.jade), (0x2f, 0x9b, 0x6b));
        assert_eq!(rgb(light.ember), (0xd9, 0x60, 0x3a));
        assert_eq!(rgb(light.warning), (0xb5, 0x85, 0x1b));
        let dark = Palette::build(true);
        assert_eq!(rgb(dark.accent), (0x49, 0x7e, 0xf7));
        assert_eq!(rgb(dark.background), (0x0e, 0x0e, 0x10));
        assert_eq!(rgb(dark.ink), (0xed, 0xed, 0xef));
        assert_eq!(rgb(dark.tile), (0x1d, 0x1d, 0x20));
        assert_eq!(rgb(dark.jade), (0x4c, 0xb7, 0x82));
        assert_eq!(rgb(dark.ember), (0xf2, 0x78, 0x4b));
        assert_eq!(rgb(dark.warning), (0xf0, 0xbf, 0x4c));
        for palette in [light, dark] {
            assert!((palette.surface.a - 1.).abs() < 1e-5);
            assert!((palette.jade.r - palette.success.r).abs() < 1e-5);
            assert!((palette.ember.r - palette.danger.r).abs() < 1e-5);
        }
    }

    #[test]
    fn radius_system_is_concentric() {
        assert!((CARD_RADIUS - 14. - TILE_RADIUS).abs() < 1e-4);
        assert!((CARD_RADIUS - 10. - TILE_RADIUS_LG).abs() < 1e-4);
    }
}
