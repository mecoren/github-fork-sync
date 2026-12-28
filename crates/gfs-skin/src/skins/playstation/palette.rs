//! PlayStation 皮肤色板：深海蓝底、顶部冷光束、玻璃面、白字与四色几何符号。
//!
//! 规范给出的是深海待机氛围；暗色严格采用 `#030817 / #0A3A8C / #0F1C36@72% / #0070D1`，
//! 亮色按「浅海白昼」同构映射：冷调海雾底、白色玻璃面、深海军蓝字与墨色焦点框，
//! 四键符号与 PS Blue 保持同一识别色。

use crate::color::Rgba;
use crate::tokens::{ComponentColors, PlaystationTokens, ResolvedPalette};

const fn c(hex: u32) -> Rgba {
    Rgba::rgb(hex)
}

const fn ca(hex: u32, a: u8) -> Rgba {
    Rgba::rgb_with_alpha(hex, a)
}

pub const LIGHT: ResolvedPalette = ResolvedPalette {
    canvas: c(0xe9f0f9),
    surface1: ca(0xffffff, 230),
    surface2: c(0xdce7f5),
    hairline: ca(0x07162e, 26),
    hairline_strong: ca(0x07162e, 62),
    ink: c(0x07162e),
    ink2: c(0x566884),
    ink3: c(0x8796ac),
    hover: ca(0x07162e, 12),
    press: ca(0x07162e, 22),
    control: ca(0xffffff, 220),
    control_hover: c(0xf4f8fe),
    accent: c(0x0070d1),
    accent_ink: c(0x005fae),
    on_accent: c(0xffffff),
    action: c(0x0070d1),
    on_action: c(0xffffff),
    action_hover: c(0x0a7ee0),
    action_active: c(0x005ba8),
    dot_off: ca(0x07162e, 26),
    paper: c(0x07162e),
    on_paper: c(0xf4f7fb),
    paper_dot_off: ca(0xffffff, 40),
    red: c(0xd92d48),
    ok: c(0x0c8f73),
    warn: c(0x2f6fe0),
    urgent: c(0xd92d48),
    on_urgent: c(0xffffff),
    flyout: c(0xffffff),
    tip: c(0x07162e),
    scrim: ca(0x07162e, 120),
    scroll_thumb: ca(0x07162e, 45),
    scroll_thumb_hover: ca(0x07162e, 80),
};

pub const DARK: ResolvedPalette = ResolvedPalette {
    canvas: c(0x030817),
    // Glass `#0F1C36` @ 72%：让顶部冷光束透过玻璃面。
    surface1: ca(0x0f1c36, 184),
    surface2: c(0x152848),
    hairline: ca(0xffffff, 26),
    hairline_strong: ca(0xffffff, 51),
    ink: c(0xf4f7fb),
    ink2: c(0x8e9bb4),
    ink3: c(0x5f6e88),
    hover: ca(0xffffff, 14),
    press: ca(0xffffff, 24),
    control: ca(0x0f1c36, 184),
    control_hover: ca(0x1a3054, 210),
    accent: c(0x0070d1),
    accent_ink: c(0x3c9bff),
    on_accent: c(0xf4f7fb),
    action: c(0x0070d1),
    on_action: c(0xf4f7fb),
    action_hover: c(0x0a7ee0),
    action_active: c(0x005ba8),
    dot_off: ca(0xffffff, 26),
    paper: c(0x030817),
    on_paper: c(0xf4f7fb),
    paper_dot_off: ca(0xffffff, 38),
    red: c(0xff5a6e),
    ok: c(0x3fd1a8),
    warn: c(0x7fa8ff),
    urgent: c(0xff5a6e),
    on_urgent: c(0xf4f7fb),
    flyout: c(0x0b1930),
    tip: c(0x0f1c36),
    scrim: ca(0x01040c, 190),
    scroll_thumb: ca(0xffffff, 32),
    scroll_thumb_hover: ca(0xffffff, 70),
};

