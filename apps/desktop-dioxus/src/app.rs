use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};

use async_channel::Receiver;
use dioxus_native::prelude::*;
use dioxus_native::winit::{
    event::{ElementState, MouseScrollDelta, WindowEvent},
    keyboard::{Key, ModifiersState, NamedKey},
    raw_window_handle::RawWindowHandle,
    window::Window,
};
use dioxus_native::{use_raw_window_handle, use_window, use_window_event};
use gfs_runtime::{AppEvent, AppRuntime};
use gfs_settings::{Page, SavedWindow, SettingsStore, ThemePref};
use gfs_state::{AppState, Effect, KeyMods, ToastKind};
use gfs_vault::VaultStore;

use crate::{
    platform::{self, Platform},
    theme::{self, ThemeState},
    ui::{
        dialogs::Dialogs, nav::Nav, repo_page::RepoPage, settings_page::SettingsPage,
        statusbar::StatusBar, table_menu::TableMenu, titlebar::TitleBar, toasts::Toasts,
        tokens_page::TokensPage,
    },
};

#[derive(Clone)]
pub struct Boot {
    pub state: Rc<RefCell<AppState>>,
    pub pump_rx: Receiver<AppEvent>,
    pub system_dark: bool,
}

#[derive(Clone)]
pub struct ColumnDrag {
    pub key: String,
    pub from: usize,
    pub start_x: f32,
    pub active: bool,
}

#[derive(Clone)]
pub struct TooltipState {
    pub text: String,
    pub since: Instant,
}

#[derive(Clone)]
pub struct AppModel {
    pub state: Rc<RefCell<AppState>>,
    pub revision: Signal<u64>,
    pub search_focus: Signal<u64>,
    pub table_scroll: Signal<f32>,
    pub table_h_scroll: Signal<f32>,
    pub scroll_target: Signal<f32>,
    pub h_scroll_target: Signal<f32>,
    pub table_height: Signal<f32>,
    pub typing: Signal<bool>,
    pub maximized: Signal<bool>,
    pub viewport_width: Signal<f32>,
    pub viewport_height: Signal<f32>,
    pub frame: Signal<u64>,
    pub anim_until: Signal<Option<Instant>>,
    pub page_start: Signal<Instant>,
    pub last_page: Signal<Page>,
    pub column_drag: Signal<Option<ColumnDrag>>,
    pub suppress_sort: Signal<bool>,
    pub tooltip: Signal<Option<TooltipState>>,
    pub pointer: Signal<(f32, f32)>,
    pub reduce_motion: bool,
    pub platform: Platform,
    pub mica: bool,
    pub system_dark: bool,
}

impl AppModel {
    pub fn theme(&self) -> ThemeState {
        let state = self.state.borrow();
        let dark = theme::resolve_dark(state.settings.value.theme, self.system_dark);
        ThemeState::new(dark, state.settings.value.font_scale)
    }

    pub fn update(&self, f: impl FnOnce(&mut AppState)) {
        {
            let mut state = self.state.borrow_mut();
            f(&mut state);
        }
        self.after();
    }

    pub fn after(&self) {
        let mut revision = self.revision;
        revision.set((revision)().wrapping_add(1));
        self.flush_effects();
        self.sync_scroll_target();
    }

    /// 键盘上下移动详情行时，`gfs-state` 会把目标行放进 scroll_to_row；
    /// 这里只在目标超出视口时滚动，避免每次移动都跳动。
    fn sync_scroll_target(&self) {
        let target = self.state.borrow_mut().take_scroll_target();
        let Some(index) = target else {
            return;
        };
        let row_height = 30.0;
        let height = (self.table_height)().max(120.0);
        let rows = self.state.borrow().table.cells.len();
        let max = (rows as f32 * row_height - height).max(0.0);
        let top = index as f32 * row_height;
        let current = (self.table_scroll)();
        if top < current || top + row_height > current + height {
            let desired = top.clamp(0.0, max);
            let mut scroll = self.table_scroll;
            scroll.set(desired);
            let mut animated = self.scroll_target;
            animated.set(desired);
        }
    }

