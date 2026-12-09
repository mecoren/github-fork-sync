//! Design tokens shared with the GPUI baseline: the same `theme.json`
//! colors, metrics and type scale, rendered through nsh's typed styles.

use std::sync::OnceLock;

use nsh_core::color::rgb;
use nsh_core::geometry::Points;
use nsh_core::prelude::*;
use serde_json::Value;

pub use gfs_state::layout::*;

/// The GPUI app's design file, kept byte-for-byte identical.
fn design() -> &'static Value {
    static DESIGN: OnceLock<Value> = OnceLock::new();
    DESIGN.get_or_init(|| {
        serde_json::from_str(include_str!("../resources/theme.json")).expect("theme.json")
    })
}

/// A color token of the design file, in the current appearance.
pub fn token(name: &str, dark: bool) -> Hsla {
    let design = design();
    let value = design[if dark { "dark" } else { "light" }][name]
        .as_str()
        .or_else(|| design["light"][name].as_str())
        .unwrap_or("#000000");
    parse_css_color(value)
}

/// `#rrggbb`, `rgb(r g b / a)` and `rgba(r, g, b, a)`, as the design file
/// writes them.
fn parse_css_color(value: &str) -> Hsla {
    let value = value.trim();
    if let Some(hex) = value.strip_prefix('#')
        && hex.len() == 6
        && let Ok(packed) = u32::from_str_radix(hex, 16)
    {
        return Hsla::from(rgb(packed));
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
            return rgba_f(
                parts[0] / 255.,
                parts[1] / 255.,
                parts[2] / 255.,
                alpha.parse::<f32>().unwrap_or(1.),
            );
        }
    }
    Hsla::from(rgb(0))
}

/// An RGBA color from its components, as the design file writes them.
fn rgba_f(r: f32, g: f32, b: f32, a: f32) -> Hsla {
    Hsla::from(nsh_core::Rgba { r, g, b, a })
}

/// The color an opaque `over` leaves of `under` at `over`'s alpha: the
/// stronger bottom edge of control surfaces.
fn remainder(under: Hsla, over: Hsla) -> Hsla {
    let uncovered = 1. - under.a;
    if uncovered <= f32::EPSILON {
        return over;
    }
    Hsla {
        a: 1. - (1. - over.a) / uncovered,
        ..over
    }
}

/// `over` composited on `under` (Porter-Duff source-over).
fn over(under: Hsla, over: Hsla) -> Hsla {
    let a = nsh_core::Rgba::from(under);
    let b = nsh_core::Rgba::from(over);
    let alpha = b.a + a.a * (1. - b.a);
    if alpha <= 0. {
        return rgba_f(0., 0., 0., 0.);
    }
    let channel = |x: f32, y: f32| (y * b.a + x * a.a * (1. - b.a)) / alpha;
    rgba_f(
        channel(a.r, b.r),
        channel(a.g, b.g),
        channel(a.b, b.b),
        alpha,
    )
}

/// Linear blend of two colors, weighted by alpha as GPUI's `mix` does.
pub fn mix(from: Hsla, to: Hsla, t: f32) -> Hsla {
    let a = nsh_core::Rgba::from(from);
    let b = nsh_core::Rgba::from(to);
    let t = t.clamp(0., 1.);
    let alpha = a.a + (b.a - a.a) * t;
    if alpha <= 0. {
        return rgba_f(0., 0., 0., 0.);
    }
    let channel = |x: f32, y: f32| (x * a.a + (y * b.a - x * a.a) * t) / alpha;
    rgba_f(
        channel(a.r, b.r),
        channel(a.g, b.g),
        channel(a.b, b.b),
        alpha,
    )
}

