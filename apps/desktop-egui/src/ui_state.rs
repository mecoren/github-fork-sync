use std::{
    collections::HashMap,
    time::{Duration, Instant},
};

use egui::{Id, Pos2, Rect};
use gfs_settings::{Page, SavedWindow};

use crate::ui::{scroll::ScrollState, widgets::SegmentStore};

pub const SEARCH_ID: &str = "gfs-search";
pub const TOKEN_NAME_ID: &str = "gfs-token-name";
pub const TOKEN_VALUE_ID: &str = "gfs-token-value";

pub fn search_id() -> Id {
    Id::new(SEARCH_ID)
}

pub fn token_name_id() -> Id {
    Id::new(TOKEN_NAME_ID)
}

pub fn token_value_id() -> Id {
    Id::new(TOKEN_VALUE_ID)
}

pub struct Animated {
    pub from: f32,
    pub to: f32,
    pub value: f32,
    started: Instant,
    duration: Duration,
    initialized: bool,
}

impl Animated {
    pub fn new(value: f32) -> Self {
        Self {
            from: value,
            to: value,
            value,
            started: Instant::now(),
            duration: Duration::ZERO,
            initialized: false,
        }
    }

    pub fn set_target(&mut self, to: f32, duration: Duration) {
        if !self.initialized {
            self.initialized = true;
            self.from = to;
            self.to = to;
            self.value = to;
            self.started = Instant::now();
            self.duration = duration;
            return;
        }
        if (self.to - to).abs() < 0.01 {
            return;
        }
        self.from = self.value;
        self.to = to;
        self.started = Instant::now();
        self.duration = duration;
    }

    pub fn advance(&mut self) -> f32 {
        if self.duration.is_zero() {
            self.value = self.to;
            return self.value;
        }
        let t = (self.started.elapsed().as_secs_f32() / self.duration.as_secs_f32()).min(1.);
        self.value = self.from + (self.to - self.from) * crate::theme::ease_out_cubic(t);
        self.value
    }

    pub fn active(&self) -> bool {
        !self.duration.is_zero() && self.started.elapsed() < self.duration
    }
}

pub struct PageEnter {
    pub page: Page,
    pub started: Instant,
}

pub struct ResizeDrag {
    pub column: usize,
    pub start_x: f32,
    pub start_width: f32,
}

pub struct ColumnDrag {
    pub index: usize,
    pub label: String,
    pub width: f32,
    pub start: Pos2,
    pub pointer: Pos2,
    pub dragging: bool,
    pub gap: Option<usize>,
}

pub struct TableUiState {
    pub header_rects: Vec<Rect>,
    pub edge_hover: Option<usize>,
    pub edge_drag: Option<usize>,
    pub resize: Option<ResizeDrag>,
    pub drag: Option<ColumnDrag>,
    pub hovered_row: Option<usize>,
    pub suppress_header_click: bool,
    pub body_rect: Rect,
    pub header_rect: Rect,
    pub frozen_width: f32,
    pub scrollable_width: f32,
}

impl Default for TableUiState {
    fn default() -> Self {
        Self {
            header_rects: Vec::new(),
            edge_hover: None,
            edge_drag: None,
            resize: None,
            drag: None,
            hovered_row: None,
            suppress_header_click: false,
            body_rect: Rect::ZERO,
            header_rect: Rect::ZERO,
            frozen_width: 0.,
            scrollable_width: 0.,
        }
    }
}

pub struct UiState {
    pub scroll_table: ScrollState,
    pub scroll_details: ScrollState,
    pub scroll_tokens: ScrollState,
    pub scroll_settings: ScrollState,
    pub segments: SegmentStore,
    pub nav: Animated,
    pub details: Animated,
    pub page_enter: PageEnter,
    pub viewport_rect: Rect,
    pub table: TableUiState,
    pub token_name: String,
    pub token_value: String,
    pub token_masked: bool,
    pub window_bounds: Option<SavedWindow>,
    pub save_at: Option<Instant>,
    pub search_focus: bool,
    pub first_frame: bool,
    pub theme_check: Instant,
}

impl UiState {
    pub fn new(page: Page) -> Self {
        Self {
            scroll_table: ScrollState::default(),
            scroll_details: ScrollState::default(),
            scroll_tokens: ScrollState::default(),
            scroll_settings: ScrollState::default(),
            segments: HashMap::new(),
            nav: Animated::new(0.),
            details: Animated::new(0.),
            page_enter: PageEnter {
                page,
                started: Instant::now(),
            },
            viewport_rect: Rect::ZERO,
            table: TableUiState::default(),
            token_name: String::new(),
            token_value: String::new(),
            token_masked: true,
            window_bounds: None,
            save_at: None,
            search_focus: false,
            first_frame: true,
            theme_check: Instant::now(),
        }
    }

    pub fn page_changed(&mut self, page: Page) {
        if self.page_enter.page != page {
            self.page_enter = PageEnter {
                page,
                started: Instant::now(),
            };
        }
    }

    pub fn page_alpha(&self) -> f32 {
        let t = (self.page_enter.started.elapsed().as_secs_f32() / 0.16).min(1.);
        0.4 + 0.6 * (1. - (1. - t).powi(3))
    }

    pub fn page_offset(&self) -> f32 {
        let t = (self.page_enter.started.elapsed().as_secs_f32() / 0.16).min(1.);
        (1. - (1. - (1. - t).powi(3))) * 6.
    }

    pub fn page_entering(&self) -> bool {
        self.page_enter.started.elapsed() < Duration::from_millis(160)
    }
}
