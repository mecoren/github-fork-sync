use std::time::Instant;

use egui::{Id, Rect, Sense, Ui, Vec2};

use crate::{
    app::ForkSyncEguiApp,
    icon_name::Icon,
    state_table::{ColumnSpec, TableData, column_description, sort_key_for},
    theme::{self, Palette},
    ui::{paint, widgets},
    ui_state::{ColumnDrag, ResizeDrag},
};

const EDGE_REACH: f32 = 4.;
const SCROLLBAR: f32 = 10.;

pub fn render(app: &mut ForkSyncEguiApp, ui: &mut Ui, rect: Rect, palette: &Palette) {
    let table = app.state.table.clone();
    let columns = app.state.columns();
    let sync_selected = app.state.sync_selected.clone();
    let detail_id = app.state.detail_id;
    let header_rect = Rect::from_min_size(rect.min, Vec2::new(rect.width(), theme::HEADER_HEIGHT));
    let body_rect = Rect::from_min_max(egui::pos2(rect.left(), header_rect.bottom()), rect.max);
    let fixed_width = columns
        .iter()
        .take_while(|column| column.fixed_left)
        .map(|column| column.width)
        .sum::<f32>();
    let scrollable_width = columns
        .iter()
        .skip_while(|column| column.fixed_left)
        .map(|column| column.width)
        .sum::<f32>();
    let scroll_viewport = (rect.width() - fixed_width - SCROLLBAR).max(0.);
    let max_x = (scrollable_width - scroll_viewport).max(0.);
    let rows_height = table.len() as f32 * theme::ROW_HEIGHT;
    let max_y = (rows_height - body_rect.height()).max(0.);

    app.ui_state.table.suppress_header_click = false;
    if let Some(index) = app.state.take_scroll_target() {
        let target = (index as f32 * theme::ROW_HEIGHT).clamp(0., max_y);
        app.ui_state
            .scroll_table
            .scroll_to(super::scroll::Axis::Vertical, target, max_y);
        ui.ctx().request_repaint();
    }
    app.ui_state
        .scroll_table
        .wheel(ui, rect, Vec2::new(max_x, max_y));
    app.ui_state
        .scroll_table
        .tick(Instant::now(), Vec2::new(max_x, max_y));
    if app.ui_state.scroll_table.active() {
        ui.ctx().request_repaint();
    }
    let scroll_y = app.ui_state.scroll_table.offset.y;
    let scroll_x = app.ui_state.scroll_table.offset.x;

    app.ui_state.table.header_rect = header_rect;
    app.ui_state.table.body_rect = body_rect;
    app.ui_state.table.frozen_width = fixed_width;
    app.ui_state.table.scrollable_width = scrollable_width;
    app.ui_state.table.header_rects = column_rects(&columns, rect, -scroll_x, fixed_width)
        .iter()
        .map(|column| {
            Rect::from_min_size(
                egui::pos2(column.rect.left(), header_rect.top()),
                Vec2::new(column.rect.width(), header_rect.height()),
            )
        })
        .collect();

    update_edge_hover(app, ui, header_rect, &columns);
    handle_resize(app, ui, header_rect, &columns);
    handle_column_drag(app, ui, rect, header_rect, &columns);

    paint::line(
        ui.painter(),
        egui::pos2(rect.left(), header_rect.bottom() - 1.),
        egui::pos2(rect.right(), header_rect.bottom() - 1.),
        palette.stroke,
        1.,
    );

    // 表头：先画可滚动区，再画固定列，保证 fixed left 覆盖滚动内容。
    let scroll_clip = Rect::from_min_max(
        egui::pos2(rect.left() + fixed_width, header_rect.top()),
        egui::pos2(rect.right() - SCROLLBAR, header_rect.bottom()),
    );
    let painter = ui.painter().with_clip_rect(scroll_clip);
    for (index, column) in columns.iter().enumerate().skip(2) {
        let cell = header_cell_rect(&columns, index, rect, header_rect, scroll_x, fixed_width);
        if cell.right() < scroll_clip.left() || cell.left() > scroll_clip.right() {
            continue;
        }
        draw_header_cell(app, ui, &painter, &table, column, index, cell, palette);
    }
    let painter = ui.painter();
    for (index, column) in columns.iter().enumerate().take(2) {
        let cell = header_cell_rect(&columns, index, rect, header_rect, 0., fixed_width);
        draw_header_cell(app, ui, painter, &table, column, index, cell, palette);
    }

    draw_rows(
        app,
        ui,
        rect,
        body_rect,
        &table,
        &columns,
        fixed_width,
        scroll_x,
        scroll_y,
        detail_id,
        &sync_selected,
        palette,
    );

    draw_edge_line(app, ui, header_rect, &columns);
    draw_column_ghost(app, ui, &columns);

    // 滚动条绘制在最后，覆盖在内容上。
    let vertical_track = Rect::from_min_max(
        egui::pos2(rect.right() - SCROLLBAR, body_rect.top()),
        body_rect.max,
    );
    app.ui_state.scroll_table.vertical_bar(
        ui,
        vertical_track,
        body_rect.height(),
        rows_height.max(body_rect.height()),
        palette,
        Id::new("repo-vscroll"),
    );
    let horizontal_track = Rect::from_min_max(
        egui::pos2(rect.left(), rect.bottom() - SCROLLBAR),
        egui::pos2(rect.right() - SCROLLBAR, rect.bottom()),
    );
    app.ui_state.scroll_table.horizontal_bar(
        ui,
        horizontal_track,
        scroll_viewport,
        scrollable_width,
        palette,
        Id::new("repo-hscroll"),
    );

    if table.is_empty() {
        empty_state(app, ui, body_rect, palette);
    }
}

