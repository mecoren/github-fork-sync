use dioxus_native::prelude::dioxus_html::geometry::WheelDelta;
use dioxus_native::prelude::dioxus_html::input_data::MouseButton;
use dioxus_native::prelude::*;
use gfs_model::StatusKind;
use gfs_state::{
    icon_name::Icon,
    state_table::{RowCells, max_width, min_width, sort_key_for},
};

use crate::{
    app::{AppModel, ColumnDrag},
    icons::IconView,
    ui::widgets::Checkbox,
};

#[derive(Clone)]
struct ResizeState {
    key: String,
    start_x: f32,
    start_width: f32,
    min: f32,
    max: f32,
}

#[derive(Clone)]
struct ScrollDrag {
    start: f32,
    start_value: f32,
    travel: f32,
    max_value: f32,
    horizontal: bool,
}

#[derive(Clone)]
struct HeaderCell {
    key: String,
    label: &'static str,
    width: f32,
    fixed: bool,
    summary: String,
    right: bool,
}

/// 指针落在哪一列：固定列从 0 开始，非固定列再叠加水平滚动偏移。
fn column_at(
    x: f32,
    headers: &[HeaderCell],
    name_width: f32,
    fixed_width: f32,
    h_scroll: f32,
) -> Option<String> {
    let name_start = fixed_width - name_width;
    if x >= name_start && x < name_start + name_width {
        return Some("name".to_owned());
    }
    let mut offset = x - fixed_width + h_scroll;
    for header in headers.iter().filter(|header| !header.fixed) {
        if offset < header.width {
            return Some(header.key.clone());
        }
        offset -= header.width;
    }
    None
}

#[derive(Clone)]
struct RowView {
    id: u64,
    view_index: usize,
    fork: bool,
    name: String,
    owner: String,
    description: Option<String>,
    status_text: String,
    status_kind: StatusKind,
    updated: String,
    homepage: Option<(String, String)>,
    selected: bool,
    sync_selected: bool,
    top: f32,
}

