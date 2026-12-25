//! 浮层：右键菜单、皮肤/浏览器下拉、对话框与 Toast。

use mirui::prelude::*;
use mirui::ui::IgnoreHitTest;
use mirui::ui::widgets::{ParagraphStyle, TextOverflow};

use crate::app::{MiruiApp, link_hover_event, menu_click_event, menu_hover_event};
use crate::icons;
use crate::icons::Glyph;
use crate::theme;
use crate::ui::widgets::{fs, glyph};

#[compose]
pub fn menu_overlay(app: model!(MiruiApp)) -> Entity {
    ui! {
        View (
            position: Position::Absolute,
            left: 0,
            top: 0,
            frame: Dimension::FULL
        ) {
            Column (
                position: Position::Absolute,
                left: ${ app.menu_position().0 },
                top: ${ app.menu_position().1 },
                width: 248,
                height: ${ app.menu_panel_height() },
                padding: 6,
                enter: mirui::anim::Transition::tween(120, &mirui::anim::ease::OUT_CUBIC).slide_px(0, 4).fade(),
                bg_color: theme::MENU_BG,
                border: (theme::HAIRLINE_STRONG, 1),
                border_radius: ${ app.menu_radius() }
            ) {
                Row (height: 28, padding: (8, 0), align: AlignItems::Center) {
                    Text (
                        text: ${ app.menu_heading_text() },
                        grow: 1,
                        overflow: TextOverflow::Ellipsis,
                        font_size: 11,
                        text_color: theme::INK3,
                        paragraph: ParagraphStyle::label_start()
                    )
                }
                walk ${ { app.rev(); app.menu_rows(false) } } with row by row.key {
                    match ${ row.item.separator as i32 } {
                        1 => {
                            View (height: 9, align: AlignItems::Center) {
                                View (height: 1, width: Dimension::FULL, bg_color: theme::HAIRLINE)
                            }
                        }
                        _ => {
                            Row (
                                height: 30,
                                padding: (8, 0),
                                gap: 8,
                                align: AlignItems::Center,
                                border_radius: ${ app.menu_item_radius() },
                                bg_color: ${ app.pick_color(app.rev(), if app.menu_hover_index() == row.index as i32 { theme::MENU_HOVER } else { theme::CLEAR }) }
                            ) {
                                if row.item.icon >= 0 {
                                    View (
                                        frame: 14,
                                        text_color: ${ app.pick_color(app.rev(), if row.item.disabled { theme::INK3 } else { theme::INK2 }) }
                                    ) {
                                        Glyph (frame: 14, icon: row.item.icon)
                                    }
                                } else {
                                    View (frame: 14)
                                }
                                Text (
                                    text: row.item.label,
                                    grow: 1,
                                    overflow: TextOverflow::Ellipsis,
                                    font_size: 13,
                                    text_color: ${ app.pick_color(app.rev(), if row.item.disabled { theme::INK3 } else { theme::INK }) },
                                    paragraph: ParagraphStyle::label_start()
                                )
                                if row.item.checked {
                                    glyph(icons::ICON_CHECK, theme::INK2, 12)
                                }
                                if row.item.has_children {
                                    glyph(icons::ICON_CHEVRON_RIGHT, theme::INK3, 12)
                                }
                            } on HoverChanged(menu_hover_event::callback(app.clone(), row.index, false))
                              on Tap(menu_click_event::callback(app.clone(), row.index, false))
                        }
                    }
                }
            } on Tap { }
            if ${ { app.rev(); app.menu_has_sub() } } {
                Column (
                    position: Position::Absolute,
                    left: ${ app.menu_sub_position().0 },
                    top: ${ app.menu_sub_position().1 },
                    width: 236,
                    height: ${ app.menu_sub_panel_height() },
                    padding: 6,
                    enter: mirui::anim::Transition::tween(110, &mirui::anim::ease::OUT_CUBIC).slide_px(0, 3).fade(),
                    bg_color: theme::MENU_BG,
                    border: (theme::HAIRLINE_STRONG, 1),
                    border_radius: ${ app.menu_radius() }
                ) {
                    walk ${ { app.rev(); app.menu_rows(true) } } with row by row.key {
                        match ${ row.item.separator as i32 } {
                            1 => {
                                View (height: 9, align: AlignItems::Center) {
                                    View (height: 1, width: Dimension::FULL, bg_color: theme::HAIRLINE)
                                }
                            }
                            _ => {
                                Row (
                                    height: 30,
                                    padding: (8, 0),
                                    gap: 8,
                                    align: AlignItems::Center,
                                    border_radius: ${ app.menu_item_radius() },
                                    bg_color: ${ app.pick_color(app.rev(), if app.menu_sub_hover_index() == row.index as i32 { theme::MENU_HOVER } else { theme::CLEAR }) }
                                ) {
                                    if row.item.icon >= 0 {
                                        View (
                                            frame: 14,
                                            text_color: ${ app.pick_color(app.rev(), if row.item.disabled { theme::INK3 } else { theme::INK2 }) }
                                        ) {
                                            Glyph (frame: 14, icon: row.item.icon)
                                        }
                                    } else {
                                        View (frame: 14)
                                    }
                                    Text (
                                        text: row.item.label,
                                        grow: 1,
                                        overflow: TextOverflow::Ellipsis,
                                        font_size: 13,
                                        text_color: ${ app.pick_color(app.rev(), if row.item.disabled { theme::INK3 } else { theme::INK }) },
                                        paragraph: ParagraphStyle::label_start()
                                    )
                                    if row.item.checked {
                                        glyph(icons::ICON_CHECK, theme::INK2, 12)
                                    }
                                } on HoverChanged(menu_hover_event::callback(app.clone(), row.index, true))
                                  on Tap(menu_click_event::callback(app.clone(), row.index, true))
                            }
                        }
                    }
                } on Tap { }
            }
        } on Tap { app.close_menu(); }
    }
}

