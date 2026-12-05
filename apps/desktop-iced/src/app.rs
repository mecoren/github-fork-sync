use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
    time::{Duration, Instant},
};

use iced::{
    Point, Size, Subscription, Task,
    keyboard::{self, Key, key::Named},
    mouse, window,
};
use time::OffsetDateTime;

use gfs_model::{
    RepoRow, RepoStatus, SortKey, SortOrder, StatusCounts, StatusFilter, StatusKind, format,
    status_counts, visible_indices,
};
use gfs_runtime::{AppEvent, AppRuntime, Phase, SyncOutcome};
use gfs_settings::{Page, SavedWindow, SettingsStore, ThemePref};
use gfs_vault::{Vault, VaultStore};

use crate::{
    icons::Icon,
    table_model::{self, TableData, repo_details_text, sort_key_for, table_name_width_for},
    theme::{self, Palette},
    ui::{
        dialogs::{Dialog, DialogKind},
        menu_model::{self, TableMenu, TableMenuAction},
        table::{TableEvent, TableTooltip},
        toasts::ToastKind,
    },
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

#[derive(Clone, Debug)]
pub struct Toast {
    pub kind: ToastKind,
    pub text: String,
    pub started: Instant,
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
    RuntimeBatch(Vec<AppEvent>),
    Frame(Instant),
    UiTick,
    OpenUrl(String),
    Copy(String),
    HoverControl(&'static str, bool),
    TooltipRequest(Option<TableTooltip>),

    SearchChanged(String),
    ClearSearch,
    FocusSearch,
    SetOnlyForks(bool),
    SetFilter(StatusFilter),
    SetSort(SortKey, bool),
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

pub struct App {
    pub page: Page,
    pub nav_expanded: bool,
    pub vault: Vault,
    pub vault_store: VaultStore,
    pub settings: SettingsStore,
    pub repos: Arc<Vec<RepoRow>>,
    pub view: Arc<Vec<u32>>,
    pub statuses: Arc<HashMap<u64, RepoStatus>>,
    pub counts: StatusCounts,
    pub sync_selected: HashSet<u64>,
    pub detail_id: Option<u64>,
    pub query: String,
    pub only_forks: bool,
    pub filter: StatusFilter,
    pub sort: SortOrder,
    pub loading: bool,
    pub checking: bool,
    pub syncing: bool,
    pub progress: Option<(Phase, usize, usize)>,
    pub session: u64,
    pub table_data: Arc<TableData>,
    pub table_epoch: u64,
    pub table_width: f32,
    pub table_name_width: f32,
    pub table_scroll_gen: u64,
    pub table_scroll_to: Option<usize>,
    pub shift_down: bool,
    pub hovered_control: Option<&'static str>,
    pub token_name: String,
    pub token_value: String,
    pub token_value_visible: bool,
    pub editing_token: Option<String>,
    pub revealed_token: Option<String>,
    pub dialog: Option<Dialog>,
    pub table_menu: Option<TableMenu>,
    pub token_menu_open: bool,
    pub toast: Option<Toast>,
    pub tooltip: Option<Tooltip>,
    pub last_sync: (usize, usize, usize, usize),
    pub fixture: bool,
    pub window_id: Option<window::Id>,
    pub window_size: Size,
    pub window_pos: Option<Point>,
    pub window_maximized: bool,
    pub window_save_generation: u64,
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
    pub details_drag: Option<(f32, f32)>,
    pub now: Instant,
    _runtime: AppRuntime,
}

impl App {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        settings: SettingsStore,
        vault: Vault,
        vault_warning: Option<String>,
        settings_warning: Option<String>,
        runtime: AppRuntime,
        rx: async_channel::Receiver<AppEvent>,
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
        let details_width = if settings.value.details_shown {
            clamp_details_width(
                window_size.width,
                &settings.value,
                settings.value.details_width,
            )
        } else {
            0.
        };
        let table_width = (window_size.width
            - nav_width(settings.value.nav_expanded)
            - 2. * theme::PAGE_PADDING
            - details_width)
            .max(0.);
        let table_name_width = table_name_width_for(table_width, &settings.value.repo_table);
        let mut app = Self {
            page,
            nav_expanded: settings.value.nav_expanded,
            vault,
            vault_store: VaultStore::new(),
            settings,
            repos: Arc::new(Vec::new()),
            view: Arc::new(Vec::new()),
            statuses: Arc::new(HashMap::new()),
            counts: StatusCounts::default(),
            sync_selected: HashSet::new(),
            detail_id: None,
            query: String::new(),
            only_forks: true,
            filter: StatusFilter::All,
            sort: SortOrder::default(),
            loading: false,
            checking: false,
            syncing: false,
            progress: None,
            session: 0,
            table_data: Arc::new(TableData::new(
                Arc::new(Vec::new()),
                Arc::new(Vec::new()),
                Arc::new(HashMap::new()),
                OffsetDateTime::now_utc(),
            )),
            table_epoch: 0,
            table_width,
            table_name_width,
            table_scroll_gen: 0,
            table_scroll_to: None,
            shift_down: false,
            hovered_control: None,
            token_name: String::new(),
            token_value: String::new(),
            token_value_visible: false,
            editing_token: None,
            revealed_token: None,
            dialog: None,
            table_menu: None,
            token_menu_open: false,
            toast: None,
            tooltip: None,
            last_sync: (0, 0, 0, 0),
            fixture,
            window_id: None,
            window_size,
            window_pos,
            window_maximized,
            window_save_generation: 0,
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
            details_drag: None,
            now,
            _runtime: runtime,
        };
        if app.fixture {
            app.install_fixture();
        } else if app.active_token().is_some() {
            app.load_repos();
        }
        if let Some(warning) = settings_warning.or(vault_warning) {
            app.push_toast(ToastKind::Error, warning);
        }

        let stream = futures_util::stream::unfold(rx, |rx| async move {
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
        match self.theme_override.unwrap_or(self.settings.value.theme) {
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
        if self.reduce_motion || self.page_enter_page != self.page {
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
                let t = theme::ease_out(progress);
                return anim.from + (anim.to - anim.from) * t;
            }
            return anim.to;
        }
        if self.settings.value.details_shown {
            clamp_details_width(
                self.window_size.width,
                &self.settings.value,
                self.settings.value.details_width,
            )
        } else {
            0.
        }
    }

    fn animating(&self) -> bool {
        if self.reduce_motion {
            return false;
        }
        let page = self.page_enter_page == self.page
            && self.now.saturating_duration_since(self.page_enter_start)
                < Duration::from_millis(160);
        let details = self.details_anim.is_some_and(|anim| {
            self.now.saturating_duration_since(anim.start) < Duration::from_millis(200)
        });
        page || details
    }

    fn needs_ticks(&self) -> bool {
        self.toast.is_some()
            || self.tooltip.as_ref().is_some_and(|tooltip| !tooltip.shown)
            || self.window_save_dirty
    }

    pub fn active_token_name(&self) -> Option<&str> {
        self.vault.active().map(|token| token.name.as_str())
    }

    pub fn active_token(&self) -> Option<String> {
        self.vault.active().map(|token| token.value.clone())
    }

    pub fn detail_repo(&self) -> Option<&RepoRow> {
        self.detail_id
            .and_then(|id| self.repos.iter().find(|row| row.id == id))
    }

    pub fn status_of(&self, id: u64) -> Option<&RepoStatus> {
        self.statuses.get(&id)
    }

    pub fn is_sync_selected(&self, id: u64) -> bool {
        self.sync_selected.contains(&id)
    }

    pub fn visible_forks(&self) -> Vec<RepoRow> {
        self.view
            .iter()
            .map(|index| &self.repos[*index as usize])
            .filter(|row| row.fork)
            .cloned()
            .collect()
    }

    pub fn sync_targets(&self) -> Vec<RepoRow> {
        self.repos
            .iter()
            .filter(|row| row.fork && self.sync_selected.contains(&row.id))
            .cloned()
            .collect()
    }

    pub fn selected_visible_count(&self) -> usize {
        self.view
            .iter()
            .filter(|index| {
                let row = &self.repos[**index as usize];
                row.fork && self.sync_selected.contains(&row.id)
            })
            .count()
    }

    pub fn all_visible_selected(&self) -> bool {
        let total = self
            .view
            .iter()
            .filter(|index| self.repos[**index as usize].fork)
            .count();
        total > 0 && self.selected_visible_count() == total
    }

    pub fn install_fixture(&mut self) {
        self.repos = Arc::new(gfs_fixture::rows(500));
        self.statuses = Arc::new(gfs_fixture::statuses(&self.repos));
        self.sync_selected.clear();
        for row in self.repos.iter().filter(|row| row.fork).take(3) {
            self.sync_selected.insert(row.id);
        }
        self.detail_id = self.repos.iter().find(|row| row.fork).map(|row| row.id);
        if self.vault.tokens.is_empty() {
            let id = "fixture-token".to_owned();
            self.vault.tokens.push(gfs_vault::TokenEntry {
                id: id.clone(),
                name: "演示 Token".into(),
                value: "ghp_demo1234567890abcdef".into(),
            });
            self.vault.active_id = Some(id);
        }
        self.rebuild_view();
        self.push_toast(ToastKind::Info, "已加载 500 条模拟仓库（fixture 模式）");
    }

    fn install_table_data(&mut self) {
        let now = OffsetDateTime::now_utc();
        self.table_data = Arc::new(TableData::new(
            self.repos.clone(),
            self.view.clone(),
            self.statuses.clone(),
            now,
        ));
        self.table_epoch = self.table_epoch.wrapping_add(1);
    }

    pub fn rebuild_view(&mut self) {
        self.view = Arc::new(visible_indices(
            &self.repos,
            &self.statuses,
            &self.query,
            self.only_forks,
            self.filter,
            self.sort,
        ));
        self.counts = status_counts(&self.repos, &self.statuses, &self.query, self.only_forks);
        self.install_table_data();
    }

    pub fn set_sync_selected(&mut self, id: u64, checked: bool) {
        if checked {
            self.sync_selected.insert(id);
        } else {
            self.sync_selected.remove(&id);
        }
    }

    pub fn select_all_visible(&mut self, checked: bool) {
        let ids: Vec<u64> = self
            .view
            .iter()
            .map(|index| &self.repos[*index as usize])
            .filter(|row| row.fork)
            .map(|row| row.id)
            .collect();
        for id in ids {
            if checked {
                self.sync_selected.insert(id);
            } else {
                self.sync_selected.remove(&id);
            }
        }
    }

    /// 点击列表行：选择并展开详情；详情已展开时再次点击同一行收起。
    pub fn select_detail(&mut self, id: u64) {
        let (detail, shown) = toggled_detail(self.detail_id, self.settings.value.details_shown, id);
        self.detail_id = detail;
        self.set_details_shown(shown);
        self.refresh_table_layout();
    }

    /// 选中并展开某行的详情，不因重复选择而收起。
    pub fn show_detail(&mut self, id: u64) {
        if self.detail_id == Some(id) && self.settings.value.details_shown {
            return;
        }
        self.detail_id = Some(id);
        self.set_details_shown(true);
        self.refresh_table_layout();
    }

    fn set_details_shown(&mut self, shown: bool) {
        if self.settings.value.details_shown == shown {
            return;
        }
        let from = self.details_width();
        self.settings.value.details_shown = shown;
        let target = if shown {
            clamp_details_width(
                self.window_size.width,
                &self.settings.value,
                self.settings.value.details_width,
            )
        } else {
            0.
        };
        if self.reduce_motion {
            self.details_anim = None;
        } else {
            self.details_anim = Some(DetailsAnim {
                from,
                to: target,
                start: Instant::now(),
            });
        }
        self.now = Instant::now();
    }

    /// 在当前过滤结果内移动详情行。
    pub fn move_detail(&mut self, delta: isize) {
        let Some(index) = self.detail_step(delta) else {
            return;
        };
        self.set_detail_index(index);
    }

    pub fn select_detail_edge(&mut self, last: bool) {
        if self.view.is_empty() {
            return;
        }
        self.set_detail_index(if last { self.view.len() - 1 } else { 0 });
    }

    fn detail_step(&self, delta: isize) -> Option<usize> {
        let current = self.detail_id.and_then(|id| {
            self.view.iter().position(|&index| {
                self.repos
                    .get(index as usize)
                    .is_some_and(|row| row.id == id)
            })
        });
        step_index(current, self.view.len(), delta)
    }

    fn set_detail_index(&mut self, index: usize) {
        let Some(&row_index) = self.view.get(index) else {
            return;
        };
        let Some(row) = self.repos.get(row_index as usize) else {
            return;
        };
        self.detail_id = Some(row.id);
        self.set_details_shown(true);
        self.table_scroll_gen = self.table_scroll_gen.wrapping_add(1);
        self.table_scroll_to = Some(index);
        self.refresh_table_layout();
    }

    pub fn set_filter(&mut self, filter: StatusFilter) {
        self.filter = filter;
        self.rebuild_view();
    }

    pub fn set_only_forks(&mut self, only_forks: bool) {
        self.only_forks = only_forks;
        self.rebuild_view();
    }

    pub fn set_sort(&mut self, key: SortKey, descending: bool) {
        self.sort = SortOrder { key, descending };
        self.rebuild_view();
    }

    pub fn set_page(&mut self, page: Page) {
        if self.page == page {
            return;
        }
        self.page = page;
        self.settings.value.start_page = page;
        let _ = self.settings.save();
        self.page_enter_page = page;
        self.page_enter_start = Instant::now();
        self.now = Instant::now();
    }

    pub fn toggle_nav(&mut self) {
        self.nav_expanded = !self.nav_expanded;
        self.settings.value.nav_expanded = self.nav_expanded;
        let _ = self.settings.save();
        self.refresh_table_layout();
    }

    pub fn toggle_details(&mut self) {
        self.set_details_shown(!self.settings.value.details_shown);
        let _ = self.settings.save();
        self.refresh_table_layout();
    }

    pub fn begin_details_drag(&mut self, x: f32) {
        self.details_drag = Some((x, self.details_width().max(300.)));
        self.settings.value.details_shown = true;
    }

    /// 拖动详情栏左缘：宽度跟随指针，松开前不重建表格列。
    pub fn drag_details(&mut self, x: f32) {
        let Some((origin, start)) = self.details_drag else {
            return;
        };
        let desired = start - (x - origin);
        let width = clamp_details_width(self.window_size.width, &self.settings.value, desired);
        if (width - self.settings.value.details_width).abs() >= 0.5 {
            self.settings.value.details_width = width;
            self.details_anim = None;
        }
    }

    pub fn end_details_drag(&mut self) {
        if self.details_drag.take().is_some() {
            let _ = self.settings.save();
            self.refresh_table_layout();
        }
    }

    pub fn reset_details_width(&mut self) {
        self.settings.value.details_width = theme::DETAILS_WIDTH;
        let _ = self.settings.save();
        self.details_anim = None;
        self.refresh_table_layout();
    }

    pub fn refresh_table_layout(&mut self) {
        let details = if self.settings.value.details_shown {
            clamp_details_width(
                self.window_size.width,
                &self.settings.value,
                self.settings.value.details_width,
            )
        } else {
            0.
        };
        self.table_width = (self.window_size.width
            - nav_width(self.nav_expanded)
            - 2. * theme::PAGE_PADDING
            - details)
            .max(0.);
        self.table_name_width =
            table_name_width_for(self.table_width, &self.settings.value.repo_table);
    }

    pub fn toggle_repo_column(&mut self, key: &str) {
        if key == "name" {
            return;
        }
        let layout = &mut self.settings.value.repo_table;
        if let Some(index) = layout.hidden.iter().position(|hidden| hidden == key) {
            layout.hidden.remove(index);
        } else {
            layout.hidden.push(key.to_owned());
        }
        let _ = self.settings.save();
        self.refresh_table_layout();
    }

    pub fn toggle_repo_full_width(&mut self) {
        let layout = &mut self.settings.value.repo_table;
        layout.full_width = !layout.full_width;
        let _ = self.settings.save();
        self.refresh_table_layout();
    }

    pub fn reset_repo_columns(&mut self) {
        self.settings.value.repo_table = gfs_settings::TableLayout::default();
        let _ = self.settings.save();
        self.refresh_table_layout();
    }

    pub fn set_repo_auto_width(&mut self, value: bool) {
        self.settings.value.repo_table.auto_width = value;
        let _ = self.settings.save();
        self.refresh_table_layout();
    }

    pub fn open_repo_header_menu(&mut self, key: &str, position: Point) {
        let items = menu_model::header_items(self, key);
        self.table_menu = Some(TableMenu {
            items,
            position,
            open_sub: None,
        });
    }

    pub fn toggle_token_menu(&mut self) {
        self.token_menu_open = !self.token_menu_open;
    }

    pub fn close_token_menu(&mut self) {
        self.token_menu_open = false;
    }

    pub fn open_repo_row_menu(&mut self, row_ix: usize, column: Option<String>, position: Point) {
        let Some(&index) = self.view.get(row_ix) else {
            return;
        };
        let Some(row) = self.repos.get(index as usize).cloned() else {
            return;
        };
        let status = self.statuses.get(&row.id).cloned();
        self.show_detail(row.id);
        let items = menu_model::row_items(self, &row, column.as_deref(), status.as_ref());
        self.table_menu = Some(TableMenu {
            items,
            position,
            open_sub: None,
        });
    }

    pub fn close_table_menu(&mut self) {
        self.table_menu = None;
    }

    pub fn table_menu_hover(&mut self, index: usize, sub: bool) {
        if sub {
            return;
        }
        let children = self
            .table_menu
            .as_ref()
            .and_then(|menu| menu.items.get(index))
            .is_some_and(|item| !item.children.is_empty());
        let next = children.then_some(index);
        if let Some(menu) = self.table_menu.as_mut()
            && menu.open_sub != next
        {
            menu.open_sub = next;
        }
    }

    pub fn table_menu_click(&mut self, index: usize, sub: bool) {
        let (disabled, separator, has_children, action) = {
            let Some(menu) = self.table_menu.as_ref() else {
                return;
            };
            let item = if sub {
                menu.open_sub
                    .and_then(|open| menu.items.get(open))
                    .and_then(|parent| parent.children.get(index))
            } else {
                menu.items.get(index)
            };
            let Some(item) = item else {
                return;
            };
            (
                item.disabled,
                item.separator,
                !item.children.is_empty(),
                item.action.clone(),
            )
        };
        if disabled || separator {
            return;
        }
        if !sub && has_children {
            if let Some(menu) = self.table_menu.as_mut() {
                menu.open_sub = Some(index);
            }
            return;
        }
        self.table_menu = None;
        if let Some(action) = action {
            self.run_table_menu_action(action);
        }
    }

    fn run_table_menu_action(&mut self, action: TableMenuAction) {
        match action {
            TableMenuAction::ShowDetail(id) => self.show_detail(id),
            TableMenuAction::OpenUrl(url) => crate::platform::open_url(&url),
            TableMenuAction::Copy(text) => {
                crate::platform::copy_to_clipboard(&text);
                self.push_toast(ToastKind::Info, "已复制到剪贴板");
            }
            TableMenuAction::Check(id) => self.check_single(id),
            TableMenuAction::ToggleSync { id, checked } => {
                self.set_sync_selected(id, checked);
            }
            TableMenuAction::Sync(id) => self.sync_single(id),
            TableMenuAction::SelectAll(checked) => self.select_all_visible(checked),
            TableMenuAction::Sort { key, descending } => self.set_sort(key, descending),
            TableMenuAction::ToggleColumn(key) => self.toggle_repo_column(&key),
            TableMenuAction::FitColumn(key) => self.fit_repo_column(&key),
            TableMenuAction::SetAutoWidth(value) => self.set_repo_auto_width(value),
            TableMenuAction::ToggleFullWidth => self.toggle_repo_full_width(),
            TableMenuAction::ResetColumns => self.reset_repo_columns(),
        }
    }

    pub fn fit_repo_column(&mut self, key: &str) {
        let width = self.fitted_width(key);
        self.settings
            .value
            .repo_table
            .widths
            .insert(key.to_owned(), width);
        let _ = self.settings.save();
        self.refresh_table_layout();
    }

    fn apply_column_width(&mut self, key: &str, width: f32) {
        let current = self
            .settings
            .value
            .repo_table
            .widths
            .get(key)
            .copied()
            .unwrap_or_else(|| table_model::default_width(key));
        if key != "name" || (current - width).abs() > 0.5 {
            self.settings
                .value
                .repo_table
                .widths
                .insert(key.to_owned(), width);
        }
        let _ = self.settings.save();
        self.refresh_table_layout();
    }

    fn fitted_width(&self, key: &str) -> f32 {
        let mut width = table_model::measure_text(
            table_model::column_label(key),
            theme::sans(),
            theme::font(12.),
        );
        if sort_key_for(key).is_some() {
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
        for cells in self.table_data.cells.iter() {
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
            "name" => Some(self.table_data.name_summary.clone()),
            "status" => Some(self.table_data.behind_summary.clone()),
            "updated" => Some(self.table_data.updated_summary.clone()),
            _ => None,
        }
    }

    pub fn set_theme(&mut self, theme: ThemePref) {
        self.theme_override = None;
        self.settings.value.theme = theme;
        let _ = self.settings.save();
        self.apply_window_style();
    }

    pub fn set_font_scale(&mut self, scale: f32) {
        self.settings.value.font_scale = scale;
        theme::set_font_scale(scale);
        let _ = self.settings.save();
    }

    pub fn set_concurrency(&mut self, amount: usize) {
        self.settings.value.concurrency = amount.clamp(2, 8);
        let _ = self.settings.save();
    }

    pub fn focus_search(&mut self) -> Task<Message> {
        self.input_focus.search = true;
        iced::widget::operation::focus(iced::advanced::widget::Id::new(SEARCH_INPUT))
    }

    pub fn clear_search(&mut self) {
        self.query.clear();
        self.rebuild_view();
    }

    pub fn load_repos(&mut self) {
        let Some(token) = self.active_token() else {
            self.set_page(Page::Tokens);
            self.push_toast(ToastKind::Error, "请先添加并选择一个 Token");
            return;
        };
        self.session = self.session.wrapping_add(1);
        self.loading = true;
        self.progress = None;
        self.repos = Arc::new(Vec::new());
        self.view = Arc::new(Vec::new());
        self.statuses = Arc::new(HashMap::new());
        self.sync_selected.clear();
        self.detail_id = None;
        self.counts = StatusCounts::default();
        self.install_table_data();
        self._runtime
            .load_repos(self.session, token, self.settings.value.concurrency);
    }

    pub fn check_status(&mut self) {
        if self.checking || self.syncing {
            return;
        }
        let Some(token) = self.active_token() else {
            self.push_toast(ToastKind::Error, "请先选择一个 Token");
            return;
        };
        let targets = self.visible_forks();
        if targets.is_empty() {
            self.push_toast(ToastKind::Info, "当前列表没有可检查的 Fork");
            return;
        }
        if self.fixture {
            for (index, row) in targets.iter().enumerate() {
                Arc::make_mut(&mut self.statuses).insert(row.id, gfs_fixture::sample_status(index));
            }
            self.checking = false;
            self.progress = None;
            self.rebuild_view();
            self.push_toast(
                ToastKind::Info,
                format!("检查完成：{} 个 Fork（fixture 模拟）", targets.len()),
            );
            return;
        }
        self.session = self.session.wrapping_add(1);
        self.checking = true;
        self.progress = Some((Phase::Check, 0, targets.len()));
        for row in &targets {
            Arc::make_mut(&mut self.statuses).insert(row.id, RepoStatus::checking());
        }
        self.install_table_data();
        self._runtime.check_status(
            self.session,
            token,
            targets,
            self.settings.value.concurrency,
        );
    }

    pub fn check_single(&mut self, id: u64) {
        if self.checking || self.syncing {
            return;
        }
        let Some(token) = self.active_token() else {
            self.push_toast(ToastKind::Error, "请先选择一个 Token");
            return;
        };
        let Some(row) = self.repos.iter().find(|row| row.id == id).cloned() else {
            return;
        };
        if self.fixture {
            Arc::make_mut(&mut self.statuses).insert(id, gfs_fixture::sample_status(id as usize));
            self.rebuild_view();
            return;
        }
        self.session = self.session.wrapping_add(1);
        self.checking = true;
        self.progress = Some((Phase::Check, 0, 1));
        Arc::make_mut(&mut self.statuses).insert(id, RepoStatus::checking());
        self.install_table_data();
        self._runtime
            .check_status(self.session, token, vec![row], 1);
    }

    pub fn sync_single(&mut self, id: u64) {
        self.sync_selected.insert(id);
        self.request_sync();
    }

    pub fn request_sync(&mut self) {
        let targets = self.sync_targets();
        if targets.is_empty() {
            self.push_toast(ToastKind::Info, "请先勾选要同步的 Fork");
            return;
        }
        self.dialog = Some(Dialog {
            kind: DialogKind::SyncConfirm,
            count: targets.len(),
        });
    }

    pub fn confirm_sync(&mut self) {
        let Some(token) = self.active_token() else {
            self.push_toast(ToastKind::Error, "请先选择一个 Token");
            return;
        };
        let targets = self.sync_targets();
        if targets.is_empty() {
            self.dialog = None;
            return;
        }
        self.dialog = None;
        if self.fixture {
            let mut updated = 0;
            let mut latest = 0;
            let mut conflict = 0;
            let mut failed = 0;
            for (index, row) in targets.iter().enumerate() {
                let status = match index % 6 {
                    0 => {
                        conflict += 1;
                        RepoStatus::problem(
                            "冲突，需手动处理",
                            "该 Fork 与上游存在合并冲突，GitHub 无法自动合并。",
                        )
                    }
                    1 => {
                        failed += 1;
                        RepoStatus::problem("同步失败", "示例错误：无法访问上游仓库。")
                    }
                    2 => {
                        latest += 1;
                        RepoStatus::latest()
                    }
                    _ => {
                        updated += 1;
                        RepoStatus::synced("已同步")
                    }
                };
                Arc::make_mut(&mut self.statuses).insert(row.id, status);
            }
            self.last_sync = (updated, latest, conflict, failed);
            self.syncing = false;
            self.progress = None;
            self.rebuild_view();
            self.push_toast(
                ToastKind::Info,
                format!(
                    "同步完成：{updated} 个已更新，{latest} 个本来最新，{conflict} 个冲突，{failed} 个失败（fixture 模拟）"
                ),
            );
            return;
        }
        self.session = self.session.wrapping_add(1);
        self.syncing = true;
        self.last_sync = (0, 0, 0, 0);
        self.progress = Some((Phase::Sync, 0, targets.len()));
        for row in &targets {
            Arc::make_mut(&mut self.statuses).insert(row.id, RepoStatus::syncing());
        }
        self.install_table_data();
        self._runtime.sync(
            self.session,
            token,
            targets,
            self.settings.value.concurrency,
        );
    }

    fn apply_events(&mut self, events: Vec<AppEvent>) {
        let mut view_dirty = false;
        let mut table_dirty = false;
        for event in events {
            match event {
                AppEvent::Loaded { session, repos } => {
                    if session != self.session {
                        continue;
                    }
                    self.repos = Arc::new(repos);
                    self.statuses = Arc::new(HashMap::new());
                    self.sync_selected.clear();
                    self.detail_id = None;
                    self.loading = false;
                    self.progress = None;
                    view_dirty = true;
                    self.push_toast(
                        ToastKind::Success,
                        format!(
                            "已加载 {} 个仓库，其中 {} 个是 Fork",
                            self.repos.len(),
                            self.repos.iter().filter(|row| row.fork).count()
                        ),
                    );
                }
                AppEvent::LoadFailed { session, error } => {
                    if session != self.session {
                        continue;
                    }
                    self.loading = false;
                    self.progress = None;
                    self.push_toast(ToastKind::Error, format!("加载失败：{}", error.message));
                    log::warn!("load repositories failed: {}", error.display_text());
                }
                AppEvent::Status {
                    session,
                    id,
                    status,
                } => {
                    if session != self.session {
                        continue;
                    }
                    Arc::make_mut(&mut self.statuses).insert(id, status);
                    view_dirty = true;
                    table_dirty = true;
                }
                AppEvent::Progress {
                    session,
                    phase,
                    done,
                    total,
                } => {
                    if session == self.session {
                        self.progress = Some((phase, done, total));
                    }
                }
                AppEvent::CheckFinished { session, total } => {
                    if session != self.session {
                        continue;
                    }
                    self.checking = false;
                    self.progress = None;
                    let behind = self
                        .statuses
                        .values()
                        .filter(|status| status.kind == StatusKind::Behind)
                        .count();
                    self.push_toast(
                        ToastKind::Info,
                        format!("检查完成：{total} 个 Fork 中 {behind} 个落后于上游"),
                    );
                }
                AppEvent::SyncResult {
                    session,
                    id,
                    outcome,
                } => {
                    if session != self.session {
                        continue;
                    }
                    let status = match outcome {
                        SyncOutcome::Updated(text) => {
                            self.last_sync.0 += 1;
                            RepoStatus::synced(text)
                        }
                        SyncOutcome::Latest => {
                            self.last_sync.1 += 1;
                            RepoStatus::latest()
                        }
                        SyncOutcome::Conflict => {
                            self.last_sync.2 += 1;
                            RepoStatus::problem(
                                "冲突，需手动处理",
                                "该 Fork 与上游存在合并冲突，GitHub 无法自动合并。请打开仓库网页手动解决冲突后再尝试同步。",
                            )
                        }
                        SyncOutcome::Failed(error) => {
                            self.last_sync.3 += 1;
                            RepoStatus::problem("同步失败", error.display_text())
                        }
                    };
                    Arc::make_mut(&mut self.statuses).insert(id, status);
                    view_dirty = true;
                    table_dirty = true;
                }
                AppEvent::SyncFinished { session, .. } => {
                    if session != self.session {
                        continue;
                    }
                    self.syncing = false;
                    self.progress = None;
                    let (updated, latest, conflict, failed) = self.last_sync;
                    self.push_toast(
                        ToastKind::Info,
                        format!(
                            "同步完成：{updated} 个已更新，{latest} 个本来最新，{conflict} 个冲突，{failed} 个失败"
                        ),
                    );
                }
            }
        }
        if view_dirty {
            self.rebuild_view();
        } else if table_dirty {
            self.install_table_data();
        }
    }

    pub fn push_toast(&mut self, kind: ToastKind, text: impl Into<String>) {
        self.toast = Some(Toast {
            kind,
            text: text.into(),
            started: Instant::now(),
        });
    }

    pub fn save_token(&mut self) {
        let name = self.token_name.trim().to_owned();
        let value = self.token_value.trim().to_owned();
        if name.is_empty() || value.is_empty() {
            self.push_toast(ToastKind::Error, "Token 名称和值都不能为空");
            return;
        }
        let editing = self.editing_token.take();
        let edited_active = editing
            .as_ref()
            .is_some_and(|id| self.vault.active_id.as_deref() == Some(id.as_str()));
        if let Some(id) = editing {
            if let Some(token) = self.vault.tokens.iter_mut().find(|token| token.id == id) {
                token.name = name;
                token.value = value;
            }
        } else {
            self.vault.add(name, value);
        }
        if let Err(error) = self.vault_store.save(&self.vault) {
            self.push_toast(ToastKind::Error, format!("Token 保存失败：{error}"));
            return;
        }
        self.token_name.clear();
        self.token_value.clear();
        self.push_toast(ToastKind::Success, "Token 已保存");
        if edited_active {
            self.load_repos();
        }
    }

    pub fn edit_token(&mut self, id: &str) {
        let Some(token) = self.vault.tokens.iter().find(|token| token.id == id) else {
            return;
        };
        self.token_name = token.name.clone();
        self.token_value = token.value.clone();
        self.editing_token = Some(id.to_owned());
    }

    pub fn cancel_edit_token(&mut self) {
        self.editing_token = None;
        self.token_name.clear();
        self.token_value.clear();
    }

    pub fn activate_token(&mut self, id: &str) {
        if self.vault.active_id.as_deref() == Some(id) {
            self.close_token_menu();
            return;
        }
        self.token_menu_open = false;
        self.vault.set_active(id);
        if let Err(error) = self.vault_store.save(&self.vault) {
            self.push_toast(ToastKind::Error, format!("Token 保存失败：{error}"));
            return;
        }
        self.load_repos();
    }

    pub fn delete_token(&mut self, id: &str) {
        let was_active = self.vault.active_id.as_deref() == Some(id);
        self.vault.remove(id);
        if let Err(error) = self.vault_store.save(&self.vault) {
            self.push_toast(ToastKind::Error, format!("Token 保存失败：{error}"));
            return;
        }
        self.dialog = None;
        self.push_toast(ToastKind::Info, "Token 已删除");
        if was_active {
            self.repos = Arc::new(Vec::new());
            self.view = Arc::new(Vec::new());
            self.statuses = Arc::new(HashMap::new());
            self.sync_selected.clear();
            self.detail_id = None;
            self.counts = StatusCounts::default();
            self.install_table_data();
            if self.active_token().is_some() {
                self.load_repos();
            } else {
                self.set_page(Page::Tokens);
            }
        }
    }

    pub fn open_delete_token(&mut self, id: &str) {
        let name = self
            .vault
            .tokens
            .iter()
            .find(|token| token.id == id)
            .map(|token| token.name.clone())
            .unwrap_or_default();
        self.dialog = Some(Dialog {
            kind: DialogKind::DeleteToken {
                id: id.to_owned(),
                name,
            },
            count: 0,
        });
    }

    pub fn confirm_dialog(&mut self) {
        let Some(dialog) = self.dialog.take() else {
            return;
        };
        match dialog.kind {
            DialogKind::SyncConfirm => self.confirm_sync(),
            DialogKind::DeleteToken { id, .. } => self.delete_token(&id),
        }
    }

    pub fn close_dialog(&mut self) {
        self.dialog = None;
    }

    /// Ctrl+C 复制当前详情仓库的名称，Ctrl+Shift+C 复制分项详情。
    pub fn copy_detail(&mut self, details: bool) -> Task<Message> {
        let Some(row) = self.detail_repo().cloned() else {
            return Task::none();
        };
        let text = if details {
            repo_details_text(&row, self.status_of(row.id))
        } else {
            row.full_name.to_string()
        };
        crate::platform::copy_to_clipboard(&text);
        self.push_toast(
            ToastKind::Info,
            if details {
                "已复制仓库详情"
            } else {
                "已复制仓库名称"
            },
        );
        Task::none()
    }

    pub fn save_window_bounds(&mut self) {
        self.settings.value.window = Some(SavedWindow {
            x: self.window_pos.map(|point| point.x).unwrap_or(0.),
            y: self.window_pos.map(|point| point.y).unwrap_or(0.),
            width: self.window_size.width,
            height: self.window_size.height,
            maximized: self.window_maximized,
        });
        let _ = self.settings.save();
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
        let typing = self.input_focus.typing();
        let escape = key == Key::Named(Named::Escape);
        if escape && self.token_menu_open {
            self.close_token_menu();
            return Task::none();
        }
        if escape && self.table_menu.is_some() {
            self.close_table_menu();
            return Task::none();
        }
        if modifiers.control() && key_matches(&key, 'f') {
            return self.focus_search();
        } else if modifiers.control() && key_matches(&key, 'b') {
            self.toggle_nav();
        } else if modifiers.control() && key == Key::Character("1".into()) {
            self.set_page(Page::Repos);
        } else if modifiers.control() && key == Key::Character("2".into()) {
            self.set_page(Page::Tokens);
        } else if modifiers.control() && key == Key::Character("3".into()) {
            self.set_page(Page::Settings);
        } else if modifiers.control() && key_matches(&key, 'a') {
            if !typing {
                self.select_all_visible(true);
            }
        } else if modifiers.control() && key_matches(&key, 'c') {
            if !typing {
                return self.copy_detail(modifiers.shift());
            }
        } else if escape {
            if self.dialog.is_some() {
                self.close_dialog();
            } else if !self.query.is_empty() {
                self.clear_search();
            }
        } else if key_matches(&key, '/') && !modifiers.control() && !modifiers.alt() && !typing {
            return self.focus_search();
        } else if key == Key::Named(Named::Space) && !typing {
            if let Some(id) = self.detail_id {
                let checked = !self.sync_selected.contains(&id);
                self.set_sync_selected(id, checked);
            }
        } else if !typing
            && self.page == Page::Repos
            && self.dialog.is_none()
            && !modifiers.control()
            && !modifiers.alt()
        {
            match key {
                Key::Named(Named::ArrowUp) => self.move_detail(-1),
                Key::Named(Named::ArrowDown) => self.move_detail(1),
                Key::Named(Named::Home) => self.select_detail_edge(false),
                Key::Named(Named::End) => self.select_detail_edge(true),
                Key::Named(Named::PageUp) => self.move_detail(-10),
                Key::Named(Named::PageDown) => self.move_detail(10),
                _ => {}
            }
        }
        Task::none()
    }

    fn global_cursor_moved(&mut self, position: Point) {
        if self.details_drag.is_some() {
            self.drag_details(position.x);
        }
    }

    fn tick(&mut self) {
        let now = Instant::now();
        if let Some(toast) = &self.toast
            && now.saturating_duration_since(toast.started) >= Duration::from_secs(5)
        {
            self.toast = None;
        }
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
        if self.details_drag.is_some() {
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
                        if let Some(position) = position
                            && self.window_position_trackable()
                        {
                            self.window_pos = Some(position);
                        }
                        self.refresh_table_layout();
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
                        self.refresh_table_layout();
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
                self.refresh_table_layout();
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
                self.apply_events(events);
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
                self.push_toast(ToastKind::Info, "已复制到剪贴板");
                Task::none()
            }
            Message::HoverControl(control, hovered) => {
                if hovered {
                    self.hovered_control = Some(control);
                } else if self.hovered_control == Some(control) {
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
                self.query = value;
                self.rebuild_view();
                Task::none()
            }
            Message::ClearSearch => {
                self.clear_search();
                iced::widget::operation::focus(iced::advanced::widget::Id::new(SEARCH_INPUT))
            }
            Message::FocusSearch => self.focus_search(),
            Message::SetOnlyForks(value) => {
                self.set_only_forks(value);
                Task::none()
            }
            Message::SetFilter(filter) => {
                self.set_filter(filter);
                Task::none()
            }
            Message::SetSort(key, descending) => {
                self.set_sort(key, descending);
                Task::none()
            }
            Message::SelectRow(id) => {
                self.select_detail(id);
                Task::none()
            }
            Message::ToggleSync(id, checked) => {
                self.set_sync_selected(id, checked);
                Task::none()
            }
            Message::SelectAll(checked) => {
                self.select_all_visible(checked);
                Task::none()
            }
            Message::LoadRepos => {
                self.load_repos();
                Task::none()
            }
            Message::CheckStatus => {
                self.check_status();
                Task::none()
            }
            Message::RequestSync => {
                self.request_sync();
                Task::none()
            }
            Message::ConfirmSync => {
                self.confirm_sync();
                Task::none()
            }
            Message::ConfirmDialog => {
                self.confirm_dialog();
                Task::none()
            }
            Message::CheckSingle(id) => {
                self.check_single(id);
                Task::none()
            }
            Message::SyncSingle(id) => {
                self.sync_single(id);
                Task::none()
            }
            Message::CloseDialog => {
                self.close_dialog();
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
                let next = if self.settings.value.theme == ThemePref::Dark {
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
                self.toggle_details();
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
                self.table_menu_hover(index, sub);
                Task::none()
            }
            Message::MenuClick { index, sub } => {
                self.table_menu_click(index, sub);
                Task::none()
            }
            Message::CloseMenu => {
                self.close_table_menu();
                Task::none()
            }
            Message::ToggleTokenMenu => {
                self.toggle_token_menu();
                Task::none()
            }
            Message::CloseTokenMenu => {
                self.close_token_menu();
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
                if self.revealed_token.as_deref() == Some(id.as_str()) {
                    self.revealed_token = None;
                } else {
                    self.revealed_token = Some(id);
                }
                Task::none()
            }
            Message::ClearInput(part) => {
                match part {
                    InputPart::Search => {
                        self.query.clear();
                        self.rebuild_view();
                    }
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
            TableEvent::SelectRow(id) => self.select_detail(id),
            TableEvent::ToggleSync(id, checked) => self.set_sync_selected(id, checked),
            TableEvent::SelectAll(checked) => self.select_all_visible(checked),
            TableEvent::Sort(key) => {
                if let Some(sort_key) = sort_key_for(&key) {
                    let descending = if self.sort.key == sort_key {
                        !self.sort.descending
                    } else {
                        false
                    };
                    self.set_sort(sort_key, descending);
                }
            }
            TableEvent::HeaderMenu { key, position } => {
                self.open_repo_header_menu(&key, position);
            }
            TableEvent::RowMenu {
                row_ix,
                column,
                position,
            } => {
                self.open_repo_row_menu(row_ix, column, position);
            }
            TableEvent::ColumnWidth { key, width } => {
                self.apply_column_width(&key, width);
            }
            TableEvent::ColumnOrder(order) => {
                let layout = self.settings.value.repo_table.clone();
                self.settings.value.repo_table.order =
                    table_model::reordered_order(&layout, &order);
                let _ = self.settings.save();
                self.refresh_table_layout();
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

fn nav_width(expanded: bool) -> f32 {
    if expanded {
        theme::NAV_WIDTH
    } else {
        theme::NAV_RAIL
    }
}

/// 详情栏宽度：不低于 300px，同时给表格至少保留固定列与最小名称列。
pub fn clamp_details_width(viewport: f32, settings: &gfs_settings::Settings, width: f32) -> f32 {
    let nav = nav_width(settings.nav_expanded);
    let fixed_columns = 36. + 140. + 100.;
    let room = viewport - nav - 2. * theme::PAGE_PADDING - fixed_columns - 200.;
    width.clamp(300., 560.).min(room.max(280.))
}

fn key_matches(key: &Key, expected: char) -> bool {
    matches!(key, Key::Character(value) if value.eq_ignore_ascii_case(expected.to_string().as_str()))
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

/// 键盘在过滤结果内移动详情行：当前行上下偏移并夹在两端；没有当前行时，
/// 向上从末尾开始、向下从首行开始。
pub fn step_index(current: Option<usize>, len: usize, delta: isize) -> Option<usize> {
    if len == 0 {
        return None;
    }
    Some(match current.filter(|index| *index < len) {
        Some(index) => (index as isize + delta).clamp(0, len as isize - 1) as usize,
        None if delta < 0 => len - 1,
        None => 0,
    })
}

/// 行点击后的详情状态：详情栏展开时再次点击同一行则取消选择并收起。
pub fn toggled_detail(current: Option<u64>, shown: bool, clicked: u64) -> (Option<u64>, bool) {
    if shown && current == Some(clicked) {
        (None, false)
    } else {
        (Some(clicked), true)
    }
}

pub fn page_label(page: Page) -> &'static str {
    match page {
        Page::Repos => "仓库",
        Page::Tokens => "令牌",
        Page::Settings => "设置",
    }
}

pub fn page_icon(page: Page) -> Icon {
    match page {
        Page::Repos => Icon::GitFork,
        Page::Tokens => Icon::KeyRound,
        Page::Settings => Icon::Settings,
    }
}

pub fn relative(updated: OffsetDateTime) -> String {
    format::relative_time(updated, OffsetDateTime::now_utc())
}

#[cfg(test)]
mod tests {
    use super::{step_index, toggled_detail};

    #[test]
    fn keyboard_moves_the_detail_row_within_the_view() {
        assert_eq!(step_index(Some(2), 5, 1), Some(3));
        assert_eq!(step_index(Some(2), 5, -1), Some(1));
        assert_eq!(step_index(Some(0), 5, -1), Some(0));
        assert_eq!(step_index(Some(4), 5, 1), Some(4));
        assert_eq!(step_index(None, 5, 1), Some(0));
        assert_eq!(step_index(None, 5, -1), Some(4));
        assert_eq!(step_index(None, 0, 1), None);
        assert_eq!(step_index(Some(9), 5, 1), Some(0));
    }

    #[test]
    fn clicking_a_row_selects_it_and_opens_the_pane() {
        assert_eq!(toggled_detail(None, false, 7), (Some(7), true));
        assert_eq!(toggled_detail(Some(3), false, 7), (Some(7), true));
        assert_eq!(toggled_detail(Some(7), true, 7), (None, false));
    }

    #[test]
    fn clicking_the_selected_row_again_closes_the_pane() {
        assert_eq!(toggled_detail(Some(7), true, 7), (None, false));
        assert_eq!(toggled_detail(Some(7), false, 7), (Some(7), true));
    }
}