pub const COMPONENTS_LIGHT: ComponentColors = ComponentColors {
    // 文字分段：无轨道；选中墨色胶囊反白字，未选石板灰。
    choice_track: ca(0x07162e, 0),
    choice_pill: c(0x07162e),
    choice_pill_text: c(0xf4f7fb),
    choice_text: c(0x566884),
    choice_pill_border: ca(0x07162e, 0),
    input_bg: c(0xffffff),
    input_border: ca(0x07162e, 34),
    input_focus_border: c(0x07162e),
    nav_selected_bg: c(0x07162e),
    nav_selected_fg: c(0xf4f7fb),
    nav_selected_border: ca(0x07162e, 0),
    toast_bg: c(0x07162e),
    toast_fg: c(0xf4f7fb),
    toast_border: ca(0xffffff, 26),
    menu_bg: c(0xffffff),
    menu_hover: c(0xeef4fc),
    shadow: false,
};

pub const COMPONENTS_DARK: ComponentColors = ComponentColors {
    choice_track: ca(0xffffff, 0),
    choice_pill: c(0xf4f7fb),
    choice_pill_text: c(0x030817),
    choice_text: c(0x8e9bb4),
    choice_pill_border: ca(0xffffff, 0),
    input_bg: ca(0x0f1c36, 214),
    input_border: ca(0xffffff, 30),
    input_focus_border: c(0xf4f7fb),
    nav_selected_bg: c(0xf4f7fb),
    nav_selected_fg: c(0x030817),
    nav_selected_border: ca(0xffffff, 0),
    toast_bg: c(0x0f1c36),
    toast_fg: c(0xf4f7fb),
    toast_border: ca(0xffffff, 34),
    menu_bg: c(0x0b1930),
    menu_hover: ca(0xffffff, 18),
    shadow: false,
};

pub const PLAYSTATION_LIGHT: PlaystationTokens = PlaystationTokens {
    abyss: c(0xe9f0f9),
    beam: c(0x6fa8f0),
    glass: ca(0xffffff, 230),
    glass_rim: ca(0x07162e, 30),
    glass_strong: c(0xffffff),
    white: c(0x07162e),
    mist: c(0x566884),
    ps_blue: c(0x0070d1),
    glow: c(0x0068c8),
    symbol_triangle: c(0x0f9e7e),
    symbol_circle: c(0xe1445b),
    symbol_cross: c(0x2f6fe0),
    symbol_square: c(0xc85ba8),
    focus_ring: c(0x07162e),
    focus_gap: c(0xe9f0f9),
    row_selected: ca(0x0070d1, 26),
    needle_dim: ca(0x0070d1, 140),
    bar_track: ca(0x07162e, 26),
    tile: ca(0x07162e, 14),
    tile_rim: ca(0x07162e, 28),
    float_shadow: ca(0x07162e, 60),
};

pub const PLAYSTATION_DARK: PlaystationTokens = PlaystationTokens {
    abyss: c(0x030817),
    beam: c(0x0a3a8c),
    glass: ca(0x0f1c36, 184),
    glass_rim: ca(0xffffff, 28),
    glass_strong: c(0x0d1a32),
    white: c(0xf4f7fb),
    mist: c(0x8e9bb4),
    ps_blue: c(0x0070d1),
    glow: c(0x3c9bff),
    symbol_triangle: c(0x3fd1a8),
    symbol_circle: c(0xff5a6e),
    symbol_cross: c(0x7fa8ff),
    symbol_square: c(0xf08bd0),
    focus_ring: c(0xf4f7fb),
    focus_gap: c(0x030817),
    row_selected: ca(0x3c9bff, 26),
    needle_dim: ca(0x0070d1, 140),
    bar_track: ca(0xffffff, 26),
    tile: ca(0xffffff, 20),
    tile_rim: ca(0xffffff, 32),
    float_shadow: ca(0x01040c, 120),
};
