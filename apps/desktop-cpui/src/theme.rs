//! 设计令牌与调色板，与 GPUI / Slint 端同源。
//!
//! 颜色来自 `resources/theme.json`；派生色（surface、control_edge）与 GPUI
//! `theme.rs` 使用同一套 blend/mix/remainder 算法，保证两个端口的纯色像素一致。

use std::sync::OnceLock;

use cpui::Color;
use serde_json::Value;

// 布局常量统一由 `gfs-state::layout` 提供，避免与 GPUI 基准分叉。
pub use gfs_state::layout::{
    BASE_FONT, CARD_RADIUS, DETAILS_WIDTH, HEADER_HEIGHT, LINE_HEIGHT, METRICS_HEIGHT, NAV_RAIL,
    NAV_WIDTH, PAGE_PADDING, ROW_HEIGHT, STATUS_HEIGHT, TITLEBAR_HEIGHT,
};

pub const LABEL_WEIGHT: cpui::FontWeight = cpui::FontWeight::NORMAL;

pub const TRANSPARENT: Color = Color::hex(0).alpha(0.0);

/// 正文字体：直接使用系统变量字体文件，默认 opsz=10.5 即 GPUI 的 Text 实例。
pub const SANS_PATH: &str = r"C:\Windows\Fonts\SegUIVar.ttf";
pub const MONO_FAMILY: &str = "Cascadia Mono";
pub const CJK_FAMILY: &str = "Microsoft YaHei UI";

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

/// CSS colors used by the design tokens: `#rrggbb`, `rgb(r g b / a)` and
/// `rgba(r, g, b, a)`.
pub fn parse_css_color(value: &str) -> Color {
    let value = value.trim();
    if let Some(hex) = value.strip_prefix('#')
        && (hex.len() == 6 || hex.len() == 8)
        && let Ok(rgba) = u32::from_str_radix(hex, 16)
    {
        // #rrggbbaa 与 GPUI 的 theme.json 写法一致（如 hairline #00000012）。
        let (rgb, alpha) = if hex.len() == 8 {
            (rgba >> 8, (rgba & 0xff) as f32 / 255.0)
        } else {
            (rgba, 1.0)
        };
        return Color::hex(rgb).alpha(alpha);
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
                r: parts[0] / 255.0,
                g: parts[1] / 255.0,
                b: parts[2] / 255.0,
                a: alpha.parse::<f32>().unwrap_or(1.0),
            };
        }
    }
    Color::hex(0)
}

/// `over` 叠在 `under` 之上，返回不预乘的合成色。
pub fn blend(under: Color, over: Color) -> Color {
    let out = over.a + under.a * (1.0 - over.a);
    if out <= f32::EPSILON {
        return TRANSPARENT;
    }
    let channel = |u: f32, o: f32| (o * over.a + u * under.a * (1.0 - over.a)) / out;
    Color {
        r: channel(under.r, over.r),
        g: channel(under.g, over.g),
        b: channel(under.b, over.b),
        a: out,
    }
}

/// 按 alpha 加权混合两个颜色（与 GPUI Palette::mix 相同）。
pub fn mix(from: Color, to: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    let alpha = from.a + (to.a - from.a) * t;
    if alpha <= 0.0 {
        return TRANSPARENT;
    }
    let channel = |x: f32, y: f32| (x * from.a + (y * to.a - x * from.a) * t) / alpha;
    Color {
        r: channel(from.r, to.r),
        g: channel(from.g, to.g),
        b: channel(from.b, to.b),
        a: alpha,
    }
}

/// 同色不同强度（描边均为黑/白）时，叠出 `over` 所需的独立颜色。
pub fn remainder(under: Color, over: Color) -> Color {
    let uncovered = 1.0 - under.a;
    if uncovered <= f32::EPSILON {
        return over;
    }
    Color {
        a: 1.0 - (1.0 - over.a) / uncovered,
        ..over
    }
}

