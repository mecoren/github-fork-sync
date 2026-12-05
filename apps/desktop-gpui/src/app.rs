use std::{
    cell::RefCell,
    collections::{HashMap, HashSet},
    rc::Rc,
    sync::Arc,
    time::{Duration, Instant},
};

use gpui_kit::assets::IconName;
use gpui_kit::component::{
    input::{InputEvent, InputState},
    table::{TableEvent, TableState},
};
use gpui_kit::*;
use time::OffsetDateTime;

use gfs_model::{
    RepoRow, RepoStatus, SortKey, SortOrder, StatusCounts, StatusFilter, StatusKind, format,
    status_counts, visible_indices,
};
use gfs_runtime::{AppEvent, AppRuntime, Phase, SyncOutcome};
use gfs_settings::{Page, SavedWindow, SettingsStore, ThemePref};
use gfs_vault::{Vault, VaultStore};

use crate::{
    theme::{self, Palette},
    ui::{
        dialogs::{Dialog, DialogKind},
        repo_table::{self, RepoDelegate, TableData},
        table_menu::{self, TableMenu, TableMenuAction},
        toasts::{Toast, ToastKind},
    },
};

pub struct ForkSyncApp {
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
    pub table: Option<gpui_kit::Entity<TableState<RepoDelegate>>>,
    /// 表格可用宽度，用于名称列“填满”时不依赖窗口句柄。
    pub table_width: f32,
    pub search_input: gpui_kit::Entity<InputState>,
    pub token_name_input: gpui_kit::Entity<InputState>,
    pub token_value_input: gpui_kit::Entity<InputState>,
    pub editing_token: Option<String>,
    pub revealed_token: Option<String>,
    pub dialog: Option<Dialog>,
    /// 表头/行右键菜单；与 Argus 同一套 30px 行、0 阴影面板样式。
    pub table_menu: Option<TableMenu>,
    /// 侧栏底部的 Token 快速切换列表是否展开。
    pub token_menu_open: bool,
    /// 每个表头格的窗口坐标（按列索引），表头绘制时回填，供列宽拖拽指示线使用。
    pub repo_header_bounds: Rc<RefCell<HashMap<usize, Bounds<Pixels>>>>,
    /// 指针停留的列右缘（列索引）；与 Argus 一样在边缘画主题色指示线。
    pub repo_edge_hover: Option<usize>,
    /// 正在拖拽的列右缘；拖动期间指示线保持并跟随列宽。
    pub repo_edge_drag: Option<usize>,
    /// 拖动详情栏分隔条时的起点：(按下时的指针 x, 起始宽度)。
    pub details_drag: Option<(f32, f32)>,
    pub toast: Option<Toast>,
    pub toast_id: u64,
    pub last_sync: (usize, usize, usize, usize),
    pub mica: bool,
    pub fixture: bool,
    pub window_save_generation: u64,
    pub runtime: AppRuntime,
    _subscriptions: Vec<Subscription>,
}

impl ForkSyncApp {
    pub fn new(
        window: &mut Window,
        cx: &mut Context<Self>,
        settings: SettingsStore,
        runtime: AppRuntime,
        rx: async_channel::Receiver<AppEvent>,
    ) -> Self {
        let (vault, vault_warning) = VaultStore::new().load();
        // 占位文字由界面自行绘制（13 px、ink-3），输入框本身不再画一份。
        let search_input = cx.new(|cx| InputState::new(window, cx));
        let token_name_input = cx.new(|cx| InputState::new(window, cx));
        let token_value_input = cx.new(|cx| InputState::new(window, cx));
        token_value_input.update(cx, |state, cx| state.set_masked(true, window, cx));

        let search = search_input.clone();
        let search_subscription = cx.subscribe_in(
            &search_input,
            window,
            move |this, _, event: &InputEvent, _window, cx| match event {
                InputEvent::Change => {
                    this.query = search.read(cx).value().to_string();
                    this.rebuild_view(cx);
                    cx.notify();
                }
                // 聚焦/失焦切换输入框的 2px accent 底边与白色层面。
                InputEvent::Focus | InputEvent::Blur => cx.notify(),
                _ => {}
            },
        );

        let page = std::env::args()
            .collect::<Vec<_>>()
            .windows(2)
            .find(|pair| pair[0] == "--page")
            .map(|pair| match pair[1].as_str() {
                "tokens" => Page::Tokens,
                "settings" => Page::Settings,
                _ => Page::Repos,
            })
            .unwrap_or(settings.value.start_page);
        let mut this = Self {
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
            table: None,
            table_width: 0.,
            search_input,
            token_name_input,
            token_value_input,
            editing_token: None,
            revealed_token: None,
            dialog: None,
            table_menu: None,
            token_menu_open: false,
            repo_header_bounds: Rc::new(RefCell::new(HashMap::new())),
            repo_edge_hover: None,
            repo_edge_drag: None,
            details_drag: None,
            toast: None,
            toast_id: 0,
            last_sync: (0, 0, 0, 0),
            mica: gfs_platform::supports_mica(),
            fixture: std::env::args().any(|arg| arg == "--fixture"),
            window_save_generation: 0,
            runtime,
            _subscriptions: vec![search_subscription],
        };
        if let Some(warning) = vault_warning {
            this.push_toast(ToastKind::Error, warning, cx);
        }

        let weak = cx.entity().downgrade();
        cx.spawn(async move |_, cx| {
            loop {
                let Ok(first) = rx.recv().await else {
                    break;
                };
                let mut batch = vec![first];
                while let Ok(next) = rx.try_recv() {
                    batch.push(next);
                }
                if weak
                    .update(cx, |this, cx| this.apply_events(batch, cx))
                    .is_err()
                {
                    break;
                }
                cx.background_executor()
                    .timer(Duration::from_millis(16))
                    .await;
            }
        })
        .detach();
        this
    }

