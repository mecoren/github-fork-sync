//! 表格绘制：在单个 Canvas 内画表头、可见行、滚动条与列拖动反馈。
//! 几何与命中由 `table.rs` 提供，这里只负责把状态画出来。

use cpui::{Color, Font, Rect as PRect, Response};
use gfs_state::AppState;

use crate::icons;
use crate::table::{SCROLLBAR, TableView};
use crate::theme::Palette;
use crate::ui;

pub fn paint(
    ui: &mut cpui::Ui<'_>,
    table: &TableView,
    state: &AppState,
    palette: &Palette,
    display: cpui::FontKind,
) -> Response {
    let scale = state.settings.value.font_scale;
    let size = 13.0 * scale;
    let cell_size = 12.0 * scale;
    let body_font = Font::ui(size);
    let cell_font = Font::ui(cell_size);
    let summary_font = Font::new(display, 15.0 * scale);
    let origin = (table.rect.x, table.rect.y);
    let local = move |rect: crate::table::Rect| {
        PRect::new(rect.x - origin.0, rect.y - origin.1, rect.w, rect.h)
    };
    let palette = *palette;
    let width = table.rect.w;
    let height = table.rect.h;
    let header_h = table.metrics.header;

    ui.canvas(width, height).paint(move |p| {
        // 表头底部分隔线。
        p.rect(PRect::new(0.0, header_h - 1.0, width, 1.0), palette.stroke);
        // 选择列表头：全选三态复选框。
        if let Some(column) = table.columns.first()
            && column.key == "select"
        {
            let rect = local(table.column_rect(0));
            let selected = state.selected_visible_count();
            let all = state.all_visible_selected();
            ui::draw_checkbox(
                p,
                PRect::new(
                    rect.x + (rect.w - 16.0) / 2.0,
                    (header_h - 16.0) / 2.0,
                    16.0,
                    16.0,
                ),
                all,
                selected > 0 && !all,
                false,
                &palette,
            );
        }

        for (index, column) in table.columns.iter().enumerate() {
            if index == 0 {
                continue;
            }
            let rect = local(table.column_rect(index));
            if rect.right() <= 0.0 || rect.x >= width {
                continue;
            }
            let x = rect.x.max(0.0);
            let w = (rect.right().min(width) - x).max(0.0);
            if w <= 0.0 {
                continue;
            }
            if table.hover_column == Some(index) {
                p.rounded(PRect::new(x, 0.0, w, header_h - 1.0), 4.0, palette.hover);
            }
            let right = matches!(column.key.as_str(), "status" | "updated");
            let summary = match column.key.as_str() {
                "name" => state.table.name_summary.as_ref(),
                "status" => state.table.behind_summary.as_ref(),
                "updated" => state.table.updated_summary.as_ref(),
                _ => "",
            };
            // 与 GPUI 的两行表头一致：内容底部留 6px，标签 12px×1.4，
            // 汇总 15px×1.25，两者间隔 2px。
            let summary_height = 15.0 * scale * 1.25;
            let label_height = 12.0 * scale * ui::LINE;
            let label_top = header_h - 6.0 - label_height;
            let summary_top = label_top - 2.0 - summary_height;
            if !summary.is_empty() {
                ui::draw_text(
                    p,
                    summary_font,
                    PRect::new(x + 10.0, summary_top, (w - 20.0).max(0.0), summary_height),
                    summary,
                    palette.ink,
                    if right {
                        ui::Align::End
                    } else {
                        ui::Align::Start
                    },
                );
            }
            let sorted =
                gfs_state::sort_key_for(&column.key).is_some_and(|key| state.sort.key == key);
            let color = if sorted { palette.ink } else { palette.muted };
            let mut label_rect = PRect::new(x + 10.0, label_top, (w - 20.0).max(0.0), label_height);
            if sorted {
                label_rect.w = (label_rect.w - 16.0).max(0.0);
            }
            ui::draw_text(
                p,
                cell_font,
                label_rect,
                column.label,
                color,
                if right {
                    ui::Align::End
                } else {
                    ui::Align::Start
                },
            );
            if sorted {
                let icon = if state.sort.descending {
                    icons::Icon::ChevronDown
                } else {
                    icons::Icon::ChevronUp
                };
                ui::draw_icon(
                    p,
                    icon,
                    PRect::new(
                        x + w - 22.0,
                        label_top + (label_height - 12.0) / 2.0,
                        12.0,
                        12.0,
                    ),
                    palette.muted,
                );
            }
        }

        let row_height = table.metrics.row;
        let first = (table.scroll.offset.y / row_height).floor().max(0.0) as usize;
        let visible = (table.body.h / row_height).ceil() as usize + 2;
        let last = (first + visible).min(state.table.cells.len());
        for index in first..last {
            let Some(cells) = state.table.cells.get(index) else {
                continue;
            };
            let y = header_h + index as f32 * row_height - table.scroll.offset.y;
            if y + row_height <= header_h || y >= height {
                continue;
            }
            let selected = state.detail_id == Some(cells.id);
            let sync_selected = state.is_sync_selected(cells.id);
            if selected {
                p.rounded(
                    PRect::new(0.0, y, width, row_height),
                    4.0,
                    palette.accent.alpha(0.15),
                );
                p.rounded(PRect::new(0.0, y + 8.0, 3.0, 16.0), 2.0, palette.accent);
            } else if sync_selected || table.hover_row == Some(index) {
                p.rounded(PRect::new(0.0, y, width, row_height), 4.0, palette.hover);
            }

            for (column_index, column) in table.columns.iter().enumerate() {
                let rect = local(table.column_rect(column_index));
                if rect.right() <= 0.0 || rect.x >= width {
                    continue;
                }
                let x = rect.x;
                let w = rect.w;
                let cell_rect = PRect::new(x + 10.0, y, (w - 20.0).max(0.0), row_height);
                match column.key.as_str() {
                    "select" => ui::draw_checkbox(
                        p,
                        PRect::new(x + (w - 16.0) / 2.0, y + 7.0, 16.0, 16.0),
                        sync_selected,
                        false,
                        table.hover_row == Some(index),
                        &palette,
                    ),
                    "name" => {
                        if let Some(icon) = icons::from_state(if cells.fork {
                            gfs_state::Icon::GitFork
                        } else {
                            gfs_state::Icon::Book
                        }) {
                            ui::draw_icon(
                                p,
                                icon,
                                PRect::new(x + 10.0, y + 7.0, 16.0, 16.0),
                                if cells.fork {
                                    palette.accent
                                } else {
                                    palette.faint
                                },
                            );
                        }
                        let text_x = x + 34.0;
                        let room = (w - 44.0).max(0.0);
                        let owner_width = p.measure(cell_font, cells.owner.as_ref()).min(180.0);
                        let name_room = (room - owner_width - 6.0).max(0.0);
                        let shown = ui::fit_text(p, body_font, &cells.name, name_room);
                        let used = p.measure(body_font, &shown).min(name_room);
                        p.text(
                            body_font,
                            (text_x, y + (row_height - size * ui::LINE) / 2.0),
                            shown,
                            palette.ink,
                        );
                        ui::draw_text(
                            p,
                            cell_font,
                            PRect::new(text_x + used + 6.0, y, owner_width, row_height),
                            &cells.owner,
                            palette.muted,
                            ui::Align::Start,
                        );
                    }
                    "status" => {
                        let text_width = p.measure(cell_font, cells.status_text.as_ref());
                        let dot_x = (cell_rect.right() - text_width - 14.0).max(cell_rect.x);
                        ui::dot(
                            p,
                            (dot_x + 3.5, y + row_height / 2.0),
                            3.5,
                            palette.status(cells.status_kind),
                        );
                        ui::draw_text(
                            p,
                            cell_font,
                            PRect::new(
                                dot_x + 14.0,
                                y,
                                (cell_rect.right() - dot_x - 14.0).max(0.0),
                                row_height,
                            ),
                            &cells.status_text,
                            palette.ink,
                            ui::Align::Start,
                        );
                    }
                    "updated" => ui::draw_text(
                        p,
                        cell_font,
                        cell_rect,
                        &cells.updated,
                        palette.muted,
                        ui::Align::End,
                    ),
                    "description" => {
                        let (text, color) = match cells.description.as_ref() {
                            Some(description) => (description.as_ref(), palette.muted),
                            None => ("—", palette.faint),
                        };
                        ui::draw_text(p, cell_font, cell_rect, text, color, ui::Align::Start);
                    }
                    "homepage" => {
                        let (text, color) = match cells.homepage.as_ref() {
                            Some((label, _)) => (
                                label.as_ref(),
                                if table.homepage_hover_row == Some(index) {
                                    palette.ink
                                } else {
                                    palette.accent
                                },
                            ),
                            None => ("—", palette.faint),
                        };
                        ui::draw_text(p, cell_font, cell_rect, text, color, ui::Align::Start);
                    }
                    _ => {}
                }
            }
        }

        let track_v = PRect::new(
            width - SCROLLBAR,
            header_h,
            SCROLLBAR,
            (height - header_h).max(0.0),
        );
        let track_h = PRect::new(
            0.0,
            height - SCROLLBAR,
            (width - SCROLLBAR).max(0.0),
            SCROLLBAR,
        );
        ui::draw_scrollbar(
            p,
            track_v,
            table.scroll.offset.y,
            table.max_y(),
            table.body.h,
            table.rows_height.max(table.body.h),
            false,
            false,
            &palette,
        );
        ui::draw_scrollbar(
            p,
            track_h,
            table.scroll.offset.x,
            table.max_x(),
            (width - SCROLLBAR).max(0.0),
            table.scrollable_width.max(table.scroll_viewport),
            true,
            false,
            &palette,
        );

        if let Some(index) = table.edge_drag.or(table.edge_hover) {
            let rect = local(table.column_rect(index));
            let color = if table.edge_drag.is_some() {
                palette.accent
            } else {
                palette.accent.alpha(0.8)
            };
            p.rect(
                PRect::new(rect.right() - 2.0, 6.0, 2.0, (header_h - 12.0).max(0.0)),
                color,
            );
        }
        if let Some(drag) = table.drag.as_ref() {
            let pointer = (drag.pointer.0 - origin.0, drag.pointer.1 - origin.1);
            let ghost = PRect::new(pointer.0 + 10.0, pointer.1 + 8.0, 140.0, 26.0);
            p.rounded(ghost, 6.0, palette.flyout.alpha(0.9));
            ui::stroke_rounded(p, ghost, 6.0, 1.0, palette.stroke_strong);
            ui::draw_text(
                p,
                cell_font,
                PRect::new(ghost.x + 10.0, ghost.y, ghost.w - 20.0, ghost.h),
                &drag.label,
                palette.ink,
                ui::Align::Start,
            );
            if let Some(gap) = drag.gap {
                let x = if gap < table.columns.len() {
                    local(table.column_rect(gap)).x
                } else {
                    width
                };
                p.rect(
                    PRect::new(x - 1.0, 0.0, 2.0, header_h),
                    Color::hex(0x3b82f6),
                );
            }
        }
    })
}
