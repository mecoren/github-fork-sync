use std::sync::OnceLock;

use gfs_model::StatusKind;
use gfs_settings::ThemePref;
use serde_json::Value;

pub use crate::layout::*;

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

    /// CSS 颜色文本。完全不透明时输出十六进制，否则输出 rgba()。
    pub fn css(self) -> String {
        let r = (self.r.clamp(0., 1.) * 255.).round() as u8;
        let g = (self.g.clamp(0., 1.) * 255.).round() as u8;
        let b = (self.b.clamp(0., 1.) * 255.).round() as u8;
        if self.a >= 0.999 {
            format!("#{r:02x}{g:02x}{b:02x}")
        } else {
            format!("rgb({r} {g} {b} / {:.3})", self.a.clamp(0., 1.))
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

/// 与 GPUI/Argus 的 `filter: brightness(1.08)` 相同：HSL 亮度乘以 1.08。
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

    pub fn blended(&self, over: Color, alpha: f32) -> Color {
        over.with_alpha(alpha).blend(self.background)
    }

    /// 弹出层在 GPUI 中使用 0.96 alpha 叠在页面底色上；Blitz 对带 alpha 的
    /// CSS 背景支持不稳定，这里预合成成不透明色，视觉结果一致。
    pub fn flyout_opaque(&self) -> Color {
        self.background.blend(self.flyout).with_alpha(1.0)
    }

    pub fn tip_opaque(&self) -> Color {
        self.background.blend(self.tip).with_alpha(1.0)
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
}

/// 与 GPUI 一致：`System` 只在启动时解析一次。
pub fn resolve_dark(pref: ThemePref, system_dark: bool) -> bool {
    match pref {
        ThemePref::Dark => true,
        ThemePref::Light => false,
        ThemePref::System => system_dark,
    }
}

pub const SANS: &str = "\"Segoe UI Variable Text\", \"Segoe UI\", \"Microsoft YaHei UI\", \"Yu Gothic UI\", \"Meiryo\", \"Segoe UI Symbol\"";
pub const DISPLAY: &str = "\"Segoe UI Variable Display\", \"Segoe UI Variable Text\", \"Segoe UI\", \"Microsoft YaHei UI\"";
pub const MONO: &str = "\"Cascadia Mono\", \"Cascadia Code\", \"Consolas\"";

pub fn css_font_size(theme: &ThemeState, size: f32) -> String {
    format!("{:.2}px", theme.font(size))
}

/// 生成一份具体色值的全局样式表。Blitz alpha 对 CSS 变量/过渡支持不确定，
/// 因此这里不使用 `var(--x)`、`transition` 或 `@keyframes`。
pub fn global_css(theme: &ThemeState) -> String {
    let p = theme.palette;
    let hover = p.hover.css();
    let hover_strong = p.hover_strong.css();
    let press = p.press.css();
    let control_hover = p.control_hover.css();
    let accent = p.accent.css();
    let accent_hover = brighter(p.accent).css();
    let danger = p.danger.css();
    let danger_hover = brighter(p.danger).css();
    let ink = p.ink.css();
    let on_accent = p.on_accent.css();
    let on_danger = p.on_danger.css();
    let muted = p.muted.css();
    let faint = p.faint.css();
    let background = p.background.css();
    let layer_strong = p.layer_strong.css();
    let input_hover = mix(p.layer_strong, p.accent, 0.05).css();
    let scroll_thumb = p.scroll_thumb.css();
    let scroll_thumb_hover = p.scroll_thumb_hover.css();

    format!(
        r#"
* {{ box-sizing: border-box; }}
html, body {{ margin:0; padding:0; width:100%; height:100%; overflow:hidden; }}
body {{
  font-family: {SANS};
  font-size: {body_font};
  line-height: 1.4;
  color: {ink};
  background: {background};
  font-variant-numeric: tabular-nums;
  -webkit-user-select: none;
  user-select: none;
}}
button {{ font: inherit; color: inherit; background: transparent; border: 0; padding: 0; margin: 0; }}
input {{ font: inherit; color: inherit; background: transparent; border: 0; padding: 0; margin: 0; outline: none; }}
a {{ color: {accent}; text-decoration: none; }}
a:hover {{ color: {ink}; }}
.root {{ position: fixed; left:0; top:0; right:0; bottom:0; display:flex; flex-direction:column; background:{background}; color:{ink}; overflow:hidden; }}
.g-hover:hover {{ background:{hover}; }}
.g-hover-strong:hover {{ background:{hover_strong}; }}
.g-press:active {{ background:{press}; }}
.g-control:hover {{ background:{control_hover}; }}
.g-control:active {{ background:{press}; }}
.g-caption:hover {{ background:{control_hover}; }}
.g-caption:active {{ background:{press}; }}
.g-caption-close:hover {{ background:{danger}; color:{on_danger}; }}
.g-icon-btn:hover {{ background:{control_hover}; }}
.g-icon-btn:active {{ background:{press}; }}
.g-nav-item:hover {{ background:{hover}; color:{ink}; }}
.g-nav-item.selected:hover {{ background:{hover_strong}; }}
/* 分段选项的底色/文字色必须由 CSS 控制：内联 background/color 会压过 :hover。 */
.g-seg-option {{ background:transparent; color:{muted}; }}
.g-seg-option.selected {{ background:transparent; color:{ink}; }}
.g-seg-option:hover {{ background:{hover}; color:{ink}; }}
.g-seg-option.selected:hover {{ background:transparent; }}
.g-menu-row:hover {{ background:{hover}; }}
.g-row:hover {{ background:{hover}; }}
.g-btn-plain:hover {{ background:{control_hover}; }}
.g-btn-plain:active {{ background:{press}; }}
.g-btn-accent:hover {{ background:{accent_hover}; }}
.g-btn-accent:active {{ background:{accent}; opacity:0.9; }}
.g-btn-danger:hover {{ background:{danger_hover}; }}
.g-btn-danger:active {{ background:{danger}; opacity:0.9; }}
.g-link:hover {{ color:{ink}; }}
.g-details:hover .g-details-grip {{ opacity:1; }}
.g-checkbox {{ border:1px solid {stroke_strong}; background:{background}; border-radius:4px; }}
.g-checkbox.checked {{ border-color:{accent}; background:{accent}; color:{on_accent}; }}
/* 输入框空闲面：底色由 CSS 控制，悬停只淡淡提亮一层 accent（与 GPUI 一致）。 */
.g-input-idle {{ background:{layer_strong}; }}
.g-input-idle:hover {{ background:{input_hover}; }}
.g-scrollbar {{ position:absolute; background:transparent; }}
.g-scroll-thumb {{ background:{scroll_thumb}; border-radius:2px; }}
.g-scroll-thumb:hover {{ background:{scroll_thumb_hover}; }}
.g-muted {{ color:{muted}; }}
.g-faint {{ color:{faint}; }}
.g-accent {{ color:{accent}; }}
.g-nowrap {{ white-space:nowrap; overflow:hidden; text-overflow:ellipsis; }}
.g-mono {{ font-family: {MONO}; }}
.g-display {{ font-family: {DISPLAY}; }}
"#,
        body_font = css_font_size(theme, BASE_FONT),
        stroke_strong = p.stroke_strong.css(),
    )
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
    fn css_roundtrips_alpha_colors() {
        let color = parse_css_color("rgb(255 255 255 / 0.08)");
        let css = color.css();
        let parsed = parse_css_color(&css);
        assert!((parsed.a - color.a).abs() < 1e-3);
    }

    #[test]
    fn flyout_opaque_is_opaque() {
        for dark in [false, true] {
            let palette = Palette::build(dark);
            let color = palette.flyout_opaque();
            println!("flyout opaque dark={dark}: {}", color.css());
            assert!(color.a >= 0.999);
        }
    }
}
