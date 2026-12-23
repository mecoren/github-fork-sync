//! Rune 端的应用外壳：启动参数、状态机接线、事件泵、窗口与键盘。

use std::{
    collections::HashMap,
    time::{Duration, Instant},
};

use async_channel::Receiver;
use gfs_runtime::AppEvent;
use gfs_settings::{Page, SavedWindow, SettingsStore, SkinPref, ThemePref};
use gfs_state::{AppOptions, AppState, Effect, KeyMods};
use gfs_vault::VaultStore;
use rune::{Cx, El, Key, KeyEvent, TextEdit, Tx, Waker};

use crate::theme;

/// 启动阶段收集到的依赖（`AppSpec::init` 是函数指针，不能带参数）。
pub struct Boot {
    pub settings: SettingsStore,
    pub vault: gfs_vault::Vault,
    pub vault_store: VaultStore,
    pub runtime: gfs_runtime::AppRuntime,
    pub rx: Receiver<AppEvent>,
    pub options: AppOptions,
    pub theme_override: Option<ThemePref>,
    pub opaque_window: bool,
    pub mica: bool,
    pub window_slot: std::rc::Rc<std::cell::RefCell<Option<rune::WindowHandle>>>,
    pub warning: Option<String>,
}

thread_local! {
    static BOOT: std::cell::RefCell<Option<Boot>> = const { std::cell::RefCell::new(None) };
}

pub fn set_boot(boot: Boot) {
    BOOT.with(|slot| *slot.borrow_mut() = Some(boot));
}

fn take_boot() -> Boot {
    BOOT.with(|slot| slot.borrow_mut().take())
        .expect("app boot")
}

#[derive(Clone, Copy, Debug)]
pub struct Cli {
    pub theme: Option<ThemePref>,
    pub page: Option<Page>,
    pub fixture: bool,
    pub opaque_window: bool,
}

impl Cli {
    pub fn parse() -> Self {
        let args: Vec<String> = std::env::args().skip(1).collect();
        let value = |flag: &str| {
            args.iter()
                .position(|arg| arg == flag)
                .and_then(|index| args.get(index + 1))
        };
        let theme = value("--theme").and_then(|value| match value.as_str() {
            "dark" => Some(ThemePref::Dark),
            "light" => Some(ThemePref::Light),
            _ => None,
        });
        let page = value("--page").map(|value| match value.as_str() {
            "tokens" => Page::Tokens,
            "settings" => Page::Settings,
            _ => Page::Repos,
        });
        Self {
            theme,
            page,
            fixture: args.iter().any(|arg| arg == "--fixture"),
            opaque_window: args.iter().any(|arg| arg == "--opaque-window"),
        }
    }
}

/// 一次正在播放的动画：起止值与起始时刻。
#[derive(Clone, Copy, Debug)]
pub struct Anim {
    pub from: f32,
    pub to: f32,
    pub start: Instant,
    pub duration: f32,
}

impl Anim {
    pub fn new(from: f32, to: f32, duration_ms: f32) -> Self {
        Self {
            from,
            to,
            start: Instant::now(),
            duration: duration_ms / 1000.,
        }
    }

    pub fn progress(&self, now: Instant) -> f32 {
        (now.saturating_duration_since(self.start).as_secs_f32() / self.duration).min(1.)
    }

    pub fn value(&self, now: Instant) -> f32 {
        self.from + (self.to - self.from) * theme::ease_move(self.progress(now))
    }

    pub fn done(&self, now: Instant) -> bool {
        now.saturating_duration_since(self.start).as_secs_f32() >= self.duration
    }
}

pub struct IconPlay {
    pub plays: u64,
    pub since: Option<Instant>,
    pub inner: IconPose,
    pub entered: bool,
    /// 上一次渲染的图标名：与当前图标不同时说明图标被替换，改播入场。
    pub icon: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum IconPose {
    Spin(f32),
    Swing(f32),
    Nudge(f32, f32),
    Pop,
    Blink,
    Enter,
}

impl IconPose {
    pub fn duration(self) -> f32 {
        match self {
            Self::Spin(degrees) if degrees.abs() >= 180. => 0.620,
            Self::Spin(_) => 0.420,
            Self::Swing(_) => 0.460,
            Self::Nudge(..) => 0.420,
            Self::Pop => 0.320,
            Self::Blink => 0.240,
            Self::Enter => 0.260,
        }
    }

