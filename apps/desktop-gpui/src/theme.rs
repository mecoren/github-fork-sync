//! Linear 设计语言令牌与 GPUI Kit 主题接入。
//!
//! 色板、圆角与字号来自 Linear 风格规范（暖灰近黑画布、三档文字、7% 白描边、
//! 主题蓝沿用原应用的强调色，只给选中态 / 主按钮 / 进度强调）。GPUI Kit 的语义令牌由这里统一下发，
//! 让输入框、表格、滚动条、提示层等内置组件与自绘界面保持同一套视觉。

use std::{cell::Cell, time::Duration};

use gfs_settings::SkinPref;
use gpui_kit::component::{ActiveTheme, Theme, ThemeMode};
use gpui_kit::*;
use serde_json::Value;

use crate::skin::{self, MotifTokens, ShapeTokens};

// 布局常量统一放在 `gfs-state::layout`，状态机的表格宽度/名称列宽计算依赖它们。
pub use gfs_state::layout::{
    BASE_FONT, DETAILS_WIDTH, NAV_RAIL, NAV_WIDTH, PAGE_PADDING, STATUS_HEIGHT, TITLEBAR_HEIGHT,
};

/// 表格行高（图标 28 + 上下各 6）。
pub const ROW_HEIGHT: f32 = 40.;
/// 表头高度。
pub const HEADER_HEIGHT: f32 = 36.;
/// 列表页工具栏高度。
pub const TOOLBAR_HEIGHT: f32 = 44.;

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

/// 与 `widgets::brighter` 保持一致的主按钮悬停提亮。
fn brighter(color: Hsla) -> Hsla {
    Hsla {
        l: (color.l * 1.08).min(1.),
        ..color
    }
}

