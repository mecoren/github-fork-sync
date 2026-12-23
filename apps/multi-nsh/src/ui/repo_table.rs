//! The repository table: a two-line summary header, fixed select/name
//! columns, 30px rows, column resize and the row/header context menus.

use std::rc::Rc;

use nsh_core::prelude::*;

use crate::store::{Store, column_reorder_target};
use crate::theme::{self, Palette};
use crate::ui::icons::{IconName, icon};
use crate::ui::widgets::{checkbox as ui_checkbox, empty_visual};

const ROW_HEIGHT: f32 = theme::ROW_HEIGHT;
const HEADER_HEIGHT: f32 = theme::HEADER_HEIGHT;

pub fn render(store: Store, palette: Palette) -> View {
    let (columns, total) = {
        let state = store.state.borrow();
        let columns = state.columns();
        let total: f32 = columns.iter().map(|column| column.width).sum();
        (columns, total)
    };
    let columns = Rc::new(columns);
    let header_store = store.clone();
    let header_columns = columns.clone();
    let header = dynamic(move || {
        header_store.revision.get();
        header_view(header_store.clone(), palette, header_columns.clone(), total)
    });
    let list_store = store.clone();
    let list_columns = columns.clone();
    let count_store = store.clone();
    let key_store = store.clone();
    let empty_store = store.clone();
    let offset_store = store.clone();
    let body_wheel_store = store.clone();
    let list = list(
        move || {
            count_store.revision.get();
            count_store.state.borrow().table.len()
        },
        move |at| row(list_store.clone(), palette, list_columns.clone(), at, total),
    )
    .flex_1()
    .min_h(px(0.))
    .estimated_item_size(px(ROW_HEIGHT))
    .scrollbar(true)
    .smooth_wheel(true)
    // 与 GPUI 基准一致：每滚轮行 100/3px，Windows 默认一档 3 行即 100px；
    // 不设置时系统按 16px 行高只滚 48px，滚动明显偏慢。
    .wheel_line_height(px(100. / 3.))
    .element_ref(&store.table_ref)
    // 记录列表当前纵向偏移：表头不是滚动容器，滚轮在表头上时由
    // 表头把档位转发给列表（GPUI 的表格在表头上也能滚）。
    .on_scroll(move |event: &ScrollEvent| offset_store.list_offset.set(event.offset.y.0))
    // 列表自身监听滚轮：滚动视图的监听只观察，不会拦截原生纵向滚动；
    // 但 Shift + 滚轮 / 触控板横向滑动需要手动改成表格横向位移。
    .on_wheel(move |event: &WheelEvent| {
        let (dx, dy) = match event.delta {
            nsh_core::WheelDelta::Points(point) => (point.x.0, point.y.0),
            nsh_core::WheelDelta::Lines(point) => (point.x * 40., point.y * 40.),
        };
        if event.modifiers.shift {
            body_wheel_store.scroll_table_x(dy);
        } else if dx.abs() > 0.01 {
            body_wheel_store.scroll_table_x(dx);
        }
    })
    .keys(move || {
        key_store.revision.get();
        key_store
            .state
            .borrow()
            .table
            .cells
            .iter()
            .map(|cells| cells.id)
            .collect::<Vec<_>>()
    })
    .empty({
        let _ = empty_store.revision.get();
        view()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(10.))
            .child(empty_visual(palette, 1.05))
            .child(
                text("暂无仓库")
                    .font_family(theme::DISPLAY)
                    .font_weight(FontWeight::LIGHT)
                    .text_size(palette.font(20.))
                    .text_color(palette.ink),
            )
            .child(
                text("选择一个 Token 后加载仓库，或调整搜索与筛选条件。")
                    .font_family(theme::SANS)
                    .text_size(palette.font(12.))
                    .text_color(palette.muted),
            )
    });
    let scroll_store = store.clone();
    let wheel_store = store.clone();
    let bar_store = store.clone();
    let hbar = dynamic(move || {
        bar_store.revision.get();
        let (total, width) = {
            let state = bar_store.state.borrow();
            (
                state
                    .columns()
                    .iter()
                    .map(|column| column.width)
                    .sum::<f32>(),
                state.table_width.max(1.),
            )
        };
        if total <= width + 1. {
            return view().absolute().inset(px(0.)).h(px(0.));
        }
        let sole_store = bar_store.clone();
        let move_store = bar_store.clone();
        let thumb_store = bar_store.clone();
        let drag_start = stored(0.0_f32);
        let thumb = (width / total * width).max(24.);
        let max = (total - width).max(1.);
        let track = (width - thumb).max(1.);
        let thumb_width = move || Length::from(px(thumb));
        let thumb_left = move || {
            let offset = thumb_store.table_offset.get().clamp(0., max);
            Length::from(px(offset / max * track))
        };
        view()
            .absolute()
            .left(px(0.))
            .right(px(0.))
            .bottom(px(0.))
            .h(px(12.))
            .cursor(Cursor::ColResize)
            .claim_touches(TouchClaim::on_start())
            .keep_touches(true)
            .on_responder_grant(move |event: &ResponderEvent| {
                let current = sole_store.table_offset.get_untracked().clamp(0., max);
                let thumb_left = current / max * track;
                let x = event.location.x.0;
                let next = if x >= thumb_left && x <= thumb_left + thumb {
                    current
                } else {
                    (((x - thumb / 2.).clamp(0., track)) / track) * max
                };
                drag_start.replace(next);
                sole_store.set_table_offset(next);
            })
            .on_responder_move(move |event: &ResponderEvent| {
                let next =
                    (drag_start.get() + event.gesture.delta.x.0 * max / track).clamp(0., max);
                move_store.set_table_offset(next);
            })
            .child(
                view()
                    .absolute()
                    .bottom(px(3.))
                    .w(thumb_width)
                    .h(px(4.))
                    .rounded(px(2.))
                    .bg(palette.scroll_thumb)
                    .hover(move |s| s.bg(palette.scroll_thumb_hover))
                    .left(thumb_left),
            )
    });
    view()
        .relative()
        .w_full()
        .h_full()
        .min_h(px(0.))
        .flex()
        .flex_col()
        .child(view().child(header).on_wheel(move |event: &WheelEvent| {
            // 行事件保留原始行数，像素事件保留原始点数：横向沿用原有的
            // 每行 40px 折算，竖向按列表的 wheel_line_height（每行 100/3px）
            // 折算，转发给列表后与正文一档滚过的距离一致。
            let (dx, dy, lines_y) = match event.delta {
                nsh_core::WheelDelta::Points(point) => (point.x.0, point.y.0, None),
                nsh_core::WheelDelta::Lines(point) => (point.x * 40., point.y * 40., Some(point.y)),
            };
            if event.modifiers.shift {
                scroll_store.scroll_table_x(dy);
            } else if dx.abs() > 0.01 {
                scroll_store.scroll_table_x(dx);
            } else if dy.abs() > 0.01 {
                // 竖向滚轮转发给列表：表头不是滚动容器，不转发时指针停在
                // 表头上列表就不动（GPUI 的表格在表头上也能滚）。
                let notch = lines_y.map_or(dy, |lines| lines * (100. / 3.));
                let offset = wheel_store.list_offset.get_untracked() + notch;
                wheel_store
                    .table_ref
                    .scroll_to_offset(nsh_core::geometry::Points(offset), false);
            }
        }))
        .child(list)
        .child(hbar)
        .child({
            let drag_store = store.clone();
            let move_store = store.clone();
            let up_store = store.clone();
            when(
                move || drag_store.column_drag.get().is_some(),
                move || {
                    let move_store = move_store.clone();
                    let up_store = up_store.clone();
                    view()
                        .absolute()
                        .inset(px(0.))
                        .bg(Hsla::from(nsh_core::color::rgba(0x00000000)))
                        .cursor(Cursor::ColResize)
                        .on_mouse_move(move |event: &MouseEvent| {
                            move_store.drag_column_resize(event.page_position.x.0)
                        })
                        .on_mouse_up(move |_: &MouseEvent| up_store.end_column_resize())
                },
            )
        })
        .child({
            let cond_store = store.clone();
            let move_store = store.clone();
            let up_store = store.clone();
            let indicator_store = store.clone();
            let columns = columns.clone();
            when(
                move || cond_store.column_reorder.get().is_some(),
                move || {
                    let move_store = move_store.clone();
                    let up_store = up_store.clone();
                    let opacity_store = indicator_store.clone();
                    let left_store = indicator_store.clone();
                    let columns = columns.clone();
                    view()
                        .absolute()
                        .inset(px(0.))
                        .bg(Hsla::from(nsh_core::color::rgba(0x00000000)))
                        .cursor(Cursor::Grabbing)
                        .on_mouse_move(move |event: &MouseEvent| {
                            move_store.drag_column_reorder(
                                event.position.x.0,
                                event.page_position.x.0,
                                event.page_position.y.0,
                            )
                        })
                        .on_mouse_up(move |_: &MouseEvent| up_store.end_column_reorder())
                        .child(
                            view()
                                .absolute()
                                .top(px(4.))
                                .bottom(px(4.))
                                .w(px(2.))
                                .rounded(px(1.))
                                .bg(palette.accent)
                                .opacity(move || {
                                    let Some(drag) = opacity_store.column_reorder.get() else {
                                        return 0.0_f32;
                                    };
                                    if drag.active
                                        && column_reorder_target(drag.from - 2, drag.gap).is_some()
                                    {
                                        1.0
                                    } else {
                                        0.0
                                    }
                                })
                                .left(move || {
                                    let Some(drag) = left_store.column_reorder.get() else {
                                        return DefiniteLength::from(px(0.));
                                    };
                                    let edge: f32 = columns
                                        .iter()
                                        .take(drag.gap + 2)
                                        .map(|column| column.width)
                                        .sum();
                                    let left = edge - left_store.table_offset.get() - 1.;
                                    DefiniteLength::from(px(left.clamp(0., (total - 2.).max(0.))))
                                }),
                        )
                },
            )
        })
}