#[compose]
pub fn link_menu_overlay(app: model!(MiruiApp)) -> Entity {
    ui! {
        View (
            position: Position::Absolute,
            left: 0,
            top: 0,
            frame: Dimension::FULL
        ) {
            Column (
                position: Position::Absolute,
                left: ${ app.link_position().0 },
                top: ${ app.link_position().1 },
                width: 236,
                height: ${ app.link_panel_height() },
                padding: 6,
                enter: mirui::anim::Transition::tween(120, &mirui::anim::ease::OUT_CUBIC).slide_px(0, 4).fade(),
                bg_color: theme::MENU_BG,
                border: (theme::HAIRLINE_STRONG, 1),
                border_radius: ${ app.menu_radius() }
            ) {
                walk ${ { app.rev(); app.link_entries() } } with entry by entry.1.key {
                    if entry.1.separator {
                        View (height: 9, align: AlignItems::Center) {
                            View (height: 1, width: Dimension::FULL, bg_color: theme::HAIRLINE)
                        }
                    } else {
                        Row (
                            height: 30,
                            padding: (8, 0),
                            gap: 8,
                            align: AlignItems::Center,
                            border_radius: ${ app.menu_item_radius() },
                            bg_color: ${ app.pick_color(app.rev(), if app.link_hover_index() == entry.0 { theme::MENU_HOVER } else { theme::CLEAR }) }
                        ) {
                            Text (
                                text: entry.1.label,
                                grow: 1,
                                overflow: TextOverflow::Ellipsis,
                                font_size: 13,
                                text_color: theme::INK,
                                paragraph: ParagraphStyle::label_start()
                            )
                            if entry.1.checked {
                                glyph(icons::ICON_CHECK, theme::INK2, 12)
                            }
                        } on HoverChanged(link_hover_event::callback(app.clone(), entry.0))
                          on Tap {
                            app.link_menu_click(entry.0 as usize);
                        }
                    }
                }
            } on Tap { }
        } on Tap { app.close_link_menu(); }
    }
}

