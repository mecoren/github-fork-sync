use std::{collections::HashMap, sync::Arc};

use gpui_kit::assets::IconName;
use gpui_kit::component::{
    Icon,
    table::{Column, TableDelegate, TableState},
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use time::OffsetDateTime;

use crate::{
    app::ForkSyncApp,
    format,
    model::{RepoRow, RepoStatus, SortKey, StatusKind},
    settings::TableLayout,
    theme::{self, Palette},
};

/// 固定在最左的选择列宽度。
pub const SELECT_WIDTH: f32 = 36.;
pub const DEFAULT_NAME_WIDTH: f32 = 280.;
pub const NAME_MIN_WIDTH: f32 = 180.;
pub const NAME_MAX_WIDTH: f32 = 900.;

/// 单元格与表头的左右内边距，与 Argus 的 10px 一致。
const CELL_PADDING: f32 = 10.;

/// 未手动设置宽度时每列的默认宽度。
pub fn default_width(key: &str) -> f32 {
    match key {
        "name" => DEFAULT_NAME_WIDTH,
        "status" => 130.,
        "updated" => 110.,
        "description" => 240.,
        "homepage" => 110.,
        _ => 100.,
    }
}

fn min_width(key: &str) -> f32 {
    match key {
        "name" => NAME_MIN_WIDTH,
        "status" => 90.,
        "updated" => 86.,
        "description" => 120.,
        "homepage" => 70.,
        _ => 60.,
    }
}

fn max_width(key: &str) -> f32 {
    match key {
        "name" => NAME_MAX_WIDTH,
        "status" => 320.,
        "updated" => 240.,
        "description" => 800.,
        "homepage" => 360.,
        _ => 900.,
    }
}

pub fn column_label(key: &str) -> &'static str {
    match key {
        "name" => "名称",
        "status" => "状态",
        "updated" => "最新提交",
        "description" => "描述",
        "homepage" => "主页",
        _ => "",
    }
}

/// 表头 tooltip 的列说明，写法与 Argus 的 `processes.column.*.title` 一致：
/// 说明列的取值含义，而不是操作提示。
fn column_description(key: &str) -> &'static str {
    match key {
        "name" => "仓库名称；次级文字显示所属用户。",
        "status" => "仓库与上游最新提交的比较结果。",
        "updated" => "仓库默认分支最新一次提交的时间；无法获取时显示 —。",
        "description" => "仓库简介；未填写时显示 —。",
        "homepage" => "仓库的主页地址；未设置时显示 —。",
        _ => "",
    }
}

pub fn sort_key_for(key: &str) -> Option<SortKey> {
    match key {
        "name" => Some(SortKey::Name),
        "status" => Some(SortKey::Status),
        "updated" => Some(SortKey::Updated),
        "description" => Some(SortKey::Description),
        "homepage" => Some(SortKey::Homepage),
        _ => None,
    }
}

/// 表格一行会显示的全部文本。
///
/// 滚动时表格每帧都会重建可见行；若每帧再格式化时间、状态并克隆仓库信息，
/// 就会产生大量分配。这里在数据安装（数据/筛选/排序/状态变化）时一次算好，
/// 滚动帧只克隆 `SharedString`（引用计数），与 Argus 的 `cell_values` 同理。
pub struct RowCells {
    pub id: u64,
    pub row_id: SharedString,
    pub checkbox_id: SharedString,
    pub homepage_id: Option<SharedString>,
    pub fork: bool,
    pub name: SharedString,
    pub owner: SharedString,
    /// `None` 表示描述为空，显示占位符“—”。
    pub description: Option<SharedString>,
    pub status_text: SharedString,
    pub status_kind: StatusKind,
    pub updated: SharedString,
    /// (显示文本, 链接)
    pub homepage: Option<(SharedString, SharedString)>,
}