    pub fn attach_table(
        &mut self,
        table: gpui_kit::Entity<TableState<RepoDelegate>>,
        cx: &mut Context<Self>,
    ) {
        // 表格回报的列宽/列顺序写回设置；列顺序由 delegate 在 move_column
        // 中立即更新，这里只负责持久化。
        let subscription =
            cx.subscribe(
                &table,
                move |this, table, event: &TableEvent, cx| match event {
                    TableEvent::ColumnWidthsChanged(widths) => {
                        let layout =
                            table.update(cx, |state, _| state.delegate_mut().apply_widths(widths));
                        this.settings.value.repo_table = layout;
                        let _ = this.settings.save();
                        this.apply_table_layout(cx);
                    }
                    TableEvent::MoveColumn(_, _) => {
                        let layout = table.read(cx).delegate().layout().clone();
                        this.settings.value.repo_table = layout;
                        let _ = this.settings.save();
                    }
                    _ => {}
                },
            );
        self._subscriptions.push(subscription);
        self.table = Some(table);
        self.repo_header_bounds.borrow_mut().clear();
        self.install_table_data(cx);
    }

    pub fn install_fixture(&mut self, cx: &mut Context<Self>) {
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
        self.rebuild_view(cx);
        self.push_toast(ToastKind::Info, "已加载 500 条模拟仓库（fixture 模式）", cx);
        cx.notify();
    }

    pub fn table_data(&self) -> Arc<TableData> {
        Arc::new(TableData::new(
            self.repos.clone(),
            self.view.clone(),
            self.statuses.clone(),
            OffsetDateTime::now_utc(),
        ))
    }

    pub fn install_table_data(&mut self, cx: &mut Context<Self>) {
        if let Some(table) = &self.table {
            let data = self.table_data();
            table.update(cx, |state, cx| {
                state.delegate_mut().data = data;
                state.refresh(cx);
                cx.notify();
            });
        }
        self.sync_table_selection(cx);
    }

