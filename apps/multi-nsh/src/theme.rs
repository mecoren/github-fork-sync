//! nsh 端的共享皮肤桥接：把 `gfs-skin` 的解析结果转换为 nsh 的 `Hsla` 令牌。
//!
//! 皮肤定义、色板与图形策略在 `crates/gfs-skin`；本文件只保留平台字体常量、
//! 布局常量与 nsh 侧的颜色类型转换。

use gfs_settings::SkinPref;
use gfs_skin::{
    self, ColorScheme, ComponentColors, EmptyStateStyle, FontWeightToken, MetricLayout,
    MotifTokens, PageHeaderStyle, Rgba, ShapeTokens, StatusSymbolStyle, TypographyTokens,
};
use nsh_core::prelude::*;

pub use gfs_state::layout::*;

/// nsh 端侧边栏与共享布局基准一致（184），折叠态 48。
pub const RAIL_WIDTH: f32 = NAV_WIDTH;
/// 桌面窗口宽度低于该值时隐藏侧边栏、改用底部导航。
pub const RAIL_BREAKPOINT: f32 = 1080.;

/// Widget 网格外边距。
pub const GUTTER: f32 = 16.;
/// Widget 之间的间隙。
pub const WIDGET_GAP: f32 = 10.;

#[cfg(target_os = "windows")]
pub const SANS: &str = "Segoe UI Variable Text";
#[cfg(target_os = "windows")]
pub const DISPLAY: &str = "Segoe UI Variable Display";
#[cfg(target_os = "windows")]
pub const MONO: &str = "Cascadia Mono";

#[cfg(target_os = "macos")]
pub const SANS: &str = "PingFang SC";
#[cfg(target_os = "macos")]
pub const DISPLAY: &str = "PingFang SC";
#[cfg(target_os = "macos")]
pub const MONO: &str = "SF Mono";

#[cfg(target_os = "android")]
pub const SANS: &str = "sans-serif";
#[cfg(target_os = "android")]
pub const DISPLAY: &str = "sans-serif";
#[cfg(target_os = "android")]
pub const MONO: &str = "monospace";

#[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "android")))]
pub const SANS: &str = "Noto Sans CJK SC";
#[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "android")))]
pub const DISPLAY: &str = "Noto Sans CJK SC";
#[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "android")))]
pub const MONO: &str = "monospace";

/// 完全透明的颜色占位（避免未选控件绘制底色）。
pub fn clear() -> Hsla {
    Hsla::from(nsh_core::color::rgba(0x00000000))
}

fn color(value: Rgba) -> Hsla {
    Hsla::from(nsh_core::color::rgba(value.packed()))
}

#[derive(Clone, Copy, Debug)]
pub struct ComponentPalette {
    pub choice_track: Hsla,
    pub choice_pill: Hsla,
    pub choice_pill_text: Hsla,
    pub choice_text: Hsla,
    pub choice_pill_border: Hsla,
    pub input_bg: Hsla,
    pub input_border: Hsla,
    pub input_focus_border: Hsla,
    pub nav_selected_bg: Hsla,
    pub nav_selected_fg: Hsla,
    pub nav_selected_border: Hsla,
    pub toast_bg: Hsla,
    pub toast_fg: Hsla,
    pub toast_border: Hsla,
    pub menu_bg: Hsla,
    pub menu_hover: Hsla,
}

