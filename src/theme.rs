use std::{cell::Cell, time::Duration};

use gpui_kit::component::{ActiveTheme, Theme, ThemeMode};
use gpui_kit::*;
use serde_json::Value;

pub const TITLEBAR_HEIGHT: f32 = 48.;
pub const NAV_WIDTH: f32 = 184.;
pub const NAV_RAIL: f32 = 48.;
pub const DETAILS_WIDTH: f32 = 348.;
pub const STATUS_HEIGHT: f32 = 30.;
pub const PAGE_PADDING: f32 = 12.;
pub const CARD_RADIUS: f32 = 8.;
pub const ROW_HEIGHT: f32 = 30.;
pub const HEADER_HEIGHT: f32 = 52.;
pub const METRICS_HEIGHT: f32 = 78.;
pub const BASE_FONT: f32 = 13.;

/// 标签/标题的强调字重。组件库 0.11 在请求 500 时会把
/// 「Segoe UI Variable Text」解析到 Semibold(600) 命名实例，再用该实例
/// 重量创建文本格式，中文字符回退到微软雅黑时随之落到粗体；Argus 的定制
/// gpui 把请求的 500 原样交给 DirectWrite，中文落在常规体。为与 Argus
/// 观感一致，这里统一用常规字重，层次交给字号与颜色区分。
pub const LABEL_WEIGHT: FontWeight = FontWeight::NORMAL;

fn design() -> &'static Value {
    static DESIGN: std::sync::OnceLock<Value> = std::sync::OnceLock::new();
    DESIGN.get_or_init(|| {
        serde_json::from_str(include_str!("../resources/theme.json")).expect("theme.json")
    })
}

pub fn token(name: &str, dark: bool) -> Hsla {
    let design = design();
    let value = design[if dark { "dark" } else { "light" }][name]
        .as_str()
        .or_else(|| design["light"][name].as_str())
        .unwrap_or("#000000");
    parse_css_color(value)
}

/// CSS colors used by the design tokens: `#rrggbb`, `rgb(r g b / a)` and
/// `rgba(r, g, b, a)`. `try_parse_color` does not understand the modern
/// space-separated syntax, which would silently turn translucent layers and
/// strokes transparent.
fn parse_css_color(value: &str) -> Hsla {
    let value = value.trim();
    if let Some(hex) = value.strip_prefix('#')
        && hex.len() == 6
        && let Ok(rgb) = u32::from_str_radix(hex, 16)
    {
        return Hsla::from(gpui_kit::gpui::rgb(rgb));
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
            return Hsla::from(gpui_kit::gpui::Rgba {
                r: parts[0] / 255.,
                g: parts[1] / 255.,
                b: parts[2] / 255.,
                a: alpha,
            });
        }
    }
    gpui_kit::component::try_parse_color(value).unwrap_or_default()
}

/// 同色不同强度（描边均为黑色/白色）时，叠出 `over` 所需的独立颜色。
/// 与 Argus 的 `remainder` 相同：用于工具栏按钮更强的底边。
/// 描边为不透明色（Orbit 色板）时 `under` 已被完全覆盖，直接返回 `over`，
/// 避免除以 0 得到 NaN alpha 让底边消失。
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

/// CSS cubic-bezier 曲线在 `t` 处的取值（与 Argus 的 `bezier` 相同）。
/// 用于让分段控件的滑动与图标动效和 Argus 使用同一条缓动曲线。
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

/// Fluent 的减速入场曲线。
pub fn ease_out(t: f32) -> f32 {
    bezier(0.1, 0.9, 0.2, 1., t)
}

/// 页面/图标的入场曲线：起步快、收尾缓。
pub fn ease_enter(t: f32) -> f32 {
    bezier(0.33, 1., 0.68, 1., t)
}

/// 两个位置之间移动的 Fluent 曲线（Argus 分段控件滑动使用）。
pub fn ease_move(t: f32) -> f32 {
    bezier(0.33, 0., 0.1, 1., t)
}

/// 按比例混合两个颜色（与 Argus 的 `mix` 相同，按 alpha 加权）。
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
    /// 不透明的卡片面：后台窗口色叠加 layer，对应 Argus 的 chart_surface。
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
    pub dark: bool,
}

impl Palette {
    pub fn current(cx: &App) -> Self {
        thread_local! {
            static CACHE: Cell<Option<(ThemeMode, Hsla, Palette)>> = const { Cell::new(None) };
        }
        let theme = cx.theme();
        let mode = theme.mode;
        let primary = theme.colors.primary;
        if let Some((cached_mode, cached_primary, palette)) = CACHE.get()
            && cached_mode == mode
            && cached_primary == primary
        {
            return palette;
        }
        let palette = Self::build(cx);
        CACHE.set(Some((mode, primary, palette)));
        palette
    }