    pub fn rebuild_view(&mut self, cx: &mut Context<Self>) {
        self.view = Arc::new(visible_indices(
            &self.repos,
            &self.statuses,
            &self.query,
            self.only_forks,
            self.filter,
            self.sort,
        ));
        self.counts = status_counts(&self.repos, &self.statuses, &self.query, self.only_forks);
        self.install_table_data(cx);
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

    pub fn set_sync_selected(&mut self, id: u64, checked: bool, cx: &mut Context<Self>) {
        if checked {
            self.sync_selected.insert(id);
        } else {
            self.sync_selected.remove(&id);
        }
        self.notify_table(cx);
        cx.notify();
    }

    pub fn select_all_visible(&mut self, checked: bool, cx: &mut Context<Self>) {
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
        self.notify_table(cx);
        cx.notify();
    }

    /// 点击列表行：选择该行并弹出详情栏；再次点击同一行取消选择并收起详情栏。
    /// 详情栏已收起时，任意一次点击都会重新选择并展开。
    pub fn select_detail(&mut self, id: u64, window: &Window, cx: &mut Context<Self>) {
        let (detail, shown) = toggled_detail(self.detail_id, self.settings.value.details_shown, id);
        self.detail_id = detail;
        self.settings.value.details_shown = shown;
        self.refresh_table_layout(window, cx);
        self.sync_table_selection(cx);
        self.notify_table(cx);
        cx.notify();
    }

    /// 选中并展开某行的详情，不因重复选择而收起（右键菜单与键盘使用）。
    pub fn show_detail(&mut self, id: u64, window: &Window, cx: &mut Context<Self>) {
        if self.detail_id == Some(id) && self.settings.value.details_shown {
            return;
        }
        self.detail_id = Some(id);
        self.settings.value.details_shown = true;
        self.refresh_table_layout(window, cx);
        self.sync_table_selection(cx);
        self.notify_table(cx);
        cx.notify();
    }

    /// 在当前过滤结果内移动详情行：`delta` 为 -1/1 时上下移动，
    /// `Home`/`End`/翻页由调用方换算成索引。
    pub fn move_detail(&mut self, delta: isize, window: &Window, cx: &mut Context<Self>) {
        let Some(index) = self.detail_step(delta) else {
            return;
        };
        self.set_detail_index(index, window, cx);
    }

    pub fn select_detail_edge(&mut self, last: bool, window: &Window, cx: &mut Context<Self>) {
        if self.view.is_empty() {
            return;
        }
        self.set_detail_index(if last { self.view.len() - 1 } else { 0 }, window, cx);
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

    fn set_detail_index(&mut self, index: usize, window: &Window, cx: &mut Context<Self>) {
        let Some(&row_index) = self.view.get(index) else {
            return;
        };
        let Some(row) = self.repos.get(row_index as usize) else {
            return;
        };
        self.detail_id = Some(row.id);
        let was_shown = self.settings.value.details_shown;
        self.settings.value.details_shown = true;
        if !was_shown {
            self.refresh_table_layout(window, cx);
        }
        self.sync_table_selection(cx);
        if let Some(table) = &self.table {
            table.update(cx, |state, cx| {
                state.set_selected_row(index, cx);
                state.scroll_to_row(index, cx);
            });
        }
        self.notify_table(cx);
        cx.notify();
    }

    /// 让表格组件记录的选中行跟随详情选择。组件会据此跳过选中行的悬停
    /// 底色（与 Argus 一致），并让键盘/无障碍状态与界面一致。
    fn sync_table_selection(&mut self, cx: &mut Context<Self>) {
        let Some(table) = self.table.clone() else {
            return;
        };
        let index = self.detail_id.and_then(|id| {
            self.view.iter().position(|&index| {
                self.repos
                    .get(index as usize)
                    .is_some_and(|row| row.id == id)
            })
        });
        table.update(cx, |state, cx| match index {
            Some(index) => {
                if state.selected_row() != Some(index) {
                    state.set_selected_row(index, cx);
                }
            }
            None => {
                if state.selected_row().is_some() {
                    state.clear_selection(cx);
                }
            }
        });
    }

    pub fn notify_table(&mut self, cx: &mut Context<Self>) {
        if let Some(table) = &self.table {
            table.update(cx, |_, cx| cx.notify());
        }
    }

    pub fn set_filter(&mut self, filter: StatusFilter, cx: &mut Context<Self>) {
        self.filter = filter;
        self.rebuild_view(cx);
        cx.notify();
    }

    pub fn set_only_forks(&mut self, only_forks: bool, cx: &mut Context<Self>) {
        self.only_forks = only_forks;
        self.rebuild_view(cx);
        cx.notify();
    }

    pub fn set_sort(&mut self, key: SortKey, descending: bool, cx: &mut Context<Self>) {
        self.sort = SortOrder { key, descending };
        self.rebuild_view(cx);
        cx.notify();
    }

    pub fn set_page(&mut self, page: Page, cx: &mut Context<Self>) {
        self.page = page;
        self.settings.value.start_page = page;
        let _ = self.settings.save();
        cx.notify();
    }

    pub fn toggle_nav(&mut self, window: &Window, cx: &mut Context<Self>) {
        self.nav_expanded = !self.nav_expanded;
        self.settings.value.nav_expanded = self.nav_expanded;
        let _ = self.settings.save();
        self.refresh_table_layout(window, cx);
        cx.notify();
    }

    pub fn toggle_details(&mut self, window: &Window, cx: &mut Context<Self>) {
        self.settings.value.details_shown = !self.settings.value.details_shown;
        let _ = self.settings.save();
        self.refresh_table_layout(window, cx);
        cx.notify();
    }

    pub fn begin_details_drag(&mut self, x: f32, cx: &mut Context<Self>) {
        self.details_drag = Some((x, self.settings.value.details_width));
        cx.notify();
    }

    /// 拖动详情栏左缘：宽度跟随指针，松开前不重建表格列，避免每帧刷新 500 行。
    pub fn drag_details(&mut self, x: f32, window: &Window, cx: &mut Context<Self>) {
        let Some((origin, start)) = self.details_drag else {
            return;
        };
        let width = clamp_details_width(window, self, start - (x - origin));
        if (width - self.settings.value.details_width).abs() >= 0.5 {
            self.settings.value.details_width = width;
            cx.notify();
        }
    }

    pub fn end_details_drag(&mut self, window: &Window, cx: &mut Context<Self>) {
        if self.details_drag.take().is_some() {
            let _ = self.settings.save();
            self.refresh_table_layout(window, cx);
            cx.notify();
        }
    }

    pub fn reset_details_width(&mut self, window: &Window, cx: &mut Context<Self>) {
        self.settings.value.details_width = theme::DETAILS_WIDTH;
        let _ = self.settings.save();
        self.refresh_table_layout(window, cx);
        cx.notify();
    }

    pub fn refresh_table_layout(&mut self, window: &Window, cx: &mut Context<Self>) {
        self.table_width = table_area_width(window, self);
        self.apply_table_layout(cx);
    }

    /// 用最近一次记录的表格宽度重算名称列并刷新表格。
    fn apply_table_layout(&mut self, cx: &mut Context<Self>) {
        let Some(table) = self.table.clone() else {
            return;
        };
        if self.table_width <= 0. {
            return;
        }
        let layout = self.settings.value.repo_table.clone();
        let name_width = table_name_width_for(self.table_width, self);
        let changed = table.update(cx, |state, cx| {
            let changed = state.delegate_mut().apply_layout(layout, name_width);
            if changed {
                state.refresh(cx);
                cx.notify();
            }
            changed
        });
        if changed {
            // 列集合变了（显示/隐藏/重排），旧表头坐标不再可用。
            self.repo_header_bounds.borrow_mut().clear();
        }
    }

    /// 指针附近的列右缘：与 Argus 相同，命中边界两侧 5px，只在表头带内生效。
    pub fn track_repo_column_edge(&mut self, position: Point<Pixels>, cx: &mut Context<Self>) {
        if self.repo_edge_drag.is_some() {
            return;
        }
        let hover = {
            let bounds = self.repo_header_bounds.borrow();
            nearest_header_edge(&bounds, position)
        };
        if hover != self.repo_edge_hover {
            self.repo_edge_hover = hover;
            cx.notify();
        }
    }

    /// 在列缘按下左键：指示线固定在这条边上，直到松开。
    pub fn begin_repo_column_drag(&mut self, cx: &mut Context<Self>) {
        if self.repo_edge_hover.is_some() && self.repo_edge_drag != self.repo_edge_hover {
            self.repo_edge_drag = self.repo_edge_hover;
            cx.notify();
        }
    }

    /// 松开左键：结束拖动，并按松手位置重新判断指针是否仍停在列缘上。
    pub fn end_repo_column_drag(&mut self, position: Point<Pixels>, cx: &mut Context<Self>) {
        if self.repo_edge_drag.take().is_some() {
            let hover = {
                let bounds = self.repo_header_bounds.borrow();
                nearest_header_edge(&bounds, position)
            };
            self.repo_edge_hover = hover;
            cx.notify();
        }
    }

    /// 显示或隐藏一列；名称列不可隐藏。
    pub fn toggle_repo_column(&mut self, key: &str, window: &Window, cx: &mut Context<Self>) {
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
        self.refresh_table_layout(window, cx);
        cx.notify();
    }

    pub fn toggle_repo_full_width(&mut self, window: &Window, cx: &mut Context<Self>) {
        let layout = &mut self.settings.value.repo_table;
        layout.full_width = !layout.full_width;
        let _ = self.settings.save();
        self.refresh_table_layout(window, cx);
        cx.notify();
    }

    pub fn reset_repo_columns(&mut self, window: &Window, cx: &mut Context<Self>) {
        self.settings.value.repo_table = gfs_settings::TableLayout::default();
        let _ = self.settings.save();
        self.refresh_table_layout(window, cx);
        cx.notify();
    }

    pub fn set_repo_auto_width(&mut self, value: bool, window: &Window, cx: &mut Context<Self>) {
        self.settings.value.repo_table.auto_width = value;
        let _ = self.settings.save();
        self.refresh_table_layout(window, cx);
        cx.notify();
    }

    /// 打开表头右键菜单。菜单项在打开时按当前排序/列设置生成。
    pub fn open_repo_header_menu(
        &mut self,
        key: &str,
        position: Point<Pixels>,
        cx: &mut Context<Self>,
    ) {
        let items = table_menu::header_items(self, key);
        self.table_menu = Some(TableMenu {
            items,
            position,
            open_sub: None,
        });
        cx.notify();
    }

    /// 侧栏底部用户名：展开/收起 Token 快速切换列表（Argus select 样式）。
    pub fn toggle_token_menu(&mut self, cx: &mut Context<Self>) {
        self.token_menu_open = !self.token_menu_open;
        cx.notify();
    }

    pub fn close_token_menu(&mut self, cx: &mut Context<Self>) {
        if self.token_menu_open {
            self.token_menu_open = false;
            cx.notify();
        }
    }

    /// 右键行：先选中该行，再在指针位置打开菜单。
    pub fn open_repo_row_menu(
        &mut self,
        row_ix: usize,
        column: Option<String>,
        position: Point<Pixels>,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        let Some(&index) = self.view.get(row_ix) else {
            return;
        };
        let Some(row) = self.repos.get(index as usize).cloned() else {
            return;
        };
        let status = self.statuses.get(&row.id).cloned();
        self.show_detail(row.id, window, cx);
        let items = table_menu::row_items(self, &row, column.as_deref(), status.as_ref());
        self.table_menu = Some(TableMenu {
            items,
            position,
            open_sub: None,
        });
        cx.notify();
    }

    pub fn close_table_menu(&mut self, cx: &mut Context<Self>) {
        if self.table_menu.take().is_some() {
            cx.notify();
        }
    }

    /// 悬停主菜单项：有子菜单时打开它，普通项则收起已打开的子菜单。
    pub fn table_menu_hover(&mut self, index: usize, sub: bool, cx: &mut Context<Self>) {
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
            cx.notify();
        }
    }

    pub fn table_menu_click(
        &mut self,
        index: usize,
        sub: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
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
            cx.notify();
            return;
        }
        self.table_menu = None;
        if let Some(action) = action {
            self.run_table_menu_action(action, window, cx);
        }
        cx.notify();
    }