thread_local! {
    /// 当前皮肤由 `apply` 写入；`Palette::current` 与缓存键都读取它。
    static ACTIVE_SKIN: Cell<SkinPref> = const { Cell::new(SkinPref::Default) };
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
    /// 唯一主按钮底色与文字；单色皮肤为反白胶囊。
    pub action: Hsla,
    pub on_action: Hsla,
    pub action_hover: Hsla,
    pub action_active: Hsla,
    /// 点阵未亮点与反白块（阶段二点阵/反白组件使用）。
    pub dot_off: Hsla,
    pub paper: Hsla,
    pub on_paper: Hsla,
    pub paper_dot_off: Hsla,
    pub red: Hsla,
    /// 当前解析的皮肤、形状与图形策略。
    pub skin: SkinPref,
    pub shape: ShapeTokens,
    pub motif: MotifTokens,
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
            static CACHE: Cell<Option<(SkinPref, ThemeMode, Palette)>> = const { Cell::new(None) };
        }
        let skin = ACTIVE_SKIN.get();
        let mode = cx.theme().mode;
        if let Some((cached_skin, cached_mode, palette)) = CACHE.get()
            && cached_skin == skin
            && cached_mode == mode
        {
            return palette;
        }
        let palette = Self::resolve(skin, mode == ThemeMode::Dark);
        CACHE.set(Some((skin, mode, palette)));
        palette
    }

    /// 纯函数解析：皮肤 × 明暗 → 完整令牌，供 `current`、`apply` 与单测共用。
    pub fn resolve(skin: SkinPref, dark: bool) -> Self {
        match skin {
            SkinPref::Default => Self::default_palette(dark),
            SkinPref::Mono => Self::mono_palette(dark),
        }
    }

    fn default_palette(dark: bool) -> Self {
        let color = |name: &str| token(name, dark);
        let surface1 = opaque(color("surface-1"));
        let surface2 = opaque(color("surface-2"));
        let flyout = opaque(color("flyout"));
        let accent = color("accent");
        let on_accent = color("on-accent");
        let ink = color("ink");
        let ink3 = color("ink-3");
        let canvas = color("window-bg");
        let urgent = color("danger");
        Self {
            ink,
            ink2: color("ink-2"),
            ink3,
            canvas,
            surface1,
            surface2,
            hairline: color("hairline"),
            hairline_strong: color("hairline-strong"),
            hover: color("hover"),
            press: color("press"),
            control: color("control"),
            control_hover: color("control-hover"),
            accent,
            accent_ink: color("accent-ink"),
            on_accent,
            action: accent,
            on_action: on_accent,
            action_hover: brighter(accent),
            action_active: accent.opacity(0.88),
            dot_off: ink3.opacity(0.35),
            paper: ink,
            on_paper: canvas,
            paper_dot_off: canvas,
            red: urgent,
            skin: SkinPref::Default,
            shape: skin::DEFAULT_SHAPE,
            motif: skin::DEFAULT_MOTIFS,
            ok: color("success"),
            warn: color("warning"),
            urgent,
            on_urgent: color("on-danger"),
            flyout,
            tip: opaque(color("tip")),
            scrim: color("scrim"),
            scroll_thumb: color("scroll-thumb"),
            scroll_thumb_hover: color("scroll-thumb-hover"),
            dark,
        }
    }

    fn mono_palette(dark: bool) -> Self {
        let c = skin::mono_colors(dark);
        let color = |value: &str| parse_css_color(value);
        let ink = color(c.ink);
        let ink2 = color(c.ink2);
        let tile2 = color(c.tile2);
        let paper = color(c.paper);
        let on_paper = color(c.on_paper);
        let red = color(c.red);
        Self {
            ink,
            ink2,
            ink3: color(c.ink3),
            canvas: color(c.canvas),
            surface1: color(c.tile),
            surface2: tile2,
            hairline: color(c.rule),
            hairline_strong: color(c.rule),
            hover: color(c.hover),
            press: color(c.press),
            control: tile2,
            control_hover: color(c.press),
            accent: ink,
            accent_ink: ink,
            on_accent: on_paper,
            action: paper,
            on_action: on_paper,
            action_hover: paper.opacity(0.86),
            action_active: paper.opacity(0.72),
            dot_off: color(c.dot_off),
            paper,
            on_paper,
            paper_dot_off: color(c.paper_dot_off),
            red,
            skin: SkinPref::Mono,
            shape: skin::MONO_SHAPE,
            motif: skin::MONO_MOTIFS,
            ok: ink2,
            warn: ink,
            urgent: red,
            on_urgent: on_paper,
            flyout: tile2,
            tip: paper,
            scrim: gpui_kit::gpui::Rgba {
                r: 0.,
                g: 0.,
                b: 0.,
                a: if dark { 0.77 } else { 0.43 },
            }
            .into(),
            scroll_thumb: color(c.scroll_thumb),
            scroll_thumb_hover: color(c.scroll_thumb_hover),
            dark,
        }
    }

    /// 状态语义色。默认皮肤保留彩色；单色皮肤回到点/环/描边的单色语言。
    pub fn status(&self, kind: gfs_model::StatusKind) -> Hsla {
        use gfs_model::StatusKind::*;
        match self.motif.status_symbol {
            skin::StatusSymbolStyle::Semantic => match kind {
                Behind => self.warn,
                Ahead => self.ink2,
                Latest | Synced => self.ok,
                Problem => self.urgent,
                Checking => self.accent_ink,
                Unknown => self.ink3,
            },
            skin::StatusSymbolStyle::Monochrome => match kind {
                Behind | Problem => self.ink,
                Ahead | Checking => self.ink2,
                Latest | Synced => self.ink2,
                Unknown => self.ink3,
            },
        }
    }

    /// 分区标题与禁用占位用的低对比文字。
    pub fn dim(&self) -> Hsla {
        self.ink3
    }
}

