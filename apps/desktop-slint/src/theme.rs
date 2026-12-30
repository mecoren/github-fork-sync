//! 设计令牌与调色板，与 GPUI / egui 端的 theme.rs 同源：颜色取自
//! resources/theme.json，派生色（surface、control-edge）的算法保持一致。

use std::sync::OnceLock;

use serde_json::Value;
use slint::{Color as Rgba, ComponentHandle};

use crate::Theme;

// 状态机计算用到的布局常量定义在 gfs-state；这里再导出，界面层与之共用同一组数值。
// 纯界面的尺寸常量只声明在 ui/theme.slint 的 Theme 全局里。
pub use gfs_state::layout::{
    CELL_PADDING, DEFAULT_NAME_WIDTH, DETAILS_WIDTH, NAME_MAX_WIDTH, NAME_MIN_WIDTH, NAV_RAIL,
    NAV_WIDTH, PAGE_PADDING, SELECT_WIDTH,
};

/// 正文族：GPUI 经 DirectWrite 命中的是它的 Regular 命名实例
/// （wght=400，opsz 取字体默认值 10.5），fontique 直接请求系统族即可得到同样的轴值。
pub const FAMILY_SANS: &str = "Segoe UI Variable Text";
/// 展示族：运行时由系统 SegUIVar.ttf 改造而来，见 `fonts.rs`。
pub const FAMILY_DISPLAY: &str = "GFS Variable Disp";
pub const FAMILY_MONO: &str = "Cascadia Mono";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Color {
    pub const TRANSPARENT: Self = Self {
        r: 0.,
        g: 0.,
        b: 0.,
        a: 0.,
    };

    pub fn rgb(r: f32, g: f32, b: f32) -> Self {
        Self { r, g, b, a: 1. }
    }

    pub fn with_alpha(self, a: f32) -> Self {
        Self {
            a: a.clamp(0., 1.),
            ..self
        }
    }

    /// 量化为 Slint 的 8 位颜色。
    pub fn to_rgba(self) -> Rgba {
        let channel = |value: f32| (value.clamp(0., 1.) * 255.).round() as u8;
        Rgba::from_argb_u8(
            channel(self.a),
            channel(self.r),
            channel(self.g),
            channel(self.b),
        )
    }

    /// `over` 叠在 `self` 之上，返回不预乘的合成色。
    pub fn blend(self, over: Self) -> Self {
        let out_a = over.a + self.a * (1. - over.a);
        if out_a <= f32::EPSILON {
            return Self::TRANSPARENT;
        }
        let channel =
            |under: f32, above: f32| (above * over.a + under * self.a * (1. - over.a)) / out_a;
        Self {
            r: channel(self.r, over.r),
            g: channel(self.g, over.g),
            b: channel(self.b, over.b),
            a: out_a,
        }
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
            r: ((rgb >> 16) & 0xff) as f32 / 255.,
            g: ((rgb >> 8) & 0xff) as f32 / 255.,
            b: (rgb & 0xff) as f32 / 255.,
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
                r: parts[0] / 255.,
                g: parts[1] / 255.,
                b: parts[2] / 255.,
                a: alpha.parse::<f32>().unwrap_or(1.),
            };
        }
    }
    Color::TRANSPARENT
}

/// 同色不同强度时，叠出 `over` 所需的独立颜色。
pub fn remainder(under: Color, over: Color) -> Color {
    let uncovered = 1. - under.a;
    if uncovered <= f32::EPSILON {
        return over;
    }
    Color {
        a: 1. - (1. - over.a) / uncovered,
        ..over
    }
}

fn design() -> &'static Value {
    static DESIGN: OnceLock<Value> = OnceLock::new();
    DESIGN.get_or_init(|| {
        serde_json::from_str(include_str!("../resources/theme.json")).expect("theme.json")
    })
}

