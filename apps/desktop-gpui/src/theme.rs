//! Linear 设计语言令牌与 GPUI Kit 主题接入。
//!
//! 色板、圆角与字号来自 Linear 风格规范（暖灰近黑画布、三档文字、7% 白描边、
//! 主题蓝沿用原应用的强调色，只给选中态 / 主按钮 / 进度强调）。GPUI Kit 的语义令牌由这里统一下发，
//! 让输入框、表格、滚动条、提示层等内置组件与自绘界面保持同一套视觉。

use std::{cell::Cell, time::Duration};

use gpui_kit::component::{ActiveTheme, Theme, ThemeMode};
use gpui_kit::*;
use serde_json::Value;

// 布局常量统一放在 `gfs-state::layout`，状态机的表格宽度/名称列宽计算依赖它们。
pub use gfs_state::layout::{
    BASE_FONT, DETAILS_WIDTH, NAV_RAIL, NAV_WIDTH, PAGE_PADDING, STATUS_HEIGHT, TITLEBAR_HEIGHT,
};

/// 面板（数据面板、详情栏、对话框）圆角。
pub const PANEL_RADIUS: f32 = 14.;
/// 属性 chip / 菜单项 / 行内小块的圆角。
pub const CHIP_RADIUS: f32 = 6.;
/// 列表行左侧图标的圆角。
pub const ROW_ICON_RADIUS: f32 = 7.;
/// 按钮、输入框、分段控件的圆角。
pub const CONTROL_RADIUS: f32 = 8.;
/// 表格行高（图标 28 + 上下各 6）。
pub const ROW_HEIGHT: f32 = 40.;
/// 表头高度。
pub const HEADER_HEIGHT: f32 = 36.;
/// 列表页工具栏高度。
pub const TOOLBAR_HEIGHT: f32 = 44.;
/// 概览数据面板高度。
pub const METRICS_HEIGHT: f32 = 96.;

/// 中文与通用标签的强调字重。
///
/// 组件库会把请求 500 的「Segoe UI Variable Text」解析到 Semibold 命名实例，
/// 中文回退到微软雅黑时随之落到粗体；规范要求中文标题不超过 medium(500) 的
/// 轻盈观感，因此中文标签统一用常规字重，层次交给字号与颜色。
pub const LABEL_WEIGHT: FontWeight = FontWeight::NORMAL;
/// 数字与拉丁字母标题的强调字重（Segoe UI Variable Display）。
pub const TITLE_WEIGHT: FontWeight = FontWeight::MEDIUM;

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

/// 不透明化一个令牌色。
fn opaque(color: Hsla) -> Hsla {
    Hsla { a: 1., ..color }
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
        let color = |name: &str| token(name, dark);
        let surface1 = opaque(color("surface-1"));
        let surface2 = opaque(color("surface-2"));
        let flyout = opaque(color("flyout"));
        Self {
            ink: color("ink"),
            ink2: color("ink-2"),
            ink3: color("ink-3"),
            canvas: color("window-bg"),
            surface1,
            surface2,
            hairline: color("hairline"),
            hairline_strong: color("hairline-strong"),
            hover: color("hover"),
            press: color("press"),
            control: color("control"),
            control_hover: color("control-hover"),
            accent: color("accent"),
            accent_ink: color("accent-ink"),
            on_accent: color("on-accent"),
            ok: color("success"),
            warn: color("warning"),
            urgent: color("danger"),
            on_urgent: color("on-danger"),
            flyout,
            tip: opaque(color("tip")),
            scrim: color("scrim"),
            scroll_thumb: color("scroll-thumb"),
            scroll_thumb_hover: color("scroll-thumb-hover"),
            dark,
        }
    }

    /// 状态语义色只出现在 ≤16pt 的状态符号里，不给整段文字染色。
    pub fn status(&self, kind: gfs_model::StatusKind) -> Hsla {
        use gfs_model::StatusKind::*;
        match kind {
            Behind => self.warn,
            Ahead => self.ink2,
            Latest | Synced => self.ok,
            Problem => self.urgent,
            Checking => self.accent_ink,
            Unknown => self.ink3,
        }
    }

    /// 分区标题与禁用占位用的低对比文字。
    pub fn dim(&self) -> Hsla {
        self.ink3
    }
}

