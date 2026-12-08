//! 虚拟化仓库表格。
//!
//! 表格只绘制可见行，滚动、悬停、列宽拖拽和滚轮滑行都保存在 widget 自身
//! 的 Tree state 中，因此滚动帧不会重建应用视图，也不会触碰 500 行数据。
//! 视觉尺寸、列布局与交互与 GPUI 端 `RepoDelegate` / `DataTable` 一致。
use std::{
    cell::RefCell,
    collections::HashMap,
    sync::Arc,
    time::{Duration, Instant},
};

use iced::advanced::Renderer as _;
use iced::advanced::{
    Clipboard, Layout, Shell, Widget, layout, mouse, renderer,
    text::{self, Renderer as TextRenderer, Shaping, Wrapping},
    widget::{Tree, tree},
};
use iced::{
    Border, Color, Element, Event, Font, Length, Pixels, Point, Rectangle, Shadow, Size, alignment,
};

use gfs_model::SortOrder;

use crate::{
    app::Message,
    icons::{self, Icon},
    table_model::{
        self, CELL_PADDING, ColumnSpec, RowCells, SELECT_WIDTH, TableData, ellipsize, measure_text,
    },
    theme::{self, Palette},
};

const HEADER_HEIGHT: f32 = 52.;
const ROW_HEIGHT: f32 = 30.;
const SCROLLBAR: f32 = 10.;
const THUMB: f32 = 4.;
const THUMB_HOVER: f32 = 6.;
const MIN_THUMB: f32 = 17.;
const EDGE_REACH: f32 = 4.;
const PIXELS_PER_LINE: f32 = 100. / 3.;

#[derive(Clone, Debug)]
pub struct TableTooltip {
    pub text: String,
    pub anchor: Point,
}

#[derive(Clone, Debug)]
pub enum TableEvent {
    SelectRow(u64),
    ToggleSync(u64, bool),
    SelectAll(bool),
    Sort(String),
    HeaderMenu {
        key: String,
        position: Point,
    },
    RowMenu {
        row_ix: usize,
        column: Option<String>,
        position: Point,
    },
    ColumnWidth {
        key: String,
        width: f32,
    },
    ColumnOrder(Vec<String>),
    FitColumn(String),
    Homepage(String),
    Tooltip(Option<TableTooltip>),
}

pub struct RepoTable<'a> {
    pub data: Arc<TableData>,
    pub columns: Vec<ColumnSpec>,
    pub sort: SortOrder,
    pub detail_id: Option<u64>,
    pub sync_selected: &'a std::collections::HashSet<u64>,
    pub palette: Palette,
    pub epoch: u64,
    pub scroll_to: Option<(u64, usize)>,
    pub all_selected: bool,
    pub selected_visible: usize,
    pub shift: bool,
    pub on_event: fn(TableEvent) -> Message,
}

impl<'a> RepoTable<'a> {
    fn display_columns(&self, state: &TableState) -> Vec<ColumnSpec> {
        let mut columns = self.columns_with_drag(state);
        if let Some(resize) = &state.resize
            && let Some(column) = columns.get_mut(resize.index)
        {
            column.width = resize.width;
        }
        columns
    }

    fn columns_with_drag(&self, state: &TableState) -> Vec<ColumnSpec> {
        let Some(drag) = &state.drag else {
            return self.columns.clone();
        };
        let Some(from) = self
            .columns
            .iter()
            .position(|column| column.key == drag.key)
        else {
            return self.columns.clone();
        };
        if from == 0 {
            return self.columns.clone();
        }
        let mut movable: Vec<ColumnSpec> = self.columns[1..].to_vec();
        let key = self.columns[from].key.clone();
        if let Some(index) = movable.iter().position(|column| column.key == key) {
            movable.remove(index);
        }
        let insert = drag.target.min(movable.len());
        movable.insert(insert, self.columns[from].clone());
        let mut columns = vec![self.columns[0].clone()];
        columns.extend(movable);
        columns
    }
}

#[derive(Default)]
struct TableState {
    scroll_y: f32,
    scroll_x: f32,
    glide_y: Option<Glide>,
    glide_x: Option<Glide>,
    hover_row: Option<usize>,
    hover_header: Option<usize>,
    hover_checkbox: Option<usize>,
    hover_homepage: Option<usize>,
    hover_vbar: bool,
    hover_hbar: bool,
    edge_hover: Option<usize>,
    resize: Option<ResizeState>,
    drag: Option<ColumnDrag>,
    press: Option<PressState>,
    scroll_drag: Option<ScrollDrag>,
    last_edge_press: Option<(usize, Instant)>,
    columns_sig: Vec<(String, u32)>,
    epoch: u64,
    last_scroll_gen: u64,
    last_body_height: f32,
    last_view_width: f32,
    tooltip_key: Option<String>,
    cache: RefCell<TextCache>,
}

#[derive(Default)]
struct TextCache {
    epoch: u64,
    entries: HashMap<TextKey, Arc<str>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct TextKey {
    ptr: usize,
    len: usize,
    width: u16,
    size: u16,
    font: u8,
    weight: u8,
}

struct Glide {
    from: f32,
    to: f32,
    start: Instant,
    duration: Option<f32>,
    slope: f32,
    velocity: f32,
    written: f32,
}

struct ResizeState {
    index: usize,
    start_x: f32,
    start_width: f32,
    width: f32,
}

struct ColumnDrag {
    key: String,
    order: Vec<String>,
    target: usize,
    moved: bool,
    start_x: f32,
}

struct PressState {
    kind: PressKind,
}

enum PressKind {
    Row(u64),
    Checkbox(u64, bool),
    SelectAll,
    Header { index: usize, key: String },
    Homepage { row_ix: usize, url: String },
}

struct ScrollDrag {
    axis: Axis,
    grab: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Axis {
    Vertical,
    Horizontal,
}

impl Glide {
    fn progress(&self, now: Instant) -> f32 {
        match self.duration {
            Some(duration) if duration > 0. => {
                (now.saturating_duration_since(self.start).as_secs_f32() / duration).min(1.)
            }
            _ => 0.,
        }
    }

    fn value(&self, now: Instant) -> f32 {
        let (y, _) = glide_ease(self.slope, self.progress(now));
        self.from + (self.to - self.from) * y
    }