    fn run_table_menu_action(
        &mut self,
        action: TableMenuAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match action {
            TableMenuAction::ShowDetail(id) => self.show_detail(id, window, cx),
            TableMenuAction::OpenUrl(url) => cx.open_url(&url),
            TableMenuAction::Copy(text) => {
                cx.write_to_clipboard(ClipboardItem::new_string(text));
                self.push_toast(ToastKind::Info, "已复制到剪贴板", cx);
            }
            TableMenuAction::Check(id) => self.check_single(id, cx),
            TableMenuAction::ToggleSync { id, checked } => {
                self.set_sync_selected(id, checked, cx);
            }
            TableMenuAction::Sync(id) => self.sync_single(id, cx),
            TableMenuAction::SelectAll(checked) => self.select_all_visible(checked, cx),
            TableMenuAction::Sort { key, descending } => self.set_sort(key, descending, cx),
            TableMenuAction::ToggleColumn(key) => self.toggle_repo_column(&key, window, cx),
            TableMenuAction::FitColumn(key) => {
                if let Some(table) = self.table.clone() {
                    let index = table.read(cx).delegate().column_index(&key);
                    if let Some(index) = index {
                        table.update(cx, |state, cx| {
                            state.fit_col(index, window, cx);
                        });
                    }
                }
            }
            TableMenuAction::SetAutoWidth(value) => self.set_repo_auto_width(value, window, cx),
            TableMenuAction::ToggleFullWidth => self.toggle_repo_full_width(window, cx),
            TableMenuAction::ResetColumns => self.reset_repo_columns(window, cx),
        }
    }

    pub fn set_theme(&mut self, theme: ThemePref, window: &mut Window, cx: &mut Context<Self>) {
        self.settings.value.theme = theme;
        let _ = self.settings.save();
        theme::apply(resolve_theme(theme, window), window, cx);
        cx.notify();
    }

    pub fn set_font_scale(&mut self, scale: f32, _window: &mut Window, cx: &mut Context<Self>) {
        self.settings.value.font_scale = scale;
        theme::set_font_scale(scale);
        let _ = self.settings.save();
        cx.notify();
    }

    pub fn set_concurrency(&mut self, amount: usize, cx: &mut Context<Self>) {
        self.settings.value.concurrency = amount.clamp(2, 8);
        let _ = self.settings.save();
        cx.notify();
    }