struct ColumnGeom {
    rect: Rect,
}

fn column_rects(
    columns: &[ColumnSpec],
    content: Rect,
    scroll_x: f32,
    fixed_width: f32,
) -> Vec<ColumnGeom> {
    let mut result = Vec::with_capacity(columns.len());
    let mut x = content.left();
    for (index, column) in columns.iter().enumerate() {
        if index < 2 {
            result.push(ColumnGeom {
                rect: Rect::from_min_size(
                    egui::pos2(x, content.top()),
                    Vec2::new(column.width, content.height()),
                ),
            });
            x += column.width;
        } else {
            let left = content.left() + fixed_width - scroll_x
                + columns[2..index]
                    .iter()
                    .map(|column| column.width)
                    .sum::<f32>();
            result.push(ColumnGeom {
                rect: Rect::from_min_size(
                    egui::pos2(left, content.top()),
                    Vec2::new(column.width, content.height()),
                ),
            });
        }
    }
    result
}

fn header_cell_rect(
    columns: &[ColumnSpec],
    index: usize,
    content: Rect,
    header: Rect,
    scroll_x: f32,
    fixed_width: f32,
) -> Rect {
    let geoms = column_rects(columns, content, scroll_x, fixed_width);
    let geom = &geoms[index];
    Rect::from_min_size(
        egui::pos2(geom.rect.left(), header.top()),
        Vec2::new(geom.rect.width(), header.height()),
    )
}

fn header_content_rect(cell: Rect) -> Rect {
    Rect::from_min_max(
        egui::pos2(cell.left() + theme::CELL_PADDING, cell.top() + 4.),
        egui::pos2(cell.right() - theme::CELL_PADDING, cell.bottom() - 6.),
    )
}

