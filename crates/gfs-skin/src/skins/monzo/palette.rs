//! Monzo 皮肤色板：带蓝调米白底、白色圆角账本、深海军蓝字与热珊瑚实物卡。
//!
//! 规范只定义亮色；暗色按参考图第 2 屏的深海军蓝「夜航」质感适配，珊瑚卡与珊瑚点保持
//! `#FF4F40` 不变，淡彩罐与点阵换成暗底可读同系色，全程不用纯黑。

use crate::color::Rgba;
use crate::tokens::{ComponentColors, MonzoTokens, ResolvedPalette};

const fn c(hex: u32) -> Rgba {
    Rgba::rgb(hex)
}

const fn ca(hex: u32, a: u8) -> Rgba {
    Rgba::rgb_with_alpha(hex, a)
}

pub const LIGHT: ResolvedPalette = ResolvedPalette {
    canvas: c(0xeef1f5),
    surface1: c(0xffffff),
    surface2: c(0xf4f6fa),
    hairline: c(0xe3e7ee),
    hairline_strong: c(0xd5dce6),
    ink: c(0x091723),
    ink2: c(0x6b7585),
    ink3: c(0x8c96a6),
    hover: c(0xf4f6fa),
    press: c(0xeaeef5),
    control: c(0xeef1f5),
    control_hover: c(0xe3e7ee),
    accent: c(0xff4f40),
    accent_ink: c(0xd93829),
    on_accent: c(0xffffff),
    // 常规主按钮用深海军蓝实心胶囊，把「唯一一块整面珊瑚」留给 CoralCard。
    action: c(0x091723),
    on_action: c(0xffffff),
    action_hover: c(0x182b3e),
    action_active: c(0x050e16),
    dot_off: c(0xe3e7ee),
    paper: c(0x091723),
    on_paper: c(0xffffff),
    paper_dot_off: c(0x435566),
    red: c(0xff4f40),
    ok: c(0x1d9d92),
    warn: c(0xd9821f),
    urgent: c(0xff4f40),
    on_urgent: c(0xffffff),
    flyout: c(0xffffff),
    tip: c(0x091723),
    scrim: ca(0x091723, 76),
    scroll_thumb: ca(0x091723, 40),
    scroll_thumb_hover: ca(0x091723, 80),
};

pub const DARK: ResolvedPalette = ResolvedPalette {
    canvas: c(0x0b1823),
    surface1: c(0x132433),
    surface2: c(0x1b3043),
    hairline: c(0x243b4f),
    hairline_strong: c(0x34506a),
    ink: c(0xf3f6fa),
    ink2: c(0x9aa8b8),
    ink3: c(0x73869b),
    hover: c(0x1a2e40),
    press: c(0x22394e),
    control: c(0x132433),
    control_hover: c(0x1b3043),
    accent: c(0xff4f40),
    accent_ink: c(0xff8a7e),
    on_accent: c(0xffffff),
    action: c(0xf3f6fa),
    on_action: c(0x091723),
    action_hover: c(0xffffff),
    action_active: c(0xdce6f2),
    dot_off: c(0x243b4f),
    paper: c(0xf3f6fa),
    on_paper: c(0x091723),
    paper_dot_off: c(0x8ca0b5),
    red: c(0xff4f40),
    ok: c(0x3cc6b9),
    warn: c(0xff9a3c),
    urgent: c(0xff4f40),
    on_urgent: c(0xffffff),
    flyout: c(0x132433),
    tip: c(0xf3f6fa),
    scrim: ca(0x050d15, 170),
    scroll_thumb: ca(0xffffff, 40),
    scroll_thumb_hover: ca(0xffffff, 80),
};