    pub fn focus_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.search_input
            .update(cx, |state, cx| state.focus(window, cx));
    }

    pub fn clear_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.search_input
            .update(cx, |state, cx| state.set_value("", window, cx));
        self.query.clear();
        self.rebuild_view(cx);
        cx.notify();
    }

    pub fn load_repos(&mut self, cx: &mut Context<Self>) {
        let Some(token) = self.active_token() else {
            self.set_page(Page::Tokens, cx);
            self.push_toast(ToastKind::Error, "请先添加并选择一个 Token", cx);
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
        self.install_table_data(cx);
        self.runtime
            .load_repos(self.session, token, self.settings.value.concurrency);
        cx.notify();
    }

    pub fn check_status(&mut self, cx: &mut Context<Self>) {
        if self.checking || self.syncing {
            return;
        }
        let Some(token) = self.active_token() else {
            self.push_toast(ToastKind::Error, "请先选择一个 Token", cx);
            return;
        };
        let targets = self.visible_forks();
        if targets.is_empty() {
            self.push_toast(ToastKind::Info, "当前列表没有可检查的 Fork", cx);
            return;
        }
        if self.fixture {
            for (index, row) in targets.iter().enumerate() {
                Arc::make_mut(&mut self.statuses).insert(row.id, gfs_fixture::sample_status(index));
            }
            self.checking = false;
            self.progress = None;
            self.rebuild_view(cx);
            self.push_toast(
                ToastKind::Info,
                format!("检查完成：{} 个 Fork（fixture 模拟）", targets.len()),
                cx,
            );
            cx.notify();
            return;
        }
        self.session = self.session.wrapping_add(1);
        self.checking = true;
        self.progress = Some((Phase::Check, 0, targets.len()));
        for row in &targets {
            Arc::make_mut(&mut self.statuses).insert(row.id, RepoStatus::checking());
        }
        self.install_table_data(cx);
        self.runtime.check_status(
            self.session,
            token,
            targets,
            self.settings.value.concurrency,
        );
        cx.notify();
    }

    pub fn check_single(&mut self, id: u64, cx: &mut Context<Self>) {
        if self.checking || self.syncing {
            return;
        }
        let Some(token) = self.active_token() else {
            self.push_toast(ToastKind::Error, "请先选择一个 Token", cx);
            return;
        };
        let Some(row) = self.repos.iter().find(|row| row.id == id).cloned() else {
            return;
        };
        if self.fixture {
            Arc::make_mut(&mut self.statuses).insert(id, gfs_fixture::sample_status(id as usize));
            self.rebuild_view(cx);
            cx.notify();
            return;
        }
        self.session = self.session.wrapping_add(1);
        self.checking = true;
        self.progress = Some((Phase::Check, 0, 1));
        Arc::make_mut(&mut self.statuses).insert(id, RepoStatus::checking());
        self.install_table_data(cx);
        self.runtime.check_status(self.session, token, vec![row], 1);
        cx.notify();
    }

    pub fn sync_single(&mut self, id: u64, cx: &mut Context<Self>) {
        if !self.sync_selected.contains(&id) {
            self.sync_selected.insert(id);
        }
        self.request_sync(cx);
    }

    pub fn request_sync(&mut self, cx: &mut Context<Self>) {
        let targets = self.sync_targets();
        if targets.is_empty() {
            self.push_toast(ToastKind::Info, "请先勾选要同步的 Fork", cx);
            return;
        }
        self.dialog = Some(Dialog {
            kind: DialogKind::SyncConfirm,
            count: targets.len(),
        });
        cx.notify();
    }

    pub fn confirm_sync(&mut self, cx: &mut Context<Self>) {
        let Some(token) = self.active_token() else {
            self.push_toast(ToastKind::Error, "请先选择一个 Token", cx);
            return;
        };
        let targets = self.sync_targets();
        if targets.is_empty() {
            self.dialog = None;
            cx.notify();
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
            self.rebuild_view(cx);
            self.push_toast(
                ToastKind::Info,
                format!(
                    "同步完成：{updated} 个已更新，{latest} 个本来最新，{conflict} 个冲突，{failed} 个失败（fixture 模拟）"
                ),
                cx,
            );
            cx.notify();
            return;
        }
        self.session = self.session.wrapping_add(1);
        self.syncing = true;
        self.last_sync = (0, 0, 0, 0);
        self.progress = Some((Phase::Sync, 0, targets.len()));
        for row in &targets {
            Arc::make_mut(&mut self.statuses).insert(row.id, RepoStatus::syncing());
        }
        self.install_table_data(cx);
        self.runtime.sync(
            self.session,
            token,
            targets,
            self.settings.value.concurrency,
        );
        cx.notify();
    }

    fn apply_events(&mut self, events: Vec<AppEvent>, cx: &mut Context<Self>) {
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
                        cx,
                    );
                }
                AppEvent::LoadFailed { session, error } => {
                    if session != self.session {
                        continue;
                    }
                    self.loading = false;
                    self.progress = None;
                    self.push_toast(ToastKind::Error, format!("加载失败：{}", error.message), cx);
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
                        cx,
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
                AppEvent::SyncFinished {
                    session,
                    updated,
                    latest,
                    conflict,
                    failed,
                } => {
                    if session != self.session {
                        continue;
                    }
                    self.syncing = false;
                    self.progress = None;
                    let _ = (updated, latest, conflict, failed);
                    let (updated, latest, conflict, failed) = self.last_sync;
                    self.push_toast(
                        ToastKind::Info,
                        format!(
                            "同步完成：{updated} 个已更新，{latest} 个本来最新，{conflict} 个冲突，{failed} 个失败"
                        ),
                        cx,
                    );
                }
            }
        }
        if view_dirty {
            self.rebuild_view(cx);
        } else if table_dirty {
            self.install_table_data(cx);
        }
        cx.notify();
    }

    pub fn push_toast(
        &mut self,
        kind: ToastKind,
        text: impl Into<SharedString>,
        cx: &mut Context<Self>,
    ) {
        self.toast_id = self.toast_id.wrapping_add(1);
        let id = self.toast_id;
        self.toast = Some(Toast {
            id,
            kind,
            text: text.into(),
        });
        let weak = cx.entity().downgrade();
        cx.spawn(async move |_, cx| {
            cx.background_executor().timer(Duration::from_secs(5)).await;
            let _ = weak.update(cx, |this, cx| {
                if this.toast.as_ref().is_some_and(|toast| toast.id == id) {
                    this.toast = None;
                    cx.notify();
                }
            });
        })
        .detach();
        cx.notify();
    }

    pub fn save_token(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let name = self.token_name_input.read(cx).value().trim().to_owned();
        let value = self.token_value_input.read(cx).value().trim().to_owned();
        if name.is_empty() || value.is_empty() {
            self.push_toast(ToastKind::Error, "Token 名称和值都不能为空", cx);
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
            self.push_toast(ToastKind::Error, format!("Token 保存失败：{error}"), cx);
            return;
        }
        self.token_name_input
            .update(cx, |state, cx| state.set_value("", window, cx));
        self.token_value_input
            .update(cx, |state, cx| state.set_value("", window, cx));
        self.push_toast(ToastKind::Success, "Token 已保存", cx);
        if edited_active {
            self.load_repos(cx);
        }
        cx.notify();
    }

    pub fn edit_token(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(token) = self.vault.tokens.iter().find(|token| token.id == id) else {
            return;
        };
        let (name, value) = (token.name.clone(), token.value.clone());
        self.editing_token = Some(id.to_owned());
        self.token_name_input
            .update(cx, |state, cx| state.set_value(name, window, cx));
        self.token_value_input
            .update(cx, |state, cx| state.set_value(value, window, cx));
        cx.notify();
    }

    pub fn cancel_edit_token(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.editing_token = None;
        self.token_name_input
            .update(cx, |state, cx| state.set_value("", window, cx));
        self.token_value_input
            .update(cx, |state, cx| state.set_value("", window, cx));
        cx.notify();
    }

    pub fn activate_token(&mut self, id: &str, cx: &mut Context<Self>) {
        // 重复点击当前 Token 时只收起列表，不重新拉取仓库。
        if self.vault.active_id.as_deref() == Some(id) {
            self.close_token_menu(cx);
            return;
        }
        self.token_menu_open = false;
        self.vault.set_active(id);
        if let Err(error) = self.vault_store.save(&self.vault) {
            self.push_toast(ToastKind::Error, format!("Token 保存失败：{error}"), cx);
            return;
        }
        self.load_repos(cx);
    }

    pub fn delete_token(&mut self, id: &str, cx: &mut Context<Self>) {
        let was_active = self.vault.active_id.as_deref() == Some(id);
        self.vault.remove(id);
        if let Err(error) = self.vault_store.save(&self.vault) {
            self.push_toast(ToastKind::Error, format!("Token 保存失败：{error}"), cx);
            return;
        }
        self.dialog = None;
        self.push_toast(ToastKind::Info, "Token 已删除", cx);
        if was_active {
            self.repos = Arc::new(Vec::new());
            self.view = Arc::new(Vec::new());
            self.statuses = Arc::new(HashMap::new());
            self.sync_selected.clear();
            self.detail_id = None;
            self.counts = StatusCounts::default();
            self.install_table_data(cx);
            if self.active_token().is_some() {
                self.load_repos(cx);
            } else {
                self.set_page(Page::Tokens, cx);
            }
        }
        cx.notify();
    }

    pub fn open_delete_token(&mut self, id: &str, cx: &mut Context<Self>) {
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
        cx.notify();
    }

    pub fn confirm_dialog(&mut self, cx: &mut Context<Self>) {
        let Some(dialog) = self.dialog.take() else {
            return;
        };
        match dialog.kind {
            DialogKind::SyncConfirm => self.confirm_sync(cx),
            DialogKind::DeleteToken { id, .. } => self.delete_token(&id, cx),
        }
    }

    pub fn close_dialog(&mut self, cx: &mut Context<Self>) {
        self.dialog = None;
        cx.notify();
    }

    pub fn handle_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let key = event.keystroke.key.as_str();
        let modifiers = event.keystroke.modifiers;
        if key == "escape" && self.token_menu_open {
            self.close_token_menu(cx);
            cx.stop_propagation();
            return;
        }
        if key == "escape" && self.table_menu.is_some() {
            self.close_table_menu(cx);
            cx.stop_propagation();
            return;
        }
        let typing = self
            .search_input
            .read(cx)
            .focus_handle(cx)
            .is_focused(window)
            || self
                .token_name_input
                .read(cx)
                .focus_handle(cx)
                .is_focused(window)
            || self
                .token_value_input
                .read(cx)
                .focus_handle(cx)
                .is_focused(window);
        if modifiers.control && key.eq_ignore_ascii_case("f") {
            self.focus_search(window, cx);
            cx.stop_propagation();
        } else if modifiers.control && key.eq_ignore_ascii_case("b") {
            self.toggle_nav(window, cx);
            cx.stop_propagation();
        } else if modifiers.control && key == "1" {
            self.set_page(Page::Repos, cx);
            cx.stop_propagation();
        } else if modifiers.control && key == "2" {
            self.set_page(Page::Tokens, cx);
            cx.stop_propagation();
        } else if modifiers.control && key == "3" {
            self.set_page(Page::Settings, cx);
            cx.stop_propagation();
        } else if modifiers.control && key.eq_ignore_ascii_case("a") {
            if !typing {
                self.select_all_visible(true, cx);
                cx.stop_propagation();
            }
        } else if modifiers.control && key.eq_ignore_ascii_case("c") {
            if !typing {
                self.copy_detail(modifiers.shift, cx);
                cx.stop_propagation();
            }
        } else if key == "escape" {
            if self.dialog.is_some() {
                self.close_dialog(cx);
            } else if !self.query.is_empty() {
                self.clear_search(window, cx);
            }
            cx.stop_propagation();
        } else if key == "/" && !modifiers.control && !modifiers.alt && !typing {
            self.focus_search(window, cx);
            cx.stop_propagation();
        } else if key == "space" && !typing {
            if let Some(id) = self.detail_id {
                let checked = !self.sync_selected.contains(&id);
                self.set_sync_selected(id, checked, cx);
            }
            cx.stop_propagation();
        } else if !typing
            && self.page == Page::Repos
            && self.dialog.is_none()
            && !modifiers.control
            && !modifiers.alt
        {
            match key {
                "up" => {
                    self.move_detail(-1, window, cx);
                    cx.stop_propagation();
                }
                "down" => {
                    self.move_detail(1, window, cx);
                    cx.stop_propagation();
                }
                "home" => {
                    self.select_detail_edge(false, window, cx);
                    cx.stop_propagation();
                }
                "end" => {
                    self.select_detail_edge(true, window, cx);
                    cx.stop_propagation();
                }
                "pageup" => {
                    self.move_detail(-10, window, cx);
                    cx.stop_propagation();
                }
                "pagedown" => {
                    self.move_detail(10, window, cx);
                    cx.stop_propagation();
                }
                _ => {}
            }
        }
    }

    /// Ctrl+C 复制当前详情仓库的名称，Ctrl+Shift+C 复制分项详情。
    pub fn copy_detail(&mut self, details: bool, cx: &mut Context<Self>) {
        let Some(row) = self.detail_repo().cloned() else {
            return;
        };
        let text = if details {
            repo_table::repo_details_text(&row, self.status_of(row.id))
        } else {
            row.full_name.to_string()
        };
        cx.write_to_clipboard(ClipboardItem::new_string(text));
        self.push_toast(
            ToastKind::Info,
            if details {
                "已复制仓库详情"
            } else {
                "已复制仓库名称"
            },
            cx,
        );
    }

    pub fn save_window_bounds(&mut self, window: &Window, cx: &mut Context<Self>) {
        let bounds = window.bounds();
        let maximized = window.is_maximized();
        self.settings.value.window = Some(SavedWindow {
            x: f32::from(bounds.origin.x),
            y: f32::from(bounds.origin.y),
            width: f32::from(bounds.size.width),
            height: f32::from(bounds.size.height),
            maximized,
        });
        self.refresh_table_layout(window, cx);
        self.window_save_generation = self.window_save_generation.wrapping_add(1);
        let generation = self.window_save_generation;
        let weak = cx.entity().downgrade();
        cx.spawn(async move |_, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(400))
                .await;
            let _ = weak.update(cx, |this, _cx| {
                if this.window_save_generation == generation {
                    let _ = this.settings.save();
                }
            });
        })
        .detach();
    }
}

