//! Amie-inspired 皮肤色板：暖白纸 `#FBFAF7`、白面 `#FFFFFF`、墨 `#1E1D1B`、灰 `#8F8C86`、
//! 珊瑚 `#FF5F57` 与六组事件粉彩（fill / ink / edge）。
//!
//! 规范只定义亮色；暗色为同结构的「暖夜书桌纸」：深暖纸底、浅暖白墨、原珊瑚，
//! 六组事件块换为深彩底 + 同色系高对比亮墨 + 原饱和竖边，保证块内文字与底同色相且对比度 ≥4.5:1。

use crate::color::Rgba;
use crate::tokens::{AmieTokens, ComponentColors, ResolvedPalette};

const fn c(hex: u32) -> Rgba {
    Rgba::rgb(hex)
}

const fn ca(hex: u32, a: u8) -> Rgba {
    Rgba::rgb_with_alpha(hex, a)
}

pub const LIGHT: ResolvedPalette = ResolvedPalette {
    canvas: c(0xfbfaf7),
    surface1: c(0xffffff),
    surface2: c(0xf2f0eb),
    hairline: c(0xedebe6),
    hairline_strong: c(0xdcd9d1),
    ink: c(0x1e1d1b),
    ink2: c(0x8f8c86),
    ink3: c(0xc4c1ba),
    hover: c(0xf2f0eb),
    press: c(0xe8e5de),
    control: c(0xffffff),
    control_hover: c(0xf5f3ee),
    accent: c(0xff5f57),
    accent_ink: c(0xd9433b),
    on_accent: c(0xffffff),
    action: c(0x1e1d1b),
    on_action: c(0xffffff),
    action_hover: c(0x33312e),
    action_active: c(0x121110),
    dot_off: c(0xedebe6),
    paper: c(0x1e1d1b),
    on_paper: c(0xfbfaf7),
    paper_dot_off: c(0x45433f),
    red: c(0xff5f57),
    ok: c(0x1d7a47),
    warn: c(0xb85b12),
    urgent: c(0xc7354b),
    on_urgent: c(0xffffff),
    flyout: c(0xffffff),
    tip: c(0x1e1d1b),
    scrim: ca(0x1e1d1b, 46),
    scroll_thumb: ca(0x8f8c86, 64),
    scroll_thumb_hover: ca(0x8f8c86, 115),
};

pub const DARK: ResolvedPalette = ResolvedPalette {
    canvas: c(0x1b1a18),
    surface1: c(0x252422),
    surface2: c(0x302e2b),
    hairline: c(0x34322e),
    hairline_strong: c(0x4a4741),
    ink: c(0xf4f2ec),
    ink2: c(0xa5a199),
    ink3: c(0x6e6b64),
    hover: c(0x302e2b),
    press: c(0x3a3833),
    control: c(0x252422),
    control_hover: c(0x302e2b),
    accent: c(0xff5f57),
    accent_ink: c(0xff7b74),
    on_accent: c(0x1b1a18),
    action: c(0xf4f2ec),
    on_action: c(0x1b1a18),
    action_hover: c(0xffffff),
    action_active: c(0xdfdcd4),
    dot_off: c(0x34322e),
    paper: c(0xf4f2ec),
    on_paper: c(0x1b1a18),
    paper_dot_off: c(0xcfcac0),
    red: c(0xff5f57),
    ok: c(0x7bdda4),
    warn: c(0xffb877),
    urgent: c(0xff9aa8),
    on_urgent: c(0x1b1a18),
    flyout: c(0x252422),
    tip: c(0xf4f2ec),
    scrim: ca(0x000000, 128),
    scroll_thumb: ca(0xa5a199, 64),
    scroll_thumb_hover: ca(0xa5a199, 115),
};

