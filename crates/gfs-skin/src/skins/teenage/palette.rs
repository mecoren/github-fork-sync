//! Teenage Engineering 皮肤色板：白铝壳 + 极浅灰机身 + 发丝线 + 黑色小屏与四色编码器。
//!
//! 亮色数值对齐设计规范色彩表；暗色为同结构反相的深色机壳，四色编码器在暗底上抬亮以保证可读。

use crate::color::Rgba;
use crate::tokens::{ComponentColors, ResolvedPalette, TeenageTokens};

const fn c(hex: u32) -> Rgba {
    Rgba::rgb(hex)
}

const fn ca(hex: u32, a: u8) -> Rgba {
    Rgba::rgb_with_alpha(hex, a)
}

pub const LIGHT: ResolvedPalette = ResolvedPalette {
    canvas: c(0xffffff),
    surface1: c(0xffffff),
    surface2: c(0xf5f5f5),
    hairline: c(0xe5e5e5),
    hairline_strong: c(0xcccccc),
    ink: c(0x0f0e12),
    ink2: c(0x767676),
    ink3: c(0xb2b2b2),
    hover: c(0xf5f5f5),
    press: c(0xe5e5e5),
    control: c(0xf5f5f5),
    control_hover: c(0xededed),
    accent: c(0x0f0e12),
    accent_ink: c(0x0f0e12),
    on_accent: c(0xffffff),
    action: c(0xf05a24),
    on_action: c(0xffffff),
    action_hover: c(0xff6c38),
    action_active: c(0xd9480f),
    dot_off: c(0xcccccc),
    paper: c(0x0f0e12),
    on_paper: c(0xf5f5f2),
    paper_dot_off: c(0x2a2930),
    red: c(0xb81d13),
    ok: c(0x006837),
    warn: c(0xf05a24),
    urgent: c(0xb81d13),
    on_urgent: c(0xffffff),
    flyout: c(0xffffff),
    tip: c(0x0f0e12),
    scrim: ca(0x0f0e12, 102),
    scroll_thumb: ca(0xb2b2b2, 120),
    scroll_thumb_hover: ca(0x767676, 170),
};

pub const DARK: ResolvedPalette = ResolvedPalette {
    canvas: c(0x0f0e12),
    surface1: c(0x17161b),
    surface2: c(0x1e1c22),
    hairline: c(0x2c2a31),
    hairline_strong: c(0x4a4750),
    ink: c(0xf5f5f2),
    ink2: c(0xa7a4ad),
    ink3: c(0x706d76),
    hover: c(0x1e1c22),
    press: c(0x28262d),
    control: c(0x1e1c22),
    control_hover: c(0x26242b),
    accent: c(0xf5f5f2),
    accent_ink: c(0xf5f5f2),
    on_accent: c(0x0f0e12),
    action: c(0xf05a24),
    on_action: c(0xffffff),
    action_hover: c(0xff6c38),
    action_active: c(0xd9480f),
    dot_off: c(0x4a4750),
    paper: c(0x08070a),
    on_paper: c(0xf5f5f2),
    paper_dot_off: c(0x26242b),
    red: c(0xe85a50),
    ok: c(0x45b782),
    warn: c(0xff6b33),
    urgent: c(0xe85a50),
    on_urgent: c(0xffffff),
    flyout: c(0x1d1b21),
    tip: c(0xf5f5f2),
    scrim: ca(0x000000, 150),
    scroll_thumb: ca(0xa7a4ad, 90),
    scroll_thumb_hover: ca(0xf5f5f2, 140),
};

pub const COMPONENTS_LIGHT: ComponentColors = ComponentColors {
    choice_track: c(0xf5f5f5),
    choice_pill: c(0xffffff),
    choice_pill_text: c(0x0f0e12),
    choice_text: c(0x767676),
    choice_pill_border: c(0xe5e5e5),
    input_bg: c(0xf5f5f5),
    input_border: c(0xe5e5e5),
    input_focus_border: c(0x0f0e12),
    nav_selected_bg: c(0xffffff),
    nav_selected_fg: c(0x0f0e12),
    nav_selected_border: c(0xe5e5e5),
    toast_bg: c(0xffffff),
    toast_fg: c(0x0f0e12),
    toast_border: c(0xe5e5e5),
    menu_bg: c(0xffffff),
    menu_hover: c(0xf5f5f5),
    shadow: false,
};

pub const COMPONENTS_DARK: ComponentColors = ComponentColors {
    choice_track: c(0x1e1c22),
    choice_pill: c(0x26242b),
    choice_pill_text: c(0xf5f5f2),
    choice_text: c(0xa7a4ad),
    choice_pill_border: c(0x3a3840),
    input_bg: c(0x1e1c22),
    input_border: c(0x34323a),
    input_focus_border: c(0xf5f5f2),
    nav_selected_bg: c(0x26242b),
    nav_selected_fg: c(0xf5f5f2),
    nav_selected_border: c(0x3a3840),
    toast_bg: c(0x1d1b21),
    toast_fg: c(0xf5f5f2),
    toast_border: c(0x34323a),
    menu_bg: c(0x1d1b21),
    menu_hover: c(0x26242b),
    shadow: false,
};

pub const TEENAGE_LIGHT: TeenageTokens = TeenageTokens {
    body: c(0xf5f5f5),
    rule: c(0xe5e5e5),
    key: c(0xf5f5f5),
    key_edge: c(0xcccccc),
    key_white: c(0xffffff),
    screen: c(0x0f0e12),
    screen_ink: c(0xf5f5f2),
    screen_dim: c(0x767676),
    screen_off: ca(0xffffff, 18),
    orange: c(0xf05a24),
    orange_ink: c(0xc8431a),
    blue: c(0x0071bb),
    green: c(0x006837),
    yellow: c(0xfab413),
    red: c(0xb81d13),
};

pub const TEENAGE_DARK: TeenageTokens = TeenageTokens {
    body: c(0x1e1c22),
    rule: c(0x2c2a31),
    key: c(0x211f26),
    key_edge: c(0x111014),
    key_white: c(0x2a282f),
    screen: c(0x08070a),
    screen_ink: c(0xf5f5f2),
    screen_dim: c(0x8a8890),
    screen_off: ca(0xffffff, 22),
    orange: c(0xff6b33),
    orange_ink: c(0xff8a5e),
    blue: c(0x4ba8e8),
    green: c(0x45b782),
    yellow: c(0xfab413),
    red: c(0xe85a50),
};
