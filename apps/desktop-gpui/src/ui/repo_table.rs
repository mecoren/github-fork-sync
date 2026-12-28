use std::sync::Arc;

use gpui_kit::assets::IconName;
use gpui_kit::component::{
    Icon,
    table::{Column, TableDelegate, TableState},
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use gfs_model::StatusKind;
use gfs_session::table::{
    self, CELL_PADDING, NAME_MAX_WIDTH, NAME_MIN_WIDTH, RowCells, SELECT_WIDTH, TableData,
    column_description, column_label, default_width, max_width, min_width, sort_key_for,
};
use gfs_settings::TableLayout;

use crate::{
    app::ForkSyncApp,
    theme::{self, Palette},
    ui::widgets,
};

pub struct RepoDelegate {
    pub owner: WeakEntity<ForkSyncApp>,
    pub data: Arc<TableData>,
    columns: Vec<Column>,
    layout: TableLayout,
    name_width: f32,
    /// 最近一次右键按下所在的列，供行菜单的“复制当前列”使用。
    pub(crate) context_column: Option<SharedString>,
}

impl RepoDelegate {
    pub fn new(
        owner: WeakEntity<ForkSyncApp>,
        data: Arc<TableData>,
        layout: TableLayout,
        name_width: f32,
    ) -> Self {
        let name_width = name_width.clamp(NAME_MIN_WIDTH, NAME_MAX_WIDTH);
        Self {
            owner,
            data,
            columns: Self::build_columns(&layout, name_width),
            layout,
            name_width,
            context_column: None,
        }
    }

    pub fn layout(&self) -> &TableLayout {
        &self.layout
    }

    /// 当前可见列里某列的位置，用于菜单“自动调整此列宽度”。
    pub fn column_index(&self, key: &str) -> Option<usize> {
        self.columns.iter().position(|column| column.key == key)
    }

    /// 选择列之外、当前实际显示的列键。
    /// 名称列固定左侧，其余列按布局顺序排在选择列与名称列之后。
    fn build_columns(layout: &TableLayout, name_width: f32) -> Vec<Column> {
        // Argus 的单元格左右内边距为 10px；表头与单元格共用同一套 padding。
        let padding = gpui_kit::gpui::Edges {
            top: px(0.),
            right: px(CELL_PADDING),
            bottom: px(0.),
            left: px(CELL_PADDING),
        };
        let mut columns = vec![
            Column::new("select", "")
                .width(px(SELECT_WIDTH))
                .fixed_left()
                .resizable(false)
                .movable(false)
                .selectable(false),
        ];
        for key in table::visible_keys(layout) {
            let width = if key == "name" {
                name_width.clamp(NAME_MIN_WIDTH, NAME_MAX_WIDTH)
            } else {
                layout.width(&key).unwrap_or_else(|| default_width(&key))
            };
            let mut column = Column::new(key.clone(), column_label(&key))
                .width(px(width))
                .paddings(padding)
                .resizable(true)
                .movable(key != "name")
                .min_width(px(min_width(&key)))
                .max_width(px(max_width(&key)));
            if key == "name" {
                column = column.fixed_left().movable(false);
            }
            columns.push(column);
        }
        columns
    }

    /// 应用新的列布局。返回是否重建了列（需要刷新表格）。
    pub fn apply_layout(&mut self, layout: TableLayout, name_width: f32) -> bool {
        let name_width = name_width.clamp(NAME_MIN_WIDTH, NAME_MAX_WIDTH);
        let changed = self.layout != layout || (self.name_width - name_width).abs() > 2.;
        if changed {
            self.layout = layout;
            self.name_width = name_width;
            self.columns = Self::build_columns(&self.layout, name_width);
        }
        changed
    }

    /// 保存表格回报的运行时列宽：名称列只在用户确实改过它时记录覆盖值，
    /// 其余列始终记录，这样窗口缩放时名称列仍能自动填满。
    pub fn apply_widths(&mut self, widths: &[Pixels]) -> TableLayout {
        for (index, width) in widths.iter().enumerate() {
            let Some(column) = self.columns.get_mut(index) else {
                break;
            };
            let key = column.key.to_string();
            if key == "select" {
                continue;
            }
            let current = f32::from(column.width);
            if key != "name" || (current - f32::from(*width)).abs() > 0.5 {
                self.layout.widths.insert(key, f32::from(*width));
            }
            column.width = *width;
        }
        self.layout.clone()
    }

    /// 双击列右缘时按当前可见行测量列宽；返回值不含单元格左右内边距，
    /// 组件会加上 `Column::paddings` 并按 min/max 收口。
    fn fitted_width(&self, key: &str, window: &Window) -> f32 {
        let mut width = measure_text(
            window,
            column_label(key),
            theme::font(12.),
            FontWeight::NORMAL,
        );
        if sort_key_for(key).is_some() {
            // 可排序列的表头还画 12 px 的排序箭头和 3 px 间距。
            width += 15.;
        }
        let mut widest: f32 = 0.;
        for cells in self.data.cells.iter() {
            let cell = match key {
                "name" => {
                    let name =
                        measure_text(window, &cells.name, theme::font(13.5), theme::LABEL_WEIGHT);
                    let owner =
                        measure_text(window, &cells.owner, theme::font(12.), FontWeight::NORMAL);
                    // 图标 26 + 间距 9 + 名称 + 间距 6 + 用户。
                    26. + 9. + name + 6. + owner
                }
                "status" => {
                    // 状态符号 13 + 间距 6 + 文字。
                    13. + 6.
                        + measure_text(
                            window,
                            &cells.status_text,
                            theme::font(12.5),
                            FontWeight::NORMAL,
                        )
                }
                "updated" => {
                    measure_text(window, &cells.updated, theme::font(12.), FontWeight::NORMAL)
                }
                "description" => measure_text(
                    window,
                    cells.description.as_deref().unwrap_or("—"),
                    theme::font(12.),
                    FontWeight::NORMAL,
                ),
                "homepage" => measure_text(
                    window,
                    cells
                        .homepage
                        .as_ref()
                        .map(|(label, _)| &**label)
                        .unwrap_or("—"),
                    theme::font(12.),
                    FontWeight::NORMAL,
                ),
                _ => 0.,
            };
            widest = widest.max(cell);
        }
        (width.max(widest) + 2.).ceil()
    }
}

/// 把可见列的当前顺序写回完整列顺序；隐藏列保留原来的相对位置，
/// 重新显示时不会被挤到末尾。
fn reordered_order(layout: &TableLayout, visible_movable: &[String]) -> Vec<String> {
    table::reordered_order(layout, visible_movable)
}

/// 用界面字体测量一行文字宽度；中文字体回退与根视图一致。
fn measure_text(window: &Window, text: &str, size: Pixels, weight: FontWeight) -> f32 {
    if text.is_empty() {
        return 0.;
    }
    let mut font = gpui_kit::font(theme::sans());
    font.weight = weight;
    font.fallbacks = Some(FontFallbacks::from_fonts(vec![
        "Microsoft YaHei UI".to_owned(),
        "Segoe UI Symbol".to_owned(),
    ]));
    let run = TextRun {
        len: text.len(),
        font,
        color: Hsla::default(),
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    f32::from(
        window
            .text_system()
            .layout_line(text, size, &[run], None)
            .width,
    )
    .ceil()
}

impl TableDelegate for RepoDelegate {
    fn columns_count(&self, _cx: &App) -> usize {
        self.columns.len()
    }

    fn rows_count(&self, _cx: &App) -> usize {
        self.data.len()
    }

    fn column(&self, index: usize, _cx: &App) -> Column {
        self.columns[index].clone()
    }

    fn move_column(
        &mut self,
        from: usize,
        to: usize,
        _window: &mut Window,
        _cx: &mut Context<TableState<Self>>,
    ) {
        // 选择列与名称列固定在左侧，不参与换位。
        if from < 2
            || to < 2
            || from >= self.columns.len()
            || to >= self.columns.len()
            || from == to
        {
            return;
        }
        let column = self.columns.remove(from);
        self.columns.insert(to, column);
        let visible: Vec<String> = self
            .columns
            .iter()
            .skip(2)
            .map(|column| column.key.to_string())
            .collect();
        self.layout.order = reordered_order(&self.layout, &visible);
    }

    fn fit_column(
        &mut self,
        col_ix: usize,
        window: &mut Window,
        _cx: &mut Context<TableState<Self>>,
    ) -> Option<Pixels> {
        let key = self.columns.get(col_ix)?.key.to_string();
        if key == "select" {
            return None;
        }
        Some(px(self.fitted_width(&key, window)))
    }

    fn render_th(
        &mut self,
        col_ix: usize,
        _window: &mut Window,
        cx: &mut Context<TableState<Self>>,
    ) -> impl IntoElement {
        let palette = Palette::current(cx);
        if col_ix == 0 {
            if palette.amie.is_some() {
                // 左槽留给 01… 序号；全选圆形勾选框放到上方「全天栏」卡。
                return div().size_full().into_any_element();
            }
            let owner = self.owner.clone();
            let (all, some) = self
                .owner
                .upgrade()
                .map(|app| {
                    let app = app.read(cx);
                    (app.all_visible_selected(), app.selected_visible_count() > 0)
                })
                .unwrap_or((false, false));
            return div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .child(select_all_checkbox(&palette, all, some, owner))
                .into_any_element();
        }
        let Some(key) = self.columns.get(col_ix).map(|column| column.key.clone()) else {
            return div().into_any_element();
        };
        let label = self.columns[col_ix].name.clone();
        // Linear 式单行表头：12pt ink-3 列名，排序激活时转 ink 并带箭头。
        let right = matches!(key.as_str(), "status" | "updated");
        let sort_key = sort_key_for(&key);
        let (active, descending) = self
            .owner
            .upgrade()
            .map(|app| {
                let sort = app.read(cx).sort;
                (sort_key.is_some_and(|key| sort.key == key), sort.descending)
            })
            .unwrap_or((false, false));
        let framework = palette.framework.is_some();
        let figma = palette.figma.is_some();
        if let Some(pd) = palette.playdate {
            // Playdate 屏内表头：像素黑 Semibold 列名，激活列带像素箭头。
            let mut col = div()
                .w_full()
                .h_full()
                .flex()
                .items_center()
                .when(right, |this| this.justify_end());
            col = col.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(4.))
                    .whitespace_nowrap()
                    .text_size(theme::font(11.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(pd.pixel)
                    .child(label)
                    .when(active, |this| {
                        this.child(crate::ui::playdate::pixel_text(
                            if descending { "↓" } else { "↑" },
                            2.,
                            pd.pixel,
                        ))
                    }),
            );
            return col.into_any_element();
        }
        let content = if palette.amie.is_some() {
            crate::ui::amie_pages::repo_th_label(
                &palette,
                key.as_str(),
                label.clone(),
                right,
                active,
                descending,
            )
        } else if palette.procreate.is_some() {
            crate::ui::procreate_pages::repo_th_label(
                &palette,
                key.as_str(),
                label.clone(),
                right,
                active,
                descending,
            )
        } else if palette.tailscale.is_some() {
            crate::ui::tailscale_pages::repo_th_label(
                &palette,
                key.as_str(),
                label.clone(),
                right,
                active,
                descending,
            )
        } else if palette.playstation.is_some() {
            // PlayStation 表头：10.5 Medium 宽字距 Mist 列名，激活列转白并带排序箭头。
            let mut col = div()
                .w_full()
                .h_full()
                .flex()
                .items_center()
                .when(right, |this| this.justify_end());
            col = col.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(4.))
                    .whitespace_nowrap()
                    .font_family(crate::ui::playstation::sans())
                    .text_size(theme::font(10.5))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(if active { palette.ink } else { palette.ink2 })
                    .child(crate::ui::playstation::wide_label(&label))
                    .when(active, |this| {
                        this.child(
                            Icon::new(if descending {
                                IconName::ChevronDown
                            } else {
                                IconName::ChevronUp
                            })
                            .size(px(10.))
                            .text_color(palette.accent_ink),
                        )
                    }),
            );
            col
        } else if palette.monzo.is_some() {
            // Monzo 账本表头：12.5 slate Semibold，激活列转深海军蓝并带小箭头，无硬框。
            let mut col = div()
                .w_full()
                .h_full()
                .flex()
                .items_center()
                .when(right, |this| this.justify_end());
            col = col.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(4.))
                    .whitespace_nowrap()
                    .font_family(crate::ui::monzo::sans())
                    .text_size(theme::font(12.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(if active { palette.ink } else { palette.ink2 })
                    .child(label)
                    .when(active, |this| {
                        this.child(div().text_color(palette.ink).child(if descending {
                            "↓"
                        } else {
                            "↑"
                        }))
                    }),
            );
            col
        } else if palette.ikea.is_some() {
            // IKEA 货架牌表头：11 Bold 粗体墨三列名，激活列转墨并带动作蓝小箭头。
            let mut col = div()
                .w_full()
                .h_full()
                .flex()
                .items_center()
                .when(right, |this| this.justify_end());
            col = col.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(3.))
                    .whitespace_nowrap()
                    .text_size(theme::font(11.))
                    .font_weight(FontWeight::BOLD)
                    .text_color(if active { palette.ink } else { palette.ink3 })
                    .child(label)
                    .when(active, |this| {
                        this.child(
                            Icon::new(if descending {
                                IconName::ChevronDown
                            } else {
                                IconName::ChevronUp
                            })
                            .size(px(11.))
                            .text_color(palette.ikea.map_or(palette.accent, |skin| skin.blue)),
                        )
                    }),
            );
            col
        } else if let Some(rm) = palette.remarkable {
            // 纸墨表头：12px 句子式小字，未选 Graphite、激活列墨色 + 墨色排序箭头。
            let mut col = div()
                .w_full()
                .h_full()
                .flex()
                .items_center()
                .when(right, |this| this.justify_end());
            col = col.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(3.))
                    .whitespace_nowrap()
                    .text_size(theme::font(12.))
                    .font_weight(FontWeight::NORMAL)
                    .text_color(if active { rm.ink } else { rm.graphite })
                    .child(label)
                    .when(active, |this| {
                        this.child(
                            Icon::new(if descending {
                                IconName::ChevronDown
                            } else {
                                IconName::ChevronUp
                            })
                            .size(px(11.))
                            .text_color(rm.ink),
                        )
                    }),
            );
            col
        } else if palette.nomos.is_some() {
            // Nomos 规格表表头：11 Medium 石墨灰列名，激活列转墨并带蓝钢小箭头。
            let mut col = div()
                .w_full()
                .h_full()
                .flex()
                .items_center()
                .when(right, |this| this.justify_end());
            col = col.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(3.))
                    .whitespace_nowrap()
                    .text_size(theme::font(11.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(if active { palette.ink } else { palette.ink3 })
                    .child(label)
                    .when(active, |this| {
                        this.child(
                            Icon::new(if descending {
                                IconName::ChevronDown
                            } else {
                                IconName::ChevronUp
                            })
                            .size(px(10.))
                            .text_color(palette.nomos.map_or(palette.accent, |skin| skin.blue)),
                        )
                    }),
            );
            col
        } else if palette.teenage.is_some() {
            // TE 规格表表头：小写英文列名、细字、墨三；激活列转墨并带排序箭头。
            let word = match key.as_str() {
                "name" => "name",
                "status" => "status",
                "updated" => "updated",
                "description" => "description",
                "homepage" => "homepage",
                _ => "",
            };
            let mut col = div()
                .w_full()
                .h_full()
                .flex()
                .items_center()
                .when(right, |this| this.justify_end());
            col = col.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(3.))
                    .whitespace_nowrap()
                    .text_size(theme::font(11.))
                    .font_weight(FontWeight::LIGHT)
                    .text_color(if active { palette.ink } else { palette.ink2 })
                    .child(word)
                    .when(active, |this| {
                        this.child(
                            Icon::new(if descending {
                                IconName::ChevronDown
                            } else {
                                IconName::ChevronUp
                            })
                            .size(px(11.))
                            .text_color(palette.ink2),
                        )
                    }),
            );
            col
        } else if let Some(feishu) = palette.feishu {
            // Feishu 表格表头：12 Medium 字段名，激活列转主蓝；无竖线、无斑马纹。
            let mut col = div()
                .w_full()
                .h_full()
                .flex()
                .items_center()
                .when(right, |this| this.justify_end());
            col = col.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(3.))
                    .whitespace_nowrap()
                    .text_size(theme::font(12.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(if active { feishu.primary } else { palette.ink3 })
                    .child(label)
                    .when(active, |this| {
                        this.child(
                            Icon::new(if descending {
                                IconName::ChevronDown
                            } else {
                                IconName::ChevronUp
                            })
                            .size(px(11.))
                            .text_color(feishu.primary),
                        )
                    }),
            );
            col
        } else if framework {
            // Framework 规格表表头：11.5 Medium 丝印列名，无斑马纹、无竖线。
            let mut col = div()
                .w_full()
                .h_full()
                .flex()
                .items_center()
                .when(right, |this| this.justify_end());
            col = col.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(3.))
                    .whitespace_nowrap()
                    .text_size(theme::font(11.5))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(if active { palette.ink } else { palette.ink3 })
                    .child(label)
                    .when(active, |this| {
                        this.child(
                            Icon::new(if descending {
                                IconName::ChevronDown
                            } else {
                                IconName::ChevronUp
                            })
                            .size(px(11.))
                            .text_color(palette.ink3),
                        )
                    }),
            );
            col
        } else if figma {
            // Figma 表头：可汇总列先显示 15px 汇总值，再显示 11px ink-3 列名。
            let summary: Option<String> = match key.as_str() {
                "name" => Some(self.data.name_summary.to_string()),
                "status" => Some(self.data.behind_summary.to_string()),
                "updated" => Some(self.data.updated_summary.to_string()),
                _ => None,
            };
            let mut col = div()
                .w_full()
                .h_full()
                .flex()
                .flex_col()
                .justify_end()
                .gap(px(2.))
                .when(right, |this| this.items_end());
            if let Some(summary) = summary {
                col = col.child(
                    div()
                        .whitespace_nowrap()
                        .font_family(theme::display())
                        .text_size(theme::font(15.))
                        .font_weight(FontWeight::NORMAL)
                        .line_height(relative(1.2))
                        .text_color(palette.ink)
                        .child(summary),
                );
            }
            col.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(2.))
                    .whitespace_nowrap()
                    .text_size(theme::font(11.))
                    .line_height(relative(1.3))
                    .text_color(if active { palette.ink } else { palette.ink3 })
                    .child(label)
                    .when(active, |this| {
                        this.child(
                            Icon::new(if descending {
                                IconName::ChevronDown
                            } else {
                                IconName::ChevronUp
                            })
                            .size(px(11.))
                            .text_color(palette.ink3),
                        )
                    }),
            )
        } else {
            let mut content = div()
                .w_full()
                .h_full()
                .flex()
                .items_center()
                .when(right, |this| this.justify_end());
            content = content.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(3.))
                    .whitespace_nowrap()
                    .text_size(theme::font(if palette.glass_effect { 12.5 } else { 12. }))
                    .text_color(if active {
                        palette.ink
                    } else if palette.glass_effect {
                        palette.ink2
                    } else {
                        palette.ink3
                    })
                    .font_weight(if palette.glass_effect {
                        FontWeight::MEDIUM
                    } else {
                        theme::LABEL_WEIGHT
                    })
                    .child(label)
                    .when(active, |this| {
                        this.child(
                            Icon::new(if descending {
                                IconName::ChevronDown
                            } else {
                                IconName::ChevronUp
                            })
                            .size(px(12.))
                            .text_color(palette.ink3),
                        )
                    }),
            );
            content
        };

        let owner = self.owner.clone();
        // 菜单打开时卸掉表头 tooltip：右键后指针仍停在表头，提示层会盖住菜单。
        let menu_open = self
            .owner
            .upgrade()
            .is_some_and(|app| app.read(cx).table_menu.is_some());
        // 与 Argus 一致：表头悬浮提示说明这一列的含义，而不是操作说明。
        let description = column_description(&key);
        // 表头内容被单元格的左右内边距缩进；用一个负 inset 的透明命中层铺满
        // 整个单元格，承载主题色悬浮底色、按下色与提示，绘制时由单元格裁切。
        let mut hit = div()
            .id(("repo-th-hit", col_ix))
            .absolute()
            .left(px(-CELL_PADDING))
            .right(px(-CELL_PADDING))
            .top(px(0.))
            .bottom(px(0.))
            .rounded(px(palette.shape.table_radius))
            .cursor_pointer()
            .hover(move |style| style.bg(palette.hover))
            .active(move |style| {
                style.bg(if figma {
                    palette.press
                } else {
                    palette.surface2
                })
            });
        if !menu_open {
            hit = hit.tooltip(crate::ui::widgets::text_tooltip(description));
        }
        if let Some(sort_key) = sort_key {
            let owner = owner.clone();
            hit = hit.on_click(move |event, window, cx| {
                // 右键交给上下文菜单，不触发排序。
                if !event.standard_click() {
                    return;
                }
                let owner = owner.clone();
                window.defer(cx, move |_, cx| {
                    let _ = owner.update(cx, |app, cx| {
                        let descending = if app.sort.key == sort_key {
                            !app.sort.descending
                        } else {
                            false
                        };
                        app.set_sort(sort_key, descending, cx);
                    });
                });
            });
        }
        let menu_owner = owner;
        let menu_key = key.to_string();
        let hit = hit.on_mouse_down(
            MouseButton::Right,
            cx.listener(move |_, event: &MouseDownEvent, window, cx| {
                cx.stop_propagation();
                let owner = menu_owner.clone();
                let key = menu_key.clone();
                let position = event.position;
                window.defer(cx, move |_, cx| {
                    let _ =
                        owner.update(cx, |app, cx| app.open_repo_header_menu(&key, position, cx));
                });
            }),
        );
        let header_bounds = self
            .owner
            .upgrade()
            .map(|app| app.read(cx).repo_header_bounds.clone());
        let mut header = div().relative().w_full().h_full().child(hit).child(content);
        if let Some(bounds_map) = header_bounds {
            // 回填表头整格的窗口坐标（首个孩子就是铺满整格的命中层），
            // 列宽拖拽时主题色指示线按它定位并跟随列宽。
            header = header.on_children_prepainted(move |children, _, _| {
                if let Some(bounds) = children.first() {
                    bounds_map.borrow_mut().insert(col_ix, *bounds);
                }
            });
        }
        header.id(("repo-th", col_ix)).into_any_element()
    }

    fn render_tr(
        &mut self,
        row_ix: usize,
        _window: &mut Window,
        cx: &mut Context<TableState<Self>>,
    ) -> Stateful<Div> {
        let palette = Palette::current(cx);
        let Some(cells) = self.data.cells.get(row_ix) else {
            return div().id(("repo-row-missing", row_ix));
        };
        let id = cells.id;
        let owner = self.owner.clone();
        let menu_owner = owner.clone();
        // 每帧每行只升级一次实体：读取详情选中与同步勾选。
        let (detail_selected, sync_selected) = self
            .owner
            .upgrade()
            .map(|app| {
                let app = app.read(cx);
                (app.detail_id == Some(id), app.is_sync_selected(id))
            })
            .unwrap_or((false, false));
        if palette.amie.is_some() {
            let has_detail = self
                .owner
                .upgrade()
                .is_some_and(|owner| owner.read(cx).detail_id.is_some());
            return crate::ui::amie_pages::repo_row(
                &self.owner,
                &palette,
                row_ix,
                cells,
                detail_selected,
                has_detail,
                cx,
            );
        }
        if palette.procreate.is_some() {
            return crate::ui::procreate_pages::repo_row(
                &self.owner,
                &palette,
                row_ix,
                cells,
                detail_selected,
                sync_selected,
                cx,
            );
        }
        if palette.tailscale.is_some() {
            return crate::ui::tailscale_pages::repo_row(
                &self.owner,
                &palette,
                row_ix,
                cells,
                detail_selected,
                sync_selected,
                cx,
            );
        }
        let figma_skin = palette.figma;
        let figma = figma_skin.is_some();
        let framework_skin = palette.framework;
        let feishu_skin = palette.feishu;
        let teenage_skin = palette.teenage;
        let teenage = teenage_skin.is_some();
        let nomos_skin = palette.nomos;
        let nomos = nomos_skin.is_some();
        let ikea_skin = palette.ikea;
        let ikea = ikea_skin.is_some();
        let monzo_skin = palette.monzo;
        let monzo = monzo_skin.is_some();
        let playstation_skin = palette.playstation;
        let playstation = playstation_skin.is_some();
        let remarkable_skin = palette.remarkable;
        let playdate_skin = palette.playdate;
        let playdate = playdate_skin.is_some();
        let feishu = feishu_skin.is_some();
        div()
            .id(SharedString::from(cells.row_id.clone()))
            .relative()
            .rounded(px(0.))
            .when(nomos, |this| {
                this.border_b_1()
                    .border_color(nomos_skin.map_or(palette.hairline, |skin| skin.rule_soft))
            })
            .when(remarkable_skin.is_some(), |this| {
                this.border_b_1()
                    .border_color(remarkable_skin.map_or(palette.hairline, |skin| skin.rule))
            })
            .when(teenage, |this| {
                this.border_b_1()
                    .border_color(teenage_skin.map_or(palette.hairline, |skin| skin.rule))
            })
            .when(framework_skin.is_some(), |this| {
                this.border_b_1().border_color(palette.hairline)
            })
            .when(feishu, |this| {
                this.border_b_1()
                    .border_color(feishu_skin.map_or(palette.hairline, |skin| skin.line_soft))
            })
            .when(ikea, |this| {
                this.border_b_1()
                    .border_color(ikea_skin.map_or(palette.hairline, |skin| skin.line))
            })
            .when(playstation, |this| {
                this.border_b_1().border_color(palette.hairline)
            })
            .text_color(
                if figma
                    || framework_skin.is_some()
                    || feishu
                    || teenage
                    || nomos
                    || ikea
                    || monzo
                    || playstation
                    || remarkable_skin.is_some()
                {
                    palette.ink
                } else {
                    palette.ink2
                },
            )
            .when(detail_selected, |this| {
                if playdate {
                    // Playdate：选中行整条翻成像素黑反白条（银灰字），每屏最多一个反白选中。
                    this.bg(playdate_skin.map_or(palette.ink, |skin| skin.pixel))
                        .text_color(playdate_skin.map_or(palette.canvas, |skin| skin.screen))
                } else if let Some(skin) = monzo_skin {
                    // Monzo：选中行垫海军蓝 8% 淡胶囊色（与 Liquid Glass 选中项一致）。
                    this.bg(skin.glass_pill).text_color(palette.ink)
                } else if let Some(skin) = playstation_skin {
                    // PlayStation：选中行垫 Glow 10% 玻璃高亮，保持白字，由左侧 PS Blue 短针指位。
                    this.bg(skin.row_selected).text_color(palette.ink)
                } else if let Some(skin) = remarkable_skin {
                    // 抽出来放在最上面的一页纸：Sheet 纸色 + 左侧墨线，不铺彩色选中底。
                    this.bg(skin.sheet).text_color(palette.ink)
                } else if let Some(skin) = ikea_skin {
                    // IKEA 货架行：浅灰货架底 + 粗体墨字。
                    this.bg(skin.shelf).text_color(palette.ink)
                } else if nomos {
                    // 页面就是表盘：选中行不铺底色，只由左侧短蓝针指出。
                    this.text_color(palette.ink)
                } else if let Some(skin) = teenage_skin {
                    this.bg(skin.body).text_color(palette.ink)
                } else if let Some(skin) = feishu_skin {
                    this.bg(skin.blue_wash).text_color(palette.ink)
                } else if let Some(skin) = framework_skin {
                    this.bg(skin.orange_wash).text_color(palette.ink)
                } else if let Some(skin) = figma_skin {
                    this.bg(skin.select_tint).text_color(palette.ink)
                } else {
                    this.bg(palette.accent.opacity(0.14))
                        .text_color(palette.ink)
                }
            })
            .when(!detail_selected && sync_selected, |this| {
                if remarkable_skin.is_some() {
                    this.bg(palette.hover)
                } else if playdate || monzo || playstation {
                    this
                } else if ikea {
                    this.bg(ikea_skin.map_or(palette.hover, |skin| skin.shelf))
                } else if nomos {
                    this
                } else if teenage {
                    this.bg(palette.hover)
                } else {
                    match (framework_skin, figma_skin) {
                        (Some(_), _) => this.bg(palette.hover),
                        (None, Some(skin)) => this.bg(skin.row_sync),
                        (None, None) => this.bg(palette.hover),
                    }
                }
            })
            .when(playdate && !detail_selected, |this| {
                // Playdate：行间 25% 点阵抖动分隔（2pt 高）。
                this.child(
                    div()
                        .absolute()
                        .left(px(8.))
                        .right(px(8.))
                        .bottom_0()
                        .h(px(2.))
                        .child(crate::ui::playdate::dither_canvas(
                            playdate_skin.map_or(palette.ink, |skin| skin.pixel),
                            crate::ui::playdate::Dither::Quarter,
                            2.,
                        )),
                )
            })
            .when(detail_selected, |this| {
                if let Some(skin) = remarkable_skin {
                    this.child(
                        div()
                            .absolute()
                            .left(px(0.))
                            .top(px(14.))
                            .bottom(px(14.))
                            .w(px(2.))
                            .bg(skin.ink),
                    )
                } else if playdate {
                    // Playdate：选中行本身就是反白条（像素黑底 + 银灰字），不再画额外标记。
                    this
                } else if let Some(skin) = ikea_skin {
                    // IKEA：当前行左侧 3pt 动作蓝短针（数据高亮）。
                    this.child(
                        div()
                            .absolute()
                            .left(px(0.))
                            .top(px(8.))
                            .bottom(px(8.))
                            .w(px(3.))
                            .bg(skin.blue),
                    )
                } else if let Some(skin) = nomos_skin {
                    // Nomos：当前行只由左侧 2pt × 20 的蓝钢短针指出。
                    this.child(
                        div()
                            .absolute()
                            .left(px(0.))
                            .top(px(12.))
                            .bottom(px(12.))
                            .w(px(2.))
                            .bg(skin.blue),
                    )
                } else if let Some(skin) = teenage_skin {
                    // TE：当前行只亮一颗 6pt 橙色 LED，不铺橙色大面积底。
                    this.child(
                        div()
                            .absolute()
                            .left(px(6.))
                            .top(px(19.))
                            .size(px(6.))
                            .rounded_full()
                            .bg(skin.orange),
                    )
                } else if let Some(skin) = feishu_skin {
                    // Feishu：选中行浅蓝底 + 左侧 2pt 主蓝竖线（上下各留 9px）。
                    this.child(
                        div()
                            .absolute()
                            .left(px(0.))
                            .top(px(9.))
                            .bottom(px(9.))
                            .w(px(2.))
                            .rounded(px(1.))
                            .bg(skin.primary),
                    )
                } else if let Some(skin) = framework_skin {
                    // 每屏唯一一处工业橙：2pt 竖线标出当前仓库。
                    this.child(
                        div()
                            .absolute()
                            .left(px(0.))
                            .top(px(0.))
                            .bottom(px(0.))
                            .w(px(2.))
                            .bg(skin.orange),
                    )
                } else if let Some(skin) = playstation_skin {
                    // PlayStation：选中行左侧 3pt PS Blue 短针（上下各留 12pt），不铺大面积色块。
                    this.child(
                        div()
                            .absolute()
                            .left(px(0.))
                            .top(px(12.))
                            .bottom(px(12.))
                            .w(px(3.))
                            .rounded(px(1.5))
                            .bg(skin.ps_blue),
                    )
                } else if monzo {
                    // Monzo 选中行只用淡胶囊底，不画左侧硬竖条。
                    this
                } else {
                    let (top, width, radius) = if figma { (7., 3., 2.) } else { (10., 2., 1.) };
                    this.child(
                        div()
                            .absolute()
                            .left(px(0.))
                            .top(px(top))
                            .bottom(px(top))
                            .w(px(width))
                            .rounded(px(radius))
                            .bg(palette.accent),
                    )
                }
            })
            .when(monzo, |this| {
                // 一条连续的 LedgerGroup 发丝线：起点在头像右缘外 6px（SELECT_WIDTH + CELL_PADDING
                // + pl 6 + 头像 44 + 余 6），贯穿所有内容列到行右缘，不穿头像与勾选圈。
                let line_left = SELECT_WIDTH + CELL_PADDING + 56.;
                this.child(
                    div()
                        .absolute()
                        .left(px(line_left))
                        .right_0()
                        .bottom_0()
                        .h(px(1.))
                        .bg(palette.hairline),
                )
            })
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |state, event: &MouseDownEvent, window, cx| {
                    cx.stop_propagation();
                    let owner = menu_owner.clone();
                    let column = state
                        .delegate_mut()
                        .context_column
                        .take()
                        .map(|key| key.to_string());
                    let position = event.position;
                    window.defer(cx, move |window, cx| {
                        let _ = owner.update(cx, |app, cx| {
                            app.open_repo_row_menu(row_ix, column, position, window, cx)
                        });
                    });
                }),
            )
            .on_click(move |event, window, cx| {
                if !event.standard_click() {
                    return;
                }
                let owner = owner.clone();
                window.defer(cx, move |window, cx| {
                    let _ = owner.update(cx, |app, cx| app.select_detail(id, window, cx));
                });
            })
    }

    fn render_td(
        &mut self,
        row_ix: usize,
        col_ix: usize,
        _window: &mut Window,
        cx: &mut Context<TableState<Self>>,
    ) -> impl IntoElement {
        let palette = Palette::current(cx);
        let Some(cells) = self.data.cells.get(row_ix) else {
            return div().into_any_element();
        };
        // 单元格按列键取内容：列可以拖动换位或隐藏，位置索引不再可靠。
        let key = self
            .columns
            .get(col_ix)
            .map(|column| column.key.clone())
            .unwrap_or_default();
        if palette.amie.is_some() {
            return crate::ui::amie_pages::repo_cell(
                &palette,
                row_ix,
                key.as_str(),
                cells,
                &self.owner,
                cx,
            );
        }
        if palette.procreate.is_some() {
            return crate::ui::procreate_pages::repo_cell(
                &palette,
                row_ix,
                key.as_str(),
                cells,
                &self.owner,
                cx,
            );
        }
        if palette.tailscale.is_some() {
            return crate::ui::tailscale_pages::repo_cell(
                &palette,
                row_ix,
                key.as_str(),
                cells,
                &self.owner,
                cx,
            );
        }
        let playdate_row = palette.playdate.map(|pd| {
            let selected = self
                .owner
                .upgrade()
                .is_some_and(|app| app.read(cx).detail_id == Some(cells.id));
            (pd, selected)
        });
        let content = match key.as_str() {
            "select" => {
                let selected = self
                    .owner
                    .upgrade()
                    .is_some_and(|app| app.read(cx).is_sync_selected(cells.id));
                let owner = self.owner.clone();
                div()
                    .size_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .child(row_checkbox(&palette, cells, selected, owner))
                    .into_any_element()
            }
            "name" => {
                let selected = self
                    .owner
                    .upgrade()
                    .is_some_and(|app| app.read(cx).detail_id == Some(cells.id));
                name_cell(cells, &palette, selected, row_ix + 1)
            }
            "status" => {
                let behind = self
                    .data
                    .statuses
                    .get(&cells.id)
                    .map_or(0, |status| status.behind);
                let ahead = self
                    .data
                    .statuses
                    .get(&cells.id)
                    .map_or(0, |status| status.ahead);
                // 旋钮读数按全榜最大落后数归一，离群行（最大落后数）指针亮橙。
                let max_behind = self
                    .data
                    .cells
                    .iter()
                    .filter_map(|cell| self.data.statuses.get(&cell.id))
                    .map(|status| status.behind)
                    .max()
                    .unwrap_or(0);
                status_cell(
                    cells,
                    &palette,
                    behind,
                    ahead,
                    max_behind,
                    playdate_row.is_some_and(|(_, selected)| selected),
                )
            }
            "updated" => div()
                .size_full()
                .flex()
                .items_center()
                .justify_end()
                .font_family(crate::ui::monzo::sans())
                .text_size(theme::font(
                    if palette.framework.is_some()
                        || palette.feishu.is_some()
                        || palette.teenage.is_some()
                        || palette.nomos.is_some()
                        || palette.ikea.is_some()
                        || palette.remarkable.is_some()
                        || palette.monzo.is_some()
                    {
                        12.5
                    } else {
                        12.
                    },
                ))
                .text_color(if let Some((pd, selected)) = playdate_row {
                    if selected { pd.screen } else { pd.pixel }
                } else if palette.figma.is_some()
                    || palette.framework.is_some()
                    || palette.feishu.is_some()
                    || palette.teenage.is_some()
                    || palette.nomos.is_some()
                    || palette.ikea.is_some()
                    || palette.remarkable.is_some()
                    || palette.monzo.is_some()
                {
                    palette.ink2
                } else {
                    palette.ink3
                })
                .child(SharedString::from(cells.updated.clone()))
                .into_any_element(),
            "description" => {
                let (text, color) = match &cells.description {
                    Some(text) => (
                        SharedString::from(text.clone()),
                        if let Some((pd, selected)) = playdate_row {
                            if selected { pd.screen } else { pd.pixel }
                        } else {
                            palette.ink2
                        },
                    ),
                    None => (
                        SharedString::from("—"),
                        if let Some((pd, selected)) = playdate_row {
                            if selected { pd.screen } else { pd.pixel }
                        } else {
                            palette.ink3
                        },
                    ),
                };
                div()
                    .min_w_0()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .font_family(crate::ui::monzo::sans())
                    .text_size(theme::font(
                        if palette.framework.is_some()
                            || palette.feishu.is_some()
                            || palette.teenage.is_some()
                            || palette.nomos.is_some()
                            || palette.ikea.is_some()
                            || palette.remarkable.is_some()
                            || palette.monzo.is_some()
                        {
                            13.
                        } else {
                            12.
                        },
                    ))
                    .text_color(color)
                    .child(text)
                    .into_any_element()
            }
            "homepage" => homepage_cell(
                cells,
                &palette,
                &self.owner,
                playdate_row.is_some_and(|(_, selected)| selected),
            ),
            _ => div().into_any_element(),
        };
        // 记住右键按下的列：行菜单据此提供“复制当前列”。
        div()
            .size_full()
            .min_w_0()
            .flex()
            .items_center()
            .when(key != "select", |this| {
                this.on_mouse_down(
                    MouseButton::Right,
                    cx.listener(move |state, _, _, _| {
                        state.delegate_mut().context_column = Some(key.clone());
                    }),
                )
            })
            .child(content)
            .into_any_element()
    }

    fn render_empty(
        &mut self,
        _window: &mut Window,
        cx: &mut Context<TableState<Self>>,
    ) -> impl IntoElement {
        let palette = Palette::current(cx);
        crate::ui::widgets::empty_state(
            &palette,
            IconName::Inbox,
            "暂无仓库",
            "选择一个 Token 后加载仓库，或调整搜索与筛选条件。",
            None,
        )
    }
}

