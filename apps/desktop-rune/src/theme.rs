//! GPUI 基准的设计令牌：颜色、字号、字体与动效曲线。
//! 颜色值与 `resources/theme.json` 完全一致，避免两端出现肉眼可见偏差。

use std::sync::OnceLock;

use gfs_model::StatusKind;
use gfs_settings::ThemePref;
use rune::Color;
use rune::tok::TextStyle;
use serde_json::Value;

pub use gfs_state::layout::{
    BASE_FONT, CARD_RADIUS, DETAILS_WIDTH, HEADER_HEIGHT, LINE_HEIGHT, METRICS_HEIGHT, NAV_RAIL,
    NAV_WIDTH, PAGE_PADDING, ROW_HEIGHT, STATUS_HEIGHT, TITLEBAR_HEIGHT,
};

/// GPUI 端统一使用常规字重：中文回退字体在 500 会被解析成 Semibold。
pub const WEIGHT_NORMAL: f32 = 400.0;
pub const WEIGHT_SEMIBOLD: f32 = 600.0;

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
        && hex.len() == 6
        && let Ok(rgb) = u32::from_str_radix(hex, 16)
    {
        return Color {
            r: srgb_decode(((rgb >> 16) & 0xff) as f32 / 255.),
            g: srgb_decode(((rgb >> 8) & 0xff) as f32 / 255.),
            b: srgb_decode((rgb & 0xff) as f32 / 255.),
            a: 1.,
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

/// `over` 叠在 `base` 之上，返回不预乘的合成色。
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
    pub ink: Color,
    pub muted: Color,
    pub faint: Color,
    pub background: Color,
    pub layer: Color,
    pub layer_strong: Color,
    pub stroke: Color,
    pub stroke_strong: Color,
    pub hover: Color,
    pub hover_strong: Color,
    pub press: Color,
    pub control: Color,
    pub control_hover: Color,
    pub control_checked: Color,
    pub control_edge: Color,
    pub surface: Color,
    pub accent: Color,
    pub on_accent: Color,
    pub success: Color,
    pub warning: Color,
    pub danger: Color,
    pub on_danger: Color,
    pub tip: Color,
    pub flyout: Color,
    pub scroll_thumb: Color,
    pub scroll_thumb_hover: Color,
    pub dark: bool,
}

impl Palette {
    pub fn build(dark: bool) -> Self {
        Self {
            ink: token("ink", dark),
            muted: token("ink-2", dark),
            faint: token("ink-3", dark),
            background: token("window-bg", dark),
            layer: token("layer", dark),
            layer_strong: token("layer-strong", dark),
            stroke: token("stroke", dark),
            stroke_strong: token("stroke-strong", dark),
            hover: token("hover", dark),
            hover_strong: token("hover-strong", dark),
            press: token("press", dark),
            control: token("control", dark),
            control_hover: token("control-hover", dark),
            control_checked: token("control-checked", dark),
            control_edge: remainder(token("stroke", dark), token("stroke-strong", dark)),
            surface: blend(token("window-bg", dark), token("layer", dark)).alpha(1.),
            accent: token("accent", dark),
            on_accent: token("on-accent", dark),
            success: token("success", dark),
            warning: token("warning", dark),
            danger: token("danger", dark),
            on_danger: token("on-danger", dark),
            tip: token("tip", dark),
            flyout: token("flyout", dark),
            scroll_thumb: token("scroll-thumb", dark),
            scroll_thumb_hover: token("scroll-thumb-hover", dark),
            dark,
        }
    }

    pub fn status(&self, kind: StatusKind) -> Color {
        use StatusKind::*;
        match kind {
            Behind => self.warning,
            Ahead => self.accent,
            Latest | Synced => self.success,
            Problem => self.danger,
            Checking => self.accent,
            Unknown => self.faint,
        }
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

    /// GPUI 的行高是相对值 1.4；Rune 需要绝对点数。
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

/// 页面里统一的文字样式构造器：常规 13px 正文、display 标题、等宽。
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

    pub fn label(&self, size: f32) -> TextStyle {
        self.state.text_tabular(size, WEIGHT_NORMAL)
    }

    pub fn display(&self, size: f32) -> TextStyle {
        let size = self.state.font(size);
        TextStyle::new(size, WEIGHT_NORMAL)
            .family(rune::tok::Family::Named(DISPLAY))
            .lh(size * 1.05)
            .features("'tnum' 1")
    }

    /// 展示字号使用字体自身的 display 光学尺寸（Segoe UI Variable 的 opsz）。
    /// 直接 Named("Segoe UI Variable Display") 在 Rune 下会落成过细的字面。
    pub fn display_weight(&self, size: f32, weight: f32) -> TextStyle {
        let size = self.state.font(size);
        TextStyle::new(size, weight)
            .optical_size(size)
            .lh(size * 1.05)
            .features("'tnum' 1")
    }

    pub fn display_line(&self, size: f32, line: f32) -> TextStyle {
        let size = self.state.font(size);
        TextStyle::new(size, WEIGHT_NORMAL)
            .optical_size(size)
            .lh(self.state.font(line))
            .features("'tnum' 1")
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

/// 字体回退链与 GPUI 的 `font_fallbacks` 顺序一致。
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
        let color = parse_css_color("#2b62ef");
        // Rune 的 Color 存线性光；断言反编码回 sRGB 后与设计令牌一致。
        assert!((srgb_encode(color.b) - 0xef as f32 / 255.).abs() < 1e-4);
    }

    #[test]
    fn palette_surface_is_opaque() {
        for dark in [false, true] {
            let palette = Palette::build(dark);
            assert!((palette.surface.a - 1.).abs() < 1e-5);
        }
    }
}
