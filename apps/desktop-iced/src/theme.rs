use std::{
    sync::OnceLock,
    sync::atomic::{AtomicU32, Ordering},
};

use iced::{Color, Font};
use serde_json::Value;

// 布局常量统一由 `gfs-state::layout` 提供；导航项在本端沿用 ITEM_* 命名。
pub use gfs_state::layout::{
    BASE_FONT, CARD_RADIUS, DETAILS_WIDTH, HEADER_HEIGHT, METRICS_HEIGHT, NAV_ITEM_GAP as ITEM_GAP,
    NAV_ITEM_HEIGHT as ITEM_HEIGHT, NAV_RAIL, NAV_WIDTH, PAGE_PADDING, ROW_HEIGHT, STATUS_HEIGHT,
    TITLEBAR_HEIGHT,
};

fn design() -> &'static Value {
    static DESIGN: OnceLock<Value> = OnceLock::new();
    DESIGN.get_or_init(|| {
        serde_json::from_str(include_str!("../resources/theme.json")).expect("theme.json")
    })
}

fn token_str(name: &str, dark: bool) -> &'static str {
    let design = design();
    design[if dark { "dark" } else { "light" }][name]
        .as_str()
        .or_else(|| design["light"][name].as_str())
        .unwrap_or("#000000")
}

pub fn token(name: &str, dark: bool) -> Color {
    parse_css_color(token_str(name, dark))
}

/// CSS colors used by the design tokens: `#rrggbb`, `rgb(r g b / a)` and
/// `rgba(r, g, b, a)`. iced 的 `Color` 是 sRGB，直接按 CSS 语义解析。
fn parse_css_color(value: &str) -> Color {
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
        return Color::from_rgba8(
            ((rgb >> 16) & 0xff) as u8,
            ((rgb >> 8) & 0xff) as u8,
            (rgb & 0xff) as u8,
            alpha,
        );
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
            let alpha = alpha.parse::<f32>().unwrap_or(1.);
            return Color::from_rgba(parts[0] / 255., parts[1] / 255., parts[2] / 255., alpha);
        }
    }
    Color::BLACK
}

/// 同色不同强度（描边均为黑色/白色）时，叠出 `over` 所需的独立颜色。
/// 与 Argus 的 `remainder` 相同：用于工具栏按钮更强的底边。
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

/// CSS cubic-bezier 曲线在 `t` 处的取值（与 GPUI 端保持一致）。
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

/// gpui_kit `Transition` 的默认曲线（cubic ease-out），用于详情栏宽度与导航指示条。
pub fn ease_out_cubic(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    1. - (1. - t).powi(3)
}

/// 按比例混合两个颜色（与 GPUI 端相同，按 alpha 加权）。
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

/// 与 GPUI 的 `brightness(1.08)` 对应：HSL 亮度乘 1.08。
fn brighter(color: Color) -> Color {
    let (h, s, l) = rgb_to_hsl(color);
    hsl_to_rgb(h, s, (l * 1.08).min(1.), color.a)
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
    let h = if max == color.r {
        ((color.g - color.b) / d + if color.g < color.b { 6. } else { 0. }) / 6.
    } else if max == color.g {
        ((color.b - color.r) / d + 2.) / 6.
    } else {
        ((color.r - color.g) / d + 4.) / 6.
    };
    (h, s, l)
}