/// 详情栏宽度的上下限：不低于 300px，同时给表格至少保留固定列与最小名称列。
pub fn clamp_details_width(window: &Window, app: &ForkSyncApp, width: f32) -> f32 {
    let nav = if app.nav_expanded {
        theme::NAV_WIDTH
    } else {
        theme::NAV_RAIL
    };
    let viewport = f32::from(window.viewport_size().width);
    let fixed_columns = 36. + 140. + 100.;
    let room = viewport - nav - 2. * theme::PAGE_PADDING - fixed_columns - 200.;
    width.clamp(300., 560.).min(room.max(280.))
}

/// 表格卡片可用的宽度：窗口减去导航、页面内边距与详情栏。
fn table_area_width(window: &Window, app: &ForkSyncApp) -> f32 {
    let nav = if app.nav_expanded {
        theme::NAV_WIDTH
    } else {
        theme::NAV_RAIL
    };
    let details = if app.settings.value.details_shown {
        clamp_details_width(window, app, app.settings.value.details_width)
    } else {
        0.
    };
    (f32::from(window.viewport_size().width) - nav - 2. * theme::PAGE_PADDING - details).max(0.)
}

/// 名称列在 `table_width` 下的宽度：未手动拖过且开启“填满”时吸收其余列
/// 之外的剩余空间，否则使用手动宽度或默认宽度。
fn table_name_width_for(table_width: f32, app: &ForkSyncApp) -> f32 {
    let layout = &app.settings.value.repo_table;
    let base = layout
        .width("name")
        .unwrap_or(repo_table::DEFAULT_NAME_WIDTH);
    if !layout.auto_width || layout.width("name").is_some() || !layout.full_width {
        return base.clamp(repo_table::NAME_MIN_WIDTH, repo_table::NAME_MAX_WIDTH);
    }
    let others = repo_table::SELECT_WIDTH
        + layout
            .order
            .iter()
            .filter(|key| key.as_str() != "name" && !layout.is_hidden(key))
            .map(|key| {
                layout
                    .width(key)
                    .unwrap_or_else(|| repo_table::default_width(key))
            })
            .sum::<f32>();
    (table_width - others)
        .max(base)
        .clamp(repo_table::NAME_MIN_WIDTH, repo_table::NAME_MAX_WIDTH)
}