#[allow(clippy::too_many_arguments)]
fn draw_header_cell(
    app: &mut ForkSyncEguiApp,
    ui: &Ui,
    painter: &egui::Painter,
    table: &TableData,
    column: &ColumnSpec,
    index: usize,
    cell: Rect,
    palette: &Palette,
) {
    if column.is_select() {
        let (all, some) = (
            app.state.all_visible_selected(),
            app.state.selected_visible_count() > 0,
        );
        let box_rect = Rect::from_center_size(cell.center(), Vec2::splat(16.));
        let response = widgets::checkbox(
            ui,
            Id::new("select-all-visible-box"),
            box_rect,
            all,
            !all && some,
            palette,
        );
        if response.clicked() {
            app.state.select_all_visible(!all);
        }
        return;
    }
    let response = ui.interact(
        cell,
        Id::new(("repo-th-hit", index)),
        Sense::click_and_drag(),
    );
    let hovered = response.hovered();
    paint::fill(
        painter,
        cell,
        if response.is_pointer_button_down_on() {
            palette.press
        } else if hovered {
            palette.hover
        } else {
            palette.background.with_alpha(0.)
        },
        4.,
    );
    let key = column.key.as_str();
    let summary = match key {
        "name" => Some(table.name_summary.clone()),
        "status" => Some(table.behind_summary.clone()),
        "updated" => Some(table.updated_summary.clone()),
        _ => None,
    };
    let right = matches!(key, "status" | "updated");
    let content = header_content_rect(cell);
    let summary_font = theme::display_font(app.scale() * 15.);
    let label_font = theme::sans_font(app.scale() * 12.);
    let summary_h = summary_font.size * 1.25;
    let label_h = label_font.size * 1.4;
    let top = content.bottom()
        - label_h
        - if summary.is_some() {
            summary_h + 2.
        } else {
            0.
        };
    if let Some(summary) = summary {
        paint::text_right_or_left(
            painter,
            Rect::from_min_size(
                egui::pos2(content.left(), top),
                Vec2::new(content.width(), summary_h),
            ),
            right,
            &summary,
            summary_font,
            palette.ink,
            1.25,
        );
    }
    let label_top = content.bottom() - label_h;
    let active = sort_key_for(key).is_some_and(|sort| sort == app.state.sort.key);
    let color = if active { palette.ink } else { palette.muted };
    let label_w = paint::measure_width(painter, column.label, label_font.clone(), 1.4);
    let arrow = if active { 14. } else { 0. };
    let total = label_w + arrow;
    let label_left = if right {
        content.right() - total
    } else {
        content.left()
    };
    paint::text_left(
        painter,
        Rect::from_min_size(
            egui::pos2(label_left, label_top),
            Vec2::new(label_w, label_h),
        ),
        column.label,
        label_font,
        color,
        1.4,
    );
    if active {
        let icon = if app.state.sort.descending {
            Icon::ChevronDown
        } else {
            Icon::ChevronUp
        };
        let icon_rect = Rect::from_min_size(
            egui::pos2(label_left + label_w + 2., label_top + 2.),
            Vec2::splat(12.),
        );
        app.icons.draw(
            ui.ctx(),
            painter,
            icon,
            icon_rect,
            palette.ink,
            app.motion.pose(&format!("sort-{key}"), icon),
        );
    }
    let response = if app.state.table_menu.is_none() {
        response.on_hover_text(column_description(key))
    } else {
        response
    };
    if response.secondary_clicked() {
        if let Some(pos) = response.interact_pointer_pos() {
            app.state.open_repo_header_menu(key, pos.x, pos.y);
        }
        return;
    }
    if response.double_clicked()
        && app.ui_state.table.edge_hover == Some(index)
        && app.ui_state.table.resize.is_none()
    {
        app.fit_column(ui.ctx(), key);
        return;
    }
    if response.clicked()
        && !app.ui_state.table.suppress_header_click
        && app.ui_state.table.resize.is_none()
        && app.ui_state.table.drag.is_none()
        && let Some(sort) = sort_key_for(key)
    {
        let descending = if app.state.sort.key == sort {
            !app.state.sort.descending
        } else {
            false
        };
        app.state.set_sort(sort, descending);
    }
}

fn update_edge_hover(app: &mut ForkSyncEguiApp, ui: &Ui, header: Rect, columns: &[ColumnSpec]) {
    if app.ui_state.table.resize.is_some() || app.ui_state.table.drag.is_some() {
        return;
    }
    let Some(pos) = ui.ctx().input(|input| input.pointer.hover_pos()) else {
        app.ui_state.table.edge_hover = None;
        return;
    };
    if !header.contains(pos) {
        app.ui_state.table.edge_hover = None;
        return;
    }
    let bounds = &app.ui_state.table.header_rects;
    let nearest = bounds
        .iter()
        .enumerate()
        .filter_map(|(index, bounds)| {
            let distance = (bounds.right() - pos.x).abs();
            (distance <= EDGE_REACH).then_some((index, distance))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(index, _)| index);
    if nearest.is_some() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
    }
    app.ui_state.table.edge_hover = nearest.filter(|index| *index > 0 && *index < columns.len());
}

