//! Framework 皮肤色板：冷白工程纸 + 细墨线 + 每屏唯一的工业橙。
//!
//! 亮色数值对齐设计规范色彩表，暗色为「蓝图负片」同结构反相；橙色保持不变。

use crate::color::Rgba;
use crate::tokens::{ComponentColors, FrameworkTokens, ResolvedPalette};

const fn c(hex: u32) -> Rgba {
    Rgba::rgb(hex)
}

const fn ca(hex: u32, a: u8) -> Rgba {
    Rgba::rgb_with_alpha(hex, a)
}

pub const LIGHT: ResolvedPalette = ResolvedPalette {
    canvas: c(0xf4f6f8),
    surface1: c(0xffffff),
    surface2: c(0xe9edf1),
    hairline: c(0xe1e5ea),
    hairline_strong: c(0xb9c0c8),
    ink: c(0x15181c),
    ink2: c(0x565d66),
    ink3: c(0x8a929b),
    hover: c(0xecf0f3),
    press: c(0xdde2e8),
    control: c(0xe9edf1),
    control_hover: c(0xdde2e8),
    // 链接、选中与进度统一用 ink；橙色只由 FrameworkTokens 的「当前项」使用。
    accent: c(0x15181c),
    accent_ink: c(0x15181c),
    on_accent: c(0xffffff),
    action: c(0x15181c),
    on_action: c(0xffffff),
    action_hover: c(0x272c33),
    action_active: c(0x3a4047),
    dot_off: c(0xb9c0c8),
    paper: c(0x15181c),
    on_paper: c(0xffffff),
    paper_dot_off: c(0x3a4047),
    // 规范不引入红色：错误 / 缺货用 ink 文字与斜线空槽表达。
    red: c(0x15181c),
    ok: c(0x2e8b57),
    warn: c(0xc8431a),
    urgent: c(0x15181c),
    on_urgent: c(0xffffff),
    flyout: c(0xffffff),
    tip: c(0x15181c),
    scrim: ca(0x15181c, 102),
    scroll_thumb: ca(0x8a929b, 120),
    scroll_thumb_hover: ca(0x565d66, 170),
};

pub const DARK: ResolvedPalette = ResolvedPalette {
    canvas: c(0x101214),
    surface1: c(0x181b1f),
    surface2: c(0x0c0e10),
    hairline: c(0x2a2f35),
    hairline_strong: c(0x4a515a),
    ink: c(0xeef1f4),
    ink2: c(0xa8b0b9),
    ink3: c(0x737c86),
    hover: c(0x1c2025),
    press: c(0x262b32),
    control: c(0x0c0e10),
    control_hover: c(0x1a1e23),
    accent: c(0xeef1f4),
    accent_ink: c(0xeef1f4),
    on_accent: c(0x101214),
    action: c(0xeef1f4),
    on_action: c(0x101214),
    action_hover: c(0xd7dde4),
    action_active: c(0xbfc7d1),
    dot_off: c(0x4a515a),
    paper: c(0xeef1f4),
    on_paper: c(0x101214),
    paper_dot_off: c(0x4a515a),
    red: c(0xeef1f4),
    ok: c(0x2e8b57),
    warn: c(0xf07a4c),
    urgent: c(0xeef1f4),
    on_urgent: c(0x101214),
    flyout: c(0x181b1f),
    tip: c(0xeef1f4),
    scrim: ca(0x000000, 140),
    scroll_thumb: ca(0xa8b0b9, 90),
    scroll_thumb_hover: ca(0xeef1f4, 140),
};

pub const COMPONENTS_LIGHT: ComponentColors = ComponentColors {
    choice_track: c(0xe9edf1),
    choice_pill: c(0xffffff),
    choice_pill_text: c(0x15181c),
    choice_text: c(0x565d66),
    choice_pill_border: c(0x15181c),
    input_bg: c(0xe9edf1),
    input_border: c(0xb9c0c8),
    input_focus_border: c(0x15181c),
    nav_selected_bg: c(0xffffff),
    nav_selected_fg: c(0x15181c),
    nav_selected_border: c(0x15181c),
    toast_bg: c(0xffffff),
    toast_fg: c(0x15181c),
    toast_border: c(0xe1e5ea),
    menu_bg: c(0xffffff),
    menu_hover: c(0xe9edf1),
    shadow: false,
};

pub const COMPONENTS_DARK: ComponentColors = ComponentColors {
    choice_track: c(0x0c0e10),
    choice_pill: c(0x181b1f),
    choice_pill_text: c(0xeef1f4),
    choice_text: c(0xa8b0b9),
    choice_pill_border: c(0xeef1f4),
    input_bg: c(0x0c0e10),
    input_border: c(0x4a515a),
    input_focus_border: c(0xeef1f4),
    nav_selected_bg: c(0x181b1f),
    nav_selected_fg: c(0xeef1f4),
    nav_selected_border: c(0xeef1f4),
    toast_bg: c(0x181b1f),
    toast_fg: c(0xeef1f4),
    toast_border: c(0x2a2f35),
    menu_bg: c(0x181b1f),
    menu_hover: c(0x1d2126),
    shadow: false,
};

pub const FRAMEWORK_LIGHT: FrameworkTokens = FrameworkTokens {
    steel: c(0xd3d8de),
    orange: c(0xf45a27),
    orange_ink: c(0xc8431a),
    orange_wash: c(0xfdebe3),
    ok: c(0x2e8b57),
    contact: ca(0x15181c, 15),
};

pub const FRAMEWORK_DARK: FrameworkTokens = FrameworkTokens {
    steel: c(0x3a4047),
    orange: c(0xf45a27),
    orange_ink: c(0xf07a4c),
    orange_wash: c(0x3a1c10),
    ok: c(0x2e8b57),
    contact: ca(0x000000, 110),
};
