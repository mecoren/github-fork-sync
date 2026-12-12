//! App palette derived from the miuix semantic tokens. The data grid and a
//! few composed rows still read this palette; miuix components read the
//! theme scope directly.

use nsh_core::prelude::*;
use nsh_miuix::theme::semantic::{
    DIVIDER_LINE, ERROR, MIUIX_BACKGROUND, ON_ERROR, ON_PRIMARY, ON_SURFACE,
    ON_SURFACE_VARIANT_SUMMARY, OUTLINE, PRIMARY, SUCCESS, SURFACE, SURFACE_CONTAINER_HIGH,
    SURFACE_CONTAINER_HIGHEST, SURFACE_VARIANT,
};
use nsh_miuix::theme::{Token, kind, theme};

pub use gfs_state::layout::*;

/// nsh 端的侧边栏使用 miuix `NavigationRail` 的官方展开宽度（262）。
/// `gfs-state` 仍按 GPUI 基准的 `NAV_WIDTH`（184）推算表格宽度，
/// 因此 Store 在同步视口宽度时需要补偿两者之差。
pub const RAIL_WIDTH: f32 = 262.;
/// 桌面窗口宽度低于该值时隐藏侧边栏、改用底部导航。
pub const RAIL_BREAKPOINT: f32 = 1080.;

/// The bundled miuix typeface.
pub const SANS: &str = "MiSans";
pub const DISPLAY: &str = "MiSans";

fn token_color(token: Token<kind::Color>, dark: bool) -> Hsla {
    let color = theme().color(token);
    if dark { color.dark } else { color.light }
}

#[derive(Clone, Copy, Debug)]
#[allow(dead_code)] // the grid and composed rows read a subset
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
        let token = |name| token_color(name, dark);
        Self {
            ink: token(ON_SURFACE),
            muted: token(ON_SURFACE_VARIANT_SUMMARY),
            faint: token(OUTLINE),
            background: token(MIUIX_BACKGROUND),
            layer: token(SURFACE_VARIANT),
            layer_strong: token(SURFACE_CONTAINER_HIGH),
            stroke: token(DIVIDER_LINE),
            stroke_strong: token(OUTLINE),
            hover: token(SURFACE_CONTAINER_HIGH),
            hover_strong: token(SURFACE_CONTAINER_HIGHEST),
            press: token(SURFACE_CONTAINER_HIGHEST),
            control: token(SURFACE_CONTAINER_HIGH),
            control_hover: token(SURFACE_CONTAINER_HIGHEST),
            control_checked: token(PRIMARY),
            control_edge: token(OUTLINE),
            surface: token(SURFACE),
            accent: token(PRIMARY),
            on_accent: token(ON_PRIMARY),
            success: token(SUCCESS),
            warning: Hsla::from(nsh_core::color::rgb(0xf0_a0_20)),
            danger: token(ERROR),
            on_danger: token(ON_ERROR),
            tip: token(SURFACE_CONTAINER_HIGHEST),
            flyout: token(SURFACE_VARIANT),
            scroll_thumb: token(OUTLINE),
            scroll_thumb_hover: token(ON_SURFACE_VARIANT_SUMMARY),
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
