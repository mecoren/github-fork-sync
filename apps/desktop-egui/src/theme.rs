use std::sync::OnceLock;

use egui::{Color32, CornerRadius, Margin, Stroke, Vec2};
use serde_json::Value;

// 状态机计算与渲染共用的布局常量统一定义在 gfs-state；这里再导出，
// 保持 `crate::theme::…` 引用不变。
pub use gfs_state::layout::{
    BASE_FONT, CAPTION_HEIGHT, CAPTION_WIDTH, CARD_RADIUS, CELL_PADDING, DEFAULT_NAME_WIDTH,
    DETAILS_WIDTH, HEADER_HEIGHT, METRICS_HEIGHT, NAME_MAX_WIDTH, NAME_MIN_WIDTH, NAV_ITEM_GAP,
    NAV_ITEM_HEIGHT, NAV_RAIL, NAV_WIDTH, PAGE_PADDING, ROW_HEIGHT, SELECT_WIDTH, STATUS_HEIGHT,
    TITLEBAR_HEIGHT, TOOLBAR_HEIGHT,
};

pub const FAMILY_SANS: &str = "gfs-sans";
pub const FAMILY_DISPLAY: &str = "gfs-display";
pub const FAMILY_MONO: &str = "gfs-mono";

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

    pub fn to_color32(self) -> Color32 {
        Color32::from_rgba_unmultiplied(
            (self.r.clamp(0., 1.) * 255.).round() as u8,
            (self.g.clamp(0., 1.) * 255.).round() as u8,
            (self.b.clamp(0., 1.) * 255.).round() as u8,
            (self.a.clamp(0., 1.) * 255.).round() as u8,
        )
    }

    pub fn with_alpha(self, a: f32) -> Self {
        Self {
            a: a.clamp(0., 1.),
            ..self
        }
    }

    pub fn multiply_alpha(self, factor: f32) -> Self {
        Self {
            a: (self.a * factor).clamp(0., 1.),
            ..self
        }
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
    if let Some(hex) = value.strip_prefix('#') {
        // #rrggbbaa 与 GPUI 的 theme.json 写法一致（如 hairline #00000012）。
        if hex.len() == 8
            && let Ok(rgba) = u32::from_str_radix(hex, 16)
        {
            let rgb = rgba >> 8;
            return Color {
                r: ((rgb >> 16) & 0xff) as f32 / 255.,
                g: ((rgb >> 8) & 0xff) as f32 / 255.,
                b: (rgb & 0xff) as f32 / 255.,
                a: (rgba & 0xff) as f32 / 255.,
            };
        }
        if hex.len() == 6
            && let Ok(rgb) = u32::from_str_radix(hex, 16)
        {
            return Color::rgb(
                ((rgb >> 16) & 0xff) as f32 / 255.,
                ((rgb >> 8) & 0xff) as f32 / 255.,
                (rgb & 0xff) as f32 / 255.,
            );
        }
        if hex.len() == 3 {
            let expand = |ch: char| {
                let value = ch.to_digit(16).unwrap_or(0) as u8;
                (value * 17) as f32 / 255.
            };
            let mut chars = hex.chars();
            return Color::rgb(
                expand(chars.next().unwrap_or('0')),
                expand(chars.next().unwrap_or('0')),
                expand(chars.next().unwrap_or('0')),
            );
        }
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

fn rgb_to_hsl(color: Color) -> (f32, f32, f32) {
    let max = color.r.max(color.g).max(color.b);
    let min = color.r.min(color.g).min(color.b);
    let l = (max + min) / 2.;
    if (max - min).abs() < f32::EPSILON {
        return (0., 0., l);
    }
    let d = max - min;
    let s = if l > 0.5 {
        d / (2. - max - min)
    } else {
        d / (max + min)
    };
    let h = if (max - color.r).abs() < f32::EPSILON {
        (color.g - color.b) / d + if color.g < color.b { 6. } else { 0. }
    } else if (max - color.g).abs() < f32::EPSILON {
        (color.b - color.r) / d + 2.
    } else {
        (color.r - color.g) / d + 4.
    };
    (h / 6., s, l)
}

fn hsl_to_rgb(h: f32, s: f32, l: f32) -> (f32, f32, f32) {
    if s <= f32::EPSILON {
        return (l, l, l);
    }
    let q = if l < 0.5 { l * (1. + s) } else { l + s - l * s };
    let p = 2. * l - q;
    let hue = |mut t: f32| {
        if t < 0. {
            t += 1.;
        }
        if t > 1. {
            t -= 1.;
        }
        if t < 1. / 6. {
            p + (q - p) * 6. * t
        } else if t < 0.5 {
            q
        } else if t < 2. / 3. {
            p + (q - p) * (2. / 3. - t) * 6.
        } else {
            p
        }
    };
    (hue(h + 1. / 3.), hue(h), hue(h - 1. / 3.))
}

/// 与 Argus 的 `filter: brightness(1.08)` 相同：HSL 亮度乘以 1.08。
pub fn brighter(color: Color) -> Color {
    let (h, s, l) = rgb_to_hsl(color);
    let (r, g, b) = hsl_to_rgb(h, s, (l * 1.08).min(1.));
    Color {
        r,
        g,
        b,
        a: color.a,
    }
}

/// CSS cubic-bezier 曲线在 `t` 处的取值。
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

pub fn ease_out_cubic(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    1. - (1. - t) * (1. - t) * (1. - t)
}

pub fn mix(from: Color, to: Color, t: f32) -> Color {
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
            dark,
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

    /// 页面入场动画用：整体降低 alpha，不改色相。
    pub fn faded(&self, factor: f32) -> Self {
        let mut out = *self;
        for color in [
            &mut out.ink,
            &mut out.muted,
            &mut out.faint,
            &mut out.background,
            &mut out.layer,
            &mut out.layer_strong,
            &mut out.stroke,
            &mut out.stroke_strong,
            &mut out.hover,
            &mut out.hover_strong,
            &mut out.press,
            &mut out.control,
            &mut out.control_hover,
            &mut out.control_checked,
            &mut out.control_edge,
            &mut out.surface,
            &mut out.accent,
            &mut out.on_accent,
            &mut out.success,
            &mut out.warning,
            &mut out.danger,
            &mut out.on_danger,
            &mut out.tip,
            &mut out.flyout,
            &mut out.scroll_thumb,
            &mut out.scroll_thumb_hover,
        ] {
            *color = color.multiply_alpha(factor);
        }
        out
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

    pub fn scale_ratio(&self) -> f32 {
        self.font(BASE_FONT) / BASE_FONT
    }

    pub fn apply(&self, ctx: &egui::Context) {
        let palette = self.palette;
        let mut visuals = if self.dark {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        };
        visuals.dark_mode = self.dark;
        visuals.panel_fill = palette.background.to_color32();
        visuals.window_fill = palette.flyout.to_color32();
        visuals.extreme_bg_color = palette.control.to_color32();
        visuals.faint_bg_color = palette.layer.to_color32();
        visuals.override_text_color = Some(palette.ink.to_color32());
        visuals.hyperlink_color = palette.accent.to_color32();
        visuals.window_stroke = Stroke::new(1., palette.stroke.to_color32());
        visuals.window_corner_radius = CornerRadius::same(CARD_RADIUS as u8);
        visuals.menu_corner_radius = CornerRadius::same(8);
        visuals.selection.bg_fill = palette.accent.with_alpha(0.25).to_color32();
        visuals.selection.stroke = Stroke::new(1., palette.accent.to_color32());
        visuals.text_cursor.stroke = Stroke::new(1.5, palette.accent.to_color32());
        visuals.widgets.noninteractive.bg_fill = palette.control.to_color32();
        visuals.widgets.noninteractive.weak_bg_fill = palette.control.to_color32();
        visuals.widgets.noninteractive.bg_stroke = Stroke::new(1., palette.stroke.to_color32());
        visuals.widgets.noninteractive.fg_stroke = Stroke::new(1., palette.ink.to_color32());
        visuals.widgets.noninteractive.corner_radius = CornerRadius::same(4);
        visuals.widgets.inactive.bg_fill = palette.control.to_color32();
        visuals.widgets.inactive.weak_bg_fill = palette.control.to_color32();
        visuals.widgets.inactive.bg_stroke = Stroke::new(1., palette.stroke.to_color32());
        visuals.widgets.inactive.fg_stroke = Stroke::new(1., palette.ink.to_color32());
        visuals.widgets.inactive.corner_radius = CornerRadius::same(4);
        visuals.widgets.hovered.bg_fill = palette.control_hover.to_color32();
        visuals.widgets.hovered.weak_bg_fill = palette.control_hover.to_color32();
        visuals.widgets.hovered.bg_stroke = Stroke::new(1., palette.stroke.to_color32());
        visuals.widgets.hovered.fg_stroke = Stroke::new(1., palette.ink.to_color32());
        visuals.widgets.hovered.corner_radius = CornerRadius::same(4);
        visuals.widgets.active.bg_fill = palette.press.to_color32();
        visuals.widgets.active.weak_bg_fill = palette.press.to_color32();
        visuals.widgets.active.bg_stroke = Stroke::new(1., palette.stroke.to_color32());
        visuals.widgets.active.fg_stroke = Stroke::new(1., palette.ink.to_color32());
        visuals.widgets.active.corner_radius = CornerRadius::same(4);
        visuals.widgets.open.bg_fill = palette.layer.to_color32();
        visuals.widgets.open.weak_bg_fill = palette.layer.to_color32();
        visuals.widgets.open.bg_stroke = Stroke::new(1., palette.stroke.to_color32());
        visuals.widgets.open.fg_stroke = Stroke::new(1., palette.ink.to_color32());
        visuals.widgets.open.corner_radius = CornerRadius::same(4);

        ctx.set_visuals(visuals);
        ctx.all_styles_mut(|style| {
            style.spacing.item_spacing = Vec2::ZERO;
            style.spacing.button_padding = Vec2::ZERO;
            style.spacing.interact_size = Vec2::ZERO;
            style.spacing.window_margin = Margin::ZERO;
            style.spacing.menu_margin = Margin::ZERO;
            style.spacing.indent = 0.;
            style.animation_time = 0.;
            style.visuals.window_shadow = egui::epaint::Shadow::NONE;
            style.visuals.popup_shadow = egui::epaint::Shadow::NONE;
        });
    }
}

pub fn sans_font(size: f32) -> egui::FontId {
    egui::FontId::new(size, egui::FontFamily::Name(FAMILY_SANS.into()))
}

pub fn display_font(size: f32) -> egui::FontId {
    egui::FontId::new(size, egui::FontFamily::Name(FAMILY_DISPLAY.into()))
}

pub fn mono_font(size: f32) -> egui::FontId {
    egui::FontId::new(size, egui::FontFamily::Name(FAMILY_MONO.into()))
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
    fn easing_endpoints_are_exact() {
        assert!((ease_out_cubic(0.)).abs() < 1e-6);
        assert!((ease_out_cubic(1.) - 1.).abs() < 1e-6);
        assert!((ease_move(0.)).abs() < 1e-5);
        assert!((ease_move(1.) - 1.).abs() < 1e-5);
    }

    #[test]
    fn font_scale_clamps() {
        let theme = ThemeState::new(false, 9.);
        assert!((theme.font(13.) - 13. * 1.5).abs() < 1e-5);
    }
}