    pub fn pose(self, t: f32) -> (f32, f32, f32, f32, f32, f32) {
        // (scale_x, scale_y, turn_radians, shift_x, shift_y, alpha)
        if t >= 1. {
            return (1., 1., 0., 0., 0., 1.);
        }
        let t = t.max(0.);
        let there_and_back = |t: f32| (std::f32::consts::PI * theme::ease_enter(t)).sin();
        match self {
            Self::Spin(degrees) => (
                1.,
                1.,
                degrees.to_radians() * (1. - theme::ease_move(t)),
                0.,
                0.,
                1.,
            ),
            Self::Swing(degrees) => (1., 1., degrees.to_radians() * there_and_back(t), 0., 0., 1.),
            Self::Nudge(x, y) => {
                let far = there_and_back(t);
                (1., 1., 0., x * far, y * far, 1.)
            }
            Self::Pop => {
                let scale = 1. + 0.14 * there_and_back(t);
                (scale, scale, 0., 0., 0., 1.)
            }
            Self::Blink => (
                1.,
                1. - 0.82 * (std::f32::consts::PI * t).sin(),
                0.,
                0.,
                0.,
                1.,
            ),
            Self::Enter => {
                // 与 GPUI 一致：由小放大并淡入。
                let scale = 0.6 + 0.4 * theme::bezier(0.34, 1.56, 0.64, 1., t);
                (scale, scale, 0., 0., 0., theme::ease_out((t / 0.5).min(1.)))
            }
        }
    }
}

pub struct ScrollCells {
    pub v_offset: std::cell::Cell<f32>,
    pub v_max: std::cell::Cell<f32>,
    pub h_offset: std::cell::Cell<f32>,
    pub h_max: std::cell::Cell<f32>,
    pub viewport: std::cell::Cell<[f32; 2]>,
    /// 竖/横向滑块的实时矩形 `[x, y, w, h]`：滚动帧直接由 Live 更新，不重建视图。
    pub v_thumb: rune::Live<[f32; 4]>,
    pub h_thumb: rune::Live<[f32; 4]>,
    pub v_color: rune::Live<rune::Color>,
    pub h_color: rune::Live<rune::Color>,
    pub v_hover: std::cell::Cell<bool>,
    pub h_hover: std::cell::Cell<bool>,
    pub v_drag: std::cell::Cell<Option<f32>>,
    pub h_drag: std::cell::Cell<Option<f32>>,
    /// 轨道空白处按下后本次手势不再拖动滑块，避免按页滚动时指针移动又变成拖拽。
    pub v_page_click: std::cell::Cell<bool>,
    pub h_page_click: std::cell::Cell<bool>,
}

impl Default for ScrollCells {
    fn default() -> Self {
        Self {
            v_offset: std::cell::Cell::new(0.),
            v_max: std::cell::Cell::new(0.),
            h_offset: std::cell::Cell::new(0.),
            h_max: std::cell::Cell::new(0.),
            viewport: std::cell::Cell::new([0., 0.]),
            v_thumb: rune::Live::new([3., 0., 4., 0.]),
            h_thumb: rune::Live::new([0., 3., 0., 4.]),
            v_color: rune::Live::new(rune::Color::TRANSPARENT),
            h_color: rune::Live::new(rune::Color::TRANSPARENT),
            v_hover: std::cell::Cell::new(false),
            h_hover: std::cell::Cell::new(false),
            v_drag: std::cell::Cell::new(None),
            h_drag: std::cell::Cell::new(None),
            v_page_click: std::cell::Cell::new(false),
            h_page_click: std::cell::Cell::new(false),
        }
    }
}

impl ScrollCells {
    pub fn apply(&self, pos: rune::ScrollPos) {
        self.v_offset.set(pos.offset[1]);
        self.v_max.set(pos.max[1]);
        self.h_offset.set(pos.offset[0]);
        self.h_max.set(pos.max[0]);
        self.viewport.set(pos.viewport);
        self.update_bars();
    }