fn header_view(
    store: Store,
    palette: Palette,
    columns: Rc<Vec<gfs_state::ColumnSpec>>,
    total: f32,
) -> View {
    let (sort, all, some) = {
        let state = store.state.borrow();
        (
            state.sort,
            state.all_visible_selected(),
            state.selected_visible_count() > 0,
        )
    };
    let offset_store = store.clone();
    let mut inner = view()
        .flex()
        .h_full()
        .w(px(total))
        .flex_shrink_0()
        .translate_x(move || DefiniteLength::from(px(-offset_store.table_offset.get())));
    for (index, column) in columns.iter().enumerate() {
        inner = inner.child(header_cell(
            store.clone(),
            &palette,
            column,
            index,
            sort,
            all,
            some,
        ));
    }
    let mut offset = 0.;
    for column in columns.iter() {
        offset += column.width;
        if column.is_select() {
            continue;
        }
        let resize_store = store.clone();
        let fit_store = store.clone();
        let key = column.key.clone();
        let base = column.width;
        inner = inner.child(
            view()
                .absolute()
                .left(px(offset - 2.5))
                .top(px(0.))
                .bottom(px(0.))
                .w(px(5.))
                .cursor(Cursor::ColResize)
                .on_press(move |event: &PressEvent| {
                    if event.clicks >= 2 {
                        fit_store.fit_column(&key);
                    } else {
                        resize_store.begin_column_resize(&key, base, event.page_position.x.0);
                    }
                }),
        );
    }
    view()
        .relative()
        .h(px(HEADER_HEIGHT))
        .w_full()
        .flex_shrink_0()
        .overflow_hidden()
        .child(inner)
        .child(
            view()
                .absolute()
                .left(px(0.))
                .right(px(0.))
                .bottom(px(0.))
                .h(px(1.))
                .bg(palette.stroke),
        )
}