    pub fn flush_effects(&self) {
        let effects = {
            let mut state = self.state.borrow_mut();
            state.take_effects()
        };
        for effect in effects {
            match effect {
                Effect::OpenUrl(url) => {
                    if let Err(error) = webbrowser::open(&url) {
                        log::warn!("open url failed: {error}");
                    }
                }
                Effect::CopyText(text) => {
                    if let Ok(mut clipboard) = arboard::Clipboard::new() {
                        let _ = clipboard.set_text(text);
                    }
                }
                Effect::FocusSearch => {
                    let mut focus = self.search_focus;
                    focus.set((focus)().wrapping_add(1));
                }
                Effect::FitColumn(key) => {
                    let width = {
                        let state = self.state.borrow();
                        fit_column_width(&state, &key)
                    };
                    {
                        let mut state = self.state.borrow_mut();
                        state.set_column_width(&key, width);
                    }
                    let mut revision = self.revision;
                    revision.set((revision)().wrapping_add(1));
                }
            }
        }
    }

    pub fn typing(&self) -> bool {
        (self.typing)()
    }

    pub fn is_maximized(&self) -> bool {
        (self.maximized)()
    }

    pub fn start_animation(&self, milliseconds: u64) {
        if self.reduce_motion {
            return;
        }
        let candidate = Instant::now() + Duration::from_millis(milliseconds);
        let current = (self.anim_until)();
        if current.is_none_or(|until| until < candidate) {
            let mut until = self.anim_until;
            until.set(Some(candidate));
        }
    }

    pub fn set_tooltip(&self, text: String) {
        let mut tooltip = self.tooltip;
        tooltip.set(Some(TooltipState {
            text,
            since: Instant::now(),
        }));
        self.start_animation(500);
    }

    pub fn clear_tooltip(&self) {
        let mut tooltip = self.tooltip;
        tooltip.set(None);
    }
}

/// 字体栈不可用时的启发式回退（ASCII 0.56em / 全角 1em）。
fn approx_text_width(text: &str, size: f32) -> f32 {
    text.chars()
        .map(|ch| if ch.is_ascii() { size * 0.56 } else { size })
        .sum()
}

/// 优先用与 Blitz 同源的 parley 字体栈测量，失败时退回启发式。
fn measured_text_width(text: &str, size: f32) -> f32 {
    crate::text_measure::text_width(text, size).unwrap_or_else(|| approx_text_width(text, size))
}

pub(crate) fn fit_column_width(state: &AppState, key: &str) -> f32 {
    let columns = state.columns();
    let Some(column) = columns.iter().find(|column| column.key == key) else {
        return 100.0;
    };
    let mut width = measured_text_width(column.label, 12.0) + 14.0;
    match key {
        "name" => {
            width = width.max(measured_text_width(state.table.name_summary.as_ref(), 15.0));
        }
        "status" => {
            width = width.max(measured_text_width(
                state.table.behind_summary.as_ref(),
                15.0,
            ));
        }
        "updated" => {
            width = width.max(measured_text_width(
                state.table.updated_summary.as_ref(),
                15.0,
            ));
        }
        _ => {}
    }
    for cell in state.table.cells.iter() {
        let content = match key {
            "name" => {
                16.0 + 8.0
                    + measured_text_width(cell.name.as_ref(), 13.0)
                    + 6.0
                    + measured_text_width(cell.owner.as_ref(), 12.0)
            }
            "status" => 7.0 + 7.0 + measured_text_width(cell.status_text.as_ref(), 12.0),
            "updated" => measured_text_width(cell.updated.as_ref(), 12.0),
            "description" => measured_text_width(cell.description.as_deref().unwrap_or("—"), 12.0),
            "homepage" => measured_text_width(
                cell.homepage
                    .as_ref()
                    .map(|(label, _)| label.as_ref())
                    .unwrap_or("—"),
                12.0,
            ),
            _ => 0.0,
        };
        width = width.max(content);
    }
    (width + 20.0).clamp(column.min_width, column.max_width)
}

