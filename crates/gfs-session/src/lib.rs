//! 跨端会话状态机。
//!
//! 本 crate 从 GPUI 客户端的 `app.rs` 抽出与界面无关的状态、变更方法与派生视图，
//! 供 GPUI 与 Tauri 两个前端共用：筛选/排序、状态推导、菜单模型、表格布局算法、
//! Token/设置持久化、toast 与对话框文案都只在里实现一次。前端只负责渲染与把
//! 用户输入映射成这里的方法调用。

pub mod menus;
pub mod table;

use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
};

use gfs_model::{
    RepoRow, RepoStatus, SortKey, SortOrder, StatusCounts, StatusFilter, StatusKind, status_counts,
    visible_indices,
};
use gfs_runtime::{AppEvent, SyncOutcome};
use gfs_settings::{Page, SavedWindow, SettingsStore, SkinPref, ThemePref};
use gfs_vault::{TokenEntry, Vault, VaultStore};
use time::OffsetDateTime;

use crate::table::{
    clamp_details_width, step_index, table_area_width, table_name_width_for, toggled_detail,
};

pub use gfs_runtime::Phase;
pub use menus::{MenuIcon, TableMenu, TableMenuAction, TableMenuItem};
pub use table::{RowCells, SegmentStyle, TableData};

/// CLI 契约：两个前端读取同一套参数。
#[derive(Clone, Debug, Default)]
pub struct Cli {
    pub theme: Option<ThemePref>,
    pub page: Option<Page>,
    pub fixture: bool,
    pub opaque_window: bool,
}

impl Cli {
    pub fn parse() -> Self {
        Self::from_args(std::env::args().skip(1))
    }

    pub fn from_args<I: IntoIterator<Item = String>>(args: I) -> Self {
        let args: Vec<String> = args.into_iter().collect();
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToastKind {
    Info,
    Success,
    Error,
}

#[derive(Clone, Debug)]
pub struct Toast {
    pub id: u64,
    pub kind: ToastKind,
    pub text: String,
}

#[derive(Clone, Debug)]
pub enum DialogKind {
    SyncConfirm,
    DeleteToken { id: String, name: String },
}

#[derive(Clone, Debug)]
pub struct Dialog {
    pub kind: DialogKind,
    pub count: usize,
}

impl Dialog {
    pub fn title(&self) -> &'static str {
        match self.kind {
            DialogKind::SyncConfirm => "同步选中的 Fork",
            DialogKind::DeleteToken { .. } => "删除 Token",
        }
    }

    pub fn body(&self) -> String {
        match &self.kind {
            DialogKind::SyncConfirm => format!(
                "确定同步 {} 个 Fork？\n\n将把它们的默认分支更新到上游最新；如果 Fork 有本地改动，可能产生合并提交或冲突。",
                self.count
            ),
            DialogKind::DeleteToken { name, .. } => {
                format!("确定删除「{name}」？此操作无法撤销。")
            }
        }
    }

    pub fn confirm_label(&self) -> &'static str {
        match self.kind {
            DialogKind::SyncConfirm => "开始同步",
            DialogKind::DeleteToken { .. } => "删除",
        }
    }

    pub fn danger(&self) -> bool {
        matches!(self.kind, DialogKind::DeleteToken { .. })
    }
}

/// 指标带的派生数据：仓库总数、Fork 数、落后数与已选数。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Metrics {
    pub repos: usize,
    pub forks: usize,
    pub behind: usize,
    pub selected: usize,
}

/// 状态栏的派生数据与进度文案。
#[derive(Clone, Debug, PartialEq)]
pub struct Statusbar {
    pub token: Option<String>,
    pub repos: usize,
    pub forks: usize,
    pub phase: Option<Phase>,
    pub progress_text: Option<String>,
    pub progress_share: f32,
    pub selected: usize,
    pub concurrency: usize,
}

pub fn phase_label(phase: Phase) -> &'static str {
    match phase {
        Phase::Check => "检查中",
        Phase::Sync => "同步中",
    }
}

/// 表单的填充/清空指令；两个前端各自把它应用到自己的输入框。
#[derive(Clone, Debug)]
pub enum TokenFormScript {
    Clear,
    Fill { name: String, value: String },
}

#[derive(Clone, Debug)]
pub enum Effect {
    StartLoad {
        session: u64,
        token: String,
        concurrency: usize,
    },
    StartCheck {
        session: u64,
        token: String,
        rows: Vec<RepoRow>,
        concurrency: usize,
    },
    StartSync {
        session: u64,
        token: String,
        rows: Vec<RepoRow>,
        concurrency: usize,
    },
    CopyText(String),
    OpenUrl(String),
    FocusSearch,
    /// 适配层在 5 秒后调用 `clear_toast`；新 toast 会替换旧 toast。
    ToastShown(u64),
    /// 列宽自适应：前端按同一公式测量文本后回传 `ColumnWidthsChanged`。
    FitColumn(String),
}

/// 变更区域，供 Tauri 端生成增量 patch；GPUI 端忽略。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DirtyArea {
    Page,
    Settings,
    Vault,
    Query,
    Selection,
    Rows,
    Progress,
    Toast,
    Dialog,
    Menu,
    TokenMenu,
    TableLayout,
    Form,
}

