//! 仓库表格的视图层：几何、滚动、命中测试与交互都在 Rust 侧完成，
//! Slint 只按 `Ui` 快照绘制。几何与 egui 端一致（该端已与 GPUI 逐像素对齐）：
//! 表头 52（两行）、行高 30、单元格左右内边距 10、选择列 36、名称列固定、
//! 其余列横向滚动，滚动条 10px 覆盖在右缘/底缘。

use std::time::{Duration, Instant};

use gfs_state::{AppState, ColumnSpec};

use crate::scroll::{Axis, Offset, ScrollState, thumb};

pub const EDGE_REACH: f32 = 4.;
pub const SCROLLBAR: f32 = 10.;
/// 双击（同一位置附近）的间隔上限。
const DOUBLE_CLICK: Duration = Duration::from_millis(400);
/// 按住表头拖动列的最小距离。
const DRAG_THRESHOLD: f32 = 6.;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub fn right(self) -> f32 {
        self.x + self.w
    }
    pub fn bottom(self) -> f32 {
        self.y + self.h
    }
    pub fn contains(self, p: (f32, f32)) -> bool {
        p.0 >= self.x && p.0 < self.right() && p.1 >= self.y && p.1 < self.bottom()
    }
}

/// 从 Theme 读取的布局常量（逻辑像素）。
#[derive(Clone, Copy)]
pub struct Metrics {
    pub titlebar: f32,
    pub status: f32,
    pub page_header: f32,
    pub metrics_band: f32,
    pub row: f32,
    pub header: f32,
    pub toolbar: f32,
    pub padding: f32,
}

