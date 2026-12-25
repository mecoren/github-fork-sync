//! 通用视觉基元与样式助手。

use gfs_model::StatusKind;
use mirui::prelude::*;
use mirui::ui::widgets::ParagraphStyle;

use crate::app::MiruiApp;
use crate::icons;
use crate::icons::Glyph;
use crate::theme;
use crate::ui::graphics::DotDisc;

pub const CLEAR: ColorToken = ColorToken::custom("gfs.clear");

pub const PAGE_PADDING: i32 = 12;
pub const NAV_WIDTH: i32 = 184;
pub const NAV_RAIL: i32 = 48;

pub fn fs(scale: i32, base: f32) -> i32 {
    (base * scale as f32 / 100.0).round() as i32
}

pub fn px(value: i32) -> Dimension {
    Dimension::px(value)
}

pub fn pad(left: i32, right: i32, top: i32, bottom: i32) -> Padding {
    Padding {
        left: Dimension::px(left),
        right: Dimension::px(right),
        top: Dimension::px(top),
        bottom: Dimension::px(bottom),
    }
}

pub const BODY: StylePreset = style!(font_size: 13);
pub const BUTTON: StylePreset = style!(height: 30, padding: (11, 0), shrink: 0, font_size: 13);
pub const ICON_BUTTON: StylePreset = style!(frame: 30, padding: 0, shrink: 0);

pub fn status_icon(kind: StatusKind) -> i32 {
    match kind {
        StatusKind::Unknown => icons::ICON_CIRCLE,
        StatusKind::Checking => icons::ICON_LOADER_CIRCLE,
        StatusKind::Behind => icons::ICON_ARROW_DOWN,
        StatusKind::Ahead => icons::ICON_CIRCLE_ARROW_UP,
        StatusKind::Latest | StatusKind::Synced => icons::ICON_CIRCLE_CHECK,
        StatusKind::Problem => icons::ICON_CIRCLE_ALERT,
    }
}

pub fn status_color(kind: StatusKind) -> ColorToken {
    match kind {
        StatusKind::Unknown => theme::INK3,
        StatusKind::Checking => theme::INK2,
        StatusKind::Behind => theme::WARN,
        StatusKind::Ahead => theme::INK2,
        StatusKind::Latest | StatusKind::Synced => theme::OK,
        StatusKind::Problem => theme::URGENT,
    }
}

#[compose]
pub fn glyph(icon: i32, color: ColorToken, size: i32) -> Entity {
    ui! {
        Glyph (frame: size, icon: icon, text_color: color)
    }
}

pub fn status_code(kind: StatusKind) -> i32 {
    match kind {
        StatusKind::Unknown => 0,
        StatusKind::Checking => 1,
        StatusKind::Behind => 2,
        StatusKind::Ahead => 3,
        StatusKind::Latest => 4,
        StatusKind::Synced => 5,
        StatusKind::Problem => 6,
    }
}

#[compose]
pub fn kbd_box(text: &'static str) -> Entity {
    ui! {
        View (
            height: 18,
            width: 44,
            border_radius: 4,
            border: (theme::HAIRLINE, 1),
            bg_color: theme::SURFACE2,
            align: AlignItems::Center,
            justify: JustifyContent::Center
        ) {
            Text (
                text,
                font_size: 10,
                text_color: theme::INK3,
                paragraph: ParagraphStyle::label()
            )
        }
    }
}