#[compose]
pub fn dialog_overlay(app: model!(MiruiApp)) -> Entity {
    ui! {
        View (
            position: Position::Absolute,
            left: 0,
            top: 0,
            frame: Dimension::FULL,
            bg_color: theme::SCRIM,
            align: AlignItems::Center,
            justify: JustifyContent::Center
        ) {
            Column (
                width: 420,
                padding: 18,
                gap: 12,
                enter: mirui::anim::Transition::tween(150, &mirui::anim::ease::OUT_CUBIC).scale(Fixed::from_f32(0.98)).fade(),
                bg_color: theme::LAYER_STRONG,
                border: (theme::HAIRLINE_STRONG, 1),
                border_radius: ${ app.panel_radius() }
            ) {
                Row (align: AlignItems::Center, gap: 10) {
                    View (
                        frame: 30,
                        border_radius: ${ app.icon_radius() },
                        bg_color: theme::SURFACE2,
                        border: (theme::HAIRLINE, 1),
                        align: AlignItems::Center,
                        justify: JustifyContent::Center
                    ) {
                        if ${ app.dialog_danger() } {
                            glyph(icons::ICON_TRIANGLE_ALERT, theme::URGENT, 16)
                        } else {
                            glyph(icons::ICON_GIT_FORK, theme::INK2, 16)
                        }
                    }
                    Text (
                        text: ${ app.dialog_title() },
                        grow: 1,
                        font_size: ${ app.dialog_title_px() },
                        text_color: theme::INK,
                        paragraph: ParagraphStyle::label_start()
                    )
                }
                Text (
                    text: ${ app.dialog_body() },
                    font_size: ${ fs(app.font_scale(), 13.0) },
                    line_height: 20,
                    text_color: theme::INK2,
                    paragraph: ParagraphStyle::new()
                )
                Row (justify: JustifyContent::FlexEnd, gap: 8) {
                    Button (
                        style: crate::ui::widgets::BUTTON,
                        border_color: ${ app.pick_color(app.rev(), if app.glass() { theme::GLASS_RIM_BOTTOM } else { theme::CLEAR }) },
                        border_width: 1,
                        border_radius: ${ app.control_radius() },
                        normal_color: ${ app.pick_color(app.rev(), if app.glass() { theme::SURFACE2 } else { theme::CONTROL }) },
                        pressed_color: theme::PRESS,
                        text_color: theme::INK,
                        font_size: ${ fs(app.font_scale(), 13.0) }
                    ) {
                        Text ("取消", paragraph: ParagraphStyle::label())
                    } on Tap { app.close_dialog(); }
                    Button (
                        style: crate::ui::widgets::BUTTON,
                        border_radius: ${ app.control_radius() },
                        normal_color: ${ app.pick_color(app.rev(), if app.dialog_danger() { theme::URGENT } else { theme::ACTION }) },
                        pressed_color: theme::PRESS,
                        text_color: ${ app.pick_color(app.rev(), if app.dialog_danger() { theme::ON_URGENT } else { theme::ON_ACTION }) },
                        font_size: ${ fs(app.font_scale(), 13.0) }
                    ) {
                        Text (
                            text: ${ app.dialog_confirm() },
                            paragraph: ParagraphStyle::label()
                        )
                    } on Tap { app.confirm_dialog(); }
                }
            } on Tap { }
        } on Tap { app.close_dialog(); }
    }
}

#[compose]
pub fn toast_overlay(app: model!(MiruiApp)) -> Entity {
    ui! {
        Row (
            position: Position::Absolute,
            left: ${ app.toast_position().0 },
            top: ${ app.toast_position().1 },
            width: 360,
            height: ${ app.toast_height() },
            padding: 12,
            gap: 8,
            align: AlignItems::FlexStart,
            enter: mirui::anim::Transition::tween(140, &mirui::anim::ease::OUT_CUBIC).slide_px(0, 8).fade(),
            exit: mirui::anim::Transition::tween(120, &mirui::anim::ease::IN_CUBIC).fade(),
            bg_color: theme::TOAST_BG,
            border: (theme::TOAST_BORDER, 1),
            border_radius: ${ app.toast_radius() }
        ) [IgnoreHitTest] {
            View (frame: 16) {
                match ${ { app.rev(); app.toast_code() } } {
                    1 => { Glyph (frame: 16, icon: icons::ICON_CIRCLE_CHECK, text_color: ${ app.pick_color(app.rev(), if app.flat() { theme::ON_PAPER } else { theme::JADE }) }) }
                    2 => { Glyph (frame: 16, icon: icons::ICON_CIRCLE_X, text_color: ${ app.pick_color(app.rev(), theme::EMBER) }) }
                    _ => { Glyph (frame: 16, icon: icons::ICON_INFO, text_color: ${ app.pick_color(app.rev(), if app.flat() { theme::ON_PAPER } else { theme::INK }) }) }
                }
            }
            Text (
                text: ${ app.toast_text() },
                grow: 1,
                font_size: ${ fs(app.font_scale(), 13.0) },
                line_height: 19,
                text_color: theme::TOAST_FG,
                paragraph: ParagraphStyle::new()
            )
        }
    }
}