/// `filter: brightness(1.08)` 等价实现（HSL 亮度 ×1.08）。
pub fn brighter(color: Color) -> Color {
    let (h, s, l) = rgb_to_hsl(color.r, color.g, color.b);
    let (r, g, b) = hsl_to_rgb(h, s, (l * 1.08).min(1.0));
    Color { r, g, b, ..color }
}

fn rgb_to_hsl(r: f32, g: f32, b: f32) -> (f32, f32, f32) {
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let l = (max + min) / 2.0;
    if (max - min).abs() <= f32::EPSILON {
        return (0.0, 0.0, l);
    }
    let d = max - min;
    let s = if l > 0.5 {
        d / (2.0 - max - min)
    } else {
        d / (max + min)
    };
    let h = if max == r {
        ((g - b) / d + if g < b { 6.0 } else { 0.0 }) / 6.0
    } else if max == g {
        ((b - r) / d + 2.0) / 6.0
    } else {
        ((r - g) / d + 4.0) / 6.0
    };
    (h, s, l)
}

fn hsl_to_rgb(h: f32, s: f32, l: f32) -> (f32, f32, f32) {
    if s <= f32::EPSILON {
        return (l, l, l);
    }
    let q = if l < 0.5 {
        l * (1.0 + s)
    } else {
        l + s - l * s
    };
    let p = 2.0 * l - q;
    let hue = |mut t: f32| {
        if t < 0.0 {
            t += 1.0;
        }
        if t > 1.0 {
            t -= 1.0;
        }
        if t < 1.0 / 6.0 {
            p + (q - p) * 6.0 * t
        } else if t < 0.5 {
            q
        } else if t < 2.0 / 3.0 {
            p + (q - p) * (2.0 / 3.0 - t) * 6.0
        } else {
            p
        }
    };
    (hue(h + 1.0 / 3.0), hue(h), hue(h - 1.0 / 3.0))
}

/// CSS cubic-bezier 曲线在 `t` 处的取值。
pub fn bezier(x1: f32, y1: f32, x2: f32, y2: f32, t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    let curve = |a: f32, b: f32, s: f32| {
        let u = 1.0 - s;
        3.0 * u * u * s * a + 3.0 * u * s * s * b + s * s * s
    };
    let (mut low, mut high) = (0.0f32, 1.0f32);
    for _ in 0..24 {
        let mid = (low + high) / 2.0;
        if curve(x1, x2, mid) < t {
            low = mid;
        } else {
            high = mid;
        }
    }
    curve(y1, y2, (low + high) / 2.0)
}

pub fn ease_out(t: f32) -> f32 {
    bezier(0.1, 0.9, 0.2, 1.0, t)
}

pub fn ease_enter(t: f32) -> f32 {
    bezier(0.33, 1.0, 0.68, 1.0, t)
}

pub fn ease_move(t: f32) -> f32 {
    bezier(0.33, 0.0, 0.1, 1.0, t)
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
    /// 不透明卡片面：window-bg 叠加 layer。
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
            surface: blend(token("window-bg", dark), token("layer", dark)).alpha(1.0),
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
}