pub struct Session {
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
    pub editing_token: Option<String>,
    pub revealed_token: Option<String>,
    pub dialog: Option<Dialog>,
    pub table_menu: Option<TableMenu>,
    pub token_menu_open: bool,
    pub toast: Option<Toast>,
    pub toast_id: u64,
    pub last_sync: (usize, usize, usize, usize),
    pub fixture: bool,
    /// 窗口视口宽度（逻辑像素），由前端在尺寸变化与渲染前写入。
    pub viewport_width: f32,
    /// 表格卡片可用宽度（由 viewport/nav/详情栏推导）。
    pub table_width: f32,
    pub table_data: Arc<TableData>,
    /// 每次表格数据完整重建时加一；适配层据此把 `table_data` 推给表格实体。
    pub table_revision: u64,
    /// 每次详情选中变化时加一；适配层据此同步表格选中行。
    pub selection_revision: u64,
    /// 待适配层消费的滚动目标（键盘移动详情行时产生）。
    pub scroll_to_row: Option<usize>,
    /// 待适配层消费的输入框指令。
    pub form_script: Option<TokenFormScript>,
    /// 详情栏拖动起点：(按下时指针 x, 起始宽度)。
    pub details_drag: Option<(f32, f32)>,
    dirty: Vec<DirtyArea>,
}

impl Session {
    pub fn new(
        cli: &Cli,
        settings: SettingsStore,
        vault: Vault,
        vault_store: VaultStore,
        vault_warning: Option<String>,
    ) -> (Self, Vec<Effect>) {
        let page = cli.page.unwrap_or(settings.value.start_page);
        let nav_expanded = settings.value.nav_expanded;
        let mut session = Self {
            page,
            nav_expanded,
            vault,
            vault_store,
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
            editing_token: None,
            revealed_token: None,
            dialog: None,
            table_menu: None,
            token_menu_open: false,
            toast: None,
            toast_id: 0,
            last_sync: (0, 0, 0, 0),
            fixture: cli.fixture,
            viewport_width: 0.,
            table_width: 0.,
            table_data: Arc::new(TableData::new(
                Arc::new(Vec::new()),
                Arc::new(Vec::new()),
                Arc::new(HashMap::new()),
                OffsetDateTime::now_utc(),
            )),
            table_revision: 0,
            selection_revision: 0,
            scroll_to_row: None,
            form_script: None,
            details_drag: None,
            dirty: Vec::new(),
        };
        let mut effects = Vec::new();
        if let Some(warning) = vault_warning {
            effects.extend(session.push_toast(ToastKind::Error, warning));
        }
        (session, effects)
    }

    #[doc(hidden)]
    pub fn for_tests() -> Self {
        let settings = SettingsStore::for_tests(gfs_settings::Settings::default());
        let vault_store = VaultStore::at(
            std::env::temp_dir().join(format!("gfs-session-test-vault-{}.dat", std::process::id())),
        );
        let (session, _) = Self::new(
            &Cli::default(),
            settings,
            Vault::default(),
            vault_store,
            None,
        );
        session
    }

    fn mark(&mut self, area: DirtyArea) {
        if !self.dirty.contains(&area) {
            self.dirty.push(area);
        }
    }

    pub fn take_dirty(&mut self) -> Vec<DirtyArea> {
        std::mem::take(&mut self.dirty)
    }

    pub fn table_data(&self) -> Arc<TableData> {
        self.table_data.clone()
    }

    pub fn table_revision(&self) -> u64 {
        self.table_revision
    }

    pub fn selection_revision(&self) -> u64 {
        self.selection_revision
    }

    pub fn take_scroll_target(&mut self) -> Option<usize> {
        self.scroll_to_row.take()
    }

    pub fn take_form_script(&mut self) -> Option<TokenFormScript> {
        self.form_script.take()
    }

    pub fn set_viewport_width(&mut self, width: f32) {
        if (self.viewport_width - width).abs() > 0.01 {
            self.viewport_width = width;
            self.refresh_geometry();
        }
    }

    fn refresh_geometry(&mut self) {
        self.table_width = table_area_width(
            self.viewport_width,
            self.nav_expanded,
            self.settings.value.details_shown,
            self.settings.value.details_width,
        );
        // 详情栏的 clamp 上下限依赖视口宽度；视口变化时同步下发 Settings，
        // 否则前端会一直用旧的上下限裁剪宽度。
        self.mark(DirtyArea::Settings);
        self.mark(DirtyArea::TableLayout);
    }

    pub fn table_area_width(&self) -> f32 {
        table_area_width(
            self.viewport_width,
            self.nav_expanded,
            self.settings.value.details_shown,
            self.settings.value.details_width,
        )
    }

    pub fn table_name_width(&self) -> f32 {
        table_name_width_for(&self.settings.value.repo_table, self.table_width)
    }

    pub fn segment_style(&self) -> SegmentStyle {
        SegmentStyle::for_width(self.table_width, self.settings.value.font_scale)
    }

    pub fn compact_actions(&self) -> bool {
        self.table_width < 980. * self.settings.value.font_scale
    }

    pub fn metrics(&self) -> Metrics {
        Metrics {
            repos: self.repos.len(),
            forks: self.repos.iter().filter(|row| row.fork).count(),
            behind: self.counts.behind,
            selected: self.sync_selected.len(),
        }
    }

    pub fn statusbar(&self) -> Statusbar {
        let (phase, progress_text, progress_share) = match self.progress {
            Some((phase, done, total)) => {
                let text = match phase {
                    Phase::Check => format!("检查 {done}/{total}"),
                    Phase::Sync => format!("同步 {done}/{total}"),
                };
                let share = if total == 0 {
                    0.
                } else {
                    done as f32 / total as f32
                };
                (Some(phase), Some(text), share)
            }
            None => (None, None, 0.),
        };
        Statusbar {
            token: self.active_token_name().map(str::to_owned),
            repos: self.repos.len(),
            forks: self.repos.iter().filter(|row| row.fork).count(),
            phase,
            progress_text,
            progress_share,
            selected: self.sync_selected.len(),
            concurrency: self.settings.value.concurrency,
        }
    }