    fn velocity(&self, now: Instant) -> f32 {
        match self.duration {
            Some(duration) if duration > 0. => {
                let x = self.progress(now);
                if x >= 1. {
                    return 0.;
                }
                glide_ease(self.slope, x).1 * (self.to - self.from) / duration
            }
            _ => self.velocity,
        }
    }
}

/// Chromium 的 kInverseDelta：距离越长帧数越少。
fn segment(distance: f32) -> f32 {
    const RAMP_START: f32 = 120.;
    const RAMP_END: f32 = 480.;
    const MIN_FRAMES: f32 = 6.;
    const MAX_FRAMES: f32 = 12.;
    let slope = (MIN_FRAMES - MAX_FRAMES) / (RAMP_END - RAMP_START);
    let frames = (MAX_FRAMES + (distance.abs() - RAMP_START) * slope).clamp(MIN_FRAMES, MAX_FRAMES);
    frames / 60.
}

/// cubic-bezier(0.42, 0.42 * slope, 0.58, 1)：`x` 处的进度与斜率。
fn glide_ease(slope: f32, x: f32) -> (f32, f32) {
    let (x1, y1, x2, y2) = (0.42f32, 0.42 * slope, 0.58f32, 1f32);
    let (cx, cy) = (3. * x1, 3. * y1);
    let (bx, by) = (3. * (x2 - x1) - cx, 3. * (y2 - y1) - cy);
    let (ax, ay) = (1. - cx - bx, 1. - cy - by);
    let curve_x = |t: f32| ((ax * t + bx) * t + cx) * t;
    let speed_x = |t: f32| (3. * ax * t + 2. * bx) * t + cx;
    let mut t = x;
    for _ in 0..8 {
        let error = curve_x(t) - x;
        let speed = speed_x(t);
        if error.abs() < 1e-6 || speed.abs() < 1e-6 {
            break;
        }
        t = (t - error / speed).clamp(0., 1.);
    }
    if (curve_x(t) - x).abs() > 1e-4 {
        let (mut low, mut high) = (0f32, 1f32);
        for _ in 0..32 {
            t = (low + high) / 2.;
            if curve_x(t) < x {
                low = t;
            } else {
                high = t;
            }
        }
    }
    let y = ((ay * t + by) * t + cy) * t;
    let dy = (3. * ay * t + 2. * by) * t + cy;
    let dx = speed_x(t);
    (y, if dx.abs() < 1e-6 { 0. } else { dy / dx })
}

fn clamp_scroll(value: f32, max: f32) -> f32 {
    value.clamp(0., max.max(0.))
}

fn body_height(bounds: Rectangle) -> f32 {
    (bounds.height - HEADER_HEIGHT).max(0.)
}

fn total_content_height(rows: usize) -> f32 {
    rows as f32 * ROW_HEIGHT
}

fn max_scroll_y(rows: usize, bounds: Rectangle) -> f32 {
    (total_content_height(rows) - body_height(bounds)).max(0.)
}

fn max_scroll_x(columns: &[ColumnSpec], bounds: Rectangle) -> f32 {
    // `columns` 不含固定的选择列；滚动条常显在右侧 10px，也不能被列内容占用。
    let content: f32 = SELECT_WIDTH + columns.iter().map(|column| column.width).sum::<f32>();
    (content - bounds.width + SCROLLBAR).max(0.)
}

fn column_sig(columns: &[ColumnSpec]) -> Vec<(String, u32)> {
    columns
        .iter()
        .map(|column| (column.key.clone(), column.width.round() as u32))
        .collect()
}

fn fixed_width(columns: &[ColumnSpec]) -> f32 {
    SELECT_WIDTH + columns.first().map(|column| column.width).unwrap_or(0.)
}

fn column_rects(bounds: Rectangle, columns: &[ColumnSpec], scroll_x: f32) -> Vec<(f32, f32)> {
    let mut rects = Vec::with_capacity(columns.len());
    let mut x = bounds.x + SELECT_WIDTH;
    for (index, column) in columns.iter().enumerate() {
        if index > 0 {
            x = bounds.x
                + fixed_width(columns)
                + columns[1..index]
                    .iter()
                    .map(|column| column.width)
                    .sum::<f32>()
                - scroll_x;
        }
        rects.push((x, column.width));
    }
    rects
}

fn nearest_edge(
    cursor: Point,
    bounds: Rectangle,
    columns: &[ColumnSpec],
    scroll_x: f32,
) -> Option<usize> {
    if cursor.y < bounds.y || cursor.y > bounds.y + HEADER_HEIGHT {
        return None;
    }
    let rects = column_rects(bounds, columns, scroll_x);
    rects
        .iter()
        .enumerate()
        .filter(|(index, _)| *index > 0)
        .filter_map(|(index, (x, width))| {
            let right = x + width;
            let distance = (right - cursor.x).abs();
            (distance <= EDGE_REACH).then_some((index, distance))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(index, _)| index)
}

fn header_index(
    cursor: Point,
    bounds: Rectangle,
    columns: &[ColumnSpec],
    scroll_x: f32,
) -> Option<usize> {
    if cursor.y < bounds.y || cursor.y > bounds.y + HEADER_HEIGHT {
        return None;
    }
    if cursor.x < bounds.x + SELECT_WIDTH {
        return Some(0);
    }
    let rects = column_rects(bounds, columns, scroll_x);
    for (index, (x, width)) in rects.iter().enumerate() {
        let (x, width) = (*x, *width);
        if cursor.x >= x && cursor.x <= x + width {
            if index >= 1 && x < bounds.x + fixed_width(columns) {
                // 非固定列不能盖住名称列：滚动时名称列优先。
                if cursor.x < bounds.x + fixed_width(columns) {
                    return Some(1);
                }
            }
            return Some(index + 1);
        }
    }
    None
}

fn row_at(cursor: Point, bounds: Rectangle, scroll_y: f32, rows: usize) -> Option<usize> {
    let body = Rectangle {
        x: bounds.x,
        y: bounds.y + HEADER_HEIGHT,
        width: bounds.width,
        height: body_height(bounds),
    };
    if !body.contains(cursor) {
        return None;
    }
    let index = ((cursor.y - body.y + scroll_y) / ROW_HEIGHT).floor() as usize;
    (index < rows).then_some(index)
}

fn cell_key_at(
    cursor: Point,
    bounds: Rectangle,
    columns: &[ColumnSpec],
    scroll_x: f32,
) -> Option<String> {
    if cursor.x < bounds.x + SELECT_WIDTH {
        return None;
    }
    let rects = column_rects(bounds, columns, scroll_x);
    for (index, (x, width)) in rects.iter().enumerate() {
        let (x, width) = (*x, *width);
        if cursor.x >= x && cursor.x <= x + width {
            return columns.get(index).map(|column| column.key.clone());
        }
    }
    None
}

fn v_scrollbar(bounds: Rectangle, rows: usize, scroll_y: f32) -> Option<(Rectangle, Rectangle)> {
    let max = max_scroll_y(rows, bounds);
    if max <= 0.01 {
        return None;
    }
    let body = Rectangle {
        x: bounds.x,
        y: bounds.y + HEADER_HEIGHT,
        width: bounds.width,
        height: body_height(bounds),
    };
    let track = Rectangle {
        x: (bounds.x + bounds.width) - SCROLLBAR,
        y: body.y,
        width: SCROLLBAR,
        height: body.height,
    };
    let content_h = total_content_height(rows);
    let thumb_h = (body.height / content_h * body.height)
        .max(MIN_THUMB)
        .min(body.height);
    let thumb_y = body.y + (scroll_y / max) * (body.height - thumb_h);
    let thumb = Rectangle {
        x: track.x + (SCROLLBAR - THUMB) / 2.,
        y: thumb_y,
        width: THUMB,
        height: thumb_h,
    };
    Some((track, thumb))
}

fn h_scrollbar(
    bounds: Rectangle,
    columns: &[ColumnSpec],
    scroll_x: f32,
) -> Option<(Rectangle, Rectangle)> {
    let max = max_scroll_x(columns, bounds);
    if max <= 0.01 {
        return None;
    }
    let track = Rectangle {
        x: bounds.x,
        y: (bounds.y + bounds.height) - SCROLLBAR,
        width: bounds.width,
        height: SCROLLBAR,
    };
    let content = columns.iter().map(|column| column.width).sum::<f32>();
    let thumb_w = (bounds.width / content * bounds.width)
        .max(MIN_THUMB)
        .min(bounds.width);
    let thumb_x = bounds.x + (scroll_x / max) * (bounds.width - thumb_w);
    let thumb = Rectangle {
        x: thumb_x,
        y: track.y + (SCROLLBAR - THUMB) / 2.,
        width: thumb_w,
        height: THUMB,
    };
    Some((track, thumb))
}

impl<'a> Widget<Message, iced::Theme, iced::Renderer> for RepoTable<'a> {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fill)
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<TableState>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(TableState::default())
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        layout::Node::new(limits.max())
    }