fn header_cell(
    store: Store,
    palette: &Palette,
    column: &gfs_state::ColumnSpec,
    index: usize,
    sort: gfs_model::SortOrder,
    all: bool,
    some: bool,
) -> View {
    let palette = *palette;
    let key = column.key.clone();
    let base = column.width;
    let min = column.min_width;
    let max = column.max_width;
    let width = width_closure(store.clone(), key.clone(), base, min, max);
    if column.is_select() {
        let select_store = store.clone();
        return view()
            .w(px(theme::SELECT_WIDTH))
            .h_full()
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .child(checkbox(&palette, all, !all && some, move || {
                select_store.select_all_visible(!all)
            }));
    }
    let right = matches!(key.as_str(), "status" | "updated");
    let sort_key = gfs_state::sort_key_for(&key);
    let active = sort_key.is_some_and(|key| sort.key == key);
    let summary = match key.as_str() {
        "name" => Some(store.state.borrow().table.name_summary.to_string()),
        "status" => Some(store.state.borrow().table.behind_summary.to_string()),
        "updated" => Some(store.state.borrow().table.updated_summary.to_string()),
        _ => None,
    };
    let label = column.label;
    let description = gfs_state::column_description(&key);
    let _ = description;
    let header_test_id = format!("header:{key}");
    let reorder_store = store.clone();
    let menu_store = store.clone();
    let menu_key = key.clone();
    let mut cell = view()
        .relative()
        .h_full()
        .flex_shrink_0()
        .flex()
        .flex_col()
        .justify_end()
        .gap(px(2.))
        .pt(px(4.))
        .pb(px(6.))
        .px(px(theme::CELL_PADDING))
        .w(width)
        .rounded(px(4.))
        .test_id(&header_test_id)
        .cursor_pointer()
        // 悬浮底色画在单元格自己身上：若用一个铺满整格的命中层盖在
        // 文字上方，悬浮时标题与汇总数字会被整块底色遮住。
        .hover(move |s| s.bg(palette.hover))
        .active(move |s| s.bg(palette.press))
        .on_press_down(move |event: &PressEvent| {
            reorder_store.begin_column_reorder(
                index,
                sort_key,
                event.clicks,
                event.page_position.x.0,
                event.page_position.y.0,
            );
        })
        .on_context_menu(move |event: &ContextMenuEvent| {
            menu_store.open_repo_header_menu(
                &menu_key,
                event.page_position.x.0,
                event.page_position.y.0,
            );
        })
        .when(right, |this| this.items_end());
    if let Some(summary) = summary {
        cell = cell.child(
            text(summary)
                .whitespace_nowrap()
                .font_family(theme::DISPLAY)
                .text_size(palette.font(15.))
                .line_height(px(palette.font(15.).0 * 1.25))
                .text_color(palette.ink),
        );
    }
    let mut label_row = view()
        .flex()
        .items_center()
        .gap(px(2.))
        .whitespace_nowrap()
        .text_size(palette.font(12.))
        .text_color(if active { palette.ink } else { palette.muted })
        .font_weight(FontWeight::NORMAL)
        .child(text(label));
    if active {
        label_row = label_row.child(icon(
            if sort.descending {
                IconName::ChevronDown
            } else {
                IconName::ChevronUp
            },
            11.,
            palette.ink,
        ));
    }
    cell = cell.child(label_row);
    cell
}