pub(crate) fn checkbox_face(palette: &Palette, checked: bool, indeterminate: bool) -> Div {
    let active = checked || indeterminate;
    let clear = palette.canvas.opacity(0.);
    if palette.procreate.is_some() {
        return crate::ui::procreate_pages::checkbox_face(palette, checked, indeterminate);
    }
    if palette.tailscale.is_some() {
        return crate::ui::tailscale_pages::checkbox_face(palette, checked, indeterminate);
    }
    if palette.amie.is_some() {
        // 圆形勾选框（Amie 物理愉悦：白底圆环 / 墨底白勾，不用小方框）。
        return div()
            .w(px(17.))
            .h(px(17.))
            .rounded_full()
            .border(px(1.5))
            .border_color(if active {
                palette.action
            } else {
                palette
                    .amie
                    .map_or(palette.hairline_strong, |s| s.edge_line)
            })
            .bg(if active {
                palette.action
            } else {
                palette.surface1
            })
            .flex()
            .items_center()
            .justify_center()
            .when(checked, |this| {
                this.child(
                    Icon::new(IconName::Check)
                        .size(px(11.))
                        .text_color(palette.on_action),
                )
            })
            .when(!checked && indeterminate, |this| {
                this.child(div().w(px(8.)).h(px(1.5)).bg(palette.on_action))
            });
    }
    if let Some(pd) = palette.playdate {
        // Playdate 像素勾选框：2pt 像素黑方框（圆角 2）；选中填像素黑 + 像素勾；部分为短横。
        const CHECK: [&str; 5] = ["....#", "...##", "#.##.", "###..", ".#..."];
        return div()
            .w(px(16.))
            .h(px(16.))
            .rounded(px(2.))
            .border_2()
            .border_color(pd.pixel)
            .bg(if active { pd.pixel } else { pd.screen })
            .flex()
            .items_center()
            .justify_center()
            .when(checked, |this| {
                this.child(crate::ui::playdate::pixel_art(&CHECK, 2., pd.screen))
            })
            .when(!checked && indeterminate, |this| {
                this.child(div().w(px(8.)).h(px(2.)).bg(pd.screen))
            });
    }
    if palette.remarkable.is_some() {
        // 参考图方框勾选：纸上空心方框（选中加深墨框）+ 一笔墨色对勾，不铺实心色块（暗色也不刺眼）。
        return div()
            .w(px(15.))
            .h(px(15.))
            .rounded(px(palette.shape.checkbox_radius))
            .border_1()
            .border_color(if active {
                palette.ink
            } else {
                palette.hairline_strong
            })
            .bg(clear)
            .flex()
            .items_center()
            .justify_center()
            .when(checked, |this| {
                this.child(
                    Icon::new(IconName::Check)
                        .size(px(11.))
                        .text_color(palette.ink),
                )
            })
            .when(!checked && indeterminate, |this| {
                this.child(div().w(px(7.)).h(px(1.5)).bg(palette.ink))
            });
    }
    if let Some(ps) = palette.playstation {
        // PlayStation 正圆勾选：未选透明底白/墨细圈，选中 PS Blue 实心 + 白勾。
        return div()
            .w(px(19.))
            .h(px(19.))
            .rounded_full()
            .border(px(1.5))
            .border_color(if active {
                ps.ps_blue
            } else {
                ps.focus_ring.opacity(0.5)
            })
            .bg(if active { ps.ps_blue } else { clear })
            .flex()
            .items_center()
            .justify_center()
            .when(checked, |this| {
                this.child(
                    Icon::new(IconName::Check)
                        .size(px(11.))
                        .text_color(palette.on_accent),
                )
            })
            .when(!checked && indeterminate, |this| {
                this.child(
                    div()
                        .w(px(8.))
                        .h(px(2.))
                        .rounded_full()
                        .bg(palette.on_accent),
                )
            });
    }
    if let Some(monzo) = palette.monzo {
        // Monzo 正圆勾选：未选白底软灰圈，选中深海军蓝实心白勾（无硬黑框）。
        return div()
            .w(px(20.))
            .h(px(20.))
            .rounded_full()
            .border(px(1.5))
            .border_color(if active {
                monzo.navy
            } else {
                palette.hairline_strong
            })
            .bg(if active { monzo.navy } else { palette.surface1 })
            .flex()
            .items_center()
            .justify_center()
            .when(checked, |this| {
                this.child(
                    Icon::new(IconName::Check)
                        .size(px(12.))
                        .text_color(monzo.on_coral),
                )
            })
            .when(!checked && indeterminate, |this| {
                this.child(div().w(px(8.)).h(px(2.)).rounded_full().bg(monzo.on_coral))
            });
    }
    if let Some(ikea) = palette.ikea {
        // IKEA：直角小方框（0 圆角）+ 1.5pt 墨线，选中翻成印刷黑与白勾。
        return div()
            .w(px(16.))
            .h(px(16.))
            .rounded(px(0.))
            .border(px(1.5))
            .border_color(ikea.ink)
            .bg(if active { ikea.ink } else { palette.surface1 })
            .flex()
            .items_center()
            .justify_center()
            .when(checked, |this| {
                this.child(
                    Icon::new(IconName::Check)
                        .size(px(10.))
                        .text_color(palette.surface1),
                )
            })
            .when(!checked && indeterminate, |this| {
                this.child(div().w(px(7.)).h(px(1.5)).bg(palette.surface1))
            });
    }
    if let Some(nomos) = palette.nomos {
        // Nomos：1px 直角小方框，选中翻成印刷黑（蓝只留给指针）。
        return div()
            .w(px(15.))
            .h(px(15.))
            .rounded(px(palette.shape.checkbox_radius))
            .border_1()
            .border_color(if active {
                nomos.print
            } else {
                palette.hairline_strong
            })
            .bg(if active { nomos.print } else { clear })
            .flex()
            .items_center()
            .justify_center()
            .when(checked, |this| {
                this.child(
                    Icon::new(IconName::Check)
                        .size(px(10.))
                        .text_color(palette.canvas),
                )
            })
            .when(!checked && indeterminate, |this| {
                this.child(div().w(px(7.)).h(px(1.5)).bg(palette.canvas))
            });
    }
    div()
        .w(px(16.))
        .h(px(16.))
        .rounded(px(palette.shape.checkbox_radius))
        .border_1()
        .border_color(if active {
            palette.accent
        } else {
            palette.hairline_strong
        })
        .bg(if active { palette.accent } else { clear })
        .flex()
        .items_center()
        .justify_center()
        .when(checked, |this| {
            this.child(
                Icon::new(IconName::Check)
                    .size(px(11.))
                    .text_color(palette.on_accent),
            )
        })
        .when(!checked && indeterminate, |this| {
            this.child(div().w(px(8.)).h(px(1.5)).bg(palette.on_accent))
        })
}

