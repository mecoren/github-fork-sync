//! 仓库表格：列头、虚拟化行、滚动与空态。

use gfs_model::StatusFilter;
use gfs_settings::Page;
use mirui::input::event::scroll::{ScrollAxis, ScrollConfig, ScrollOffset};
use mirui::prelude::*;
use mirui::ui::IgnoreHitTest;
use mirui::ui::widgets::{ParagraphStyle, TextAlign, TextOverflow};

use crate::app::{
    HEADER_HEIGHT, MiruiApp, ROW_HEIGHT, details_drag_cancel, details_drag_end, details_drag_move,
    details_drag_start, header_drag_cancel, header_drag_end, header_drag_move, header_drag_start,
    header_hover_event, header_pointer_down, header_reorder_cancel, header_reorder_end,
    header_reorder_move, header_reorder_start, header_tap, row_hover_event, row_pointer_down,
    row_select_event, select_all_toggle, toggle_sync_event,
};
use crate::icons;
use crate::icons::Glyph;
use crate::theme;
use crate::ui::details::details_panel;
use crate::ui::widgets::{BUTTON, CLEAR, ICON_BUTTON, fs, glyph};

#[compose]
pub fn table_card(app: model!(MiruiApp)) -> Entity {
    ui! {
        Column (
            grow: 1,
            min_width: 0,
            min_height: 0,
            bg_color: theme::SURFACE1,
            border: (theme::HAIRLINE, 1),
            border_radius: ${ app.panel_radius() },
            clip_children: true
        ) {
            toolbar(app)
            if ${ { app.rev(); !app.active_token() && !app.fixture() } } {
                empty_token_state(app)
            }
            if ${ { app.rev(); (app.active_token() || app.fixture()) && app.loading() } } {
                loading_state(app)
            }
            if ${ { app.rev(); (app.active_token() || app.fixture()) && !app.loading() } } {
                Column (grow: 1, min_height: 0) {
                    table_header(app)
                    View (height: 1, shrink: 0, bg_color: theme::HAIRLINE)
                    if ${ { app.rev(); app.is_empty_view() } } {
                        empty_repo_state(app)
                    } else {
                        table_body(app)
                    }
                }
            }
        }
    }
}

#[compose]
fn empty_token_state(app: model!(MiruiApp)) -> Entity {
    ui! {
        Column (
            grow: 1,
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
                glyph(icons::ICON_KEY_ROUND, theme::INK3, 20)
            }
            Text (
                "还没有可用的 Token",
                font_size: ${ fs(app.font_scale(), 15.0) },
                text_color: theme::INK,
                paragraph: ParagraphStyle::label()
            )
            Text (
                "先添加一个 GitHub Personal Access Token，再加载仓库。",
                max_width: 360,
                font_size: ${ fs(app.font_scale(), 12.5) },
                line_height: 19,
                text_color: theme::INK3,
                text_align: TextAlign::Center,
                paragraph: ParagraphStyle::new()
            )
            Button (
                style: BUTTON,
                border_radius: ${ app.control_radius() },
                normal_color: theme::ACTION,
                pressed_color: theme::ACTION_HOVER,
                text_color: theme::ON_ACTION,
                font_size: ${ fs(app.font_scale(), 13.0) }
            ) {
                Text ("添加 Token", paragraph: ParagraphStyle::label())
            } on Tap { app.set_page(Page::Tokens); }
        }
    }
}

#[compose]
fn empty_repo_state(app: model!(MiruiApp)) -> Entity {
    ui! {
        Column (
            grow: 1,
            align: AlignItems::Center,
            justify: JustifyContent::Center,
            gap: 10,
            padding: 20
        ) {
            View (
                frame: 44,
                border_radius: ${ app.icon_radius() },
                border: (theme::HAIRLINE, 1),
                bg_color: theme::SURFACE2,
                align: AlignItems::Center,
                justify: JustifyContent::Center
            ) {
                glyph(icons::ICON_INBOX, theme::INK3, 20)
            }
            Text (
                "暂无仓库",
                font_size: ${ fs(app.font_scale(), 14.5) },
                text_color: theme::INK,
                paragraph: ParagraphStyle::label()
            )
            Text (
                "选择一个 Token 后加载仓库，或调整搜索与筛选条件。",
                max_width: 360,
                font_size: ${ fs(app.font_scale(), 12.5) },
                line_height: 19,
                text_color: theme::INK3,
                text_align: TextAlign::Center,
                paragraph: ParagraphStyle::new()
            )
        }
    }
}