fn build_boot() -> Boot {
    let _ = gfs_settings::logger::init();
    let (mut settings, settings_warning) = SettingsStore::load();
    let (vault, vault_warning) = VaultStore::new().load();
    let args: Vec<String> = std::env::args().collect();

    if let Some(index) = args.iter().position(|arg| arg == "--theme")
        && let Some(value) = args.get(index + 1)
    {
        settings.value.theme = match value.as_str() {
            "dark" => ThemePref::Dark,
            "light" => ThemePref::Light,
            _ => settings.value.theme,
        };
    }

    let page = args
        .iter()
        .position(|arg| arg == "--page")
        .and_then(|index| args.get(index + 1))
        .map(|value| match value.as_str() {
            "tokens" => Page::Tokens,
            "settings" => Page::Settings,
            _ => Page::Repos,
        })
        .unwrap_or(settings.value.start_page);

    let (runtime, rx) = match AppRuntime::new() {
        Ok(value) => value,
        Err(error) => {
            eprintln!("failed to create runtime: {error:#}");
            std::process::exit(1);
        }
    };
    let pump_rx = rx.clone();
    let mut state = AppState::new(settings, vault, VaultStore::new(), runtime, rx, page);

    let fixture = args.iter().any(|arg| arg == "--fixture");
    if fixture {
        state.install_fixture();
    } else if state.active_token().is_some() {
        state.load_repos();
    }

    if let Some(warning) = settings_warning {
        state.push_toast(ToastKind::Error, warning);
    }
    if let Some(warning) = vault_warning {
        state.push_toast(ToastKind::Error, warning);
    }

    Boot {
        state: Rc::new(RefCell::new(state)),
        pump_rx,
        system_dark: platform::system_dark(),
    }
}