fn width_closure(
    store: Store,
    key: String,
    base: f32,
    min: f32,
    max: f32,
) -> impl Fn() -> Length + 'static {
    move || {
        if let Some((drag_key, width)) = store.column_drag.get()
            && drag_key == key
        {
            return Length::from(px(width.clamp(min, max)));
        }
        Length::from(px(base))
    }
}

fn row(
    store: Store,
    palette: Palette,
    columns: Rc<Vec<gfs_state::ColumnSpec>>,
    at: Position,
    total: f32,
) -> View {
    let row_store = store.clone();
    let menu_store = store.clone();
    let bg_store = store.clone();
    let mut row = view()
        .relative()
        .h(px(ROW_HEIGHT))
        .w_full()
        .flex_shrink_0()
        .flex()
        .items_center()
        .overflow_hidden()
        .rounded(px(4.))
        .bg(move || {
            let index = at.index();
            bg_store.revision.get();
            let state = bg_store.state.borrow();
            let Some(cells) = state.table.cells.get(index) else {
                return Hsla::from(nsh_core::color::rgba(0x00000000));
            };
            if state.detail_id == Some(cells.id) {
                palette.accent.opacity(0.15)
            } else if state.is_sync_selected(cells.id) {
                palette.hover
            } else {
                Hsla::from(nsh_core::color::rgba(0x00000000))
            }
        })
        // GPUI 基准的行没有悬浮底色：nsh 的悬停高亮会在 30px 行内盖住
        // 仓库标题，视觉上像文字被吞掉；行状态只用选中/同步选中两种底色。
        .on_press(move |_: &PressEvent| {
            if row_store.take_row_click_suppressed() {
                return;
            }
            let index = at.index();
            let id = {
                let state = row_store.state.borrow();
                state.table.cells.get(index).map(|cells| cells.id)
            };
            if let Some(id) = id {
                row_store.mutate(|state| state.select_detail(id));
            }
        })
        .on_context_menu(move |event: &ContextMenuEvent| {
            menu_store.open_repo_row_menu(
                at.index(),
                None,
                event.page_position.x.0,
                event.page_position.y.0,
            );
        });
    let indicator_store = store.clone();
    row = row.child(
        view()
            .absolute()
            .left(px(0.))
            .top(px(8.))
            .bottom(px(8.))
            .w(px(3.))
            .rounded(px(2.))
            .bg(palette.accent)
            .opacity(move || {
                indicator_store.revision.get();
                let index = at.index();
                let state = indicator_store.state.borrow();
                if state
                    .table
                    .cells
                    .get(index)
                    .is_some_and(|cells| state.detail_id == Some(cells.id))
                {
                    1.0_f32
                } else {
                    0.0_f32
                }
            }),
    );
    let offset_store = store.clone();
    let mut inner = view()
        .flex()
        .items_center()
        .h_full()
        .w(px(total))
        .flex_shrink_0()
        .translate_x(move || DefiniteLength::from(px(-offset_store.table_offset.get())));
    for column in columns.iter() {
        inner = inner.child(row_cell(store.clone(), &palette, column, at));
    }
    row.child(inner)
}

