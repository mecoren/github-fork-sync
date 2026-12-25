//! 详情栏：仓库信息、上游状态与快捷操作。

use mirui::input::event::scroll::{ScrollAxis, ScrollConfig, ScrollOffset};
use mirui::prelude::*;
use mirui::ui::widgets::{ParagraphStyle, TextAlign, TextOverflow};

use crate::app::MiruiApp;
use crate::icons;
use crate::icons::Glyph;
use crate::theme;
use crate::ui::widgets::{BUTTON, CLEAR, fs, glyph};

#[compose]
fn chip(text: prop!(String), icon: i32, font_size: prop!(i32)) -> Entity {
    ui! {
        Row (
            height: 22,
            padding: (7, 0),
            gap: 4,
            align: AlignItems::Center,
            border: (theme::HAIRLINE, 1),
            border_radius: 6,
            bg_color: theme::SURFACE2
        ) {
            if icon >= 0 {
                glyph(icon, theme::INK3, 12)
            }
            Text (
                text: ${ text },
                font_size: ${ font_size },
                text_color: theme::INK2,
                paragraph: ParagraphStyle::label()
            )
        }
    }
}

#[compose]
fn info_row(
    app: model!(MiruiApp),
    label: &'static str,
    value: prop!(String),
    emphasis: bool,
) -> Entity {
    ui! {
        Row (align: AlignItems::FlexStart, gap: 10) {
            Text (
                label,
                width: 76,
                shrink: 0,
                font_size: 12,
                text_color: theme::INK3,
                paragraph: ParagraphStyle::label_start()
            )
            Text (
                text: ${ value },
                grow: 1,
                font_size: 13,
                line_height: 19,
                text_color: ${ app.pick_color(app.rev(), if emphasis { theme::INK } else { theme::INK2 }) },
                paragraph: ParagraphStyle::new()
            )
        }
    }
}