pub struct TableData {
    pub rows: Arc<Vec<RepoRow>>,
    pub view: Arc<Vec<u32>>,
    pub statuses: Arc<HashMap<u64, RepoStatus>>,
    pub now: OffsetDateTime,
    /// 与 `view` 一一对应，滚动帧直接复用。
    pub cells: Arc<Vec<RowCells>>,
    pub name_summary: SharedString,
    pub behind_summary: SharedString,
    pub updated_summary: SharedString,
}

impl TableData {
    pub fn new(
        rows: Arc<Vec<RepoRow>>,
        view: Arc<Vec<u32>>,
        statuses: Arc<HashMap<u64, RepoStatus>>,
        now: OffsetDateTime,
    ) -> Self {
        let mut cells = Vec::with_capacity(view.len());
        let mut behind = 0;
        let mut newest: Option<OffsetDateTime> = None;
        for &index in view.iter() {
            let Some(row) = rows.get(index as usize) else {
                continue;
            };
            let status = statuses.get(&row.id);
            let kind = status.map_or(StatusKind::Unknown, |status| status.kind);
            if kind == StatusKind::Behind {
                behind += 1;
            }
            if let Some(time) = row.latest_commit_at {
                newest = Some(newest.map_or(time, |current| current.max(time)));
            }
            let homepage = row.homepage.as_ref().map(|homepage| {
                let label =
                    format::homepage_label(homepage).unwrap_or_else(|| homepage.to_string());
                (
                    SharedString::from(label),
                    SharedString::from(homepage.to_string()),
                )
            });
            cells.push(RowCells {
                id: row.id,
                row_id: SharedString::from(format!("repo-row-{}", row.id)),
                checkbox_id: SharedString::from(format!("sync-box-{}", row.id)),
                homepage_id: homepage
                    .as_ref()
                    .map(|_| SharedString::from(format!("homepage-{}", row.id))),
                fork: row.fork,
                name: SharedString::from(row.name.to_string()),
                owner: SharedString::from(row.owner.to_string()),
                description: (!row.description.is_empty())
                    .then(|| SharedString::from(row.description.to_string())),
                status_text: SharedString::from(
                    status.map_or_else(|| "未检查".to_owned(), |status| status.text.to_string()),
                ),
                status_kind: kind,
                updated: row.latest_commit_at.map_or_else(
                    || SharedString::from("—"),
                    |time| SharedString::from(format::relative_time(time, now)),
                ),
                homepage,
            });
        }
        let updated_summary = newest
            .map(|time| format::relative_time(time, now))
            .unwrap_or_else(|| "—".to_owned());
        Self {
            name_summary: SharedString::from(format!("{} 个仓库", view.len())),
            behind_summary: SharedString::from(format!("{behind} 落后")),
            updated_summary: SharedString::from(updated_summary),
            cells: Arc::new(cells),
            rows,
            view,
            statuses,
            now,
        }
    }

    pub fn row(&self, index: usize) -> Option<&RepoRow> {
        let index = *self.view.get(index)? as usize;
        self.rows.get(index)
    }

    pub fn len(&self) -> usize {
        self.view.len()
    }