#[compose]
fn loading_state(app: model!(MiruiApp)) -> Entity {
    ui! {
        Column (
            grow: 1,
            align: AlignItems::Center,
            justify: JustifyContent::Center,
            gap: 8,
            padding: 20
        ) {
            View (frame: 20) {
                glyph(icons::ICON_LOADER_CIRCLE, theme::INK2, 20)
            }
            Text (
                "正在加载仓库…",
                font_size: 14,
                text_color: theme::INK,
                paragraph: ParagraphStyle::label()
            )
            Text (
                "正在从 api.github.com 读取仓库列表与默认分支最新提交。",
                max_width: 420,
                font_size: 12,
                text_color: theme::INK3,
                text_align: TextAlign::Center,
                paragraph: ParagraphStyle::new()
            )
        }
    }
}

#[compose]
fn toolbar(app: model!(MiruiApp)) -> Entity {
    ui! {
        Row (
            height: 48,
            shrink: 0,
            align: AlignItems::Center,
            padding: (10, 0),
            gap: 8
        ) {
            scope_segment(app)
            status_segment(app)
            Spacer ()
            Button (
                style: ICON_BUTTON,
                border_color: ${ app.pick_color(app.rev(), if app.details_shown() { theme::HAIRLINE_STRONG } else { CLEAR }) },
                border_width: 1,
                border_radius: ${ app.control_radius() },
                normal_color: ${ app.pick_color(app.rev(), if app.details_shown() { theme::SURFACE2 } else { theme::SURFACE1 }) },
                pressed_color: theme::PRESS,
                text_color: theme::INK2
            ) {
                glyph(icons::ICON_PANEL_RIGHT, theme::INK2, 15)
            } on Tap { app.toggle_details(); }
        }
    }
}

#[compose]
fn scope_segment(app: model!(MiruiApp)) -> Entity {
    ui! {
        Row (
            height: 28,
            padding: 2,
            gap: 2,
            align: AlignItems::Center,
            bg_color: theme::CHOICE_TRACK,
            border: (theme::HAIRLINE, 1),
            border_radius: ${ app.control_radius() }
        ) {
            Button (
                height: 24,
                padding: (8, 0),
                gap: 5,
                border_radius: ${ app.control_radius() },
                normal_color: ${ app.pick_color(app.rev(), if app.only_forks() { theme::CHOICE_PILL } else { CLEAR }) },
                pressed_color: theme::PRESS,
                text_color: ${ app.pick_color(app.rev(), if app.only_forks() { theme::CHOICE_PILL_TEXT } else { theme::CHOICE_TEXT }) },
                font_size: 12
            ) {
                Glyph (frame: 13, icon: icons::ICON_GIT_FORK, text_color: ${ app.pick_color(app.rev(), if app.only_forks() { theme::CHOICE_PILL_TEXT } else { theme::CHOICE_TEXT }) })
                Text ("Fork", paragraph: ParagraphStyle::label())
            } on Tap { app.set_only_forks(true); }
            Button (
                height: 24,
                padding: (8, 0),
                gap: 5,
                border_radius: ${ app.control_radius() },
                normal_color: ${ app.pick_color(app.rev(), if !app.only_forks() { theme::CHOICE_PILL } else { CLEAR }) },
                pressed_color: theme::PRESS,
                text_color: ${ app.pick_color(app.rev(), if !app.only_forks() { theme::CHOICE_PILL_TEXT } else { theme::CHOICE_TEXT }) },
                font_size: 12
            ) {
                Glyph (frame: 13, icon: icons::ICON_LIST, text_color: ${ app.pick_color(app.rev(), if !app.only_forks() { theme::CHOICE_PILL_TEXT } else { theme::CHOICE_TEXT }) })
                Text ("全部", paragraph: ParagraphStyle::label())
            } on Tap { app.set_only_forks(false); }
        }
    }
}