pub fn token(name: &str, dark: bool) -> Color {
    let design = design();
    let value = design[if dark { "dark" } else { "light" }][name]
        .as_str()
        .or_else(|| design["light"][name].as_str())
        .unwrap_or("#000000");
    parse_css_color(value)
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
            surface: token("window-bg", dark)
                .blend(token("layer", dark))
                .with_alpha(1.),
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
        }
    }

    pub fn status(&self, kind: gfs_model::StatusKind) -> Color {
        use gfs_model::StatusKind::*;
        match kind {
            Behind => self.warning,
            Ahead => self.accent,
            Latest | Synced => self.success,
            Problem => self.danger,
            Checking => self.accent,
            Unknown => self.faint,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ThemeState {
    pub dark: bool,
    pub palette: Palette,
    /// 字号缩放（0.8–1.5）；只影响文字，不改变布局尺寸，与 GPUI 一致。
    pub scale: f32,
    /// 输入框填充态的底色（GPUI 的预乘插值结果，Slint 的 `mix` 语义不同）。
    pub input_filled: Color,
    /// 输入框悬停态的底色（同上）。
    pub input_hover: Color,
}

/// 与 GPUI `theme::mix` 相同的预乘插值：低透明度颜色参与混合时不会压过另一侧。
fn mix_premult(from: Color, to: Color, t: f32) -> Color {
    let t = t.clamp(0., 1.);
    let alpha = from.a + (to.a - from.a) * t;
    if alpha <= 0. {
        return Color::TRANSPARENT;
    }
    let channel = |x: f32, y: f32| (x * from.a + (y * to.a - x * from.a) * t) / alpha;
    Color {
        r: channel(from.r, to.r),
        g: channel(from.g, to.g),
        b: channel(from.b, to.b),
        a: alpha,
    }
}

impl ThemeState {
    pub fn new(dark: bool, scale: f32) -> Self {
        let palette = Palette::build(dark);
        Self {
            dark,
            palette,
            scale: scale.clamp(0.8, 1.5),
            input_filled: mix_premult(palette.control, palette.accent, 0.09),
            input_hover: mix_premult(palette.layer_strong, palette.accent, 0.05),
        }
    }

    /// 把调色板、暗色标记与字号缩放写入 Slint 的 Theme 全局。
    pub fn push(&self, ui: &crate::AppWindow) {
        let theme = ui.global::<Theme>();
        let palette = self.palette;
        theme.set_ink(palette.ink.to_rgba());
        theme.set_muted(palette.muted.to_rgba());
        theme.set_faint(palette.faint.to_rgba());
        theme.set_background(palette.background.to_rgba());
        theme.set_layer(palette.layer.to_rgba());
        theme.set_layer_strong(palette.layer_strong.to_rgba());
        theme.set_stroke(palette.stroke.to_rgba());
        theme.set_stroke_strong(palette.stroke_strong.to_rgba());
        theme.set_hover(palette.hover.to_rgba());
        theme.set_hover_strong(palette.hover_strong.to_rgba());
        theme.set_press(palette.press.to_rgba());
        theme.set_control(palette.control.to_rgba());
        theme.set_control_hover(palette.control_hover.to_rgba());
        theme.set_control_checked(palette.control_checked.to_rgba());
        theme.set_control_edge(palette.control_edge.to_rgba());
        theme.set_input_filled_bg(self.input_filled.to_rgba());
        theme.set_input_hover_bg(self.input_hover.to_rgba());
        theme.set_surface(palette.surface.to_rgba());
        theme.set_accent(palette.accent.to_rgba());
        theme.set_on_accent(palette.on_accent.to_rgba());
        theme.set_success(palette.success.to_rgba());
        theme.set_warning(palette.warning.to_rgba());
        theme.set_danger(palette.danger.to_rgba());
        theme.set_on_danger(palette.on_danger.to_rgba());
        theme.set_tip(palette.tip.to_rgba());
        theme.set_flyout(palette.flyout.to_rgba());
        theme.set_scroll_thumb(palette.scroll_thumb.to_rgba());
        theme.set_scroll_thumb_hover(palette.scroll_thumb_hover.to_rgba());
        theme.set_dark(self.dark);
        theme.set_scale(self.scale);
        theme.set_font_sans(FAMILY_SANS.into());
        theme.set_font_display(FAMILY_DISPLAY.into());
        theme.set_font_mono(FAMILY_MONO.into());
    }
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
        assert!((color.b - 0xef as f32 / 255.).abs() < 1e-5);
    }

    #[test]
    fn remainder_is_finite_for_opaque_under() {
        let under = parse_css_color("#e3e4e8");
        let over = parse_css_color("#d5d7db");
        let edge = remainder(under, over);
        assert!(edge.a.is_finite());
        assert_eq!(edge, over);
    }

    #[test]
    fn palette_surface_is_opaque() {
        for dark in [false, true] {
            let palette = Palette::build(dark);
            assert!((palette.surface.a - 1.).abs() < 1e-5);
        }
    }

    #[test]
    fn font_scale_clamps() {
        let theme = ThemeState::new(false, 9.);
        assert!((theme.scale - 1.5).abs() < 1e-5);
    }
}