#[compose]
pub fn details_panel(app: model!(MiruiApp)) -> Entity {
    ui! {
        Column (
            frame: Dimension::FULL,
            bg_color: theme::SURFACE1,
            border: (theme::HAIRLINE, 1),
            border_radius: ${ app.panel_radius() },
            clip_children: true
        ) {
            if ${ { app.rev(); !app.detail_present() } } {
                Column (
                    frame: Dimension::FULL,
                    align: AlignItems::Center,
                    justify: JustifyContent::Center,
                    gap: 10,
                    padding: 20
                ) {
                    View (
                        frame: 46,
                        border_radius: 999,
                        border: (theme::HAIRLINE, 1),
                        bg_color: theme::SURFACE2,
                        align: AlignItems::Center,
                        justify: JustifyContent::Center
                    ) {
                        glyph(icons::ICON_INBOX, theme::INK3, 20)
                    }
                    Text (
                        "选择仓库",
                        font_size: ${ fs(app.font_scale(), 16.0) },
                        text_color: theme::INK,
                        paragraph: ParagraphStyle::label()
                    )
                    Text (
                        "单击列表中的仓库查看详细信息、上游状态与操作。",
                        max_width: 240,
                        font_size: ${ fs(app.font_scale(), 12.0) },
                        line_height: 18,
                        text_color: theme::INK2,
                        text_align: TextAlign::Center,
                        paragraph: ParagraphStyle::new()
                    )
                }
            } else {
                Column (frame: Dimension::FULL, min_height: 0) {
                    Row (padding: (16, 14), gap: 10, align: AlignItems::FlexStart) {
                        View (
                            frame: 30,
                            shrink: 0,
                            border_radius: ${ app.icon_radius() },
                            border: (theme::HAIRLINE, 1),
                            bg_color: theme::SURFACE2,
                            align: AlignItems::Center,
                            justify: JustifyContent::Center
                        ) {
                            if ${ app.detail_fork() } {
                                glyph(icons::ICON_GIT_FORK, theme::INK2, 15)
                            } else {
                                glyph(icons::ICON_BOOK, theme::INK2, 15)
                            }
                        }
                        Column (grow: 1, min_width: 0, gap: 5) {
                            Row (align: AlignItems::Center, gap: 6) {
                                Text (
                                    text: ${ app.detail_full_name() },
                                    grow: 1,
                                    overflow: TextOverflow::Ellipsis,
                                    font_size: ${ fs(app.font_scale(), 16.0) },
                                    text_color: theme::INK,
                                    paragraph: ParagraphStyle::label_start()
                                )
                                View (
                                    height: 20,
                                    padding: (6, 0),
                                    border: (theme::HAIRLINE, 1),
                                    border_radius: ${ app.chip_radius() },
                                    align: AlignItems::Center
                                ) {
                                    Text (
                                        text: ${ if app.detail_private() { "Private" } else { "Public" } },
                                        font_size: 11,
                                        text_color: theme::INK3,
                                        paragraph: ParagraphStyle::label()
                                    )
                                }
                            }
                            Row (align: AlignItems::Center, gap: 6) {
                                match ${ { app.rev(); app.detail_status_code() } } {
                                    1 => { glyph(icons::ICON_LOADER_CIRCLE, theme::INK2, 13) }
                                    2 => { glyph(icons::ICON_ARROW_DOWN, theme::WARN, 13) }
                                    3 => { glyph(icons::ICON_CIRCLE_ARROW_UP, theme::INK2, 13) }
                                    4 => { glyph(icons::ICON_CIRCLE_CHECK, theme::OK, 13) }
                                    5 => { glyph(icons::ICON_CIRCLE_CHECK, theme::OK, 13) }
                                    6 => { glyph(icons::ICON_CIRCLE_ALERT, theme::URGENT, 13) }
                                    _ => { glyph(icons::ICON_CIRCLE, theme::INK3, 13) }
                                }
                                Text (
                                    text: ${ app.detail_status_text() },
                                    grow: 1,
                                    overflow: TextOverflow::Ellipsis,
                                    font_size: ${ fs(app.font_scale(), 12.5) },
                                    text_color: theme::INK2,
                                    paragraph: ParagraphStyle::label_start()
                                )
                            }
                        }
                        Button (
                            frame: 26,
                            padding: 0,
                            normal_color: CLEAR,
                            pressed_color: theme::PRESS,
                            border_radius: ${ app.control_radius() }
                        ) {
                            glyph(icons::ICON_CHEVRON_RIGHT, theme::INK3, 14)
                        } on Tap { app.close_details(); }
                    }
                    Row (
                        padding: (16, 0),
                        gap: 6,
                        wrap: FlexWrap::Wrap,
                        align: AlignItems::Center
                    ) {
                        chip(${ { app.rev(); if app.detail_private() { "Private".to_string() } else { "Public".to_string() } } }, -1, ${ fs(app.font_scale(), 11.0) })
                        chip(${ { app.rev(); app.detail_default_branch() } }, icons::ICON_GIT_BRANCH, ${ fs(app.font_scale(), 11.0) })
                        chip(${ { app.rev(); app.detail_language() } }, icons::ICON_CODE, ${ fs(app.font_scale(), 11.0) })
                        chip(${ { app.rev(); format!("{} stars", app.detail_stars()) } }, icons::ICON_STAR, ${ fs(app.font_scale(), 11.0) })
                        chip(${ { app.rev(); app.detail_updated_relative() } }, icons::ICON_CLOCK, ${ fs(app.font_scale(), 11.0) })
                    }
                    Text (
                        text: ${ { app.rev(); app.detail_description() } },
                        padding: (16, 10),
                        font_size: ${ fs(app.font_scale(), 13.0) },
                        line_height: 20,
                        text_color: ${ app.pick_color(app.rev(), if app.detail_has_description() { theme::INK2 } else { theme::INK3 }) },
                        paragraph: ParagraphStyle::new()
                    )
                    View (
                        grow: 1,
                        min_height: 0,
                        clip_children: true
                    ) [
                        ScrollOffset { x: Fixed::ZERO, y: Fixed::ZERO },
                        ScrollConfig {
                            direction: ScrollAxis::Vertical,
                            elastic: false,
                            content_height: Fixed::ZERO,
                            content_width: Fixed::ZERO,
                            transition: None,
                        },
                    ] {
                        Column (padding: (16, 10), gap: 14) {
                            Column (gap: 8) {
                                Text ("状态详情", font_size: 11, text_color: theme::INK3, paragraph: ParagraphStyle::label_start())
                                Column (
                                    padding: 12,
                                    gap: 8,
                                    bg_color: theme::SURFACE2,
                                    border: (theme::HAIRLINE, 1),
                                    border_radius: ${ app.control_radius() }
                                ) {
                                    Row (align: AlignItems::Center, gap: 8) {
                                        Text (
                                            text: ${ { app.rev(); app.detail_status_text() } },
                                            grow: 1,
                                            font_size: 13,
                                            text_color: theme::INK,
                                            paragraph: ParagraphStyle::label_start()
                                        )
                                        Text (
                                            text: ${ { app.rev(); app.detail_status_counts() } },
                                            font_size: 12,
                                            text_color: theme::INK3,
                                            paragraph: ParagraphStyle::label_end()
                                        )
                                    }
                                    if ${ { app.rev(); !app.detail_status_detail().is_empty() } } {
                                        Text (
                                            text: ${ { app.rev(); app.detail_status_detail() } },
                                            font_size: 12,
                                            line_height: 18,
                                            text_color: theme::URGENT,
                                            paragraph: ParagraphStyle::new()
                                        )
                                    }
                                    Text (
                                        text: ${ { app.rev(); format!("最新提交：{}（{}）", app.detail_updated_absolute(), app.detail_updated_relative()) } },
                                        font_size: 12,
                                        text_color: theme::INK3,
                                        paragraph: ParagraphStyle::new()
                                    )
                                }
                            }
                            Column (gap: 8) {
                                Text ("仓库信息", font_size: 11, text_color: theme::INK3, paragraph: ParagraphStyle::label_start())
                                Column (gap: 7) {
                                    info_row(app, "完整名称", ${ { app.rev(); app.detail_full_name() } }, false)
                                    info_row(app, "所属用户", ${ { app.rev(); app.detail_owner() } }, false)
                                    info_row(app, "默认分支", ${ { app.rev(); app.detail_default_branch() } }, false)
                                    info_row(app, "上游仓库", ${ { app.rev(); app.detail_parent() } }, false)
                                    info_row(app, "语言", ${ { app.rev(); app.detail_language() } }, false)
                                    info_row(app, "最近提交", ${ { app.rev(); app.detail_updated_absolute() } }, false)
                                    if ${ { app.rev(); !app.detail_upstream_url().is_empty() } } {
                                        Row (align: AlignItems::Center, gap: 6) {
                                            glyph(icons::ICON_SQUARE_ARROW_OUT_UP_RIGHT, theme::ACCENT_INK, 13)
                                            Text (
                                                "打开上游仓库",
                                                font_size: 12,
                                                text_color: theme::ACCENT_INK,
                                                paragraph: ParagraphStyle::label_start()
                                            )
                                        } on Tap { app.detail_open_upstream(); }
                                    }
                                    if ${ { app.rev(); !app.detail_homepage().is_empty() } } {
                                        Row (align: AlignItems::Center, gap: 6) {
                                            glyph(icons::ICON_SQUARE_ARROW_OUT_UP_RIGHT, theme::ACCENT_INK, 13)
                                            Text (
                                                text: ${ { app.rev(); app.detail_homepage() } },
                                                grow: 1,
                                                overflow: TextOverflow::Ellipsis,
                                                font_size: 12,
                                                text_color: theme::ACCENT_INK,
                                                paragraph: ParagraphStyle::label_start()
                                            )
                                        } on Tap { app.detail_open_homepage(); }
                                    }
                                }
                            }
                            Column (gap: 8) {
                                Text ("操作", font_size: 11, text_color: theme::INK3, paragraph: ParagraphStyle::label_start())
                                Row (gap: 8, wrap: FlexWrap::Wrap, align: AlignItems::Center) {
                                    Button (
                                        style: BUTTON,
                                        border_radius: ${ app.control_radius() },
                                        normal_color: theme::CONTROL,
                                        pressed_color: theme::PRESS,
                                        text_color: ${ app.pick_color(app.rev(), if app.checking() || app.syncing() || !app.detail_fork() { theme::INK3 } else { theme::INK }) },
                                        gap: 6,
                                        font_size: 13
                                    ) {
                                        Glyph (frame: 13, icon: icons::ICON_REFRESH_CW, text_color: ${ app.pick_color(app.rev(), if app.checking() || app.syncing() { theme::INK3 } else { theme::INK2 }) })
                                        Text ("检查状态", paragraph: ParagraphStyle::label())
                                    } on Tap {
                                        if !app.checking() && !app.syncing() && app.detail_fork() {
                                            app.detail_check();
                                        }
                                    }
                                    Button (
                                        style: BUTTON,
                                        border_radius: ${ app.control_radius() },
                                        normal_color: ${ app.pick_color(app.rev(), if app.detail_selected() { theme::SURFACE2 } else { theme::CONTROL }) },
                                        pressed_color: theme::PRESS,
                                        text_color: ${ app.pick_color(app.rev(), if !app.detail_fork() { theme::INK3 } else { theme::INK }) },
                                        gap: 6,
                                        font_size: 13
                                    ) {
                                        glyph(icons::ICON_CHECK, theme::INK2, 13)
                                        Text (
                                            text: ${ if app.detail_selected() { "移出同步选择" } else { "加入同步选择" } },
                                            paragraph: ParagraphStyle::label()
                                        )
                                    } on Tap {
                                        if app.detail_fork() {
                                            app.detail_toggle_sync();
                                        }
                                    }
                                    Button (
                                        style: BUTTON,
                                        border_radius: ${ app.control_radius() },
                                        normal_color: theme::ACTION,
                                        pressed_color: theme::ACTION_HOVER,
                                        text_color: theme::ON_ACTION,
                                        gap: 6,
                                        font_size: 13
                                    ) {
                                        glyph(icons::ICON_GIT_FORK, theme::ON_ACTION, 13)
                                        Text ("同步此仓库", paragraph: ParagraphStyle::label())
                                    } on Tap {
                                        if app.detail_fork() && !app.checking() && !app.syncing() {
                                            app.detail_sync();
                                        }
                                    }
                                }
                                Row (gap: 8, wrap: FlexWrap::Wrap, align: AlignItems::Center) {
                                    Button (
                                        style: BUTTON,
                                        border_radius: ${ app.control_radius() },
                                        normal_color: theme::ACTION,
                                        pressed_color: theme::ACTION_HOVER,
                                        text_color: theme::ON_ACTION,
                                        gap: 6,
                                        font_size: 13
                                    ) {
                                        glyph(icons::ICON_SQUARE_ARROW_OUT_UP_RIGHT, theme::ON_ACTION, 13)
                                        Text ("打开浏览器", paragraph: ParagraphStyle::label())
                                    } on Tap { app.detail_open(); }
                                    Button (
                                        style: BUTTON,
                                        border_radius: ${ app.control_radius() },
                                        normal_color: theme::CONTROL,
                                        pressed_color: theme::PRESS,
                                        text_color: theme::INK,
                                        gap: 4,
                                        padding: (8, 0),
                                        font_size: 13
                                    ) {
                                        glyph(icons::ICON_CHEVRON_DOWN, theme::INK3, 12)
                                        Text ("打开方式", paragraph: ParagraphStyle::label())
                                    } on Tap { app.detail_open_menu(event.x.to_int(), event.y.to_int()); }
                                    Button (
                                        style: BUTTON,
                                        border_radius: ${ app.control_radius() },
                                        normal_color: theme::CONTROL,
                                        pressed_color: theme::PRESS,
                                        text_color: theme::INK,
                                        gap: 6,
                                        font_size: 13
                                    ) {
                                        glyph(icons::ICON_COPY, theme::INK2, 13)
                                        Text ("复制详情", paragraph: ParagraphStyle::label())
                                    } on Tap { app.detail_copy(true); }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
