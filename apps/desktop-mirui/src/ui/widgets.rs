//! 通用视觉基元与样式助手。

use gfs_model::StatusKind;
use mirui::prelude::*;
use mirui::ui::widgets::ParagraphStyle;

use crate::icons;
use crate::icons::Glyph;
use crate::theme;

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
