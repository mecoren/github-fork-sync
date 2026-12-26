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
    context_column: Option<SharedString>,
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
        let content = if palette.nomos.is_some() {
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
        let figma_skin = palette.figma;
        let figma = figma_skin.is_some();
        let framework_skin = palette.framework;
        let feishu_skin = palette.feishu;
        let teenage_skin = palette.teenage;
        let teenage = teenage_skin.is_some();
        let nomos_skin = palette.nomos;
        let nomos = nomos_skin.is_some();
        let feishu = feishu_skin.is_some();
        div()
            .id(SharedString::from(cells.row_id.clone()))
            .relative()
            .rounded(px(0.))
            .when(nomos, |this| {
                this.border_b_1()
                    .border_color(nomos_skin.map_or(palette.hairline, |skin| skin.rule_soft))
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
            .text_color(
                if figma || framework_skin.is_some() || feishu || teenage || nomos {
                    palette.ink
                } else {
                    palette.ink2
                },
            )
            .when(detail_selected, |this| {
                if nomos {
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
                if nomos {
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
            .when(detail_selected, |this| {
                if let Some(skin) = nomos_skin {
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
                // 旋钮读数按全榜最大落后数归一，离群行（最大落后数）指针亮橙。
                let max_behind = self
                    .data
                    .cells
                    .iter()
                    .filter_map(|cell| self.data.statuses.get(&cell.id))
                    .map(|status| status.behind)
                    .max()
                    .unwrap_or(0);
                status_cell(cells, &palette, behind, max_behind)
            }
            "updated" => div()
                .size_full()
                .flex()
                .items_center()
                .justify_end()
                .text_size(theme::font(
                    if palette.framework.is_some()
                        || palette.feishu.is_some()
                        || palette.teenage.is_some()
                        || palette.nomos.is_some()
                    {
                        12.5
                    } else {
                        12.
                    },
                ))
                .text_color(
                    if palette.figma.is_some()
                        || palette.framework.is_some()
                        || palette.feishu.is_some()
                        || palette.teenage.is_some()
                        || palette.nomos.is_some()
                    {
                        palette.ink2
                    } else {
                        palette.ink3
                    },
                )
                .child(SharedString::from(cells.updated.clone()))
                .into_any_element(),
            "description" => {
                let (text, color) = match &cells.description {
                    Some(text) => (SharedString::from(text.clone()), palette.ink2),
                    None => (SharedString::from("—"), palette.ink3),
                };
                div()
                    .min_w_0()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .text_size(theme::font(
                        if palette.framework.is_some()
                            || palette.feishu.is_some()
                            || palette.teenage.is_some()
                            || palette.nomos.is_some()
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
            "homepage" => homepage_cell(cells, &palette, &self.owner),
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

fn checkbox_face(palette: &Palette, checked: bool, indeterminate: bool) -> Div {
    let active = checked || indeterminate;
    let clear = palette.canvas.opacity(0.);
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

fn select_all_checkbox(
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

fn status_cell(cells: &RowCells, palette: &Palette, behind: u32, max_behind: u32) -> AnyElement {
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
) -> AnyElement {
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
        } else if feishu || palette.teenage.is_some() || palette.nomos.is_some() {
            12.5
        } else {
            12.
        }))
        .when(palette.framework.is_some(), |this| {
            this.font_family(theme::mono())
        })
        .text_color(palette.accent_ink)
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