    pub fn update_bars(&self) {
        let [vw, vh] = self.viewport.get();
        if vw <= 0. || vh <= 0. {
            return;
        }
        let v_max = self.v_max.get();
        let h_max = self.h_max.get();
        // 两根滚动条在右下角互让：有横向条时竖向条短 10px，反之亦然。
        let v_track = (vh - if h_max > 0.01 { 10. } else { 0. }).max(0.);
        let h_track = (vw - if v_max > 0.01 { 10. } else { 0. }).max(0.);
        let v_w = if self.v_hover.get() { 6. } else { 4. };
        let h_h = if self.h_hover.get() { 6. } else { 4. };
        let v_len = if v_max > 0.01 {
            (v_track * vh / (vh + v_max)).max(17.).min(v_track)
        } else {
            0.
        };
        let h_len = if h_max > 0.01 {
            (h_track * vw / (vw + h_max)).max(17.).min(h_track)
        } else {
            0.
        };
        let v_y = if v_max > 0.01 {
            (self.v_offset.get() / v_max).clamp(0., 1.) * (v_track - v_len)
        } else {
            0.
        };
        let h_x = if h_max > 0.01 {
            (self.h_offset.get() / h_max).clamp(0., 1.) * (h_track - h_len)
        } else {
            0.
        };
        self.v_thumb.snap([(10. - v_w) / 2., v_y, v_w, v_len]);
        self.h_thumb.snap([h_x, (10. - h_h) / 2., h_len, h_h]);
    }
}

pub type SlidePositions = (Option<(f32, f32)>, Option<(f32, f32)>, bool);

#[derive(Clone, Copy, Debug)]
pub struct SegSlide {
    pub selected: usize,
    pub from: Option<(f32, f32)>,
    pub to: Option<(f32, f32)>,
    pub start: Instant,
}

#[derive(Clone, Debug)]
pub struct ColumnDrag {
    pub key: String,
    pub from: usize,
    pub start_x: f32,
    pub start_width: f32,
    pub resize: bool,
    pub target: usize,
}

pub struct ForkSyncApp {
    pub state: AppState,
    pub search: TextEdit,
    pub token_name: TextEdit,
    pub token_value: TextEdit,
    pub token_value_revealed: bool,
    pub search_focused: bool,
    pub token_name_focused: bool,
    pub token_value_focused: bool,
    pub pointer_cell: std::rc::Rc<std::cell::Cell<[f32; 2]>>,
    pub maximized: bool,
    pub window_size: std::cell::Cell<[f32; 2]>,
    pub page_anim: Anim,
    pub last_page: Page,
    pub nav_anim: Anim,
    pub details_anim: Option<Anim>,
    pub segment_rects: std::cell::RefCell<HashMap<String, [f32; 4]>>,
    pub segment_slides: std::cell::RefCell<HashMap<String, SegSlide>>,
    pub icon_plays: std::cell::RefCell<HashMap<String, IconPlay>>,
    pub icon_still: std::cell::Cell<bool>,
    /// 已经应用过的窗口明暗外观；主题变化时才重新下发。
    pub applied_scheme: std::cell::Cell<Option<bool>>,
    pub hover_row: Option<u64>,
    pub scroll_cells: std::rc::Rc<ScrollCells>,
    pub column_drag: Option<ColumnDrag>,
    pub header_rects: std::cell::RefCell<HashMap<String, [f32; 4]>>,
    pub edge_hover: Option<String>,
    pub window: std::rc::Rc<std::cell::RefCell<Option<rune::WindowHandle>>>,
    pub theme_override: Option<ThemePref>,
    pub mica: bool,
    pub window_save_due: Option<Instant>,
    pub last_saved: Option<SavedWindow>,
}

impl ForkSyncApp {
    pub fn init() -> Self {
        let boot = take_boot();
        let start_page = boot.options.page;
        let state = AppState::with_options(
            boot.settings,
            boot.vault,
            boot.vault_store,
            boot.runtime,
            boot.rx,
            boot.options,
        );
        let mut app = Self {
            state,
            search: TextEdit::new(""),
            token_name: TextEdit::new(""),
            token_value: TextEdit::new(""),
            token_value_revealed: false,
            search_focused: false,
            token_name_focused: false,
            token_value_focused: false,
            pointer_cell: std::rc::Rc::new(std::cell::Cell::new([0., 0.])),
            maximized: false,
            window_size: std::cell::Cell::new([1180., 760.]),
            page_anim: Anim::new(1., 1., 0.),
            last_page: start_page,
            nav_anim: Anim::new(page_index(start_page), page_index(start_page), 0.),
            details_anim: None,
            segment_rects: std::cell::RefCell::new(HashMap::new()),
            segment_slides: std::cell::RefCell::new(HashMap::new()),
            icon_plays: std::cell::RefCell::new(HashMap::new()),
            icon_still: std::cell::Cell::new(false),
            applied_scheme: std::cell::Cell::new(None),
            hover_row: None,
            scroll_cells: std::rc::Rc::new(ScrollCells::default()),
            column_drag: None,
            header_rects: std::cell::RefCell::new(HashMap::new()),
            edge_hover: None,
            window: boot.window_slot,
            theme_override: boot.theme_override,
            mica: boot.mica,
            window_save_due: None,
            last_saved: None,
        };
        if app.state.fixture {
            app.state.install_fixture();
        } else if app.state.active_token().is_some() {
            app.state.load_repos();
        }
        if let Some(warning) = boot.warning {
            app.state.push_toast(gfs_state::ToastKind::Error, warning);
        }
        app
    }

    pub fn dark(&self, system_dark: bool) -> bool {
        theme::resolve_dark(
            self.theme_override
                .unwrap_or(self.state.settings.value.theme),
            system_dark,
        )
    }

