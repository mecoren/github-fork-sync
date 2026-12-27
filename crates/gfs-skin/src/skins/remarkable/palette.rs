//! reMarkable 启发皮肤色板：暖灰纸 `#EEEDE8`、纸页 `#F7F6F2`、墨 `#1C1C1A`、
//! 石墨 `#77756F` 与唯一一支荧光笔 `#EED65C`（荧光黄只进扩展令牌，不进语义色）。
//!
//! 规范只定义亮色；暗色为同结构反相的「夜读暗纸」，荧光黄不变色、由渲染端降低笔刷不透明度。

use crate::color::Rgba;
use crate::tokens::{ComponentColors, RemarkableTokens, ResolvedPalette};

const fn c(hex: u32) -> Rgba {
    Rgba::rgb(hex)
}

const fn ca(hex: u32, a: u8) -> Rgba {
    Rgba::rgb_with_alpha(hex, a)
}

pub const LIGHT: ResolvedPalette = ResolvedPalette {
    canvas: c(0xeeede8),
    surface1: c(0xf7f6f2),
    surface2: c(0xe6e4dd),
    hairline: ca(0x1c1c1a, 26),
    hairline_strong: ca(0x1c1c1a, 71),
    ink: c(0x1c1c1a),
    ink2: c(0x77756f),
    ink3: c(0x8f8c85),
    hover: ca(0x1c1c1a, 12),
    press: ca(0x1c1c1a, 24),
    control: c(0xf7f6f2),
    control_hover: c(0xeceae4),
    // 唯一强调色是荧光黄，而荧光黄不能做文字或按钮色：语义 accent 全部回到墨。
    accent: c(0x1c1c1a),
    accent_ink: c(0x1c1c1a),
    on_accent: c(0xf7f6f2),
    action: c(0x1c1c1a),
    on_action: c(0xf7f6f2),
    action_hover: c(0x34332f),
    action_active: c(0x121210),
    dot_off: c(0xcfccc4),
    paper: c(0x1c1c1a),
    on_paper: c(0xf7f6f2),
    paper_dot_off: c(0x4a4944),
    // 墨水屏无彩色状态：危险、成功、警告一律回到墨与石墨，靠符号区分。
    red: c(0x1c1c1a),
    ok: c(0x1c1c1a),
    warn: c(0x77756f),
    urgent: c(0x1c1c1a),
    on_urgent: c(0xf7f6f2),
    flyout: c(0xf7f6f2),
    tip: c(0x1c1c1a),
    scrim: ca(0x1c1c1a, 64),
    scroll_thumb: ca(0x1c1c1a, 38),
    scroll_thumb_hover: ca(0x1c1c1a, 89),
};

pub const DARK: ResolvedPalette = ResolvedPalette {
    canvas: c(0x22211f),
    surface1: c(0x2b2a27),
    surface2: c(0x353430),
    hairline: ca(0xeceae2, 28),
    hairline_strong: ca(0xeceae2, 77),
    ink: c(0xeceae2),
    ink2: c(0xa3a099),
    ink3: c(0x7d7a74),
    hover: ca(0xeceae2, 12),
    press: ca(0xeceae2, 24),
    control: c(0x2b2a27),
    control_hover: c(0x34332f),
    accent: c(0xeceae2),
    accent_ink: c(0xeceae2),
    on_accent: c(0x22211f),
    action: c(0xeceae2),
    on_action: c(0x22211f),
    action_hover: c(0xd8d6ce),
    action_active: c(0xc4c2ba),
    dot_off: c(0x45443f),
    paper: c(0xeceae2),
    on_paper: c(0x22211f),
    paper_dot_off: c(0x9a978f),
    red: c(0xeceae2),
    ok: c(0xeceae2),
    warn: c(0xa3a099),
    urgent: c(0xeceae2),
    on_urgent: c(0x22211f),
    flyout: c(0x2b2a27),
    tip: c(0xeceae2),
    scrim: ca(0x121210, 140),
    scroll_thumb: ca(0xeceae2, 46),
    scroll_thumb_hover: ca(0xeceae2, 92),
};

pub const COMPONENTS_LIGHT: ComponentColors = ComponentColors {
    choice_track: ca(0x1c1c1a, 0),
    choice_pill: c(0xf7f6f2),
    choice_pill_text: c(0x1c1c1a),
    choice_text: c(0x77756f),
    choice_pill_border: ca(0x1c1c1a, 0),
    input_bg: c(0xf7f6f2),
    input_border: ca(0x1c1c1a, 26),
    input_focus_border: c(0x1c1c1a),
    nav_selected_bg: ca(0x1c1c1a, 0),
    nav_selected_fg: c(0x1c1c1a),
    nav_selected_border: c(0x1c1c1a),
    toast_bg: c(0xf7f6f2),
    toast_fg: c(0x1c1c1a),
    toast_border: ca(0x1c1c1a, 26),
    menu_bg: c(0xf7f6f2),
    menu_hover: ca(0x1c1c1a, 13),
    // 其他端不画通用投影；纸的 0 1 0 接触影由 GPUI paper_shadow 自绘。
    shadow: false,
};

pub const COMPONENTS_DARK: ComponentColors = ComponentColors {
    choice_track: ca(0xeceae2, 0),
    choice_pill: c(0x2b2a27),
    choice_pill_text: c(0xeceae2),
    choice_text: c(0xa3a099),
    choice_pill_border: ca(0xeceae2, 0),
    input_bg: c(0x2b2a27),
    input_border: ca(0xeceae2, 28),
    input_focus_border: c(0xeceae2),
    nav_selected_bg: ca(0xeceae2, 0),
    nav_selected_fg: c(0xeceae2),
    nav_selected_border: c(0xeceae2),
    toast_bg: c(0x2b2a27),
    toast_fg: c(0xeceae2),
    toast_border: ca(0xeceae2, 28),
    menu_bg: c(0x2b2a27),
    menu_hover: ca(0xeceae2, 13),
    shadow: false,
};

pub const REMARKABLE_LIGHT: RemarkableTokens = RemarkableTokens {
    paper: c(0xeeede8),
    sheet: c(0xf7f6f2),
    ink: c(0x1c1c1a),
    graphite: c(0x77756f),
    highlighter: c(0xeed65c),
    dot: ca(0x1c1c1a, 41),
    rule: ca(0x1c1c1a, 23),
    hairline: ca(0x1c1c1a, 26),
    contact: ca(0x1c1c1a, 15),
    folio: c(0xe2e0d8),
    weave: ca(0x1c1c1a, 18),
};

pub const REMARKABLE_DARK: RemarkableTokens = RemarkableTokens {
    paper: c(0x22211f),
    sheet: c(0x2b2a27),
    ink: c(0xeceae2),
    graphite: c(0xa3a099),
    highlighter: c(0xeed65c),
    dot: ca(0xeceae2, 36),
    rule: ca(0xeceae2, 24),
    hairline: ca(0xeceae2, 28),
    contact: ca(0x0e0e0d, 110),
    folio: c(0x2e2d2a),
    weave: ca(0xeceae2, 16),
};