fn handle_resize(
    app: &mut ForkSyncEguiApp,
    ui: &mut Ui,
    header: Rect,
    columns: &[ColumnSpec],
) -> bool {
    let primary_down = ui.ctx().input(|input| input.pointer.primary_down());
    let primary_released = ui.ctx().input(|input| input.pointer.any_released());
    let pointer = ui.ctx().input(|input| input.pointer.interact_pos());
    if app.ui_state.table.resize.is_none()
        && primary_down
        && let (Some(index), Some(pos)) = (app.ui_state.table.edge_hover, pointer)
        && header.contains(pos)
    {
        let column = &columns[index];
        app.ui_state.table.resize = Some(ResizeDrag {
            column: index,
            start_x: pos.x,
            start_width: column.width,
        });
        app.ui_state.table.edge_drag = Some(index);
    }
    let Some(resize) = app.ui_state.table.resize.as_ref() else {
        return false;
    };
    let Some(pos) = pointer else {
        return true;
    };
    let min = columns[resize.column].min_width;
    let max = columns[resize.column].max_width;
    let width = (resize.start_width + (pos.x - resize.start_x)).clamp(min, max);
    let key = columns[resize.column].key.clone();
    app.state
        .settings
        .value
        .repo_table
        .widths
        .insert(key, width);
    ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
    if primary_released {
        app.state.save_settings();
        app.ui_state.table.resize = None;
        app.ui_state.table.edge_drag = None;
        app.ui_state.table.edge_hover = None;
        app.ui_state.table.suppress_header_click = true;
        ui.ctx().request_repaint();
    }
    true
}

fn handle_column_drag(
    app: &mut ForkSyncEguiApp,
    ui: &mut Ui,
    content: Rect,
    header: Rect,
    columns: &[ColumnSpec],
) -> bool {
    let pointer = ui.ctx().input(|input| input.pointer.interact_pos());
    let primary_released = ui.ctx().input(|input| input.pointer.any_released());
    if app.ui_state.table.drag.is_none() {
        // 在表头上按下并移动超过 egui 的拖动阈值后开始列拖动。
        if app.ui_state.table.resize.is_none()
            && let Some(pos) = pointer
            && header.contains(pos)
        {
            for (index, column) in columns.iter().enumerate().skip(2) {
                if column.movable {
                    let cell = header_cell_rect(
                        columns,
                        index,
                        content,
                        header,
                        app.ui_state.scroll_table.offset.x,
                        app.ui_state.table.frozen_width,
                    );
                    if cell.contains(pos) && ui.ctx().input(|input| input.pointer.primary_down()) {
                        // 只有按压点也在该表头列内、且移动明显超过阈值才进入拖动。
                        if let Some(start) = ui.ctx().input(|input| input.pointer.press_origin())
                            && cell.contains(start)
                            && (pos - start).length() > 6.
                        {
                            app.ui_state.table.drag = Some(ColumnDrag {
                                index,
                                label: column.label.to_owned(),
                                width: column.width,
                                start,
                                pointer: pos,
                                dragging: true,
                                gap: None,
                            });
                            app.ui_state.table.edge_hover = None;
                        }
                    }
                }
            }
        }
    }
    let Some(drag) = app.ui_state.table.drag.as_mut() else {
        return false;
    };
    if let Some(pos) = pointer {
        drag.pointer = pos;
        drag.gap = drop_gap(
            columns,
            content,
            header,
            pos.x,
            app.ui_state.table.frozen_width,
            app.ui_state.scroll_table.offset.x,
            drag.index,
        );
    }
    ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
    if primary_released {
        let gap = drag.gap;
        let from = drag.index;
        app.ui_state.table.drag = None;
        app.ui_state.table.suppress_header_click = true;
        if let Some(gap) = gap {
            let to = if from < gap { gap - 1 } else { gap };
            app.state.move_column(from, to);
        }
        ui.ctx().request_repaint();
    }
    true
}

fn drop_gap(
    columns: &[ColumnSpec],
    content: Rect,
    header: Rect,
    x: f32,
    fixed_width: f32,
    scroll_x: f32,
    drag_index: usize,
) -> Option<usize> {
    let geoms = column_rects(columns, content, scroll_x, fixed_width);
    let mut gap = geoms.len();
    for (index, geom) in geoms.iter().enumerate().skip(2) {
        let cell = Rect::from_min_size(
            egui::pos2(geom.rect.left(), header.top()),
            Vec2::new(geom.rect.width(), header.height()),
        );
        if x < cell.center().x {
            gap = index;
            break;
        }
    }
    if gap == drag_index || gap == drag_index + 1 {
        None
    } else {
        Some(gap)
    }
}