/// 指针最近的表头列右缘：与 Argus 一样命中边界两侧 5px，且只认表头带内的点。
fn nearest_header_edge(
    bounds: &HashMap<usize, Bounds<Pixels>>,
    position: Point<Pixels>,
) -> Option<usize> {
    const EDGE_REACH: f32 = 4.;
    let x = f32::from(position.x);
    bounds
        .iter()
        .filter(|(_, bounds)| position.y >= bounds.top() && position.y <= bounds.bottom())
        .filter_map(|(index, bounds)| {
            let distance = (f32::from(bounds.right()) - x).abs();
            (distance <= EDGE_REACH).then_some((*index, distance))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(index, _)| index)
}

/// 名称列在窗口当前宽度下的目标宽度（lib 初始化表格时使用）。
pub fn table_name_width(window: &Window, app: &ForkSyncApp) -> f32 {
    table_name_width_for(table_area_width(window, app), app)
}

/// 键盘在过滤结果内移动详情行：当前行上下偏移并夹在两端；没有当前行时，
/// 向上从末尾开始、向下从首行开始。
fn step_index(current: Option<usize>, len: usize, delta: isize) -> Option<usize> {
    if len == 0 {
        return None;
    }
    Some(match current.filter(|index| *index < len) {
        Some(index) => (index as isize + delta).clamp(0, len as isize - 1) as usize,
        None if delta < 0 => len - 1,
        None => 0,
    })
}

/// 行点击后的详情状态：详情栏展开时再次点击同一行则取消选择并收起；
/// 其余情况都选中该行并展开详情栏。
fn toggled_detail(current: Option<u64>, shown: bool, clicked: u64) -> (Option<u64>, bool) {
    if shown && current == Some(clicked) {
        (None, false)
    } else {
        (Some(clicked), true)
    }
}

pub fn resolve_theme(preference: ThemePref, window: &Window) -> gpui_kit::component::ThemeMode {
    use gpui_kit::component::ThemeMode;
    match preference {
        ThemePref::Light => ThemeMode::Light,
        ThemePref::Dark => ThemeMode::Dark,
        ThemePref::System => match window.appearance() {
            WindowAppearance::Dark | WindowAppearance::VibrantDark => ThemeMode::Dark,
            _ => ThemeMode::Light,
        },
    }
}

impl Render for ForkSyncApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // 图标悬浮动效跟随系统“减少动态效果”设置；记录根视图供悬浮探针请求重绘。
        crate::ui::icon_motion::set_still(cx.reduce_motion());
        crate::ui::icon_motion::set_view(cx.entity_id());
        let palette = Palette::current(cx);
        let page = match self.page {
            Page::Repos => crate::ui::repo_page::render(self, window, cx),
            Page::Tokens => crate::ui::tokens_page::render(self, window, cx),
            Page::Settings => crate::ui::settings_page::render(self, window, cx),
        };
        div()
            .size_full()
            .relative()
            .flex()
            .flex_col()
            .text_size(theme::font(theme::BASE_FONT))
            .line_height(theme::line_height())
            .text_color(palette.ink)
            .bg(if self.mica {
                gpui_kit::gpui::transparent_black()
            } else {
                palette.background
            })
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                this.handle_key(event, window, cx)
            }))
            .child(crate::ui::titlebar::render(self, window, cx))
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .child(crate::ui::nav::render(self, window, cx))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .min_h_0()
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .flex_1()
                                    .min_h_0()
                                    .relative()
                                    .overflow_hidden()
                                    .child({
                                        // 切换页面时做一次 160ms 的淡入上浮，与 Argus 的页面入场一致。
                                        let enter = page_enter(self.page, window, cx);
                                        div()
                                            .size_full()
                                            .opacity(0.4 + 0.6 * enter)
                                            .relative()
                                            .top(px((1. - enter) * 6.))
                                            .child(page)
                                    }),
                            )
                            .child(crate::ui::statusbar::render(self, cx)),
                    ),
            )
            .children(crate::ui::dialogs::render(self, window, cx))
            .children(crate::ui::toasts::render(self, cx))
            .children(crate::ui::nav::render_token_menu(self, window, cx))
            .children(crate::ui::table_menu::render(self, window, cx))
    }
}