/// Brighten a control color by the interface's `brightness(1.08)`.
pub fn brighter(color: Hsla) -> Hsla {
    Hsla {
        l: (color.l * 1.08).min(1.),
        ..color
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub ink: Hsla,
    pub muted: Hsla,
    pub faint: Hsla,
    pub background: Hsla,
    pub layer: Hsla,
    pub layer_strong: Hsla,
    pub stroke: Hsla,
    pub stroke_strong: Hsla,
    pub hover: Hsla,
    pub hover_strong: Hsla,
    pub press: Hsla,
    pub control: Hsla,
    pub control_hover: Hsla,
    pub control_checked: Hsla,
    pub control_edge: Hsla,
    pub surface: Hsla,
    pub accent: Hsla,
    pub on_accent: Hsla,
    pub success: Hsla,
    pub warning: Hsla,
    pub danger: Hsla,
    pub on_danger: Hsla,
    pub tip: Hsla,
    pub flyout: Hsla,
    pub scroll_thumb: Hsla,
    pub scroll_thumb_hover: Hsla,
    /// The settings' font scale; layout constants stay at their design size.
    pub scale: f32,
}

impl Palette {
    pub fn new(dark: bool, scale: f32) -> Self {
        let token = |name: &str| token(name, dark);
        let background = token("window-bg");
        Self {
            ink: token("ink"),
            muted: token("ink-2"),
            faint: token("ink-3"),
            background,
            layer: token("layer"),
            layer_strong: token("layer-strong"),
            stroke: token("stroke"),
            stroke_strong: token("stroke-strong"),
            hover: token("hover"),
            hover_strong: token("hover-strong"),
            press: token("press"),
            control: token("control"),
            control_hover: token("control-hover"),
            control_checked: token("control-checked"),
            control_edge: remainder(token("stroke"), token("stroke-strong")),
            surface: Hsla {
                a: 1.,
                ..over(background, token("layer"))
            },
            accent: token("accent"),
            on_accent: token("on-accent"),
            success: token("success"),
            warning: token("warning"),
            danger: token("danger"),
            on_danger: token("on-danger"),
            tip: token("tip"),
            flyout: token("flyout"),
            scroll_thumb: token("scroll-thumb"),
            scroll_thumb_hover: token("scroll-thumb-hover"),
            scale,
        }
    }

    pub fn font(&self, size: f32) -> Points {
        nsh_core::geometry::px(size * self.scale)
    }

    pub fn status(&self, kind: gfs_model::StatusKind) -> Hsla {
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

pub const SANS: &str = "Segoe UI Variable Text";
pub const DISPLAY: &str = "Segoe UI Variable Display";
pub const MONO: &str = "Cascadia Mono";

/// The app-wide scroll bars: 10px transparent track, 4px thumb (6px on
/// hover), always visible, 17px minimum length — the GPUI console's.
pub fn scrollbar_theme(palette: &Palette) -> nsh_base::ScrollbarTheme {
    fn hex(color: Hsla) -> String {
        let c = nsh_core::Rgba::from(color);
        format!(
            "#{:02x}{:02x}{:02x}{:02x}",
            (c.r.clamp(0., 1.) * 255.).round() as u8,
            (c.g.clamp(0., 1.) * 255.).round() as u8,
            (c.b.clamp(0., 1.) * 255.).round() as u8,
            (c.a.clamp(0., 1.) * 255.).round() as u8
        )
    }
    let mut theme = nsh_base::ScrollbarTheme::default();
    theme.mode = nsh_base::ScrollbarMode::Always;
    theme.min_thumb_length = nsh_core::geometry::px(17.);
    let mut vertical = nsh_base::ScrollbarLook::default();
    vertical.class = Some("absolute inset-y-0 right-0 w-[10px] p-[3px] hover:p-[2px]".into());
    vertical.thumb_class = Some(
        format!(
            "w-full rounded-[2px] bg-[{}] hover:bg-[{}]",
            hex(palette.scroll_thumb),
            hex(palette.scroll_thumb_hover)
        )
        .into(),
    );
    let mut horizontal = nsh_base::ScrollbarLook::default();
    horizontal.class = Some("absolute inset-x-0 bottom-0 h-[10px] p-[3px] hover:p-[2px]".into());
    horizontal.thumb_class = Some(
        format!(
            "h-full rounded-[2px] bg-[{}] hover:bg-[{}]",
            hex(palette.scroll_thumb),
            hex(palette.scroll_thumb_hover)
        )
        .into(),
    );
    theme.vertical = Some(vertical);
    theme.horizontal = Some(horizontal);
    theme
}

#[cfg(test)]
mod tests {
    use super::*;

    fn packed(color: Hsla) -> u32 {
        u32::from(nsh_core::Rgba::from(color))
    }

    #[test]
    fn design_tokens_keep_the_gpui_values() {
        assert_eq!(packed(token("window-bg", true)), 0x0b0d12ff);
        assert_eq!(packed(token("window-bg", false)), 0xfafcffff);
        assert_eq!(packed(token("layer", true)), 0xffffff0d);
        assert_eq!(packed(token("accent", true)), 0x497ef7ff);
        assert_eq!(packed(token("danger", false)), 0xe7000bff);
    }

    #[test]
    fn surface_is_the_window_color_with_one_layer() {
        let palette = Palette::new(true, 1.0);
        assert_eq!(packed(palette.surface), 0x17191eff);
        assert_eq!(packed(palette.background), 0x0b0d12ff);
        assert_eq!(packed(palette.layer), 0xffffff0d);
    }

    #[test]
    fn remainder_keeps_finite_alpha_for_opaque_under() {
        let under = Hsla::from(nsh_core::color::rgb(0xe3e4e8));
        let over = Hsla::from(nsh_core::color::rgb(0xd5d7db));
        assert_eq!(remainder(under, over), over);
        assert!(remainder(under, over).a.is_finite());
    }

    #[test]
    fn scrollbars_are_always_visible_with_the_console_minimum() {
        let palette = Palette::new(true, 1.0);
        let theme = scrollbar_theme(&palette);
        assert_eq!(theme.mode, nsh_base::ScrollbarMode::Always);
        assert_eq!(theme.min_thumb_length.0, 17.0);
        assert!(theme.vertical.is_some() && theme.horizontal.is_some());
    }

    #[test]
    fn font_scale_multiplies_only_the_type_scale() {
        let palette = Palette::new(false, 1.25);
        assert_eq!(palette.font(13.).0, 16.25);
        assert_eq!(palette.font(12.).0, 15.0);
    }
}