#[compose]
fn status_segment(app: model!(MiruiApp)) -> Entity {
    ui! {
        Row (
            height: 28,
            padding: 2,
            gap: 2,
            align: AlignItems::Center,
            bg_color: theme::CHOICE_TRACK,
            border: (theme::HAIRLINE, 1),
            border_radius: ${ app.control_radius() }
        ) {
            status_segment_item(app, StatusFilter::All, icons::ICON_LIST)
            status_segment_item(app, StatusFilter::Behind, icons::ICON_ARROW_DOWN)
            status_segment_item(app, StatusFilter::Ahead, icons::ICON_CIRCLE_ARROW_UP)
            status_segment_item(app, StatusFilter::Latest, icons::ICON_CIRCLE_CHECK)
            status_segment_item(app, StatusFilter::Problem, icons::ICON_CIRCLE_ALERT)
        }
    }
}

#[compose]
fn status_segment_item(app: model!(MiruiApp), filter: StatusFilter, icon: i32) -> Entity {
    ui! {
        Button (
            height: 24,
            padding: (7, 0),
            gap: 5,
            border_radius: ${ app.control_radius() },
            normal_color: ${ app.pick_color(app.rev(), if app.filter() == filter { theme::CHOICE_PILL } else { CLEAR }) },
            pressed_color: theme::PRESS,
            text_color: ${ app.pick_color(app.rev(), if app.filter() == filter { theme::CHOICE_PILL_TEXT } else { theme::CHOICE_TEXT }) },
            font_size: 12
        ) {
            Glyph (frame: 13, icon: icon, text_color: ${ app.pick_color(app.rev(), if app.filter() == filter { theme::CHOICE_PILL_TEXT } else { theme::CHOICE_TEXT }) })
            if ${ app.table_show_text() } {
                Text (filter.label(), paragraph: ParagraphStyle::label())
            }
            if ${ app.table_show_counts() } {
                Text (
                    text: ${ { app.rev(); format!("{}", app.counts().get(filter)) } },
                    font_size: 11,
                    text_color: ${ app.pick_color(app.rev(), if app.filter() == filter { theme::CHOICE_PILL_TEXT } else { theme::INK3 }) },
                    paragraph: ParagraphStyle::label()
                )
            }
        } on Tap { app.set_filter(filter); }
    }
}