pub fn apply(skin: SkinPref, mode: ThemeMode, window: &mut Window, cx: &mut App) {
    ACTIVE_SKIN.set(skin);
    Theme::change(mode, Some(window), cx);
    let p = Palette::resolve(skin, mode == ThemeMode::Dark);
    let clear = gpui_kit::gpui::transparent_black();
    let theme = Theme::global_mut(cx);
    let mut tokens = theme.semantic_tokens();
    tokens.colors.background = p.canvas;
    tokens.colors.foreground = p.ink;
    tokens.colors.surface = p.surface1;
    tokens.colors.surface_foreground = p.ink;
    tokens.colors.primary = p.action;
    tokens.colors.primary_foreground = p.on_action;
    tokens.colors.secondary = p.control;
    tokens.colors.secondary_foreground = p.ink;
    tokens.colors.muted = p.surface1;
    tokens.colors.muted_foreground = p.ink2;
    tokens.colors.accent = p.surface2;
    tokens.colors.accent_foreground = p.ink;
    tokens.colors.destructive = p.urgent;
    tokens.colors.destructive_foreground = p.on_urgent;
    tokens.colors.border = p.hairline;
    tokens.colors.input = p.surface1;
    tokens.colors.ring = p.accent_ink;
    tokens.colors.selection = p.accent.opacity(0.28);
    tokens.typography.md.size = px(BASE_FONT);
    tokens.typography.md.line_height = px(BASE_FONT * 1.4);
    tokens.typography.sans = sans();
    tokens.typography.mono = mono();
    tokens.typography.mono_md.size = px(11.5);
    theme.apply_semantic_tokens(&tokens);

    theme.colors.background = p.canvas;
    theme.colors.foreground = p.ink;
    theme.colors.popover = p.flyout;
    theme.colors.popover_foreground = p.ink;
    theme.colors.input = p.surface1;
    theme.colors.group_box = p.surface1;
    theme.colors.list = p.surface1;
    theme.colors.list_active = p.surface2;
    theme.colors.list_hover = p.hover;
    theme.colors.link = p.accent_ink;
    theme.colors.link_hover = p.ink;
    // 表头透明、无斑马纹；单色皮肤加发丝线行分隔，其余只靠悬停/选中着色。
    theme.colors.table = clear;
    theme.colors.table_head = clear;
    theme.colors.table_head_foreground = p.ink3;
    theme.colors.table_hover = p.hover;
    theme.colors.table_row_border = if p.shape.flat { p.hairline } else { clear };
    theme.colors.table_active = p.surface2;
    theme.colors.table_active_border = clear;
    theme.colors.table_even = clear;
    theme.list.active_highlight = true;
    theme.colors.danger = p.urgent;
    theme.colors.danger_hover = p.urgent;
    theme.colors.danger_active = p.urgent.opacity(0.9);
    theme.colors.danger_foreground = p.on_urgent;
    theme.colors.title_bar = if p.shape.flat { p.canvas } else { clear };
    theme.colors.title_bar_border = if p.shape.flat { p.hairline } else { clear };
    theme.colors.overlay = p.scrim;
    theme.colors.button = p.control;
    theme.colors.button_hover = p.control_hover;
    theme.colors.button_active = p.press;
    theme.colors.button_foreground = p.ink;
    theme.radius = px(p.shape.control_radius);
    theme.radius_lg = px(p.shape.panel_radius);
    theme.shadow = !p.shape.flat;
    theme.tokens = theme.colors.into();
    Theme::sync_base(cx);
    install_scrollbar(&p, cx);
    // `Theme::change` 的刷新发生在上面这些令牌写入之前，这里补一次刷新，
    // 让切换皮肤时自绘界面与内置组件都按新色板重绘。
    cx.refresh_windows();
}

/// 细而安静的滚动条：透明轨道、4px 圆角滑块、悬停加宽到 6px 并始终可见。
fn install_scrollbar(palette: &Palette, cx: &mut App) {
    let normal = palette.scroll_thumb;
    let active = palette.scroll_thumb_hover;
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

    #[test]
    fn mono_skin_resolves_oled_and_paper_palettes() {
        let dark = super::Palette::resolve(super::SkinPref::Mono, true);
        assert_eq!(dark.canvas, super::parse_css_color("#000000"));
        assert_eq!(dark.surface1, super::parse_css_color("#181818"));
        assert_eq!(dark.surface2, super::parse_css_color("#232323"));
        assert_eq!(dark.ink, super::parse_css_color("#FFFFFF"));
        assert_eq!(dark.action, super::parse_css_color("#F4F4F4"));
        assert_eq!(dark.on_action, super::parse_css_color("#000000"));
        assert_eq!(dark.accent, dark.ink);
        assert_eq!(dark.red, super::parse_css_color("#E5162F"));
        assert_eq!(dark.shape.panel_radius, 26.);
        assert_eq!(dark.shape.control_radius, 999.);
        assert!(dark.shape.flat);

        let light = super::Palette::resolve(super::SkinPref::Mono, false);
        assert_eq!(light.canvas, super::parse_css_color("#F4F4F4"));
        assert_eq!(light.surface1, super::parse_css_color("#FFFFFF"));
        assert_eq!(light.ink, super::parse_css_color("#0A0A0A"));
        assert_eq!(light.action, super::parse_css_color("#181818"));
        assert_eq!(light.red, super::parse_css_color("#C8102E"));
    }

    #[test]
    fn default_skin_action_keeps_the_existing_accent_button() {
        let dark = super::Palette::resolve(super::SkinPref::Default, true);
        assert_eq!(dark.action, super::parse_css_color("#497EF7"));
        assert_eq!(dark.on_action, dark.on_accent);
        assert_eq!(dark.accent_ink, dark.accent);
        assert!(!dark.shape.flat);
        assert_eq!(dark.shape.panel_radius, 14.);
    }
}