#[component]
pub fn App() -> Element {
    let boot = use_hook(build_boot);
    let mut revision = use_signal(|| 0u64);
    let search_focus = use_signal(|| 0u64);
    let table_scroll = use_signal(|| 0f32);
    let table_h_scroll = use_signal(|| 0f32);
    let scroll_target = use_signal(|| 0f32);
    let h_scroll_target = use_signal(|| 0f32);
    let table_height = use_signal(|| 420f32);
    let typing = use_signal(|| false);
    let maximized = use_signal(|| false);
    let viewport_width = use_signal(|| 1180f32);
    let viewport_height = use_signal(|| 760f32);
    let frame = use_signal(|| 0u64);
    let anim_until = use_signal(|| None::<Instant>);
    let page_start = use_signal(Instant::now);
    let last_page = use_signal(|| Page::Repos);
    let column_drag = use_signal(|| None::<ColumnDrag>);
    let suppress_sort = use_signal(|| false);
    let tooltip = use_signal(|| None::<TooltipState>);
    let pointer = use_signal(|| (0f32, 0f32));

    let raw = use_raw_window_handle();
    let hwnd = match raw {
        RawWindowHandle::Win32(handle) => handle.hwnd.get(),
        _ => 0,
    };
    let platform = use_context_provider(|| Platform { hwnd });
    let mica = gfs_platform::supports_mica();
    let reduce_motion = platform::reduce_motion();
    platform::set_app_user_model_id();
    use_hook(|| platform.install_resize());

    let state = boot.state.clone();
    let pump_rx = boot.pump_rx.clone();
    let model = use_context_provider(|| AppModel {
        state: state.clone(),
        revision,
        search_focus,
        table_scroll,
        table_h_scroll,
        scroll_target,
        h_scroll_target,
        table_height,
        typing,
        maximized,
        viewport_width,
        viewport_height,
        frame,
        anim_until,
        page_start,
        last_page,
        column_drag,
        suppress_sort,
        tooltip,
        pointer,
        reduce_motion,
        platform,
        mica,
        system_dark: boot.system_dark,
    });

    // 根组件订阅状态机 revision；任何命令/事件批次之后整棵树重绘。
    // 表格只渲染可见行，后续可把订阅下放到更细的组件。
    let _revision = (model.revision)();

    // 事件泵：批量取出网络事件后再统一 bump revision，避免 500 行状态更新
    // 逐条触发整页重绘。Dioxus 自身会按帧合并渲染。
    {
        let state = state.clone();
        use_future(move || {
            let rx = pump_rx.clone();
            let state = state.clone();
            async move {
                let mut revision = revision;
                while let Ok(first) = rx.recv().await {
                    let mut batch = vec![first];
                    while let Ok(next) = rx.try_recv() {
                        batch.push(next);
                    }
                    {
                        let mut state = state.borrow_mut();
                        state.apply_events(batch);
                    }
                    revision.set((revision)().wrapping_add(1));
                }
            }
        });
    }

    // Toast 单槽 5s 到期；只在到期时 bump revision，空闲时保持零重绘。
    {
        let state = state.clone();
        use_future(move || {
            let state = state.clone();
            async move {
                let mut revision = revision;
                loop {
                    futures_timer::Delay::new(Duration::from_millis(200)).await;
                    let expired = {
                        let mut state = state.borrow_mut();
                        if state
                            .toast
                            .as_ref()
                            .is_some_and(|toast| Instant::now() >= toast.deadline)
                        {
                            state.toast = None;
                            true
                        } else {
                            false
                        }
                    };
                    if expired {
                        revision.set((revision)().wrapping_add(1));
                    }
                }
            }
        });
    }

    let window: Arc<dyn Window> = use_window();
    let frame_active = use_hook(|| Arc::new(AtomicBool::new(true)));
    {
        // 16ms 帧时钟：仅在忙碌/动画窗口内 bump frame 并请求重绘；
        // 空闲时只做一次轻量检查，不产生重绘。
        let model_anim = model.clone();
        let active = frame_active.clone();
        use_future(move || {
            let model = model_anim.clone();
            let active = active.clone();
            async move {
                let mut frame_signal = frame;
                let mut toast_tick = Instant::now();
                loop {
                    futures_timer::Delay::new(Duration::from_millis(16)).await;
                    let (toast, busy) = {
                        let state = model.state.borrow();
                        (
                            state.toast.is_some(),
                            state.loading
                                || state.checking
                                || state.syncing
                                || state.progress.is_some(),
                        )
                    };
                    let animating =
                        (model.anim_until)().is_some_and(|until| Instant::now() < until);
                    if busy || animating {
                        active.store(true, Ordering::Relaxed);
                        // 滚轮滑行：按 0.3 系数逼近目标，约 6–12 帧收敛。
                        let v_target = (model.scroll_target)();
                        let v_current = (model.table_scroll)();
                        if (v_target - v_current).abs() > 0.5 {
                            let mut value = model.table_scroll;
                            value.set(v_current + (v_target - v_current) * 0.3);
                        } else if (v_target - v_current).abs() > f32::EPSILON {
                            let mut value = model.table_scroll;
                            value.set(v_target);
                        }
                        let h_target = (model.h_scroll_target)();
                        let h_current = (model.table_h_scroll)();
                        if (h_target - h_current).abs() > 0.5 {
                            let mut value = model.table_h_scroll;
                            value.set(h_current + (h_target - h_current) * 0.3);
                        } else if (h_target - h_current).abs() > f32::EPSILON {
                            let mut value = model.table_h_scroll;
                            value.set(h_target);
                        }
                        frame_signal.set((frame_signal)().wrapping_add(1));
                    } else if toast {
                        active.store(true, Ordering::Relaxed);
                        // Toast 静态展示，不需要 60fps 整页重绘；4fps 足够
                        // 驱动 5s 到期与剩余时间渲染。
                        if toast_tick.elapsed() >= Duration::from_millis(250) {
                            toast_tick = Instant::now();
                            frame_signal.set((frame_signal)().wrapping_add(1));
                        }
                    } else {
                        active.store(false, Ordering::Relaxed);
                        let v_target = (model.scroll_target)();
                        if ((model.table_scroll)() - v_target).abs() > f32::EPSILON {
                            let mut value = model.table_scroll;
                            value.set(v_target);
                        }
                        let h_target = (model.h_scroll_target)();
                        if ((model.table_h_scroll)() - h_target).abs() > f32::EPSILON {
                            let mut value = model.table_h_scroll;
                            value.set(h_target);
                        }
                        if (model.anim_until)().is_some() {
                            let mut anim_until = model.anim_until;
                            anim_until.set(None);
                        }
                    }
                }
            }
        });
    }
    {
        // Dioxus Native 的异步任务依赖事件循环轮询；空闲时没有窗口事件就不会
        // 推进 toast 定时器/网络事件泵。这里用按需 request_redraw 驱动：
        // 仅在 Toast、加载、检查、同步、动画期间活跃，空闲时停止。
        let window = window.clone();
        let active = frame_active.clone();
        use_hook(move || {
            std::thread::spawn(move || {
                loop {
                    if active.load(Ordering::Relaxed) {
                        window.request_redraw();
                        std::thread::sleep(Duration::from_millis(8));
                    } else {
                        std::thread::sleep(Duration::from_millis(50));
                    }
                }
            });
        });
    }
    let modifiers = use_hook(|| Rc::new(Cell::new(ModifiersState::empty())));
    let cursor = use_hook(|| Rc::new(Cell::new((0.0f64, 0.0f64))));
    {
        let mut model = model.clone();
        let modifiers = modifiers.clone();
        let cursor = cursor.clone();
        let window = window.clone();
        use_window_event(move |event, _| {
            let platform = model.platform;
            match event {
                WindowEvent::ModifiersChanged(next) => {
                    modifiers.set(next.state());
                }
                WindowEvent::KeyboardInput { event, .. } => {
                    if event.state != ElementState::Pressed {
                        return;
                    }
                    let Some(key) = map_key(&event.logical_key) else {
                        return;
                    };
                    crate::stats::input();
                    let state = modifiers.get();
                    let key_mods = KeyMods {
                        control: state.control_key(),
                        shift: state.shift_key(),
                        alt: state.alt_key(),
                    };
                    let typing = model.typing();
                    model.update(|app| {
                        app.handle_key(&key, key_mods, typing);
                    });
                }
                WindowEvent::SurfaceResized(size) => {
                    let scale = window.scale_factor() as f32;
                    let width = size.width as f32 / scale;
                    let height = size.height as f32 / scale;
                    // 表格正文高度 = 窗口高 - 标题栏/状态栏/页面内边距/页头/指标带/工具栏/表头。
                    // 状态栏随字号缩放，不能再用固定的 337px 魔法数。
                    let font_scale = model.theme().scale_ratio();
                    let chrome = gfs_state::layout::TITLEBAR_HEIGHT
                        + gfs_state::layout::status_bar_height(font_scale)
                        + 2. * gfs_state::layout::PAGE_PADDING
                        + 32.
                        + gfs_state::layout::METRICS_HEIGHT
                        + 24.
                        + gfs_state::layout::TOOLBAR_HEIGHT
                        + gfs_state::layout::HEADER_HEIGHT;
                    model.viewport_width.set(width);
                    model.viewport_height.set(height);
                    model.table_height.set((height - chrome).max(120.0));
                    let maximized = platform.is_maximized();
                    model.maximized.set(maximized);
                    let bounds = platform.window_rect().map(|(x, y, w, h)| SavedWindow {
                        x: x / scale,
                        y: y / scale,
                        width: w / scale,
                        height: h / scale,
                        maximized,
                    });
                    model.update(|app| {
                        app.set_viewport_width(width);
                        if let Some(bounds) = bounds {
                            app.set_window_bounds(bounds);
                        }
                    });
                }
                WindowEvent::CloseRequested => {
                    model.update(|app| app.save_settings());
                }
                WindowEvent::RedrawRequested => {
                    let expired = {
                        let mut state = model.state.borrow_mut();
                        state.expire_toast(Instant::now())
                    };
                    if expired {
                        model.after();
                    }
                }
                WindowEvent::PointerMoved { position, .. } => {
                    cursor.set((position.x, position.y));
                    let scale = window.scale_factor() as f64;
                    let x = position.x / scale;
                    if let Some(mut drag) = (model.column_drag)() {
                        if !drag.active && (x as f32 - drag.start_x).abs() > 6.0 {
                            drag.active = true;
                            let mut signal = model.column_drag;
                            signal.set(Some(drag));
                        }
                    }
                }
                WindowEvent::PointerButton {
                    state: ElementState::Released,
                    position,
                    ..
                } => {
                    crate::stats::input();
                    if let Some(drag) = (model.column_drag)() {
                        let mut signal = model.column_drag;
                        signal.set(None);
                        if drag.active {
                            let scale = window.scale_factor() as f64;
                            let x = (position.x / scale) as f32;
                            let column_count = model.state.borrow().columns().len();
                            let max_index = column_count.saturating_sub(1);
                            if max_index < 2 {
                                return;
                            }
                            let target = (drag.from as f32 + ((x - drag.start_x) / 100.0).round())
                                .clamp(2.0, max_index as f32)
                                as usize;
                            if target != drag.from {
                                let from = drag.from;
                                model.update(|app| app.move_column(from, target));
                            }
                            let mut suppress = model.suppress_sort;
                            suppress.set(true);
                        }
                    }
                }
                WindowEvent::MouseWheel { delta, .. } => {
                    crate::stats::input();
                    let scale = window.scale_factor() as f64;
                    let (cx, cy) = cursor.get();
                    let (cx, cy) = (cx / scale, cy / scale);
                    let (nav, table_width, table_height, rows, columns) = {
                        let state = model.state.borrow();
                        (
                            if state.nav_expanded { 184.0f64 } else { 48.0 },
                            state.table_width as f64,
                            (model.table_height)() as f64,
                            state.view.len() as f64,
                            state.columns(),
                        )
                    };
                    let left = nav + 12.0;
                    let top = 294.0;
                    let right = left + table_width;
                    let bottom = top + table_height;
                    if cx < left || cx > right || cy < top || cy > bottom {
                        return;
                    }
                    let fixed_width: f64 = columns
                        .iter()
                        .filter(|column| column.fixed_left)
                        .map(|column| column.width as f64)
                        .sum();
                    let non_fixed: f64 = columns
                        .iter()
                        .filter(|column| !column.fixed_left)
                        .map(|column| column.width as f64)
                        .sum();
                    let max_v = (rows * 30.0 - table_height).max(0.0);
                    let scrollbar = if max_v > 0.0 { 10.0 } else { 0.0 };
                    let max_h = (non_fixed - (table_width - fixed_width - scrollbar)).max(0.0);
                    let (dx, dy) = match delta {
                        MouseScrollDelta::LineDelta(x, y) => {
                            (*x as f64 * (100.0 / 3.0), *y as f64 * (100.0 / 3.0))
                        }
                        MouseScrollDelta::PixelDelta(position) => (position.x, position.y),
                        _ => (0.0, 0.0),
                    };
                    let shift = modifiers.get().shift_key();
                    if shift || dx.abs() > dy.abs() {
                        let mut signal = model.h_scroll_target;
                        signal.set(((signal)() as f64 - dx.max(dy)).clamp(0.0, max_h) as f32);
                    } else {
                        let mut signal = model.scroll_target;
                        signal.set(((signal)() as f64 - dy).clamp(0.0, max_v) as f32);
                    }
                    model.start_animation(200);
                }
                WindowEvent::Moved(position) => {
                    let scale = window.scale_factor() as f32;
                    let (width, height) = platform.client_size();
                    model.update(|app| {
                        app.set_window_bounds(SavedWindow {
                            x: position.x as f32 / scale,
                            y: position.y as f32 / scale,
                            width: width / scale,
                            height: height / scale,
                            maximized: platform.is_maximized(),
                        });
                    });
                }
                _ => {}
            }
        });
    }

    let theme = model.theme();
    let css = theme::global_css(&theme);
    let model_effect = model.clone();
    let mica_for_effect = mica;
    use_effect(move || {
        let _ = (model_effect.revision)();
        let theme = model_effect.theme();
        let _ = model_effect.platform.configure(theme.dark, mica_for_effect);
        let state = model_effect.state.borrow();
        let busy = state.toast.is_some()
            || state.loading
            || state.checking
            || state.syncing
            || state.progress.is_some();
        drop(state);
        let animating = (model_effect.anim_until)().is_some_and(|until| Instant::now() < until);
        let tooltip_pending = (model_effect.tooltip)()
            .is_some_and(|tooltip| tooltip.since.elapsed() < Duration::from_millis(500));
        frame_active.store(busy || animating || tooltip_pending, Ordering::Relaxed);
    });

    let mut pointer_sig = pointer;
    rsx! {
        style { "{css}" }
        div {
            class: "root",
            onmousemove: move |event| {
                let point = event.client_coordinates();
                let mut pointer = pointer_sig;
                pointer.set((point.x as f32, point.y as f32));
            },
            TitleBar {}
            div { style: "display:flex;flex:1;min-height:0;min-width:0;",
                Nav {}
                div { style: "display:flex;flex-direction:column;flex:1;min-width:0;min-height:0;",
                    PageHost {}
                    StatusBar {}
                }
            }
            Toasts {}
            Dialogs {}
            TableMenu {}
            TooltipOverlay {}
        }
    }
}

