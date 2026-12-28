//! Procreate 皮肤色板：两层黑（`#050506` 画布 / `#0E0E10` 底 / `#1C1C1E` 工具层 / `#2A2A2D` 面板）、
//! 纸白字 `#F2F2F2` 与唯一选中蓝 `#2F7BF5`。
//!
//! 规范只定义暗色一套；亮色按「白昼工作台」适配：工具层与面板抬成浅灰 / 白，画布仍是
//! 最深的 `#050506`（画布永远比周围更黑，绝不出现白纸画布），选中蓝与白色笔触保持不变。

use crate::color::Rgba;
use crate::tokens::{ComponentColors, ProcreateTokens, ResolvedPalette};

const fn c(hex: u32) -> Rgba {
    Rgba::rgb(hex)
}

const fn ca(hex: u32, a: u8) -> Rgba {
    Rgba::rgb_with_alpha(hex, a)
}

pub const LIGHT: ResolvedPalette = ResolvedPalette {
    canvas: c(0xe8e8ec),
    surface1: c(0xf2f2f4),
    surface2: c(0xffffff),
    hairline: ca(0x141416, 28),
    hairline_strong: ca(0x141416, 52),
    ink: c(0x141416),
    ink2: c(0x5f5f66),
    ink3: c(0x8e8e96),
    hover: ca(0x141416, 14),
    press: ca(0x141416, 26),
    control: c(0xf2f2f4),
    control_hover: c(0xe4e4e8),
    accent: c(0x2f7bf5),
    accent_ink: c(0x1f66db),
    on_accent: c(0xffffff),
    action: c(0x2f7bf5),
    on_action: c(0xffffff),
    action_hover: c(0x4a8cf7),
    action_active: c(0x2468d6),
    dot_off: c(0x8e8e96),
    paper: c(0x141416),
    on_paper: c(0xffffff),
    paper_dot_off: c(0x5f5f66),
    red: c(0xff453a),
    ok: c(0x248a3d),
    warn: c(0xb25000),
    urgent: c(0xd70015),
    on_urgent: c(0xffffff),
    flyout: c(0xffffff),
    tip: c(0x141416),
    scrim: ca(0x000000, 140),
    scroll_thumb: ca(0x141416, 60),
    scroll_thumb_hover: ca(0x141416, 100),
};

pub const DARK: ResolvedPalette = ResolvedPalette {
    canvas: c(0x0e0e10),
    surface1: c(0x1c1c1e),
    surface2: c(0x2a2a2d),
    hairline: ca(0xffffff, 20),
    hairline_strong: ca(0xffffff, 41),
    ink: c(0xf2f2f2),
    ink2: c(0x9a9a9f),
    ink3: c(0x5a5a5f),
    hover: ca(0xffffff, 15),
    press: ca(0xffffff, 26),
    control: c(0x1c1c1e),
    control_hover: c(0x2a2a2d),
    accent: c(0x2f7bf5),
    accent_ink: c(0x6aa6ff),
    on_accent: c(0xffffff),
    action: c(0x2f7bf5),
    on_action: c(0xffffff),
    action_hover: c(0x4a8cf7),
    action_active: c(0x2468d6),
    dot_off: c(0x5a5a5f),
    paper: c(0xf2f2f2),
    on_paper: c(0x050506),
    paper_dot_off: c(0x5a5a5f),
    red: c(0xff453a),
    ok: c(0x30d158),
    warn: c(0xff9f0a),
    urgent: c(0xff453a),
    on_urgent: c(0xffffff),
    flyout: c(0x2a2a2d),
    tip: c(0x2a2a2d),
    scrim: ca(0x000000, 170),
    scroll_thumb: ca(0xffffff, 46),
    scroll_thumb_hover: ca(0xffffff, 80),
};

pub const COMPONENTS_LIGHT: ComponentColors = ComponentColors {
    choice_track: c(0xf2f2f4),
    choice_pill: c(0x2f7bf5),
    choice_pill_text: c(0xffffff),
    choice_text: c(0x5f5f66),
    choice_pill_border: c(0x2f7bf5),
    input_bg: c(0xffffff),
    input_border: ca(0x141416, 28),
    input_focus_border: c(0x2f7bf5),
    nav_selected_bg: c(0x2f7bf5),
    nav_selected_fg: c(0xffffff),
    nav_selected_border: c(0x2f7bf5),
    toast_bg: c(0x1c1c1e),
    toast_fg: c(0xf2f2f2),
    toast_border: ca(0xffffff, 20),
    menu_bg: c(0xffffff),
    menu_hover: ca(0x141416, 14),
    shadow: true,
};

pub const COMPONENTS_DARK: ComponentColors = ComponentColors {
    choice_track: c(0x1c1c1e),
    choice_pill: c(0x2f7bf5),
    choice_pill_text: c(0xffffff),
    choice_text: c(0x9a9a9f),
    choice_pill_border: c(0x2f7bf5),
    input_bg: c(0x050506),
    input_border: ca(0xffffff, 20),
    input_focus_border: c(0x2f7bf5),
    nav_selected_bg: c(0x2f7bf5),
    nav_selected_fg: c(0xffffff),
    nav_selected_border: c(0x2f7bf5),
    toast_bg: c(0x2a2a2d),
    toast_fg: c(0xf2f2f2),
    toast_border: ca(0xffffff, 20),
    menu_bg: c(0x2a2a2d),
    menu_hover: ca(0xffffff, 15),
    shadow: true,
};

pub const PROCREATE_LIGHT: ProcreateTokens = ProcreateTokens {
    void: c(0x050506),
    bg: c(0xe8e8ec),
    chrome: c(0xf2f2f4),
    panel: c(0xffffff),
    ink: c(0x141416),
    ink2: c(0x5f5f66),
    ink3: c(0x8e8e96),
    hair: ca(0x141416, 28),
    blue: c(0x2f7bf5),
    on_blue: c(0xffffff),
    grid: ca(0xffffff, 20),
    canvas_line: ca(0xffffff, 20),
    canvas_ink2: ca(0xffffff, 115),
    row_selected: c(0x2f7bf5),
    row_hover: ca(0x141416, 14),
    scale_track: ca(0x141416, 38),
    stroke: c(0xf2f2f2),
    dock: c(0xf2f2f4),
    knob_core: c(0xffffff),
    float_shadow: ca(0x141416, 34),
};

pub const PROCREATE_DARK: ProcreateTokens = ProcreateTokens {
    void: c(0x050506),
    bg: c(0x0e0e10),
    chrome: c(0x1c1c1e),
    panel: c(0x2a2a2d),
    ink: c(0xf2f2f2),
    ink2: c(0x9a9a9f),
    ink3: c(0x5a5a5f),
    hair: ca(0xffffff, 20),
    blue: c(0x2f7bf5),
    on_blue: c(0xffffff),
    grid: ca(0xffffff, 20),
    canvas_line: ca(0xffffff, 20),
    canvas_ink2: ca(0xffffff, 115),
    row_selected: c(0x2f7bf5),
    row_hover: ca(0xffffff, 15),
    scale_track: ca(0xffffff, 38),
    stroke: c(0xf2f2f2),
    dock: c(0x1c1c1e),
    knob_core: c(0xffffff),
    float_shadow: ca(0x000000, 96),
};