fn hsl_to_rgb(h: f32, s: f32, l: f32, a: f32) -> Color {
    if s <= 0. {
        return Color::from_rgba(l, l, l, a);
    }
    let q = if l < 0.5 { l * (1. + s) } else { l + s - l * s };
    let p = 2. * l - q;
    let channel = |mut t: f32| {
        if t < 0. {
            t += 1.
        }
        if t > 1. {
            t -= 1.
        }
        if t < 1. / 6. {
            p + (q - p) * 6. * t
        } else if t < 1. / 2. {
            q
        } else if t < 2. / 3. {
            p + (q - p) * (2. / 3. - t) * 6.
        } else {
            p
        }
    };
    Color::from_rgba(channel(h + 1. / 3.), channel(h), channel(h - 1. / 3.), a)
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
    /// 不透明的卡片面：后台窗口色叠加 layer，对应 Argus 的 chart_surface。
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
        let layer = token("layer", dark);
        Self {
            ink: token("ink", dark),
            muted: token("ink-2", dark),
            faint: token("ink-3", dark),
            background: token("window-bg", dark),
            layer,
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
            surface: blend(token("window-bg", dark), layer),
            accent: token("accent", dark),
            on_accent: token("on-accent", dark),
            success: token("success", dark),
            warning: token("warning", dark),
            danger: token("danger", dark),
            on_danger: token("on-danger", dark),
            tip: token("tip", dark),
            flyout: Color {
                a: 1.,
                ..token("flyout", dark)
            },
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

    /// 页面入场：把页面内所有颜色向窗口背景收敛，近似 GPUI 的整层不透明度。
    pub fn faded(&self, fade: f32) -> Self {
        let fade = fade.clamp(0., 1.);
        let f = |color: Color| mix(self.background, color, 1. - fade);
        Self {
            ink: f(self.ink),
            muted: f(self.muted),
            faint: f(self.faint),
            background: self.background,
            layer: f(self.layer),
            layer_strong: f(self.layer_strong),
            stroke: f(self.stroke),
            stroke_strong: f(self.stroke_strong),
            hover: f(self.hover),
            hover_strong: f(self.hover_strong),
            press: f(self.press),
            control: f(self.control),
            control_hover: f(self.control_hover),
            control_checked: f(self.control_checked),
            control_edge: f(self.control_edge),
            surface: f(self.surface),
            accent: f(self.accent),
            on_accent: f(self.on_accent),
            success: f(self.success),
            warning: f(self.warning),
            danger: f(self.danger),
            on_danger: f(self.on_danger),
            tip: f(self.tip),
            flyout: f(self.flyout),
            scroll_thumb: f(self.scroll_thumb),
            scroll_thumb_hover: f(self.scroll_thumb_hover),
            dark: self.dark,
        }
    }
}

pub fn brighter_accent(color: Color) -> Color {
    brighter(color)
}

/// 不透明合成：`over` 叠在 `under` 上，用于卡片面与菜单面。
pub fn blend(under: Color, over: Color) -> Color {
    let a = over.a + under.a * (1. - over.a);
    if a <= 0. {
        return Color::TRANSPARENT;
    }
    Color {
        r: (over.r * over.a + under.r * under.a * (1. - over.a)) / a,
        g: (over.g * over.a + under.g * under.a * (1. - over.a)) / a,
        b: (over.b * over.a + under.b * under.a * (1. - over.a)) / a,
        a,
    }
}

static FONT_SCALE: AtomicU32 = AtomicU32::new(1000);

pub fn set_font_scale(scale: f32) {
    FONT_SCALE.store((scale.clamp(0.8, 1.5) * 1000.) as u32, Ordering::Relaxed);
}

pub fn font_scale() -> f32 {
    FONT_SCALE.load(Ordering::Relaxed) as f32 / 1000.
}

pub fn font(size: f32) -> f32 {
    size * font_scale()
}

pub fn sans() -> Font {
    Font::with_name("Segoe UI Variable Text")
}

pub fn display() -> Font {
    Font::with_name("Segoe UI Variable Display")
}

/// 指标大数字使用静态 Light 字面：Segoe UI Variable Display 的 330 字重在
/// fontdb 裁剪后没有可用的 Light 实例，退回 Segoe UI Light 保持纤细观感。
pub fn display_light() -> Font {
    Font {
        family: iced::font::Family::Name("Segoe UI"),
        weight: iced::font::Weight::Light,
        ..Font::DEFAULT
    }
}

pub fn mono() -> Font {
    Font::with_name("Cascadia Mono")
}

pub fn iced_theme(dark: bool) -> iced::Theme {
    let palette = Palette::build(dark);
    iced::Theme::custom(
        if dark {
            "GitHub Fork Sync Dark"
        } else {
            "GitHub Fork Sync Light"
        },
        iced::theme::Palette {
            background: palette.background,
            text: palette.ink,
            primary: palette.accent,
            success: palette.success,
            warning: palette.warning,
            danger: palette.danger,
        },
    )
}

/// Argus 的滚动条：10px 透明轨道、4px 圆角滑块，悬停时提亮。
pub fn scrollable_style(
    palette: Palette,
) -> impl Fn(&iced::Theme, iced::widget::scrollable::Status) -> iced::widget::scrollable::Style + use<>
{
    move |_, status| {
        let hovered = matches!(
            status,
            iced::widget::scrollable::Status::Hovered {
                is_vertical_scrollbar_hovered: true,
                ..
            } | iced::widget::scrollable::Status::Dragged {
                is_vertical_scrollbar_dragged: true,
                ..
            }
        );
        let rail = iced::widget::scrollable::Rail {
            background: None,
            border: iced::Border::default(),
            scroller: iced::widget::scrollable::Scroller {
                background: if hovered {
                    palette.scroll_thumb_hover.into()
                } else {
                    palette.scroll_thumb.into()
                },
                border: iced::Border {
                    radius: 2.0.into(),
                    ..Default::default()
                },
            },
        };
        iced::widget::scrollable::Style {
            container: iced::widget::container::Style::default(),
            vertical_rail: rail,
            horizontal_rail: rail,
            gap: None,
            auto_scroll: iced::widget::scrollable::AutoScroll {
                background: palette.flyout.into(),
                border: iced::Border {
                    radius: 6.0.into(),
                    width: 1.,
                    color: palette.stroke_strong,
                },
                shadow: iced::Shadow {
                    color: Color::BLACK.scale_alpha(0.2),
                    offset: iced::Vector::new(0., 2.),
                    blur_radius: 8.,
                },
                icon: palette.muted,
            },
        }
    }
}

/// 页面滚动条：轨道 10px、滑块 4px（与 GPUI 端一致）。
pub fn page_scrollbar() -> iced::widget::scrollable::Scrollbar {
    iced::widget::scrollable::Scrollbar::new()
        .width(10.)
        .margin(0.)
        .scroller_width(4.)
        .anchor(iced::widget::scrollable::Anchor::End)
}

#[cfg(test)]
mod tests {
    use super::{Palette, bezier, mix, parse_css_color, remainder};
    use iced::Color;

    #[test]
    fn parses_css_hex_and_modern_rgb() {
        assert_eq!(
            parse_css_color("#2b62ef"),
            Color::from_rgba8(43, 98, 239, 1.)
        );
        let layer = parse_css_color("rgb(255 255 255 / 0.5)");
        assert_eq!((layer.r, layer.g, layer.b), (1., 1., 1.));
        assert!((layer.a - 0.5).abs() < f32::EPSILON);
    }

    #[test]
    fn remainder_returns_over_for_opaque_under() {
        let under = Color::from_rgb8(0xe3, 0xe4, 0xe8);
        let over = Color::from_rgb8(0xd5, 0xd7, 0xdb);
        let edge = remainder(under, over);
        assert!(edge.a.is_finite());
        assert_eq!(edge, over);
    }

    #[test]
    fn bezier_ends_are_exact_and_midpoint_monotonic() {
        assert!(bezier(0.33, 1., 0.68, 1., 0.).abs() < 1e-5);
        assert!((bezier(0.33, 1., 0.68, 1., 1.) - 1.).abs() < 1e-5);
        let mid = bezier(0.33, 1., 0.68, 1., 0.5);
        assert!(mid > 0.5 && mid < 1.);
    }

    #[test]
    fn ease_out_cubic_matches_the_transition_curve() {
        assert!(super::ease_out_cubic(0.).abs() < 1e-6);
        assert!((super::ease_out_cubic(1.) - 1.).abs() < 1e-6);
        assert!((super::ease_out_cubic(0.5) - 0.875).abs() < 1e-6);
    }

    #[test]
    fn theme_tokens_match_the_gpui_baseline() {
        assert_eq!(
            include_str!("../resources/theme.json"),
            include_str!("../../desktop-gpui/resources/theme.json")
        );
    }

    #[test]
    fn palettes_expose_all_tokens() {
        for dark in [false, true] {
            let palette = Palette::build(dark);
            assert_eq!(palette.dark, dark);
            assert!(palette.flyout.a >= 1.);
            assert_eq!(palette.surface.a, 1.);
        }
    }

    #[test]
    fn mix_preserves_alpha_weighting() {
        let clear = Color {
            a: 0.,
            ..Color::WHITE
        };
        let solid = Color::BLACK;
        let mixed = mix(clear, solid, 0.5);
        assert_eq!(mixed.a, 0.5);
        assert_eq!((mixed.r, mixed.g, mixed.b), (0., 0., 0.));
    }
}