#[component]
fn TooltipOverlay() -> Element {
    let model = use_context::<AppModel>();
    let _ = (model.revision)();
    let theme = model.theme();
    let Some(tooltip) = (model.tooltip)() else {
        return rsx! {};
    };
    if !model.reduce_motion && tooltip.since.elapsed() < Duration::from_millis(500) {
        return rsx! {};
    }
    let palette = theme.palette;
    let (px, py) = (model.pointer)();
    let viewport_w = (model.viewport_width)();
    let viewport_h = (model.viewport_height)();
    let max_width = 280.0_f32;
    let left = (px + 13.0).min((viewport_w - max_width - 8.0).max(8.0));
    let top = (py + 13.0).min((viewport_h - 40.0).max(8.0));
    let style = format!(
        "position:fixed;left:{left:.0}px;top:{top:.0}px;max-width:{max_width}px;padding:4px 8px;\
         border-radius:6px;border:1px solid {border};background:{flyout};color:{ink};\
         font-size:{font:.1}px;line-height:1.4;box-shadow:0 8px 24px rgba(0,0,0,.18);\
         pointer-events:none;z-index:200;white-space:normal;",
        border = palette.stroke.css(),
        flyout = palette.flyout.css(),
        ink = palette.ink.css(),
        font = theme.font(12.0),
    );
    rsx! {
        div { style: "{style}", "{tooltip.text}" }
    }
}