    pub fn palette(&self, dark: bool) -> theme::Palette {
        theme::Palette::build(dark, &self.state.settings.value.skin)
    }

    pub fn theme_state(&self, dark: bool) -> theme::ThemeState {
        theme::ThemeState::new(
            dark,
            self.state.settings.value.font_scale,
            &self.state.settings.value.skin,
        )
    }

    pub fn active_token_name(&self) -> Option<&str> {
        self.state.active_token_name()
    }

    pub fn segment_rect(&self, key: &str) -> Option<[f32; 4]> {
        self.segment_rects.borrow().get(key).copied()
    }

    /// 记录分段控件的布局；几何变化时返回 true，让调用方请求一次重绘。
    pub fn set_segment_rect(&mut self, key: &str, rect: [f32; 4]) -> bool {
        let mut rects = self.segment_rects.borrow_mut();
        if rects.get(key).is_some_and(|old| {
            (old[0] - rect[0]).abs() < 0.25
                && (old[1] - rect[1]).abs() < 0.25
                && (old[2] - rect[2]).abs() < 0.25
                && (old[3] - rect[3]).abs() < 0.25
        }) {
            return false;
        }
        rects.insert(key.to_owned(), rect);
        true
    }

    /// 推进一次分段胶囊的滑动：选择变化时把旧位置记为起点。
    pub fn segment_slide(
        &self,
        control: &str,
        selected: usize,
        geometry: Option<(f32, f32)>,
        now: Instant,
        reduce: bool,
    ) -> SlidePositions {
        let mut slides = self.segment_slides.borrow_mut();
        let entry = slides.entry(control.to_owned()).or_insert(SegSlide {
            selected,
            from: None,
            to: geometry,
            start: now,
        });
        if entry.selected != selected {
            entry.from = if reduce { None } else { entry.to };
            entry.selected = selected;
            entry.start = now;
            entry.to = geometry;
        } else if geometry != entry.to {
            entry.to = geometry;
            if entry
                .from
                .is_some_and(|_| now.saturating_duration_since(entry.start).as_secs_f32() >= 0.25)
            {
                entry.from = None;
            }
        }
        let elapsed = now.saturating_duration_since(entry.start).as_secs_f32();
        let animating = !reduce && entry.from.is_some() && elapsed < 0.25;
        (entry.from, entry.to, animating)
    }

    fn animating(&self, now: Instant) -> bool {
        let page = self.last_page != self.state.page
            || !self.page_anim.done(now)
            || !self.nav_anim.done(now);
        let details = self.details_anim.is_some_and(|anim| !anim.done(now));
        let segments = self.segment_slides.borrow().values().any(|slide| {
            slide.from.is_some() && now.saturating_duration_since(slide.start).as_secs_f32() < 0.25
        });
        let icons = self.icon_plays.borrow().values().any(|play| {
            play.since.is_some_and(|since| {
                now.saturating_duration_since(since).as_secs_f32() < play.inner.duration()
            })
        });
        page || details || segments || icons
    }

    fn motion_ms(&self, ms: f32) -> f32 {
        if self.icon_still.get() { 0. } else { ms }
    }

    pub fn set_page(&mut self, page: Page) {
        if self.state.page != page {
            let from = self.nav_current(Instant::now());
            self.last_page = self.state.page;
            self.state.set_page(page);
            let to = page_index(page);
            self.nav_anim = Anim::new(from, to, self.motion_ms(220.));
            self.page_anim = Anim::new(0., 1., self.motion_ms(160.));
        }
    }

    fn nav_current(&self, now: Instant) -> f32 {
        if self.nav_anim.done(now) {
            page_index(self.state.page)
        } else {
            self.nav_anim.value(now)
        }
    }

    pub fn toggle_nav(&mut self) {
        self.state.toggle_nav();
    }

    pub fn toggle_details(&mut self) {
        let from = self.details_width(Instant::now());
        self.state.toggle_details();
        let to = if self.state.settings.value.details_shown {
            self.clamp_details(self.state.settings.value.details_width)
        } else {
            0.
        };
        self.details_anim = Some(Anim::new(from, to, self.motion_ms(200.)));
    }

    pub fn clamp_details(&self, width: f32) -> f32 {
        crate::ui::repo_page::clamp_details(
            self.window_size.get()[0],
            self.state.nav_expanded,
            width,
        )
    }

    pub fn selection_detail_width(&self) -> f32 {
        if self.state.settings.value.details_shown {
            self.clamp_details(self.state.settings.value.details_width)
        } else {
            0.
        }
    }