impl Metrics {
    /// 页面内容区左上角（窗口坐标）。
    pub fn page_origin(&self, nav: f32) -> (f32, f32) {
        (nav + self.padding, self.titlebar + self.padding)
    }
    /// 工作区卡片的顶部（窗口坐标）。
    pub fn card_top(&self) -> f32 {
        self.titlebar + self.padding + self.page_header + 12. + self.metrics_band + 12.
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cursor {
    Default,
    ResizeHorizontal,
    Pointer,
}

pub struct ColumnDrag {
    pub index: usize,
    pub label: String,
    pub width: f32,
    pub pointer: (f32, f32),
    pub gap: Option<usize>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PressArea {
    Header(usize),
    Body,
    ScrollbarV,
    ScrollbarH,
}

pub struct TableView {
    pub metrics: Metrics,
    pub scroll: ScrollState,
    pub columns: Vec<ColumnSpec>,
    pub rect: Rect,
    pub header: Rect,
    pub body: Rect,
    pub fixed_width: f32,
    pub scrollable_width: f32,
    pub scroll_viewport: f32,
    pub rows_height: f32,
    pub row_count: usize,
    pub hover_row: Option<usize>,
    pub hover_column: Option<usize>,
    pub homepage_hover_row: Option<usize>,
    pub edge_hover: Option<usize>,
    pub edge_drag: Option<usize>,
    pub resize: Option<(usize, f32, f32)>,
    pub drag: Option<ColumnDrag>,
    pub suppress_header_click: bool,
    pub cursor: Cursor,
    /// 每行是否有主页链接（手形光标与链接点击）。
    pub homepage_rows: Vec<bool>,
    press: Option<(PressArea, (f32, f32))>,
    last_press: Option<(Instant, (f32, f32))>,
}

impl TableView {
    pub fn new(metrics: Metrics) -> Self {
        Self {
            metrics,
            scroll: ScrollState::default(),
            columns: Vec::new(),
            rect: Rect::default(),
            header: Rect::default(),
            body: Rect::default(),
            fixed_width: 0.,
            scrollable_width: 0.,
            scroll_viewport: 0.,
            rows_height: 0.,
            row_count: 0,
            hover_row: None,
            hover_column: None,
            homepage_hover_row: None,
            edge_hover: None,
            edge_drag: None,
            resize: None,
            drag: None,
            suppress_header_click: false,
            cursor: Cursor::Default,
            homepage_rows: Vec::new(),
            press: None,
            last_press: None,
        }
    }

    /// 重新计算表格几何（视口尺寸、导航宽度与详情栏宽度变化时）。
    pub fn layout(&mut self, state: &AppState, viewport: (f32, f32), nav: f32) {
        let m = self.metrics;
        let details = if state.settings.value.details_shown {
            state.clamp_details_width(state.settings.value.details_width)
        } else {
            0.
        };
        let left = nav + m.padding;
        let top = m.card_top() + m.toolbar;
        let width = (viewport.0 - nav - 2. * m.padding - details).max(0.);
        let height = (viewport.1 - m.status - m.padding - top).max(0.);
        self.columns = state.columns();
        self.fixed_width = self
            .columns
            .iter()
            .take_while(|column| column.fixed_left)
            .map(|column| column.width)
            .sum();
        self.scrollable_width = self
            .columns
            .iter()
            .skip_while(|column| column.fixed_left)
            .map(|column| column.width)
            .sum();
        self.scroll_viewport = (width - self.fixed_width - SCROLLBAR).max(0.);
        self.row_count = state.table.len();
        self.rows_height = self.row_count as f32 * m.row;
        self.rect = Rect {
            x: left,
            y: top,
            w: width,
            h: height,
        };
        self.header = Rect {
            x: left,
            y: top,
            w: width,
            h: m.header,
        };
        self.body = Rect {
            x: left,
            y: top + m.header,
            w: width,
            h: (height - m.header).max(0.),
        };
        self.homepage_rows = state
            .table
            .cells
            .iter()
            .map(|cells| cells.homepage.is_some())
            .collect();
        let max_y = self.max_y();
        if self.scroll.offset.y > max_y {
            self.scroll.scroll_to(Axis::Vertical, max_y, max_y);
        }
    }

    pub fn max_x(&self) -> f32 {
        (self.scrollable_width - self.scroll_viewport).max(0.)
    }

    pub fn max_y(&self) -> f32 {
        (self.rows_height - self.body.h).max(0.)
    }

    pub fn max_offset(&self) -> Offset {
        Offset {
            x: self.max_x(),
            y: self.max_y(),
        }
    }

    /// 列在内容坐标里的左缘（不含横向滚动）。
    pub fn column_x(&self, index: usize) -> f32 {
        if index < 2 {
            self.columns[..index]
                .iter()
                .map(|column| column.width)
                .sum()
        } else {
            self.fixed_width
                + self.columns[2..index]
                    .iter()
                    .map(|column| column.width)
                    .sum::<f32>()
        }
    }

    /// 列在窗口坐标里的矩形（滚动列减去横向偏移）。
    pub fn column_rect(&self, index: usize) -> Rect {
        let column = &self.columns[index];
        let x = if column.fixed_left {
            self.rect.x + self.column_x(index)
        } else {
            self.rect.x + self.column_x(index) - self.scroll.offset.x
        };
        Rect {
            x,
            y: self.rect.y,
            w: column.width,
            h: self.rect.h,
        }
    }

    fn header_column_at(&self, p: (f32, f32)) -> Option<usize> {
        if !self.header.contains(p) {
            return None;
        }
        (0..self.columns.len()).find(|index| {
            let rect = self.column_rect(*index);
            p.0 >= rect.x && p.0 < rect.right()
        })
    }

    fn body_column_at(&self, p: (f32, f32)) -> Option<usize> {
        if !self.body.contains(p) {
            return None;
        }
        (0..self.columns.len()).find(|index| {
            let rect = self.column_rect(*index);
            p.0 >= rect.x && p.0 < rect.right()
        })
    }

    pub fn row_at(&self, p: (f32, f32)) -> Option<usize> {
        if !self.body.contains(p) {
            return None;
        }
        let rel = p.1 - self.body.y + self.scroll.offset.y;
        let index = (rel / self.metrics.row).floor();
        if index < 0. || index >= self.row_count as f32 {
            None
        } else {
            Some(index as usize)
        }
    }

    /// 列右缘 4px 内的缩放命中（选择列除外）。
    fn edge_at(&self, p: (f32, f32)) -> Option<usize> {
        if !self.header.contains(p) {
            return None;
        }
        (0..self.columns.len())
            .filter_map(|index| {
                let rect = self.column_rect(index);
                let distance = (rect.right() - p.0).abs();
                (distance <= EDGE_REACH).then_some((index, distance))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(index, _)| index)
            .filter(|index| *index > 0 && *index < self.columns.len())
    }

    fn vertical_track(&self) -> Rect {
        Rect {
            x: self.rect.right() - SCROLLBAR,
            y: self.body.y,
            w: SCROLLBAR,
            h: self.body.h,
        }
    }

    fn horizontal_track(&self) -> Rect {
        Rect {
            x: self.rect.x,
            y: self.rect.bottom() - SCROLLBAR,
            w: (self.rect.w - SCROLLBAR).max(0.),
            h: SCROLLBAR,
        }
    }

    pub fn vertical_thumb(&self) -> Option<(f32, f32)> {
        thumb(
            self.scroll.offset.y,
            self.max_y(),
            self.body.h,
            self.body.h,
            self.rows_height.max(self.body.h),
        )
    }

    pub fn horizontal_thumb(&self) -> Option<(f32, f32)> {
        thumb(
            self.scroll.offset.x,
            self.max_x(),
            (self.rect.w - SCROLLBAR).max(0.),
            self.scroll_viewport,
            self.scrollable_width.max(self.scroll_viewport),
        )
    }

    /// 指针是否在表格内（决定滚轮归属与光标）。
    pub fn contains(&self, p: (f32, f32)) -> bool {
        self.rect.contains(p)
    }

    /// 指针移动：拖动中前进拖动状态，否则更新悬停与光标。返回是否需要重绘。
    pub fn pointer_move(&mut self, p: (f32, f32), state: &mut AppState) -> bool {
        if let Some((index, start_x, start_width)) = self.resize {
            let min = self.columns[index].min_width;
            let max = self.columns[index].max_width;
            let width = (start_width + (p.0 - start_x)).clamp(min, max);
            let key = self.columns[index].key.clone();
            state.settings.value.repo_table.widths.insert(key, width);
            self.cursor = Cursor::ResizeHorizontal;
            return true;
        }
        if let Some(drag) = self.drag.as_mut() {
            drag.pointer = p;
            let index = drag.index;
            let gap = self.drop_gap(p.0, index);
            if let Some(drag) = self.drag.as_mut() {
                drag.gap = gap;
            }
            self.cursor = Cursor::Pointer;
            return true;
        }
        if self.scroll.v_drag || self.scroll.h_drag {
            let travel = (
                self.horizontal_thumb()
                    .map(|(_, length)| ((self.rect.w - SCROLLBAR).max(0.) - length).max(0.))
                    .unwrap_or(0.),
                self.vertical_thumb()
                    .map(|(_, length)| (self.body.h - length).max(0.))
                    .unwrap_or(0.),
            );
            self.scroll
                .bar_pointer(p, self.max_y(), self.max_x(), (travel.0, travel.1));
            return true;
        }
        let mut changed = false;
        let hover_row = self.row_at(p);
        if hover_row != self.hover_row {
            self.hover_row = hover_row;
            changed = true;
        }
        let (hover_column, edge_hover) = if self.header.contains(p) {
            (self.header_column_at(p), self.edge_at(p))
        } else {
            (None, None)
        };
        if hover_column != self.hover_column {
            self.hover_column = hover_column;
            changed = true;
        }
        if edge_hover != self.edge_hover {
            self.edge_hover = edge_hover;
            changed = true;
        }
        let homepage_hover_row = hover_row.filter(|index| {
            self.homepage_rows.get(*index).copied().unwrap_or(false)
                && self
                    .body_column_at(p)
                    .and_then(|index| self.columns.get(index))
                    .is_some_and(|column| column.key == "homepage")
        });
        if homepage_hover_row != self.homepage_hover_row {
            self.homepage_hover_row = homepage_hover_row;
            changed = true;
        }
        let cursor = if self.edge_hover.is_some() {
            Cursor::ResizeHorizontal
        } else if homepage_hover_row.is_some() {
            Cursor::Pointer
        } else {
            Cursor::Default
        };
        if cursor != self.cursor {
            self.cursor = cursor;
            changed = true;
        }
        changed
    }

    /// 左键按下：优先处理列缘缩放、滚动条拖动与双击自适应；其余记录按压点。
    pub fn left_press(&mut self, p: (f32, f32), now: Instant, state: &mut AppState) -> bool {
        self.suppress_header_click = false;
        let double = self.last_press.is_some_and(|(time, pos)| {
            now.saturating_duration_since(time) < DOUBLE_CLICK
                && (pos.0 - p.0).abs() < 4.
                && (pos.1 - p.1).abs() < 4.
        });
        self.last_press = Some((now, p));
        // 表头列缘：双击自适应列宽，单击开始缩放。
        if self.header.contains(p)
            && let Some(index) = self.edge_at(p)
        {
            if double {
                let key = self.columns[index].key.clone();
                state.effects.push(gfs_state::Effect::FitColumn(key));
                self.suppress_header_click = true;
                return true;
            }
            self.resize = Some((index, p.0, self.columns[index].width));
            self.edge_drag = Some(index);
            self.press = Some((PressArea::Header(index), p));
            return true;
        }
        // 纵向滚动条：拇指拖动或按页滚动。
        if self.max_y() > 0. && self.vertical_track().contains(p) {
            if let Some((start, length)) = self.vertical_thumb() {
                let track = self.vertical_track();
                let travel = (self.body.h - length).max(0.);
                let thumb_top = track.y + if self.max_y() > 0. { start } else { 0. };
                if p.1 >= thumb_top && p.1 < thumb_top + length {
                    self.scroll.set_pointer(p);
                    self.scroll.v_drag = true;
                } else {
                    let target = if p.1 < thumb_top {
                        self.scroll.offset.y - self.body.h * 0.9
                    } else {
                        self.scroll.offset.y + self.body.h * 0.9
                    };
                    let _ = travel;
                    self.scroll.scroll_to(Axis::Vertical, target, self.max_y());
                }
            }
            self.press = Some((PressArea::ScrollbarV, p));
            return true;
        }
        if self.max_x() > 0. && self.horizontal_track().contains(p) {
            if let Some((start, length)) = self.horizontal_thumb() {
                let track = self.horizontal_track();
                let thumb_left = track.x + start;
                if p.0 >= thumb_left && p.0 < thumb_left + length {
                    self.scroll.set_pointer(p);
                    self.scroll.h_drag = true;
                } else {
                    let target = if p.0 < thumb_left {
                        self.scroll.offset.x - self.scroll_viewport * 0.9
                    } else {
                        self.scroll.offset.x + self.scroll_viewport * 0.9
                    };
                    self.scroll
                        .scroll_to(Axis::Horizontal, target, self.max_x());
                }
            }
            self.press = Some((PressArea::ScrollbarH, p));
            return true;
        }
        if let Some(index) = self.header_column_at(p) {
            self.press = Some((PressArea::Header(index), p));
            return true;
        }
        if self.body.contains(p) {
            self.press = Some((PressArea::Body, p));
            return true;
        }
        false
    }

    /// 左键松开：结束缩放/拖动，否则执行点击语义。
    pub fn left_release(&mut self, p: (f32, f32), state: &mut AppState) -> bool {
        if self.resize.take().is_some() {
            self.edge_drag = None;
            self.edge_hover = None;
            self.suppress_header_click = true;
            self.press = None;
            state.save_settings();
            return true;
        }
        if self.scroll.v_drag || self.scroll.h_drag {
            self.scroll.v_drag = false;
            self.scroll.h_drag = false;
            self.press = None;
            return true;
        }
        if let Some(drag) = self.drag.take() {
            self.suppress_header_click = true;
            if let Some(gap) = drag.gap {
                let to = if drag.index < gap { gap - 1 } else { gap };
                if to != drag.index {
                    state.move_column(drag.index, to);
                }
            }
            self.press = None;
            return true;
        }
        let Some((area, start)) = self.press.take() else {
            return false;
        };
        let moved =
            (p.0 - start.0).abs() > DRAG_THRESHOLD || (p.1 - start.1).abs() > DRAG_THRESHOLD;
        match area {
            PressArea::Header(index) => {
                if index == 0 {
                    if !moved {
                        let checked = !state.all_visible_selected();
                        state.select_all_visible(checked);
                    }
                    return true;
                }
                if !moved
                    && !self.suppress_header_click
                    && let Some(sort) = gfs_state::sort_key_for(&self.columns[index].key)
                {
                    let descending = if state.sort.key == sort {
                        !state.sort.descending
                    } else {
                        false
                    };
                    state.set_sort(sort, descending);
                }
                false
            }
            PressArea::Body => {
                if moved {
                    return false;
                }
                let Some(row) = self.row_at(p) else {
                    return false;
                };
                let column = self
                    .body_column_at(p)
                    .and_then(|index| self.columns.get(index).map(|column| column.key.clone()));
                match column.as_deref() {
                    Some("select") => {
                        if let Some(cells) = state.table.cells.get(row) {
                            let id = cells.id;
                            let checked = !state.is_sync_selected(id);
                            state.set_sync_selected(id, checked);
                        }
                        true
                    }
                    Some("homepage") => {
                        if let Some(cells) = state.table.cells.get(row)
                            && let Some((_, url)) = cells.homepage.as_ref()
                        {
                            state
                                .effects
                                .push(gfs_state::Effect::OpenUrl(url.to_string()));
                            return true;
                        }
                        false
                    }
                    _ => {
                        if let Some(cells) = state.table.cells.get(row) {
                            state.select_detail(cells.id);
                        }
                        false
                    }
                }
            }
            PressArea::ScrollbarV | PressArea::ScrollbarH => false,
        }
    }

    /// 右键：表头打开列菜单，表体打开行菜单。返回是否已处理。
    pub fn right_press(&mut self, p: (f32, f32), state: &mut AppState) -> bool {
        if self.header.contains(p)
            && let Some(index) = self.header_column_at(p)
        {
            let key = self.columns[index].key.clone();
            state.open_repo_header_menu(&key, p.0, p.1);
            return true;
        }
        if let Some(row) = self.row_at(p) {
            let column = self
                .body_column_at(p)
                .filter(|index| self.columns[*index].key != "select")
                .map(|index| self.columns[index].key.clone());
            state.open_repo_row_menu(row, column, p.0, p.1);
            return true;
        }
        false
    }

    /// 滚动条拖动中的指针位置（按下后不经过悬停也要跟手）。
    pub fn dragging_scrollbar(&self) -> bool {
        self.scroll.v_drag || self.scroll.h_drag
    }

    /// 滚轮：返回是否由表格消费。
    pub fn wheel(&mut self, p: (f32, f32), dx: f32, dy: f32, shift: bool) -> bool {
        if !self.contains(p) {
            return false;
        }
        self.scroll.wheel(dx, dy, shift, self.max_offset());
        true
    }

    /// 每帧推进滑行；返回偏移是否变化。
    pub fn tick(&mut self, now: Instant) -> bool {
        self.scroll.tick(now, self.max_offset())
    }

    /// 拖动列时：插入位置（按列中心判定）。
    fn drop_gap(&self, x: f32, drag_index: usize) -> Option<usize> {
        let mut gap = self.columns.len();
        for index in 2..self.columns.len() {
            let rect = self.column_rect(index);
            if x < rect.x + rect.w / 2. {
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

    /// 按下表头后移动超过阈值：开始列拖动。
    pub fn maybe_start_column_drag(&mut self, p: (f32, f32)) {
        if self.drag.is_some() || self.resize.is_some() {
            return;
        }
        let Some((PressArea::Header(index), _)) = self.press else {
            return;
        };
        if index < 2 || !self.columns[index].movable {
            return;
        }
        let Some((_, start)) = self.press else { return };
        let moved =
            (p.0 - start.0).abs() > DRAG_THRESHOLD || (p.1 - start.1).abs() > DRAG_THRESHOLD;
        if !moved {
            return;
        }
        let column = &self.columns[index];
        self.drag = Some(ColumnDrag {
            index,
            label: column.label.to_owned(),
            width: column.width,
            pointer: p,
            gap: None,
        });
        self.edge_hover = None;
    }

    /// 键盘移动详情行后把目标行滚动进视口。
    pub fn scroll_to_row(&mut self, row: usize) {
        let target = (row as f32 * self.metrics.row).clamp(0., self.max_y());
        self.scroll.scroll_to(Axis::Vertical, target, self.max_y());
    }
}
