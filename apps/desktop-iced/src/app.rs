use std::{
    sync::Arc,
    time::{Duration, Instant},
};

use iced::{
    Point, Size, Subscription, Task,
    keyboard::{self, Key, key::Named},
    mouse, window,
};

use gfs_settings::{Page, SavedWindow, ThemePref};
use gfs_state::{AppOptions, AppState, Effect, KeyMods, ToastKind};
use gfs_vault::{Vault, VaultStore};

use crate::{
    icons::Icon,
    table_model,
    theme::{self, Palette},
    ui::table::{TableEvent, TableTooltip},
};

pub const SEARCH_INPUT: &str = "search-input";
pub const TOKEN_NAME_INPUT: &str = "token-name-input";
pub const TOKEN_VALUE_INPUT: &str = "token-value-input";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputPart {
    Search,
    TokenName,
    TokenValue,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct InputFocus {
    pub search: bool,
    pub token_name: bool,
    pub token_value: bool,
}

impl InputFocus {
    pub fn typing(self) -> bool {
        self.search || self.token_name || self.token_value
    }
}

#[derive(Clone, Copy, Debug)]
pub enum WindowAction {
    Drag,
    ToggleMaximize,
    Minimize,
    Close,
    Resize(window::Direction),
}

#[derive(Clone, Debug)]
pub struct Tooltip {
    pub text: String,
    pub anchor: Point,
    pub started: Instant,
    pub shown: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct DetailsAnim {
    pub from: f32,
    pub to: f32,
    pub start: Instant,
}

#[derive(Debug, Clone)]
pub enum Message {
    None,
    WindowOpened(Option<window::Id>),
    WindowEvent(window::Id, window::Event),
    WindowMeasured(Size),
    WindowMoved(Option<Point>),
    WindowMaximized(bool),
    WindowRawHandle(u64),
    WindowAction(WindowAction),
    SystemThemeChanged(iced::theme::Mode),
    Key(keyboard::Event),
    FocusCheck,
    FocusPart(InputPart, bool),
    GlobalCursorMoved(Point),
    RuntimeBatch(Vec<gfs_runtime::AppEvent>),
    Frame(Instant),
    UiTick,
    OpenUrl(String),
    Copy(String),
    HoverControl(String, bool),
    TooltipRequest(Option<TableTooltip>),

    SearchChanged(String),
    ClearSearch,
    FocusSearch,
    SetOnlyForks(bool),
    SetFilter(gfs_model::StatusFilter),
    SetSort(gfs_model::SortKey, bool),
    SelectRow(u64),
    ToggleSync(u64, bool),
    SelectAll(bool),
    LoadRepos,
    CheckStatus,
    RequestSync,
    ConfirmSync,
    ConfirmDialog,
    CheckSingle(u64),
    SyncSingle(u64),
    CloseDialog,
    SetPage(Page),
    ToggleNav,
    SetTheme(ThemePref),
    ToggleTheme,
    SetFontScale(f32),
    SetConcurrency(usize),
    ToggleDetails,
    ResetDetailsWidth,
    BeginDetailsDrag(f64),
    DragDetails(f64),
    EndDetailsDrag,
    Table(TableEvent),
    MenuHover { index: usize, sub: bool },
    MenuClick { index: usize, sub: bool },
    CloseMenu,
    ToggleTokenMenu,
    CloseTokenMenu,
    ActivateToken(String),
    TokenNameChanged(String),
    TokenValueChanged(String),
    ToggleTokenMask,
    FocusTokenField(bool),
    SaveToken,
    EditToken(String),
    CancelEditToken,
    DeleteTokenDialog(String),
    RevealToken(String),
    ClearInput(InputPart),
}

/// iced 专属的外壳状态；页面、筛选、表格、Token 等业务状态在 [`AppState`]。
pub struct App {
    pub state: AppState,
    pub window_id: Option<window::Id>,
    pub window_size: Size,
    pub window_pos: Option<Point>,
    pub window_maximized: bool,
    pub window_save_dirty: bool,
    pub window_save_since: Instant,
    pub raw_handle: Option<u64>,
    pub system_dark: bool,
    pub theme_override: Option<ThemePref>,
    pub reduce_motion: bool,
    pub input_focus: InputFocus,
    pub page_enter_start: Instant,
    pub page_enter_page: Page,
    pub details_anim: Option<DetailsAnim>,
    pub now: Instant,
    pub shift_down: bool,
    pub hovered_control: Option<String>,
    pub token_name: String,
    pub token_value: String,
    pub token_value_visible: bool,
    pub tooltip: Option<Tooltip>,
    pub table_scroll_gen: u64,
    pub table_scroll_to: Option<usize>,
}

impl App {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        settings: gfs_settings::SettingsStore,
        vault: Vault,
        vault_warning: Option<String>,
        settings_warning: Option<String>,
        runtime: gfs_runtime::AppRuntime,
        rx: async_channel::Receiver<gfs_runtime::AppEvent>,
        fixture: bool,
        page: Page,
        system_dark: bool,
        theme_override: Option<ThemePref>,
        window_size: Size,
        window_pos: Option<Point>,
        window_maximized: bool,
        reduce_motion: bool,
    ) -> (Self, Task<Message>) {
        theme::set_font_scale(settings.value.font_scale);
        let now = Instant::now();
        let mut state = AppState::with_options(
            settings,
            vault,
            VaultStore::new(),
            runtime,
            rx,
            AppOptions { page, fixture },
        );
        state.set_viewport_width(window_size.width);
        let mut app = Self {
            state,
            window_id: None,
            window_size,
            window_pos,
            window_maximized,
            window_save_dirty: false,
            window_save_since: now,
            raw_handle: None,
            system_dark,
            theme_override,
            reduce_motion,
            input_focus: InputFocus::default(),
            page_enter_start: now,
            page_enter_page: page,
            details_anim: None,
            now,
            shift_down: false,
            hovered_control: None,
            token_name: String::new(),
            token_value: String::new(),
            token_value_visible: false,
            tooltip: None,
            table_scroll_gen: 0,
            table_scroll_to: None,
        };
        if app.state.fixture {
            app.state.install_fixture();
        } else if app.state.active_token().is_some() {
            app.state.load_repos();
        }
        if let Some(warning) = settings_warning.or(vault_warning) {
            app.state.push_toast(ToastKind::Error, warning);
        }

        let stream = futures_util::stream::unfold(app.state.rx.clone(), |rx| async move {
            let first = rx.recv().await.ok()?;
            let mut batch = vec![first];
            while let Ok(next) = rx.try_recv() {
                batch.push(next);
            }
            tokio::time::sleep(Duration::from_millis(16)).await;
            Some((Message::RuntimeBatch(batch), rx))
        });
        let events = Task::run(stream, |message| message);
        let window_id = window::oldest().map(Message::WindowOpened);
        (app, Task::batch([events, window_id]))
    }

    pub fn effective_dark(&self) -> bool {
        match self
            .theme_override
            .unwrap_or(self.state.settings.value.theme)
        {
            ThemePref::Light => false,
            ThemePref::Dark => true,
            ThemePref::System => self.system_dark,
        }
    }

    pub fn palette(&self) -> Palette {
        Palette::build(self.effective_dark())
    }

    pub fn iced_theme(&self) -> iced::Theme {
        theme::iced_theme(self.effective_dark())
    }

    pub fn page_enter(&self) -> f32 {
        if self.reduce_motion || self.page_enter_page != self.state.page {
            return 1.;
        }
        let progress = (self
            .now
            .saturating_duration_since(self.page_enter_start)
            .as_secs_f32()
            / 0.16)
            .min(1.);
        let remainder = 1. - progress;
        1. - remainder * remainder * remainder
    }

    pub fn details_width(&self) -> f32 {
        if let Some(anim) = self.details_anim {
            let progress =
                (self.now.saturating_duration_since(anim.start).as_secs_f32() / 0.2).min(1.);
            if progress < 1. {
                let t = theme::ease_out_cubic(progress);
                return anim.from + (anim.to - anim.from) * t;
            }
            return anim.to;
        }
        if self.state.settings.value.details_shown {
            self.state
                .clamp_details_width(self.state.settings.value.details_width)
        } else {
            0.
        }
    }

    fn animating(&self) -> bool {
        if self.reduce_motion {
            return false;
        }
        let page = self.page_enter_page == self.state.page
            && self.now.saturating_duration_since(self.page_enter_start)
                < Duration::from_millis(160);
        let details = self.details_anim.is_some_and(|anim| {
            self.now.saturating_duration_since(anim.start) < Duration::from_millis(200)
        });
        page || details
    }

    fn needs_ticks(&self) -> bool {
        self.state.toast.is_some()
            || self.tooltip.as_ref().is_some_and(|tooltip| !tooltip.shown)
            || self.window_save_dirty
    }

    pub fn active_token_name(&self) -> Option<&str> {
        self.state.active_token_name()
    }

    pub fn detail_repo(&self) -> Option<&gfs_model::RepoRow> {
        self.state.detail_repo()
    }

    pub fn status_of(&self, id: u64) -> Option<&gfs_model::RepoStatus> {
        self.state.status_of(id)
    }

    pub fn is_sync_selected(&self, id: u64) -> bool {
        self.state.is_sync_selected(id)
    }

    pub fn selected_visible_count(&self) -> usize {
        self.state.selected_visible_count()
    }

    pub fn all_visible_selected(&self) -> bool {
        self.state.all_visible_selected()
    }

    pub fn set_page(&mut self, page: Page) {
        if self.state.page == page {
            return;
        }
        self.state.set_page(page);
    }

    pub fn toggle_nav(&mut self) {
        self.state.toggle_nav();
    }

    pub fn set_theme(&mut self, theme: ThemePref) {
        self.theme_override = None;
        self.state.set_theme(theme);
        self.apply_window_style();
    }

    pub fn set_font_scale(&mut self, scale: f32) {
        self.state.set_font_scale(scale);
        theme::set_font_scale(self.state.settings.value.font_scale);
    }

    pub fn set_concurrency(&mut self, amount: usize) {
        self.state.set_concurrency(amount);
    }

    pub fn focus_search(&mut self) -> Task<Message> {
        self.input_focus.search = true;
        iced::widget::operation::focus(iced::advanced::widget::Id::new(SEARCH_INPUT))
    }

    pub fn clear_search(&mut self) {
        self.state.clear_search();
    }

    pub fn begin_details_drag(&mut self, x: f32) {
        let width = self.details_width().max(300.);
        self.state.begin_details_drag(x);
        self.state.details_drag = Some((x, width));
        self.state.settings.value.details_shown = true;
        self.details_anim = None;
    }

    pub fn drag_details(&mut self, x: f32) {
        self.state.drag_details(x);
        self.details_anim = None;
    }

    pub fn end_details_drag(&mut self) {
        self.state.end_details_drag();
    }

    pub fn reset_details_width(&mut self) {
        self.state.reset_details_width();
        self.details_anim = None;
    }

    pub fn fit_repo_column(&mut self, key: &str) {
        let width = self.fitted_width(key);
        self.state.set_column_width(key, width);
    }

    fn apply_column_width(&mut self, key: &str, width: f32) {
        let current = self
            .state
            .settings
            .value
            .repo_table
            .widths
            .get(key)
            .copied()
            .unwrap_or_else(|| table_model::default_width(key));
        if key != "name" || (current - width).abs() > 0.5 {
            self.state.set_column_width(key, width);
        }
    }

    fn fitted_width(&self, key: &str) -> f32 {
        let mut width = table_model::measure_text(
            table_model::column_label(key),
            theme::sans(),
            theme::font(12.),
        );
        if table_model::sort_key_for(key).is_some() {
            width += 14.;
        }
        if let Some(summary) = self.summary(key) {
            width = width.max(table_model::measure_text(
                &summary,
                theme::display(),
                theme::font(15.),
            ));
        }
        let mut widest: f32 = 0.;
        for cells in self.state.table.cells.iter() {
            let cell = match key {
                "name" => {
                    let name =
                        table_model::measure_text(&cells.name, theme::sans(), theme::font(13.));
                    let owner =
                        table_model::measure_text(&cells.owner, theme::sans(), theme::font(12.));
                    16. + 8. + name + 6. + owner
                }
                "status" => {
                    7. + 7.
                        + table_model::measure_text(
                            &cells.status_text,
                            theme::sans(),
                            theme::font(12.),
                        )
                }
                "updated" => {
                    table_model::measure_text(&cells.updated, theme::sans(), theme::font(12.))
                }
                "description" => table_model::measure_text(
                    cells.description.as_deref().unwrap_or("—"),
                    theme::sans(),
                    theme::font(12.),
                ),
                "homepage" => table_model::measure_text(
                    cells
                        .homepage
                        .as_ref()
                        .map(|(label, _)| &**label)
                        .unwrap_or("—"),
                    theme::sans(),
                    theme::font(12.),
                ),
                _ => 0.,
            };
            widest = widest.max(cell);
        }
        ((width.max(widest) + 2.).ceil() + 2. * table_model::CELL_PADDING)
            .clamp(table_model::min_width(key), table_model::max_width(key))
    }

    fn summary(&self, key: &str) -> Option<Arc<str>> {
        match key {
            "name" => Some(self.state.table.name_summary.clone()),
            "status" => Some(self.state.table.behind_summary.clone()),
            "updated" => Some(self.state.table.updated_summary.clone()),
            _ => None,
        }
    }

    fn save_token(&mut self) {
        if self
            .state
            .save_token(self.token_name.clone(), self.token_value.clone())
        {
            self.token_name.clear();
            self.token_value.clear();
        }
    }

    fn edit_token(&mut self, id: &str) {
        let Some((name, value)) = self.state.edit_token(id) else {
            return;
        };
        self.token_name = name;
        self.token_value = value;
    }

    fn cancel_edit_token(&mut self) {
        self.state.cancel_edit_token();
        self.token_name.clear();
        self.token_value.clear();
    }

    fn activate_token(&mut self, id: &str) {
        self.state.activate_token(id);
    }

    fn open_delete_token(&mut self, id: &str) {
        self.state.open_delete_token(id);
    }

    fn reveal_token(&mut self, id: &str) {
        self.state.toggle_reveal_token(id);
    }

    pub fn save_window_bounds(&mut self) {
        self.state.set_window_bounds(SavedWindow {
            x: self.window_pos.map(|point| point.x).unwrap_or(0.),
            y: self.window_pos.map(|point| point.y).unwrap_or(0.),
            width: self.window_size.width,
            height: self.window_size.height,
            maximized: self.window_maximized,
        });
        self.state.save_settings();
    }

    fn apply_window_style(&mut self) {
        if let Some(handle) = self.raw_handle {
            crate::platform::apply_window_style(handle, self.effective_dark());
        }
    }

    /// 最大化/最小化期间系统报告的位置是屏幕外的占位值，不能写入设置。
    fn window_position_trackable(&self) -> bool {
        if let Some(handle) = self.raw_handle {
            return !crate::platform::is_minimized(handle)
                && !crate::platform::is_maximized(handle);
        }
        !self.window_maximized
    }

    fn handle_key(&mut self, event: keyboard::Event) -> Task<Message> {
        let keyboard::Event::KeyPressed { key, modifiers, .. } = event else {
            return Task::none();
        };
        let key = match &key {
            Key::Character(value) => value.to_lowercase(),
            Key::Named(Named::Escape) => "escape".to_owned(),
            Key::Named(Named::Space) => "space".to_owned(),
            Key::Named(Named::ArrowUp) => "up".to_owned(),
            Key::Named(Named::ArrowDown) => "down".to_owned(),
            Key::Named(Named::Home) => "home".to_owned(),
            Key::Named(Named::End) => "end".to_owned(),
            Key::Named(Named::PageUp) => "pageup".to_owned(),
            Key::Named(Named::PageDown) => "pagedown".to_owned(),
            _ => return Task::none(),
        };
        self.state.handle_key(
            &key,
            KeyMods {
                control: modifiers.control(),
                shift: modifiers.shift(),
                alt: modifiers.alt(),
            },
            self.input_focus.typing(),
        );
        Task::none()
    }

    fn global_cursor_moved(&mut self, position: Point) {
        if self.state.details_drag.is_some() {
            self.drag_details(position.x);
        }
    }

    fn tick(&mut self) {
        let now = Instant::now();
        self.state.expire_toast(now);
        if let Some(tooltip) = self.tooltip.as_mut()
            && !tooltip.shown
            && now.saturating_duration_since(tooltip.started) >= Duration::from_millis(500)
        {
            tooltip.shown = true;
        }
        if self.window_save_dirty
            && now.saturating_duration_since(self.window_save_since) >= Duration::from_millis(400)
        {
            self.window_save_dirty = false;
            self.save_window_bounds();
        }
    }

    pub fn subscription(&self) -> Subscription<Message> {
        let mut subscriptions = vec![
            window::events().map(|(id, event)| Message::WindowEvent(id, event)),
            window::open_events().map(|id| Message::WindowOpened(Some(id))),
            keyboard::listen().map(Message::Key),
            iced::system::theme_changes().map(Message::SystemThemeChanged),
            iced::event::listen_with(focus_listener),
        ];
        if self.state.details_drag.is_some() {
            subscriptions.push(iced::event::listen_with(drag_listener));
        }
        if self.animating() {
            subscriptions.push(window::frames().map(Message::Frame));
        }
        if self.needs_ticks() {
            subscriptions
                .push(iced::time::every(Duration::from_millis(150)).map(|_| Message::UiTick));
        }
        Subscription::batch(subscriptions)
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        let page = self.state.page;
        let details_shown = self.state.settings.value.details_shown;
        let task = self.dispatch(message);
        self.sync_animations(page, details_shown);
        if let Some(index) = self.state.take_scroll_target() {
            self.table_scroll_gen = self.table_scroll_gen.wrapping_add(1);
            self.table_scroll_to = Some(index);
        }
        Task::batch([task, self.run_effects()])
    }

    /// 状态机改页面/详情栏时启动 iced 的过渡动画。
    fn sync_animations(&mut self, page: Page, details_shown: bool) {
        let now = Instant::now();
        if self.state.page != page {
            self.page_enter_page = self.state.page;
            self.page_enter_start = now;
            self.now = now;
        }
        let shown = self.state.settings.value.details_shown;
        if shown == details_shown {
            return;
        }
        self.now = now;
        let from = self.details_width();
        let target = if shown {
            self.state
                .clamp_details_width(self.state.settings.value.details_width)
        } else {
            0.
        };
        if self.reduce_motion {
            self.details_anim = None;
        } else {
            self.details_anim = Some(DetailsAnim {
                from,
                to: target,
                start: now,
            });
        }
    }

    /// 执行状态机排队的效果：打开链接、写剪贴板、聚焦搜索、列宽自适应。
    fn run_effects(&mut self) -> Task<Message> {
        let mut tasks = Vec::new();
        for effect in self.state.take_effects() {
            match effect {
                Effect::OpenUrl(url) => crate::platform::open_url(&url),
                Effect::CopyText(text) => crate::platform::copy_to_clipboard(&text),
                Effect::FocusSearch => tasks.push(self.focus_search()),
                Effect::FitColumn(key) => self.fit_repo_column(&key),
            }
        }
        Task::batch(tasks)
    }

    fn dispatch(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::None => Task::none(),
            Message::WindowOpened(id) => {
                if self.window_id.is_some() {
                    return Task::none();
                }
                let Some(id) = id else {
                    return Task::none();
                };
                self.window_id = Some(id);
                Task::batch([
                    window::size(id).map(Message::WindowMeasured),
                    window::position(id).map(Message::WindowMoved),
                    window::is_maximized(id).map(Message::WindowMaximized),
                    window::raw_id::<Message>(id).map(Message::WindowRawHandle),
                    window::gain_focus(id),
                ])
            }
            Message::WindowEvent(id, event) => {
                self.window_id = Some(id);
                match event {
                    window::Event::Opened { position, size } => {
                        self.window_size = size;
                        self.state.set_viewport_width(size.width);
                        if let Some(position) = position
                            && self.window_position_trackable()
                        {
                            self.window_pos = Some(position);
                        }
                        // release 启动很快时 window::oldest() 可能返回 None，
                        // 这里再取一次 HWND，保证 DWM 样式与任务栏图标一定应用。
                        window::raw_id::<Message>(id).map(Message::WindowRawHandle)
                    }
                    window::Event::Resized(size) => {
                        // 最小化时 winit 报告的是几十像素的占位尺寸；忽略它，
                        // 保留最小化前的窗口大小供下次启动恢复。
                        if self.raw_handle.is_some_and(crate::platform::is_minimized)
                            || size.width < 980.
                            || size.height < 640.
                        {
                            return Task::none();
                        }
                        self.window_size = size;
                        self.state.set_viewport_width(size.width);
                        self.window_save_dirty = true;
                        self.window_save_since = Instant::now();
                        Task::batch([
                            window::is_maximized(id).map(Message::WindowMaximized),
                            window::position(id).map(Message::WindowMoved),
                        ])
                    }
                    window::Event::Moved(position) => {
                        // 最大化/最小化时系统报告屏幕外坐标（约 -32000），不能保存。
                        if !self.window_position_trackable() {
                            return Task::none();
                        }
                        self.window_pos = Some(position);
                        self.window_save_dirty = true;
                        self.window_save_since = Instant::now();
                        Task::none()
                    }
                    window::Event::CloseRequested => {
                        self.save_window_bounds();
                        window::close(id)
                    }
                    window::Event::Unfocused => {
                        self.hovered_control = None;
                        self.end_details_drag();
                        Task::none()
                    }
                    _ => Task::none(),
                }
            }
            Message::WindowMeasured(size) => {
                self.window_size = size;
                self.state.set_viewport_width(size.width);
                Task::none()
            }
            Message::WindowMoved(position) => {
                if let Some(position) = position
                    && self.window_position_trackable()
                {
                    self.window_pos = Some(position);
                }
                Task::none()
            }
            Message::WindowMaximized(maximized) => {
                self.window_maximized = maximized;
                Task::none()
            }
            Message::WindowRawHandle(handle) => {
                self.raw_handle = Some(handle);
                self.apply_window_style();
                crate::platform::apply_window_icon(handle);
                Task::none()
            }
            Message::WindowAction(action) => {
                let Some(id) = self.window_id else {
                    return Task::none();
                };
                match action {
                    WindowAction::Drag => window::drag(id),
                    WindowAction::ToggleMaximize => {
                        self.window_maximized = !self.window_maximized;
                        window::toggle_maximize(id)
                    }
                    WindowAction::Minimize => window::minimize(id, true),
                    WindowAction::Close => {
                        self.save_window_bounds();
                        window::close(id)
                    }
                    WindowAction::Resize(direction) => window::drag_resize(id, direction),
                }
            }
            Message::SystemThemeChanged(mode) => {
                self.system_dark = mode == iced::theme::Mode::Dark;
                self.apply_window_style();
                Task::none()
            }
            Message::Key(event) => {
                match &event {
                    keyboard::Event::KeyPressed { modifiers, .. }
                    | keyboard::Event::KeyReleased { modifiers, .. } => {
                        self.shift_down = modifiers.shift();
                    }
                    keyboard::Event::ModifiersChanged(modifiers) => {
                        self.shift_down = modifiers.shift();
                    }
                }
                let task = self.handle_key(event);
                Task::batch([task, focus_task()])
            }
            Message::FocusCheck => focus_task(),
            Message::FocusPart(part, focused) => {
                match part {
                    InputPart::Search => self.input_focus.search = focused,
                    InputPart::TokenName => self.input_focus.token_name = focused,
                    InputPart::TokenValue => self.input_focus.token_value = focused,
                }
                Task::none()
            }
            Message::GlobalCursorMoved(position) => {
                self.global_cursor_moved(position);
                Task::none()
            }
            Message::RuntimeBatch(events) => {
                self.state.apply_events(events);
                Task::none()
            }
            Message::Frame(now) => {
                self.now = now;
                Task::none()
            }
            Message::UiTick => {
                self.tick();
                Task::none()
            }
            Message::OpenUrl(url) => {
                crate::platform::open_url(&url);
                Task::none()
            }
            Message::Copy(text) => {
                crate::platform::copy_to_clipboard(&text);
                self.state.push_toast(ToastKind::Info, "已复制到剪贴板");
                Task::none()
            }
            Message::HoverControl(control, hovered) => {
                if hovered {
                    self.hovered_control = Some(control);
                } else if self.hovered_control.as_deref() == Some(control.as_str()) {
                    self.hovered_control = None;
                }
                Task::none()
            }
            Message::TooltipRequest(tooltip) => {
                self.tooltip = tooltip.map(|tooltip| Tooltip {
                    text: tooltip.text,
                    anchor: tooltip.anchor,
                    started: Instant::now(),
                    shown: false,
                });
                Task::none()
            }
            Message::SearchChanged(value) => {
                self.state.query = value;
                self.state.query_changed();
                Task::none()
            }
            Message::ClearSearch => {
                self.clear_search();
                iced::widget::operation::focus(iced::advanced::widget::Id::new(SEARCH_INPUT))
            }
            Message::FocusSearch => self.focus_search(),
            Message::SetOnlyForks(value) => {
                self.state.set_only_forks(value);
                Task::none()
            }
            Message::SetFilter(filter) => {
                self.state.set_filter(filter);
                Task::none()
            }
            Message::SetSort(key, descending) => {
                self.state.set_sort(key, descending);
                Task::none()
            }
            Message::SelectRow(id) => {
                self.state.select_detail(id);
                Task::none()
            }
            Message::ToggleSync(id, checked) => {
                self.state.set_sync_selected(id, checked);
                Task::none()
            }
            Message::SelectAll(checked) => {
                self.state.select_all_visible(checked);
                Task::none()
            }
            Message::LoadRepos => {
                self.state.load_repos();
                Task::none()
            }
            Message::CheckStatus => {
                self.state.check_status();
                Task::none()
            }
            Message::RequestSync => {
                self.state.request_sync();
                Task::none()
            }
            Message::ConfirmSync => {
                self.state.confirm_sync();
                Task::none()
            }
            Message::ConfirmDialog => {
                self.state.confirm_dialog();
                Task::none()
            }
            Message::CheckSingle(id) => {
                self.state.check_single(id);
                Task::none()
            }
            Message::SyncSingle(id) => {
                self.state.sync_single(id);
                Task::none()
            }
            Message::CloseDialog => {
                self.state.close_dialog();
                Task::none()
            }
            Message::SetPage(page) => {
                self.set_page(page);
                Task::none()
            }
            Message::ToggleNav => {
                self.toggle_nav();
                Task::none()
            }
            Message::SetTheme(theme) => {
                self.set_theme(theme);
                Task::none()
            }
            Message::ToggleTheme => {
                let next = if self.state.settings.value.theme == ThemePref::Dark {
                    ThemePref::Light
                } else {
                    ThemePref::Dark
                };
                self.set_theme(next);
                Task::none()
            }
            Message::SetFontScale(scale) => {
                self.set_font_scale(scale);
                Task::none()
            }
            Message::SetConcurrency(amount) => {
                self.set_concurrency(amount);
                Task::none()
            }
            Message::ToggleDetails => {
                self.state.toggle_details();
                Task::none()
            }
            Message::ResetDetailsWidth => {
                self.reset_details_width();
                Task::none()
            }
            Message::BeginDetailsDrag(x) => {
                self.begin_details_drag(x as f32);
                Task::none()
            }
            Message::DragDetails(x) => {
                self.drag_details(x as f32);
                Task::none()
            }
            Message::EndDetailsDrag => {
                self.end_details_drag();
                Task::none()
            }
            Message::Table(event) => self.handle_table_event(event),
            Message::MenuHover { index, sub } => {
                self.state.table_menu_hover(index, sub);
                Task::none()
            }
            Message::MenuClick { index, sub } => {
                self.state.table_menu_click(index, sub);
                Task::none()
            }
            Message::CloseMenu => {
                self.state.close_table_menu();
                Task::none()
            }
            Message::ToggleTokenMenu => {
                self.state.toggle_token_menu();
                Task::none()
            }
            Message::CloseTokenMenu => {
                self.state.close_token_menu();
                Task::none()
            }
            Message::ActivateToken(id) => {
                self.activate_token(&id);
                Task::none()
            }
            Message::TokenNameChanged(value) => {
                self.token_name = value;
                Task::none()
            }
            Message::TokenValueChanged(value) => {
                self.token_value = value;
                Task::none()
            }
            Message::ToggleTokenMask => {
                self.token_value_visible = !self.token_value_visible;
                Task::none()
            }
            Message::FocusTokenField(name) => {
                let id = if name {
                    TOKEN_NAME_INPUT
                } else {
                    TOKEN_VALUE_INPUT
                };
                if name {
                    self.input_focus.token_name = true;
                } else {
                    self.input_focus.token_value = true;
                }
                iced::widget::operation::focus(iced::advanced::widget::Id::new(id))
            }
            Message::SaveToken => {
                self.save_token();
                Task::none()
            }
            Message::EditToken(id) => {
                self.edit_token(&id);
                Task::none()
            }
            Message::CancelEditToken => {
                self.cancel_edit_token();
                Task::none()
            }
            Message::DeleteTokenDialog(id) => {
                self.open_delete_token(&id);
                Task::none()
            }
            Message::RevealToken(id) => {
                self.reveal_token(&id);
                Task::none()
            }
            Message::ClearInput(part) => {
                match part {
                    InputPart::Search => self.state.clear_search(),
                    InputPart::TokenName => self.token_name.clear(),
                    InputPart::TokenValue => self.token_value.clear(),
                }
                let id = match part {
                    InputPart::Search => SEARCH_INPUT,
                    InputPart::TokenName => TOKEN_NAME_INPUT,
                    InputPart::TokenValue => TOKEN_VALUE_INPUT,
                };
                iced::widget::operation::focus(iced::advanced::widget::Id::new(id))
            }
        }
    }

    fn handle_table_event(&mut self, event: TableEvent) -> Task<Message> {
        match event {
            TableEvent::SelectRow(id) => self.state.select_detail(id),
            TableEvent::ToggleSync(id, checked) => self.state.set_sync_selected(id, checked),
            TableEvent::SelectAll(checked) => self.state.select_all_visible(checked),
            TableEvent::Sort(key) => {
                if let Some(sort_key) = table_model::sort_key_for(&key) {
                    let descending = if self.state.sort.key == sort_key {
                        !self.state.sort.descending
                    } else {
                        false
                    };
                    self.state.set_sort(sort_key, descending);
                }
            }
            TableEvent::HeaderMenu { key, position } => {
                self.state
                    .open_repo_header_menu(&key, position.x, position.y);
            }
            TableEvent::RowMenu {
                row_ix,
                column,
                position,
            } => {
                self.state
                    .open_repo_row_menu(row_ix, column, position.x, position.y);
            }
            TableEvent::ColumnWidth { key, width } => {
                self.apply_column_width(&key, width);
            }
            TableEvent::ColumnOrder(order) => {
                let layout = self.state.settings.value.repo_table.clone();
                self.state.settings.value.repo_table.order =
                    table_model::reordered_order(&layout, &order);
                self.state.save_settings();
            }
            TableEvent::FitColumn(key) => self.fit_repo_column(&key),
            TableEvent::Homepage(url) => crate::platform::open_url(&url),
            TableEvent::Tooltip(tooltip) => {
                self.tooltip = tooltip.map(|tooltip| Tooltip {
                    text: tooltip.text,
                    anchor: tooltip.anchor,
                    started: Instant::now(),
                    shown: false,
                });
            }
        }
        Task::none()
    }

    pub fn view(&self) -> iced::Element<'_, Message> {
        crate::ui::view(self)
    }
}