    fn diff(&self, tree: &mut Tree) {
        let state = tree.state.downcast_mut::<TableState>();
        let sig = column_sig(&self.columns);
        if sig != state.columns_sig {
            state.columns_sig = sig;
            state.edge_hover = None;
            state.resize = None;
            state.drag = None;
        }
        if state.epoch != self.epoch {
            state.epoch = self.epoch;
            state.cache.borrow_mut().epoch = self.epoch;
            state.cache.borrow_mut().entries.clear();
            state.hover_row = None;
            state.hover_checkbox = None;
            state.hover_homepage = None;
            state.tooltip_key = None;
        }
        if let Some((generation, index)) = self.scroll_to
            && generation != state.last_scroll_gen
            && state.last_body_height > 0.
        {
            state.last_scroll_gen = generation;
            let top = index as f32 * ROW_HEIGHT;
            let bottom = top + ROW_HEIGHT;
            if top < state.scroll_y {
                state.scroll_y = top;
            } else if bottom > state.scroll_y + state.last_body_height {
                state.scroll_y = bottom - state.last_body_height;
            }
            state.glide_y = None;
        }
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _renderer: &iced::Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        _viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let state = tree.state.downcast_mut::<TableState>();
        state.last_body_height = body_height(bounds);
        state.last_view_width = bounds.width;
        let rows = self.data.len();
        state.scroll_y = clamp_scroll(state.scroll_y, max_scroll_y(rows, bounds));
        state.scroll_x = clamp_scroll(state.scroll_x, max_scroll_x(&self.columns, bounds));
        match event {
            Event::Window(iced::window::Event::RedrawRequested(now)) => {
                let mut animating = advance_glide(
                    &mut state.glide_y,
                    &mut state.scroll_y,
                    max_scroll_y(rows, bounds),
                    *now,
                );
                animating |= advance_glide(
                    &mut state.glide_x,
                    &mut state.scroll_x,
                    max_scroll_x(&self.columns, bounds),
                    *now,
                );
                if animating {
                    shell.request_redraw();
                }
            }
            Event::Mouse(mouse::Event::CursorLeft) => {
                let changed = state.hover_row.take().is_some()
                    || state.hover_header.take().is_some()
                    || state.hover_vbar
                    || state.hover_hbar
                    || state.hover_homepage.take().is_some();
                state.edge_hover = None;
                if changed {
                    shell.request_redraw();
                }
                if state.tooltip_key.take().is_some() {
                    shell.publish((self.on_event)(TableEvent::Tooltip(None)));
                }
            }
            Event::Mouse(mouse::Event::CursorMoved { position }) => {
                let position = *position;
                let inside = bounds.contains(position);
                let header = inside
                    .then(|| header_index(position, bounds, &self.columns, state.scroll_x))
                    .flatten();
                let row = inside
                    .then(|| row_at(position, bounds, state.scroll_y, rows))
                    .flatten();
                let checkbox = row.filter(|index| {
                    position.x < bounds.x + SELECT_WIDTH && self.data.cells.get(*index).is_some()
                });
                let edge = inside
                    .then(|| nearest_edge(position, bounds, &self.columns, state.scroll_x))
                    .flatten();
                let hover_home = row.and_then(|index| {
                    let key = cell_key_at(position, bounds, &self.columns, state.scroll_x)?;
                    (key == "homepage")
                        .then_some(index)
                        .filter(|_| self.data.cells.get(index).is_some())
                });
                let vbar = inside
                    && v_scrollbar(bounds, rows, state.scroll_y)
                        .is_some_and(|(track, _)| position.x >= track.x && position.y >= track.y);
                let hbar = inside
                    && h_scrollbar(bounds, &self.columns, state.scroll_x).is_some_and(
                        |(track, _)| {
                            position.y >= track.y
                                && position.x >= track.x
                                && position.x <= track.x + track.width
                        },
                    );

                let old_tooltip = state.tooltip_key.clone();
                let tooltip_key = header.and_then(|index| {
                    if index == 0 {
                        None
                    } else {
                        self.columns.get(index - 1).map(|column| column.key.clone())
                    }
                });
                if tooltip_key != old_tooltip {
                    state.tooltip_key = tooltip_key.clone();
                    let text = tooltip_key
                        .as_deref()
                        .map(table_model::column_description)
                        .filter(|text| !text.is_empty())
                        .map(str::to_owned);
                    shell.publish((self.on_event)(TableEvent::Tooltip(text.map(|text| {
                        TableTooltip {
                            text,
                            anchor: position,
                        }
                    }))));
                }

                let changed = state.hover_row != row
                    || state.hover_header != header
                    || state.hover_checkbox != checkbox
                    || state.hover_homepage != hover_home
                    || state.hover_vbar != vbar
                    || state.hover_hbar != hbar
                    || state.edge_hover != edge;
                state.hover_row = row;
                state.hover_header = header;
                state.hover_checkbox = checkbox;
                state.hover_homepage = hover_home;
                state.hover_vbar = vbar;
                state.hover_hbar = hbar;
                if state.resize.is_none() {
                    state.edge_hover = edge;
                }

                if let Some(resize) = state.resize.as_mut() {
                    let width = (resize.start_width + (position.x - resize.start_x)).clamp(
                        self.columns[resize.index].min_width,
                        self.columns[resize.index].max_width,
                    );
                    if (width - resize.width).abs() > 0.01 {
                        resize.width = width;
                        shell.request_redraw();
                    }
                    shell.capture_event();
                }
                if let Some(drag) = state.drag.as_mut()
                    && !drag.moved
                    && (position.x - drag.start_x).abs() > 4.
                {
                    drag.moved = true;
                }
                if let Some(drag) = state.drag.as_mut()
                    && drag.moved
                {
                    let order = drag.order.clone();
                    let target =
                        drag_target(position, bounds, &self.columns, state.scroll_x, &order);
                    if target != drag.target {
                        drag.target = target;
                        shell.request_redraw();
                    }
                }
                if let Some(scroll) = &state.scroll_drag {
                    let max = match scroll.axis {
                        Axis::Vertical => max_scroll_y(rows, bounds),
                        Axis::Horizontal => max_scroll_x(&self.columns, bounds),
                    };
                    let value = match scroll.axis {
                        Axis::Vertical => {
                            let Some((track, _)) = v_scrollbar(bounds, rows, state.scroll_y) else {
                                return;
                            };
                            let content_h = total_content_height(rows);
                            let thumb_h = (body_height(bounds) / content_h * body_height(bounds))
                                .max(MIN_THUMB)
                                .min(body_height(bounds));
                            let ratio = (position.y - track.y - scroll.grab)
                                / (body_height(bounds) - thumb_h).max(1.);
                            ratio * max
                        }
                        Axis::Horizontal => {
                            let Some((track, _)) =
                                h_scrollbar(bounds, &self.columns, state.scroll_x)
                            else {
                                return;
                            };
                            let content =
                                self.columns.iter().map(|column| column.width).sum::<f32>();
                            let thumb_w = (bounds.width / content * bounds.width)
                                .max(MIN_THUMB)
                                .min(bounds.width);
                            let ratio = (position.x - track.x - scroll.grab)
                                / (bounds.width - thumb_w).max(1.);
                            ratio * max
                        }
                    };
                    let value = clamp_scroll(value, max);
                    match scroll.axis {
                        Axis::Vertical => state.scroll_y = value,
                        Axis::Horizontal => state.scroll_x = value,
                    }
                    shell.request_redraw();
                    shell.capture_event();
                } else if changed {
                    shell.request_redraw();
                }
            }
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                let Some(position) = cursor.position() else {
                    return;
                };
                if !bounds.contains(position) {
                    return;
                }
                // 滚动条优先。
                if v_scrollbar(bounds, rows, state.scroll_y).is_some_and(|(track, thumb)| {
                    position.x >= track.x
                        && position.y >= track.y
                        && position.y <= track.y + track.height
                        && (position.y < thumb.y
                            || position.y > thumb.y + thumb.height
                            || position.x > thumb.x + thumb.width)
                }) {
                    let (track, thumb) = v_scrollbar(bounds, rows, state.scroll_y).unwrap();
                    let grabbed = if position.y >= thumb.y && position.y <= thumb.y + thumb.height {
                        position.y - thumb.y
                    } else {
                        thumb.height / 2.
                    };
                    state.scroll_drag = Some(ScrollDrag {
                        axis: Axis::Vertical,
                        grab: grabbed,
                    });
                    let _ = track;
                    let max = max_scroll_y(rows, bounds);
                    let ratio = (position.y - (bounds.y + HEADER_HEIGHT) - grabbed)
                        / (body_height(bounds) - thumb.height).max(1.);
                    state.scroll_y = clamp_scroll(ratio * max, max);
                    state.glide_y = None;
                    shell.request_redraw();
                    shell.capture_event();
                    return;
                }
                if h_scrollbar(bounds, &self.columns, state.scroll_x).is_some_and(
                    |(track, thumb)| {
                        position.y >= track.y
                            && position.x >= track.x
                            && position.x <= track.x + track.width
                            && (position.x < thumb.x
                                || position.x > thumb.x + thumb.width
                                || position.y > thumb.y + thumb.height)
                    },
                ) {
                    let (track, thumb) =
                        h_scrollbar(bounds, &self.columns, state.scroll_x).unwrap();
                    let grabbed = if position.x >= thumb.x && position.x <= thumb.x + thumb.width {
                        position.x - thumb.x
                    } else {
                        thumb.width / 2.
                    };
                    state.scroll_drag = Some(ScrollDrag {
                        axis: Axis::Horizontal,
                        grab: grabbed,
                    });
                    let max = max_scroll_x(&self.columns, bounds);
                    let ratio =
                        (position.x - track.x - grabbed) / (bounds.width - thumb.width).max(1.);
                    state.scroll_x = clamp_scroll(ratio * max, max);
                    state.glide_x = None;
                    shell.request_redraw();
                    shell.capture_event();
                    return;
                }
                if position.y <= bounds.y + HEADER_HEIGHT {
                    if let Some(edge) =
                        nearest_edge(position, bounds, &self.columns, state.scroll_x)
                    {
                        let now = Instant::now();
                        let double = state.last_edge_press.is_some_and(|(index, at)| {
                            index == edge && now.duration_since(at) < Duration::from_millis(400)
                        });
                        if double {
                            state.last_edge_press = None;
                            state.edge_hover = None;
                            shell.publish((self.on_event)(TableEvent::FitColumn(
                                self.columns[edge].key.clone(),
                            )));
                        } else {
                            state.last_edge_press = Some((edge, now));
                            state.resize = Some(ResizeState {
                                index: edge,
                                start_x: position.x,
                                start_width: self.columns[edge].width,
                                width: self.columns[edge].width,
                            });
                            state.edge_hover = Some(edge);
                            shell.request_redraw();
                        }
                        shell.capture_event();
                        return;
                    }
                    if let Some(index) =
                        header_index(position, bounds, &self.columns, state.scroll_x)
                    {
                        if index == 0 {
                            state.press = Some(PressState {
                                kind: PressKind::SelectAll,
                            });
                        } else {
                            let column = &self.columns[index - 1];
                            if !column.fixed {
                                let order: Vec<String> = self.columns[1..]
                                    .iter()
                                    .map(|column| column.key.clone())
                                    .collect();
                                state.drag = Some(ColumnDrag {
                                    key: column.key.clone(),
                                    order,
                                    target: index - 1,
                                    moved: false,
                                    start_x: position.x,
                                });
                            }
                            state.press = Some(PressState {
                                kind: PressKind::Header {
                                    index: index - 1,
                                    key: column.key.clone(),
                                },
                            });
                        }
                        shell.capture_event();
                        return;
                    }
                }
                if let Some(row_ix) = row_at(position, bounds, state.scroll_y, rows) {
                    let Some(cells) = self.data.cells.get(row_ix) else {
                        return;
                    };
                    if position.x < bounds.x + SELECT_WIDTH {
                        let checked = self.sync_selected.contains(&cells.id);
                        state.press = Some(PressState {
                            kind: PressKind::Checkbox(cells.id, checked),
                        });
                    } else if let Some((label, url)) = &cells.homepage
                        && cell_key_at(position, bounds, &self.columns, state.scroll_x).as_deref()
                            == Some("homepage")
                    {
                        let _ = label;
                        state.press = Some(PressState {
                            kind: PressKind::Homepage {
                                row_ix,
                                url: url.to_string(),
                            },
                        });
                    } else {
                        state.press = Some(PressState {
                            kind: PressKind::Row(cells.id),
                        });
                    }
                    shell.capture_event();
                }
            }
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right)) => {
                let Some(position) = cursor.position() else {
                    return;
                };
                if !bounds.contains(position) {
                    return;
                }
                if position.y <= bounds.y + HEADER_HEIGHT {
                    if let Some(index) =
                        header_index(position, bounds, &self.columns, state.scroll_x)
                        && index > 0
                    {
                        let key = self.columns[index - 1].key.clone();
                        shell.publish((self.on_event)(TableEvent::HeaderMenu { key, position }));
                        shell.capture_event();
                    }
                } else if let Some(row_ix) = row_at(position, bounds, state.scroll_y, rows) {
                    let column = cell_key_at(position, bounds, &self.columns, state.scroll_x);
                    shell.publish((self.on_event)(TableEvent::RowMenu {
                        row_ix,
                        column,
                        position,
                    }));
                    shell.capture_event();
                }
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                let Some(position) = cursor.position() else {
                    return;
                };
                if let Some(scroll) = state.scroll_drag.take() {
                    let _ = scroll;
                    shell.capture_event();
                    return;
                }
                if let Some(resize) = state.resize.take() {
                    if (resize.width - resize.start_width).abs() > 0.01 {
                        shell.publish((self.on_event)(TableEvent::ColumnWidth {
                            key: self.columns[resize.index].key.clone(),
                            width: resize.width,
                        }));
                    }
                    state.edge_hover =
                        nearest_edge(position, bounds, &self.columns, state.scroll_x);
                    shell.request_redraw();
                    shell.capture_event();
                    return;
                }
                if let Some(drag) = state.drag.take()
                    && drag.moved
                {
                    state.press = None;
                    let mut order = drag.order;
                    let key = drag.key;
                    if let Some(index) = order.iter().position(|item| item == &key) {
                        order.remove(index);
                    }
                    let insert = drag.target.min(order.len());
                    order.insert(insert, key);
                    shell.publish((self.on_event)(TableEvent::ColumnOrder(order)));
                    shell.request_redraw();
                    shell.capture_event();
                    return;
                }
                if let Some(press) = state.press.take() {
                    let inside = bounds.contains(position);
                    let still = match &press.kind {
                        PressKind::Row(_) => {
                            inside
                                && row_at(position, bounds, state.scroll_y, rows).is_some_and(
                                    |index| {
                                        self.data.cells.get(index).is_some_and(|cells| {
                                        matches!(&press.kind, PressKind::Row(id) if *id == cells.id)
                                    })
                                    },
                                )
                        }
                        PressKind::Checkbox(_, _) => inside && position.x < bounds.x + SELECT_WIDTH,
                        PressKind::SelectAll => {
                            inside
                                && position.y <= bounds.y + HEADER_HEIGHT
                                && position.x < bounds.x + SELECT_WIDTH
                        }
                        PressKind::Header { .. } => {
                            inside && position.y <= bounds.y + HEADER_HEIGHT
                        }
                        PressKind::Homepage { row_ix, .. } => {
                            inside
                                && row_at(position, bounds, state.scroll_y, rows) == Some(*row_ix)
                        }
                    };
                    if still {
                        match press.kind {
                            PressKind::Row(id) => {
                                shell.publish((self.on_event)(TableEvent::SelectRow(id)));
                            }
                            PressKind::Checkbox(id, checked) => {
                                shell
                                    .publish((self.on_event)(TableEvent::ToggleSync(id, !checked)));
                            }
                            PressKind::SelectAll => {
                                shell.publish((self.on_event)(TableEvent::SelectAll(
                                    !self.all_selected,
                                )));
                            }
                            PressKind::Header { index, key } => {
                                if self
                                    .columns
                                    .get(index)
                                    .is_some_and(|column| column.sort.is_some())
                                {
                                    shell.publish((self.on_event)(TableEvent::Sort(key)));
                                }
                            }
                            PressKind::Homepage { url, .. } => {
                                shell.publish((self.on_event)(TableEvent::Homepage(url)));
                            }
                        }
                    }
                    shell.capture_event();
                }
            }
            Event::Mouse(mouse::Event::WheelScrolled { delta }) => {
                let Some(position) = cursor.position() else {
                    return;
                };
                let shift = self.shift;
                let (x, y) = match delta {
                    mouse::ScrollDelta::Lines { x, y } => (*x, *y),
                    mouse::ScrollDelta::Pixels { x, y } => (*x, *y),
                };
                let pixels = matches!(delta, mouse::ScrollDelta::Pixels { .. });
                let axis = if (shift && x == 0. && y != 0.) || (x.abs() > y.abs() && x != 0.) {
                    Axis::Horizontal
                } else {
                    Axis::Vertical
                };
                let amount = match axis {
                    Axis::Horizontal => x,
                    Axis::Vertical => y,
                };
                if amount == 0. || !amount.is_finite() {
                    return;
                }
                let in_header = position.y <= bounds.y + HEADER_HEIGHT;
                let in_body = row_at(position, bounds, state.scroll_y, rows).is_some()
                    || (position.y >= bounds.y + HEADER_HEIGHT
                        && position.y <= (bounds.y + bounds.height));
                if axis == Axis::Vertical && !in_body {
                    return;
                }
                if axis == Axis::Horizontal && !in_body && !in_header {
                    return;
                }
                let max = match axis {
                    Axis::Vertical => max_scroll_y(rows, bounds),
                    Axis::Horizontal => max_scroll_x(&self.columns, bounds),
                };
                if pixels {
                    let value = match axis {
                        Axis::Vertical => state.scroll_y - amount,
                        Axis::Horizontal => state.scroll_x - amount,
                    };
                    match axis {
                        Axis::Vertical => {
                            state.scroll_y = clamp_scroll(value, max);
                            state.glide_y = None;
                        }
                        Axis::Horizontal => {
                            state.scroll_x = clamp_scroll(value, max);
                            state.glide_x = None;
                        }
                    }
                } else {
                    let steps = -amount * PIXELS_PER_LINE;
                    match axis {
                        Axis::Vertical => {
                            scroll_by(
                                &mut state.glide_y,
                                state.scroll_y,
                                steps,
                                max,
                                Instant::now(),
                            );
                        }
                        Axis::Horizontal => {
                            scroll_by(
                                &mut state.glide_x,
                                state.scroll_x,
                                steps,
                                max,
                                Instant::now(),
                            );
                        }
                    }
                }
                shell.request_redraw();
                shell.capture_event();
            }
            _ => {}
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        let bounds = layout.bounds();
        let Some(position) = cursor.position() else {
            return mouse::Interaction::None;
        };
        if !bounds.contains(position) {
            return mouse::Interaction::None;
        }
        let state = tree.state.downcast_ref::<TableState>();
        let rows = self.data.len();
        if state.scroll_drag.is_some() {
            return mouse::Interaction::Grabbing;
        }
        if nearest_edge(position, bounds, &self.columns, state.scroll_x).is_some() {
            return mouse::Interaction::ResizingHorizontally;
        }
        if v_scrollbar(bounds, rows, state.scroll_y).is_some_and(|(track, thumb)| {
            position.x >= track.x
                && position.y >= track.y
                && position.y <= track.y + track.height
                && (position.x < thumb.x + THUMB_HOVER || position.y < thumb.y)
        }) || h_scrollbar(bounds, &self.columns, state.scroll_x).is_some_and(|(track, thumb)| {
            position.y >= track.y
                && position.x >= track.x
                && (position.y < thumb.y + THUMB_HOVER || position.x < thumb.x)
        }) {
            return mouse::Interaction::Grab;
        }
        if position.y <= bounds.y + HEADER_HEIGHT
            && header_index(position, bounds, &self.columns, state.scroll_x).is_some()
        {
            return mouse::Interaction::Pointer;
        }
        if row_at(position, bounds, state.scroll_y, rows).is_some() {
            return mouse::Interaction::Pointer;
        }
        mouse::Interaction::None
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        _theme: &iced::Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        if bounds.width < 2. || bounds.height < 2. {
            return;
        }
        let clip = crate::ui::clip_rect(bounds, *viewport);
        if clip.width <= 0. || clip.height <= 0. {
            return;
        }
        let state = tree.state.downcast_ref::<TableState>();
        let palette = self.palette;
        let rows = self.data.len();
        let columns = self.display_columns(state);
        let scroll_y = clamp_scroll(state.scroll_y, max_scroll_y(rows, bounds));
        let scroll_x = clamp_scroll(state.scroll_x, max_scroll_x(&columns, bounds));
        let cursor_position = cursor.position().filter(|point| bounds.contains(*point));
        let hover = cursor_position;
        let fixed = fixed_width(&self.columns);
        let rects = column_rects(bounds, &columns, scroll_x);

