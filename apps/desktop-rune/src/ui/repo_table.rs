//! 仓库表格：虚拟行、固定表头/选择与名称列、可调列宽、可拖动换位、右键菜单。

use std::borrow::Cow;
use std::sync::Arc;

use rune::{El, GrowthSpec, Phase, col, el, icon, row, text};

use gfs_state::{
    Effect, RowCells, column_description, column_label, max_width, min_width, sort_key_for,
};

use crate::{
    app::{ColumnDrag, ForkSyncApp},
    icons,
    theme::{self, TextStyles},
    ui::widgets,
};

const SELECT_WIDTH: f32 = 36.;
/// 轨道空白处单击翻一页；保留约一成上下文，避免翻页后失去定位参照。
const PAGE_FRACTION: f32 = 0.9;

pub fn render(app: &ForkSyncApp, styles: &TextStyles, available: f32) -> El {
    let p = styles.state.palette;
    if app.state.table.cells.is_empty() {
        return widgets::empty_state(
            &p,
            styles,
            &icons::INBOX,
            "暂无仓库",
            "选择一个 Token 后加载仓库，或调整搜索与筛选条件。",
            None,
        );
    }
    let styles = *styles;
    let columns = app.state.columns();
    let total: f32 = columns.iter().map(|column| column.width).sum();
    // scroll_xy 的内容按自然宽度布局（没有 scroll_x 的 min-width:100%）：
    // 列宽之和小于卡片可用宽度时显式铺满，更大时保留总宽横向滚动。
    let width = total.max(available);
    let header_fill = p.surface;

    let mut header = row()
        .key("table-header")
        .w(width)
        .h(theme::HEADER_HEIGHT)
        .border_sides([0., 0., 1., 0.], p.hair)
        .sticky_top(0.)
        .fill(header_fill);
    for (index, column) in columns.iter().enumerate() {
        header = header.child(header_cell(app, &styles, column, index, header_fill));
    }
    if let Some(indicator) = drop_indicator(app, &columns, p.accent) {
        header = header.child(indicator);
    }

    let row_count = app.state.table.cells.len();
    let version = rows_version(app);
    let body = col().w(width).child(header).child(
        col()
            .key("table-rows")
            .w(width)
            .growth(GrowthSpec::default())
            .virtual_rows_version(version)
            .virtual_rows(
                row_count,
                theme::ROW_HEIGHT,
                |app: &ForkSyncApp, index| {
                    Cow::Owned(format!(
                        "repo-row-{}",
                        app.state.table.cells.get(index).map_or(0, |cells| cells.id)
                    ))
                },
                move |app: &ForkSyncApp, index| row_el(app, &styles, index, &columns, header_fill),
            ),
    );

    let cells = app.scroll_cells.clone();
    cells.v_color.snap(p.scroll_thumb);
    cells.h_color.snap(p.scroll_thumb);
    let viewport = col()
        .key("table-body")
        .w_full()
        .grow(1.)
        .min_h(0.)
        .scroll_xy()
        .on_scroll_offset({
            let cells = cells.clone();
            move |pos| cells.apply(pos)
        })
        .child(body);

    let v_thumb = el()
        .key("v-thumb")
        .pin(Some(0.), Some(0.), None, None)
        .live_rect(&cells.v_thumb)
        .live_fill(&cells.v_color)
        .radius(3.)
        .cursor(rune::Cursor::Pointer);
    let (thumb, hover) = (p.scroll_thumb, p.scroll_thumb_hover);
    let vbar = el()
        .key("v-scrollbar")
        .pin(None, Some(0.), Some(0.), Some(10.))
        .w(10.)
        .on_hover_change({
            move |app: &mut ForkSyncApp, inside, tx| {
                tx.live_only();
                let cells = app.scroll_cells.clone();
                cells.v_hover.set(inside);
                cells.v_color.snap(if inside { hover } else { thumb });
                cells.update_bars();
            }
        })
        .on_drag({
            move |app: &mut ForkSyncApp, drag, tx| {
                let cells = app.scroll_cells.clone();
                let [_, thumb_y, _, thumb_len] = cells.v_thumb.get();
                let track = (cells.viewport.get()[1] - 10.).max(1.);
                let travel = (track - thumb_len).max(1.);
                match drag.phase {
                    Phase::Down => {
                        if drag.start_y < thumb_y || drag.start_y > thumb_y + thumb_len {
                            cells.v_page_click.set(true);
                            let pages = if drag.start_y < thumb_y { -1 } else { 1 };
                            tx.scroll_page("table-body", pages);
                            return;
                        }
                        tx.live_only();
                        cells.v_page_click.set(false);
                        let grab = (drag.start_y - thumb_y).clamp(0., thumb_len);
                        cells.v_drag.set(Some(grab));
                        let top = (drag.start_y - grab).clamp(0., travel);
                        tx.scroll_bar_to(
                            "table-body",
                            cells.h_offset.get(),
                            top / travel * cells.v_max.get(),
                        );
                    }
                    Phase::Move => {
                        if cells.v_page_click.get() {
                            return;
                        }
                        tx.live_only();
                        let grab = cells.v_drag.get().unwrap_or(thumb_len / 2.);
                        let top = (drag.y - grab).clamp(0., travel);
                        tx.scroll_bar_to(
                            "table-body",
                            cells.h_offset.get(),
                            top / travel * cells.v_max.get(),
                        );
                    }
                    Phase::Up => {
                        cells.v_drag.set(None);
                        cells.v_page_click.set(false);
                    }
                }
            }
        })
        .child(v_thumb);

    let h_thumb = el()
        .key("h-thumb")
        .pin(Some(0.), Some(0.), None, None)
        .live_rect(&cells.h_thumb)
        .live_fill(&cells.h_color)
        .radius(3.)
        .cursor(rune::Cursor::Pointer);
    let hbar = el()
        .key("h-scrollbar")
        .pin(Some(0.), None, Some(10.), Some(0.))
        .h(10.)
        .on_hover_change({
            move |app: &mut ForkSyncApp, inside, tx| {
                tx.live_only();
                let cells = app.scroll_cells.clone();
                cells.h_hover.set(inside);
                cells.h_color.snap(if inside { hover } else { thumb });
                cells.update_bars();
            }
        })
        .on_drag({
            move |app: &mut ForkSyncApp, drag, tx| {
                let cells = app.scroll_cells.clone();
                let [thumb_x, _, thumb_len, _] = cells.h_thumb.get();
                let track = (cells.viewport.get()[0] - 10.).max(1.);
                let travel = (track - thumb_len).max(1.);
                match drag.phase {
                    Phase::Down => {
                        if drag.start_x < thumb_x || drag.start_x > thumb_x + thumb_len {
                            cells.h_page_click.set(true);
                            let step = (cells.viewport.get()[0] * PAGE_FRACTION).max(1.);
                            let target = if drag.start_x < thumb_x {
                                (cells.h_offset.get() - step).max(0.)
                            } else {
                                (cells.h_offset.get() + step).min(cells.h_max.get())
                            };
                            tx.scroll_to_x("table-body", target);
                            return;
                        }
                        tx.live_only();
                        cells.h_page_click.set(false);
                        let grab = (drag.start_x - thumb_x).clamp(0., thumb_len);
                        cells.h_drag.set(Some(grab));
                        let left = (drag.start_x - grab).clamp(0., travel);
                        tx.scroll_bar_to(
                            "table-body",
                            left / travel * cells.h_max.get(),
                            cells.v_offset.get(),
                        );
                    }
                    Phase::Move => {
                        if cells.h_page_click.get() {
                            return;
                        }
                        tx.live_only();
                        let grab = cells.h_drag.get().unwrap_or(thumb_len / 2.);
                        let left = (drag.x - grab).clamp(0., travel);
                        tx.scroll_bar_to(
                            "table-body",
                            left / travel * cells.h_max.get(),
                            cells.v_offset.get(),
                        );
                    }
                    Phase::Up => {
                        cells.h_drag.set(None);
                        cells.h_page_click.set(false);
                    }
                }
            }
        })
        .child(h_thumb);

    col()
        .key("table-wrap")
        .w_full()
        .grow(1.)
        .min_h(0.)
        .child(viewport)
        .child(vbar)
        .child(hbar)
}