/// 按字体缩放生成 CPUI 主题。布局尺寸不随字号缩放，与 GPUI 一致。
pub fn cpui_theme(palette: &Palette, scale: f32) -> cpui::Theme {
    let mut theme = if palette.dark {
        cpui::Theme::dark()
    } else {
        cpui::Theme::light()
    };
    theme.background = palette.background;
    theme.foreground = palette.ink;
    // 输入框/按钮外壳全部由应用自绘；内置控件不应再画一层。
    theme.surface = TRANSPARENT;
    theme.muted = palette.layer;
    theme.muted_foreground = palette.faint;
    theme.border = TRANSPARENT;
    theme.border_strong = TRANSPARENT;
    theme.accent = palette.accent;
    theme.accent_hover = brighter(palette.accent);
    theme.accent_active = palette.accent.alpha(0.9);
    theme.accent_foreground = palette.on_accent;
    theme.secondary = palette.control;
    theme.secondary_foreground = palette.ink;
    theme.danger = palette.danger;
    theme.danger_hover = brighter(palette.danger);
    theme.danger_active = palette.danger.alpha(0.9);
    theme.danger_foreground = palette.on_danger;
    theme.success = palette.success;
    theme.success_foreground = Color::hex(0xffffff);
    theme.warning = palette.warning;
    theme.warning_foreground = Color::hex(0xffffff);
    theme.ring = TRANSPARENT;
    theme.shadow = Color::hex(0x000000).alpha(0.18);
    theme.scrim = Color::hex(0x000000).alpha(0.28);
    theme.tooltip = palette.tip;
    theme.tooltip_foreground = palette.ink;
    theme.selection = palette.accent.alpha(0.25);

    theme.font_size = 13.0 * scale;
    theme.font_size_sm = 12.0 * scale;
    theme.font_size_heading = 15.0 * scale;
    theme.font_size_title = 20.0 * scale;
    theme.text_scale = 1.0;
    theme.radius_sm = 4.0;
    theme.radius = 4.0;
    theme.radius_lg = CARD_RADIUS;
    theme.control_height_sm = 24.0;
    theme.control_height = 32.0;
    theme.control_height_lg = 40.0;
    theme.row_height = ROW_HEIGHT;
    theme.spacing = 8.0;
    // 内置过渡全部关闭；所有动效由应用显式驱动。
    theme.motion = 0.0;
    theme.disabled_opacity = 0.5;
    theme
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokens_match_the_gpui_baseline() {
        let baseline: Value =
            serde_json::from_str(include_str!("../../desktop-gpui/resources/theme.json"))
                .expect("gpui theme");
        for dark in [false, true] {
            let mode = if dark { "dark" } else { "light" };
            for name in [
                "accent",
                "accent-ink",
                "on-accent",
                "ink",
                "window-bg",
                "ink-2",
                "ink-3",
                "surface-1",
                "surface-2",
                "layer",
                "layer-strong",
                "hover",
                "hover-strong",
                "press",
                "hairline",
                "hairline-strong",
                "stroke",
                "stroke-strong",
                "control",
                "control-hover",
                "control-checked",
                "flyout",
                "scrim",
                "success",
                "warning",
                "danger",
                "on-danger",
                "scroll-thumb",
                "scroll-thumb-hover",
                "tip",
            ] {
                let expected = parse_css_color(baseline[mode][name].as_str().unwrap());
                let actual = token(name, dark);
                assert_eq!(
                    (actual.r, actual.g, actual.b, actual.a),
                    (expected.r, expected.g, expected.b, expected.a),
                    "{mode}.{name}"
                );
            }
        }
    }

    #[test]
    fn opaque_remainder_keeps_the_stronger_color() {
        let under = Color::hex(0xe3e4e8);
        let over = Color::hex(0xd5d7db);
        let edge = remainder(under, over);
        assert!(edge.a.is_finite());
        assert_eq!(edge, over);
    }

    #[test]
    fn mix_matches_the_alpha_weighted_formula() {
        let under = Color::hex(0xffffff).alpha(0.5);
        let over = Color::hex(0x000000).alpha(1.0);
        let mixed = mix(under, over, 0.5);
        assert!(mixed.a > 0.7);
        assert!(mixed.r < under.r);
    }

    #[test]
    fn brighter_keeps_alpha() {
        let color = Color::hex(0x2b62ef);
        let bright = brighter(color);
        assert_eq!(bright.a, color.a);
        assert!(bright.r >= color.r);
        assert!(bright.b >= color.b);
    }

    #[test]
    fn theme_sizes_do_not_scale_with_font_scale() {
        let palette = Palette::build(true);
        let normal = cpui_theme(&palette, 1.0);
        let large = cpui_theme(&palette, 1.25);
        assert_eq!(normal.control_height, large.control_height);
        assert_eq!(normal.row_height, large.row_height);
        assert!((large.font_size - 16.25).abs() < f32::EPSILON);
    }
}