        renderer.with_layer(clip, |renderer| {
            // 表头与正文底：卡片面由外层提供，表格自身透明。
            let header_line_y = bounds.y + HEADER_HEIGHT - 1.;
            if rows == 0 {
                draw_empty(renderer, bounds, palette);
            }
            self.draw_header(
                renderer, state, bounds, &columns, &rects, scroll_x, fixed, hover, clip,
            );
            self.draw_rows(
                renderer, state, bounds, &columns, &rects, scroll_x, scroll_y, fixed, hover, clip,
            );
            // 表头带底部分隔线，行本身没有分隔线。
            fill_quad(
                renderer,
                Rectangle {
                    x: bounds.x,
                    y: header_line_y,
                    width: bounds.width,
                    height: 1.,
                },
                palette.stroke,
                0.,
            );
            // 列缘悬浮/拖拽指示线。
            if let Some(index) = state
                .resize
                .as_ref()
                .map(|resize| resize.index)
                .or(state.edge_hover)
            {
                let (x, width) = rects.get(index).copied().unwrap_or((bounds.x, 0.));
                let line_x = x + width - 1.;
                let color = if state.resize.is_some() {
                    palette.accent
                } else {
                    Color {
                        a: 0.8,
                        ..palette.accent
                    }
                };
                fill_quad(
                    renderer,
                    Rectangle {
                        x: line_x,
                        y: bounds.y + 6.,
                        width: 2.,
                        height: HEADER_HEIGHT - 12.,
                    },
                    color,
                    1.,
                );
            }
            // 列拖动落点指示。
            if let Some(drag) = &state.drag
                && drag.moved
                && let Some((x, _)) =
                    drag_boundary(bounds, &columns, scroll_x, drag.target, &drag.key)
            {
                {
                    fill_quad(
                        renderer,
                        Rectangle {
                            x: x - 1.,
                            y: bounds.y,
                            width: 2.,
                            height: HEADER_HEIGHT,
                        },
                        palette.accent,
                        0.,
                    );
                }
            }
            // 滚动条。
            if let Some((track, thumb)) = v_scrollbar(bounds, rows, scroll_y) {
                if state.hover_vbar {
                    fill_quad(
                        renderer,
                        Rectangle {
                            x: (track.x + track.width) - THUMB_HOVER - 2.,
                            y: thumb.y,
                            width: THUMB_HOVER,
                            height: thumb.height,
                        },
                        palette.scroll_thumb_hover,
                        THUMB_HOVER / 2.,
                    );
                } else {
                    fill_quad(renderer, thumb, palette.scroll_thumb, THUMB / 2.);
                }
            }
            if let Some((_track, thumb)) = h_scrollbar(bounds, &self.columns, scroll_x) {
                if state.hover_hbar {
                    fill_quad(
                        renderer,
                        Rectangle {
                            x: thumb.x,
                            y: (thumb.y + thumb.height) - THUMB_HOVER - 2.,
                            width: thumb.width,
                            height: THUMB_HOVER,
                        },
                        palette.scroll_thumb_hover,
                        THUMB_HOVER / 2.,
                    );
                } else {
                    fill_quad(renderer, thumb, palette.scroll_thumb, THUMB / 2.);
                }
            }
        });
    }
}