fn rows_version(app: &ForkSyncApp) -> u64 {
    let mut h = Arc::as_ptr(&app.state.table.cells) as u64;
    h ^= app.state.detail_id.unwrap_or(0).rotate_left(17);
    h ^= (app.state.sync_selected.len() as u64).rotate_left(31);
    for id in &app.state.sync_selected {
        h = h.rotate_left(7) ^ id;
    }
    h ^= app.hover_row.unwrap_or(0).rotate_left(13);
    h ^= (app.state.settings.value.details_shown as u64) << 3;
    h
}

/// 列换位时的落点指示线：右移画在被跨过列之后，左移画在目标列之前。
fn drop_indicator(
    app: &ForkSyncApp,
    columns: &[gfs_state::ColumnSpec],
    accent: rune::Color,
) -> Option<El> {
    let drag = app.column_drag.as_ref()?;
    if drag.resize || drag.target == drag.from {
        return None;
    }
    let total: f32 = columns.iter().map(|column| column.width).sum();
    let edge: f32 = if drag.target > drag.from {
        columns
            .iter()
            .take(drag.target + 1)
            .map(|column| column.width)
            .sum()
    } else {
        columns
            .iter()
            .take(drag.target)
            .map(|column| column.width)
            .sum()
    };
    let left = (edge - 1.).clamp(0., (total - 2.).max(0.));
    Some(
        el().key("column-drop")
            .pin(Some(left), Some(0.), None, Some(0.))
            .w(2.)
            .radius(1.)
            .fill(accent),
    )
}

