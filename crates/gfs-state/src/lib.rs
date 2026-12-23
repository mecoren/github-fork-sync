//! 与 UI 框架无关的应用状态机：页面与导航、详情选择、筛选排序、检查/同步流程、
//! Token 管理、右键菜单数据、快捷键和 Toast。各桌面端只负责把这些状态画出来，
//! 并把用户操作转交给这里的命令。
//!
//! 移植自 GPUI 端的 `ForkSyncApp`；去掉 GPUI 实体/窗口类型后的差异：
//! - 窗口相关的副作用（打开链接、写剪贴板、聚焦搜索）改为 [`Effect`] 队列，由各端执行；
//! - 表格滚动位置不在状态里，键盘移动详情行时写入 `pending_scroll_to_row`，由 UI 消费。

pub mod icon_name;
pub mod layout;
pub mod motion;
pub mod state_table;

pub use icon_name::{Icon, MotionKind};
pub use state_table::*;

use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
    time::{Duration, Instant},
};

use async_channel::Receiver;
use gfs_model::{
    RepoRow, RepoStatus, SortKey, SortOrder, StatusCounts, StatusFilter, StatusKind, status_counts,
    visible_indices,
};
use gfs_runtime::{AppEvent, AppRuntime, Phase, SyncOutcome};
use gfs_settings::{Page, SavedWindow, SettingsStore, SkinPref, TableLayout, ThemePref};
use gfs_vault::{Vault, VaultStore};
use time::OffsetDateTime;

// 表格相关类型已由 `pub use state_table::*` 引入作用域，这里只需补布局常量。
use crate::layout::{DETAILS_WIDTH, NAV_RAIL, NAV_WIDTH, PAGE_PADDING};

const TOAST_LIFETIME: Duration = Duration::from_secs(5);