    /// 点击列表行：切换详情；宽度用 200ms 过渡而不是瞬移。
    pub fn select_detail(&mut self, id: u64) {
        let from = self.details_width(Instant::now());
        self.state.select_detail(id);
        let to = self.selection_detail_width();
        self.details_anim = Some(Anim::new(from, to, self.motion_ms(200.)));
    }

    pub fn show_detail(&mut self, id: u64) {
        let from = self.details_width(Instant::now());
        self.state.show_detail(id);
        let to = self.selection_detail_width();
        self.details_anim = Some(Anim::new(from, to, self.motion_ms(200.)));
    }

    pub fn details_width(&self, now: Instant) -> f32 {
        if let Some(anim) = self.details_anim
            && !anim.done(now)
        {
            return anim.value(now);
        }
        self.selection_detail_width()
    }

    pub fn set_theme(&mut self, theme: ThemePref) {
        self.theme_override = None;
        self.state.set_theme(theme);
    }

    /// 切换共享皮肤；桌面端共用 settings.json，GPUI / nsh / Rune 读取同一份选择。
    pub fn set_skin(&mut self, skin: SkinPref) {
        self.state.set_skin(skin);
    }

    /// 把窗口的原生明暗外观同步为应用主题：Mica 背景与系统标题栏菜单跟随应用
    /// 主题而不是系统主题（对应 GPUI 的 `Theme::change`）。
    pub fn sync_color_scheme(&self, dark: bool) {
        if self.applied_scheme.get() == Some(dark) {
            return;
        }
        if let Some(handle) = self.window.borrow().as_ref() {
            handle.set_color_scheme(if dark {
                rune::ColorScheme::Dark
            } else {
                rune::ColorScheme::Light
            });
            self.applied_scheme.set(Some(dark));
        }
    }

    pub fn toggle_theme(&mut self) {
        let current = self
            .theme_override
            .unwrap_or(self.state.settings.value.theme);
        let next = if current == ThemePref::Dark {
            ThemePref::Light
        } else {
            ThemePref::Dark
        };
        self.set_theme(next);
    }

    pub fn set_font_scale(&mut self, scale: f32) {
        self.state.set_font_scale(scale);
        // 字号变化会改变表格可用宽度与详情栏上限，重新计算。
        self.state.recalc_table_width();
    }

    pub fn set_concurrency(&mut self, amount: usize) {
        self.state.set_concurrency(amount);
    }

    pub fn scroll_to_row(&mut self, index: usize, tx: &mut Tx) {
        let row_height = crate::theme::ROW_HEIGHT;
        let height = self.scroll_cells.viewport.get()[1].max(120.);
        let rows = self.state.table.cells.len();
        let max = (rows as f32 * row_height - height).max(0.);
        let top = index as f32 * row_height;
        let current = self.scroll_cells.v_offset.get();
        if top < current || top + row_height > current + height {
            let desired = top.clamp(0., max);
            tx.scroll_to_y("table-body", desired);
            self.scroll_cells.v_offset.set(desired);
        }
    }

    pub fn flush_effects(&mut self, tx: &mut Tx) {
        for effect in self.state.take_effects() {
            match effect {
                Effect::OpenUrl(url) => {
                    if let Err(error) = tx.open_url(&url) {
                        log::warn!("open url failed: {error}");
                    }
                }
                Effect::CopyText(text) => tx.copy(text),
                Effect::FocusSearch => tx.focus("search", false),
                Effect::FitColumn(key) => {
                    let width = self.fit_column_width(&key);
                    self.state.set_column_width(&key, width);
                }
            }
        }
    }

    fn fit_column_width(&self, key: &str) -> f32 {
        let style = theme::TextStyles::new(theme::ThemeState::new(
            false,
            self.state.settings.value.font_scale,
            &self.state.settings.value.skin,
        ));
        let measure = |text: &str, style: rune::tok::TextStyle| {
            if text.is_empty() {
                return 0.;
            }
            rune::text::measure(text, &[], style, None).0.ceil()
        };
        let columns = self.state.columns();
        let Some(column) = columns.iter().find(|column| column.key == key) else {
            return 100.;
        };
        let mut width = measure(column.label, style.plain(12.)) + 14.;
        if gfs_state::sort_key_for(key).is_some() {
            width += 14.;
        }
        let summary = match key {
            "name" => Some(self.state.table.name_summary.as_ref()),
            "status" => Some(self.state.table.behind_summary.as_ref()),
            "updated" => Some(self.state.table.updated_summary.as_ref()),
            _ => None,
        };
        if let Some(summary) = summary {
            width = width.max(measure(summary, style.plain(15.)));
        }
        let mut widest: f32 = 0.;
        for cells in self.state.table.cells.iter() {
            let cell = match key {
                "name" => {
                    let name = measure(&cells.name, style.label(13.));
                    let owner = measure(&cells.owner, style.plain(12.));
                    16. + 8. + name + 6. + owner
                }
                "status" => 7. + 7. + measure(&cells.status_text, style.plain(12.)),
                "updated" => measure(&cells.updated, style.plain(12.)),
                "description" => measure(
                    cells.description.as_deref().unwrap_or("—"),
                    style.plain(12.),
                ),
                "homepage" => measure(
                    cells
                        .homepage
                        .as_ref()
                        .map(|(label, _)| &**label)
                        .unwrap_or("—"),
                    style.plain(12.),
                ),
                _ => 0.,
            };
            widest = widest.max(cell);
        }
        (width.max(widest) + 2.).ceil()
    }