fn header_cell(
    app: &ForkSyncApp,
    styles: &TextStyles,
    column: &gfs_state::ColumnSpec,
    index: usize,
    header_fill: rune::Color,
) -> El {
    let p = styles.state.palette;
    if column.is_select() {
        let all = app.state.all_visible_selected();
        let some = app.state.selected_visible_count() > 0;
        return row()
            .key("th-select")
            .w(SELECT_WIDTH)
            .h_full()
            .center()
            .sticky_left(0.)
            .fill(header_fill)
            .on_layout(|app: &mut ForkSyncApp, rect| {
                app.header_rects
                    .borrow_mut()
                    .insert("select".to_owned(), rect);
            })
            .on_press(|app: &mut ForkSyncApp| {
                let all = app.state.all_visible_selected();
                app.state.select_all_visible(!all);
            })
            .child(widgets::checkbox(&p, all, !all && some));
    }

    let right = matches!(column.key.as_str(), "status" | "updated");
    let sort_key = sort_key_for(&column.key);
    let active = sort_key.is_some_and(|key| app.state.sort.key == key);
    let mut content = col().h_full().w_full().justify_end().gap(1.).pt(6.).pb(8.);
    if right {
        content = content.items_end();
    }
    let summary = match column.key.as_str() {
        "name" => Some(app.state.table.name_summary.as_ref()),
        "status" => Some(app.state.table.behind_summary.as_ref()),
        "updated" => Some(app.state.table.updated_summary.as_ref()),
        _ => None,
    };
    if let Some(summary) = summary {
        let mut summary_el = text(summary.to_owned())
            .font(styles.display_line(16., 20.))
            .color(p.ink)
            .truncate();
        if right {
            summary_el = summary_el.w_full().align(rune::Align::End);
        }
        content = content.child(summary_el);
    }
    let mut label_text = text(column_label(&column.key).to_owned())
        .font(styles.label(12.))
        .color(if active { p.ink } else { p.muted });
    if right {
        label_text = label_text.w_full().align(rune::Align::End);
    }
    let mut label_row = row().w_full().center_y().gap(2.).child(label_text);
    if active {
        label_row = label_row.child(
            icon(
                if app.state.sort.descending {
                    &icons::CHEVRON_DOWN
                } else {
                    &icons::CHEVRON_UP
                },
                12.,
            )
            .color(p.ink),
        );
    }
    content = content.child(label_row);

    let width = column.width;
    let from = index;
    let cell_width = width;
    let columns = app.state.columns();
    let movable: Vec<f32> = columns.iter().skip(2).map(|column| column.width).collect();
    let drag_key = column.key.clone();
    // 固定表头列必须始终是不透明底：横向滑动或行滚入表头下方时遮住后面的列/行；
    // hover/press 也预合成成不透明色，避免悬停时变半透明透出下层文字。
    let header_hover = theme::blend(header_fill, p.hover);
    let header_press = theme::blend(header_fill, p.press);
    let mut cell = row()
        .key(format!("th-{}", column.key))
        .w(width)
        .h_full()
        .px(12.)
        .cursor(rune::Cursor::Pointer)
        .hover_fill(header_hover)
        .press_fill(header_press)
        .cursor(if app.edge_hover.as_deref() == Some(column.key.as_str()) {
            rune::Cursor::ResizeColumn
        } else {
            rune::Cursor::Pointer
        })
        .on_pointer_move_local({
            let key = column.key.clone();
            move |app: &mut ForkSyncApp, p, tx| {
                let near = p.x >= p.w - 4.;
                let next = near.then_some(key.clone());
                if app.edge_hover != next {
                    app.edge_hover = next;
                    tx.request_poll();
                } else {
                    tx.live_only();
                }
            }
        })
        .on_hover_change({
            let key = column.key.clone();
            move |app: &mut ForkSyncApp, inside, tx| {
                if !inside && app.edge_hover.as_deref() == Some(key.as_str()) {
                    app.edge_hover = None;
                    tx.request_poll();
                }
            }
        })
        .on_double_press({
            let key = column.key.clone();
            move |app: &mut ForkSyncApp, tx: &mut rune::Tx| {
                if app.edge_hover.as_deref() == Some(key.as_str()) {
                    app.state.effects.push(Effect::FitColumn(key.clone()));
                    tx.request_poll();
                }
            }
        })
        .on_layout({
            let key = column.key.clone();
            move |app: &mut ForkSyncApp, rect| {
                app.header_rects.borrow_mut().insert(key.clone(), rect);
            }
        })
        .on_secondary_press({
            let key = column.key.clone();
            move |app: &mut ForkSyncApp, press, _tx| {
                app.state.open_repo_header_menu(&key, press.x, press.y);
            }
        })
        .on_drag(move |app: &mut ForkSyncApp, drag, tx| match drag.phase {
            Phase::Down => {
                let resize = drag.start_x >= drag.w - 4.;
                app.edge_hover = None;
                app.column_drag = Some(ColumnDrag {
                    key: drag_key.clone(),
                    from,
                    start_x: drag.start_x,
                    start_width: cell_width,
                    resize,
                    target: from,
                });
            }
            Phase::Move => {
                let Some(state) = app.column_drag.clone() else {
                    return;
                };
                if state.resize {
                    let next = (state.start_width + drag.dx)
                        .clamp(min_width(&state.key), max_width(&state.key));
                    app.state
                        .settings
                        .value
                        .repo_table
                        .widths
                        .insert(state.key.clone(), next);
                } else {
                    // drag.x 是按下单元格内的局部坐标；减去固定列（选择/名称）的
                    // 右缘才能与 movable 的累计宽度从同一个原点比较。
                    let pointer = {
                        let rects = app.header_rects.borrow();
                        let first_movable = rects.get("name").map_or(0., |rect| rect[0] + rect[2]);
                        drag.x + rects.get(&drag_key).map_or(0., |rect| rect[0]) - first_movable
                    };
                    let mut offset = 0.;
                    let mut target = from;
                    for (index, width) in movable.iter().enumerate() {
                        if pointer > offset + width / 2. {
                            target = index + 2;
                        }
                        offset += width;
                    }
                    if let Some(state) = app.column_drag.as_mut() {
                        state.target = target;
                    }
                }
                tx.request_poll();
            }
            Phase::Up => {
                let Some(state) = app.column_drag.take() else {
                    return;
                };
                if state.resize {
                    app.state.save_settings();
                } else if state.target != state.from {
                    app.state.move_column(state.from, state.target);
                }
                tx.request_poll();
            }
        });
    if column.key == "name" {
        cell = cell.sticky_left(SELECT_WIDTH).fill(header_fill);
    }
    if let Some(sort_key) = sort_key {
        cell = cell.on_press(move |app: &mut ForkSyncApp| {
            let descending = if app.state.sort.key == sort_key {
                !app.state.sort.descending
            } else {
                false
            };
            app.state.set_sort(sort_key, descending);
        });
    }
    let mut cell = cell.child(content);
    if app.edge_hover.as_deref() == Some(column.key.as_str()) {
        cell = cell.child(
            el().pin(None, Some(6.), Some(-1.), Some(6.))
                .w(2.)
                .fill(p.accent.alpha(0.8)),
        );
    }
    if app
        .column_drag
        .as_ref()
        .is_some_and(|state| state.resize && state.key == column.key)
    {
        cell = cell.child(
            el().pin(None, Some(6.), Some(-1.), Some(6.))
                .w(2.)
                .fill(p.accent),
        );
    }
    // 菜单打开时不再挂 tooltip：右键后指针仍停在表头，提示层会盖住菜单。
    if app.state.table_menu.is_none() {
        cell = cell.help(column_description(&column.key));
    }
    cell
}