pub const COMPONENTS_LIGHT: ComponentColors = ComponentColors {
    // 分段：轨道淡蓝灰，选中海军蓝实心白字，未选中白底 slate 字。
    choice_track: c(0xe7ecf3),
    choice_pill: c(0x091723),
    choice_pill_text: c(0xffffff),
    choice_text: c(0x6b7585),
    choice_pill_border: ca(0x091723, 0),
    input_bg: c(0xffffff),
    input_border: c(0xe3e7ee),
    input_focus_border: c(0x091723),
    // Liquid Glass 选中项：海军蓝 8% 淡胶囊，不用实心重块。
    nav_selected_bg: ca(0x091723, 20),
    nav_selected_fg: c(0x091723),
    nav_selected_border: ca(0x091723, 0),
    toast_bg: c(0x091723),
    toast_fg: c(0xffffff),
    toast_border: ca(0x091723, 0),
    menu_bg: c(0xffffff),
    menu_hover: c(0xf4f6fa),
    shadow: true,
};

pub const COMPONENTS_DARK: ComponentColors = ComponentColors {
    choice_track: c(0x0e1d2a),
    choice_pill: c(0x2e4e6e),
    choice_pill_text: c(0xffffff),
    choice_text: c(0x9aa8b8),
    choice_pill_border: ca(0x091723, 0),
    input_bg: c(0x132433),
    input_border: c(0x243b4f),
    input_focus_border: c(0xff6f61),
    nav_selected_bg: ca(0xffffff, 24),
    nav_selected_fg: c(0xf3f6fa),
    nav_selected_border: ca(0x091723, 0),
    toast_bg: c(0xf3f6fa),
    toast_fg: c(0x091723),
    toast_border: ca(0x091723, 0),
    menu_bg: c(0x132433),
    menu_hover: c(0x1b3043),
    shadow: true,
};

pub const MONZO_LIGHT: MonzoTokens = MonzoTokens {
    coral: c(0xff4f40),
    on_coral: c(0xffffff),
    coral_ink: c(0xd93829),
    coral_shadow: ca(0xff4f40, 64),
    card_rim: ca(0xffffff, 46),
    card_sheen: ca(0xffffff, 26),
    card_eyebrow: ca(0xffffff, 191),
    chip_fill: ca(0xffffff, 56),
    chip_line: ca(0xffffff, 102),
    horizon: ca(0xffffff, 77),
    bar_track: ca(0x091723, 41),
    segment_track: c(0xe7ecf3),
    glass_pill: ca(0x091723, 20),
    pot_peach: c(0xffd9c7),
    pot_mint: c(0xcdeee9),
    pot_lilac: c(0xe4ddfb),
    pot_ink: c(0x091723),
    pot_muted: c(0x46556a),
    pot_cover: ca(0x091723, 15),
    dot_done: c(0x091723),
    avatar_bg: [
        c(0xffe8d8),
        c(0xffe1ea),
        c(0xeef5d2),
        c(0xd9f2ee),
        c(0xdfebff),
        c(0xeeeae0),
    ],
    float_shadow: ca(0x091723, 30),
};

pub const MONZO_DARK: MonzoTokens = MonzoTokens {
    coral: c(0xff4f40),
    on_coral: c(0xffffff),
    coral_ink: c(0xff8a7e),
    coral_shadow: ca(0xff4f40, 64),
    card_rim: ca(0xffffff, 46),
    card_sheen: ca(0xffffff, 26),
    card_eyebrow: ca(0xffffff, 191),
    chip_fill: ca(0xffffff, 56),
    chip_line: ca(0xffffff, 102),
    horizon: ca(0xffffff, 77),
    bar_track: ca(0xdce8f5, 38),
    segment_track: c(0x0e1d2a),
    glass_pill: ca(0xffffff, 24),
    pot_peach: c(0x3b2b24),
    pot_mint: c(0x173633),
    pot_lilac: c(0x2b2644),
    pot_ink: c(0xf3f6fa),
    pot_muted: c(0xb8c6d6),
    pot_cover: ca(0xffffff, 15),
    dot_done: c(0xdce8f5),
    avatar_bg: [
        c(0x3b2c22),
        c(0x3a2530),
        c(0x2c3520),
        c(0x193431),
        c(0x1c2f4c),
        c(0x2f2d28),
    ],
    float_shadow: ca(0x050d15, 110),
};