#[compose]
fn table_header(app: model!(MiruiApp)) -> Entity {
    ui! {
        View (
            height: HEADER_HEIGHT,
            shrink: 0,
            clip_children: true,
            bg_color: theme::SURFACE1
        ) {
            Row (
                position: Position::Absolute,
                left: ${ Dimension::px(-app.scroll_x()) },
                top: 0,
                height: HEADER_HEIGHT,
                width: ${ Dimension::px(app.total_columns_width()) },
                align: AlignItems::Center
            ) {
                walk ${ { app.rev(); app.columns() } } with col by col.key_id {
                    match col.key.as_str() {
                        "select" => {
                        Row (
                            width: ${ Dimension::px(col.width) },
                            height: HEADER_HEIGHT,
                            shrink: 0,
                            align: AlignItems::Center,
                            justify: JustifyContent::Center
                        ) {
                            View (
                                frame: 16,
                                border_radius: 4,
                                border_color: ${ app.pick_color(app.rev(), if app.all_visible_selected() || app.some_visible_selected() { theme::ACTION } else { theme::HAIRLINE_STRONG }) },
                                border_width: 1,
                                bg_color: ${ app.pick_color(app.rev(), if app.all_visible_selected() || app.some_visible_selected() { theme::ACTION } else { theme::CLEAR }) },
                                align: AlignItems::Center,
                                justify: JustifyContent::Center
                            ) {
                                if ${ { app.rev(); app.all_visible_selected() } } {
                                    glyph(icons::ICON_CHECK, theme::ON_ACTION, 11)
                                }
                                if ${ { app.rev(); !app.all_visible_selected() && app.some_visible_selected() } } {
                                    View (width: 8, height: 2, border_radius: 1, bg_color: theme::ON_ACTION)
                                }
                            }
                        } on Tap(select_all_toggle::callback(app.clone()))
                        }
                        _ => {
                        Row (
                            width: ${ Dimension::px(col.width) },
                            height: HEADER_HEIGHT,
                            shrink: 0,
                            align: AlignItems::Center
                        ) {
                            Row (
                                grow: 1,
                                min_width: 0,
                                height: Dimension::FULL,
                                padding: (10, 0),
                                align: AlignItems::Center,
                                justify: JustifyContent::FlexStart
                            ) {
                                Column (
                                    grow: 1,
                                    min_width: 0,
                                    gap: 2,
                                    align: AlignItems::FlexStart
                                ) {
                                    Row (align: AlignItems::Center, gap: 3) {
                                        Text (
                                            col.label,
                                            font_size: ${ fs(app.font_scale(), 12.0) },
                                            text_color: ${ app.pick_color(app.rev(), if col.sort.is_some() { theme::INK } else { theme::INK3 }) },
                                            paragraph: ParagraphStyle::label_start()
                                        )
                                        if col.sort.is_some() {
                                            if ${ col.sort == Some(true) } {
                                                glyph(icons::ICON_CHEVRON_DOWN, theme::INK3, 12)
                                            } else {
                                                glyph(icons::ICON_CHEVRON_UP, theme::INK3, 12)
                                            }
                                        }
                                    }
                                    if !col.summary.is_empty() {
                                        Text (
                                            text: col.summary,
                                            max_width: ${ Dimension::px((col.width - 20).max(20)) },
                                            overflow: TextOverflow::Ellipsis,
                                            font_size: 11,
                                            text_color: theme::INK3,
                                            paragraph: ParagraphStyle::label_start()
                                        )
                                    }
                                }
                            } on Tap(header_tap::callback(app.clone(), col.index as i32))
                              on PointerDown(header_pointer_down::callback(app.clone(), col.index as i32))
                              on DragStart(header_reorder_start::callback(app.clone(), col.index as i32, col.movable))
                              on DragMove(header_reorder_move::callback(app.clone()))
                              on DragEnd(header_reorder_end::callback(app.clone()))
                              on DragCancel(header_reorder_cancel::callback(app.clone()))
                            Row (
                                width: 5,
                                height: Dimension::FULL,
                                shrink: 0,
                                align: AlignItems::Center,
                                justify: JustifyContent::Center
                            ) {
                                View (
                                    width: 2,
                                    height: 34,
                                    border_radius: 1,
                                    bg_color: ${ if app.hover_edge() == col.index as i32 || app.drag_col() == col.index as i32 { theme::ACCENT } else { CLEAR } }
                                )
                            } on HoverChanged(header_hover_event::callback(app.clone(), col.index as i32))
                              on DragStart(header_drag_start::callback(app.clone(), col.index as i32, col.width))
                              on DragMove(header_drag_move::callback(app.clone()))
                              on DragEnd(header_drag_end::callback(app.clone()))
                              on DragCancel(header_drag_cancel::callback(app.clone()))
                              on Tap { false }
                              on Tap(2) { app.fit_column_at(col.index as i32); true }
                        }
                        }
                    }
                }
            }
            if ${ { app.rev(); app.reorder_line_x() >= 0 } } {
                View (
                    position: Position::Absolute,
                    left: ${ app.reorder_line_x() - app.scroll_x() },
                    top: 6,
                    width: 2,
                    height: 40,
                    border_radius: 1,
                    bg_color: theme::ACCENT
                )
            }
        }
    }
}