fn row_cell(store: Store, palette: &Palette, column: &gfs_state::ColumnSpec, at: Position) -> View {
    let palette = *palette;
    let key = column.key.clone();
    let width = width_closure(
        store.clone(),
        key.clone(),
        column.width,
        column.min_width,
        column.max_width,
    );
    if column.is_select() {
        let select_store = store.clone();
        let cell = view()
            .w(px(theme::SELECT_WIDTH))
            .h_full()
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .child(checkbox_for_row(store.clone(), palette, at, move || {
                select_store.suppress_row_click.set(true);
                let index = at.index();
                let (id, checked) = {
                    let state = select_store.state.borrow();
                    let Some(cells) = state.table.cells.get(index) else {
                        return;
                    };
                    (cells.id, state.is_sync_selected(cells.id))
                };
                select_store.mutate(|state| state.set_sync_selected(id, !checked));
            }));
        return cell;
    }
    let content = match key.as_str() {
        "name" => name_cell(store.clone(), &palette, at),
        "status" => status_cell(store.clone(), palette, at),
        "updated" => updated_cell(store.clone(), &palette, at),
        "description" => description_cell(store.clone(), palette, at),
        "homepage" => homepage_cell(store.clone(), palette, at),
        _ => view(),
    };
    view()
        .w(width)
        .h_full()
        .flex_shrink_0()
        .flex()
        .items_center()
        .px(px(theme::CELL_PADDING))
        .min_w(px(0.))
        .on_context_menu(move |event: &ContextMenuEvent| {
            let index = at.index();
            store.open_repo_row_menu(
                index,
                Some(key.clone()),
                event.page_position.x.0,
                event.page_position.y.0,
            );
        })
        .child(content)
}

