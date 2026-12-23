//! 默认皮肤色板：与 `apps/desktop-gpui/resources/theme.json` 数值对齐。

use crate::color::Rgba;
use crate::tokens::{ComponentColors, ResolvedPalette};

const fn c(hex: u32) -> Rgba {
    Rgba::rgb(hex)
}

const fn ca(hex: u32, a: u8) -> Rgba {
    Rgba::rgb_with_alpha(hex, a)
}

pub const LIGHT: ResolvedPalette = ResolvedPalette {
    canvas: c(0xf6f6f7),
    surface1: c(0xffffff),
    surface2: c(0xefeff2),
    hairline: ca(0x000000, 0x12),
    hairline_strong: ca(0x000000, 0x1f),
    ink: c(0x1b1b1f),
    ink2: c(0x5d5d67),
    ink3: c(0x8b8b94),
    hover: ca(0x000000, 10),
    press: c(0xe5e5ea),
    control: ca(0x000000, 9),
    control_hover: ca(0x000000, 15),
    accent: c(0x2b62ef),
    accent_ink: c(0x2b62ef),
    on_accent: c(0xfafaff),
    action: c(0x2b62ef),
    on_action: c(0xfafaff),
    action_hover: c(0x4072f1),
    action_active: ca(0x2b62ef, 224),
    dot_off: ca(0x8b8b94, 89),
    paper: c(0x1b1b1f),
    on_paper: c(0xf6f6f7),
    paper_dot_off: c(0xf6f6f7),
    red: c(0xd9603a),
    ok: c(0x2f9b6b),
    warn: c(0xb5851b),
    urgent: c(0xd9603a),
    on_urgent: c(0xffffff),
    flyout: ca(0xffffff, 250),
    tip: ca(0xffffff, 250),
    scrim: ca(0x0f0f14, 82),
    scroll_thumb: ca(0x000000, 31),
    scroll_thumb_hover: ca(0x000000, 51),
};

pub const DARK: ResolvedPalette = ResolvedPalette {
    canvas: c(0x0e0e10),
    surface1: c(0x161618),
    surface2: c(0x1d1d20),
    hairline: ca(0xffffff, 0x12),
    hairline_strong: ca(0xffffff, 0x20),
    ink: c(0xededef),
    ink2: c(0xa0a0a8),
    ink3: c(0x75757d),
    hover: ca(0xffffff, 11),
    press: c(0x252529),
    control: ca(0xffffff, 13),
    control_hover: ca(0xffffff, 20),
    accent: c(0x497ef7),
    accent_ink: c(0x497ef7),
    on_accent: c(0xf5f5fa),
    action: c(0x497ef7),
    on_action: c(0xf5f5fa),
    action_hover: c(0x628ff8),
    action_active: ca(0x497ef7, 224),
    dot_off: ca(0x75757d, 89),
    paper: c(0xededef),
    on_paper: c(0x0e0e10),
    paper_dot_off: c(0x0e0e10),
    red: c(0xf2784b),
    ok: c(0x4cb782),
    warn: c(0xf0bf4c),
    urgent: c(0xf2784b),
    on_urgent: c(0xffffff),
    flyout: ca(0x161619, 250),
    tip: ca(0x1b1b1e, 250),
    scrim: ca(0x000000, 140),
    scroll_thumb: ca(0xffffff, 26),
    scroll_thumb_hover: ca(0xffffff, 46),
};

pub const COMPONENTS_LIGHT: ComponentColors = ComponentColors {
    choice_track: LIGHT.surface1,
    choice_pill: LIGHT.surface2,
    choice_pill_text: LIGHT.ink,
    choice_text: LIGHT.ink3,
    choice_pill_border: LIGHT.hairline,
    input_bg: LIGHT.surface1,
    input_border: LIGHT.hairline_strong,
    input_focus_border: LIGHT.accent_ink,
    nav_selected_bg: LIGHT.surface2,
    nav_selected_fg: LIGHT.ink,
    nav_selected_border: LIGHT.hairline,
    toast_bg: LIGHT.surface1,
    toast_fg: LIGHT.ink,
    toast_border: LIGHT.hairline_strong,
    menu_bg: LIGHT.surface1,
    menu_hover: LIGHT.surface2,
    shadow: true,
};

pub const COMPONENTS_DARK: ComponentColors = ComponentColors {
    choice_track: DARK.surface1,
    choice_pill: DARK.surface2,
    choice_pill_text: DARK.ink,
    choice_text: DARK.ink3,
    choice_pill_border: DARK.hairline,
    input_bg: DARK.surface1,
    input_border: DARK.hairline_strong,
    input_focus_border: DARK.accent_ink,
    nav_selected_bg: DARK.surface2,
    nav_selected_fg: DARK.ink,
    nav_selected_border: DARK.hairline,
    toast_bg: DARK.surface1,
    toast_fg: DARK.ink,
    toast_border: DARK.hairline_strong,
    menu_bg: DARK.surface1,
    menu_hover: DARK.surface2,
    shadow: true,
};