    pub fn is_empty(&self) -> bool {
        self.view.is_empty()
    }
}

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
    fn visible_keys(layout: &TableLayout) -> Vec<String> {
        let mut keys = Vec::with_capacity(layout.order.len());
        keys.push("name".to_owned());
        for key in &layout.order {
            if key != "name" && !layout.is_hidden(key) {
                keys.push(key.clone());
            }
        }
        keys
    }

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
        for key in Self::visible_keys(layout) {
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

    /// 表头的两行汇总值：上行汇总，下行列名。汇总在数据安装时算好，滚动帧直接复用。
    fn summary(&self, key: &str) -> Option<SharedString> {
        match key {
            "name" => Some(self.data.name_summary.clone()),
            "status" => Some(self.data.behind_summary.clone()),
            "updated" => Some(self.data.updated_summary.clone()),
            _ => None,
        }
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
            // 可排序列的表头还画 12 px 的排序箭头和 2 px 间距。
            width += 14.;
        }
        if let Some(summary) = self.summary(key) {
            width = width.max(measure_text(
                window,
                &summary,
                theme::font(15.),
                FontWeight::NORMAL,
            ));
        }
        let mut widest: f32 = 0.;
        for cells in self.data.cells.iter() {
            let cell = match key {
                "name" => {
                    let name =
                        measure_text(window, &cells.name, theme::font(13.), theme::LABEL_WEIGHT);
                    let owner =
                        measure_text(window, &cells.owner, theme::font(12.), FontWeight::NORMAL);
                    // 图标 16 + 间距 8 + 名称 + 间距 6 + 用户。
                    16. + 8. + name + 6. + owner
                }
                "status" => {
                    // 状态点 7 + 间距 7 + 文字。
                    7. + 7.
                        + measure_text(
                            window,
                            &cells.status_text,
                            theme::font(12.),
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
    let mut order = Vec::with_capacity(layout.order.len());
    order.push("name".to_owned());
    let mut visible = visible_movable.iter().cloned();
    for key in &layout.order {
        if key == "name" {
            continue;
        }
        if layout.is_hidden(key) {
            order.push(key.clone());
        } else if let Some(next) = visible.next() {
            order.push(next);
        } else {
            order.push(key.clone());
        }
    }
    order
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
        // Argus 进程列表的两行表头：上行是列汇总值，下行是列名。
        let summary = self.summary(&key);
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
        let mut content = div()
            .w_full()
            .h_full()
            .flex()
            .flex_col()
            .justify_end()
            .gap(px(2.))
            .pt(px(4.))
            .pb(px(6.))
            .when(right, |this| this.items_end());
        if let Some(summary) = summary {
            content = content.child(
                div()
                    .whitespace_nowrap()
                    .font_family(theme::display())
                    .text_size(theme::font(15.))
                    .line_height(relative(1.25))
                    .text_color(palette.ink)
                    .child(summary),
            );
        }
        content = content.child(
            div()
                .flex()
                .items_center()
                .gap(px(2.))
                .whitespace_nowrap()
                .text_size(theme::font(12.))
                .text_color(if active { palette.ink } else { palette.muted })
                .font_weight(theme::LABEL_WEIGHT)
                .child(label)
                .when(active, |this| {
                    this.child(
                        Icon::new(if descending {
                            IconName::ChevronDown
                        } else {
                            IconName::ChevronUp
                        })
                        .size(px(12.))
                        .text_color(palette.ink),
                    )
                }),
        );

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
            .rounded(px(4.))
            .cursor_pointer()
            .hover(move |style| style.bg(palette.hover))
            .active(move |style| style.bg(palette.press));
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
        div()
            .id(cells.row_id.clone())
            .relative()
            .rounded(px(4.))
            .text_color(palette.ink)
            .when(detail_selected, |this| {
                this.bg(palette.accent.opacity(0.15))
            })
            .when(!detail_selected && sync_selected, |this| {
                this.bg(palette.hover)
            })
            .when(detail_selected, |this| {
                this.child(
                    div()
                        .absolute()
                        .left(px(0.))
                        .top(px(8.))
                        .bottom(px(8.))
                        .w(px(3.))
                        .rounded(px(2.))
                        .bg(palette.accent),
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
            "name" => name_cell(cells, &palette),
            "status" => status_cell(cells, &palette),
            "updated" => div()
                .size_full()
                .flex()
                .items_center()
                .justify_end()
                .text_size(theme::font(12.))
                .text_color(palette.muted)
                .child(cells.updated.clone())
                .into_any_element(),
            "description" => {
                let (text, color) = match &cells.description {
                    Some(text) => (text.clone(), palette.muted),
                    None => (SharedString::from("—"), palette.faint),
                };
                div()
                    .min_w_0()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .text_size(theme::font(12.))
                    .text_color(color)
                    .child(text)
                    .into_any_element()
            }
            "homepage" => homepage_cell(cells, &palette),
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

/// 右键按下所在列的文字，供“复制当前列”使用。
pub(crate) fn cell_text(
    row: &RepoRow,
    key: &str,
    now: OffsetDateTime,
    status: Option<&RepoStatus>,
) -> Option<(String, String)> {
    match key {
        "name" => Some(("名称".to_owned(), row.full_name.to_string())),
        "status" => Some((
            "状态".to_owned(),
            status
                .map(|status| status.text.to_string())
                .unwrap_or_else(|| "未检查".to_owned()),
        )),
        "updated" => Some((
            "最新提交".to_owned(),
            row.latest_commit_at
                .map_or_else(|| "—".to_owned(), |time| format::relative_time(time, now)),
        )),
        "description" => Some(("描述".to_owned(), row.description.to_string())),
        "homepage" => row
            .homepage
            .as_ref()
            .map(|homepage| ("主页".to_owned(), homepage.to_string())),
        _ => None,
    }
}

/// 行菜单“复制全部信息”的文本。
pub fn repo_details_text(row: &RepoRow, status: Option<&RepoStatus>) -> String {
    let mut lines = vec![
        format!("完整名称：{}", row.full_name),
        format!("所属用户：{}", row.owner),
        format!("默认分支：{}", row.default_branch),
        format!(
            "上游仓库：{}",
            row.parent_full_name.as_deref().unwrap_or("—")
        ),
        format!(
            "状态：{}",
            status
                .map(|status| status.text.to_string())
                .unwrap_or_else(|| "未检查".to_owned())
        ),
        format!(
            "最新提交：{}",
            row.latest_commit_at
                .map_or_else(|| "—".to_owned(), format::absolute_time)
        ),
    ];
    if !row.description.is_empty() {
        lines.push(format!("描述：{}", row.description));
    }
    if let Some(homepage) = &row.homepage {
        lines.push(format!("主页：{homepage}"));
    }
    lines.push(format!("地址：{}", row.html_url));
    lines.join("\n")
}

fn checkbox_face(palette: &Palette, checked: bool, indeterminate: bool) -> Div {
    let active = checked || indeterminate;
    div()
        .w(px(16.))
        .h(px(16.))
        .rounded(px(4.))
        .border_1()
        .border_color(if active {
            palette.accent
        } else {
            palette.stroke_strong
        })
        .bg(if active {
            palette.accent
        } else {
            palette.background
        })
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
        .id(cells.checkbox_id.clone())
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

fn name_cell(cells: &RowCells, palette: &Palette) -> AnyElement {
    div()
        .size_full()
        .flex()
        .items_center()
        .gap(px(8.))
        .child(
            Icon::new(if cells.fork {
                IconName::GitFork
            } else {
                IconName::Book
            })
            .size(px(16.))
            .text_color(if cells.fork {
                palette.accent
            } else {
                palette.faint
            }),
        )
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
                        .text_size(theme::font(13.))
                        .text_color(palette.ink)
                        .child(cells.name.clone()),
                )
                .child(
                    div()
                        .flex_shrink_0()
                        .max_w(px(180.))
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .text_size(theme::font(12.))
                        .text_color(palette.muted)
                        .child(cells.owner.clone()),
                ),
        )
        .into_any_element()
}

fn status_cell(cells: &RowCells, palette: &Palette) -> AnyElement {
    let color = palette.status(cells.status_kind);
    div()
        .size_full()
        .flex()
        .items_center()
        .justify_end()
        .gap(px(7.))
        .text_size(theme::font(12.))
        .text_color(palette.ink)
        .child(crate::ui::widgets::dot(color, 7.))
        .child(
            div()
                .min_w_0()
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .child(cells.status_text.clone()),
        )
        .into_any_element()
}

fn homepage_cell(cells: &RowCells, palette: &Palette) -> AnyElement {
    let Some((label, url)) = &cells.homepage else {
        return div()
            .text_size(theme::font(12.))
            .text_color(palette.faint)
            .child("—")
            .into_any_element();
    };
    let url = url.clone();
    div()
        .id(cells.homepage_id.clone().unwrap_or_default())
        .min_w_0()
        .overflow_hidden()
        .whitespace_nowrap()
        .text_ellipsis()
        .text_size(theme::font(12.))
        .text_color(palette.accent)
        .cursor_pointer()
        .hover(|style| style.text_color(palette.ink))
        .child(label.clone())
        .on_click(move |event, _, cx| {
            if event.standard_click() {
                cx.open_url(&url);
            }
        })
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::{
        RepoDelegate, RepoRow, RepoStatus, TableLayout, cell_text, column_description,
        reordered_order, repo_details_text, sort_key_for,
    };
    use time::OffsetDateTime;

    fn sample_row() -> RepoRow {
        RepoRow {
            id: 7,
            full_name: "owner/sample".into(),
            owner: "owner".into(),
            name: "sample".into(),
            fork: true,
            description: "描述".into(),
            homepage: Some("https://example.com".into()),
            default_branch: "main".into(),
            parent_full_name: Some("upstream/sample".into()),
            parent_default_branch: Some("main".into()),
            html_url: "https://github.com/owner/sample".into(),
            private: false,
            archived: false,
            stars: 1,
            language: Some("Rust".into()),
            latest_commit_at: Some(OffsetDateTime::from_unix_timestamp(1_700_000_000).unwrap()),
        }
    }

    #[test]
    fn every_data_column_is_sortable() {
        // 与 Argus 的进程列表一致：每个数据列的表头都可点击排序。
        for key in crate::settings::REPO_COLUMN_KEYS {
            assert!(sort_key_for(key).is_some(), "column {key} should sort");
        }
        assert_eq!(sort_key_for("select"), None);
    }

    #[test]
    fn every_data_column_has_a_description() {
        // 表头悬浮提示与 Argus 一样描述列含义，每个数据列都必须有。
        for key in crate::settings::REPO_COLUMN_KEYS {
            assert!(
                !column_description(key).is_empty(),
                "column {key} should have a tooltip"
            );
        }
    }

    #[test]
    fn reordering_keeps_hidden_columns_in_their_slot() {
        let mut layout = TableLayout::default();
        layout.hidden.push("description".to_owned());
        let order = reordered_order(
            &layout,
            &[
                "homepage".to_owned(),
                "status".to_owned(),
                "updated".to_owned(),
            ],
        );
        assert_eq!(
            order,
            vec!["name", "homepage", "status", "description", "updated"]
        );
    }

    #[test]
    fn details_text_lists_the_repository_fields() {
        let row = sample_row();
        let text = repo_details_text(&row, Some(&RepoStatus::behind(2, 1)));
        assert!(text.contains("完整名称：owner/sample"));
        assert!(text.contains("上游仓库：upstream/sample"));
        assert!(text.contains("状态：落后 2 个提交"));
        assert!(text.contains("地址：https://github.com/owner/sample"));
    }

    #[test]
    fn cell_text_copies_the_clicked_column() {
        let row = sample_row();
        let status = RepoStatus::latest();
        assert_eq!(
            cell_text(&row, "status", OffsetDateTime::UNIX_EPOCH, Some(&status)),
            Some(("状态".to_owned(), "已是最新".to_owned()))
        );
        assert_eq!(
            cell_text(&row, "name", OffsetDateTime::UNIX_EPOCH, None),
            Some(("名称".to_owned(), "owner/sample".to_owned()))
        );
        // 「最新提交」列复制的是分支最新提交时间；未知时返回占位符。
        assert_eq!(
            cell_text(&row, "updated", OffsetDateTime::UNIX_EPOCH, None),
            Some(("最新提交".to_owned(), "刚刚".to_owned()))
        );
        let mut row = row;
        row.latest_commit_at = None;
        assert_eq!(
            cell_text(&row, "updated", OffsetDateTime::UNIX_EPOCH, None),
            Some(("最新提交".to_owned(), "—".to_owned()))
        );
    }

    #[test]
    fn visible_columns_keep_the_name_first_and_skip_hidden() {
        let mut layout = TableLayout::default();
        layout.hidden.push("description".to_owned());
        assert_eq!(
            RepoDelegate::visible_keys(&layout),
            vec!["name", "status", "updated", "homepage"]
        );
    }
}