fn row_el(
    app: &ForkSyncApp,
    styles: &TextStyles,
    index: usize,
    columns: &[gfs_state::ColumnSpec],
    header_fill: rune::Color,
) -> El {
    let p = styles.state.palette;
    let Some(cells) = app.state.table.cells.get(index) else {
        return row().key(format!("missing-{index}"));
    };
    let id = cells.id;
    let detail = app.state.detail_id == Some(id) && app.state.settings.value.details_shown;
    let sync = app.state.sync_selected.contains(&id);
    let hover = app.hover_row == Some(id);
    // 行底用不透明预合成色，固定列/表头滚动时不会透出下层内容；
    // 详情选中行用主题蓝 14% 浅底 + 3px 蓝条，与 GPUI 一致。
    let row_bg = if detail {
        theme::blend(header_fill, p.accent.alpha(0.14))
    } else if sync || hover {
        theme::blend(header_fill, p.hover)
    } else {
        header_fill
    };
    let mut row_el = row()
        .key(format!("row-{id}"))
        .w_full()
        .h(theme::ROW_HEIGHT)
        .fill(row_bg)
        .on_hover_change(move |app: &mut ForkSyncApp, inside, _tx| {
            if inside {
                app.hover_row = Some(id);
            } else if app.hover_row == Some(id) {
                app.hover_row = None;
            }
        })
        .on_press(move |app: &mut ForkSyncApp| app.select_detail(id))
        .on_secondary_press(move |app: &mut ForkSyncApp, press, _tx| {
            app.state.open_repo_row_menu(index, None, press.x, press.y);
        });
    for column in columns {
        row_el = row_el.child(cell(styles, cells, column, row_bg, sync));
    }
    // 行间发丝线：与卡片内部分隔线一致，最后一行多出一条也被卡片圆角裁掉。
    row_el = row_el.child(
        el().pin(Some(0.), None, Some(0.), Some(0.))
            .h(1.)
            .fill(p.hair),
    );
    if detail {
        row_el = row_el.child(
            el().pin(Some(0.), Some(9.), None, Some(9.))
                .w(3.)
                .radius(2.)
                .fill(p.accent),
        );
    }
    row_el
}

