//! Nomos 皮肤色板：镀银表盘 `#F2F1EC`、磨砂镀层 `#FAF9F6`、印刷黑、石墨灰、
//! 回火蓝钢 `#2A4B9B` 与日历红 `#D23A2A`。
//!
//! 规范只定义亮色；暗色为同结构反相的「黑盘」色板，蓝钢与日历红略微抬亮以保证可读。

use crate::color::Rgba;
use crate::tokens::{ComponentColors, NomosTokens, ResolvedPalette};

const fn c(hex: u32) -> Rgba {
    Rgba::rgb(hex)
}

const fn ca(hex: u32, a: u8) -> Rgba {
    Rgba::rgb_with_alpha(hex, a)
}

pub const LIGHT: ResolvedPalette = ResolvedPalette {
    canvas: c(0xf2f1ec),
    surface1: c(0xfaf9f6),
    surface2: c(0xe9e7e0),
    hairline: ca(0x151515, 46),
    hairline_strong: ca(0x151515, 82),
    ink: c(0x151515),
    ink2: c(0x6b6a66),
    ink3: c(0x8a8882),
    hover: ca(0x151515, 12),
    press: ca(0x151515, 20),
    control: c(0xfaf9f6),
    control_hover: c(0xecebe4),
    accent: c(0x2a4b9b),
    accent_ink: c(0x2a4b9b),
    on_accent: c(0xf2f1ec),
    action: c(0x2a4b9b),
    on_action: c(0xf2f1ec),
    action_hover: c(0x1f3a7e),
    action_active: c(0x182f68),
    dot_off: c(0xc9c7bf),
    paper: c(0x151515),
    on_paper: c(0xf2f1ec),
    paper_dot_off: c(0x4a4946),
    red: c(0xd23a2a),
    // 表盘语言没有绿色成功色：正向状态回到印刷黑 / 石墨灰。
    ok: c(0x151515),
    warn: c(0x6b6a66),
    urgent: c(0xd23a2a),
    on_urgent: c(0xf2f1ec),
    flyout: c(0xfaf9f6),
    tip: c(0x151515),
    scrim: ca(0x151515, 96),
    scroll_thumb: ca(0x151515, 60),
    scroll_thumb_hover: ca(0x151515, 110),
};

pub const DARK: ResolvedPalette = ResolvedPalette {
    canvas: c(0x161615),
    surface1: c(0x1d1d1b),
    surface2: c(0x232320),
    hairline: ca(0xf1efe8, 46),
    hairline_strong: ca(0xf1efe8, 92),
    ink: c(0xf1efe8),
    ink2: c(0xa5a39c),
    ink3: c(0x7e7c76),
    hover: ca(0xf1efe8, 12),
    press: ca(0xf1efe8, 20),
    control: c(0x1d1d1b),
    control_hover: c(0x272723),
    accent: c(0x8fa8e0),
    accent_ink: c(0x9db4e8),
    on_accent: c(0x161615),
    action: c(0x8fa8e0),
    on_action: c(0x161615),
    action_hover: c(0xa3b8e8),
    action_active: c(0xb7c8ee),
    dot_off: c(0x3a3936),
    paper: c(0xf1efe8),
    on_paper: c(0x161615),
    paper_dot_off: c(0x55534e),
    red: c(0xe05b4d),
    ok: c(0xf1efe8),
    warn: c(0xa5a39c),
    urgent: c(0xe05b4d),
    on_urgent: c(0x161615),
    flyout: c(0x1d1d1b),
    tip: c(0xf1efe8),
    scrim: ca(0x000000, 150),
    scroll_thumb: ca(0xf1efe8, 60),
    scroll_thumb_hover: ca(0xf1efe8, 120),
};

pub const COMPONENTS_LIGHT: ComponentColors = ComponentColors {
    choice_track: ca(0x151515, 16),
    choice_pill: c(0xfaf9f6),
    choice_pill_text: c(0x151515),
    choice_text: c(0x6b6a66),
    choice_pill_border: ca(0x151515, 46),
    input_bg: c(0xfaf9f6),
    input_border: ca(0x151515, 46),
    input_focus_border: c(0x2a4b9b),
    nav_selected_bg: ca(0x151515, 0),
    nav_selected_fg: c(0x151515),
    nav_selected_border: c(0x2a4b9b),
    toast_bg: c(0xfaf9f6),
    toast_fg: c(0x151515),
    toast_border: ca(0x151515, 46),
    menu_bg: c(0xfaf9f6),
    menu_hover: ca(0x151515, 12),
    shadow: false,
};

pub const COMPONENTS_DARK: ComponentColors = ComponentColors {
    choice_track: ca(0xf1efe8, 16),
    choice_pill: c(0x1d1d1b),
    choice_pill_text: c(0xf1efe8),
    choice_text: c(0xa5a39c),
    choice_pill_border: ca(0xf1efe8, 46),
    input_bg: c(0x1d1d1b),
    input_border: ca(0xf1efe8, 46),
    input_focus_border: c(0x8fa8e0),
    nav_selected_bg: ca(0xf1efe8, 0),
    nav_selected_fg: c(0xf1efe8),
    nav_selected_border: c(0x8fa8e0),
    toast_bg: c(0x1d1d1b),
    toast_fg: c(0xf1efe8),
    toast_border: ca(0xf1efe8, 46),
    menu_bg: c(0x1d1d1b),
    menu_hover: ca(0xf1efe8, 12),
    shadow: false,
};

pub const NOMOS_LIGHT: NomosTokens = NomosTokens {
    silver: c(0xf2f1ec),
    frosted: c(0xfaf9f6),
    print: c(0x151515),
    graphite: c(0x6b6a66),
    blue: c(0x2a4b9b),
    red: c(0xd23a2a),
    rule: ca(0x151515, 46),
    rule_soft: ca(0x151515, 31),
    stripe: ca(0x151515, 8),
};

pub const NOMOS_DARK: NomosTokens = NomosTokens {
    silver: c(0x161615),
    frosted: c(0x1d1d1b),
    print: c(0xf1efe8),
    graphite: c(0xa5a39c),
    blue: c(0x8fa8e0),
    red: c(0xe05b4d),
    rule: ca(0xf1efe8, 46),
    rule_soft: ca(0xf1efe8, 31),
    stripe: ca(0xf1efe8, 10),
};