#[derive(Clone)]
pub enum Effect {
    OpenUrl(String),
    CopyText(String),
    FocusSearch,
    FitColumn(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToastKind {
    Info,
    Success,
    Error,
}

pub struct Toast {
    pub id: u64,
    pub kind: ToastKind,
    pub text: String,
    pub deadline: Instant,
}

#[derive(Clone)]
pub enum DialogKind {
    SyncConfirm,
    DeleteToken { id: String, name: String },
}

pub struct Dialog {
    pub kind: DialogKind,
    pub count: usize,
}

pub struct TableMenuState {
    pub items: Vec<TableMenuItem>,
    pub position: (f32, f32),
    pub open_sub: Option<usize>,
    /// 菜单标题：表头菜单为「列名 列」，行菜单为仓库全名。移动端底部面板需要它。
    pub heading: String,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct KeyMods {
    pub control: bool,
    pub shift: bool,
    pub alt: bool,
}

/// 启动选项。桌面端仍从命令行推导；移动端没有命令行，由 FFI 直接传入。
#[derive(Clone, Copy, Debug)]
pub struct AppOptions {
    pub page: Page,
    pub fixture: bool,
}

impl AppOptions {
    /// 桌面端兼容入口：`--fixture` 与起始页。
    pub fn from_env(page: Page) -> Self {
        Self {
            page,
            fixture: std::env::args().any(|arg| arg == "--fixture"),
        }
    }
}

pub struct AppState {
    pub page: Page,
    pub nav_expanded: bool,
    pub vault: Vault,
    pub vault_store: VaultStore,
    pub settings: SettingsStore,
    /// 启动参数指定的临时主题，只影响本次运行，不写入设置文件。
    pub theme_override: Option<ThemePref>,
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
    pub table_width: f32,
    pub viewport_width: f32,
    pub editing_token: Option<String>,
    pub revealed_token: Option<String>,
    pub dialog: Option<Dialog>,
    pub table_menu: Option<TableMenuState>,
    pub token_menu_open: bool,
    pub token_menu_suppress_close: bool,
    pub token_menu_opened_at: Instant,
    pub toast: Option<Toast>,
    pub toast_id: u64,
    pub last_sync: (usize, usize, usize, usize),
    pub fixture: bool,
    pub table: Arc<TableData>,
    pub pending_scroll_to_row: Option<usize>,
    pub effects: Vec<Effect>,
    pub details_drag: Option<(f32, f32)>,
    pub runtime: AppRuntime,
    pub rx: Receiver<AppEvent>,
}

impl AppState {
    pub fn new(
        settings: SettingsStore,
        vault: Vault,
        vault_store: VaultStore,
        runtime: AppRuntime,
        rx: Receiver<AppEvent>,
        page: Page,
    ) -> Self {
        Self::with_options(
            settings,
            vault,
            vault_store,
            runtime,
            rx,
            AppOptions::from_env(page),
        )
    }

    pub fn with_options(
        settings: SettingsStore,
        vault: Vault,
        vault_store: VaultStore,
        runtime: AppRuntime,
        rx: Receiver<AppEvent>,
        options: AppOptions,
    ) -> Self {
        let fixture = options.fixture;
        let empty_rows = Arc::new(Vec::new());
        let empty_view = Arc::new(Vec::new());
        let empty_statuses = Arc::new(HashMap::new());
        let table = Arc::new(TableData::new(
            empty_rows.clone(),
            empty_view.clone(),
            empty_statuses.clone(),
            OffsetDateTime::now_utc(),
        ));
        let nav_expanded = settings.value.nav_expanded;
        let table_width = Self::compute_table_width(&settings, nav_expanded, 1180.);
        Self {
            page: options.page,
            nav_expanded,
            vault,
            vault_store,
            settings,
            theme_override: None,
            repos: empty_rows,
            view: empty_view,
            statuses: empty_statuses,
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
            table_width,
            viewport_width: 1180.,
            editing_token: None,
            revealed_token: None,
            dialog: None,
            table_menu: None,
            token_menu_open: false,
            token_menu_suppress_close: false,
            token_menu_opened_at: Instant::now(),
            toast: None,
            toast_id: 0,
            last_sync: (0, 0, 0, 0),
            fixture,
            table,
            pending_scroll_to_row: None,
            effects: Vec::new(),
            details_drag: None,
            runtime,
            rx,
        }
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

    pub fn install_table_data(&mut self) {
        self.table = Arc::new(TableData::new(
            self.repos.clone(),
            self.view.clone(),
            self.statuses.clone(),
            OffsetDateTime::now_utc(),
        ));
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
            .filter_map(|index| self.repos.get(*index as usize))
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
            .filter_map(|index| self.repos.get(*index as usize))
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

    pub fn select_detail(&mut self, id: u64) {
        let (detail, shown) = toggled_detail(self.detail_id, self.settings.value.details_shown, id);
        self.detail_id = detail;
        self.settings.value.details_shown = shown;
        self.recalc_table_width();
    }

    pub fn show_detail(&mut self, id: u64) {
        if self.detail_id == Some(id) && self.settings.value.details_shown {
            return;
        }
        self.detail_id = Some(id);
        self.settings.value.details_shown = true;
        self.recalc_table_width();
    }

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
        self.settings.value.details_shown = true;
        self.recalc_table_width();
        self.pending_scroll_to_row = Some(index);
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
        self.page = page;
        self.settings.value.start_page = page;
        self.save_settings();
    }

    pub fn toggle_nav(&mut self) {
        self.nav_expanded = !self.nav_expanded;
        self.settings.value.nav_expanded = self.nav_expanded;
        self.save_settings();
        self.recalc_table_width();
    }

    pub fn toggle_details(&mut self) {
        self.settings.value.details_shown = !self.settings.value.details_shown;
        self.save_settings();
        self.recalc_table_width();
    }

    pub fn begin_details_drag(&mut self, x: f32) {
        self.details_drag = Some((x, self.settings.value.details_width));
    }

    pub fn drag_details(&mut self, x: f32) {
        let Some((origin, start)) = self.details_drag else {
            return;
        };
        let width = self.clamp_details_width(start - (x - origin));
        if (width - self.settings.value.details_width).abs() >= 0.5 {
            self.settings.value.details_width = width;
        }
    }

    pub fn end_details_drag(&mut self) {
        if self.details_drag.take().is_some() {
            self.save_settings();
            self.recalc_table_width();
        }
    }

    pub fn reset_details_width(&mut self) {
        self.settings.value.details_width = DETAILS_WIDTH;
        self.save_settings();
        self.recalc_table_width();
    }

    pub fn clamp_details_width(&self, width: f32) -> f32 {
        let nav = self.nav_width();
        let fixed_columns = 36. + 140. + 100.;
        let room = self.viewport_width - nav - 2. * PAGE_PADDING - fixed_columns - 200.;
        width.clamp(300., 560.).min(room.max(280.))
    }

    fn nav_width(&self) -> f32 {
        if self.nav_expanded {
            NAV_WIDTH
        } else {
            NAV_RAIL
        }
    }

    fn compute_table_width(settings: &SettingsStore, nav_expanded: bool, viewport: f32) -> f32 {
        let nav = if nav_expanded { NAV_WIDTH } else { NAV_RAIL };
        let details = if settings.value.details_shown {
            let fixed_columns = 36. + 140. + 100.;
            let room = viewport - nav - 2. * PAGE_PADDING - fixed_columns - 200.;
            settings
                .value
                .details_width
                .clamp(300., 560.)
                .min(room.max(280.))
        } else {
            0.
        };
        (viewport - nav - 2. * PAGE_PADDING - details).max(0.)
    }

    pub fn set_viewport_width(&mut self, width: f32) {
        if (self.viewport_width - width).abs() > 0.1 {
            self.viewport_width = width;
            self.recalc_table_width();
        }
    }

    pub fn recalc_table_width(&mut self) {
        self.table_width =
            Self::compute_table_width(&self.settings, self.nav_expanded, self.viewport_width);
    }

    pub fn table_name_width(&self) -> f32 {
        table_name_width_for(self.table_width, &self.settings.value.repo_table)
    }

    pub fn columns(&self) -> Vec<ColumnSpec> {
        build_columns(&self.settings.value.repo_table, self.table_name_width())
    }

    pub fn apply_widths(&mut self, widths: &[f32]) {
        let columns = self.columns();
        let layout = &mut self.settings.value.repo_table;
        for (index, width) in widths.iter().enumerate() {
            let Some(column) = columns.get(index) else {
                break;
            };
            if column.key == "select" || !width.is_finite() {
                continue;
            }
            let width = width.clamp(
                crate::state_table::min_width(&column.key),
                crate::state_table::max_width(&column.key),
            );
            let current = column.width;
            if column.key != "name" || (current - width).abs() > 0.5 {
                layout.widths.insert(column.key.clone(), width);
            }
        }
        self.save_settings();
    }

    pub fn set_column_width(&mut self, key: &str, width: f32) {
        let min = crate::state_table::min_width(key);
        let max = crate::state_table::max_width(key);
        self.settings
            .value
            .repo_table
            .widths
            .insert(key.to_owned(), width.clamp(min, max));
        self.save_settings();
    }

    pub fn move_column(&mut self, from: usize, to: usize) {
        let columns = self.columns();
        if from < 2 || to < 2 || from >= columns.len() || to >= columns.len() {
            return;
        }
        let mut visible: Vec<String> = columns
            .iter()
            .skip(2)
            .map(|column| column.key.clone())
            .collect();
        let Some(column) = visible.get(from - 2).cloned() else {
            return;
        };
        visible.remove(from - 2);
        let insert = (to - 2).min(visible.len());
        visible.insert(insert, column);
        self.settings.value.repo_table.order =
            reordered_order(&self.settings.value.repo_table, &visible);
        self.save_settings();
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
        self.save_settings();
        self.recalc_table_width();
    }

    pub fn toggle_repo_full_width(&mut self) {
        let layout = &mut self.settings.value.repo_table;
        layout.full_width = !layout.full_width;
        self.save_settings();
        self.recalc_table_width();
    }

    pub fn reset_repo_columns(&mut self) {
        self.settings.value.repo_table = TableLayout::default();
        self.save_settings();
        self.recalc_table_width();
    }

    pub fn set_repo_auto_width(&mut self, value: bool) {
        self.settings.value.repo_table.auto_width = value;
        self.save_settings();
        self.recalc_table_width();
    }

    pub fn open_repo_header_menu(&mut self, key: &str, x: f32, y: f32) {
        let items = header_items(&self.settings.value.repo_table, key);
        self.table_menu = Some(TableMenuState {
            items,
            position: (x, y),
            open_sub: None,
            heading: format!("{} 列", crate::state_table::column_label(key)),
        });
    }

    pub fn open_repo_row_menu(&mut self, row_ix: usize, column: Option<String>, x: f32, y: f32) {
        let Some(&index) = self.view.get(row_ix) else {
            return;
        };
        let Some(row) = self.repos.get(index as usize).cloned() else {
            return;
        };
        let status = self.statuses.get(&row.id).cloned();
        self.show_detail(row.id);
        let items = self.row_items(&row, column.as_deref(), status.as_ref());
        self.table_menu = Some(TableMenuState {
            items,
            position: (x, y),
            open_sub: None,
            heading: row.full_name.to_string(),
        });
    }

    pub fn close_table_menu(&mut self) {
        self.table_menu = None;
    }

    /// 从子菜单回到主菜单（移动端底部面板的「返回」）。
    pub fn close_table_submenu(&mut self) {
        if let Some(menu) = self.table_menu.as_mut() {
            menu.open_sub = None;
        }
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
        use TableMenuAction::*;
        match action {
            ShowDetail(id) => self.show_detail(id),
            OpenUrl(url) => self.effects.push(Effect::OpenUrl(url)),
            Copy(text) => {
                self.effects.push(Effect::CopyText(text));
                self.push_toast(ToastKind::Info, "已复制到剪贴板");
            }
            Check(id) => self.check_single(id),
            ToggleSync { id, checked } => self.set_sync_selected(id, checked),
            Sync(id) => self.sync_single(id),
            SelectAll(checked) => self.select_all_visible(checked),
            Sort { key, descending } => self.set_sort(key, descending),
            ToggleColumn(key) => self.toggle_repo_column(&key),
            FitColumn(key) => self.effects.push(Effect::FitColumn(key)),
            SetAutoWidth(value) => self.set_repo_auto_width(value),
            ToggleFullWidth => self.toggle_repo_full_width(),
            ResetColumns => self.reset_repo_columns(),
        }
    }

    fn row_items(
        &self,
        row: &RepoRow,
        column: Option<&str>,
        status: Option<&RepoStatus>,
    ) -> Vec<TableMenuItem> {
        use TableMenuAction::*;
        let id = row.id;
        let sync_selected = self.is_sync_selected(id);
        let mut items = vec![
            TableMenuItem::action("查看详情", ShowDetail(id))
                .icon(Icon::PanelRight)
                .checked(self.detail_id == Some(id)),
            TableMenuItem::action("在浏览器中打开", OpenUrl(row.html_url.to_string()))
                .icon(Icon::SquareArrowOutUpRight),
            TableMenuItem::separator(),
        ];
        let mut copies = vec![
            copy_item("仓库名称", row.name.to_string()),
            copy_item("完整名称", row.full_name.to_string()),
            copy_item("仓库地址", row.html_url.to_string()),
        ];
        if !row.description.is_empty() {
            copies.push(copy_item("描述", row.description.to_string()));
        }
        if let Some(homepage) = &row.homepage {
            copies.push(copy_item("主页", homepage.to_string()));
        }
        if let Some((label, text)) =
            column.and_then(|key| cell_text(row, key, OffsetDateTime::now_utc(), status))
            && !text.is_empty()
        {
            copies.push(copy_item(format!("当前列（{label}）"), text));
        }
        copies.push(TableMenuItem::separator());
        copies.push(copy_item("全部信息", repo_details_text(row, status)));
        items.push(
            TableMenuItem::group("复制")
                .icon(Icon::Copy)
                .children(copies),
        );
        items.push(TableMenuItem::separator());
        items.push(
            TableMenuItem::action("检查状态", Check(id))
                .icon(Icon::RefreshCw)
                .disabled(self.checking || self.syncing),
        );
        items.push(
            TableMenuItem::action(
                if sync_selected {
                    "移出同步选择"
                } else {
                    "加入同步选择"
                },
                ToggleSync {
                    id,
                    checked: !sync_selected,
                },
            )
            .icon(Icon::Check)
            .checked(sync_selected)
            .disabled(!row.fork),
        );
        items.push(
            TableMenuItem::action("同步此仓库", Sync(id))
                .icon(Icon::GitFork)
                .disabled(!row.fork || self.checking || self.syncing),
        );
        items.push(TableMenuItem::separator());
        let all_selected = self.all_visible_selected();
        items.push(
            TableMenuItem::action("全选当前结果", SelectAll(!all_selected))
                .icon(Icon::CheckCheck)
                .checked(all_selected)
                .disabled(self.view.is_empty()),
        );
        items.push(
            TableMenuItem::action("清除当前结果的勾选", SelectAll(false))
                .icon(Icon::CheckCheck)
                .disabled(self.sync_selected.is_empty()),
        );
        items
    }

    pub fn toggle_token_menu(&mut self) {
        self.token_menu_open = !self.token_menu_open;
        if self.token_menu_open {
            // 打开菜单的同一/下一帧里，新绘制的全屏遮罩也可能收到这次点击；
            // 用短暂时间窗跳过关闭判定，避免菜单刚打开就被自己关掉。
            self.token_menu_suppress_close = true;
            self.token_menu_opened_at = Instant::now();
        }
    }

    pub fn close_token_menu(&mut self) {
        self.token_menu_open = false;
    }

    /// 设置本次运行的临时主题覆盖（来自 `--theme` 或移动端启动配置）。
    pub fn set_theme_override(&mut self, theme: Option<ThemePref>) {
        self.theme_override = theme;
    }

    /// 当前生效的主题：临时覆盖优先，其次为保存的主题偏好。
    pub fn theme(&self) -> ThemePref {
        self.theme_override.unwrap_or(self.settings.value.theme)
    }

    pub fn set_theme(&mut self, theme: ThemePref) {
        self.theme_override = None;
        self.settings.value.theme = theme;
        self.save_settings();
    }

    /// 更新共享皮肤偏好；未知 ID 由各端皮肤注册表回退默认，不在这里拦截。
    pub fn set_skin(&mut self, skin: SkinPref) {
        self.settings.value.skin = skin;
        self.save_settings();
    }

    pub fn set_font_scale(&mut self, scale: f32) {
        self.settings.value.font_scale = scale.clamp(0.8, 1.5);
        self.save_settings();
    }

    pub fn set_concurrency(&mut self, amount: usize) {
        self.settings.value.concurrency = amount.clamp(2, 8);
        self.save_settings();
    }

    pub fn save_settings(&self) {
        let _ = self.settings.save();
    }

    pub fn set_window_bounds(&mut self, bounds: SavedWindow) {
        self.settings.value.window = Some(bounds);
    }

    pub fn query_changed(&mut self) {
        self.rebuild_view();
    }

    pub fn clear_search(&mut self) {
        self.query.clear();
        self.rebuild_view();
    }

    pub fn focus_search(&mut self) {
        self.effects.push(Effect::FocusSearch);
    }

    pub fn load_repos(&mut self) {
        let Some(token) = self.active_token() else {
            self.set_page(Page::Tokens);
            self.push_toast(ToastKind::Error, "请先添加并选择一个 Token");
            return;
        };
        if self.fixture {
            // 演示模式不发起真实网络请求：下拉刷新、切换/删除当前 Token 均重装本地 fixture。
            self.loading = false;
            self.install_fixture();
            return;
        }
        self.session = self.session.wrapping_add(1);
        self.loading = true;
        // 新加载会开启新 session，旧的检查/同步事件随 session 失配被丢弃；
        // 必须同时复位忙碌标志，否则检查/同步按钮会一直不可用。
        self.checking = false;
        self.syncing = false;
        self.progress = None;
        self.repos = Arc::new(Vec::new());
        self.view = Arc::new(Vec::new());
        self.statuses = Arc::new(HashMap::new());
        self.sync_selected.clear();
        self.detail_id = None;
        self.counts = StatusCounts::default();
        self.install_table_data();
        self.runtime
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
        self.runtime.check_status(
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
        self.runtime.check_status(self.session, token, vec![row], 1);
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
        self.runtime.sync(
            self.session,
            token,
            targets,
            self.settings.value.concurrency,
        );
    }

    pub fn pump_events(&mut self) -> bool {
        let mut events = Vec::new();
        while let Ok(event) = self.rx.try_recv() {
            events.push(event);
        }
        if events.is_empty() {
            return false;
        }
        self.apply_events(events);
        true
    }

    /// 应用一批运行时事件；批量入口供各端的事件泵复用。
    pub fn apply_events(&mut self, events: Vec<AppEvent>) {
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
                AppEvent::SyncFinished { session } => {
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
        self.toast_id = self.toast_id.wrapping_add(1);
        self.toast = Some(Toast {
            id: self.toast_id,
            kind,
            text: text.into(),
            deadline: Instant::now() + TOAST_LIFETIME,
        });
    }

    pub fn expire_toast(&mut self, now: Instant) -> bool {
        if self
            .toast
            .as_ref()
            .is_some_and(|toast| now >= toast.deadline)
        {
            self.toast = None;
            true
        } else {
            false
        }
    }

    pub fn save_token(&mut self, name: String, value: String) -> bool {
        let name = name.trim().to_owned();
        let value = value.trim().to_owned();
        if name.is_empty() || value.is_empty() {
            self.push_toast(ToastKind::Error, "Token 名称和值都不能为空");
            return false;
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
            return false;
        }
        self.push_toast(ToastKind::Success, "Token 已保存");
        if edited_active {
            self.load_repos();
        }
        true
    }

    pub fn edit_token(&mut self, id: &str) -> Option<(String, String)> {
        let token = self.vault.tokens.iter().find(|token| token.id == id)?;
        let values = (token.name.clone(), token.value.clone());
        self.editing_token = Some(id.to_owned());
        Some(values)
    }

    pub fn cancel_edit_token(&mut self) {
        self.editing_token = None;
    }

    /// 切换令牌明文显示：桌面端由眼睛按钮直接改 UI 状态，移动端通过命令调用。
    pub fn toggle_reveal_token(&mut self, id: &str) {
        self.revealed_token = if self.revealed_token.as_deref() == Some(id) {
            None
        } else {
            Some(id.to_owned())
        };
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

    pub fn handle_key(&mut self, key: &str, modifiers: KeyMods, typing: bool) -> bool {
        if key == "escape" && self.token_menu_open {
            self.close_token_menu();
            return true;
        }
        if key == "escape" && self.table_menu.is_some() {
            self.close_table_menu();
            return true;
        }
        if modifiers.control && key.eq_ignore_ascii_case("f") {
            self.focus_search();
            return true;
        } else if modifiers.control && key.eq_ignore_ascii_case("b") {
            self.toggle_nav();
            return true;
        } else if modifiers.control && key == "1" {
            self.set_page(Page::Repos);
            return true;
        } else if modifiers.control && key == "2" {
            self.set_page(Page::Tokens);
            return true;
        } else if modifiers.control && key == "3" {
            self.set_page(Page::Settings);
            return true;
        } else if modifiers.control && key.eq_ignore_ascii_case("a") {
            if !typing {
                self.select_all_visible(true);
                return true;
            }
        } else if modifiers.control && key.eq_ignore_ascii_case("c") {
            if !typing {
                self.copy_detail(modifiers.shift);
                return true;
            }
        } else if key == "escape" {
            if self.dialog.is_some() {
                self.close_dialog();
            } else if !self.query.is_empty() {
                self.clear_search();
            }
            return true;
        } else if key == "/" && !modifiers.control && !modifiers.alt && !typing {
            self.focus_search();
            return true;
        } else if key == "space" && !typing {
            if let Some(id) = self.detail_id {
                let checked = !self.sync_selected.contains(&id);
                self.set_sync_selected(id, checked);
            }
            return true;
        } else if !typing
            && self.page == Page::Repos
            && self.dialog.is_none()
            && !modifiers.control
            && !modifiers.alt
        {
            match key {
                "up" => {
                    self.move_detail(-1);
                    return true;
                }
                "down" => {
                    self.move_detail(1);
                    return true;
                }
                "home" => {
                    self.select_detail_edge(false);
                    return true;
                }
                "end" => {
                    self.select_detail_edge(true);
                    return true;
                }
                "pageup" => {
                    self.move_detail(-10);
                    return true;
                }
                "pagedown" => {
                    self.move_detail(10);
                    return true;
                }
                _ => {}
            }
        }
        false
    }

    pub fn copy_detail(&mut self, details: bool) {
        let Some(row) = self.detail_repo().cloned() else {
            return;
        };
        let text = if details {
            repo_details_text(&row, self.status_of(row.id))
        } else {
            row.full_name.to_string()
        };
        self.effects.push(Effect::CopyText(text));
        self.push_toast(
            ToastKind::Info,
            if details {
                "已复制仓库详情"
            } else {
                "已复制仓库名称"
            },
        );
    }

    pub fn take_effects(&mut self) -> Vec<Effect> {
        std::mem::take(&mut self.effects)
    }

    pub fn take_scroll_target(&mut self) -> Option<usize> {
        self.pending_scroll_to_row.take()
    }
}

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

fn toggled_detail(current: Option<u64>, shown: bool, clicked: u64) -> (Option<u64>, bool) {
    if shown && current == Some(clicked) {
        (None, false)
    } else {
        (Some(clicked), true)
    }
}

fn table_name_width_for(table_width: f32, layout: &TableLayout) -> f32 {
    let base = layout
        .width("name")
        .unwrap_or(crate::layout::DEFAULT_NAME_WIDTH);
    if !layout.auto_width || layout.width("name").is_some() || !layout.full_width {
        return base.clamp(crate::layout::NAME_MIN_WIDTH, crate::layout::NAME_MAX_WIDTH);
    }
    let others = crate::layout::SELECT_WIDTH
        + layout
            .order
            .iter()
            .filter(|key| key.as_str() != "name" && !layout.is_hidden(key))
            .map(|key| layout.width(key).unwrap_or_else(|| default_width(key)))
            .sum::<f32>();
    (table_width - others)
        .max(base)
        .clamp(crate::layout::NAME_MIN_WIDTH, crate::layout::NAME_MAX_WIDTH)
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_table::visible_keys;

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
    fn table_name_width_fills_remaining_space() {
        let layout = TableLayout {
            full_width: true,
            auto_width: true,
            ..TableLayout::default()
        };
        let width = table_name_width_for(1000., &layout);
        assert!(width >= crate::layout::NAME_MIN_WIDTH);
        assert!(width <= crate::layout::NAME_MAX_WIDTH);
    }

    #[test]
    fn visible_keys_skip_hidden_columns() {
        let mut layout = TableLayout::default();
        layout.hidden.push("description".into());
        assert_eq!(
            visible_keys(&layout),
            vec!["name", "status", "updated", "homepage"]
        );
    }
}
