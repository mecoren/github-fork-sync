//! The reactive bridge between `gfs-state` and nsh: one store per surface,
//! a revision signal that every binding watches, and effect/timer plumbing.

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::{Duration, Instant},
};

use gfs_runtime::AppRuntime;
use gfs_settings::{Page, SavedWindow, SkinPref, ThemePref};
use gfs_state::{AppState, Effect, KeyMods, ToastKind};
use nsh_core::desktop::{
    TitleBarOptions, TitleBarStyle, WindowAttributes, WindowMode, WindowPosition, WindowState,
};
use nsh_core::element::after_render;
use nsh_core::geometry::{point, px, size};
use nsh_core::platform::Appearance;
use nsh_core::prelude::*;

use crate::theme::{Palette, SANS};

const SAVE_DELAY: Duration = Duration::from_millis(400);
const ENTER_DURATION: f32 = 0.16;
const DETAILS_DURATION: f32 = 0.2;
const COLUMN_DRAG_THRESHOLD: f32 = 6.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingsPicker {
    Skin,
    Theme,
    Scale,
    Concurrency,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ColumnReorder {
    pub from: usize,
    pub gap: usize,
    pub active: bool,
    start_page_x: f32,
    start_page_y: f32,
    sort_key: Option<gfs_model::SortKey>,
    sort_on_click: bool,
}

#[derive(Clone)]
pub struct Store {
    pub state: Rc<RefCell<AppState>>,
    /// Incremented after every state-machine change; bindings read it so
    /// they run again.
    pub revision: Signal<u64>,
    pub page: Signal<Page>,
    /// False until the first frame has been shown; the shell then builds
    /// the full page, so the window appears without waiting for it.
    pub ui_ready: Signal<bool>,
    pub dark: Signal<bool>,
    pub skin: Signal<SkinPref>,
    pub scale: Signal<f32>,
    pub viewport: Signal<(f32, f32)>,
    /// The layout follows the mobile habits (single column, bottom tabs).
    pub mobile: bool,
    /// The mobile repositories page shows the full-screen details view.
    pub mobile_detail: Signal<bool>,
    /// Page enter progress 0..1, opacity 0.4..1 and a 6px rise.
    pub enter_value: AnimatedValue,
    pub enter_opacity: AnimatedNode,
    pub enter_slide: AnimatedNode,
    /// The details pane width, animated on show/hide and immediate on drag.
    pub details_width: Signal<f32>,
    pub details_dragging: Signal<bool>,
    /// The width an animation in flight heads to (`None`: it settled).
    details_anim: Rc<Cell<Option<f32>>>,
    /// The `details_shown` last written, so a row click's toggle is saved too.
    last_details_shown: Rc<Cell<bool>>,
    pub table_offset: Signal<f32>,
    /// The list's current vertical offset, reported by its `on_scroll`.
    /// The header forwards wheel notches to the list with it.
    pub list_offset: Signal<f32>,
    /// A column being resized: its key and the width under the pointer.
    pub column_drag: Signal<Option<(String, f32)>>,
    /// A header press that may become a column reorder. The capture overlay
    /// owns move/up once this is set.
    pub column_reorder: Signal<Option<ColumnReorder>>,
    /// Rebuilds the table when columns are shown, hidden, reordered or reset.
    pub table_epoch: Signal<u64>,
    pub column_start: Rc<Cell<Option<(String, f32, f32)>>>,
    pub suppress_row_click: Rc<Cell<bool>>,
    pub search_focused: Signal<bool>,
    pub token_name_focused: Signal<bool>,
    pub token_value_focused: Signal<bool>,
    pub token_name: Signal<String>,
    pub token_value: Signal<String>,
    pub token_masked: Signal<bool>,
    pub editing: Signal<bool>,
    pub settings_picker: Signal<Option<SettingsPicker>>,
    pub search_ref: ElementRef,
    pub table_ref: ElementRef,
    pub token_name_ref: ElementRef,
    pub token_value_ref: ElementRef,
    pub reduce_motion: bool,
    owner: Owner,
    system_dark: bool,
    tasks: Rc<RefCell<Vec<Spawned<()>>>>,
    toast_timer: Rc<RefCell<Option<Spawned<()>>>>,
    details_generation: Rc<Cell<u64>>,
    save_generation: Rc<Cell<u64>>,
    last_window: Rc<Cell<Option<SavedWindow>>>,
    /// 用户手动切换过侧边栏后，窗口尺寸变化不再自动折叠/展开它。
    nav_touched: Rc<Cell<bool>>,
}

/// What a component needs to draw the window before it opens.
pub struct WindowSetup {
    pub size: nsh_core::geometry::Size<nsh_core::geometry::Points>,
    pub position: WindowPosition,
    pub mode: WindowMode,
    pub attributes: WindowAttributes,
}

impl Store {
    pub fn new() -> Store {
        crate::secure::init_logger();
        let (settings, settings_warning) = crate::secure::load_settings();
        let (vault_store, vault, vault_warning) = crate::secure::load_vault();
        let (runtime, rx) = AppRuntime::new().expect("app runtime");
        let pump_rx = rx.clone();

        let system_dark = nsh_core::element::dark();
        let theme_override = cli_theme();
        let scale = settings.value.font_scale;
        let is_dark = resolve_dark(theme_override.unwrap_or(settings.value.theme), system_dark);
        set_color_scheme(if is_dark {
            Appearance::Dark
        } else {
            Appearance::Light
        });
        let enter_value = animated_value(1.0);
        let enter_opacity = enter_value.interpolate(&[0.0, 1.0], &[0.4, 1.0]);
        let enter_slide = enter_value.interpolate(&[0.0, 1.0], &[6.0, 0.0]);

        let page = cli_page(settings.value.start_page);
        let skin = settings.value.skin.clone();
        let mut state = AppState::new(settings, vault, vault_store, runtime, rx, page);
        // 侧边栏宽度与共享布局基准一致（184/48），视口宽度无需额外补偿。
        state.set_viewport_width(1180.);
        let details_width = if state.settings.value.details_shown {
            state.clamp_details_width(state.settings.value.details_width)
        } else {
            0.
        };
        let last_details_shown = state.settings.value.details_shown;
        let owner = Owner::current();
        let store = Store {
            state: Rc::new(RefCell::new(state)),
            revision: signal(0_u64),
            page: signal(page),
            ui_ready: signal(false),
            dark: signal(is_dark),
            skin: signal(skin),
            scale: signal(scale),
            viewport: signal((1180., 760.)),
            mobile: !nsh_core::element::is_desktop(),
            mobile_detail: signal(false),
            enter_value,
            enter_opacity,
            enter_slide,
            details_width: signal(details_width),
            details_dragging: signal(false),
            details_anim: Rc::new(Cell::new(None)),
            last_details_shown: Rc::new(Cell::new(last_details_shown)),
            table_offset: signal(0.),
            list_offset: signal(0.),
            column_drag: signal(None),
            column_reorder: signal(None),
            table_epoch: signal(0_u64),
            column_start: Rc::new(Cell::new(None)),
            suppress_row_click: Rc::new(Cell::new(false)),
            search_focused: signal(false),
            token_name_focused: signal(false),
            token_value_focused: signal(false),
            token_name: signal(String::new()),
            token_value: signal(String::new()),
            token_masked: signal(true),
            editing: signal(false),
            settings_picker: signal(None),
            search_ref: element_ref(),
            table_ref: element_ref(),
            token_name_ref: element_ref(),
            token_value_ref: element_ref(),
            reduce_motion: reduce_motion(),
            owner,
            system_dark,
            tasks: Rc::new(RefCell::new(Vec::new())),
            toast_timer: Rc::new(RefCell::new(None)),
            details_generation: Rc::new(Cell::new(0)),
            save_generation: Rc::new(Cell::new(0)),
            last_window: Rc::new(Cell::new(None)),
            nav_touched: Rc::new(Cell::new(false)),
        };
        // Focus comes and goes on the inner inputs: the refs watch the
        // whole field, so the keyboard shortcut guard follows real focus
        // instead of a guess from text changes.
        let search_focus = store.clone();
        store
            .search_ref
            .on_focus_in(move || search_focus.set_search_focused(true));
        let search_blur = store.clone();
        store
            .search_ref
            .on_focus_out(move || search_blur.set_search_focused(false));
        let name_focus = store.clone();
        store
            .token_name_ref
            .on_focus_in(move || name_focus.set_token_name_focused(true));
        let name_blur = store.clone();
        store
            .token_name_ref
            .on_focus_out(move || name_blur.set_token_name_focused(false));
        let value_focus = store.clone();
        store
            .token_value_ref
            .on_focus_in(move || value_focus.set_token_value_focused(true));
        let value_blur = store.clone();
        store
            .token_value_ref
            .on_focus_out(move || value_blur.set_token_value_focused(false));
        store.start_event_pump(pump_rx);
        store.start_toast_clock();
        // The shell paints first, then the page and its load go out together:
        // GPUI shows the loading state as soon as the window opens, instead of
        // an empty table that waits for a timer.
        let ready = store.clone();
        let owner = store.owner;
        owner.run(|| {
            after_render(move || {
                ready.ui_ready.set(true);
                ready.initial_load(settings_warning, vault_warning);
            })
        });
        store
    }

    pub fn palette(&self) -> Palette {
        Palette::new(self.dark.get(), self.scale.get(), &self.skin.get())
    }

    pub fn start_event_pump(&self, rx: async_channel::Receiver<gfs_runtime::AppEvent>) {
        let store = self.clone();
        let handle = spawn(async move {
            while let Ok(first) = rx.recv().await {
                let mut batch = vec![first];
                while let Ok(next) = rx.try_recv() {
                    batch.push(next);
                }
                store.apply_events(batch);
            }
        });
        self.tasks.borrow_mut().push(handle);
    }

    /// The 5s toast lifetime, checked on the engine thread without a timer
    /// per toast.
    fn start_toast_clock(&self) {
        let store = self.clone();
        let handle = set_interval(Duration::from_millis(200), move || store.tick_toast());
        self.toast_timer.replace(Some(handle));
    }

    fn initial_load(&self, settings_warning: Option<String>, vault_warning: Option<String>) {
        {
            let mut state = self.state.borrow_mut();
            if state.fixture {
                state.install_fixture();
            } else if state.active_token().is_some() {
                state.load_repos();
            }
        }
        if let Some(warning) = settings_warning {
            self.state
                .borrow_mut()
                .push_toast(ToastKind::Error, warning);
        }
        if let Some(warning) = vault_warning {
            self.state
                .borrow_mut()
                .push_toast(ToastKind::Error, warning);
        }
        self.after();
    }

    fn tick_toast(&self) {
        let expired = self.state.borrow_mut().expire_toast(Instant::now());
        if expired {
            self.bump();
        }
    }

    pub fn apply_events(&self, events: Vec<gfs_runtime::AppEvent>) {
        self.state.borrow_mut().apply_events(events);
        self.after();
    }

    /// Runs `f` against the state machine, then applies its effects and
    /// notifies every binding.
    pub fn mutate<R>(&self, f: impl FnOnce(&mut AppState) -> R) -> R {
        let value = f(&mut self.state.borrow_mut());
        self.after();
        value
    }

    pub fn bump(&self) {
        self.revision
            .set(self.revision.get_untracked().wrapping_add(1));
    }

    fn after(&self) {
        let effects = self.state.borrow_mut().take_effects();
        for effect in effects {
            match effect {
                Effect::CopyText(text) => {
                    std::mem::drop(set_clipboard_text(text));
                }
                Effect::OpenUrl(url) => {
                    std::mem::drop(open_url(url));
                }
                Effect::FocusSearch => self.search_ref.focus(),
                Effect::FitColumn(key) => {
                    let width = fitted_width(&self.state.borrow(), &key);
                    self.state.borrow_mut().set_column_width(&key, width);
                    self.table_epoch
                        .set(self.table_epoch.get_untracked().wrapping_add(1));
                }
            }
        }
        if let Some(index) = self.state.borrow_mut().take_scroll_target() {
            self.table_ref.scroll_to_index(
                index as u32,
                nsh_core::geometry::percentage(0.),
                px(0.),
                false,
            );
        }
        let (scale, page, editing) = {
            let state = self.state.borrow();
            (
                state.settings.value.font_scale,
                state.page,
                state.editing_token.is_some(),
            )
        };
        if (self.scale.get_untracked() - scale).abs() > f32::EPSILON {
            self.scale.set(scale);
        }
        if self.page.get_untracked() != page {
            self.page.set(page);
        }
        if self.editing.get_untracked() != editing {
            self.editing.set(editing);
        }
        self.sync_details_width();
        self.bump();
    }

    pub fn set_viewport(&self, width: f32, height: f32) {
        let previous = self.viewport.get_untracked();
        if (previous.0 - width).abs() < 0.1 && (previous.1 - height).abs() < 0.1 {
            return;
        }
        self.viewport.set((width, height));
        let mut state = self.state.borrow_mut();
        // 窄窗口自动收成图标栏、宽窗口自动展开。桌面端在窄窗口改用底部导航
        // （外壳按 1080 切换），这里的折叠状态同时决定表格可用宽度。
        // 用户手动切换过侧边栏后不再自动改，防止和用户意图打架。
        if !self.nav_touched.get() {
            let expand = width >= crate::theme::RAIL_BREAKPOINT;
            if expand != state.nav_expanded {
                state.toggle_nav();
            }
        }
        let state_nav = if state.nav_expanded {
            crate::theme::NAV_WIDTH
        } else {
            crate::theme::NAV_RAIL
        };
        let actual_nav = if width >= crate::theme::RAIL_BREAKPOINT {
            if state.nav_expanded {
                crate::theme::RAIL_WIDTH
            } else {
                crate::theme::NAV_RAIL
            }
        } else {
            0.
        };
        state.set_viewport_width(width - actual_nav + state_nav);
        let shown = state.settings.value.details_shown;
        drop(state);
        if shown {
            let clamped = self
                .state
                .borrow()
                .clamp_details_width(self.details_width.get_untracked());
            self.details_width.set(clamped);
        }
        self.bump();
    }

    /// 侧边栏折叠/展开：记为手动操作，之后窗口缩放不再自动改变它。
    pub fn toggle_nav(&self) {
        self.nav_touched.set(true);
        self.mutate(|state| state.toggle_nav());
    }

    pub fn set_page(&self, page: Page) {
        self.mobile_detail.set(false);
        self.mutate(|state| state.set_page(page));
        self.start_page_enter();
    }

    /// Opens one repository's details on mobile: the page becomes a
    /// full-screen view above the bottom tabs.
    pub fn open_mobile_detail(&self, id: u64) {
        self.mutate(|state| state.show_detail(id));
        self.mobile_detail.set(true);
        self.start_page_enter();
    }

    pub fn close_mobile_detail(&self) {
        self.mobile_detail.set(false);
    }

    fn start_page_enter(&self) {
        if self.reduce_motion {
            self.enter_value.set(1.);
            return;
        }
        self.enter_value.set(0.);
        self.enter_value.timing(
            1.0,
            ENTER_DURATION * 1000.0,
            Easing::Bezier(0.33, 1.0, 0.68, 1.0),
        );
    }

    /// Shows or hides the details pane with the console's 200ms ease.
    ///
    /// The steps run in one task, each frame awaited from it: a timer started
    /// inside another timer's callback was not rescheduled, which left the
    /// pane at its old width after the toggle had already saved the new state
    /// (so clicking the toggle seemed to do nothing).
    pub fn animate_details(&self, target: f32) {
        let generation = self.details_generation.get().wrapping_add(1);
        self.details_generation.set(generation);
        let from = self.details_width.get_untracked();
        if self.reduce_motion || (from - target).abs() < 0.5 {
            self.details_width.set(target);
            self.details_anim.set(None);
            return;
        }
        self.details_anim.set(Some(target));
        let store = self.clone();
        let owner = self.owner;
        let handle = owner.run(|| {
            spawn(async move {
                let start = Instant::now();
                loop {
                    timer(Duration::from_millis(16)).await;
                    if store.details_generation.get() != generation {
                        return;
                    }
                    let t = (start.elapsed().as_secs_f32() / DETAILS_DURATION).min(1.);
                    store
                        .details_width
                        .set(from + (target - from) * ease_out(t));
                    if t >= 1. {
                        if store.details_generation.get() == generation {
                            store.details_anim.set(None);
                        }
                        return;
                    }
                }
            })
        });
        self.tasks.borrow_mut().push(handle);
    }

    pub fn toggle_details(&self) {
        // `after` follows `details_shown` into the pane width, so a row click
        // that opens the pane and this toggle share the same path.
        self.mutate(|state| state.toggle_details());
    }

    /// Follows what the state machine says about the pane: selecting a row
    /// opens it, clicking the selected row closes it, and the toolbar toggle
    /// flips it. Only width changes that no animation is already heading to
    /// start one, so a running 200ms transition is never restarted.
    fn sync_details_width(&self) {
        if self.mobile || self.details_dragging.get_untracked() {
            return;
        }
        let (shown, desired) = {
            let state = self.state.borrow();
            let shown = state.settings.value.details_shown;
            let desired = if shown {
                state.clamp_details_width(state.settings.value.details_width)
            } else {
                0.
            };
            (shown, desired)
        };
        // A row click toggles `details_shown` too (the state machine's
        // `select_detail`), and only the toolbar's toggle saves it itself.
        if self.last_details_shown.get() != shown {
            self.last_details_shown.set(shown);
            self.state.borrow().save_settings();
        }
        if self.details_anim.get() == Some(desired) {
            return;
        }
        if (self.details_width.get_untracked() - desired).abs() < 0.5 {
            return;
        }
        self.animate_details(desired);
    }

    pub fn begin_details_drag(&self, x: f32) {
        self.details_generation
            .set(self.details_generation.get().wrapping_add(1));
        self.details_anim.set(None);
        self.state.borrow_mut().begin_details_drag(x);
        self.details_dragging.set(true);
    }

    pub fn drag_details(&self, x: f32) {
        self.state.borrow_mut().drag_details(x);
        let width = self.state.borrow().settings.value.details_width;
        self.details_width.set(width);
        self.bump();
    }

    pub fn end_details_drag(&self) {
        self.details_dragging.set(false);
        self.mutate(|state| state.end_details_drag());
    }

    pub fn reset_details_width(&self) {
        self.details_generation
            .set(self.details_generation.get().wrapping_add(1));
        self.details_anim.set(None);
        self.mutate(|state| state.reset_details_width());
        self.details_width
            .set(self.state.borrow().settings.value.details_width);
    }

    pub fn set_theme(&self, preference: ThemePref) {
        self.mutate(|state| state.set_theme(preference));
        let store = self;
        let is_dark = resolve_dark(preference, store.system_dark);
        store.dark.set(is_dark);
        set_color_scheme(if is_dark {
            Appearance::Dark
        } else {
            Appearance::Light
        });
        store.bump();
    }

    pub fn toggle_theme(&self) {
        let next = if self.dark.get_untracked() {
            ThemePref::Light
        } else {
            ThemePref::Dark
        };
        self.set_theme(next);
    }

    pub fn set_skin(&self, skin: SkinPref) {
        self.mutate(|state| state.set_skin(skin.clone()));
        self.skin
            .set(self.state.borrow().settings.value.skin.clone());
        self.bump();
    }

    pub fn set_font_scale(&self, scale: f32) {
        self.mutate(|state| state.set_font_scale(scale));
        self.scale
            .set(self.state.borrow().settings.value.font_scale);
        self.bump();
    }

    pub fn set_concurrency(&self, amount: usize) {
        self.mutate(|state| state.set_concurrency(amount));
    }

    pub fn open_settings_picker(&self, picker: SettingsPicker) {
        self.settings_picker.set(Some(picker));
    }

    pub fn close_settings_picker(&self) {
        self.settings_picker.set(None);
    }

    pub fn set_query(&self, query: String) {
        self.mutate(|state| {
            state.query = query;
            state.query_changed();
        });
    }

    pub fn focus_search(&self) {
        self.mutate(|state| state.focus_search());
    }

    pub fn set_search_focused(&self, focused: bool) {
        self.search_focused.set(focused);
    }

    pub fn set_token_name_focused(&self, focused: bool) {
        self.token_name_focused.set(focused);
    }

    pub fn set_token_value_focused(&self, focused: bool) {
        self.token_value_focused.set(focused);
    }

    pub fn save_token(&self) {
        let name = self.token_name.get_untracked().trim().to_owned();
        let value = self.token_value.get_untracked().trim().to_owned();
        let saved = self.mutate(|state| state.save_token(name, value));
        if saved {
            self.token_name.set(String::new());
            self.token_value.set(String::new());
            self.editing.set(false);
            self.bump();
        }
    }

    pub fn edit_token(&self, id: &str) {
        let values = self.mutate(|state| state.edit_token(id));
        if let Some((name, value)) = values {
            self.token_name.set(name);
            self.token_value.set(value);
            self.editing.set(true);
            self.bump();
        }
    }

    pub fn cancel_edit_token(&self) {
        self.mutate(|state| state.cancel_edit_token());
        self.token_name.set(String::new());
        self.token_value.set(String::new());
        self.editing.set(false);
        self.bump();
    }

    pub fn select_all_visible(&self, checked: bool) {
        self.mutate(|state| state.select_all_visible(checked));
    }

    pub fn toggle_revealed_token(&self, id: &str) {
        self.mutate(|state| state.toggle_reveal_token(id));
    }

    pub fn activate_token(&self, id: &str) {
        self.mutate(|state| state.activate_token(id));
        self.bump();
    }

    pub fn fit_column(&self, key: &str) {
        let width = fitted_width(&self.state.borrow(), key);
        self.state.borrow_mut().set_column_width(key, width);
        self.table_epoch
            .set(self.table_epoch.get_untracked().wrapping_add(1));
        self.bump();
    }

    pub fn begin_column_resize(&self, key: &str, width: f32, start_x: f32) {
        self.column_start
            .set(Some((key.to_owned(), width, start_x)));
        self.column_drag.set(Some((key.to_owned(), width)));
    }

    pub fn drag_column_resize(&self, page_x: f32) {
        let Some((key, _)) = self.column_drag.get_untracked() else {
            return;
        };
        let Some((_, start_width, start_x)) = self.column_start.take() else {
            return;
        };
        self.column_start
            .set(Some((key.clone(), start_width, start_x)));
        let width = (start_width + page_x - start_x).max(40.);
        self.column_drag.set(Some((key, width)));
    }

    pub fn end_column_resize(&self) {
        if let Some((key, width)) = self.column_drag.get_untracked() {
            self.state.borrow_mut().set_column_width(&key, width);
            self.column_drag.set(None);
            self.column_start.set(None);
            self.table_epoch
                .set(self.table_epoch.get_untracked().wrapping_add(1));
            self.bump();
        }
    }

    pub fn begin_column_reorder(
        &self,
        from: usize,
        sort_key: Option<gfs_model::SortKey>,
        clicks: u32,
        page_x: f32,
        page_y: f32,
    ) {
        let movable = self
            .state
            .borrow()
            .columns()
            .get(from)
            .is_some_and(|column| column.movable);
        if !movable {
            return;
        }
        self.column_reorder.set(Some(ColumnReorder {
            from,
            gap: from,
            active: false,
            start_page_x: page_x,
            start_page_y: page_y,
            sort_key,
            sort_on_click: clicks == 1,
        }));
    }

    pub fn drag_column_reorder(&self, table_x: f32, page_x: f32, page_y: f32) {
        let Some(mut drag) = self.column_reorder.get_untracked() else {
            return;
        };
        let moved = (page_x - drag.start_page_x).abs() > COLUMN_DRAG_THRESHOLD
            || (page_y - drag.start_page_y).abs() > COLUMN_DRAG_THRESHOLD;
        if !drag.active && !moved {
            return;
        }
        drag.active = true;
        let columns = self.state.borrow().columns();
        let fixed: f32 = columns.iter().take(2).map(|column| column.width).sum();
        let widths: Vec<f32> = columns.iter().skip(2).map(|column| column.width).collect();
        drag.gap = column_drop_gap(&widths, table_x + self.table_offset.get_untracked() - fixed);
        self.column_reorder.set(Some(drag));
    }

    pub fn end_column_reorder(&self) {
        let Some(drag) = self.column_reorder.get_untracked() else {
            return;
        };
        self.column_reorder.set(None);
        if drag.active {
            let Some(to) = column_reorder_target(drag.from - 2, drag.gap).map(|target| target + 2)
            else {
                return;
            };
            if to != drag.from {
                self.state.borrow_mut().move_column(drag.from, to);
                self.table_epoch
                    .set(self.table_epoch.get_untracked().wrapping_add(1));
                self.bump();
            }
            return;
        }
        if drag.sort_on_click
            && let Some(sort_key) = drag.sort_key
        {
            self.mutate(|state| {
                let descending = if state.sort.key == sort_key {
                    !state.sort.descending
                } else {
                    false
                };
                state.set_sort(sort_key, descending);
            });
        }
    }

    pub fn take_row_click_suppressed(&self) -> bool {
        self.suppress_row_click.replace(false)
    }

    pub fn scroll_table_x(&self, delta: f32) {
        let max = self.max_table_offset();
        let next = (self.table_offset.get_untracked() + delta).clamp(0., max);
        if (next - self.table_offset.get_untracked()).abs() > 0.1 {
            self.table_offset.set(next);
        }
    }

    pub fn set_table_offset(&self, offset: f32) {
        self.table_offset
            .set(offset.clamp(0., self.max_table_offset()));
    }

    pub fn max_table_offset(&self) -> f32 {
        let state = self.state.borrow();
        let total: f32 = state.columns().iter().map(|column| column.width).sum();
        (total - state.table_width).max(0.)
    }

    pub fn handle_key(&self, event: &KeyEvent) -> bool {
        let key = normalize_key(event.key.as_str());
        if key == "escape" && self.settings_picker.get_untracked().is_some() {
            self.settings_picker.set(None);
            return true;
        }
        let typing = self.search_focused.get_untracked()
            || self.token_name_focused.get_untracked()
            || self.token_value_focused.get_untracked();
        let handled = self.state.borrow_mut().handle_key(
            &key,
            KeyMods {
                control: event.modifiers.ctrl,
                shift: event.modifiers.shift,
                alt: event.modifiers.alt,
            },
            typing,
        );
        if handled {
            self.after();
        }
        handled
    }

    pub fn window_setup(&self) -> WindowSetup {
        let saved = if self.mobile {
            None
        } else {
            self.state.borrow().settings.value.window
        };
        let (width, height) = saved
            .map(|saved| (saved.width.max(980.), saved.height.max(640.)))
            .unwrap_or((1180., 760.));
        let position = match saved {
            Some(saved) => WindowPosition::At(point(px(saved.x), px(saved.y))),
            None => WindowPosition::Center,
        };
        let mode = if saved.is_some_and(|saved| saved.maximized) {
            WindowMode::Maximized
        } else {
            WindowMode::Normal
        };
        let mut attributes = WindowAttributes::default();
        attributes.title = Some("GitHub Fork 同步".to_owned());
        if nsh_core::element::is_desktop() {
            attributes.min_size = Some(Some(size(px(980.), px(640.))));
            let mut title_bar = TitleBarOptions::default();
            title_bar.style = TitleBarStyle::Hidden;
            // 自绘标题条 48px；系统窗口按钮在整条高度内垂直居中，与右侧图标对齐。
            title_bar.height = Some(px(crate::theme::TITLEBAR_HEIGHT));
            attributes.title_bar = Some(title_bar);
        }
        WindowSetup {
            size: size(px(width), px(height)),
            position,
            mode,
            attributes,
        }
    }

    /// Watches the window's placement and saves it after 400ms of quiet,
    /// like the GPUI app's `save_window_bounds`.
    pub fn window_state_changed(&self, window: &WindowState) {
        if self.mobile || window.minimized {
            return;
        }
        let saved = SavedWindow {
            x: window.bounds.origin.x.0,
            y: window.bounds.origin.y.0,
            // The content size: `default_size` opens a content box, so an
            // outer-frame size would grow the window by its frame each run.
            width: window.content_bounds.size.width.0,
            height: window.content_bounds.size.height.0,
            maximized: window.mode == WindowMode::Maximized,
        };
        if self.last_window.get() == Some(saved) {
            return;
        }
        self.last_window.set(Some(saved));
        self.state.borrow_mut().set_window_bounds(saved);
        let generation = self.save_generation.get().wrapping_add(1);
        self.save_generation.set(generation);
        let store = self.clone();
        let owner = self.owner;
        let handle = owner.run(|| {
            set_timeout(SAVE_DELAY, move || {
                if store.save_generation.get() == generation {
                    let _ = store.state.borrow().settings.save();
                }
            })
        });
        self.tasks.borrow_mut().push(handle);
    }

    pub fn request_confirm_sync(&self) {
        self.mutate(|state| state.request_sync());
    }

    pub fn confirm_dialog(&self) {
        self.mutate(|state| state.confirm_dialog());
    }

    pub fn close_dialog(&self) {
        self.mutate(|state| state.close_dialog());
    }

    pub fn open_delete_token(&self, id: &str) {
        self.mutate(|state| state.open_delete_token(id));
    }

    pub fn close_table_menu(&self) {
        if self.state.borrow().table_menu.is_some() {
            self.mutate(|state| state.close_table_menu());
        }
    }

    pub fn table_menu_click(&self, index: usize, sub: bool) {
        let column_action = {
            let state = self.state.borrow();
            let Some(menu) = state.table_menu.as_ref() else {
                return;
            };
            let item = if sub {
                menu.open_sub
                    .and_then(|open| menu.items.get(open))
                    .and_then(|parent| parent.children.get(index))
            } else {
                menu.items.get(index)
            };
            item.and_then(|item| item.action.as_ref())
                .is_some_and(|action| {
                    matches!(
                        action,
                        gfs_state::TableMenuAction::ToggleColumn(_)
                            | gfs_state::TableMenuAction::FitColumn(_)
                            | gfs_state::TableMenuAction::SetAutoWidth(_)
                            | gfs_state::TableMenuAction::ToggleFullWidth
                            | gfs_state::TableMenuAction::ResetColumns
                    )
                })
        };
        self.mutate(|state| state.table_menu_click(index, sub));
        if column_action {
            self.table_epoch
                .set(self.table_epoch.get_untracked().wrapping_add(1));
            self.bump();
        }
    }

    pub fn open_repo_header_menu(&self, key: &str, x: f32, y: f32) {
        self.column_reorder.set(None);
        self.mutate(|state| state.open_repo_header_menu(key, x, y));
    }

    pub fn open_repo_row_menu(&self, row: usize, column: Option<String>, x: f32, y: f32) {
        self.mutate(|state| state.open_repo_row_menu(row, column, x, y));
    }
}

fn resolve_dark(preference: ThemePref, system_dark: bool) -> bool {
    match preference {
        ThemePref::Dark => true,
        ThemePref::Light => false,
        ThemePref::System => system_dark,
    }
}

fn cli_theme() -> Option<ThemePref> {
    let args: Vec<String> = std::env::args().collect();
    let index = args.iter().position(|arg| arg == "--theme")?;
    match args.get(index + 1).map(String::as_str) {
        Some("dark") => Some(ThemePref::Dark),
        Some("light") => Some(ThemePref::Light),
        _ => None,
    }
}

fn cli_page(default: Page) -> Page {
    let args: Vec<String> = std::env::args().collect();
    let Some(index) = args.iter().position(|arg| arg == "--page") else {
        return default;
    };
    match args.get(index + 1).map(String::as_str) {
        Some("tokens") => Page::Tokens,
        Some("settings") => Page::Settings,
        Some("repos") => Page::Repos,
        _ => default,
    }
}

fn normalize_key(key: &str) -> String {
    match key {
        "ArrowUp" => "up".into(),
        "ArrowDown" => "down".into(),
        "ArrowLeft" => "left".into(),
        "ArrowRight" => "right".into(),
        "Home" => "home".into(),
        "End" => "end".into(),
        "PageUp" => "pageup".into(),
        "PageDown" => "pagedown".into(),
        "Escape" => "escape".into(),
        "Enter" => "enter".into(),
        " " | "Space" => "space".into(),
        other => other.to_lowercase(),
    }
}

fn ease_out(t: f32) -> f32 {
    // Fluent's decelerate curve: 1 - (1 - t)^3 is close and monotonic.
    1. - (1. - t).powi(3)
}

fn column_drop_gap(widths: &[f32], x: f32) -> usize {
    let mut edge = 0.;
    for (index, width) in widths.iter().enumerate() {
        if x < edge + width / 2. {
            return index;
        }
        edge += width;
    }
    widths.len()
}

pub(crate) fn column_reorder_target(from: usize, gap: usize) -> Option<usize> {
    if gap == from || gap == from + 1 {
        None
    } else if from < gap {
        Some(gap - 1)
    } else {
        Some(gap)
    }
}

/// Measured column width for the header's "fit" action.
fn fitted_width(state: &AppState, key: &str) -> f32 {
    use gfs_state::state_table::{column_label, sort_key_for};
    let scale = state.settings.value.font_scale;
    let measure = |text: &str, size: f32| {
        if text.is_empty() {
            return 0.;
        }
        // The same font the table draws with, at the current scale.
        nsh_core::element::text_metrics(&format!("{}px \"{}\"", size * scale, SANS), text)
            .width
            .0
    };
    let mut width = measure(column_label(key), 12.);
    if sort_key_for(key).is_some() {
        width += 14.;
    }
    let summary = match key {
        "name" => Some(state.table.name_summary.as_ref()),
        "status" => Some(state.table.behind_summary.as_ref()),
        "updated" => Some(state.table.updated_summary.as_ref()),
        _ => None,
    };
    if let Some(summary) = summary {
        width = width.max(measure(summary, 15.));
    }
    let mut widest: f32 = 0.;
    for cells in state.table.cells.iter() {
        let cell = match key {
            "name" => 16. + 8. + measure(&cells.name, 13.) + 6. + measure(&cells.owner, 12.),
            "status" => 7. + 7. + measure(&cells.status_text, 12.),
            "updated" => measure(&cells.updated, 12.),
            "description" => measure(cells.description.as_deref().unwrap_or("—"), 12.),
            "homepage" => measure(
                cells
                    .homepage
                    .as_ref()
                    .map(|(label, _)| label.as_ref())
                    .unwrap_or("—"),
                12.,
            ),
            _ => 0.,
        };
        widest = widest.max(cell);
    }
    (width.max(widest) + 2.).ceil() + 20.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keyboard_names_are_normalized_for_the_state_machine() {
        assert_eq!(normalize_key("ArrowUp"), "up");
        assert_eq!(normalize_key("PageDown"), "pagedown");
        assert_eq!(normalize_key("Escape"), "escape");
        assert_eq!(normalize_key(" "), "space");
        assert_eq!(normalize_key("F"), "f");
    }

    #[test]
    fn system_theme_resolves_from_the_recorded_system_appearance() {
        assert!(resolve_dark(ThemePref::System, true));
        assert!(!resolve_dark(ThemePref::System, false));
        assert!(resolve_dark(ThemePref::Dark, false));
        assert!(!resolve_dark(ThemePref::Light, true));
    }

    #[test]
    fn drag_position_maps_to_the_column_insertion_gap() {
        let widths = [100., 100., 100.];

        assert_eq!(column_drop_gap(&widths, 160.), 2);
        assert_eq!(column_drop_gap(&widths, 260.), 3);
    }

    #[test]
    fn dropping_in_the_original_slot_is_a_noop() {
        assert_eq!(column_reorder_target(0, 1), None);
        assert_eq!(column_reorder_target(1, 1), None);
    }

    #[test]
    fn moving_across_a_midpoint_targets_the_next_column() {
        assert_eq!(column_reorder_target(0, 2), Some(1));
        assert_eq!(column_reorder_target(1, 3), Some(2));
    }
}