fn row_checkbox(
    palette: &Palette,
    cells: &RowCells,
    checked: bool,
    owner: WeakEntity<ForkSyncApp>,
) -> AnyElement {
    let id = cells.id;
    div()
        .id(SharedString::from(cells.checkbox_id.clone()))
        .cursor_pointer()
        .on_click(move |event, window, cx| {
            if !event.standard_click() {
                return;
            }
            // 复选框独立于详情行选择：点击勾选不再冒泡去切换详情。
            cx.stop_propagation();
            let owner = owner.clone();
            window.defer(cx, move |_, cx| {
                let _ = owner.update(cx, |app, cx| app.set_sync_selected(id, !checked, cx));
            });
        })
        .child(checkbox_face(palette, checked, false))
        .into_any_element()
}

pub(crate) fn select_all_checkbox(
    palette: &Palette,
    all: bool,
    some: bool,
    owner: WeakEntity<ForkSyncApp>,
) -> AnyElement {
    div()
        .id("select-all-visible-box")
        .cursor_pointer()
        .on_click(move |event, window, cx| {
            if !event.standard_click() {
                return;
            }
            cx.stop_propagation();
            let owner = owner.clone();
            window.defer(cx, move |_, cx| {
                let _ = owner.update(cx, |app, cx| app.select_all_visible(!all, cx));
            });
        })
        .child(checkbox_face(palette, all, !all && some))
        .into_any_element()
}