pub const COMPONENTS_LIGHT: ComponentColors = ComponentColors {
    // 日历本切换：无轨道底；选中为墨色胶囊白字（白点由组件自绘），未选 muted 灰字无彩点。
    choice_track: ca(0xffffff, 0),
    choice_pill: c(0x1e1d1b),
    choice_pill_text: c(0xffffff),
    choice_text: c(0x8f8c86),
    choice_pill_border: ca(0xffffff, 0),
    input_bg: c(0xffffff),
    input_border: c(0xedebe6),
    input_focus_border: c(0x1e1d1b),
    nav_selected_bg: c(0x1e1d1b),
    nav_selected_fg: c(0xffffff),
    nav_selected_border: ca(0xffffff, 0),
    toast_bg: c(0xffffff),
    toast_fg: c(0x1e1d1b),
    toast_border: c(0xedebe6),
    menu_bg: c(0xffffff),
    menu_hover: c(0xf5f3ee),
    shadow: true,
};

pub const COMPONENTS_DARK: ComponentColors = ComponentColors {
    choice_track: ca(0x000000, 0),
    choice_pill: c(0xf4f2ec),
    choice_pill_text: c(0x1b1a18),
    choice_text: c(0xa5a199),
    choice_pill_border: ca(0x000000, 0),
    input_bg: c(0x252422),
    input_border: c(0x34322e),
    input_focus_border: c(0xf4f2ec),
    nav_selected_bg: c(0xf4f2ec),
    nav_selected_fg: c(0x1b1a18),
    nav_selected_border: ca(0x000000, 0),
    toast_bg: c(0x252422),
    toast_fg: c(0xf4f2ec),
    toast_border: c(0x34322e),
    menu_bg: c(0x252422),
    menu_hover: c(0x302e2b),
    shadow: true,
};

pub const AMIE_LIGHT: AmieTokens = AmieTokens {
    paper: c(0xfbfaf7),
    card: c(0xffffff),
    ink: c(0x1e1d1b),
    muted: c(0x8f8c86),
    faint: c(0xc4c1ba),
    hairline: c(0xedebe6),
    edge_line: c(0xdcd9d1),
    coral: c(0xff5f57),
    coral_ink: c(0xd9433b),
    icon_bg: c(0xf3f1ec),
    card_shadow: ca(0x000000, 15),
    card_shadow_soft: ca(0x000000, 10),
    lift_shadow: ca(0x000000, 31),
    // 顺序固定：樱、橘、柠、薄荷、天、丁香（第 5 位 index 4 = 天蓝）。
    fill: [
        c(0xffe4e4),
        c(0xffebd9),
        c(0xfff4c2),
        c(0xddf4e5),
        c(0xdfedff),
        c(0xece6ff),
    ],
    ink_on_fill: [
        c(0xc7354b),
        c(0xb85b12),
        c(0x8a6a00),
        c(0x1d7a47),
        c(0x1e63c4),
        c(0x5d3fc4),
    ],
    edge: [
        c(0xff7a8a),
        c(0xff9f45),
        c(0xf5c518),
        c(0x3cc47c),
        c(0x4c9bff),
        c(0x9b7bff),
    ],
};

pub const AMIE_DARK: AmieTokens = AmieTokens {
    paper: c(0x1b1a18),
    card: c(0x252422),
    ink: c(0xf4f2ec),
    muted: c(0xa5a199),
    faint: c(0x6e6b64),
    hairline: c(0x34322e),
    edge_line: c(0x141312),
    coral: c(0xff5f57),
    coral_ink: c(0xff7b74),
    icon_bg: c(0x32302b),
    card_shadow: ca(0x000000, 64),
    card_shadow_soft: ca(0x000000, 48),
    lift_shadow: ca(0x000000, 120),
    fill: [
        c(0x3a2226),
        c(0x3b2a1b),
        c(0x383116),
        c(0x1b3324),
        c(0x1b2c44),
        c(0x2b2342),
    ],
    ink_on_fill: [
        c(0xff9aa8),
        c(0xffb877),
        c(0xf5d547),
        c(0x7bdda4),
        c(0x8cc2ff),
        c(0xc2aeff),
    ],
    edge: [
        c(0xff7a8a),
        c(0xff9f45),
        c(0xf5c518),
        c(0x3cc47c),
        c(0x4c9bff),
        c(0x9b7bff),
    ],
};