fn focus_listener(
    event: iced::Event,
    _status: iced::event::Status,
    _window: window::Id,
) -> Option<Message> {
    match event {
        iced::Event::Mouse(mouse::Event::ButtonPressed(_))
        | iced::Event::Mouse(mouse::Event::ButtonReleased(_)) => Some(Message::FocusCheck),
        _ => None,
    }
}

fn drag_listener(
    event: iced::Event,
    _status: iced::event::Status,
    _window: window::Id,
) -> Option<Message> {
    match event {
        iced::Event::Mouse(mouse::Event::CursorMoved { position }) => {
            Some(Message::GlobalCursorMoved(position))
        }
        iced::Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
            Some(Message::EndDetailsDrag)
        }
        _ => None,
    }
}

fn focus_task() -> Task<Message> {
    Task::batch([
        iced::widget::operation::is_focused(iced::advanced::widget::Id::new(SEARCH_INPUT))
            .map(|focused| Message::FocusPart(InputPart::Search, focused)),
        iced::widget::operation::is_focused(iced::advanced::widget::Id::new(TOKEN_NAME_INPUT))
            .map(|focused| Message::FocusPart(InputPart::TokenName, focused)),
        iced::widget::operation::is_focused(iced::advanced::widget::Id::new(TOKEN_VALUE_INPUT))
            .map(|focused| Message::FocusPart(InputPart::TokenValue, focused)),
    ])
}

pub fn page_label(page: Page) -> &'static str {
    gfs_state::page_label(page)
}

pub fn page_icon(page: Page) -> Icon {
    Icon::from(gfs_state::page_icon(page))
}
