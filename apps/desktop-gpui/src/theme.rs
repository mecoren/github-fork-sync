//! Linear 设计语言令牌与 GPUI Kit 主题接入。
//!
//! 色板、圆角与字号来自 Linear 风格规范（暖灰近黑画布、三档文字、7% 白描边、
//! 主题蓝沿用原应用的强调色，只给选中态 / 主按钮 / 进度强调）。GPUI Kit 的语义令牌由这里统一下发，
//! 让输入框、表格、滚动条、提示层等内置组件与自绘界面保持同一套视觉。

use std::{
    cell::{Cell, RefCell},
    time::Duration,
};

use gfs_settings::SkinPref;
use gpui_kit::component::{ActiveTheme, Theme, ThemeMode};
use gpui_kit::*;

use crate::skin::{self, MotifTokens, ShapeTokens, TypographyTokens};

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

thread_local! {
    /// 当前皮肤由 `apply` 写入；`Palette::current` 与缓存键都读取它。
    static ACTIVE_SKIN: RefCell<SkinPref> = RefCell::new(SkinPref::default());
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
    /// 当前解析的皮肤 ID、形状、图形与字体策略。
    pub skin: &'static str,
    pub shape: ShapeTokens,
    pub motif: MotifTokens,
    pub typography: TypographyTokens,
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
            static CACHE: Cell<Option<(&'static str, ThemeMode, Palette)>> =
                const { Cell::new(None) };
        }
        let skin = ACTIVE_SKIN.with(|active| active.borrow().clone());
        let resolved_id = gfs_skin::find(skin.as_str())
            .map(|spec| spec.id)
            .unwrap_or(gfs_skin::DEFAULT_SKIN_ID);
        let mode = cx.theme().mode;
        if let Some((cached_skin, cached_mode, palette)) = CACHE.get()
            && cached_skin == resolved_id
            && cached_mode == mode
        {
            return palette;
        }
        let palette = Self::resolve(skin, mode == ThemeMode::Dark);
        CACHE.set(Some((palette.skin, mode, palette)));
        palette
    }

    /// 纯函数解析：皮肤 × 明暗 → 共享令牌 → GPUI 颜色。
    pub fn resolve(skin: SkinPref, dark: bool) -> Self {
        let resolved = gfs_skin::resolve(skin.as_str(), skin::ColorScheme::from_dark(dark));
        let p = resolved.palette;
        let color = skin::color;
        Self {
            ink: color(p.ink),
            ink2: color(p.ink2),
            ink3: color(p.ink3),
            canvas: color(p.canvas),
            surface1: color(p.surface1),
            surface2: color(p.surface2),
            hairline: color(p.hairline),
            hairline_strong: color(p.hairline_strong),
            hover: color(p.hover),
            press: color(p.press),
            control: color(p.control),
            control_hover: color(p.control_hover),
            accent: color(p.accent),
            accent_ink: color(p.accent_ink),
            on_accent: color(p.on_accent),
            action: color(p.action),
            on_action: color(p.on_action),
            action_hover: color(p.action_hover),
            action_active: color(p.action_active),
            dot_off: color(p.dot_off),
            paper: color(p.paper),
            on_paper: color(p.on_paper),
            paper_dot_off: color(p.paper_dot_off),
            red: color(p.red),
            skin: resolved.id,
            shape: resolved.shape,
            motif: resolved.motif,
            typography: resolved.typography,
            ok: color(p.ok),
            warn: color(p.warn),
            urgent: color(p.urgent),
            on_urgent: color(p.on_urgent),
            flyout: color(p.flyout),
            tip: color(p.tip),
            scrim: color(p.scrim),
            scroll_thumb: color(p.scroll_thumb),
            scroll_thumb_hover: color(p.scroll_thumb_hover),
            dark,
        }
    }

    pub fn weight(&self, weight: skin::FontWeightToken) -> FontWeight {
        skin::weight(weight)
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
    ACTIVE_SKIN.with(|active| active.replace(skin.clone()));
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
    use super::Palette;
    use gfs_settings::SkinPref;
    use gpui_kit::Hsla;

    fn parse(value: &str) -> Hsla {
        gpui_kit::component::try_parse_color(value).unwrap()
    }

    /// 共享默认皮肤必须继续与 `theme.json` 基线一致（其他端仍读取该文件）。
    #[test]
    fn shared_default_palette_matches_theme_json() {
        let json: serde_json::Value =
            serde_json::from_str(include_str!("../resources/theme.json")).unwrap();
        let dark = Palette::resolve(SkinPref::default(), true);
        let light = Palette::resolve(SkinPref::default(), false);
        assert_eq!(
            dark.canvas,
            parse(json["dark"]["window-bg"].as_str().unwrap())
        );
        assert_eq!(
            dark.surface1,
            parse(json["dark"]["surface-1"].as_str().unwrap())
        );
        assert_eq!(
            dark.surface2,
            parse(json["dark"]["surface-2"].as_str().unwrap())
        );
        assert_eq!(dark.ink, parse(json["dark"]["ink"].as_str().unwrap()));
        assert_eq!(dark.accent, parse(json["dark"]["accent"].as_str().unwrap()));
        assert_eq!(
            light.accent,
            parse(json["light"]["accent"].as_str().unwrap())
        );
        assert_eq!(light.ink, parse(json["light"]["ink"].as_str().unwrap()));
        assert!(dark.skin == gfs_skin::DEFAULT_SKIN_ID);
    }

    #[test]
    fn nothing_skin_resolves_oled_and_paper_palettes() {
        let dark = Palette::resolve(SkinPref::nothing(), true);
        assert_eq!(dark.canvas, parse("#000000"));
        assert_eq!(dark.surface1, parse("#181818"));
        assert_eq!(dark.surface2, parse("#232323"));
        assert_eq!(dark.ink, parse("#FFFFFF"));
        assert_eq!(dark.action, parse("#F4F4F4"));
        assert_eq!(dark.on_action, parse("#000000"));
        assert_eq!(dark.accent, dark.ink);
        assert_eq!(dark.red, parse("#E5162F"));
        assert_eq!(dark.shape.panel_radius, 26.);
        assert_eq!(dark.shape.control_radius, 999.);
        assert!(dark.shape.flat);

        let light = Palette::resolve(SkinPref::nothing(), false);
        assert_eq!(light.canvas, parse("#F4F4F4"));
        assert_eq!(light.surface1, parse("#FFFFFF"));
        assert_eq!(light.ink, parse("#0A0A0A"));
        assert_eq!(light.action, parse("#181818"));
        assert_eq!(light.red, parse("#C8102E"));
    }

    #[test]
    fn default_skin_action_keeps_the_existing_accent_button() {
        let dark = Palette::resolve(SkinPref::default(), true);
        assert_eq!(dark.action, parse("#497EF7"));
        assert_eq!(dark.on_action, dark.on_accent);
        assert_eq!(dark.accent_ink, dark.accent);
        assert!(!dark.shape.flat);
        assert_eq!(dark.shape.panel_radius, 14.);
    }
}