    pub fn handle_key(&mut self, event: &KeyEvent, tx: &mut Tx) -> bool {
        let typing = tx.text_focused();
        let mods = event.mods;
        let key_mods = KeyMods {
            control: mods.cmd,
            shift: mods.shift,
            alt: mods.alt,
        };
        let key = match &event.key {
            Key::Command(c) => c.to_string(),
            Key::Text(text) if text == "/" && !mods.cmd && !mods.alt => "/".into(),
            Key::Text(text) if text == " " && !mods.cmd && !mods.alt => "space".into(),
            Key::Escape => "escape".into(),
            Key::Up => "up".into(),
            Key::Down => "down".into(),
            Key::Home => "home".into(),
            Key::End => "end".into(),
            Key::PageUp => "pageup".into(),
            Key::PageDown => "pagedown".into(),
            _ => return false,
        };
        if !self.state.handle_key(&key, key_mods, typing) {
            return false;
        }
        // gfs-state 只更新会话；这里同步本端独有的 UI 状态。
        if self.last_page != self.state.page {
            let from = page_index(self.last_page);
            let to = page_index(self.state.page);
            self.nav_anim = Anim::new(from, to, self.motion_ms(220.));
            self.page_anim = Anim::new(0., 1., self.motion_ms(160.));
            self.last_page = self.state.page;
        }
        if key == "escape" && self.state.dialog.is_none() && self.state.query.is_empty() {
            self.search.replace_text("");
        }
        true
    }

    pub fn start_icon(&mut self, control: &str, entered: bool) {
        if self.icon_still.get() {
            return;
        }
        let now = Instant::now();
        // 与 GPUI 的探针一致：只推进已经渲染过的控件，不为未出现的控件新建条目。
        if let Some(play) = self.icon_plays.borrow_mut().get_mut(control) {
            play.plays = play.plays.wrapping_add(1);
            play.since = Some(now);
            play.entered = entered;
        }
    }

    pub fn icon_pose(
        &self,
        control: &str,
        icon: &'static rune::Icon,
    ) -> Option<(f32, f32, f32, f32, f32, f32)> {
        let still = self.icon_still.get();
        let mut plays = self.icon_plays.borrow_mut();
        let play = plays.entry(control.to_owned()).or_insert_with(|| IconPlay {
            plays: 0,
            since: None,
            inner: IconPose::Pop,
            entered: false,
            icon: icon.name,
        });
        // 图标被替换（如显隐切换、最大化按钮换图标）时播放入场，而不是悬浮动效。
        if play.icon != icon.name {
            play.icon = icon.name;
            if !still {
                play.plays = play.plays.wrapping_add(1);
                play.since = Some(Instant::now());
                play.entered = true;
            }
        }
        let since = play.since?;
        let pose = if play.entered {
            IconPose::Enter
        } else {
            icon_pose_for(icon)
        };
        let elapsed = since.elapsed().as_secs_f32();
        let t = elapsed / pose.duration();
        if t >= 1. {
            return None;
        }
        Some(pose.pose(t))
    }

    pub fn poll(&mut self, tx: &mut Tx) -> bool {
        let now = Instant::now();
        let mut dirty = false;
        // 与 GPUI 端一致：把窗口宽度交给 gfs-state，名称列才能吸收表格剩余宽度。
        self.state.set_viewport_width(self.window_size.get()[0]);
        if self.state.pump_events() {
            dirty = true;
        }
        if self.state.expire_toast(now) {
            dirty = true;
        }
        if !self.state.effects.is_empty() {
            // 复制/打开链接本身不需要重绘，但 FitColumn 会改列宽。
            dirty = true;
        }
        self.flush_effects(tx);
        if let Some(index) = self.state.take_scroll_target() {
            self.scroll_to_row(index, tx);
            dirty = true;
        }
        // Toast 到期前持续以 ≤250ms 的间隔唤醒，空闲时也能按时自动消失。
        if let Some(deadline) = self.state.toast.as_ref().map(|toast| toast.deadline) {
            let wait = deadline
                .saturating_duration_since(now)
                .min(Duration::from_millis(250))
                .max(Duration::from_millis(16));
            tx.wake_after(wait);
        }
        if self.state.loading || self.state.checking || self.state.syncing {
            tx.wake_after(Duration::from_millis(16));
        }
        if self.animating(now) {
            dirty = true;
            tx.wake_after(Duration::from_millis(16));
        }
        self.save_window_bounds(now, tx);
        dirty
    }