    pub fn clamp_details_width(&self, width: f32) -> f32 {
        clamp_details_width(self.viewport_width, self.nav_expanded, width)
    }

    fn install_table_data(&mut self) {
        self.table_data = Arc::new(TableData::new(
            self.repos.clone(),
            self.view.clone(),
            self.statuses.clone(),
            OffsetDateTime::now_utc(),
        ));
        self.table_revision = self.table_revision.wrapping_add(1);
        self.selection_revision = self.selection_revision.wrapping_add(1);
        self.mark(DirtyArea::Rows);
        self.mark(DirtyArea::Selection);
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

    pub fn selected_view_index(&self) -> Option<usize> {
        self.detail_id.and_then(|id| {
            self.view.iter().position(|&index| {
                self.repos
                    .get(index as usize)
                    .is_some_and(|row| row.id == id)
            })
        })
    }

    pub fn set_sync_selected(&mut self, id: u64, checked: bool) -> Vec<Effect> {
        if checked {
            self.sync_selected.insert(id);
        } else {
            self.sync_selected.remove(&id);
        }
        self.mark(DirtyArea::Selection);
        Vec::new()
    }

    pub fn select_all_visible(&mut self, checked: bool) -> Vec<Effect> {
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
        self.mark(DirtyArea::Selection);
        Vec::new()
    }

    /// 点击列表行：选择该行并弹出详情栏；再次点击同一行取消选择并收起详情栏。
    /// 详情栏已收起时，任意一次点击都会重新选择并展开。
    pub fn select_detail(&mut self, id: u64) -> Vec<Effect> {
        let (detail, shown) = toggled_detail(self.detail_id, self.settings.value.details_shown, id);
        self.detail_id = detail;
        self.settings.value.details_shown = shown;
        self.selection_revision = self.selection_revision.wrapping_add(1);
        self.refresh_geometry();
        self.mark(DirtyArea::Selection);
        self.mark(DirtyArea::Settings);
        Vec::new()
    }

    /// 选中并展开某行的详情，不因重复选择而收起（右键菜单与键盘使用）。
    pub fn show_detail(&mut self, id: u64) -> Vec<Effect> {
        if self.detail_id == Some(id) && self.settings.value.details_shown {
            return Vec::new();
        }
        self.detail_id = Some(id);
        self.settings.value.details_shown = true;
        self.selection_revision = self.selection_revision.wrapping_add(1);
        self.refresh_geometry();
        self.mark(DirtyArea::Selection);
        self.mark(DirtyArea::Settings);
        Vec::new()
    }

    /// 在当前过滤结果内移动详情行：`delta` 为 -1/1 时上下移动，
    /// `Home`/`End`/翻页由调用方换算成索引。
    pub fn move_detail(&mut self, delta: isize) -> Vec<Effect> {
        let Some(index) = self.detail_step(delta) else {
            return Vec::new();
        };
        self.set_detail_index(index)
    }

    pub fn select_detail_edge(&mut self, last: bool) -> Vec<Effect> {
        if self.view.is_empty() {
            return Vec::new();
        }
        self.set_detail_index(if last { self.view.len() - 1 } else { 0 })
    }

    fn detail_step(&self, delta: isize) -> Option<usize> {
        let current = self.selected_view_index();
        step_index(current, self.view.len(), delta)
    }

    fn set_detail_index(&mut self, index: usize) -> Vec<Effect> {
        let Some(&row_index) = self.view.get(index) else {
            return Vec::new();
        };
        let Some(row) = self.repos.get(row_index as usize) else {
            return Vec::new();
        };
        self.detail_id = Some(row.id);
        let was_shown = self.settings.value.details_shown;
        self.settings.value.details_shown = true;
        if !was_shown {
            self.refresh_geometry();
        }
        self.selection_revision = self.selection_revision.wrapping_add(1);
        self.scroll_to_row = Some(index);
        self.mark(DirtyArea::Selection);
        self.mark(DirtyArea::Settings);
        Vec::new()
    }

    pub fn set_filter(&mut self, filter: StatusFilter) -> Vec<Effect> {
        self.filter = filter;
        self.rebuild_view();
        Vec::new()
    }

    pub fn set_only_forks(&mut self, only_forks: bool) -> Vec<Effect> {
        self.only_forks = only_forks;
        self.rebuild_view();
        Vec::new()
    }

    pub fn set_sort(&mut self, key: SortKey, descending: bool) -> Vec<Effect> {
        self.sort = SortOrder { key, descending };
        self.rebuild_view();
        Vec::new()
    }

    pub fn set_query(&mut self, query: String) -> Vec<Effect> {
        if self.query == query {
            return Vec::new();
        }
        self.query = query;
        self.rebuild_view();
        self.mark(DirtyArea::Query);
        Vec::new()
    }

    pub fn set_page(&mut self, page: Page) -> Vec<Effect> {
        self.page = page;
        self.settings.value.start_page = page;
        let _ = self.settings.save();
        self.mark(DirtyArea::Page);
        self.mark(DirtyArea::Settings);
        Vec::new()
    }

    pub fn toggle_nav(&mut self) -> Vec<Effect> {
        self.nav_expanded = !self.nav_expanded;
        self.settings.value.nav_expanded = self.nav_expanded;
        let _ = self.settings.save();
        self.refresh_geometry();
        self.mark(DirtyArea::Settings);
        Vec::new()
    }

    pub fn toggle_details(&mut self) -> Vec<Effect> {
        self.settings.value.details_shown = !self.settings.value.details_shown;
        let _ = self.settings.save();
        self.refresh_geometry();
        self.mark(DirtyArea::Settings);
        Vec::new()
    }

    pub fn begin_details_drag(&mut self, x: f32) -> Vec<Effect> {
        self.details_drag = Some((x, self.settings.value.details_width));
        Vec::new()
    }

    /// 拖动详情栏左缘：宽度跟随指针，松开前不重建表格列，避免每帧刷新 500 行。
    pub fn drag_details(&mut self, x: f32) -> Vec<Effect> {
        let Some((origin, start)) = self.details_drag else {
            return Vec::new();
        };
        let width = self.clamp_details_width(start - (x - origin));
        if (width - self.settings.value.details_width).abs() >= 0.5 {
            self.settings.value.details_width = width;
            self.mark(DirtyArea::Settings);
        }
        Vec::new()
    }

    pub fn end_details_drag(&mut self) -> Vec<Effect> {
        if self.details_drag.take().is_some() {
            let _ = self.settings.save();
            self.refresh_geometry();
            self.mark(DirtyArea::Settings);
            self.mark(DirtyArea::TableLayout);
            self.mark(DirtyArea::Selection);
        }
        Vec::new()
    }

    pub fn reset_details_width(&mut self) -> Vec<Effect> {
        self.settings.value.details_width = table::DETAILS_WIDTH;
        let _ = self.settings.save();
        self.refresh_geometry();
        self.mark(DirtyArea::Settings);
        Vec::new()
    }

    pub fn set_table_layout(&mut self, layout: gfs_settings::TableLayout) -> Vec<Effect> {
        self.settings.value.repo_table = layout;
        let _ = self.settings.save();
        self.refresh_geometry();
        self.mark(DirtyArea::Settings);
        Vec::new()
    }

    /// 显示或隐藏一列；名称列不可隐藏。
    pub fn toggle_repo_column(&mut self, key: &str) -> Vec<Effect> {
        if key == "name" {
            return Vec::new();
        }
        let layout = &mut self.settings.value.repo_table;
        if let Some(index) = layout.hidden.iter().position(|hidden| hidden == key) {
            layout.hidden.remove(index);
        } else {
            layout.hidden.push(key.to_owned());
        }
        let _ = self.settings.save();
        self.refresh_geometry();
        self.mark(DirtyArea::Settings);
        Vec::new()
    }

    pub fn toggle_repo_full_width(&mut self) -> Vec<Effect> {
        let layout = &mut self.settings.value.repo_table;
        layout.full_width = !layout.full_width;
        let _ = self.settings.save();
        self.refresh_geometry();
        self.mark(DirtyArea::Settings);
        Vec::new()
    }

    pub fn reset_repo_columns(&mut self) -> Vec<Effect> {
        self.settings.value.repo_table = gfs_settings::TableLayout::default();
        let _ = self.settings.save();
        self.refresh_geometry();
        self.mark(DirtyArea::Settings);
        Vec::new()
    }

    pub fn set_repo_auto_width(&mut self, value: bool) -> Vec<Effect> {
        self.settings.value.repo_table.auto_width = value;
        let _ = self.settings.save();
        self.refresh_geometry();
        self.mark(DirtyArea::Settings);
        Vec::new()
    }

    /// 表格拖拽结束后回传的列宽：非名称列总是记录，名称列只在用户确实改过
    /// 时记录覆盖值，这样窗口缩放时名称列仍能自动填满。
    pub fn apply_column_widths(&mut self, widths: &[(String, f32)]) -> Vec<Effect> {
        let name_width = self.table_name_width();
        for (key, width) in widths {
            if key == "select" || !width.is_finite() {
                continue;
            }
            let clamped = width.clamp(table::min_width(key), table::max_width(key));
            let current = if key == "name" {
                name_width
            } else {
                self.settings
                    .value
                    .repo_table
                    .width(key)
                    .unwrap_or_else(|| table::default_width(key))
            };
            if key != "name" || (current - clamped).abs() > 0.5 {
                self.settings
                    .value
                    .repo_table
                    .widths
                    .insert(key.clone(), clamped);
            }
        }
        let _ = self.settings.save();
        self.refresh_geometry();
        self.mark(DirtyArea::Settings);
        Vec::new()
    }

    /// 列换位结束后回传的可见列顺序（不含固定的选择列与名称列）。
    pub fn set_column_order(&mut self, visible_movable: &[String]) -> Vec<Effect> {
        let order = table::reordered_order(&self.settings.value.repo_table, visible_movable);
        self.settings.value.repo_table.order = order;
        let _ = self.settings.save();
        self.refresh_geometry();
        self.mark(DirtyArea::Settings);
        Vec::new()
    }

    /// 打开表头右键菜单。菜单项在打开时按当前排序/列设置生成。
    pub fn open_repo_header_menu(&mut self, key: &str, x: f32, y: f32) -> Vec<Effect> {
        let items = menus::header_items(self, key);
        self.table_menu = Some(TableMenu {
            items,
            position: (x, y),
            open_sub: None,
        });
        self.mark(DirtyArea::Menu);
        Vec::new()
    }

    /// 侧栏底部用户名：展开/收起 Token 快速切换列表（Argus select 样式）。
    pub fn toggle_token_menu(&mut self) -> Vec<Effect> {
        self.token_menu_open = !self.token_menu_open;
        self.mark(DirtyArea::TokenMenu);
        Vec::new()
    }

    pub fn close_token_menu(&mut self) -> Vec<Effect> {
        if self.token_menu_open {
            self.token_menu_open = false;
            self.mark(DirtyArea::TokenMenu);
        }
        Vec::new()
    }

    /// 右键行：先选中该行，再在指针位置打开菜单。
    pub fn open_repo_row_menu(
        &mut self,
        row_ix: usize,
        column: Option<String>,
        x: f32,
        y: f32,
    ) -> Vec<Effect> {
        let Some(&index) = self.view.get(row_ix) else {
            return Vec::new();
        };
        let Some(row) = self.repos.get(index as usize).cloned() else {
            return Vec::new();
        };
        let status = self.statuses.get(&row.id).cloned();
        let effects = self.show_detail(row.id);
        let items = menus::row_items(self, &row, column.as_deref(), status.as_ref());
        self.table_menu = Some(TableMenu {
            items,
            position: (x, y),
            open_sub: None,
        });
        self.mark(DirtyArea::Menu);
        effects
    }

    pub fn close_table_menu(&mut self) -> Vec<Effect> {
        if self.table_menu.take().is_some() {
            self.mark(DirtyArea::Menu);
        }
        Vec::new()
    }

    /// 悬停主菜单项：有子菜单时打开它，普通项则收起已打开的子菜单。
    pub fn table_menu_hover(&mut self, index: usize, sub: bool) -> Vec<Effect> {
        if sub {
            return Vec::new();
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
            self.mark(DirtyArea::Menu);
        }
        Vec::new()
    }

    pub fn table_menu_click(&mut self, index: usize, sub: bool) -> Vec<Effect> {
        let (disabled, separator, has_children, action) = {
            let Some(menu) = self.table_menu.as_ref() else {
                return Vec::new();
            };
            let item = if sub {
                menu.open_sub
                    .and_then(|open| menu.items.get(open))
                    .and_then(|parent| parent.children.get(index))
            } else {
                menu.items.get(index)
            };
            let Some(item) = item else {
                return Vec::new();
            };
            (
                item.disabled,
                item.separator,
                !item.children.is_empty(),
                item.action.clone(),
            )
        };
        if disabled || separator {
            return Vec::new();
        }
        if !sub && has_children {
            if let Some(menu) = self.table_menu.as_mut() {
                menu.open_sub = Some(index);
            }
            self.mark(DirtyArea::Menu);
            return Vec::new();
        }
        self.table_menu = None;
        self.mark(DirtyArea::Menu);
        let mut effects = Vec::new();
        if let Some(action) = action {
            effects.extend(self.run_table_menu_action(action));
        }
        effects
    }

    fn run_table_menu_action(&mut self, action: TableMenuAction) -> Vec<Effect> {
        match action {
            TableMenuAction::ShowDetail(id) => self.show_detail(id),
            TableMenuAction::OpenUrl(url) => vec![Effect::OpenUrl(url)],
            TableMenuAction::Copy(text) => {
                let mut effects = vec![Effect::CopyText(text)];
                effects.extend(self.push_toast(ToastKind::Info, "已复制到剪贴板"));
                effects
            }
            TableMenuAction::Check(id) => self.check_single(id),
            TableMenuAction::ToggleSync { id, checked } => self.set_sync_selected(id, checked),
            TableMenuAction::Sync(id) => self.sync_single(id),
            TableMenuAction::SelectAll(checked) => self.select_all_visible(checked),
            TableMenuAction::Sort { key, descending } => self.set_sort(key, descending),
            TableMenuAction::ToggleColumn(key) => self.toggle_repo_column(&key),
            TableMenuAction::FitColumn(key) => vec![Effect::FitColumn(key)],
            TableMenuAction::SetAutoWidth(value) => self.set_repo_auto_width(value),
            TableMenuAction::ToggleFullWidth => self.toggle_repo_full_width(),
            TableMenuAction::ResetColumns => self.reset_repo_columns(),
        }
    }

    pub fn set_theme(&mut self, theme: ThemePref) -> Vec<Effect> {
        self.settings.value.theme = theme;
        let _ = self.settings.save();
        self.mark(DirtyArea::Settings);
        Vec::new()
    }

    pub fn set_skin(&mut self, skin: SkinPref) -> Vec<Effect> {
        self.settings.value.skin = skin;
        let _ = self.settings.save();
        self.mark(DirtyArea::Settings);
        Vec::new()
    }

    pub fn set_font_scale(&mut self, scale: f32) -> Vec<Effect> {
        self.settings.value.font_scale = scale.clamp(0.8, 1.5);
        let _ = self.settings.save();
        self.mark(DirtyArea::Settings);
        self.mark(DirtyArea::TableLayout);
        Vec::new()
    }

    pub fn set_concurrency(&mut self, amount: usize) -> Vec<Effect> {
        self.settings.value.concurrency = amount.clamp(2, 8);
        let _ = self.settings.save();
        self.mark(DirtyArea::Settings);
        Vec::new()
    }

    /// 记录打开外部链接使用的浏览器；`None` 表示跟随系统默认浏览器。
    pub fn set_open_browser(&mut self, browser: Option<String>) -> Vec<Effect> {
        self.settings.value.open_browser = browser;
        let _ = self.settings.save();
        self.mark(DirtyArea::Settings);
        Vec::new()
    }

    pub fn clear_search(&mut self) -> Vec<Effect> {
        self.query.clear();
        self.rebuild_view();
        self.mark(DirtyArea::Query);
        Vec::new()
    }

    pub fn load_repos(&mut self) -> Vec<Effect> {
        let mut effects = Vec::new();
        let Some(token) = self.active_token() else {
            effects.extend(self.set_page(Page::Tokens));
            effects.extend(self.push_toast(ToastKind::Error, "请先添加并选择一个 Token"));
            return effects;
        };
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
        self.mark(DirtyArea::Progress);
        effects.push(Effect::StartLoad {
            session: self.session,
            token,
            concurrency: self.settings.value.concurrency,
        });
        effects
    }

    pub fn check_status(&mut self) -> Vec<Effect> {
        let mut effects = Vec::new();
        if self.checking || self.syncing {
            return effects;
        }
        let Some(token) = self.active_token() else {
            effects.extend(self.push_toast(ToastKind::Error, "请先选择一个 Token"));
            return effects;
        };
        let targets = self.visible_forks();
        if targets.is_empty() {
            effects.extend(self.push_toast(ToastKind::Info, "当前列表没有可检查的 Fork"));
            return effects;
        }
        if self.fixture {
            for (index, row) in targets.iter().enumerate() {
                Arc::make_mut(&mut self.statuses).insert(row.id, gfs_fixture::sample_status(index));
            }
            self.checking = false;
            self.progress = None;
            self.rebuild_view();
            self.mark(DirtyArea::Progress);
            effects.extend(self.push_toast(
                ToastKind::Info,
                format!("检查完成：{} 个 Fork（fixture 模拟）", targets.len()),
            ));
            return effects;
        }
        self.session = self.session.wrapping_add(1);
        self.checking = true;
        self.progress = Some((Phase::Check, 0, targets.len()));
        for row in &targets {
            Arc::make_mut(&mut self.statuses).insert(row.id, RepoStatus::checking());
        }
        self.install_table_data();
        self.mark(DirtyArea::Progress);
        effects.push(Effect::StartCheck {
            session: self.session,
            token,
            rows: targets,
            concurrency: self.settings.value.concurrency,
        });
        effects
    }

    pub fn check_single(&mut self, id: u64) -> Vec<Effect> {
        let mut effects = Vec::new();
        if self.checking || self.syncing {
            return effects;
        }
        let Some(token) = self.active_token() else {
            effects.extend(self.push_toast(ToastKind::Error, "请先选择一个 Token"));
            return effects;
        };
        let Some(row) = self.repos.iter().find(|row| row.id == id).cloned() else {
            return effects;
        };
        if self.fixture {
            Arc::make_mut(&mut self.statuses).insert(id, gfs_fixture::sample_status(id as usize));
            self.rebuild_view();
            return effects;
        }
        self.session = self.session.wrapping_add(1);
        self.checking = true;
        self.progress = Some((Phase::Check, 0, 1));
        Arc::make_mut(&mut self.statuses).insert(id, RepoStatus::checking());
        self.install_table_data();
        self.mark(DirtyArea::Progress);
        effects.push(Effect::StartCheck {
            session: self.session,
            token,
            rows: vec![row],
            concurrency: 1,
        });
        effects
    }

    pub fn sync_single(&mut self, id: u64) -> Vec<Effect> {
        if !self.sync_selected.contains(&id) {
            self.sync_selected.insert(id);
            self.mark(DirtyArea::Selection);
        }
        self.request_sync()
    }

    pub fn request_sync(&mut self) -> Vec<Effect> {
        let targets = self.sync_targets();
        if targets.is_empty() {
            return self.push_toast(ToastKind::Info, "请先勾选要同步的 Fork");
        }
        self.dialog = Some(Dialog {
            kind: DialogKind::SyncConfirm,
            count: targets.len(),
        });
        self.mark(DirtyArea::Dialog);
        Vec::new()
    }

    pub fn confirm_sync(&mut self) -> Vec<Effect> {
        let mut effects = Vec::new();
        let Some(token) = self.active_token() else {
            effects.extend(self.push_toast(ToastKind::Error, "请先选择一个 Token"));
            return effects;
        };
        let targets = self.sync_targets();
        if targets.is_empty() {
            self.dialog = None;
            self.mark(DirtyArea::Dialog);
            return effects;
        }
        self.dialog = None;
        self.mark(DirtyArea::Dialog);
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
            self.mark(DirtyArea::Progress);
            effects.extend(self.push_toast(
                ToastKind::Info,
                format!(
                    "同步完成：{updated} 个已更新，{latest} 个本来最新，{conflict} 个冲突，{failed} 个失败（fixture 模拟）"
                ),
            ));
            return effects;
        }
        self.session = self.session.wrapping_add(1);
        self.syncing = true;
        self.last_sync = (0, 0, 0, 0);
        self.progress = Some((Phase::Sync, 0, targets.len()));
        for row in &targets {
            Arc::make_mut(&mut self.statuses).insert(row.id, RepoStatus::syncing());
        }
        self.install_table_data();
        self.mark(DirtyArea::Progress);
        effects.push(Effect::StartSync {
            session: self.session,
            token,
            rows: targets,
            concurrency: self.settings.value.concurrency,
        });
        effects
    }