#[compose]
fn table_body(app: model!(MiruiApp)) -> Entity {
    ui! {
        Stack (grow: 1, min_height: 0, clip_children: true) {
        View (
            id: "table-scroll",
            frame: Dimension::FULL,
            clip_children: true
        ) [
            ScrollOffset { x: Fixed::ZERO, y: Fixed::ZERO },
            ScrollConfig {
                direction: ScrollAxis::Both,
                elastic: false,
                content_height: Fixed::ZERO,
                content_width: Fixed::ZERO,
                transition: None,
            },
        ] {
            Stack (
                width: ${ Dimension::px(app.total_columns_width().max(1)) },
                height: ${ Dimension::px(app.table_content_height().max(1)) }
            ) {
                walk ${ { app.rev(); app.table_rows() } } with row by row.key {
                    Row (
                        position: Position::Absolute,
                        left: 0,
                        top: row.index as i32 * ROW_HEIGHT,
                        width: ${ Dimension::px(app.total_columns_width().max(1)) },
                        height: ROW_HEIGHT,
                        align: AlignItems::Center,
                        bg_color: ${ if row.active { app.accent_soft() } else if row.selected || app.hover_row() == Some(row.id) { app.hover_color() } else { Color::rgba(0, 0, 0, 0) } }
                    ) {
                        View (
                            left: 0,
                            top: 10,
                            width: 2,
                            height: 10,
                            border_radius: 1,
                            bg_color: ${ if row.active { theme::ACCENT } else { CLEAR } }
                        )
                        walk ${ app.columns() } with col {
                            match col.key.as_str() {
                                "select" => {
                                    Row (
                                        width: ${ Dimension::px(col.width) },
                                        height: ROW_HEIGHT,
                                        shrink: 0,
                                        align: AlignItems::Center,
                                        justify: JustifyContent::Center
                                    ) {
                                        Checkbox (
                                            frame: 16,
                                            border_radius: 4,
                                            checked: row.selected,
                                            checked_color: theme::ACTION,
                                            unchecked_color: ${ if row.fork { theme::CONTROL } else { theme::HAIRLINE } }
                                        ) on Toggled(toggle_sync_event::callback(app.clone(), row.id, row.fork))
                                    }
                                }
                                _ => {
                                    Row (
                                        width: ${ Dimension::px(col.width) },
                                        height: ROW_HEIGHT,
                                        shrink: 0,
                                        clip_children: true,
                                        padding: (10, 0),
                                        gap: 8,
                                        align: AlignItems::Center,
                                        justify: JustifyContent::FlexStart
                                    ) {
                                        cell_content(app.clone(), row.clone(), col.key.clone(), col.width)
                                    } on PointerDown(row_pointer_down::callback(app.clone(), row.index, col.index as i32))
                                }
                            }
                        }
                    } on Tap(row_select_event::callback(app.clone(), row.id))
                      on PointerDown(row_pointer_down::callback(app.clone(), row.index, -1))
                      on HoverChanged(row_hover_event::callback(app.clone(), row.id))
                }
            }
        } on ScrollChanged {
            app.on_table_scroll(event.new.y.to_f32(), event.new.x.to_f32());
        } on SizeChanged {
            app.on_table_viewport(event.new.width.to_f32(), event.new.height.to_f32());
        }
        if ${ { app.rev(); app.table_scrollable_x() } } {
            View (
                position: Position::Absolute,
                left: 4 + app.h_scroll_thumb_x(),
                top: ${ app.table_view_h() - 7 },
                width: app.h_scroll_thumb_w(),
                height: 4,
                border_radius: 2,
                bg_color: theme::SCROLL_THUMB
            ) [IgnoreHitTest]
        }
        if ${ { app.rev(); app.table_scrollable_y() } } {
            View (
                position: Position::Absolute,
                left: ${ app.table_view_w() - 7 },
                top: app.v_scroll_thumb_y(),
                width: 4,
                height: app.v_scroll_thumb_h(),
                border_radius: 2,
                bg_color: theme::SCROLL_THUMB
            ) [IgnoreHitTest]
        }
        }
    }
}