    fn save_window_bounds(&mut self, now: Instant, tx: &mut Tx) {
        let Some(handle) = self.window.borrow().clone() else {
            return;
        };
        let Some(placement) = handle.placement() else {
            return;
        };
        // 隐藏/最小化或窗口被移出桌面时，系统可能给出 0 尺寸或 -32000 附近的
        // 位置；写回设置会让下次启动直接落在屏幕外。
        let Some(bounds) = saved_window_bounds(&placement) else {
            return;
        };
        if self.last_saved.is_none() {
            // 首帧只记录当前摆放，不把默认位置写回设置；最大化状态仍要用于标题栏按钮。
            self.maximized = bounds.maximized;
            self.last_saved = Some(bounds);
            return;
        }
        if self.last_saved.as_ref().is_some_and(|last| {
            (last.x - bounds.x).abs() < 0.5
                && (last.y - bounds.y).abs() < 0.5
                && (last.width - bounds.width).abs() < 0.5
                && (last.height - bounds.height).abs() < 0.5
                && last.maximized == bounds.maximized
        }) {
            return;
        }
        self.maximized = bounds.maximized;
        self.last_saved = Some(bounds);
        self.state.set_window_bounds(bounds);
        self.window_save_due = Some(now + Duration::from_millis(400));
        tx.wake_after(Duration::from_millis(400));
    }