fn draw_edge_line(app: &ForkSyncEguiApp, ui: &Ui, _header: Rect, _columns: &[ColumnSpec]) {
    let Some(index) = app
        .ui_state
        .table
        .edge_drag
        .or(app.ui_state.table.edge_hover)
    else {
        return;
    };
    let Some(cell) = app.ui_state.table.header_rects.get(index) else {
        return;
    };
    let height = cell.height() - 12.;
    let top = cell.top() + (cell.height() - height) / 2.;
    paint::fill(
        ui.painter(),
        Rect::from_min_size(egui::pos2(cell.right() - 1., top), Vec2::new(2., height)),
        if app.ui_state.table.edge_drag == Some(index) {
            app.theme.palette.accent
        } else {
            app.theme.palette.accent.with_alpha(0.8)
        },
        0.,
    );
}

fn draw_column_ghost(app: &ForkSyncEguiApp, ui: &Ui, columns: &[ColumnSpec]) {
    let Some(drag) = app.ui_state.table.drag.as_ref() else {
        return;
    };
    let width = drag.width.clamp(100., 450.);
    let rect = Rect::from_min_size(
        egui::pos2(drag.pointer.x - width / 2., drag.pointer.y - 16.),
        Vec2::new(width, 32.),
    );
    paint::shadow(
        ui.painter(),
        rect,
        0.,
        Vec2::new(0., 4.),
        8.,
        -2.,
        crate::theme::Color::rgb(0., 0., 0.).with_alpha(0.18),
    );
    paint::fill(
        ui.painter(),
        rect,
        app.theme.palette.surface.with_alpha(0.9),
        0.,
    );
    paint::border(ui.painter(), rect, app.theme.palette.stroke, 0., 1.);
    paint::text_left(
        ui.painter(),
        Rect::from_min_max(
            egui::pos2(rect.left() + 16., rect.top() + 4.),
            egui::pos2(rect.right() - 16., rect.bottom() - 4.),
        ),
        &drag.label,
        theme::sans_font(app.scale() * 13.),
        app.theme.palette.muted,
        1.4,
    );
    if let Some(gap) = drag.gap
        && let Some(cell) = app
            .ui_state
            .table
            .header_rects
            .get(gap.min(columns.len().saturating_sub(1)))
    {
        let x = if gap >= columns.len() {
            cell.right()
        } else {
            cell.left()
        };
        paint::fill(
            ui.painter(),
            Rect::from_min_size(egui::pos2(x, cell.top()), Vec2::new(2., cell.height())),
            app.theme.palette.accent.with_alpha(0.65),
            0.,
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_rows(
    app: &mut ForkSyncEguiApp,
    ui: &Ui,
    content: Rect,
    body: Rect,
    table: &TableData,
    columns: &[ColumnSpec],
    fixed_width: f32,
    scroll_x: f32,
    scroll_y: f32,
    detail_id: Option<u64>,
    sync_selected: &std::collections::HashSet<u64>,
    palette: &Palette,
) {
    let row_height = theme::ROW_HEIGHT;
    let first = (scroll_y / row_height).floor().max(0.) as usize;
    let visible = (body.height() / row_height).ceil() as usize + 2;
    let last = (first + visible).min(table.len());
    let scroll_clip = Rect::from_min_max(
        egui::pos2(content.left() + fixed_width, body.top()),
        egui::pos2(content.right() - SCROLLBAR, body.bottom()),
    );
    let pointer = ui.ctx().input(|input| input.pointer.hover_pos());
    let painter_scroll = ui.painter().with_clip_rect(scroll_clip);
    let painter_fixed = ui.painter().with_clip_rect(body);
    for row_index in first..last {
        let Some(cells) = table.cells.get(row_index) else {
            continue;
        };
        let top = body.top() + row_index as f32 * row_height - scroll_y;
        let row_rect = Rect::from_min_size(
            egui::pos2(content.left(), top),
            Vec2::new(content.width(), row_height),
        );
        if row_rect.bottom() < body.top() || row_rect.top() > body.bottom() {
            continue;
        }
        let hovered = pointer.is_some_and(|pos| row_rect.contains(pos));
        let detail_selected = detail_id == Some(cells.id);
        let selected = sync_selected.contains(&cells.id);
        let bg = if detail_selected {
            Some(palette.accent.with_alpha(0.15))
        } else if selected || hovered {
            Some(palette.hover)
        } else {
            None
        };
        if let Some(bg) = bg {
            paint::fill(ui.painter(), row_rect, bg, 4.);
        }
        if detail_selected {
            paint::fill(
                ui.painter(),
                Rect::from_min_size(
                    egui::pos2(row_rect.left(), row_rect.top() + 8.),
                    Vec2::new(3., row_rect.height() - 16.),
                ),
                palette.accent,
                2.,
            );
        }

        let row_response = ui.interact(row_rect, Id::new(("repo-row", cells.id)), Sense::click());
        let mut consumed = false;
        // 先画可滚动列，再画固定列。
        let geoms = column_rects(columns, content, scroll_x, fixed_width);
        for (col_index, (column, geom)) in columns.iter().zip(geoms.iter()).enumerate() {
            let cell = Rect::from_min_size(
                egui::pos2(geom.rect.left(), row_rect.top()),
                Vec2::new(geom.rect.width(), row_rect.height()),
            );
            if cell.right() < scroll_clip.left() || cell.left() > scroll_clip.right() {
                continue;
            }
            let is_fixed = col_index < 2;
            if !is_fixed {
                draw_cell(
                    app,
                    ui,
                    &painter_scroll,
                    &cell,
                    column,
                    cells,
                    row_index,
                    palette,
                    &mut consumed,
                );
            }
        }
        for (col_index, (column, geom)) in columns.iter().zip(geoms.iter()).enumerate().take(2) {
            let cell = Rect::from_min_size(
                egui::pos2(geom.rect.left(), row_rect.top()),
                Vec2::new(geom.rect.width(), row_rect.height()),
            );
            draw_cell(
                app,
                ui,
                &painter_fixed,
                &cell,
                column,
                cells,
                row_index,
                palette,
                &mut consumed,
            );
            let _ = col_index;
        }
        if consumed {
            continue;
        }
        if row_response.secondary_clicked() {
            if let Some(pos) = row_response.interact_pointer_pos() {
                let column = column_at(columns, content, scroll_x, fixed_width, pos.x);
                app.state
                    .open_repo_row_menu(row_index, column, pos.x, pos.y);
            }
        } else if row_response.clicked() {
            app.state.select_detail(cells.id);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_cell(
    app: &mut ForkSyncEguiApp,
    ui: &Ui,
    painter: &egui::Painter,
    cell: &Rect,
    column: &ColumnSpec,
    cells: &crate::state_table::RowCells,
    row_index: usize,
    palette: &Palette,
    consumed: &mut bool,
) {
    let key = column.key.as_str();
    let content = Rect::from_min_max(
        egui::pos2(cell.left() + theme::CELL_PADDING, cell.top()),
        egui::pos2(cell.right() - theme::CELL_PADDING, cell.bottom()),
    );
    match key {
        "select" => {
            let box_rect = Rect::from_center_size(cell.center(), Vec2::splat(16.));
            let response = widgets::checkbox(
                ui,
                Id::new(("sync-box", cells.id)),
                box_rect,
                app.state.is_sync_selected(cells.id),
                false,
                palette,
            );
            if response.clicked() {
                app.state
                    .set_sync_selected(cells.id, !app.state.is_sync_selected(cells.id));
                *consumed = true;
            }
        }
        "name" => {
            let icon = if cells.fork {
                Icon::GitFork
            } else {
                Icon::Book
            };
            let icon_rect = Rect::from_min_size(
                egui::pos2(content.left(), cell.center().y - 8.),
                Vec2::splat(16.),
            );
            app.icons.draw(
                ui.ctx(),
                painter,
                icon,
                icon_rect,
                if cells.fork {
                    palette.accent
                } else {
                    palette.faint
                },
                app.motion.pose(&format!("name-icon-{}", cells.id), icon),
            );
            let text_left = icon_rect.right() + 8.;
            let owner_font = theme::sans_font(app.scale() * 12.);
            let name_font = theme::sans_font(app.scale() * 13.);
            let owner_width =
                paint::measure_width(painter, &cells.owner, owner_font.clone(), 1.4).min(180.);
            let available_name = (content.right() - text_left - 6. - owner_width).max(0.);
            let name_width = paint::measure_width(painter, &cells.name, name_font.clone(), 1.4)
                .min(available_name);
            paint::text_left(
                painter,
                Rect::from_min_max(
                    egui::pos2(text_left, cell.top()),
                    egui::pos2(text_left + name_width, cell.bottom()),
                ),
                &cells.name,
                name_font,
                palette.ink,
                1.4,
            );
            if owner_width > 0. {
                paint::text_left(
                    painter,
                    Rect::from_min_max(
                        egui::pos2(text_left + name_width + 6., cell.top()),
                        egui::pos2(content.right(), cell.bottom()),
                    ),
                    &cells.owner,
                    owner_font,
                    palette.muted,
                    1.4,
                );
            }
        }
        "status" => {
            let text_font = theme::sans_font(app.scale() * 12.);
            let text_width =
                paint::measure_width(painter, &cells.status_text, text_font.clone(), 1.4);
            let text_rect = Rect::from_min_max(
                egui::pos2(content.right() - text_width, cell.top()),
                egui::pos2(content.right(), cell.bottom()),
            );
            paint::text_right(
                painter,
                text_rect,
                &cells.status_text,
                text_font,
                palette.ink,
                1.4,
            );
            paint::dot(
                painter,
                egui::pos2(text_rect.left() - 7. - 3.5, cell.center().y),
                7.,
                palette.status(cells.status_kind),
            );
        }
        "updated" => {
            paint::text_right(
                painter,
                content,
                &cells.updated,
                theme::sans_font(app.scale() * 12.),
                palette.muted,
                1.4,
            );
        }
        "description" => {
            let (text, color) = match &cells.description {
                Some(text) => (text.as_ref(), palette.muted),
                None => ("—", palette.faint),
            };
            paint::text_left(
                painter,
                content,
                text,
                theme::sans_font(app.scale() * 12.),
                color,
                1.4,
            );
        }
        "homepage" => {
            let Some((label, url)) = &cells.homepage else {
                paint::text_left(
                    painter,
                    content,
                    "—",
                    theme::sans_font(app.scale() * 12.),
                    palette.faint,
                    1.4,
                );
                return;
            };
            let response = ui.interact(content, Id::new(("homepage", cells.id)), Sense::click());
            let color = if response.hovered() {
                palette.ink
            } else {
                palette.accent
            };
            paint::text_left(
                painter,
                content,
                label,
                theme::sans_font(app.scale() * 12.),
                color,
                1.4,
            );
            if response.clicked() {
                app.state
                    .effects
                    .push(crate::state::Effect::OpenUrl(url.to_string()));
                *consumed = true;
            }
            let _ = row_index;
        }
        _ => {}
    }
}

fn column_at(
    columns: &[ColumnSpec],
    content: Rect,
    scroll_x: f32,
    fixed_width: f32,
    x: f32,
) -> Option<String> {
    let geoms = column_rects(columns, content, scroll_x, fixed_width);
    for (column, geom) in columns.iter().zip(geoms.iter()) {
        if x >= geom.rect.left() && x < geom.rect.right() {
            return (column.key != "select").then(|| column.key.clone());
        }
    }
    None
}

fn empty_state(app: &mut ForkSyncEguiApp, ui: &mut Ui, rect: Rect, palette: &Palette) {
    let center = rect.center();
    let icon_rect = Rect::from_center_size(egui::pos2(center.x, center.y - 28.), Vec2::splat(40.));
    app.icons.draw(
        ui.ctx(),
        ui.painter(),
        Icon::Inbox,
        icon_rect,
        palette.faint,
        app.motion.pose("table-empty", Icon::Inbox),
    );
    paint::text_center(
        ui.painter(),
        Rect::from_min_size(
            egui::pos2(rect.left(), icon_rect.bottom() + 10.),
            Vec2::new(rect.width(), 20.),
        ),
        "暂无仓库",
        theme::sans_font(app.scale() * 13.5),
        palette.ink,
        1.4,
    );
    paint::text_center(
        ui.painter(),
        Rect::from_min_size(
            egui::pos2(
                rect.left() + rect.width() / 2. - 180.,
                icon_rect.bottom() + 36.,
            ),
            Vec2::new(360., 20.),
        ),
        "选择一个 Token 后加载仓库，或调整搜索与筛选条件。",
        theme::sans_font(app.scale() * 12.5),
        palette.muted,
        1.4,
    );
    let _ = palette;
}