impl ComponentPalette {
    fn new(c: ComponentColors) -> Self {
        Self {
            choice_track: color(c.choice_track),
            choice_pill: color(c.choice_pill),
            choice_pill_text: color(c.choice_pill_text),
            choice_text: color(c.choice_text),
            choice_pill_border: color(c.choice_pill_border),
            input_bg: color(c.input_bg),
            input_border: color(c.input_border),
            input_focus_border: color(c.input_focus_border),
            nav_selected_bg: color(c.nav_selected_bg),
            nav_selected_fg: color(c.nav_selected_fg),
            nav_selected_border: color(c.nav_selected_border),
            toast_bg: color(c.toast_bg),
            toast_fg: color(c.toast_fg),
            toast_border: color(c.toast_border),
            menu_bg: color(c.menu_bg),
            menu_hover: color(c.menu_hover),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub dark: bool,
    /// 页面底色。
    pub background: Hsla,
    /// Widget 方块（surface1）。
    pub tile: Hsla,
    /// 方块内的次级面、未选胶囊、输入框（surface2）。
    pub tile2: Hsla,
    pub rule: Hsla,
    pub stroke: Hsla,
    pub ink: Hsla,
    pub muted: Hsla,
    pub faint: Hsla,
    pub dot_off: Hsla,
    pub red: Hsla,
    pub paper: Hsla,
    pub on_paper: Hsla,
    pub paper_dot_off: Hsla,
    pub hover: Hsla,
    pub press: Hsla,
    pub scrim: Hsla,
    pub scroll_thumb: Hsla,
    pub scroll_thumb_hover: Hsla,
    pub accent: Hsla,
    pub accent_ink: Hsla,
    pub action: Hsla,
    pub on_action: Hsla,
    pub action_hover: Hsla,
    pub action_active: Hsla,
    pub control: Hsla,
    pub control_hover: Hsla,
    pub success: Hsla,
    pub warning: Hsla,
    pub danger: Hsla,
    pub on_danger: Hsla,
    pub components: ComponentPalette,
    pub shape: ShapeTokens,
    pub motif: MotifTokens,
    pub typography: TypographyTokens,
    pub skin_id: &'static str,
    /// 字体缩放；布局常量保持设计尺寸。
    pub scale: f32,
}

impl Palette {
    pub fn new(dark: bool, scale: f32, skin: &SkinPref) -> Self {
        let resolved = gfs_skin::resolve(skin.as_str(), ColorScheme::from_dark(dark));
        let p = resolved.palette;
        Self {
            dark,
            background: color(p.canvas),
            tile: color(p.surface1),
            tile2: color(p.surface2),
            rule: color(p.hairline),
            stroke: color(p.hairline),
            ink: color(p.ink),
            muted: color(p.ink2),
            faint: color(p.ink3),
            dot_off: color(p.dot_off),
            red: color(p.red),
            paper: color(p.paper),
            on_paper: color(p.on_paper),
            paper_dot_off: color(p.paper_dot_off),
            hover: color(p.hover),
            press: color(p.press),
            scrim: color(p.scrim),
            scroll_thumb: color(p.scroll_thumb),
            scroll_thumb_hover: color(p.scroll_thumb_hover),
            accent: color(p.accent_ink),
            accent_ink: color(p.accent_ink),
            action: color(p.action),
            on_action: color(p.on_action),
            action_hover: color(p.action_hover),
            action_active: color(p.action_active),
            control: color(p.control),
            control_hover: color(p.control_hover),
            success: color(p.ok),
            warning: color(p.warn),
            danger: color(p.urgent),
            on_danger: color(p.on_urgent),
            components: ComponentPalette::new(resolved.components),
            shape: resolved.shape,
            motif: resolved.motif,
            typography: resolved.typography,
            skin_id: resolved.id,
            scale,
        }
    }

    pub fn font(&self, size: f32) -> Points {
        nsh_core::geometry::px(size * self.scale)
    }

    pub fn weight(&self, weight: FontWeightToken) -> FontWeight {
        match weight {
            FontWeightToken::Thin => FontWeight::THIN,
            FontWeightToken::Light => FontWeight::LIGHT,
            FontWeightToken::Normal => FontWeight::NORMAL,
            FontWeightToken::Medium => FontWeight::MEDIUM,
            FontWeightToken::Semibold => FontWeight::SEMIBOLD,
            FontWeightToken::Bold => FontWeight::BOLD,
        }
    }

    pub fn is_nothing(&self) -> bool {
        self.skin_id == gfs_skin::NOTHING_SKIN_ID
    }

    pub fn status(&self, kind: gfs_model::StatusKind) -> Hsla {
        use gfs_model::StatusKind::*;
        match self.motif.status_symbol {
            StatusSymbolStyle::Monochrome => match kind {
                Behind | Problem => self.ink,
                Ahead | Checking => self.muted,
                Latest | Synced => self.muted,
                Unknown => self.faint,
            },
            StatusSymbolStyle::Semantic => match kind {
                Behind => self.warning,
                Ahead => self.muted,
                Latest | Synced => self.success,
                Problem => self.danger,
                Checking => self.accent_ink,
                Unknown => self.faint,
            },
        }
    }

    pub fn empty_is_dot_disc(&self) -> bool {
        self.motif.empty_state == EmptyStateStyle::DotDisc
    }

    pub fn metrics_are_widgets(&self) -> bool {
        self.motif.metric_layout == MetricLayout::WidgetTiles
    }

    pub fn header_is_labeled(&self) -> bool {
        self.motif.page_header == PageHeaderStyle::Labeled
    }

    pub fn detail_has_eyebrow(&self) -> bool {
        self.typography.detail_eyebrow
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_and_nothing_palettes_use_shared_tokens() {
        let default = Palette::new(true, 1., &SkinPref::default());
        assert!(!default.shape.flat);
        assert_eq!(default.shape.panel_radius, 14.);
        assert_eq!(default.skin_id, "default");
        assert!(!default.metrics_are_widgets());

        let nothing = Palette::new(true, 1., &SkinPref::nothing());
        assert!(nothing.shape.flat);
        assert_eq!(nothing.shape.panel_radius, 26.);
        assert_eq!(nothing.shape.control_radius, 999.);
        assert_eq!(nothing.skin_id, "nothing");
        assert!(nothing.metrics_are_widgets());
        assert!(nothing.empty_is_dot_disc());
        assert_eq!(nothing.danger, nothing.red);
    }

    #[test]
    fn unknown_skin_resolves_to_default_palette() {
        let unknown = Palette::new(false, 1., &SkinPref::new("future-skin"));
        assert_eq!(unknown.skin_id, "default");
        assert!(!unknown.shape.flat);
    }
}