pub fn apply(mode: ThemeMode, window: &mut Window, cx: &mut App) {
    Theme::change(mode, Some(window), cx);
    let dark = mode == ThemeMode::Dark;
    let color = |name: &str| token(name, dark);
    let clear = gpui_kit::gpui::transparent_black();
    let surface1 = opaque(color("surface-1"));
    let surface2 = opaque(color("surface-2"));
    let flyout = opaque(color("flyout"));
    let theme = Theme::global_mut(cx);
    let mut tokens = theme.semantic_tokens();
    tokens.colors.background = color("window-bg");
    tokens.colors.foreground = color("ink");
    tokens.colors.surface = surface1;
    tokens.colors.surface_foreground = color("ink");
    tokens.colors.primary = color("accent");
    tokens.colors.primary_foreground = color("on-accent");
    tokens.colors.secondary = color("control");
    tokens.colors.secondary_foreground = color("ink");
    tokens.colors.muted = surface1;
    tokens.colors.muted_foreground = color("ink-2");
    tokens.colors.accent = surface2;
    tokens.colors.accent_foreground = color("ink");
    tokens.colors.destructive = color("danger");
    tokens.colors.destructive_foreground = color("on-danger");
    tokens.colors.border = color("hairline");
    tokens.colors.input = surface1;
    tokens.colors.ring = color("accent-ink");
    tokens.colors.selection = color("accent").opacity(0.28);
    tokens.typography.md.size = px(BASE_FONT);
    tokens.typography.md.line_height = px(BASE_FONT * 1.4);
    tokens.typography.sans = sans();
    tokens.typography.mono = mono();
    tokens.typography.mono_md.size = px(11.5);
    theme.apply_semantic_tokens(&tokens);

    theme.colors.background = color("window-bg");
    theme.colors.foreground = color("ink");
    theme.colors.popover = flyout;
    theme.colors.popover_foreground = color("ink");
    theme.colors.input = surface1;
    theme.colors.group_box = surface1;
    theme.colors.list = surface1;
    theme.colors.list_active = surface2;
    theme.colors.list_hover = color("hover");
    theme.colors.link = color("accent-ink");
    theme.colors.link_hover = color("ink");
    // Linear 的列表：表头透明、行无分隔线与斑马纹，只有悬停/选中着色。
    theme.colors.table = clear;
    theme.colors.table_head = clear;
    theme.colors.table_head_foreground = color("ink-3");
    theme.colors.table_hover = color("hover");
    theme.colors.table_row_border = clear;
    theme.colors.table_active = surface2;
    theme.colors.table_active_border = clear;
    theme.colors.table_even = clear;
    theme.list.active_highlight = true;
    theme.colors.danger = color("danger");
    theme.colors.danger_hover = color("danger");
    theme.colors.danger_active = color("danger").opacity(0.9);
    theme.colors.danger_foreground = color("on-danger");
    theme.colors.title_bar = clear;
    theme.colors.title_bar_border = clear;
    theme.colors.overlay = color("scrim");
    // 次级按钮：白 5% 底 + ink 文字；主色按钮走主题蓝。
    theme.colors.button = color("control");
    theme.colors.button_hover = color("control-hover");
    theme.colors.button_active = color("press");
    theme.colors.button_foreground = color("ink");
    theme.radius = px(CONTROL_RADIUS);
    theme.radius_lg = px(PANEL_RADIUS);
    theme.tokens = theme.colors.into();
    Theme::sync_base(cx);
    install_scrollbar(dark, cx);
}

/// 细而安静的滚动条：透明轨道、4px 圆角滑块、悬停加宽到 6px 并始终可见。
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
    /// 设计规范的核心令牌必须落在预期位置，避免被误改回纯黑/纯白。
    #[test]
    fn linear_tokens_keep_the_warm_canvas_and_original_accent() {
        let dark =
            |name: &str| super::parse_css_color(super::design()["dark"][name].as_str().unwrap());
        assert_eq!(dark("window-bg"), super::parse_css_color("#0E0E10"));
        assert_eq!(dark("surface-1"), super::parse_css_color("#161618"));
        assert_eq!(dark("surface-2"), super::parse_css_color("#1D1D20"));
        let light =
            |name: &str| super::parse_css_color(super::design()["light"][name].as_str().unwrap());
        assert_eq!(light("accent"), super::parse_css_color("#2B62EF"));
        assert_eq!(dark("accent"), super::parse_css_color("#497EF7"));
        assert_eq!(dark("ink"), super::parse_css_color("#EDEDEF"));
        assert!(dark("hairline").a < 0.1);
    }
}