    fn build(cx: &App) -> Self {
        let theme = cx.theme();
        let dark = theme.mode == ThemeMode::Dark;
        Self {
            ink: theme.colors.foreground,
            muted: theme.colors.muted_foreground,
            faint: token("ink-3", dark),
            background: theme.colors.background,
            layer: theme.colors.group_box,
            layer_strong: token("layer-strong", dark),
            stroke: theme.colors.border,
            stroke_strong: token("stroke-strong", dark),
            hover: theme.colors.list_hover,
            hover_strong: token("hover-strong", dark),
            press: token("press", dark),
            control: token("control", dark),
            control_hover: token("control-hover", dark),
            control_checked: token("control-checked", dark),
            control_edge: remainder(token("stroke", dark), token("stroke-strong", dark)),
            surface: Hsla {
                a: 1.,
                ..token("window-bg", dark).blend(token("layer", dark))
            },
            accent: theme.colors.primary,
            on_accent: theme.colors.primary_foreground,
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

    pub fn status(&self, kind: crate::model::StatusKind) -> Hsla {
        use crate::model::StatusKind::*;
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

pub fn apply(mode: ThemeMode, window: &mut Window, cx: &mut App) {
    Theme::change(mode, Some(window), cx);
    let dark = mode == ThemeMode::Dark;
    let color = |name: &str| token(name, dark);
    let theme = Theme::global_mut(cx);
    let mut tokens = theme.semantic_tokens();
    tokens.colors.background = color("window-bg");
    tokens.colors.foreground = color("ink");
    tokens.colors.surface = Hsla {
        a: 1.,
        ..color("flyout")
    };
    tokens.colors.surface_foreground = color("ink");
    tokens.colors.primary = color("accent");
    tokens.colors.primary_foreground = color("on-accent");
    tokens.colors.secondary = color("control");
    tokens.colors.secondary_foreground = color("ink");
    tokens.colors.muted = color("layer");
    tokens.colors.muted_foreground = color("ink-2");
    tokens.colors.accent = color("hover");
    tokens.colors.accent_foreground = color("ink");
    tokens.colors.destructive = color("danger");
    tokens.colors.destructive_foreground = color("on-danger");
    tokens.colors.border = color("stroke");
    tokens.colors.input = color("control");
    tokens.colors.ring = color("accent");
    tokens.typography.md.size = px(BASE_FONT);
    tokens.typography.sans = sans();
    theme.apply_semantic_tokens(&tokens);

    theme.colors.input = color("control");
    theme.colors.group_box = color("layer");
    theme.colors.list_hover = color("hover");
    // Argus 的列表：表头与行分隔均为透明，只有悬停/选中着色。
    theme.colors.table = color("layer").opacity(0.);
    theme.colors.table_head = color("layer").opacity(0.);
    theme.colors.table_head_foreground = color("ink-2");
    theme.colors.table_hover = color("hover");
    theme.colors.table_row_border = color("stroke").opacity(0.);
    theme.colors.table_active = color("accent").opacity(0.15);
    theme.colors.table_active_border = color("accent").opacity(0.);
    theme.colors.table_even = color("layer").opacity(0.);
    theme.list.active_highlight = true;
    theme.colors.danger = color("danger");
    theme.colors.danger_hover = color("danger");
    theme.colors.danger_active = color("danger").opacity(0.9);
    theme.colors.danger_foreground = color("on-danger");
    theme.colors.title_bar = color("window-bg").opacity(0.);
    theme.colors.title_bar_border = color("stroke").opacity(0.);
    theme.colors.overlay = color("scrim").opacity(0.);
    // 按钮令牌跟随 Argus 控制面：默认按钮用 control 底与 Fluent 悬停/按下色；
    // 主按钮沿用组件库默认的高对比主色（亮色近黑、暗色近白），这里只统一默认态。
    theme.colors.button = color("control");
    theme.colors.button_hover = color("control-hover");
    theme.colors.button_active = color("press");
    theme.colors.button_foreground = color("ink");
    theme.radius_lg = px(CARD_RADIUS);
    theme.tokens = theme.colors.into();
    Theme::sync_base(cx);
    install_scrollbar(dark, cx);
}

/// Argus 的滚动条：10px 透明轨道、4px 圆角滑块，悬停时加宽到 6px，并且
/// 始终可见。组件库默认会在空闲时淡出且滑块更细，这里覆盖 Base 层的全局样式。
fn install_scrollbar(dark: bool, cx: &mut App) {
    let normal = token("scroll-thumb", dark);
    let active = token("scroll-thumb-hover", dark);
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

/// 大标题与大数字的展示字体，对应 Argus 的 display 字体。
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
        // 与 Argus 相同的根 rem，组件库的 rem 尺寸保持一致。
        window.set_rem_size(px(16.));
    }

    fn style(&self, surface: &mut Stateful<Div>, _: &mut Window, _: &mut App) {
        // Argus 的 sans 回退链：先 Segoe UI，再中文/日文回退。
        // 顺序会影响中文在 500 字重下落到 YaHei UI 的常规字面还是粗体。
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
    use super::remainder;
    use gpui_kit::gpui::Hsla;

    /// Orbit 色板的描边是不透明色；此时底色已经完全覆盖，剩余色就是 over 本身。
    /// 旧实现会在这里除以 0，得到 NaN alpha，导致按钮/输入框的更强底边消失。
    #[test]
    fn remainder_returns_over_for_opaque_under() {
        let under = Hsla::from(gpui_kit::gpui::rgb(0xe3e4e8));
        let over = Hsla::from(gpui_kit::gpui::rgb(0xd5d7db));
        let edge = remainder(under, over);
        assert!(edge.a.is_finite(), "alpha must stay finite, got {}", edge.a);
        assert_eq!(edge, over);
    }
}