/// 空态/加载态前导图形：Apple 玻璃圆球、Nothing 点阵圆盘、默认圆角图标。
#[compose]
pub fn empty_leading(app: model!(MiruiApp), icon: i32, size: i32) -> Entity {
    let inner = (size / 2).max(14);
    ui! {
        Stack (
            width: ${ Dimension::px(if app.glass() { 64 } else if app.disc_empty() { size.max(60) } else { size }) },
            height: ${ Dimension::px(if app.glass() { 64 } else if app.disc_empty() { size.max(60) } else { size }) },
            shrink: 0,
            align: AlignItems::Center,
            justify: JustifyContent::Center
        ) {
            if ${ { app.rev(); app.glass() } } {
                View (
                    frame: Dimension::FULL,
                    border_radius: 999,
                    bg_color: theme::GLASS_STRONG,
                    border_color: theme::GLASS_RIM_BOTTOM,
                    border_width: 1,
                    align: AlignItems::Center,
                    justify: JustifyContent::Center
                ) {
                    glyph(icon, theme::INK, 24)
                }
            }
            if ${ { app.rev(); !app.glass() && app.disc_empty() } } {
                DotDisc (frame: Dimension::FULL)
            }
            if ${ { app.rev(); !app.glass() && !app.disc_empty() } } {
                View (
                    frame: Dimension::FULL,
                    border_radius: ${ app.icon_radius() },
                    border: (theme::HAIRLINE, 1),
                    bg_color: theme::SURFACE2,
                    align: AlignItems::Center,
                    justify: JustifyContent::Center
                ) {
                    glyph(icon, theme::INK3, inner)
                }
            }
        }
    }
}

/// 加载指示：单色皮肤用三点，其余用旋转环图标。
#[compose]
pub fn loading_indicator(app: model!(MiruiApp)) -> Entity {
    ui! {
        Stack (
            width: 28,
            height: 22,
            shrink: 0,
            align: AlignItems::Center,
            justify: JustifyContent::Center
        ) {
            if ${ { app.rev(); app.disc_empty() } } {
                Row (gap: 4, align: AlignItems::Center) {
                    View (frame: 5, border_radius: 999, bg_color: theme::INK)
                    View (frame: 5, border_radius: 999, bg_color: theme::INK2)
                    View (frame: 5, border_radius: 999, bg_color: theme::INK3)
                }
            }
            if ${ { app.rev(); !app.disc_empty() } } {
                glyph(icons::ICON_LOADER_CIRCLE, theme::INK2, 20)
            }
        }
    }
}

/// 状态符号：语义皮肤用彩色图标；Nothing 单色皮肤统一为单色点/线。
#[compose]
pub fn status_glyph(app: model!(MiruiApp), code: i32) -> Entity {
    ui! {
        Stack (align: AlignItems::Center, justify: JustifyContent::Center, shrink: 0) {
            if ${ { app.rev(); app.dot_matrix() } } {
                match code {
                    2 => { View (frame: 6, border_radius: 999, bg_color: theme::INK) }
                    3 => { glyph(icons::ICON_CIRCLE_ARROW_UP, theme::INK2, 13) }
                    4 => { glyph(icons::ICON_CIRCLE_CHECK, theme::INK2, 13) }
                    5 => { glyph(icons::ICON_CIRCLE_CHECK, theme::INK2, 13) }
                    6 => { glyph(icons::ICON_CIRCLE_ALERT, theme::INK2, 13) }
                    1 => { glyph(icons::ICON_LOADER_CIRCLE, theme::INK2, 13) }
                    _ => { glyph(icons::ICON_CIRCLE, theme::INK3, 13) }
                }
            }
            if ${ { app.rev(); !app.dot_matrix() } } {
                match code {
                    2 => { glyph(icons::ICON_ARROW_DOWN, theme::WARN, 13) }
                    3 => { glyph(icons::ICON_CIRCLE_ARROW_UP, theme::INK2, 13) }
                    4 => { glyph(icons::ICON_CIRCLE_CHECK, theme::OK, 13) }
                    5 => { glyph(icons::ICON_CIRCLE_CHECK, theme::OK, 13) }
                    6 => { glyph(icons::ICON_CIRCLE_ALERT, theme::URGENT, 13) }
                    1 => { glyph(icons::ICON_LOADER_CIRCLE, theme::INK2, 13) }
                    _ => { glyph(icons::ICON_CIRCLE, theme::INK3, 13) }
                }
            }
        }
    }
}