#[component]
pub fn RepoTable() -> Element {
    let model = use_context::<AppModel>();
    let _ = (model.revision)();
    let theme = model.theme();
    let palette = theme.palette;

    let (cells, mut columns, table_width, view_len, all_selected, some_selected, sort, summaries) = {
        let state = model.state.borrow();
        (
            state.table.cells.clone(),
            state.columns(),
            state.table_width,
            state.view.len(),
            state.all_visible_selected(),
            state.selected_visible_count() > 0,
            state.sort,
            (
                state.table.name_summary.to_string(),
                state.table.behind_summary.to_string(),
                state.table.updated_summary.to_string(),
            ),
        )
    };

    let mut resize = use_signal(|| None::<ResizeState>);
    let mut resize_width = use_signal(|| 0f32);
    let mut scroll_drag = use_signal(|| Option::<ScrollDrag>::None);

    let resize_state = (resize)();
    let resizing_width = (resize_width)();
    if let Some(resize) = &resize_state
        && let Some(column) = columns.iter_mut().find(|column| column.key == resize.key)
    {
        column.width = resizing_width;
    }
    let name_width = columns
        .iter()
        .find(|column| column.key == "name")
        .map(|column| column.width)
        .unwrap_or(280.0)
        .max(1.0);
    let fixed_width = columns
        .iter()
        .filter(|column| column.fixed_left)
        .map(|column| column.width)
        .sum::<f32>();
    let body_height = (model.table_height)().max(120.0);
    let table_height = 52.0 + body_height;
    let row_height = 30.0;
    let scroll = (model.table_scroll)().max(0.0);
    let max_scroll = (cells.len() as f32 * row_height - body_height).max(0.0);
    let scroll = scroll.min(max_scroll);
    let start = ((scroll / row_height).floor() as usize).min(cells.len().saturating_sub(1));
    let visible = (body_height / row_height).ceil() as usize + 2;
    let end = (start + visible).min(cells.len());

    let non_fixed_width: f32 = columns
        .iter()
        .filter(|column| !column.fixed_left)
        .map(|column| column.width)
        .sum();
    // 纵向滚动条常显时盖在表格右侧 10px，可用横向宽度必须扣掉它。
    let scrollbar = if max_scroll > 0.0 { 10.0 } else { 0.0 };
    let scroll_area_width = (table_width - fixed_width - scrollbar).max(1.0);
    let max_h_scroll = (non_fixed_width - scroll_area_width).max(0.0);
    let h_scroll = (model.table_h_scroll)().clamp(0.0, max_h_scroll);

    let palette_for_rows = palette;
    let rows: Vec<RowView> = {
        let state = model.state.borrow();
        (start..end)
            .filter_map(|index| {
                let cell = state.table.cells.get(index)?;
                Some(row_view(
                    cell,
                    index,
                    scroll,
                    state.detail_id == Some(cell.id),
                    state.sync_selected.contains(&cell.id),
                ))
            })
            .collect()
    };

    let headers: Vec<HeaderCell> = columns
        .iter()
        .map(|column| {
            let summary = match column.key.as_str() {
                "name" => summaries.0.clone(),
                "status" => summaries.1.clone(),
                "updated" => summaries.2.clone(),
                _ => String::new(),
            };
            HeaderCell {
                key: column.key.clone(),
                label: column.label,
                width: column.width,
                fixed: column.fixed_left,
                summary,
                right: matches!(column.key.as_str(), "status" | "updated"),
            }
        })
        .collect();

    let ink = palette.ink.css();
    let muted = palette.muted.css();
    let faint = palette.faint.css();
    let accent = palette.accent.css();
    let stroke = palette.stroke.css();
    let background = palette.surface.css();
    let hover = palette.hover.css();
    let accent_selected = palette.accent.with_alpha(0.15).css();
    let scroll_thumb = palette.scroll_thumb.css();
    let name_font = theme.font(13.0);
    let owner_font = theme.font(12.0);
    let cell_font = theme.font(12.0);
    let summary_font = theme.font(15.0);
    let label_font = theme.font(12.0);
    let display = crate::theme::DISPLAY;
    let thumb_height = (body_height / (cells.len() as f32 * row_height).max(1.0) * body_height)
        .max(17.0)
        .min(body_height);
    let thumb_top = if max_scroll > 0.0 {
        scroll / max_scroll * (body_height - thumb_height)
    } else {
        0.0
    };
    let h_thumb_width = (scroll_area_width / non_fixed_width.max(1.0) * scroll_area_width)
        .max(17.0)
        .min(scroll_area_width);
    let h_thumb_left = if max_h_scroll > 0.0 {
        h_scroll / max_h_scroll * (scroll_area_width - h_thumb_width)
    } else {
        0.0
    };
    let scroll_drag_state = (scroll_drag)();
    let scroll_cursor = scroll_drag_state
        .as_ref()
        .map(|drag| {
            if drag.horizontal {
                "ew-resize"
            } else {
                "ns-resize"
            }
        })
        .unwrap_or("default");
    let menu_headers = headers.clone();
    let model_scroll_overlay = model.clone();

    let mut model_wheel = model.clone();
    let model_select_all = model.clone();
    let stop = move |event: MouseEvent| event.stop_propagation();

    rsx! {
        div {
            style: "position:relative;display:flex;flex-direction:column;width:100%;min-width:0;height:{table_height}px;",
            div {
                style: "height:52px;flex:0 0 52px;display:flex;align-items:stretch;border-bottom:1px solid {stroke};background:{background};position:relative;",
                div {
                    style: "position:absolute;left:0;top:0;bottom:0;width:{fixed_width}px;display:flex;align-items:stretch;",
                    div {
                        style: "width:36px;flex:0 0 36px;display:flex;align-items:center;justify-content:center;",
                        Checkbox {
                            checked: all_selected,
                            indeterminate: some_selected && !all_selected,
                            onchange: move |checked| {
                                model_select_all.update(|app| app.select_all_visible(checked));
                            }
                        }
                    }
                    for header in headers.iter().filter(|header| header.fixed && header.key != "select") {
                        {
                            let header = header.clone();
                            let model_sort = model.clone();
                            let model_menu = model.clone();
                            let key = header.key.clone();
                            let key_menu = header.key.clone();
                            let handle_key = header.key.clone();
                            let handle_key_dbl = header.key.clone();
                            let handle_width = header.width;
                            let handle_min = min_width(&handle_key);
                            let handle_max = max_width(&handle_key);
                            let sort_key = sort_key_for(&key);
                            let active = sort_key.is_some_and(|sort_key| sort.key == sort_key);
                            let label_color = if active { ink.clone() } else { muted.clone() };
                            let arrow = if active { Some(if sort.descending { Icon::ChevronDown } else { Icon::ChevronUp }) } else { None };
                            let resize_sig = resize;
                            let resize_width_sig = resize_width;
                            let model_fit = model.clone();
                            rsx! {
                                div {
                                    style: "position:relative;width:{header.width}px;flex:0 0 {header.width}px;padding:4px 10px 6px;display:flex;flex-direction:column;justify-content:flex-end;gap:2px;border-radius:4px;",
                                    class: "g-hover",
                                    onclick: move |_| {
                                        if let Some(sort_key) = sort_key {
                                            model_sort.update(|app| {
                                                let descending = app.sort.key == sort_key && !app.sort.descending;
                                                app.set_sort(sort_key, descending);
                                            });
                                        }
                                    },
                                    oncontextmenu: move |event| {
                                        event.prevent_default();
                                        let coords = event.client_coordinates();
                                        let mut model = model_menu.clone();
                                        model.update(|app| {
                                            app.open_repo_header_menu(&key_menu, coords.x as f32, coords.y as f32);
                                        });
                                    },
                                    if !header.summary.is_empty() {
                                        div { style: "font-family:{display};font-size:{summary_font}px;line-height:1.25;color:{ink};white-space:nowrap;overflow:hidden;text-overflow:ellipsis;", "{header.summary}" }
                                    }
                                    div {
                                        style: "display:flex;align-items:center;gap:4px;font-size:{label_font}px;color:{label_color};",
                                        span { "{header.label}" }
                                        if let Some(arrow) = arrow {
                                            IconView { icon: arrow, size: 12.0, color: label_color.clone() }
                                        }
                                    }
                                    div {
                                        style: "position:absolute;right:-3px;top:0;bottom:0;width:6px;cursor:col-resize;",
                                        onclick: stop,
                                        onmousedown: move |event| {
                                            event.stop_propagation();
                                            let coords = event.client_coordinates();
                                            let mut rs = resize_sig;
                                            rs.set(Some(ResizeState {
                                                key: handle_key.clone(),
                                                start_x: coords.x as f32,
                                                start_width: handle_width,
                                                min: handle_min,
                                                max: handle_max,
                                            }));
                                            let mut rw = resize_width_sig;
                                            rw.set(handle_width);
                                        },
                                        ondblclick: move |event| {
                                            event.stop_propagation();
                                            let mut model = model_fit.clone();
                                            let width = {
                                                let state = model.state.borrow();
                                                crate::app::fit_column_width(&state, &handle_key_dbl)
                                            };
                                            model.update(|app| app.set_column_width(&handle_key_dbl, width));
                                        },
                                    }
                                }
                            }
                        }
                    }
                }
                div {
                    style: "position:absolute;left:{fixed_width}px;right:0;top:0;bottom:0;overflow:hidden;",
                    div {
                        style: "height:100%;display:flex;align-items:stretch;transform:translateX(-{h_scroll}px);width:{non_fixed_width}px;",
                        for header in headers.iter().filter(|header| !header.fixed) {
                            {
                                let header = header.clone();
                                let model_sort = model.clone();
                                let model_menu = model.clone();
                                let key = header.key.clone();
                                let key_menu = header.key.clone();
                                let handle_key = header.key.clone();
                                let handle_key_dbl = header.key.clone();
                                let handle_width = header.width;
                                let handle_min = min_width(&handle_key);
                                let handle_max = max_width(&handle_key);
                                let sort_key = sort_key_for(&key);
                                let active = sort_key.is_some_and(|sort_key| sort.key == sort_key);
                                let label_color = if active { ink.clone() } else { muted.clone() };
                                let arrow = if active { Some(if sort.descending { Icon::ChevronDown } else { Icon::ChevronUp }) } else { None };
                                let justify = if header.right { "flex-end" } else { "flex-start" };
                                let text_align = if header.right { "right" } else { "left" };
                                let items_align = justify;
                                let resize_sig = resize;
                                let resize_width_sig = resize_width;
                                let model_fit = model.clone();
                                let model_drag = model.clone();
                                let model_suppress = model.clone();
                                let drag_key = header.key.clone();
                                let from_index = columns
                                    .iter()
                                    .position(|column| column.key == header.key)
                                    .unwrap_or(0);
                                rsx! {
                                    div {
                                        style: "position:relative;width:{header.width}px;flex:0 0 {header.width}px;padding:4px 10px 6px;display:flex;flex-direction:column;justify-content:flex-end;align-items:{items_align};gap:2px;border-radius:4px;",
                                        class: "g-hover",
                                        onmousedown: move |event| {
                                            if event.trigger_button() != Some(MouseButton::Primary) {
                                                return;
                                            }
                                            let coords = event.client_coordinates();
                                            let mut signal = model_drag.column_drag;
                                            signal.set(Some(ColumnDrag {
                                                key: drag_key.clone(),
                                                from: from_index,
                                                start_x: coords.x as f32,
                                                active: false,
                                            }));
                                        },
                                        onclick: move |_| {
                                            if (model_suppress.suppress_sort)() {
                                                let mut suppress = model_suppress.suppress_sort;
                                                suppress.set(false);
                                                return;
                                            }
                                            if let Some(sort_key) = sort_key {
                                                model_sort.update(|app| {
                                                    let descending = app.sort.key == sort_key && !app.sort.descending;
                                                    app.set_sort(sort_key, descending);
                                                });
                                            }
                                        },
                                        oncontextmenu: move |event| {
                                            event.prevent_default();
                                            let coords = event.client_coordinates();
                                            let mut model = model_menu.clone();
                                            model.update(|app| {
                                                app.open_repo_header_menu(&key_menu, coords.x as f32, coords.y as f32);
                                            });
                                        },
                                        if !header.summary.is_empty() {
                                            div { style: "font-family:{display};font-size:{summary_font}px;line-height:1.25;color:{ink};white-space:nowrap;overflow:hidden;text-overflow:ellipsis;text-align:{text_align};", "{header.summary}" }
                                        }
                                        div {
                                            style: "display:flex;align-items:center;gap:4px;justify-content:{justify};font-size:{label_font}px;color:{label_color};",
                                            span { "{header.label}" }
                                            if let Some(arrow) = arrow {
                                                IconView { icon: arrow, size: 12.0, color: label_color.clone() }
                                            }
                                        }
                                        div {
                                            style: "position:absolute;right:-3px;top:0;bottom:0;width:6px;cursor:col-resize;",
                                            onclick: stop,
                                            onmousedown: move |event| {
                                                event.stop_propagation();
                                                let coords = event.client_coordinates();
                                                let mut rs = resize_sig;
                                                rs.set(Some(ResizeState {
                                                    key: handle_key.clone(),
                                                    start_x: coords.x as f32,
                                                    start_width: handle_width,
                                                    min: handle_min,
                                                    max: handle_max,
                                                }));
                                                let mut rw = resize_width_sig;
                                                rw.set(handle_width);
                                            },
                                            ondblclick: move |event| {
                                                event.stop_propagation();
                                                let mut model = model_fit.clone();
                                                let width = {
                                                    let state = model.state.borrow();
                                                    crate::app::fit_column_width(&state, &handle_key_dbl)
                                                };
                                                model.update(|app| app.set_column_width(&handle_key_dbl, width));
                                            },
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            div {
                style: "position:relative;flex:1;min-height:0;overflow:hidden;",
                div {
                    style: "position:absolute;left:0;right:0;top:0;height:{row_height}px;",
                }
                // 空列表仍保留表头（GPUI 的 DataTable 行为），空态放在表体区域。
                if view_len == 0 {
                    div {
                        style: "position:absolute;left:0;right:0;top:0;bottom:0;display:flex;",
                        TableEmpty {}
                    }
                }
                for row in rows.iter() {
                    {
                        let row = row.clone();
                        let row_id = row.id;
                        let view_index = row.view_index;
                        let model_click = model.clone();
                        let model_check = model.clone();
                        let model_menu = model.clone();
                        let row_headers = menu_headers.clone();
                        let selected_bg = if row.selected { accent_selected.clone() } else if row.sync_selected { hover.clone() } else { "transparent".to_string() };
                        let status_color = palette_for_rows.status(row.status_kind).css();
                        rsx! {
                            div {
                                key: "{row.id}",
                                style: "position:absolute;left:0;right:0;top:{row.top}px;height:30px;display:flex;align-items:stretch;border-radius:4px;background:{selected_bg};",
                                class: "g-row",
                                onclick: move |_| model_click.update(|app| app.select_detail(row_id)),
                                oncontextmenu: move |event| {
                                    event.prevent_default();
                                    let coords = event.client_coordinates();
                                    let column = column_at(
                                        event.element_coordinates().x as f32,
                                        &row_headers,
                                        name_width,
                                        fixed_width,
                                        h_scroll,
                                    );
                                    let mut model = model_menu.clone();
                                    model.update(|app| {
                                        app.open_repo_row_menu(view_index, column.clone(), coords.x as f32, coords.y as f32);
                                    });
                                },
                                if row.selected {
                                    div { style: "position:absolute;left:0;top:8px;bottom:8px;width:3px;border-radius:1.5px;background:{accent};" }
                                }
                                div {
                                    style: "width:36px;flex:0 0 36px;display:flex;align-items:center;justify-content:center;",
                                    Checkbox {
                                        checked: row.sync_selected,
                                        onchange: move |checked| {
                                            let model = model_check.clone();
                                            model.update(|app| app.set_sync_selected(row_id, checked));
                                        }
                                    }
                                }
                                div {
                                    style: "width:{name_width}px;flex:0 0 {name_width}px;display:flex;align-items:center;gap:8px;padding:0 10px;min-width:0;",
                                    IconView { icon: if row.fork { Icon::GitFork } else { Icon::Book }, size: 16.0, color: if row.fork { accent.clone() } else { faint.clone() } }
                                    div {
                                        style: "display:flex;align-items:center;gap:6px;min-width:0;overflow:hidden;",
                                        span { style: "font-size:{name_font}px;color:{ink};white-space:nowrap;overflow:hidden;text-overflow:ellipsis;", "{row.name}" }
                                        span { style: "font-size:{owner_font}px;color:{muted};max-width:180px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;", "{row.owner}" }
                                    }
                                }
                                div {
                                    style: "position:absolute;left:{fixed_width}px;right:0;top:0;bottom:0;overflow:hidden;",
                                    div {
                                        style: "display:flex;height:100%;transform:translateX(-{h_scroll}px);width:{non_fixed_width}px;",
                                        for column in columns.iter().filter(|column| !column.fixed_left) {
                                            {
                                                let width = column.width;
                                                let key = column.key.as_str();
                                                let (content, justify, color) = match key {
                                                    "status" => (
                                                        rsx! {
                                                            div {
                                                                style: "display:flex;align-items:center;gap:7px;justify-content:flex-end;min-width:0;",
                                                                div { style: "width:7px;height:7px;border-radius:50%;background:{status_color};flex:0 0 auto;" }
                                                                span { style: "color:{ink};white-space:nowrap;overflow:hidden;text-overflow:ellipsis;", "{row.status_text}" }
                                                            }
                                                        },
                                                        "flex-end",
                                                        ink.clone(),
                                                    ),
                                                    "updated" => (
                                                        rsx! { span { style: "color:{muted};white-space:nowrap;overflow:hidden;text-overflow:ellipsis;", "{row.updated}" } },
                                                        "flex-end",
                                                        muted.clone(),
                                                    ),
                                                    "description" => (
                                                        match &row.description {
                                                            Some(description) => rsx! { span { style: "color:{muted};white-space:nowrap;overflow:hidden;text-overflow:ellipsis;", "{description}" } },
                                                            None => rsx! { span { style: "color:{faint};", "—" } },
                                                        },
                                                        "flex-start",
                                                        muted.clone(),
                                                    ),
                                                    "homepage" => (
                                                        match &row.homepage {
                                                            Some((label, url)) => {
                                                                let url = url.clone();
                                                                rsx! {
                                                                    button {
                                                                        class: "g-link",
                                                                        style: "color:{accent};font-size:{cell_font}px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;text-align:left;max-width:100%;",
                                                                        onclick: move |event| {
                                                                            event.stop_propagation();
                                                                            let _ = webbrowser::open(&url);
                                                                        },
                                                                        "{label}"
                                                                    }
                                                                }
                                                            }
                                                            None => rsx! { span { style: "color:{faint};", "—" } },
                                                        },
                                                        "flex-start",
                                                        accent.clone(),
                                                    ),
                                                    _ => (rsx! {}, "flex-start", muted.clone()),
                                                };
                                                rsx! {
                                                    div {
                                                        style: "width:{width}px;flex:0 0 {width}px;padding:0 10px;display:flex;align-items:center;justify-content:{justify};font-size:{cell_font}px;color:{color};min-width:0;overflow:hidden;",
                                                        {content}
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                if max_scroll > 0.0 {
                    div {
                        style: "position:absolute;right:0;top:0;bottom:0;width:10px;",
                        div {
                            class: "g-scroll-thumb",
                            style: "position:absolute;right:3px;top:{thumb_top:.2}px;width:4px;height:{thumb_height:.2}px;background:{scroll_thumb};border-radius:2px;",
                            onmousedown: move |event| {
                                event.stop_propagation();
                                let mut signal = scroll_drag;
                                signal.set(Some(ScrollDrag {
                                    start: event.client_coordinates().y as f32,
                                    start_value: scroll,
                                    travel: (body_height - thumb_height).max(1.0),
                                    max_value: max_scroll,
                                    horizontal: false,
                                }));
                            },
                        }
                    }
                }
                if max_h_scroll > 0.0 {
                    div {
                        style: "position:absolute;left:{fixed_width}px;right:0;bottom:0;height:10px;",
                        div {
                            class: "g-scroll-thumb",
                            style: "position:absolute;bottom:3px;left:{h_thumb_left:.2}px;width:{h_thumb_width:.2}px;height:4px;background:{scroll_thumb};border-radius:2px;",
                            onmousedown: move |event| {
                                event.stop_propagation();
                                let mut signal = scroll_drag;
                                signal.set(Some(ScrollDrag {
                                    start: event.client_coordinates().x as f32,
                                    start_value: h_scroll,
                                    travel: (scroll_area_width - h_thumb_width).max(1.0),
                                    max_value: max_h_scroll,
                                    horizontal: true,
                                }));
                            },
                        }
                    }
                }
            }
            if let Some(resize_state) = resize_state.clone() {
                {
                    let resize_move = resize_state.clone();
                    let resize_up = resize_state;
                    rsx! {
                        div {
                            style: "position:fixed;left:0;top:0;right:0;bottom:0;cursor:col-resize;",
                            onmousemove: move |event| {
                                let x = event.client_coordinates().x as f32;
                                let width = (resize_move.start_width + x - resize_move.start_x)
                                    .clamp(resize_move.min, resize_move.max);
                                let mut rw = resize_width;
                                rw.set(width);
                            },
                            onmouseup: move |_| {
                                let width = (resize_width)();
                                let key = resize_up.key.clone();
                                let mut model = model.clone();
                                model.update(|app| app.set_column_width(&key, width));
                                let mut rs = resize;
                                rs.set(None);
                            },
                            onmouseleave: move |_| {
                                // 指针移出窗口时没有 mouseup，必须主动结束拖拽。
                                let mut rs = resize;
                                rs.set(None);
                            },
                        }
                    }
                }
            }
            if let Some(drag) = scroll_drag_state.clone() {
                {
                    let drag_move = drag.clone();
                    let model_scroll = model_scroll_overlay.clone();
                    rsx! {
                        div {
                            style: "position:fixed;left:0;top:0;right:0;bottom:0;cursor:{scroll_cursor};",
                            onmousemove: move |event| {
                                let position = if drag_move.horizontal {
                                    event.client_coordinates().x as f32
                                } else {
                                    event.client_coordinates().y as f32
                                };
                                let value = (drag_move.start_value
                                    + (position - drag_move.start) / drag_move.travel
                                        * drag_move.max_value)
                                    .clamp(0.0, drag_move.max_value);
                                if drag_move.horizontal {
                                    let mut current = model_scroll.table_h_scroll;
                                    current.set(value);
                                    let mut target = model_scroll.h_scroll_target;
                                    target.set(value);
                                } else {
                                    let mut current = model_scroll.table_scroll;
                                    current.set(value);
                                    let mut target = model_scroll.scroll_target;
                                    target.set(value);
                                }
                            },
                            onmouseup: move |_| {
                                let mut signal = scroll_drag;
                                signal.set(None);
                            },
                            onmouseleave: move |_| {
                                let mut signal = scroll_drag;
                                signal.set(None);
                            },
                        }
                    }
                }
            }
        }
    }
}

fn row_view(
    cell: &RowCells,
    index: usize,
    scroll: f32,
    selected: bool,
    sync_selected: bool,
) -> RowView {
    RowView {
        id: cell.id,
        view_index: index,
        fork: cell.fork,
        name: cell.name.to_string(),
        owner: cell.owner.to_string(),
        description: cell
            .description
            .as_ref()
            .filter(|value| !value.is_empty())
            .map(|value| value.to_string()),
        status_text: cell.status_text.to_string(),
        status_kind: cell.status_kind,
        updated: cell.updated.to_string(),
        homepage: cell
            .homepage
            .as_ref()
            .map(|(label, url)| (label.to_string(), url.to_string())),
        selected,
        sync_selected,
        top: index as f32 * 30.0 - scroll,
    }
}

fn wheel_delta(delta: WheelDelta) -> (f32, f32) {
    match delta {
        WheelDelta::Pixels(value) => (value.x as f32, value.y as f32),
        WheelDelta::Lines(value) => (
            value.x as f32 * (100.0 / 3.0),
            value.y as f32 * (100.0 / 3.0),
        ),
        WheelDelta::Pages(value) => (value.x as f32 * 400.0, value.y as f32 * 400.0),
    }
}

#[component]
fn TableEmpty() -> Element {
    let model = use_context::<AppModel>();
    let _ = (model.revision)();
    let theme = model.theme();
    let palette = theme.palette;
    let title = theme.font(13.5);
    let hint = theme.font(12.5);
    let ink = palette.ink.css();
    let muted = palette.muted.css();
    rsx! {
        div {
            style: "display:flex;flex:1;flex-direction:column;align-items:center;justify-content:center;gap:10px;padding:24px;text-align:center;",
            IconView { icon: Icon::Inbox, size: 40.0, color: palette.faint.css() }
            div { style: "font-size:{title}px;color:{ink};", "暂无仓库" }
            div { style: "font-size:{hint}px;color:{muted};max-width:420px;line-height:1.5;", "选择一个 Token 后加载仓库，或调整搜索与筛选条件。" }
        }
    }
}