fn checkbox(
    palette: &Palette,
    checked: bool,
    indeterminate: bool,
    on_click: impl Fn() + 'static,
) -> impl IntoElement {
    ui_checkbox(
        *palette,
        move || checked,
        move || indeterminate,
        move |_| on_click(),
    )
}

fn checkbox_for_row(
    store: Store,
    palette: Palette,
    at: Position,
    on_click: impl Fn() + 'static,
) -> impl IntoElement {
    let checked_store = store.clone();
    let checked = move || {
        checked_store.revision.get();
        let index = at.index();
        let state = checked_store.state.borrow();
        state
            .table
            .cells
            .get(index)
            .is_some_and(|cells| state.is_sync_selected(cells.id))
    };
    ui_checkbox(palette, checked, move || false, move |_| on_click())
}

fn name_cell(store: Store, palette: &Palette, at: Position) -> View {
    let icon_store = store.clone();
    let fork = move || {
        icon_store.revision.get();
        let index = at.index();
        icon_store
            .state
            .borrow()
            .table
            .cells
            .get(index)
            .is_some_and(|cells| cells.fork)
    };
    let name_store = store.clone();
    let owner_store = store.clone();
    let fork_icon = fork.clone();
    let fork_icon_2 = fork.clone();
    view()
        .flex()
        .items_center()
        .gap(px(8.))
        .child(
            view()
                .relative()
                .w(px(16.))
                .h(px(16.))
                .flex_shrink_0()
                .child(
                    view()
                        .absolute()
                        .inset(px(0.))
                        .opacity(move || if fork_icon() { 1.0_f32 } else { 0.0_f32 })
                        .child(icon(IconName::Fork, 15., palette.ink)),
                )
                .child(
                    view()
                        .absolute()
                        .inset(px(0.))
                        .opacity(move || if fork_icon_2() { 0.0_f32 } else { 1.0_f32 })
                        .child(icon(IconName::Repos, 15., palette.faint)),
                ),
        )
        .child(
            view()
                .min_w(px(0.))
                .flex()
                .items_center()
                .gap(px(6.))
                .child(
                    text(move || {
                        name_store.revision.get();
                        let index = at.index();
                        name_store
                            .state
                            .borrow()
                            .table
                            .cells
                            .get(index)
                            .map(|cells| cells.name.to_string())
                            .unwrap_or_default()
                    })
                    .min_w(px(0.))
                    .overflow_hidden()
                    .truncate()
                    .text_size(palette.font(13.))
                    .text_color(palette.ink),
                )
                .child(
                    text(move || {
                        owner_store.revision.get();
                        let index = at.index();
                        owner_store
                            .state
                            .borrow()
                            .table
                            .cells
                            .get(index)
                            .map(|cells| cells.owner.to_string())
                            .unwrap_or_default()
                    })
                    .flex_shrink_0()
                    .max_w(px(180.))
                    .overflow_hidden()
                    .truncate()
                    .text_size(palette.font(12.))
                    .text_color(palette.muted),
                ),
        )
}