    pub fn save_settings(&self) {
        self.state.save_settings();
    }
}

fn page_index(page: Page) -> f32 {
    match page {
        Page::Repos => 0.,
        Page::Tokens => 1.,
        Page::Settings => 2.,
    }
}

fn icon_pose_for(icon: &'static rune::Icon) -> IconPose {
    let name = icon.name;
    if name.contains("refresh") || name.contains("rotate") {
        IconPose::Spin(-360.)
    } else if name.contains("settings") {
        IconPose::Spin(-60.)
    } else if name.contains("contrast") {
        IconPose::Swing(180.)
    } else if name.contains("eye") {
        IconPose::Blink
    } else if name.contains("square-arrow") {
        IconPose::Nudge(1.5, -1.5)
    } else if name.contains("arrow-down") || name.contains("chevron-down") {
        IconPose::Nudge(0., 2.)
    } else if name.contains("arrow-up") || name.contains("chevron-up") {
        IconPose::Nudge(0., -2.)
    } else if name.contains("chevron-right")
        || name.contains("menu")
        || name.contains("panel-right")
    {
        IconPose::Nudge(2., 0.)
    } else if name.contains("git-fork") {
        IconPose::Swing(-12.)
    } else if name.contains("pencil") || name.contains("trash") {
        IconPose::Swing(-10.)
    } else {
        IconPose::Pop
    }
}

/// 启动安装：记录窗口句柄，供保存 bounds 与关闭时使用。
pub fn setup(app: &mut ForkSyncApp, _waker: Waker) {
    let _ = app;
}

pub fn poll(app: &mut ForkSyncApp, _now: f64, tx: &mut Tx) -> bool {
    app.poll(tx)
}

pub fn on_key(app: &mut ForkSyncApp, event: &KeyEvent, tx: &mut Tx) -> bool {
    app.handle_key(event, tx)
}

/// 是否值得写回设置：宽高必须为正，位置不能是 Windows 隐藏窗口的屏幕外哨兵。
pub(crate) fn valid_window_bounds(bounds: &SavedWindow) -> bool {
    const OFFSCREEN: f32 = -10_000.;
    bounds.x.is_finite()
        && bounds.y.is_finite()
        && bounds.width.is_finite()
        && bounds.height.is_finite()
        && bounds.width >= 200.
        && bounds.height >= 200.
        && bounds.x > OFFSCREEN
        && bounds.y > OFFSCREEN
}

/// 保存给设置文件的窗口摆放。最大化时用 `placement.restore` 的还原框，避免把
/// 铺满工作区的当前尺寸写回，导致下次还原时窗口变成全屏大小。无效摆放返回
/// `None`，调用方保持上一次的有效值。
fn saved_window_bounds(placement: &rune::WindowPlacement) -> Option<SavedWindow> {
    let scale = if placement.scale > 0. {
        placement.scale as f32
    } else {
        1.
    };
    let (x, y, width, height) = match (placement.maximized, placement.restore) {
        (true, Some((position, size))) => (
            position.0 as f32 / scale,
            position.1 as f32 / scale,
            size.0 as f32 / scale,
            size.1 as f32 / scale,
        ),
        _ => (
            placement.content_position.0 as f32 / scale,
            placement.content_position.1 as f32 / scale,
            placement.content_size.0 as f32 / scale,
            placement.content_size.1 as f32 / scale,
        ),
    };
    let bounds = SavedWindow {
        x,
        y,
        width,
        height,
        maximized: placement.maximized,
    };
    valid_window_bounds(&bounds).then_some(bounds)
}

pub fn on_close(app: &mut ForkSyncApp, _tx: &mut Tx) {
    if let Some(handle) = app.window.borrow().clone()
        && let Some(placement) = handle.placement()
        && let Some(bounds) = saved_window_bounds(&placement)
    {
        app.state.set_window_bounds(bounds);
    }
    app.save_settings();
}

/// 根视图：标题栏 + 导航 + 页面 + 状态栏 + 覆盖层。
pub fn view(app: &ForkSyncApp, cx: &mut Cx<ForkSyncApp>) -> El {
    let system_dark = cx.system_dark();
    let dark = app.dark(system_dark);
    let t = app.theme_state(dark);
    app.icon_still.set(cx.is_reduced_motion());
    app.sync_color_scheme(dark);
    app.window_size
        .set([cx.window_size().0, cx.window_size().1]);
    crate::ui::root(app, cx, &t, dark)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scrollbar_thumb_follows_viewport_and_offset() {
        let cells = ScrollCells::default();
        cells.viewport.set([1000., 500.]);
        cells.v_max.set(1000.);
        cells.h_max.set(500.);
        cells.v_offset.set(0.);
        cells.h_offset.set(0.);
        cells.update_bars();
        let v = cells.v_thumb.get();
        let h = cells.h_thumb.get();
        assert!(
            (v[3] - 490. * 500. / 1500.).abs() < 0.01,
            "vertical length {v:?}"
        );
        assert!(
            (h[2] - 990. * 1000. / 1500.).abs() < 0.01,
            "horizontal length {h:?}"
        );
        assert_eq!(v[1], 0.);
        assert_eq!(h[0], 0.);

        cells.v_offset.set(1000.);
        cells.h_offset.set(500.);
        cells.update_bars();
        let v = cells.v_thumb.get();
        let h = cells.h_thumb.get();
        assert!((v[1] - (490. - v[3])).abs() < 0.01, "vertical bottom {v:?}");
        assert!((h[0] - (990. - h[2])).abs() < 0.01, "horizontal end {h:?}");
    }

    #[test]
    fn scrollbar_thumb_hides_without_overflow() {
        let cells = ScrollCells::default();
        cells.viewport.set([800., 400.]);
        cells.update_bars();
        assert_eq!(cells.v_thumb.get()[3], 0.);
        assert_eq!(cells.h_thumb.get()[2], 0.);
    }

    #[test]
    fn page_index_matches_sidebar_order() {
        assert_eq!(page_index(Page::Repos), 0.);
        assert_eq!(page_index(Page::Tokens), 1.);
        assert_eq!(page_index(Page::Settings), 2.);
    }

    #[test]
    fn maximized_placement_saves_restore_frame() {
        let placement = rune::WindowPlacement {
            position: (0, 0),
            content_position: (0, 24),
            content_size: (3840, 2034),
            scale: 1.75,
            maximized: true,
            minimized: false,
            full_screen: false,
            restore: Some(((0, 0), (2065, 1330))),
            display: None,
            work_area: None,
        };
        let saved = saved_window_bounds(&placement).expect("valid restore frame");
        assert_eq!((saved.x, saved.y), (0., 0.));
        assert!((saved.width - 1180.).abs() < 0.01, "width {}", saved.width);
        assert!(
            (saved.height - 760.).abs() < 0.01,
            "height {}",
            saved.height
        );
        assert!(saved.maximized);
    }

    #[test]
    fn hidden_window_placement_is_not_saved() {
        let placement = rune::WindowPlacement {
            position: (-32_000, -32_000),
            content_position: (-32_000, -32_000),
            content_size: (0, 0),
            scale: 1.75,
            maximized: false,
            minimized: false,
            full_screen: false,
            restore: None,
            display: None,
            work_area: None,
        };
        assert!(
            saved_window_bounds(&placement).is_none(),
            "0x0 offscreen placement must not overwrite settings"
        );
    }
}