fn name_cell(cells: &RowCells, palette: &Palette, selected: bool, number: usize) -> AnyElement {
    if palette.playstation.is_some() {
        // PlayStation 主机列表行：36pt 玻璃仓库图标块 + 白字名称 + Mist owner。
        let _ = (selected, number);
        return div()
            .size_full()
            .flex()
            .items_center()
            .gap(px(11.))
            .pl(px(4.))
            .pr(px(12.))
            .font_family(crate::ui::playstation::sans())
            .child(crate::ui::playstation::repo_tile(
                palette,
                if cells.fork {
                    IconName::GitFork
                } else {
                    IconName::Book
                },
                36.,
            ))
            .child(
                div()
                    .min_w_0()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .justify_center()
                    .gap(px(2.))
                    .child(
                        div()
                            .min_w_0()
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_ellipsis()
                            .text_size(theme::font(14.))
                            .font_weight(FontWeight::NORMAL)
                            .line_height(relative(1.2))
                            .text_color(palette.ink)
                            .child(SharedString::from(cells.name.clone())),
                    )
                    .child(
                        div()
                            .min_w_0()
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_ellipsis()
                            .text_size(theme::font(11.5))
                            .line_height(relative(1.15))
                            .text_color(palette.ink2)
                            .child(SharedString::from(cells.owner.clone())),
                    ),
            )
            .into_any_element();
    }
    if palette.monzo.is_some() {
        // Monzo LedgerRow：44 正圆头像（带发丝圈）+ Semibold 名称 + 13 slate owner；
        // 行分隔线放在文字列内部，自然从文字处开始，绝不贯穿头像或勾选圈。
        return div()
            .size_full()
            .flex()
            .items_center()
            .gap(px(12.))
            .pl(px(6.))
            .pr(px(12.))
            .font_family(crate::ui::monzo::sans())
            .child(crate::ui::monzo::avatar(
                palette,
                &cells.name,
                if cells.fork {
                    IconName::GitFork
                } else {
                    IconName::Book
                },
                44.,
            ))
            .child(
                div()
                    .relative()
                    .h_full()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .justify_center()
                    .gap(px(3.))
                    .child(
                        div()
                            .min_w_0()
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_ellipsis()
                            .text_size(theme::font(16.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .line_height(relative(1.2))
                            .text_color(palette.ink)
                            .child(SharedString::from(cells.name.clone())),
                    )
                    .child(
                        div()
                            .min_w_0()
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_ellipsis()
                            .text_size(theme::font(13.))
                            .text_color(palette.ink2)
                            .child(SharedString::from(cells.owner.clone())),
                    ),
            )
            .into_any_element();
    }
    if let Some(pd) = palette.playdate {
        // Playdate 系统菜单式列表行：像素名次 + 抖动像素小图标 + 仓库名 / owner。
        const MINI: [&str; 7] = [
            "#######", "#.....#", "#.##..#", "#.#...#", "#.###.#", "#.....#", "#######",
        ];
        let fg = if selected { pd.screen } else { pd.pixel };
        return div()
            .size_full()
            .flex()
            .items_center()
            .gap(px(9.))
            .child(
                div()
                    .w(px(22.))
                    .flex_shrink_0()
                    .text_size(theme::font(10.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .line_height(relative(1.))
                    .text_color(fg)
                    .child(format!("{number:02}")),
            )
            .child(
                div()
                    .size(px(24.))
                    .flex_shrink_0()
                    .rounded(px(3.))
                    .border_2()
                    .border_color(fg)
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(crate::ui::playdate::pixel_art(&MINI, 2., fg)),
            )
            .child(
                div()
                    .min_w(px(0.))
                    .flex_1()
                    .flex()
                    .flex_col()
                    .gap(px(1.))
                    .child(
                        div()
                            .min_w(px(0.))
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_ellipsis()
                            .text_size(theme::font(13.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .line_height(relative(1.2))
                            .text_color(fg)
                            .child(SharedString::from(cells.name.clone())),
                    )
                    .child(
                        div()
                            .min_w(px(0.))
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_ellipsis()
                            .text_size(theme::font(11.))
                            .font_weight(FontWeight::NORMAL)
                            .line_height(relative(1.2))
                            .text_color(fg)
                            .child(SharedString::from(cells.owner.clone())),
                    ),
            )
            .into_any_element();
    }
    if let Some(rm) = palette.remarkable {
        // Page Row 页缩略图行：3:4 小纸页（28×38，墨线小图不画圈）+ 仓库名与类型小图标 + Graphite 两行小字。
        // 缩略图墨线只按真实状态种类定趋势、按仓库 id 定笔形，不在小图上标数值。
        let level = match cells.status_kind {
            StatusKind::Behind => 6,
            StatusKind::Problem => 9,
            StatusKind::Ahead => 2,
            _ => 0,
        };
        let icon = if cells.fork {
            IconName::GitFork
        } else {
            IconName::Book
        };
        return div()
            .size_full()
            .flex()
            .items_center()
            .gap(px(12.))
            .child(crate::ui::remarkable::page_thumb(
                palette,
                28.,
                38.,
                level,
                if cells.status_kind == StatusKind::Ahead {
                    3
                } else {
                    0
                },
                cells.id,
            ))
            .child(
                div()
                    .min_w(px(0.))
                    .flex_1()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(
                        div()
                            .min_w(px(0.))
                            .flex()
                            .items_center()
                            .gap(px(6.))
                            .overflow_hidden()
                            .child(
                                div()
                                    .min_w(px(0.))
                                    .overflow_hidden()
                                    .whitespace_nowrap()
                                    .text_ellipsis()
                                    .text_size(theme::font(14.))
                                    .font_weight(FontWeight::NORMAL)
                                    .text_color(if selected { rm.ink } else { palette.ink })
                                    .child(SharedString::from(cells.name.clone())),
                            )
                            .child(
                                Icon::new(icon)
                                    .size(px(12.))
                                    .flex_shrink_0()
                                    .text_color(rm.graphite),
                            ),
                    )
                    .child(
                        div()
                            .min_w(px(0.))
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_ellipsis()
                            .text_size(theme::font(12.))
                            .line_height(relative(1.3))
                            .text_color(rm.graphite)
                            .child(format!(
                                "{} · {}",
                                cells.owner,
                                if cells.fork { "Fork" } else { "源仓" }
                            )),
                    ),
            )
            .into_any_element();
    }
    if let Some(ikea) = palette.ikea {
        // IKEA 吊牌行：左侧 44px 货架浅灰方底 + 图标，右侧大写粗体品名 + owner 小字。
        let icon = if cells.fork {
            IconName::GitFork
        } else {
            IconName::Book
        };
        return div()
            .size_full()
            .flex()
            .items_center()
            .gap(px(10.))
            .child(
                div()
                    .size(px(44.))
                    .flex_shrink_0()
                    .rounded(px(0.))
                    .bg(ikea.shelf)
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(Icon::new(icon).size(px(22.)).text_color(palette.ink)),
            )
            .child(
                div()
                    .min_w(px(0.))
                    .flex()
                    .flex_col()
                    .gap(px(1.))
                    .child(
                        div()
                            .min_w(px(0.))
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_ellipsis()
                            .text_size(theme::font(14.))
                            .font_weight(FontWeight::BOLD)
                            .line_height(relative(1.2))
                            .text_color(palette.ink)
                            .child(SharedString::from(cells.name.to_uppercase())),
                    )
                    .child(
                        div()
                            .min_w(px(0.))
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_ellipsis()
                            .text_size(theme::font(11.5))
                            .line_height(relative(1.25))
                            .text_color(palette.ink2)
                            .child(SharedString::from(cells.owner.clone())),
                    ),
            )
            .into_any_element();
    }
    if palette.nomos.is_some() {
        // Nomos 编号列表：窄衬线序号 + 线性图标 + 细体仓库名 + 石墨灰 owner。
        let icon = if cells.fork {
            IconName::GitFork
        } else {
            IconName::Book
        };
        return div()
            .size_full()
            .flex()
            .items_center()
            .gap(px(10.))
            .child(
                div()
                    .w(px(22.))
                    .flex_shrink_0()
                    .font_family(crate::ui::nomos::serif())
                    .text_size(theme::font(13.))
                    .line_height(relative(1.))
                    .text_color(palette.ink3)
                    .child(format!("{number:02}")),
            )
            .child(
                Icon::new(icon)
                    .size(px(14.))
                    .flex_shrink_0()
                    .text_color(if selected { palette.ink } else { palette.ink2 }),
            )
            .child(
                div()
                    .min_w(px(0.))
                    .flex()
                    .items_center()
                    .gap(px(7.))
                    .child(
                        div()
                            .min_w(px(0.))
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_ellipsis()
                            .text_size(theme::font(14.))
                            .font_weight(if selected {
                                FontWeight::MEDIUM
                            } else {
                                FontWeight::NORMAL
                            })
                            .text_color(palette.ink)
                            .child(SharedString::from(cells.name.clone())),
                    )
                    .child(
                        div()
                            .flex_shrink_0()
                            .max_w(px(150.))
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_ellipsis()
                            .text_size(theme::font(12.))
                            .text_color(palette.ink3)
                            .child(SharedString::from(cells.owner.clone())),
                    ),
            )
            .into_any_element();
    }
    if palette.teenage.is_some() {
        // TE 列表行：图标框 + 姓名上方 `((01)) owner` 小字行 + 细体仓库名。
        let icon = if cells.fork {
            IconName::GitFork
        } else {
            IconName::Book
        };
        return div()
            .size_full()
            .flex()
            .items_center()
            .gap(px(9.))
            .child(widgets::row_icon(palette, icon, 26., palette.ink2))
            .child(
                div()
                    .min_w(px(0.))
                    .flex()
                    .flex_col()
                    .gap(px(1.))
                    .child(
                        div()
                            .min_w(px(0.))
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_ellipsis()
                            .text_size(theme::font(10.))
                            .font_weight(FontWeight::LIGHT)
                            .line_height(relative(1.15))
                            .text_color(palette.ink3)
                            .child(format!("(({:02}))  {}", number, cells.owner)),
                    )
                    .child(
                        div()
                            .min_w(px(0.))
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_ellipsis()
                            .text_size(theme::font(15.))
                            .font_weight(FontWeight::LIGHT)
                            .line_height(relative(1.15))
                            .text_color(palette.ink)
                            .child(SharedString::from(cells.name.clone())),
                    ),
            )
            .into_any_element();
    }
    if palette.feishu.is_some() {
        let icon = if cells.fork {
            IconName::GitFork
        } else {
            IconName::Book
        };
        // 当前题名行：28px 彩色图标块改为实心主蓝白字；其余按仓库 ID 稳定取浅底深字色。
        let tile = if selected {
            div()
                .size(px(28.))
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(8.))
                .bg(palette.accent)
                .child(Icon::new(icon).size(px(14.)).text_color(palette.on_accent))
                .into_any_element()
        } else {
            widgets::feishu_tile(palette, (cells.id % 5) as usize, icon, 28.)
        };
        return div()
            .size_full()
            .flex()
            .items_center()
            .gap(px(9.))
            .child(tile)
            .child(
                div()
                    .min_w(px(0.))
                    .flex()
                    .items_center()
                    .gap(px(7.))
                    .child(
                        div()
                            .min_w(px(0.))
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_ellipsis()
                            .text_size(theme::font(14.))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(palette.ink)
                            .child(SharedString::from(cells.name.clone())),
                    )
                    .child(
                        div()
                            .min_w(px(0.))
                            .max_w(px(150.))
                            .flex_shrink_0()
                            .overflow_hidden()
                            .child(widgets::feishu_mention(
                                palette,
                                format!("@{}", cells.owner),
                            )),
                    ),
            )
            .into_any_element();
    }
    if let Some(framework) = palette.framework {
        // 模块卡图标：普通行 sheet 底 + line 轮廓；当前仓库整块变橙（全屏唯一橙色陈述）。
        let (module_bg, module_border, icon_color) = if selected {
            (framework.orange, framework.orange, palette.on_accent)
        } else {
            (palette.surface1, palette.hairline_strong, palette.ink2)
        };
        return div()
            .size_full()
            .flex()
            .items_center()
            .gap(px(9.))
            .child(
                div()
                    .size(px(26.))
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(palette.shape.row_icon_radius))
                    .border_1()
                    .border_color(module_border)
                    .bg(module_bg)
                    .child(
                        Icon::new(if cells.fork {
                            IconName::GitFork
                        } else {
                            IconName::Book
                        })
                        .size(px(13.))
                        .text_color(icon_color),
                    ),
            )
            .child(
                div()
                    .min_w(px(0.))
                    .flex()
                    .items_center()
                    .gap(px(7.))
                    .child(
                        div()
                            .min_w(px(0.))
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_ellipsis()
                            .text_size(theme::font(14.))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(palette.ink)
                            .child(SharedString::from(cells.name.clone())),
                    )
                    .child(
                        div()
                            .flex_shrink_0()
                            .max_w(px(180.))
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_ellipsis()
                            .text_size(theme::font(12.))
                            .text_color(palette.ink2)
                            .child(SharedString::from(cells.owner.clone())),
                    ),
            )
            .into_any_element();
    }
    if palette.figma.is_some() {
        return div()
            .size_full()
            .flex()
            .items_center()
            .gap(px(8.))
            .child(widgets::tile_icon(
                palette,
                (cells.id % 7) as usize,
                if cells.fork {
                    IconName::GitFork
                } else {
                    IconName::Book
                },
                20.,
            ))
            .child(
                div()
                    .min_w(px(0.))
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .child(
                        div()
                            .min_w(px(0.))
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_ellipsis()
                            .text_size(theme::font(13.))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(palette.ink)
                            .child(SharedString::from(cells.name.clone())),
                    )
                    .child(
                        div()
                            .flex_shrink_0()
                            .max_w(px(180.))
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_ellipsis()
                            .text_size(theme::font(12.))
                            .text_color(palette.ink2)
                            .child(SharedString::from(cells.owner.clone())),
                    ),
            )
            .into_any_element();
    }
    div()
        .size_full()
        .flex()
        .items_center()
        .gap(px(9.))
        .child(widgets::row_icon(
            palette,
            if cells.fork {
                IconName::GitFork
            } else {
                IconName::Book
            },
            26.,
            if cells.fork {
                palette.ink2
            } else {
                palette.ink3
            },
        ))
        .child(
            div()
                .min_w_0()
                .flex()
                .items_center()
                .gap(px(6.))
                .child(
                    div()
                        .min_w_0()
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .text_size(theme::font(if palette.glass_effect { 14. } else { 13.5 }))
                        .font_weight(if palette.glass_effect {
                            FontWeight::MEDIUM
                        } else {
                            theme::LABEL_WEIGHT
                        })
                        .text_color(palette.ink)
                        .child(SharedString::from(cells.name.clone())),
                )
                .child(
                    div()
                        .flex_shrink_0()
                        .max_w(px(180.))
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .text_size(theme::font(12.))
                        .text_color(palette.ink3)
                        .child(SharedString::from(cells.owner.clone())),
                ),
        )
        .into_any_element()
}

fn status_cell(
    cells: &RowCells,
    palette: &Palette,
    behind: u32,
    ahead: u32,
    max_behind: u32,
    selected: bool,
) -> AnyElement {
    if let Some(ps) = palette.playstation {
        // PlayStation 状态列：右侧落后数 + 3pt 对数进度条（PS Blue 填充 / 白 10% 轨道）；
        // 非落后状态显示状态文字 + Mist 细条空轨。
        let _ = selected;
        let color = crate::ui::playstation::status_color(palette, cells.status_kind);
        let mut col = div()
            .size_full()
            .flex()
            .flex_col()
            .items_end()
            .justify_center()
            .gap(px(5.))
            .font_family(crate::ui::playstation::sans())
            .pr(px(8.));
        if behind > 0 {
            col = col.child(
                div()
                    .flex()
                    .items_baseline()
                    .gap(px(4.))
                    .child(
                        div()
                            .font_family(crate::ui::playstation::display())
                            .text_size(theme::font(18.))
                            .font_weight(FontWeight::LIGHT)
                            .line_height(relative(1.))
                            .text_color(ps.white)
                            .child(behind.to_string()),
                    )
                    .child(
                        div()
                            .text_size(theme::font(11.))
                            .text_color(ps.mist)
                            .child("次落后"),
                    ),
            );
        } else {
            col = col.child(
                div()
                    .text_size(theme::font(12.))
                    .font_weight(FontWeight::MEDIUM)
                    .line_height(relative(1.1))
                    .text_color(color)
                    .whitespace_nowrap()
                    .child(SharedString::from(cells.status_text.clone())),
            );
        }
        if ahead > 0 && behind == 0 {
            col = col.child(
                div()
                    .w(px(76.))
                    .h(px(3.))
                    .rounded_full()
                    .bg(ps.bar_track)
                    .overflow_hidden()
                    .child(div().h_full().w(px(10.)).rounded_full().bg(ps.mist)),
            );
        } else {
            col = col.child(crate::ui::playstation::progress_bar(
                palette,
                behind,
                max_behind.max(1),
                76.,
            ));
        }
        return col.into_any_element();
    }
    if let Some(monzo) = palette.monzo {
        // Monzo 右侧金额栏：大号整数 + 0.5 倍单位顶部对齐的 MoneyText + 小字「3 → 31」（tabular、非等宽）。
        let ratio_text = format!("{ahead} → {behind}");
        let mut col = div()
            .size_full()
            .flex()
            .flex_col()
            .items_end()
            .justify_center()
            .gap(px(2.))
            .font_family(crate::ui::monzo::sans())
            .pr(px(8.));
        if behind > 0 || cells.status_kind == StatusKind::Behind {
            col = col.child(crate::ui::monzo::money(
                behind.to_string(),
                "次",
                22.,
                palette.ink,
            ));
        } else {
            let color = match cells.status_kind {
                StatusKind::Latest | StatusKind::Synced => palette.ok,
                StatusKind::Problem => monzo.coral_ink,
                _ => palette.ink2,
            };
            col = col.child(
                div()
                    .text_size(theme::font(13.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(color)
                    .whitespace_nowrap()
                    .child(SharedString::from(cells.status_text.clone())),
            );
        }
        col = col.child(
            div()
                .font_family(crate::ui::monzo::sans())
                .text_size(theme::font(11.5))
                .font_weight(FontWeight::MEDIUM)
                .line_height(relative(1.1))
                .text_color(palette.ink2)
                .whitespace_nowrap()
                .child(ratio_text),
        );
        return col.into_any_element();
    }
    if let Some(pd) = palette.playdate {
        // Playdate：像素状态符号 + 状态字 + 落后提交数像素字（全屏只有两色）。
        let fg = if selected { pd.screen } else { pd.pixel };
        let mark = match cells.status_kind {
            StatusKind::Behind => "↓",
            StatusKind::Ahead => "↑",
            StatusKind::Latest | StatusKind::Synced => "·",
            StatusKind::Problem => "!",
            StatusKind::Checking | StatusKind::Unknown => "?",
        };
        return div()
            .size_full()
            .flex()
            .items_center()
            .justify_end()
            .gap(px(7.))
            .child(crate::ui::playdate::pixel_text(mark, 2., fg))
            .child(
                div()
                    .whitespace_nowrap()
                    .text_size(theme::font(12.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(fg)
                    .child(SharedString::from(cells.status_text.clone())),
            )
            .when(behind > 0, |this| {
                this.child(crate::ui::playdate::pixel_text(
                    format!("×{behind}"),
                    2.,
                    fg,
                ))
            })
            .into_any_element();
    }
    if palette.remarkable.is_some() {
        // 单色状态符号 + 灰阶状态文字，不使用彩色胶囊与彩点。
        let color = match cells.status_kind {
            StatusKind::Behind | StatusKind::Problem => palette.ink,
            StatusKind::Latest | StatusKind::Synced | StatusKind::Ahead => palette.ink2,
            _ => palette.ink3,
        };
        return div()
            .size_full()
            .flex()
            .items_center()
            .justify_end()
            .gap(px(6.))
            .text_size(theme::font(12.5))
            .font_weight(FontWeight::NORMAL)
            .text_color(color)
            .child(widgets::status_symbol(
                palette,
                cells.status_kind,
                behind,
                12.,
            ))
            .child(
                div()
                    .min_w(px(0.))
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .child(SharedString::from(cells.status_text.clone())),
            )
            .into_any_element();
    }
    if let Some(ikea) = palette.ikea {
        // IKEA 状态列：落后 / 异常用「新品」红小字，其余墨色；右侧粗体状态文字。
        let hot = matches!(cells.status_kind, StatusKind::Behind | StatusKind::Problem);
        let color = if hot { palette.urgent } else { palette.ink };
        return div()
            .size_full()
            .flex()
            .flex_col()
            .items_end()
            .justify_center()
            .gap(px(1.))
            .when(behind > 0, |this| {
                this.child(
                    div()
                        .text_size(theme::font(10.))
                        .font_weight(FontWeight::BOLD)
                        .line_height(relative(1.1))
                        .text_color(ikea.new)
                        .child("需同步"),
                )
            })
            .child(
                div()
                    .min_w(px(0.))
                    .flex()
                    .items_center()
                    .justify_end()
                    .gap(px(5.))
                    .text_size(theme::font(12.5))
                    .font_weight(FontWeight::BOLD)
                    .line_height(relative(1.25))
                    .text_color(color)
                    .child(widgets::status_symbol(
                        palette,
                        cells.status_kind,
                        behind,
                        12.,
                    ))
                    .child(
                        div()
                            .min_w(px(0.))
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_ellipsis()
                            .child(SharedString::from(cells.status_text.clone())),
                    ),
            )
            .into_any_element();
    }
    if palette.teenage.is_some() {
        // TE 状态列：6pt 编码器色点 + 细字状态 + 最右 24pt 旋钮读数（指针按 log(落后提交数)）。
        let hot = behind > 0 && behind == max_behind;
        return div()
            .size_full()
            .flex()
            .items_center()
            .justify_end()
            .gap(px(6.))
            .text_size(theme::font(12.5))
            .font_weight(FontWeight::LIGHT)
            .text_color(palette.ink2)
            .child(widgets::dot(
                widgets::teenage_status_color(palette, cells.status_kind),
                6.,
            ))
            .child(
                div()
                    .min_w(px(0.))
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .child(SharedString::from(cells.status_text.clone())),
            )
            .child(widgets::teenage_knob(
                palette,
                behind as f32,
                max_behind as f32,
                hot,
                24.,
            ))
            .into_any_element();
    }
    if palette.feishu.is_some() {
        // 多维表格选项标签：浅底深字 + 同色圆点，无描边。
        return div()
            .size_full()
            .flex()
            .items_center()
            .justify_end()
            .child(widgets::feishu_status_tag(
                palette,
                cells.status_kind,
                cells.status_text.to_string(),
            ))
            .into_any_element();
    }
    if palette.framework.is_some() {
        let color = match cells.status_kind {
            StatusKind::Latest | StatusKind::Synced | StatusKind::Behind | StatusKind::Problem => {
                palette.ink
            }
            StatusKind::Ahead | StatusKind::Checking => palette.ink2,
            StatusKind::Unknown => palette.ink3,
        };
        return div()
            .size_full()
            .flex()
            .items_center()
            .justify_end()
            .gap(px(7.))
            .text_size(theme::font(12.5))
            .text_color(color)
            .child(widgets::framework_status_symbol(
                palette,
                cells.status_kind,
                12.,
            ))
            .child(
                div()
                    .min_w(px(0.))
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .child(SharedString::from(cells.status_text.clone())),
            )
            .into_any_element();
    }
    if palette.figma.is_some() {
        return div()
            .size_full()
            .flex()
            .items_center()
            .justify_end()
            .gap(px(7.))
            .text_size(theme::font(12.))
            .text_color(palette.ink)
            .child(widgets::dot(
                widgets::figma_status_color(palette, cells.status_kind),
                7.,
            ))
            .child(
                div()
                    .min_w(px(0.))
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .child(SharedString::from(cells.status_text.clone())),
            )
            .into_any_element();
    }
    div()
        .size_full()
        .flex()
        .items_center()
        .justify_end()
        .gap(px(6.))
        .text_size(theme::font(12.5))
        .text_color(palette.ink2)
        .child(widgets::status_symbol(
            palette,
            cells.status_kind,
            behind,
            13.,
        ))
        .child(
            div()
                .min_w_0()
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .child(SharedString::from(cells.status_text.clone())),
        )
        .into_any_element()
}

fn homepage_cell(
    cells: &RowCells,
    palette: &Palette,
    owner: &WeakEntity<ForkSyncApp>,
    selected: bool,
) -> AnyElement {
    if let Some(pd) = palette.playdate {
        let fg = if selected { pd.screen } else { pd.pixel };
        let Some((label, url)) = &cells.homepage else {
            return div()
                .text_size(theme::font(12.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(fg)
                .child("—")
                .into_any_element();
        };
        let open = url.clone();
        let menu = url.clone();
        let click_owner = owner.clone();
        let menu_owner = owner.clone();
        return div()
            .id(SharedString::from(
                cells.homepage_id.clone().unwrap_or_default(),
            ))
            .min_w_0()
            .overflow_hidden()
            .whitespace_nowrap()
            .text_ellipsis()
            .text_size(theme::font(12.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(fg)
            .cursor_pointer()
            .hover(move |style| style.opacity(0.7))
            .child(SharedString::from(label.clone()))
            .on_click(move |event, window, cx| {
                if !event.standard_click() {
                    return;
                }
                let owner = click_owner.clone();
                let url = open.clone();
                window.defer(cx, move |_, cx| {
                    let _ = owner.update(cx, |app, cx| app.open_url(&url, cx));
                });
            })
            .on_mouse_down(MouseButton::Right, move |event, window, cx| {
                cx.stop_propagation();
                let owner = menu_owner.clone();
                let url = menu.clone();
                let position = event.position;
                window.defer(cx, move |_, cx| {
                    let _ = owner.update(cx, |app, cx| {
                        app.open_link_menu(Some(url.to_string()), position, cx)
                    });
                });
            })
            .into_any_element();
    }
    let Some((label, url)) = &cells.homepage else {
        return div()
            .text_size(theme::font(12.))
            .text_color(palette.ink3)
            .child("—")
            .into_any_element();
    };
    let open = url.clone();
    let menu = url.clone();
    // 左键与右键两个回调各持一份实体句柄。
    let click_owner = owner.clone();
    let menu_owner = owner.clone();
    let feishu = palette.feishu.is_some();
    div()
        .id(SharedString::from(
            cells.homepage_id.clone().unwrap_or_default(),
        ))
        .min_w_0()
        .overflow_hidden()
        .whitespace_nowrap()
        .text_ellipsis()
        .text_size(theme::font(if palette.framework.is_some() {
            11.
        } else if feishu
            || palette.teenage.is_some()
            || palette.nomos.is_some()
            || palette.ikea.is_some()
            || palette.remarkable.is_some()
        {
            12.5
        } else {
            12.
        }))
        .when(palette.framework.is_some(), |this| {
            this.font_family(theme::mono())
        })
        .text_color(palette.accent_ink)
        .when(palette.remarkable.is_some(), |this| this.underline())
        .cursor_pointer()
        .hover(move |style| {
            style.text_color(if palette.framework.is_some() {
                palette.ink2
            } else if feishu {
                palette.action_active
            } else {
                palette.ink
            })
        })
        .child(SharedString::from(label.clone()))
        .on_click(move |event, window, cx| {
            if !event.standard_click() {
                return;
            }
            let owner = click_owner.clone();
            let url = open.clone();
            window.defer(cx, move |_, cx| {
                let _ = owner.update(cx, |app, cx| app.open_url(&url, cx));
            });
        })
        .on_mouse_down(MouseButton::Right, move |event, window, cx| {
            // 右键主页链接时给链接的“打开方式”菜单，而不是行菜单。
            cx.stop_propagation();
            let owner = menu_owner.clone();
            let url = menu.clone();
            let position = event.position;
            window.defer(cx, move |_, cx| {
                let _ = owner.update(cx, |app, cx| {
                    app.open_link_menu(Some(url.to_string()), position, cx)
                });
            });
        })
        .into_any_element()
}

// 表格视图数据与列算法的单元测试已迁至 crates/gfs-session（table::tests）。