fn cell(
    styles: &TextStyles,
    cells: &RowCells,
    column: &gfs_state::ColumnSpec,
    row_bg: rune::Color,
    sync: bool,
) -> El {
    let p = styles.state.palette;
    let base = row().h_full().min_w(0.).center_y().px(12.);
    match column.key.as_str() {
        "select" => {
            let id = cells.id;
            row()
                .key(format!("td-select-{id}"))
                .w(SELECT_WIDTH)
                .h_full()
                .center()
                .sticky_left(0.)
                .fill(row_bg)
                .on_press(move |app: &mut ForkSyncApp| {
                    let checked = app.state.sync_selected.contains(&id);
                    app.state.set_sync_selected(id, !checked);
                })
                .child(widgets::checkbox(&p, sync, false))
        }
        "name" => row()
            .key(format!("td-name-{}", cells.id))
            .w(column.width)
            .h_full()
            .min_w(0.)
            .center_y()
            .px(12.)
            .gap(8.)
            .sticky_left(SELECT_WIDTH)
            .fill(row_bg)
            .child(widgets::icon_well(
                &p,
                if cells.fork {
                    &icons::GIT_FORK
                } else {
                    &icons::BOOK
                },
                24.,
                8.,
                14.,
                if cells.fork { p.ink } else { p.muted },
            ))
            .child(
                row()
                    .min_w(0.)
                    .center_y()
                    .gap(6.)
                    .child(
                        text(cells.name.to_string())
                            .font(styles.medium(13.))
                            .color(p.ink)
                            .truncate(),
                    )
                    .child(
                        text(cells.owner.to_string())
                            .font(styles.plain(12.))
                            .color(p.muted)
                            .max_w(180.)
                            .truncate(),
                    ),
            ),
        "status" => {
            // 状态颜色只出现在状态点上（GPUI：语义色只染 ≤16pt 符号，不给整段文字染色）。
            let kind = cells.status_kind;
            base.justify_end()
                .gap(7.)
                .child(widgets::dot(p.status(kind), 7.))
                .child(
                    text(cells.status_text.to_string())
                        .font(styles.medium(12.))
                        .color(p.ink)
                        .truncate(),
                )
                .w(column.width)
        }
        "updated" => base
            .justify_end()
            .child(
                text(cells.updated.to_string())
                    .font(styles.plain(12.))
                    .color(p.muted),
            )
            .w(column.width),
        "description" => {
            let (label, color) = match &cells.description {
                Some(text) => (text.to_string(), p.muted),
                None => ("—".to_owned(), p.faint),
            };
            base.child(text(label).font(styles.plain(12.)).color(color).truncate())
                .w(column.width)
        }
        "homepage" => match &cells.homepage {
            Some((label, url)) => {
                let url = url.to_string();
                base.child(
                    el().min_w(0.)
                        .cursor(rune::Cursor::Pointer)
                        .on_press(move |_app: &mut ForkSyncApp, tx: &mut rune::Tx| {
                            let _ = tx.open_url(&url);
                        })
                        .child(
                            text(label.to_string())
                                .font(styles.medium(12.))
                                .color(p.accent)
                                .truncate(),
                        ),
                )
                .w(column.width)
            }
            None => base
                .child(text("—").font(styles.plain(12.)).color(p.faint))
                .w(column.width),
        },
        _ => base.w(column.width),
    }
}
