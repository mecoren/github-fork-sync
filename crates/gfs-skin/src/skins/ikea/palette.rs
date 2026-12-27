//! IKEA 皮肤色板：纸白页面、印刷黑文字与 1.5pt 框线、货架浅灰、动作蓝与黄价签。
//!
//! 规范只定义亮色；暗色按规范遗留提示做成「仓库自提区」的深灰货架 + 黄色货位号，
//! 黄价签保持亮黄底与固定墨色，蓝色在暗底上略抬亮以便链接与数据可读。

use crate::color::Rgba;
use crate::tokens::{ComponentColors, IkeaTokens, ResolvedPalette};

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
    hairline: c(0xdfdfdf),
    // 物件外框 1.5pt 墨线（GPUI 以 1.5px 绘制，色板回退处接近印刷黑）。
    hairline_strong: c(0x111111),
    ink: c(0x111111),
    ink2: c(0x484848),
    ink3: c(0x767676),
    hover: c(0xf5f5f5),
    press: c(0xededed),
    control: c(0xf5f5f5),
    control_hover: c(0xececec),
    accent: c(0x0058a3),
    accent_ink: c(0x0058a3),
    on_accent: c(0xffffff),
    action: c(0x0058a3),
    on_action: c(0xffffff),
    action_hover: c(0x0a66b3),
    action_active: c(0x004b8c),
    dot_off: c(0xdfdfdf),
    paper: c(0x111111),
    on_paper: c(0xffffff),
    paper_dot_off: c(0x3a3a3a),
    red: c(0xcc0008),
    // 主色板没有绿色成功色：最新 / 已同步回到印刷黑，落后用「新品」红。
    ok: c(0x111111),
    warn: c(0xcc0008),
    urgent: c(0xcc0008),
    on_urgent: c(0xffffff),
    flyout: c(0xffffff),
    tip: c(0x111111),
    scrim: ca(0x111111, 110),
    scroll_thumb: ca(0x111111, 70),
    scroll_thumb_hover: ca(0x111111, 130),
};

pub const DARK: ResolvedPalette = ResolvedPalette {
    canvas: c(0x1a1917),
    surface1: c(0x242320),
    surface2: c(0x2e2c28),
    hairline: c(0x3d3a34),
    hairline_strong: c(0xf2efe6),
    ink: c(0xf2efe6),
    ink2: c(0xbcb7aa),
    ink3: c(0x8c877b),
    hover: c(0x2e2c28),
    press: c(0x383531),
    control: c(0x2a2824),
    control_hover: c(0x33302b),
    accent: c(0x4c9ad6),
    accent_ink: c(0x6fb2e4),
    on_accent: c(0x0f0e0c),
    action: c(0x0058a3),
    on_action: c(0xffffff),
    action_hover: c(0x1466ad),
    action_active: c(0x004b8c),
    dot_off: c(0x4a463f),
    paper: c(0xf2efe6),
    on_paper: c(0x1a1917),
    paper_dot_off: c(0x5a554c),
    red: c(0xff5f55),
    ok: c(0xf2efe6),
    warn: c(0xff5f55),
    urgent: c(0xff5f55),
    on_urgent: c(0xffffff),
    flyout: c(0x242320),
    tip: c(0xf2efe6),
    scrim: ca(0x000000, 160),
    scroll_thumb: ca(0xf2efe6, 70),
    scroll_thumb_hover: ca(0xf2efe6, 130),
};

pub const COMPONENTS_LIGHT: ComponentColors = ComponentColors {
    choice_track: ca(0xffffff, 0),
    choice_pill: c(0x111111),
    choice_pill_text: c(0xffffff),
    choice_text: c(0x484848),
    choice_pill_border: c(0x111111),
    input_bg: c(0xf5f5f5),
    input_border: c(0xdfdfdf),
    input_focus_border: c(0x0058a3),
    nav_selected_bg: c(0xf5f5f5),
    nav_selected_fg: c(0x111111),
    nav_selected_border: c(0x0058a3),
    toast_bg: c(0x111111),
    toast_fg: c(0xffffff),
    toast_border: c(0x111111),
    menu_bg: c(0xffffff),
    menu_hover: c(0xf5f5f5),
    shadow: false,
};

pub const COMPONENTS_DARK: ComponentColors = ComponentColors {
    choice_track: ca(0x000000, 0),
    choice_pill: c(0xf2efe6),
    choice_pill_text: c(0x1a1917),
    choice_text: c(0xbcb7aa),
    choice_pill_border: c(0xf2efe6),
    input_bg: c(0x2a2824),
    input_border: c(0x3d3a34),
    input_focus_border: c(0x4c9ad6),
    nav_selected_bg: c(0x2e2c28),
    nav_selected_fg: c(0xf2efe6),
    nav_selected_border: c(0x4c9ad6),
    toast_bg: c(0xf2efe6),
    toast_fg: c(0x1a1917),
    toast_border: c(0xf2efe6),
    menu_bg: c(0x242320),
    menu_hover: c(0x2e2c28),
    shadow: false,
};

pub const IKEA_LIGHT: IkeaTokens = IkeaTokens {
    ink: c(0x111111),
    shelf: c(0xf5f5f5),
    line: c(0xdfdfdf),
    rule: c(0xc9d7e6),
    blue: c(0x0058a3),
    yellow: c(0xffdb00),
    on_yellow: c(0x111111),
    new: c(0xcc0008),
    pencil_wood: c(0xe8c48a),
    pencil_tip: c(0xf2d9a8),
    pencil_lead: c(0x3a3a3a),
};

pub const IKEA_DARK: IkeaTokens = IkeaTokens {
    ink: c(0xf2efe6),
    shelf: c(0x2a2824),
    line: c(0x3d3a34),
    rule: c(0x3c4a59),
    blue: c(0x4c9ad6),
    yellow: c(0xffdb00),
    on_yellow: c(0x111111),
    new: c(0xff5f55),
    pencil_wood: c(0xc9a66b),
    pencil_tip: c(0xd9bc86),
    pencil_lead: c(0xcfcbc0),
};