impl<'a> From<RepoTable<'a>> for Element<'a, Message> {
    fn from(widget: RepoTable<'a>) -> Self {
        Element::new(widget)
    }
}

impl<'a> RepoTable<'a> {
    #[allow(clippy::too_many_arguments)]
    fn draw_header(
        &self,
        renderer: &mut iced::Renderer,
        state: &TableState,
        bounds: Rectangle,
        columns: &[ColumnSpec],
        rects: &[(f32, f32)],
        scroll_x: f32,
        fixed: f32,
        hover: Option<Point>,
        clip: Rectangle,
    ) {
        let palette = self.palette;
        let header = Rectangle {
            x: bounds.x,
            y: bounds.y,
            width: bounds.width,
            height: HEADER_HEIGHT,
        };
        // 选择列表头。
        let select_rect = Rectangle {
            x: bounds.x,
            y: bounds.y,
            width: SELECT_WIDTH,
            height: HEADER_HEIGHT,
        };
        if hover.is_some_and(|point| select_rect.contains(point)) {
            fill_quad(
                renderer,
                Rectangle {
                    x: select_rect.x + 4.,
                    y: select_rect.y + 4.,
                    width: select_rect.width - 8.,
                    height: select_rect.height - 8.,
                },
                palette.hover,
                4.,
            );
        }
        draw_checkbox(
            renderer,
            Point::new(select_rect.center_x(), select_rect.center_y()),
            self.all_selected,
            !self.all_selected && self.selected_visible > 0,
            palette,
            Color::TRANSPARENT,
            clip,
        );

        for (index, column) in columns.iter().enumerate() {
            let (x, width) = rects[index];
            let rect = Rectangle {
                x,
                y: bounds.y,
                width,
                height: HEADER_HEIGHT,
            };
            if (rect.x + rect.width) < bounds.x + fixed && index > 0 {
                continue;
            }
            if rect.x > (bounds.x + bounds.width) {
                continue;
            }
            let header_clip = if index > 0 {
                crate::ui::clip_rect(
                    clip,
                    Rectangle {
                        x: bounds.x + fixed,
                        y: bounds.y,
                        width: (bounds.width - fixed).max(0.),
                        height: HEADER_HEIGHT,
                    },
                )
            } else {
                crate::ui::clip_rect(clip, rect)
            };
            if header_clip.width <= 0. {
                continue;
            }
            if hover.is_some_and(|_| {
                state
                    .hover_header
                    .is_some_and(|header_index| header_index == index + 1)
            }) {
                fill_quad(
                    renderer,
                    crate::ui::clip_rect(
                        Rectangle {
                            x: rect.x,
                            y: rect.y,
                            width: rect.width,
                            height: rect.height,
                        },
                        header_clip,
                    ),
                    if state.press.is_some() {
                        palette.press
                    } else {
                        palette.hover
                    },
                    4.,
                );
            }
            let inner_left = rect.x + CELL_PADDING;
            let inner_right = (rect.x + rect.width) - CELL_PADDING;
            let summary = match column.key.as_str() {
                "name" => Some(&self.data.name_summary),
                "status" => Some(&self.data.behind_summary),
                "updated" => Some(&self.data.updated_summary),
                _ => None,
            };
            // 与 GPUI 的两行表头一致：底部留 6px，标签 12px×1.4，
            // 汇总 15px×1.25，中间间距 2px。
            let label_height = theme::font(12.) * 1.4;
            let summary_height = theme::font(15.) * 1.25;
            let label_y = (rect.y + rect.height) - 6. - label_height;
            let summary_y = label_y - 2. - summary_height;
            if let Some(summary) = summary {
                let max_width = (inner_right - inner_left).max(0.);
                let text = fit_text(
                    state,
                    summary,
                    theme::display(),
                    theme::font(15.),
                    max_width,
                );
                draw_text(
                    renderer,
                    &text,
                    Rectangle {
                        x: inner_left,
                        y: summary_y,
                        width: max_width,
                        height: summary_height,
                    },
                    theme::display(),
                    theme::font(15.),
                    theme::ease_out(1.),
                    palette.ink,
                    if column.right {
                        alignment::Horizontal::Right
                    } else {
                        alignment::Horizontal::Left
                    },
                    alignment::Vertical::Center,
                    header_clip,
                );
            }
            let active = column.sort.is_some_and(|sort| sort == self.sort.key);
            let color = if active { palette.ink } else { palette.muted };
            let label_width = measure_text(column.label, theme::sans(), theme::font(12.));
            let chevron = active;
            let group_width = label_width + if chevron { 2. + 12. } else { 0. };
            let label_x = if column.right {
                inner_right - group_width
            } else {
                inner_left
            };
            let label_rect = Rectangle {
                x: label_x,
                y: label_y,
                width: group_width.max(0.),
                height: label_height,
            };
            draw_text(
                renderer,
                column.label,
                label_rect,
                theme::sans(),
                theme::font(12.),
                theme::ease_out(1.),
                color,
                alignment::Horizontal::Left,
                alignment::Vertical::Center,
                header_clip,
            );
            if chevron {
                icons::draw(
                    renderer,
                    if self.sort.descending {
                        Icon::ChevronDown
                    } else {
                        Icon::ChevronUp
                    },
                    Rectangle {
                        x: label_x + label_width + 2.,
                        y: label_rect.center_y() - 6.,
                        width: 12.,
                        height: 12.,
                    },
                    palette.ink,
                    header_clip,
                );
            }
        }
        let _ = header;
        let _ = scroll_x;
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_rows(
        &self,
        renderer: &mut iced::Renderer,
        state: &TableState,
        bounds: Rectangle,
        columns: &[ColumnSpec],
        rects: &[(f32, f32)],
        scroll_x: f32,
        scroll_y: f32,
        fixed: f32,
        hover: Option<Point>,
        clip: Rectangle,
    ) {
        let palette = self.palette;
        let body = Rectangle {
            x: bounds.x,
            y: bounds.y + HEADER_HEIGHT,
            width: bounds.width,
            height: body_height(bounds),
        };
        let rows = self.data.len();
        let first = (scroll_y / ROW_HEIGHT).floor().max(0.) as usize;
        let visible = (body.height / ROW_HEIGHT).ceil() as usize + 2;
        let last = (first + visible).min(rows);
        for row_ix in first..last {
            let Some(cells) = self.data.cells.get(row_ix) else {
                continue;
            };
            let y = body.y + row_ix as f32 * ROW_HEIGHT - scroll_y;
            let row = Rectangle {
                x: bounds.x,
                y,
                width: bounds.width,
                height: ROW_HEIGHT,
            };
            if (row.y + row.height) < body.y || row.y > (body.y + body.height) {
                continue;
            }
            let selected = self.detail_id == Some(cells.id);
            let checked = self.sync_selected.contains(&cells.id);
            let hovered = state.hover_row == Some(row_ix);
            let fill = if selected {
                Color {
                    a: 0.15,
                    ..palette.accent
                }
            } else if checked || hovered {
                palette.hover
            } else {
                Color::TRANSPARENT
            };
            if fill.a > 0. {
                fill_quad(renderer, row, fill, 4.);
            }
            if selected {
                fill_quad(
                    renderer,
                    Rectangle {
                        x: row.x,
                        y: row.y + 8.,
                        width: 3.,
                        height: row.height - 16.,
                    },
                    palette.accent,
                    2.,
                );
            }
            // 选择列。
            draw_checkbox(
                renderer,
                Point::new(bounds.x + SELECT_WIDTH / 2., row.center_y()),
                checked,
                false,
                palette,
                Color::TRANSPARENT,
                clip,
            );
            for (index, column) in columns.iter().enumerate() {
                let (x, width) = rects[index];
                let cell = Rectangle {
                    x,
                    y: row.y,
                    width,
                    height: row.height,
                };
                if index > 0 && (cell.x + cell.width) < bounds.x + fixed {
                    continue;
                }
                if cell.x > (bounds.x + bounds.width) {
                    continue;
                }
                if index == 0 {
                    draw_name_cell(
                        renderer,
                        state,
                        cells,
                        cell,
                        palette,
                        crate::ui::clip_rect(clip, cell),
                    );
                } else {
                    let cell_clip = crate::ui::clip_rect(
                        clip,
                        Rectangle {
                            x: bounds.x + fixed,
                            y: cell.y,
                            width: (bounds.width - fixed).max(0.),
                            height: cell.height,
                        },
                    );
                    if cell_clip.width <= 0. {
                        continue;
                    }
                    let cell_hover = hover.is_some_and(|point| {
                        cell.contains(point) && state.hover_row == Some(row_ix)
                    });
                    match column.key.as_str() {
                        "status" => {
                            draw_status_cell(renderer, state, cells, cell, palette, cell_clip)
                        }
                        "updated" => {
                            let inner = cell.width - CELL_PADDING * 2.;
                            let text = fit_text(
                                state,
                                &cells.updated,
                                theme::sans(),
                                theme::font(12.),
                                inner,
                            );
                            draw_text(
                                renderer,
                                &text,
                                Rectangle {
                                    x: cell.x + CELL_PADDING,
                                    y: cell.y,
                                    width: inner.max(0.),
                                    height: cell.height,
                                },
                                theme::sans(),
                                theme::font(12.),
                                theme::ease_out(1.),
                                palette.muted,
                                alignment::Horizontal::Right,
                                alignment::Vertical::Center,
                                cell_clip,
                            );
                        }
                        "description" => {
                            let inner = cell.width - CELL_PADDING * 2.;
                            let (text, color) = match &cells.description {
                                Some(text) => (
                                    fit_text(state, text, theme::sans(), theme::font(12.), inner),
                                    palette.muted,
                                ),
                                None => (Arc::<str>::from("—"), palette.faint),
                            };
                            draw_text(
                                renderer,
                                &text,
                                Rectangle {
                                    x: cell.x + CELL_PADDING,
                                    y: cell.y,
                                    width: inner.max(0.),
                                    height: cell.height,
                                },
                                theme::sans(),
                                theme::font(12.),
                                theme::ease_out(1.),
                                color,
                                alignment::Horizontal::Left,
                                alignment::Vertical::Center,
                                cell_clip,
                            );
                        }
                        "homepage" => {
                            let inner = cell.width - CELL_PADDING * 2.;
                            if let Some((label, _)) = &cells.homepage {
                                let text =
                                    fit_text(state, label, theme::sans(), theme::font(12.), inner);
                                draw_text(
                                    renderer,
                                    &text,
                                    Rectangle {
                                        x: cell.x + CELL_PADDING,
                                        y: cell.y,
                                        width: inner.max(0.),
                                        height: cell.height,
                                    },
                                    theme::sans(),
                                    theme::font(12.),
                                    theme::ease_out(1.),
                                    if cell_hover {
                                        palette.ink
                                    } else {
                                        palette.accent
                                    },
                                    alignment::Horizontal::Left,
                                    alignment::Vertical::Center,
                                    cell_clip,
                                );
                            } else {
                                draw_text(
                                    renderer,
                                    "—",
                                    Rectangle {
                                        x: cell.x + CELL_PADDING,
                                        y: cell.y,
                                        width: inner.max(0.),
                                        height: cell.height,
                                    },
                                    theme::sans(),
                                    theme::font(12.),
                                    theme::ease_out(1.),
                                    palette.faint,
                                    alignment::Horizontal::Left,
                                    alignment::Vertical::Center,
                                    cell_clip,
                                );
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
        let _ = scroll_x;
    }
}

fn draw_name_cell(
    renderer: &mut iced::Renderer,
    state: &TableState,
    cells: &RowCells,
    cell: Rectangle,
    palette: Palette,
    clip: Rectangle,
) {
    let icon_x = cell.x + CELL_PADDING;
    icons::draw(
        renderer,
        if cells.fork {
            Icon::GitFork
        } else {
            Icon::Book
        },
        Rectangle {
            x: icon_x,
            y: cell.center_y() - 8.,
            width: 16.,
            height: 16.,
        },
        if cells.fork {
            palette.accent
        } else {
            palette.faint
        },
        clip,
    );
    let text_x = icon_x + 16. + 8.;
    // GPUI 的名称列是「名称 + 6px + owner」，owner 不贴右缘；名称放不下时
    // 先压缩名称（省略号），owner 保持自然宽度。
    let available = ((cell.x + cell.width) - CELL_PADDING - text_x).max(0.);
    let owner_natural = measure_text(&cells.owner, theme::sans(), theme::font(12.)).min(180.);
    let name_max = (available - owner_natural - 6.).max(0.);
    let name_w = measure_text(&cells.name, theme::sans(), theme::font(13.)).min(name_max);
    let owner_w = owner_natural.min((available - name_w - 6.).max(0.));
    let name = fit_text(state, &cells.name, theme::sans(), theme::font(13.), name_w);
    draw_text(
        renderer,
        &name,
        Rectangle {
            x: text_x,
            y: cell.y,
            width: name_w,
            height: cell.height,
        },
        theme::sans(),
        theme::font(13.),
        theme::ease_out(1.),
        palette.ink,
        alignment::Horizontal::Left,
        alignment::Vertical::Center,
        clip,
    );
    draw_text(
        renderer,
        &cells.owner,
        Rectangle {
            x: text_x + name_w + 6.,
            y: cell.y,
            width: owner_w,
            height: cell.height,
        },
        theme::sans(),
        theme::font(12.),
        theme::ease_out(1.),
        palette.muted,
        alignment::Horizontal::Left,
        alignment::Vertical::Center,
        clip,
    );
}

fn draw_status_cell(
    renderer: &mut iced::Renderer,
    state: &TableState,
    cells: &RowCells,
    cell: Rectangle,
    palette: Palette,
    clip: Rectangle,
) {
    let color = palette.status(cells.status_kind);
    let inner = (cell.width - CELL_PADDING * 2.).max(0.);
    let available = (inner - 14.).max(0.);
    let text = fit_text(
        state,
        &cells.status_text,
        theme::sans(),
        theme::font(12.),
        available,
    );
    let text_w = measure_text(&text, theme::sans(), theme::font(12.)).min(available);
    let right = (cell.x + cell.width) - CELL_PADDING;
    let dot_x = right - text_w - 7. - 7.;
    fill_quad(
        renderer,
        Rectangle {
            x: dot_x,
            y: cell.center_y() - 3.5,
            width: 7.,
            height: 7.,
        },
        color,
        3.5,
    );
    draw_text(
        renderer,
        &text,
        Rectangle {
            x: right - text_w,
            y: cell.y,
            width: text_w,
            height: cell.height,
        },
        theme::sans(),
        theme::font(12.),
        theme::ease_out(1.),
        palette.ink,
        alignment::Horizontal::Left,
        alignment::Vertical::Center,
        clip,
    );
}

fn its_center(rect: Rectangle) -> Point {
    Point::new(rect.center_x(), rect.center_y())
}

fn draw_checkbox(
    renderer: &mut iced::Renderer,
    center: Point,
    checked: bool,
    indeterminate: bool,
    palette: Palette,
    _background: Color,
    clip: Rectangle,
) {
    let active = checked || indeterminate;
    let rect = Rectangle {
        x: center.x - 8.,
        y: center.y - 8.,
        width: 16.,
        height: 16.,
    };
    fill_quad(renderer, rect, palette.background, 4.);
    fill_border(
        renderer,
        rect,
        if active {
            palette.accent
        } else {
            palette.stroke_strong
        },
        1.,
        4.,
    );
    if active {
        fill_quad(renderer, rect, palette.accent, 4.);
    }
    if checked {
        icons::draw(
            renderer,
            Icon::Check,
            Rectangle {
                x: center.x - 5.5,
                y: center.y - 5.5,
                width: 11.,
                height: 11.,
            },
            palette.on_accent,
            clip,
        );
    } else if indeterminate {
        fill_quad(
            renderer,
            Rectangle {
                x: center.x - 4.,
                y: center.y - 0.75,
                width: 8.,
                height: 1.5,
            },
            palette.on_accent,
            0.,
        );
    }
}

fn draw_empty(renderer: &mut iced::Renderer, bounds: Rectangle, palette: Palette) {
    let body = Rectangle {
        x: bounds.x,
        y: bounds.y + HEADER_HEIGHT,
        width: bounds.width,
        height: body_height(bounds),
    };
    let center = its_center(body);
    icons::draw(
        renderer,
        Icon::Inbox,
        Rectangle {
            x: center.x - 20.,
            y: center.y - 54.,
            width: 40.,
            height: 40.,
        },
        palette.faint,
        body,
    );
    draw_text(
        renderer,
        "暂无仓库",
        Rectangle {
            x: center.x - 100.,
            y: center.y - 6.,
            width: 200.,
            height: 19.,
        },
        theme::sans(),
        theme::font(13.5),
        theme::ease_out(1.),
        palette.ink,
        alignment::Horizontal::Center,
        alignment::Vertical::Center,
        body,
    );
    draw_text(
        renderer,
        "选择一个 Token 后加载仓库，或调整搜索与筛选条件。",
        Rectangle {
            x: center.x - 180.,
            y: center.y + 16.,
            width: 360.,
            height: 18.,
        },
        theme::sans(),
        theme::font(12.5),
        theme::ease_out(1.),
        palette.muted,
        alignment::Horizontal::Center,
        alignment::Vertical::Center,
        body,
    );
}

#[allow(clippy::too_many_arguments)]
fn draw_text(
    renderer: &mut iced::Renderer,
    content: &str,
    bounds: Rectangle,
    font: Font,
    size: f32,
    _ease: f32,
    color: Color,
    align_x: alignment::Horizontal,
    align_y: alignment::Vertical,
    clip: Rectangle,
) {
    let position = Point::new(
        match align_x {
            alignment::Horizontal::Left => bounds.x,
            alignment::Horizontal::Center => bounds.center_x(),
            alignment::Horizontal::Right => bounds.x + bounds.width,
        },
        match align_y {
            alignment::Vertical::Top => bounds.y,
            alignment::Vertical::Center => bounds.center_y(),
            alignment::Vertical::Bottom => bounds.y + bounds.height,
        },
    );
    renderer.fill_text(
        iced::advanced::text::Text {
            content: content.to_owned(),
            bounds: Size::new(bounds.width.max(0.), bounds.height.max(0.)),
            size: Pixels(size),
            line_height: iced::advanced::text::LineHeight::Relative(1.4),
            font,
            align_x: text::Alignment::from(align_x),
            align_y,
            shaping: Shaping::Advanced,
            wrapping: Wrapping::None,
        },
        position,
        color,
        clip,
    );
}

fn fill_quad(renderer: &mut iced::Renderer, bounds: Rectangle, color: Color, radius: f32) {
    if bounds.width <= 0. || bounds.height <= 0. || color.a <= 0. {
        return;
    }
    renderer.fill_quad(
        renderer::Quad {
            bounds,
            border: Border {
                radius: radius.into(),
                ..Default::default()
            },
            shadow: Shadow::default(),
            snap: true,
        },
        color,
    );
}

fn fill_border(
    renderer: &mut iced::Renderer,
    bounds: Rectangle,
    color: Color,
    width: f32,
    radius: f32,
) {
    renderer.fill_quad(
        renderer::Quad {
            bounds,
            border: Border {
                color,
                width,
                radius: radius.into(),
            },
            shadow: Shadow::default(),
            snap: true,
        },
        Color::TRANSPARENT,
    );
}

fn fit_text(
    state: &TableState,
    text: &Arc<str>,
    font: Font,
    size: f32,
    max_width: f32,
) -> Arc<str> {
    if max_width <= 0. {
        return Arc::from("");
    }
    let key = TextKey {
        ptr: text.as_ptr() as usize,
        len: text.len(),
        width: max_width.round().clamp(0., u16::MAX as f32) as u16,
        size: size.round().clamp(0., u16::MAX as f32) as u16,
        font: matches!(
            font.family,
            iced::font::Family::Name("Segoe UI Variable Display")
        ) as u8,
        weight: match font.weight {
            iced::font::Weight::Light => 1,
            iced::font::Weight::Medium => 2,
            iced::font::Weight::Semibold => 3,
            _ => 0,
        },
    };
    let mut cache = state.cache.borrow_mut();
    if cache.epoch != state.epoch {
        cache.epoch = state.epoch;
        cache.entries.clear();
    }
    if let Some(value) = cache.entries.get(&key) {
        return value.clone();
    }
    let value: Arc<str> = if measure_text(text, font, size) <= max_width {
        text.clone()
    } else {
        Arc::from(ellipsize(text, font, size, max_width))
    };
    cache.entries.insert(key, value.clone());
    value
}

fn scroll_by(glide: &mut Option<Glide>, current: f32, delta: f32, max: f32, now: Instant) {
    let (base, from, velocity) = match glide {
        Some(glide) if (glide.written - current).abs() < 0.01 => {
            (glide.to, glide.value(now), glide.velocity(now))
        }
        _ => (current, current, 0.),
    };
    let target = clamp_scroll(base + delta, max);
    if (target - base).abs() < 0.01 {
        return;
    }
    *glide = Some(Glide {
        from,
        to: target,
        start: now,
        duration: None,
        slope: 0.,
        velocity,
        written: current,
    });
}

fn advance_glide(glide: &mut Option<Glide>, offset: &mut f32, max: f32, now: Instant) -> bool {
    let Some(active) = glide.as_mut() else {
        return false;
    };
    if (active.written - *offset).abs() > 0.01 {
        *glide = None;
        return false;
    }
    let target = clamp_scroll(active.to, max);
    if active.duration.is_none() || (target - active.to).abs() > 0.01 {
        if active.duration.is_some() {
            active.velocity = active.velocity(now);
            active.from = active.value(now);
            active.start = now;
        }
        active.to = target;
        let distance = active.to - active.from;
        if distance.abs() < 0.01 {
            active.written = target;
            *offset = target;
            *glide = None;
            return false;
        }
        let duration = segment(distance);
        active.duration = Some(duration);
        active.slope = (active.velocity * duration / distance).clamp(-1000., 1000.);
    }
    if active.progress(now) >= 1. {
        let value = active.to;
        active.written = value;
        *offset = value;
        *glide = None;
        false
    } else {
        let value = clamp_scroll(active.value(now), max);
        active.written = value;
        *offset = value;
        true
    }
}

fn drag_target(
    position: Point,
    bounds: Rectangle,
    columns: &[ColumnSpec],
    scroll_x: f32,
    order: &[String],
) -> usize {
    let rects = column_rects(bounds, columns, scroll_x);
    let mut target = order.len();
    for (index, key) in order.iter().enumerate() {
        let Some(column_index) = columns.iter().position(|column| &column.key == key) else {
            continue;
        };
        let (x, width) = rects[column_index];
        if position.x < x + width / 2. {
            target = index;
            break;
        }
    }
    target
}

fn drag_boundary(
    bounds: Rectangle,
    columns: &[ColumnSpec],
    scroll_x: f32,
    target: usize,
    dragged: &str,
) -> Option<(f32, f32)> {
    let rects = column_rects(bounds, columns, scroll_x);
    let mut preview: Vec<ColumnSpec> = columns[1..].to_vec();
    if let Some(index) = preview.iter().position(|column| column.key == dragged) {
        let column = preview.remove(index);
        let insert = target.min(preview.len());
        preview.insert(insert, column);
    }
    let index = if target >= preview.len() {
        preview.len().saturating_sub(1)
    } else {
        target
    };
    let column = preview.get(index)?;
    let original_index = columns.iter().position(|item| item.key == column.key)?;
    let (x, width) = rects[original_index];
    let x = if target >= preview.len() {
        x + width
    } else {
        x
    };
    Some((x, bounds.x))
}

#[cfg(test)]
mod tests {
    use super::{glide_ease, segment};
    use iced::Point;

    #[test]
    fn durations_follow_chromium_inverse_delta() {
        assert!((segment(100.) - 0.2).abs() < 1e-6);
        assert!((segment(-120.) - 0.2).abs() < 1e-6);
        assert!((segment(300.) - 0.15).abs() < 1e-6);
        assert!((segment(900.) - 0.1).abs() < 1e-6);
    }

    #[test]
    fn ease_in_out_matches_css_and_carries_slope() {
        let (half, slope) = glide_ease(0., 0.5);
        assert!((half - 0.5).abs() < 1e-4);
        assert!(slope > 1.5);
        assert!(glide_ease(0., 0.).1.abs() < 1e-4);
        assert!((glide_ease(2., 0.).1 - 2.).abs() < 1e-3);
        assert!((glide_ease(0., 1.).0 - 1.).abs() < 1e-5);
    }

    #[test]
    fn point_helpers_compile() {
        let _ = Point::new(1., 2.);
    }
}