#[compose]
fn cell_content(
    app: model!(MiruiApp),
    row: crate::app::RowView,
    key: String,
    width: i32,
) -> Entity {
    if key == "name" {
        let name = row.name.to_string();
        let owner = row.owner.to_string();
        return ui! {
            Row (grow: 1, min_width: 0, align: AlignItems::Center, gap: 8) {
                if ${ row.fork } {
                    glyph(icons::ICON_GIT_FORK, theme::INK2, 14)
                } else {
                    glyph(icons::ICON_BOOK, theme::INK3, 14)
                }
                Column (grow: 1, min_width: 0, gap: 1) {
                    Text (
                        text: name,
                        width: Dimension::FULL,
                        overflow: TextOverflow::Ellipsis,
                        font_size: ${ fs(app.font_scale(), 13.0) },
                        text_color: theme::INK,
                        paragraph: ParagraphStyle::label_start()
                    )
                    Text (
                        text: owner,
                        width: Dimension::FULL,
                        overflow: TextOverflow::Ellipsis,
                        font_size: ${ fs(app.font_scale(), 11.0) },
                        text_color: theme::INK3,
                        paragraph: ParagraphStyle::label_start()
                    )
                }
            }
        };
    }
    if key == "status" {
        let status_text = row.status_text.to_string();
        let status_kind = row.status_kind;
        return ui! {
            Row (width: Dimension::FULL, align: AlignItems::Center, gap: 6, justify: JustifyContent::FlexEnd) {
                match ${ { app.rev(); crate::ui::widgets::status_code(status_kind) } } {
                    2 => { glyph(icons::ICON_ARROW_DOWN, theme::WARN, 13) }
                    3 => { glyph(icons::ICON_CIRCLE_ARROW_UP, theme::INK2, 13) }
                    4 => { glyph(icons::ICON_CIRCLE_CHECK, theme::OK, 13) }
                    5 => { glyph(icons::ICON_CIRCLE_CHECK, theme::OK, 13) }
                    6 => { glyph(icons::ICON_CIRCLE_ALERT, theme::URGENT, 13) }
                    1 => { glyph(icons::ICON_LOADER_CIRCLE, theme::INK2, 13) }
                    _ => { glyph(icons::ICON_CIRCLE, theme::INK3, 13) }
                }
                Text (
                    text: status_text,
                    max_width: ${ Dimension::px((width - 42).max(24)) },
                    overflow: TextOverflow::Ellipsis,
                    font_size: ${ fs(app.font_scale(), 12.5) },
                    text_color: theme::INK2,
                    paragraph: ParagraphStyle::label_end()
                )
            }
        };
    }
    if key == "updated" {
        let updated = row.updated.to_string();
        return ui! {
            Text (
                text: updated,
                width: Dimension::FULL,
                overflow: TextOverflow::Ellipsis,
                font_size: ${ fs(app.font_scale(), 12.5) },
                text_color: theme::INK2,
                paragraph: ParagraphStyle::label_end()
            )
        };
    }
    if key == "description" {
        let has_description = !row.description.is_empty();
        let description = if has_description {
            row.description.to_string()
        } else {
            "—".to_string()
        };
        return ui! {
            Text (
                text: description,
                width: Dimension::FULL,
                overflow: TextOverflow::Ellipsis,
                font_size: ${ fs(app.font_scale(), 13.0) },
                text_color: ${ app.pick_color(app.rev(), if has_description { theme::INK2 } else { theme::INK3 }) },
                paragraph: ParagraphStyle::label_start()
            )
        };
    }
    let has_homepage = row.homepage.is_some();
    let homepage = row
        .homepage
        .as_ref()
        .map(|value| value.to_string())
        .unwrap_or_else(|| "—".to_string());
    let homepage_url = row.homepage_url.as_ref().map(|value| value.to_string());
    let homepage_url_tap = homepage_url.clone();
    let homepage_url_menu = homepage_url.clone();
    ui! {
        Row (grow: 1, min_width: 0, height: ROW_HEIGHT, align: AlignItems::Center) {
            Text (
                text: homepage,
                width: Dimension::FULL,
                overflow: TextOverflow::Ellipsis,
                font_size: ${ fs(app.font_scale(), 13.0) },
                text_color: ${ app.pick_color(app.rev(), if has_homepage { theme::ACCENT_INK } else { theme::INK3 }) },
                paragraph: ParagraphStyle::label_start()
            )
        } on Tap {
            if let Some(url) = homepage_url_tap.clone() {
                app.open_url(&url);
                true
            } else {
                false
            }
        } on PointerDown {
            if event.button == PointerButton::Secondary {
                if let Some(url) = homepage_url_menu.clone() {
                    app.open_link_choices(url, event.x.to_int(), event.y.to_int());
                    true
                } else {
                    false
                }
            } else {
                false
            }
        }
    }
}

/// 表格主体 + 可拖动分隔条 + 详情栏。
#[compose]
pub fn table_with_details(app: model!(MiruiApp)) -> Entity {
    ui! {
        Row (grow: 1, min_height: 0, min_width: 0) {
            table_card(app)
            if ${ app.details_shown() } {
                Row (
                    width: 12,
                    height: Dimension::FULL,
                    shrink: 0,
                    align: AlignItems::Center,
                    justify: JustifyContent::Center
                ) on DragStart(details_drag_start::callback(app.clone()))
                  on DragMove(details_drag_move::callback(app.clone()))
                  on DragEnd(details_drag_end::callback(app.clone()))
                  on DragCancel(details_drag_cancel::callback(app.clone()))
                  on Tap { false }
                  on Tap(2) { app.reset_details_width(); true } {
                    View (width: 1, height: Dimension::FULL, bg_color: theme::HAIRLINE)
                }
                View (
                    width: ${ Dimension::px(app.details_width()) },
                    height: Dimension::FULL,
                    shrink: 0,
                    min_width: 0
                ) {
                    details_panel(app)
                }
            }
        }
    }
}