/// 页面入场进度 0→1：页面变化时重置计时，渲染期间按需请求下一帧。
fn page_enter(page: Page, window: &mut Window, cx: &mut App) -> f32 {
    let state = window.use_keyed_state("page-enter", cx, |_, _| (page, Instant::now()));
    let (previous, started) = *state.read(cx);
    let started = if previous != page {
        let now = Instant::now();
        state.update(cx, |state, _| *state = (page, now));
        now
    } else {
        started
    };
    if cx.reduce_motion() {
        return 1.;
    }
    let progress = (Instant::now().duration_since(started).as_secs_f32() / 0.16).min(1.);
    if progress < 1. {
        window.request_animation_frame();
    }
    let remainder = 1. - progress;
    1. - remainder * remainder * remainder
}

pub fn relative(updated: OffsetDateTime) -> String {
    format::relative_time(updated, OffsetDateTime::now_utc())
}

pub fn page_label(page: Page) -> &'static str {
    match page {
        Page::Repos => "仓库",
        Page::Tokens => "令牌",
        Page::Settings => "设置",
    }
}

pub fn page_icon(page: Page) -> IconName {
    match page {
        Page::Repos => IconName::GitFork,
        Page::Tokens => IconName::KeyRound,
        Page::Settings => IconName::Settings,
    }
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
        // 详情栏展开时，同一行的第二次点击取消选择并收起。
        assert_eq!(toggled_detail(Some(7), true, 7), (None, false));
        // 详情栏被工具栏收起后，再点同一行应重新展开而不是继续收起。
        assert_eq!(toggled_detail(Some(7), false, 7), (Some(7), true));
    }
}
