//! Tailscale 皮肤色板：暖白纸 `#F9F7F6`、白卡 `#FFFFFF`、暖灰文字与蓝 / 绿两处语义色。
//!
//! 规范只定义亮色；暗色按「暖夜纸」同构映射——底 `#1B1A19`、卡 `#242322`，所有灰阶保持偏红暖调，
//! 绝不滑向冷蓝灰；蓝 `#7C99E0`、绿 `#38BC8A` 在暗底提亮，近黑锚点降到 `#0F0E0E` 保持一屏一处锚点。

use crate::color::Rgba;
use crate::tokens::{ComponentColors, ResolvedPalette, TailscaleTokens};

const fn c(hex: u32) -> Rgba {
    Rgba::rgb(hex)
}

const fn ca(hex: u32, a: u8) -> Rgba {
    Rgba::rgb_with_alpha(hex, a)
}

pub const LIGHT: ResolvedPalette = ResolvedPalette {
    canvas: c(0xf9f7f6),
    surface1: c(0xffffff),
    surface2: c(0xf2efee),
    hairline: c(0xeeebea),
    hairline_strong: c(0xdad6d5),
    ink: c(0x2e2d2d),
    ink2: c(0x706e6d),
    ink3: c(0xafacab),
    hover: c(0xf3f0ef),
    press: c(0xebe8e7),
    control: c(0xffffff),
    control_hover: c(0xf1eeed),
    accent: c(0x4b70cc),
    accent_ink: c(0x3d5fb8),
    on_accent: c(0xffffff),
    action: c(0x4b70cc),
    on_action: c(0xffffff),
    action_hover: c(0x4265bf),
    action_active: c(0x3857ac),
    dot_off: c(0xdad6d5),
    paper: c(0x1f1e1e),
    on_paper: c(0xffffff),
    paper_dot_off: c(0x4c4a49),
    red: c(0xc4453a),
    ok: c(0x1ea672),
    warn: c(0xb7791f),
    urgent: c(0xc4453a),
    on_urgent: c(0xffffff),
    flyout: c(0xffffff),
    tip: c(0x1f1e1e),
    scrim: ca(0x1f1e1e, 84),
    scroll_thumb: ca(0x1f1e1e, 40),
    scroll_thumb_hover: ca(0x1f1e1e, 80),
};

pub const DARK: ResolvedPalette = ResolvedPalette {
    canvas: c(0x1b1a19),
    surface1: c(0x242322),
    surface2: c(0x2c2a29),
    hairline: c(0x302e2d),
    hairline_strong: c(0x474442),
    ink: c(0xe5e1dd),
    ink2: c(0xa8a4a1),
    ink3: c(0x6f6b69),
    hover: c(0x2a2827),
    press: c(0x33302f),
    control: c(0x242322),
    control_hover: c(0x2c2a29),
    accent: c(0x7c99e0),
    accent_ink: c(0x9db4ea),
    on_accent: c(0xffffff),
    action: c(0x5b7ed6),
    on_action: c(0xffffff),
    action_hover: c(0x6a8cdf),
    action_active: c(0x4e70c8),
    dot_off: c(0x3a3837),
    paper: c(0x0f0e0e),
    on_paper: c(0xf5f2f0),
    paper_dot_off: c(0x575351),
    red: c(0xe06b60),
    ok: c(0x38bc8a),
    warn: c(0xd9a043),
    urgent: c(0xe06b60),
    on_urgent: c(0xffffff),
    flyout: c(0x242322),
    tip: c(0xf5f2f0),
    scrim: ca(0x0b0a0a, 150),
    scroll_thumb: ca(0xffffff, 40),
    scroll_thumb_hover: ca(0xffffff, 80),
};

pub const COMPONENTS_LIGHT: ComponentColors = ComponentColors {
    // 分段在 GPUI 是下划线 Tab；其他端按注册表通用渲染时退回中性纸面胶囊。
    choice_track: c(0xf2efee),
    choice_pill: c(0xffffff),
    choice_pill_text: c(0x1f1e1e),
    choice_text: c(0x706e6d),
    choice_pill_border: c(0xdad6d5),
    input_bg: c(0xffffff),
    input_border: c(0xdad6d5),
    input_focus_border: c(0x4b70cc),
    nav_selected_bg: c(0xf0f5ff),
    nav_selected_fg: c(0x1f1e1e),
    nav_selected_border: ca(0x4b70cc, 0),
    toast_bg: c(0x1f1e1e),
    toast_fg: c(0xffffff),
    toast_border: ca(0x1f1e1e, 0),
    menu_bg: c(0xffffff),
    menu_hover: c(0xf0f5ff),
    shadow: true,
};

pub const COMPONENTS_DARK: ComponentColors = ComponentColors {
    choice_track: c(0x2c2a29),
    choice_pill: c(0x242322),
    choice_pill_text: c(0xf5f2f0),
    choice_text: c(0xa8a4a1),
    choice_pill_border: c(0x474442),
    input_bg: c(0x242322),
    input_border: c(0x474442),
    input_focus_border: c(0x7c99e0),
    nav_selected_bg: c(0x222b3f),
    nav_selected_fg: c(0xf5f2f0),
    nav_selected_border: ca(0x7c99e0, 0),
    toast_bg: c(0xf5f2f0),
    toast_fg: c(0x1b1a19),
    toast_border: ca(0xf5f2f0, 0),
    menu_bg: c(0x242322),
    menu_hover: c(0x2a2827),
    shadow: true,
};

pub const TAILSCALE_LIGHT: TailscaleTokens = TailscaleTokens {
    ink0: c(0x1f1e1e),
    edge: c(0xdad6d5),
    blue_wash: c(0xf0f5ff),
    blue_ink: c(0x3d5fb8),
    green: c(0x1ea672),
    anchor: c(0x1f1e1e),
    on_anchor: c(0xffffff),
    grid_dot: ca(0xdad6d5, 128),
    bar_track: ca(0x706e6d, 89),
    card_shadow: ca(0x1f1e1e, 13),
    float_shadow: ca(0x1f1e1e, 26),
};

pub const TAILSCALE_DARK: TailscaleTokens = TailscaleTokens {
    ink0: c(0xf7f4f2),
    edge: c(0x474442),
    blue_wash: c(0x222b3f),
    blue_ink: c(0x9db4ea),
    green: c(0x38bc8a),
    anchor: c(0x0f0e0e),
    on_anchor: c(0xf5f2f0),
    grid_dot: ca(0x474442, 140),
    bar_track: ca(0xa8a4a1, 89),
    card_shadow: ca(0x000000, 64),
    float_shadow: ca(0x000000, 110),
};