#[component]
fn PageHost() -> Element {
    crate::stats::frame();
    let model = use_context::<AppModel>();
    let _ = (model.revision)();
    let _ = (model.frame)();
    let page = model.state.borrow().page;
    let page_model = model.clone();
    use_effect(move || {
        let _ = (page_model.revision)();
        let current = page_model.state.borrow().page;
        let mut last = page_model.last_page;
        if last() != current {
            last.set(current);
            // 输入框随页面卸载时不会触发 blur，若不清零 typing，之后所有
            // 快捷键都会被当成“正在输入”而失效。
            let mut typing = page_model.typing;
            typing.set(false);
            let mut start = page_model.page_start;
            start.set(Instant::now());
            page_model.start_animation(160);
        }
    });
    let elapsed = (model.page_start)().elapsed().as_secs_f32();
    let t = (elapsed / 0.160).min(1.0);
    let eased = if model.reduce_motion {
        1.0
    } else {
        theme::ease_out_cubic(t)
    };
    let opacity = 0.4 + 0.6 * eased;
    let ty = 6.0 * (1.0 - eased);
    rsx! {
        div {
            style: "flex:1;min-height:0;min-width:0;display:flex;opacity:{opacity:.3};transform:translateY({ty:.2}px);",
            if page == Page::Repos {
                RepoPage {}
            } else if page == Page::Tokens {
                TokensPage {}
            } else {
                SettingsPage {}
            }
        }
    }
}

fn map_key(key: &Key) -> Option<String> {
    let value = match key {
        Key::Named(NamedKey::ArrowDown) => "down",
        Key::Named(NamedKey::ArrowUp) => "up",
        Key::Named(NamedKey::Home) => "home",
        Key::Named(NamedKey::End) => "end",
        Key::Named(NamedKey::PageUp) => "pageup",
        Key::Named(NamedKey::PageDown) => "pagedown",
        Key::Named(NamedKey::Escape) => "escape",
        Key::Character(text) if text.as_str() == " " => "space",
        Key::Character(text) => text.as_str(),
        _ => return None,
    };
    Some(value.to_ascii_lowercase())
}