fn status_cell(store: Store, palette: Palette, at: Position) -> View {
    let dot_store = store.clone();
    let text_store = store.clone();
    view()
        .size_full()
        .flex()
        .items_center()
        .justify_end()
        .gap(px(7.))
        .text_size(palette.font(12.))
        .text_color(palette.ink)
        .child(
            view()
                .w(px(7.))
                .h(px(7.))
                .rounded(px(3.5))
                .flex_shrink_0()
                .bg(move || {
                    dot_store.revision.get();
                    let index = at.index();
                    let state = dot_store.state.borrow();
                    let kind = state
                        .table
                        .cells
                        .get(index)
                        .map(|cells| cells.status_kind)
                        .unwrap_or(gfs_model::StatusKind::Unknown);
                    palette.status(kind)
                }),
        )
        .child(
            text(move || {
                text_store.revision.get();
                let index = at.index();
                text_store
                    .state
                    .borrow()
                    .table
                    .cells
                    .get(index)
                    .map(|cells| cells.status_text.to_string())
                    .unwrap_or_default()
            })
            .min_w(px(0.))
            .overflow_hidden()
            .truncate(),
        )
}

fn updated_cell(store: Store, palette: &Palette, at: Position) -> View {
    let updated_store = store.clone();
    view()
        .size_full()
        .flex()
        .items_center()
        .justify_end()
        .text_size(palette.font(12.))
        .text_color(palette.muted)
        .child(
            text(move || {
                updated_store.revision.get();
                let index = at.index();
                updated_store
                    .state
                    .borrow()
                    .table
                    .cells
                    .get(index)
                    .map(|cells| cells.updated.to_string())
                    .unwrap_or_default()
            })
            .overflow_hidden()
            .truncate(),
        )
}

fn description_cell(store: Store, palette: Palette, at: Position) -> View {
    let text_store = store.clone();
    let color_store = store.clone();
    view()
        .w_full()
        .min_w(px(0.))
        .overflow_hidden()
        .truncate()
        .text_size(palette.font(12.))
        .text_color(move || {
            color_store.revision.get();
            let index = at.index();
            let state = color_store.state.borrow();
            match state.table.cells.get(index) {
                Some(cells) if cells.description.is_some() => palette.muted,
                _ => palette.faint,
            }
        })
        .child(
            text(move || {
                text_store.revision.get();
                let index = at.index();
                text_store
                    .state
                    .borrow()
                    .table
                    .cells
                    .get(index)
                    .map(|cells| {
                        cells
                            .description
                            .as_ref()
                            .map(|description| description.to_string())
                            .unwrap_or_else(|| "—".to_owned())
                    })
                    .unwrap_or_default()
            })
            .w_full()
            .overflow_hidden()
            .whitespace_nowrap()
            .truncate(),
        )
}

fn homepage_cell(store: Store, palette: Palette, at: Position) -> View {
    let text_store = store.clone();
    let color_store = store.clone();
    let click_store = store.clone();
    view()
        .w_full()
        .min_w(px(0.))
        .overflow_hidden()
        .truncate()
        .text_size(palette.font(12.))
        .cursor_pointer()
        .text_color(move || {
            color_store.revision.get();
            let index = at.index();
            let state = color_store.state.borrow();
            match state.table.cells.get(index) {
                Some(cells) if cells.homepage.is_some() => palette.accent,
                _ => palette.faint,
            }
        })
        .hover(move |s| s.text_color(palette.ink))
        .on_press(move |_: &PressEvent| {
            let index = at.index();
            let state = click_store.state.borrow();
            if let Some((_, url)) = state
                .table
                .cells
                .get(index)
                .and_then(|cells| cells.homepage.as_ref())
            {
                std::mem::drop(open_url(url.to_string()));
            }
        })
        .child(
            text(move || {
                text_store.revision.get();
                let index = at.index();
                text_store
                    .state
                    .borrow()
                    .table
                    .cells
                    .get(index)
                    .map(|cells| {
                        cells
                            .homepage
                            .as_ref()
                            .map(|(label, _)| label.to_string())
                            .unwrap_or_else(|| "—".to_owned())
                    })
                    .unwrap_or_default()
            })
            .w_full()
            .overflow_hidden()
            .whitespace_nowrap()
            .truncate(),
        )
}