    pub fn apply_events(&mut self, events: Vec<AppEvent>) -> Vec<Effect> {
        let mut effects = Vec::new();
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
                    self.mark(DirtyArea::Progress);
                    effects.extend(self.push_toast(
                        ToastKind::Success,
                        format!(
                            "已加载 {} 个仓库，其中 {} 个是 Fork",
                            self.repos.len(),
                            self.repos.iter().filter(|row| row.fork).count()
                        ),
                    ));
                }
                AppEvent::LoadFailed { session, error } => {
                    if session != self.session {
                        continue;
                    }
                    self.loading = false;
                    self.progress = None;
                    effects.extend(
                        self.push_toast(ToastKind::Error, format!("加载失败：{}", error.message)),
                    );
                    log::warn!("load repositories failed: {}", error.display_text());
                    self.mark(DirtyArea::Progress);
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
                        self.mark(DirtyArea::Progress);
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
                    effects.extend(self.push_toast(
                        ToastKind::Info,
                        format!("检查完成：{total} 个 Fork 中 {behind} 个落后于上游"),
                    ));
                    self.mark(DirtyArea::Progress);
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
                    effects.extend(self.push_toast(
                        ToastKind::Info,
                        format!(
                            "同步完成：{updated} 个已更新，{latest} 个本来最新，{conflict} 个冲突，{failed} 个失败"
                        ),
                    ));
                    self.mark(DirtyArea::Progress);
                }
            }
        }
        if view_dirty {
            self.rebuild_view();
        } else if table_dirty {
            self.install_table_data();
        }
        effects
    }

    pub fn push_toast(&mut self, kind: ToastKind, text: impl Into<String>) -> Vec<Effect> {
        self.toast_id = self.toast_id.wrapping_add(1);
        let id = self.toast_id;
        self.toast = Some(Toast {
            id,
            kind,
            text: text.into(),
        });
        self.mark(DirtyArea::Toast);
        vec![Effect::ToastShown(id)]
    }

    pub fn clear_toast(&mut self, id: u64) -> Vec<Effect> {
        if self.toast.as_ref().is_some_and(|toast| toast.id == id) {
            self.toast = None;
            self.mark(DirtyArea::Toast);
        }
        Vec::new()
    }

    pub fn save_token(&mut self, name: &str, value: &str) -> Vec<Effect> {
        let mut effects = Vec::new();
        let name = name.trim().to_owned();
        let value = value.trim().to_owned();
        if name.is_empty() || value.is_empty() {
            effects.extend(self.push_toast(ToastKind::Error, "Token 名称和值都不能为空"));
            return effects;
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
            effects.extend(self.push_toast(ToastKind::Error, format!("Token 保存失败：{error}")));
            return effects;
        }
        self.form_script = Some(TokenFormScript::Clear);
        self.mark(DirtyArea::Form);
        self.mark(DirtyArea::Vault);
        effects.extend(self.push_toast(ToastKind::Success, "Token 已保存"));
        if edited_active {
            effects.extend(self.load_repos());
        }
        effects
    }

    pub fn begin_edit_token(&mut self, id: &str) -> Vec<Effect> {
        let Some(token) = self.vault.tokens.iter().find(|token| token.id == id) else {
            return Vec::new();
        };
        let (name, value) = (token.name.clone(), token.value.clone());
        self.editing_token = Some(id.to_owned());
        self.form_script = Some(TokenFormScript::Fill { name, value });
        self.mark(DirtyArea::Form);
        Vec::new()
    }

    pub fn cancel_edit_token(&mut self) -> Vec<Effect> {
        self.editing_token = None;
        self.form_script = Some(TokenFormScript::Clear);
        self.mark(DirtyArea::Form);
        Vec::new()
    }

    pub fn activate_token(&mut self, id: &str) -> Vec<Effect> {
        // 重复点击当前 Token 时只收起列表，不重新拉取仓库。
        if self.vault.active_id.as_deref() == Some(id) {
            return self.close_token_menu();
        }
        self.token_menu_open = false;
        self.mark(DirtyArea::TokenMenu);
        self.vault.set_active(id);
        if let Err(error) = self.vault_store.save(&self.vault) {
            return self.push_toast(ToastKind::Error, format!("Token 保存失败：{error}"));
        }
        self.mark(DirtyArea::Vault);
        self.load_repos()
    }

    pub fn delete_token(&mut self, id: &str) -> Vec<Effect> {
        let mut effects = Vec::new();
        let was_active = self.vault.active_id.as_deref() == Some(id);
        self.vault.remove(id);
        if let Err(error) = self.vault_store.save(&self.vault) {
            effects.extend(self.push_toast(ToastKind::Error, format!("Token 保存失败：{error}")));
            return effects;
        }
        self.dialog = None;
        self.mark(DirtyArea::Dialog);
        self.mark(DirtyArea::Vault);
        effects.extend(self.push_toast(ToastKind::Info, "Token 已删除"));
        if was_active {
            self.repos = Arc::new(Vec::new());
            self.view = Arc::new(Vec::new());
            self.statuses = Arc::new(HashMap::new());
            self.sync_selected.clear();
            self.detail_id = None;
            self.counts = StatusCounts::default();
            self.install_table_data();
            if self.active_token().is_some() {
                effects.extend(self.load_repos());
            } else {
                effects.extend(self.set_page(Page::Tokens));
            }
        }
        effects
    }

    pub fn open_delete_token(&mut self, id: &str) -> Vec<Effect> {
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
        self.mark(DirtyArea::Dialog);
        Vec::new()
    }

    pub fn confirm_dialog(&mut self) -> Vec<Effect> {
        let Some(dialog) = self.dialog.take() else {
            return Vec::new();
        };
        self.mark(DirtyArea::Dialog);
        match dialog.kind {
            DialogKind::SyncConfirm => self.confirm_sync(),
            DialogKind::DeleteToken { id, .. } => self.delete_token(&id),
        }
    }

    pub fn close_dialog(&mut self) -> Vec<Effect> {
        self.dialog = None;
        self.mark(DirtyArea::Dialog);
        Vec::new()
    }

    pub fn toggle_revealed_token(&mut self, id: &str) -> Vec<Effect> {
        self.revealed_token = if self.revealed_token.as_deref() == Some(id) {
            None
        } else {
            Some(id.to_owned())
        };
        self.mark(DirtyArea::Form);
        Vec::new()
    }

    /// Ctrl+C 复制当前详情仓库的名称，Ctrl+Shift+C 复制分项详情。
    pub fn copy_detail(&mut self, details: bool) -> Vec<Effect> {
        let Some(row) = self.detail_repo().cloned() else {
            return Vec::new();
        };
        let text = if details {
            table::repo_details_text(&row, self.status_of(row.id))
        } else {
            row.full_name.to_string()
        };
        let mut effects = vec![Effect::CopyText(text)];
        effects.extend(self.push_toast(
            ToastKind::Info,
            if details {
                "已复制仓库详情"
            } else {
                "已复制仓库名称"
            },
        ));
        effects
    }

    pub fn toggle_detail_sync(&mut self) -> Vec<Effect> {
        let Some(id) = self.detail_id else {
            return Vec::new();
        };
        let checked = !self.sync_selected.contains(&id);
        self.set_sync_selected(id, checked)
    }

    pub fn set_window_bounds(&mut self, bounds: SavedWindow) -> Vec<Effect> {
        self.settings.value.window = Some(bounds);
        self.mark(DirtyArea::Settings);
        Vec::new()
    }

    pub fn save_settings(&self) {
        let _ = self.settings.save();
    }

    pub fn install_fixture(&mut self) -> Vec<Effect> {
        let mut effects = Vec::new();
        self.repos = Arc::new(gfs_fixture::rows(500));
        self.statuses = Arc::new(gfs_fixture::statuses(&self.repos));
        self.sync_selected.clear();
        for row in self.repos.iter().filter(|row| row.fork).take(3) {
            self.sync_selected.insert(row.id);
        }
        self.detail_id = self.repos.iter().find(|row| row.fork).map(|row| row.id);
        if self.vault.tokens.is_empty() {
            let id = "fixture-token".to_owned();
            self.vault.tokens.push(TokenEntry {
                id: id.clone(),
                name: "演示 Token".into(),
                value: "ghp_demo1234567890abcdef".into(),
            });
            self.vault.active_id = Some(id);
            self.mark(DirtyArea::Vault);
        }
        self.rebuild_view();
        effects.extend(self.push_toast(ToastKind::Info, "已加载 500 条模拟仓库（fixture 模式）"));
        effects
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn session_with_fixture() -> Session {
        let mut session = Session::for_tests();
        session.install_fixture();
        session
    }

    #[test]
    fn cli_parses_the_documented_flags() {
        let cli = Cli::from_args(
            ["--theme", "dark", "--page", "tokens", "--fixture"]
                .into_iter()
                .map(str::to_owned),
        );
        assert_eq!(cli.theme, Some(ThemePref::Dark));
        assert_eq!(cli.page, Some(Page::Tokens));
        assert!(cli.fixture);
        assert!(!cli.opaque_window);
    }

    #[test]
    fn fixture_installs_three_selected_forks_and_a_detail_row() {
        let session = session_with_fixture();
        assert_eq!(session.repos.len(), 500);
        assert_eq!(session.sync_selected.len(), 3);
        assert!(session.detail_id.is_some());
        assert!(session.active_token_name().is_some());
        assert!(!session.table_data().is_empty());
    }

    #[test]
    fn filtering_rebuilds_the_view_and_counts() {
        let mut session = session_with_fixture();
        let forks_only = session.view.len();
        session.set_only_forks(false);
        assert!(session.view.len() > forks_only);
        session.set_only_forks(true);
        assert_eq!(session.view.len(), forks_only);
        session.set_filter(StatusFilter::Behind);
        assert!(
            session
                .view
                .iter()
                .all(|index| session.repos[*index as usize].fork)
        );
        assert!(session.counts.behind >= session.view.len());
    }

    #[test]
    fn stale_events_are_ignored() {
        let mut session = session_with_fixture();
        let stale = session.session.wrapping_sub(1);
        let effects = session.apply_events(vec![AppEvent::CheckFinished {
            session: stale,
            total: 9,
        }]);
        assert!(effects.is_empty());
    }

    #[test]
    fn status_events_update_the_matching_row_cells() {
        let mut session = session_with_fixture();
        let id = *session.view.first().unwrap();
        let row_id = session.repos[id as usize].id;
        let effects = session.apply_events(vec![AppEvent::Status {
            session: session.session,
            id: row_id,
            status: RepoStatus::behind(3, 0),
        }]);
        assert!(effects.is_empty());
        assert_eq!(
            session.table_data().cells[0].status_text.as_ref(),
            "落后 3 个提交"
        );
        assert_eq!(
            session.table_data().cells[0].status_kind,
            StatusKind::Behind
        );
    }

    #[test]
    fn token_validation_rejects_empty_values() {
        let mut session = Session::for_tests();
        let effects = session.save_token(" ", "x");
        assert!(matches!(effects.first(), Some(Effect::ToastShown(_))));
        assert_eq!(
            session.toast.as_ref().unwrap().text,
            "Token 名称和值都不能为空"
        );
        assert!(session.vault.tokens.is_empty());
    }

    #[test]
    fn deleting_the_active_token_clears_the_rows() {
        let mut session = Session::for_tests();
        let id = session.vault.add("work".into(), "ghp_1".into());
        session.vault.set_active(&id);
        session.vault_store.save(&session.vault).unwrap();
        session.repos = Arc::new(gfs_fixture::rows(4));
        session.rebuild_view();
        session.delete_token(&id);
        assert!(session.repos.is_empty());
        assert!(session.vault.tokens.is_empty());
        assert_eq!(
            session.toast.as_ref().map(|toast| toast.text.as_str()),
            Some("Token 已删除")
        );
    }

    #[test]
    fn switching_theme_and_scale_marks_settings_dirty() {
        let mut session = Session::for_tests();
        session.take_dirty();
        session.set_theme(ThemePref::Dark);
        session.set_skin(SkinPref::nothing());
        session.set_font_scale(1.25);
        let dirty = session.take_dirty();
        assert!(dirty.contains(&DirtyArea::Settings));
        assert!(dirty.contains(&DirtyArea::TableLayout));
        assert_eq!(session.settings.value.font_scale, 1.25);
        assert_eq!(session.settings.value.skin, SkinPref::nothing());
    }
}
