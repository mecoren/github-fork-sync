//! Playdate 启发皮肤色板：明黄机身 `#FFC72C`、1-bit 反射屏 `#B1AEA7` / `#312F28`、
//! 丝印黑 `#1D1C18` 与只做极小面积的机身暗部 `#E2A700`。
//!
//! 亮色数值对齐设计规范色彩表；暗色为「关机态」：机身变暗、反射屏与像素黑保持不变。

use crate::color::Rgba;
use crate::tokens::{ComponentColors, PlaydateTokens, ResolvedPalette};

const fn c(hex: u32) -> Rgba {
    Rgba::rgb(hex)
}

const fn ca(hex: u32, a: u8) -> Rgba {
    Rgba::rgb_with_alpha(hex, a)
}

pub const LIGHT: ResolvedPalette = ResolvedPalette {
    // 整个 App 是机身：画布 = 机身黄；surface1 = 反射屏银灰。
    canvas: c(0xffc72c),
    surface1: c(0xb1aea7),
    surface2: c(0xe2a700),
    hairline: c(0x1d1c18),
    hairline_strong: c(0x1d1c18),
    ink: c(0x1d1c18),
    // 机身上只用丝印黑：层级交给字号与粗细，不引入第二档文字色。
    ink2: c(0x1d1c18),
    ink3: c(0x1d1c18),
    hover: c(0xe2a700),
    press: c(0xe2a700),
    control: c(0xffc72c),
    control_hover: c(0xe2a700),
    accent: c(0x312f28),
    accent_ink: c(0x1d1c18),
    on_accent: c(0xb1aea7),
    // 主按钮 = 按下去的键帽：墨黑底 + 黄字。
    action: c(0x1d1c18),
    on_action: c(0xffc72c),
    action_hover: c(0x312f28),
    action_active: c(0x312f28),
    dot_off: c(0xb1aea7),
    paper: c(0xb1aea7),
    on_paper: c(0x312f28),
    paper_dot_off: c(0xb1aea7),
    // 1-bit 无第三色相：语义色全部回到墨，靠反白与像素图形区分。
    red: c(0x1d1c18),
    ok: c(0x1d1c18),
    warn: c(0x1d1c18),
    urgent: c(0x1d1c18),
    on_urgent: c(0xffc72c),
    flyout: c(0xffc72c),
    tip: c(0x1d1c18),
    scrim: ca(0x1d1c18, 140),
    scroll_thumb: ca(0x312f28, 170),
    scroll_thumb_hover: c(0x312f28),
};

pub const DARK: ResolvedPalette = ResolvedPalette {
    // 关机态：机身暗下去，反射屏不发光也不变色。
    canvas: c(0x322a16),
    surface1: c(0xb1aea7),
    surface2: c(0x4a3d1c),
    hairline: c(0xf5e7be),
    hairline_strong: c(0xf5e7be),
    ink: c(0xf5e7be),
    ink2: c(0xf5e7be),
    ink3: c(0xf5e7be),
    hover: c(0x4a3d1c),
    press: c(0x3c3219),
    control: c(0x322a16),
    control_hover: c(0x4a3d1c),
    accent: c(0xffc72c),
    accent_ink: c(0xf5e7be),
    on_accent: c(0x2a2312),
    action: c(0xffc72c),
    on_action: c(0x2a2312),
    action_hover: c(0xffd65c),
    action_active: c(0xe6b324),
    dot_off: c(0xb1aea7),
    paper: c(0xb1aea7),
    on_paper: c(0x312f28),
    paper_dot_off: c(0xb1aea7),
    red: c(0xf5e7be),
    ok: c(0xf5e7be),
    warn: c(0xf5e7be),
    urgent: c(0xf5e7be),
    on_urgent: c(0x2a2312),
    flyout: c(0x3a3019),
    tip: c(0xf5e7be),
    scrim: ca(0x000000, 160),
    scroll_thumb: ca(0x312f28, 170),
    scroll_thumb_hover: c(0x312f28),
};

pub const COMPONENTS_LIGHT: ComponentColors = ComponentColors {
    // 分段在机身上：无轨道，选中 = 墨黑反白条 + 黄字。
    choice_track: c(0xffc72c),
    choice_pill: c(0x1d1c18),
    choice_pill_text: c(0xffc72c),
    choice_text: c(0x1d1c18),
    choice_pill_border: c(0x1d1c18),
    // 输入框就是一块小屏：银灰底 + 墨黑描边。
    input_bg: c(0xb1aea7),
    input_border: c(0x1d1c18),
    input_focus_border: c(0x1d1c18),
    nav_selected_bg: c(0x1d1c18),
    nav_selected_fg: c(0xffc72c),
    nav_selected_border: c(0x1d1c18),
    toast_bg: c(0xb1aea7),
    toast_fg: c(0x312f28),
    toast_border: c(0x1d1c18),
    menu_bg: c(0xffc72c),
    menu_hover: c(0xe2a700),
    shadow: false,
};

pub const COMPONENTS_DARK: ComponentColors = ComponentColors {
    choice_track: c(0x322a16),
    choice_pill: c(0xffc72c),
    choice_pill_text: c(0x2a2312),
    choice_text: c(0xf5e7be),
    choice_pill_border: c(0xffc72c),
    input_bg: c(0xb1aea7),
    input_border: c(0xf5e7be),
    input_focus_border: c(0xffc72c),
    nav_selected_bg: c(0xffc72c),
    nav_selected_fg: c(0x2a2312),
    nav_selected_border: c(0xffc72c),
    toast_bg: c(0xb1aea7),
    toast_fg: c(0x312f28),
    toast_border: c(0xf5e7be),
    menu_bg: c(0x3a3019),
    menu_hover: c(0x4a3d1c),
    shadow: false,
};

pub const PLAYDATE_LIGHT: PlaydateTokens = PlaydateTokens {
    body: c(0xffc72c),
    screen: c(0xb1aea7),
    ink: c(0x1d1c18),
    shade: c(0xe2a700),
    pixel: c(0x312f28),
};

pub const PLAYDATE_DARK: PlaydateTokens = PlaydateTokens {
    // 屏与像素黑在关机态不变；变暗的只有机身、丝印与按键侧壁。
    body: c(0x322a16),
    screen: c(0xb1aea7),
    ink: c(0xf5e7be),
    shade: c(0x211a0c),
    pixel: c(0x312f28),
};
