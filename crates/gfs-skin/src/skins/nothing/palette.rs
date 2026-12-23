//! Nothing 皮肤色板：纯黑/纸白、冷灰阶、单红与反白块。

use crate::color::Rgba;
use crate::tokens::{ComponentColors, ResolvedPalette};

const fn c(hex: u32) -> Rgba {
    Rgba::rgb(hex)
}

const fn ca(hex: u32, a: u8) -> Rgba {
    Rgba::rgb_with_alpha(hex, a)
}

pub const DARK: ResolvedPalette = ResolvedPalette {
    canvas: c(0x000000),
    surface1: c(0x181818),
    surface2: c(0x232323),
    hairline: c(0x2c2c2c),
    hairline_strong: c(0x2c2c2c),
    ink: c(0xffffff),
    ink2: c(0xb1b3b3),
    ink3: c(0x6f7070),
    hover: c(0x202020),
    press: c(0x2f2f2f),
    control: c(0x232323),
    control_hover: c(0x2f2f2f),
    accent: c(0xffffff),
    accent_ink: c(0xffffff),
    on_accent: c(0x000000),
    action: c(0xf4f4f4),
    on_action: c(0x000000),
    action_hover: ca(0xf4f4f4, 219),
    action_active: ca(0xf4f4f4, 184),
    dot_off: c(0x2a2a2a),
    paper: c(0xf4f4f4),
    on_paper: c(0x000000),
    paper_dot_off: c(0xd8d9d9),
    red: c(0xe5162f),
    ok: c(0xb1b3b3),
    warn: c(0xffffff),
    urgent: c(0xe5162f),
    on_urgent: c(0x000000),
    flyout: c(0x232323),
    tip: c(0xf4f4f4),
    scrim: ca(0x000000, 196),
    scroll_thumb: c(0x3c3c3c),
    scroll_thumb_hover: c(0x6f7070),
};

pub const LIGHT: ResolvedPalette = ResolvedPalette {
    canvas: c(0xf4f4f4),
    surface1: c(0xffffff),
    surface2: c(0xededed),
    hairline: c(0xd8d9d9),
    hairline_strong: c(0xd8d9d9),
    ink: c(0x0a0a0a),
    ink2: c(0x595a5a),
    ink3: c(0x6f7070),
    hover: c(0xededed),
    press: c(0xdedede),
    control: c(0xededed),
    control_hover: c(0xdedede),
    accent: c(0x0a0a0a),
    accent_ink: c(0x0a0a0a),
    on_accent: c(0xf4f4f4),
    action: c(0x181818),
    on_action: c(0xf4f4f4),
    action_hover: ca(0x181818, 219),
    action_active: ca(0x181818, 184),
    dot_off: c(0xd8d9d9),
    paper: c(0x181818),
    on_paper: c(0xf4f4f4),
    paper_dot_off: c(0x2a2a2a),
    red: c(0xc8102e),
    ok: c(0x595a5a),
    warn: c(0x0a0a0a),
    urgent: c(0xc8102e),
    on_urgent: c(0xf4f4f4),
    flyout: c(0xededed),
    tip: c(0x181818),
    scrim: ca(0x000000, 110),
    scroll_thumb: c(0xb1b3b3),
    scroll_thumb_hover: c(0x6f7070),
};

pub const COMPONENTS_DARK: ComponentColors = ComponentColors {
    choice_track: DARK.surface2,
    choice_pill: DARK.paper,
    choice_pill_text: DARK.on_paper,
    choice_text: DARK.ink2,
    choice_pill_border: DARK.paper,
    input_bg: DARK.surface2,
    input_border: DARK.hairline,
    input_focus_border: DARK.accent_ink,
    nav_selected_bg: DARK.paper,
    nav_selected_fg: DARK.on_paper,
    nav_selected_border: DARK.paper,
    toast_bg: DARK.paper,
    toast_fg: DARK.on_paper,
    toast_border: DARK.paper,
    menu_bg: DARK.surface2,
    menu_hover: DARK.surface1,
    shadow: false,
};

pub const COMPONENTS_LIGHT: ComponentColors = ComponentColors {
    choice_track: LIGHT.surface2,
    choice_pill: LIGHT.paper,
    choice_pill_text: LIGHT.on_paper,
    choice_text: LIGHT.ink2,
    choice_pill_border: LIGHT.paper,
    input_bg: LIGHT.surface2,
    input_border: LIGHT.hairline,
    input_focus_border: LIGHT.accent_ink,
    nav_selected_bg: LIGHT.paper,
    nav_selected_fg: LIGHT.on_paper,
    nav_selected_border: LIGHT.paper,
    toast_bg: LIGHT.paper,
    toast_fg: LIGHT.on_paper,
    toast_border: LIGHT.paper,
    menu_bg: LIGHT.surface2,
    menu_hover: LIGHT.surface1,
    shadow: false,
};
