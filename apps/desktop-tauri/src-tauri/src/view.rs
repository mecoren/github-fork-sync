//! 前端快照与增量 patch 的序列化视图。
//!
//! 所有文案、时间、掩码、排序/筛选结果、菜单模型都在 `gfs-session` 里算好，
//! 这里只做字段改名与切分，避免前端再实现一遍业务逻辑。状态流式更新按行 id
//! 做 diff，只下发变化的单元格，避免每 16ms 重传 500 行。

use std::collections::HashMap;

use gfs_model::{SortKey, StatusFilter, StatusKind, format};
use gfs_session::menus::{MenuIcon, TableMenu, TableMenuItem};
use gfs_session::table::{self, RowCells};
use gfs_session::{Dialog, DirtyArea, Phase, Session, ToastKind};
use gfs_settings::{Page, ThemePref};
use serde::Serialize;

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CellView {
    pub id: u64,
    pub row_id: String,
    pub checkbox_id: String,
    pub homepage_id: Option<String>,
    pub fork: bool,
    pub name: String,
    pub owner: String,
    pub description: Option<String>,
    pub status_text: String,
    pub status_kind: &'static str,
    pub updated: String,
    pub homepage_label: Option<String>,
    pub homepage_url: Option<String>,
}

impl CellView {
    fn from(cells: &RowCells) -> Self {
        Self {
            id: cells.id,
            row_id: cells.row_id.to_string(),
            checkbox_id: cells.checkbox_id.to_string(),
            homepage_id: cells.homepage_id.as_ref().map(|id| id.to_string()),
            fork: cells.fork,
            name: cells.name.to_string(),
            owner: cells.owner.to_string(),
            description: cells.description.as_ref().map(|text| text.to_string()),
            status_text: cells.status_text.to_string(),
            status_kind: status_kind(cells.status_kind),
            updated: cells.updated.to_string(),
            homepage_label: cells.homepage.as_ref().map(|(label, _)| label.to_string()),
            homepage_url: cells.homepage.as_ref().map(|(_, url)| url.to_string()),
        }
    }
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ColumnView {
    pub key: String,
    pub label: String,
    pub description: String,
    pub summary: Option<String>,
    pub width: f32,
    pub min: f32,
    pub max: f32,
    pub sort_key: Option<&'static str>,
    pub right: bool,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DetailView {
    pub id: u64,
    pub full_name: String,
    pub owner: String,
    pub name: String,
    pub fork: bool,
    pub private: bool,
    pub description: String,
    pub homepage: Option<String>,
    pub homepage_label: Option<String>,
    pub default_branch: String,
    pub parent_full_name: Option<String>,
    pub parent_default_branch: Option<String>,
    pub html_url: String,
    pub upstream_url: Option<String>,
    pub language: Option<String>,
    pub stars: u32,
    pub latest_commit: String,
    pub status_kind: &'static str,
    pub status_text: String,
    pub status_detail: Option<String>,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SettingsView {
    pub theme: ThemePref,
    pub font_scale: f32,
    pub concurrency: usize,
    pub details_shown: bool,
    pub details_width: f32,
    /// 详情栏宽度的可拖动范围（由 `Session::clamp_details_width` 推导），
    /// 前端直接使用，避免再写一份 clamp 公式。
    pub details_min_width: f32,
    pub details_max_width: f32,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TokenView {
    pub id: String,
    pub name: String,
    pub masked: String,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct VaultView {
    pub active_id: Option<String>,
    pub active_name: Option<String>,
    pub tokens: Vec<TokenView>,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ToastView {
    pub id: u64,
    pub kind: &'static str,
    pub text: String,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DialogView {
    pub title: &'static str,
    pub body: String,
    pub confirm_label: &'static str,
    pub danger: bool,
    pub icon: &'static str,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MenuItemView {
    pub label: String,
    pub icon: Option<&'static str>,
    pub checked: bool,
    pub disabled: bool,
    pub separator: bool,
    pub hint: Option<String>,
    pub children: Vec<MenuItemView>,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MenuView {
    pub items: Vec<MenuItemView>,
    pub position: [f32; 2],
    pub open_sub: Option<usize>,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ProgressView {
    pub phase: &'static str,
    pub done: usize,
    pub total: usize,
    pub text: String,
    pub share: f32,
    pub label: &'static str,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CountsView {
    pub all: usize,
    pub behind: usize,
    pub ahead: usize,
    pub latest: usize,
    pub problem: usize,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MetricsView {
    pub repos: usize,
    pub forks: usize,
    pub behind: usize,
    pub selected: usize,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct StatusbarView {
    pub token: Option<String>,
    pub repos: usize,
    pub forks: usize,
    pub phase: Option<&'static str>,
    pub progress_text: Option<String>,
    pub progress_share: f32,
    pub selected: usize,
    pub concurrency: usize,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FlagsView {
    pub loading: bool,
    pub checking: bool,
    pub syncing: bool,
    pub only_forks: bool,
    pub filter: &'static str,
    pub sort_key: &'static str,
    pub sort_descending: bool,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RowsView {
    /// 过滤/排序后的行序（仅在变化时下发）。
    pub view: Option<Vec<u64>>,
    /// 仅包含变化的单元格。
    pub cells: Vec<CellView>,
    pub counts: CountsView,
    pub metrics: MetricsView,
    pub statusbar: StatusbarView,
    pub flags: FlagsView,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FormView {
    pub clear: bool,
    pub name: Option<String>,
    pub value: Option<String>,
    pub editing: bool,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RevealedView {
    pub id: String,
    pub value: String,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub page: Page,
    pub nav_expanded: bool,
    pub settings: SettingsView,
    pub vault: VaultView,
    pub query: String,
    pub flags: FlagsView,
    pub counts: CountsView,
    pub metrics: MetricsView,
    pub statusbar: StatusbarView,
    pub progress: Option<ProgressView>,
    pub cells: Vec<CellView>,
    pub view: Vec<u64>,
    pub columns: Vec<ColumnView>,
    pub name_width: f32,
    pub segment_style: &'static str,
    pub compact_actions: bool,
    pub sync_selected: Vec<u64>,
    pub detail_id: Option<u64>,
    pub detail: Option<DetailView>,
    pub toast: Option<ToastView>,
    pub dialog: Option<DialogView>,
    pub menu: Option<MenuView>,
    pub token_menu_open: bool,
    pub form: Option<FormView>,
    pub revealed: Option<RevealedView>,
    pub active_token_name: Option<String>,
    pub fixture: bool,
    pub mica: bool,
    pub theme_override: Option<ThemePref>,
    pub version: String,
}

#[derive(Serialize, Clone, Debug)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum StatePatch {
    Page {
        page: Page,
        token_menu_open: bool,
    },
    Settings {
        settings: SettingsView,
        nav_expanded: bool,
        /// 并发数等设置会进入状态栏，必须随设置一起下发，否则状态栏停在旧值。
        statusbar: StatusbarView,
    },
    Vault {
        vault: VaultView,
        /// 当前 Token 名称显示在状态栏。
        statusbar: StatusbarView,
    },
    Query {
        query: String,
    },
    Selection {
        sync_selected: Vec<u64>,
        detail_id: Option<u64>,
        detail: Box<Option<DetailView>>,
        scroll_to: Option<usize>,
        /// 勾选数量同时出现在指标带与状态栏。
        metrics: MetricsView,
        statusbar: StatusbarView,
    },
    Rows {
        rows: RowsView,
        detail: Box<Option<DetailView>>,
    },
    Progress {
        progress: Option<ProgressView>,
        statusbar: StatusbarView,
        /// 检查/同步/加载的起止只标记 Progress，忙碌标志必须在这里一起复位。
        flags: FlagsView,
    },
    Toast {
        toast: Option<ToastView>,
    },
    Dialog {
        dialog: Option<DialogView>,
    },
    Menu {
        menu: Option<MenuView>,
    },
    TokenMenu {
        open: bool,
    },
    TableLayout {
        columns: Vec<ColumnView>,
        name_width: f32,
        segment_style: &'static str,
        compact_actions: bool,
    },
    Form {
        form: Option<FormView>,
        revealed: Option<RevealedView>,
        /// 没有表单脚本时（例如仅切换 Token 显隐）前端仍需保留编辑态，
        /// 因此单独下发当前是否处于编辑模式。
        editing: bool,
    },
}

/// 增量下发的缓存：上次发送的行序与单元格，用于计算 Rows patch。
#[derive(Default)]
pub struct PatchCache {
    pub view: Vec<u64>,
    pub cells: HashMap<u64, CellView>,
}

pub fn snapshot(
    session: &mut Session,
    cache: &mut PatchCache,
    mica: bool,
    theme_override: Option<ThemePref>,
) -> Snapshot {
    let cells: Vec<CellView> = session
        .table_data()
        .cells
        .iter()
        .map(CellView::from)
        .collect();
    cache.cells = cells.iter().map(|cell| (cell.id, cell.clone())).collect();
    cache.view = row_ids(session);
    let form = session
        .take_form_script()
        .map(|script| form_view(script, session.editing_token.is_some()));
    let _ = session.take_dirty();
    Snapshot {
        page: session.page,
        nav_expanded: session.nav_expanded,
        settings: settings(session),
        vault: vault(session),
        query: session.query.clone(),
        flags: flags(session),
        counts: counts(session),
        metrics: metrics(session),
        statusbar: statusbar(session),
        progress: progress(session),
        cells,
        view: row_ids(session),
        columns: columns(session),
        name_width: session.table_name_width(),
        segment_style: segment_style(session),
        compact_actions: session.compact_actions(),
        sync_selected: sorted_selection(session),
        detail_id: session.detail_id,
        detail: detail(session),
        toast: toast(session),
        dialog: session.dialog.as_ref().map(dialog),
        menu: session.table_menu.as_ref().map(menu),
        token_menu_open: session.token_menu_open,
        form,
        revealed: revealed(session),
        active_token_name: session.active_token_name().map(str::to_owned),
        fixture: session.fixture,
        mica,
        theme_override,
        version: env!("CARGO_PKG_VERSION").to_owned(),
    }
}

pub fn patches(session: &mut Session, cache: &mut PatchCache) -> Vec<StatePatch> {
    let dirty = session.take_dirty();
    let mut out = Vec::new();
    for area in dirty {
        match area {
            DirtyArea::Page => out.push(StatePatch::Page {
                page: session.page,
                token_menu_open: session.token_menu_open,
            }),
            DirtyArea::Settings => out.push(StatePatch::Settings {
                settings: settings(session),
                nav_expanded: session.nav_expanded,
                statusbar: statusbar(session),
            }),
            DirtyArea::Vault => out.push(StatePatch::Vault {
                vault: vault(session),
                statusbar: statusbar(session),
            }),
            DirtyArea::Query => out.push(StatePatch::Query {
                query: session.query.clone(),
            }),
            DirtyArea::Selection => out.push(StatePatch::Selection {
                sync_selected: sorted_selection(session),
                detail_id: session.detail_id,
                detail: Box::new(detail(session)),
                scroll_to: session.take_scroll_target(),
                metrics: metrics(session),
                statusbar: statusbar(session),
            }),
            DirtyArea::Rows => out.push(StatePatch::Rows {
                rows: rows(session, cache),
                detail: Box::new(detail(session)),
            }),
            DirtyArea::Progress => out.push(StatePatch::Progress {
                progress: progress(session),
                statusbar: statusbar(session),
                flags: flags(session),
            }),
            DirtyArea::Toast => out.push(StatePatch::Toast {
                toast: toast(session),
            }),
            DirtyArea::Dialog => out.push(StatePatch::Dialog {
                dialog: session.dialog.as_ref().map(dialog),
            }),
            DirtyArea::Menu => out.push(StatePatch::Menu {
                menu: session.table_menu.as_ref().map(menu),
            }),
            DirtyArea::TokenMenu => out.push(StatePatch::TokenMenu {
                open: session.token_menu_open,
            }),
            DirtyArea::TableLayout => out.push(StatePatch::TableLayout {
                columns: columns(session),
                name_width: session.table_name_width(),
                segment_style: segment_style(session),
                compact_actions: session.compact_actions(),
            }),
            DirtyArea::Form => out.push(StatePatch::Form {
                form: session
                    .take_form_script()
                    .map(|script| form_view(script, session.editing_token.is_some())),
                revealed: revealed(session),
                editing: session.editing_token.is_some(),
            }),
        }
    }
    out
}

fn rows(session: &Session, cache: &mut PatchCache) -> RowsView {
    let data = session.table_data();
    let mut current = HashMap::with_capacity(data.cells.len());
    let mut changed = Vec::new();
    for cells in data.cells.iter() {
        let cell = CellView::from(cells);
        if cache.cells.get(&cell.id) != Some(&cell) {
            changed.push(cell.clone());
        }
        current.insert(cell.id, cell);
    }
    cache.cells = current;
    let view = row_ids(session);
    let view_changed = cache.view != view;
    if view_changed {
        cache.view = view.clone();
    }
    RowsView {
        view: view_changed.then_some(view),
        cells: changed,
        counts: counts(session),
        metrics: metrics(session),
        statusbar: statusbar(session),
        flags: flags(session),
    }
}

fn settings(session: &Session) -> SettingsView {
    let value = &session.settings.value;
    // clamp(f32::MAX) 只保留上界：min(560, 空间上限)；下界随之上移。
    let max_width = session.clamp_details_width(f32::MAX);
    SettingsView {
        theme: value.theme,
        font_scale: value.font_scale,
        concurrency: value.concurrency,
        details_shown: value.details_shown,
        details_width: value.details_width,
        details_min_width: gfs_session::table::DETAILS_MIN_WIDTH.min(max_width),
        details_max_width: max_width,
    }
}

fn vault(session: &Session) -> VaultView {
    VaultView {
        active_id: session.vault.active_id.clone(),
        active_name: session.active_token_name().map(str::to_owned),
        tokens: session
            .vault
            .tokens
            .iter()
            .map(|token| TokenView {
                id: token.id.clone(),
                name: token.name.clone(),
                masked: format::mask_token(&token.value),
            })
            .collect(),
    }
}

fn toast(session: &Session) -> Option<ToastView> {
    session.toast.as_ref().map(|toast| ToastView {
        id: toast.id,
        kind: match toast.kind {
            ToastKind::Info => "info",
            ToastKind::Success => "success",
            ToastKind::Error => "error",
        },
        text: toast.text.clone(),
    })
}

fn dialog(dialog: &Dialog) -> DialogView {
    DialogView {
        title: dialog.title(),
        body: dialog.body(),
        confirm_label: dialog.confirm_label(),
        danger: dialog.danger(),
        icon: if dialog.danger() { "warning" } else { "fork" },
    }
}

fn detail(session: &Session) -> Option<DetailView> {
    let row = session.detail_repo()?;
    let status = session.status_of(row.id);
    Some(DetailView {
        id: row.id,
        full_name: row.full_name.to_string(),
        owner: row.owner.to_string(),
        name: row.name.to_string(),
        fork: row.fork,
        private: row.private,
        description: row.description.to_string(),
        homepage: row.homepage.as_ref().map(|value| value.to_string()),
        homepage_label: row
            .homepage
            .as_ref()
            .and_then(|value| format::homepage_label(value)),
        default_branch: row.default_branch.to_string(),
        parent_full_name: row.parent_full_name.as_ref().map(|value| value.to_string()),
        parent_default_branch: row
            .parent_default_branch
            .as_ref()
            .map(|value| value.to_string()),
        html_url: row.html_url.to_string(),
        upstream_url: row
            .parent_full_name
            .as_ref()
            .map(|name| format!("https://github.com/{name}")),
        language: row.language.as_ref().map(|value| value.to_string()),
        stars: row.stars,
        latest_commit: row
            .latest_commit_at
            .map_or_else(|| "—".to_owned(), format::absolute_time),
        status_kind: status.map_or("unknown", |status| status_kind(status.kind)),
        status_text: status.map_or_else(|| "未检查".to_owned(), |status| status.text.to_string()),
        status_detail: status.and_then(|status| status.detail.as_ref().map(|d| d.to_string())),
    })
}

fn menu(menu: &TableMenu) -> MenuView {
    MenuView {
        items: menu.items.iter().map(menu_item).collect(),
        position: [menu.position.0, menu.position.1],
        open_sub: menu.open_sub,
    }
}

fn menu_item(item: &TableMenuItem) -> MenuItemView {
    MenuItemView {
        label: item.label.clone(),
        icon: item.icon.map(menu_icon),
        checked: item.checked,
        disabled: item.disabled,
        separator: item.separator,
        hint: item.hint.clone(),
        children: item.children.iter().map(menu_item).collect(),
    }
}

fn menu_icon(icon: MenuIcon) -> &'static str {
    match icon {
        MenuIcon::SortAscending => "sortAscending",
        MenuIcon::SortDescending => "sortDescending",
        MenuIcon::EyeOff => "eyeOff",
        MenuIcon::MoveHorizontal => "moveHorizontal",
        MenuIcon::Columns3 => "columns3",
        MenuIcon::RotateCcw => "rotateCcw",
        MenuIcon::PanelRight => "panelRight",
        MenuIcon::SquareArrowOutUpRight => "squareArrowOutUpRight",
        MenuIcon::Copy => "copy",
        MenuIcon::RefreshCw => "refreshCw",
        MenuIcon::Check => "check",
        MenuIcon::CheckCheck => "checkCheck",
        MenuIcon::GitFork => "gitFork",
    }
}

fn columns(session: &Session) -> Vec<ColumnView> {
    let data = session.table_data();
    let layout = &session.settings.value.repo_table;
    let mut out = Vec::new();
    for key in table::visible_keys(layout) {
        let width = if key == "name" {
            session.table_name_width()
        } else {
            layout
                .width(&key)
                .unwrap_or_else(|| table::default_width(&key))
        };
        let summary = match key.as_str() {
            "name" => Some(data.name_summary.to_string()),
            "status" => Some(data.behind_summary.to_string()),
            "updated" => Some(data.updated_summary.to_string()),
            _ => None,
        };
        out.push(ColumnView {
            description: table::column_description(&key).to_owned(),
            label: table::column_label(&key).to_owned(),
            sort_key: table::sort_key_for(&key).map(sort_key),
            right: matches!(key.as_str(), "status" | "updated"),
            width,
            min: table::min_width(&key),
            max: table::max_width(&key),
            summary,
            key,
        });
    }
    out
}

fn counts(session: &Session) -> CountsView {
    let counts = session.counts;
    CountsView {
        all: counts.all,
        behind: counts.behind,
        ahead: counts.ahead,
        latest: counts.latest,
        problem: counts.problem,
    }
}

fn metrics(session: &Session) -> MetricsView {
    let metrics = session.metrics();
    MetricsView {
        repos: metrics.repos,
        forks: metrics.forks,
        behind: metrics.behind,
        selected: metrics.selected,
    }
}

fn statusbar(session: &Session) -> StatusbarView {
    let status = session.statusbar();
    StatusbarView {
        token: status.token,
        repos: status.repos,
        forks: status.forks,
        phase: status.phase.map(phase),
        progress_text: status.progress_text,
        progress_share: status.progress_share,
        selected: status.selected,
        concurrency: status.concurrency,
    }
}

fn progress(session: &Session) -> Option<ProgressView> {
    let status = session.statusbar();
    let (phase, done, total) = session.progress?;
    Some(ProgressView {
        phase: phase_name(phase),
        done,
        total,
        text: status.progress_text.unwrap_or_default(),
        share: status.progress_share,
        label: gfs_session::phase_label(phase),
    })
}

fn flags(session: &Session) -> FlagsView {
    FlagsView {
        loading: session.loading,
        checking: session.checking,
        syncing: session.syncing,
        only_forks: session.only_forks,
        filter: filter(session.filter),
        sort_key: sort_key(session.sort.key),
        sort_descending: session.sort.descending,
    }
}

fn form_view(script: gfs_session::TokenFormScript, editing: bool) -> FormView {
    match script {
        gfs_session::TokenFormScript::Clear => FormView {
            clear: true,
            name: None,
            value: None,
            editing,
        },
        gfs_session::TokenFormScript::Fill { name, value } => FormView {
            clear: false,
            name: Some(name),
            value: Some(value),
            editing,
        },
    }
}

fn revealed(session: &Session) -> Option<RevealedView> {
    let id = session.revealed_token.as_deref()?;
    let token = session.vault.tokens.iter().find(|token| token.id == id)?;
    Some(RevealedView {
        id: id.to_owned(),
        value: token.value.clone(),
    })
}

fn sorted_selection(session: &Session) -> Vec<u64> {
    let mut selected: Vec<u64> = session.sync_selected.iter().copied().collect();
    selected.sort_unstable();
    selected
}

/// 前端按仓库 id 渲染表格（`Session::view` 存的是仓库下标）。
fn row_ids(session: &Session) -> Vec<u64> {
    session
        .view
        .iter()
        .filter_map(|&index| session.repos.get(index as usize).map(|row| row.id))
        .collect()
}

fn segment_style(session: &Session) -> &'static str {
    match session.segment_style() {
        gfs_session::SegmentStyle::Full => "full",
        gfs_session::SegmentStyle::WithoutCounts => "withoutCounts",
        gfs_session::SegmentStyle::Icons => "icons",
    }
}

fn status_kind(kind: StatusKind) -> &'static str {
    match kind {
        StatusKind::Unknown => "unknown",
        StatusKind::Checking => "checking",
        StatusKind::Behind => "behind",
        StatusKind::Ahead => "ahead",
        StatusKind::Latest => "latest",
        StatusKind::Synced => "synced",
        StatusKind::Problem => "problem",
    }
}

fn filter(filter: StatusFilter) -> &'static str {
    match filter {
        StatusFilter::All => "all",
        StatusFilter::Behind => "behind",
        StatusFilter::Ahead => "ahead",
        StatusFilter::Latest => "latest",
        StatusFilter::Problem => "problem",
    }
}

fn sort_key(key: SortKey) -> &'static str {
    match key {
        SortKey::Name => "name",
        SortKey::Status => "status",
        SortKey::Updated => "updated",
        SortKey::Description => "description",
        SortKey::Homepage => "homepage",
    }
}

fn phase(phase: Phase) -> &'static str {
    phase_name(phase)
}

fn phase_name(phase: Phase) -> &'static str {
    match phase {
        Phase::Check => "check",
        Phase::Sync => "sync",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gfs_runtime::AppEvent;
    use std::sync::Arc;

    fn fixture_session() -> Session {
        let mut session = Session::for_tests();
        session.install_fixture();
        session.take_dirty();
        session
    }

    fn online_session() -> Session {
        let mut session = Session::for_tests();
        let id = session.vault.add("work".into(), "ghp_1".into());
        session.vault.set_active(&id);
        session.repos = Arc::new(gfs_fixture::rows(4));
        session.rebuild_view();
        session.take_dirty();
        session
    }

    fn progress_patch(patches: &[StatePatch]) -> &StatePatch {
        patches
            .iter()
            .find(|patch| matches!(patch, StatePatch::Progress { .. }))
            .expect("progress patch")
    }

    #[test]
    fn progress_patch_stops_the_busy_state() {
        let mut session = online_session();
        session.check_status();
        assert!(session.checking);
        let patches = patches(&mut session, &mut PatchCache::default());
        let StatePatch::Progress { flags, .. } = progress_patch(&patches) else {
            unreachable!()
        };
        assert!(flags.checking);
        assert!(!flags.loading);
    }

    #[test]
    fn selection_patch_refreshes_metrics_and_statusbar() {
        let mut session = fixture_session();
        let id = session.view.first().copied().expect("visible row");
        let row_id = session.repos[id as usize].id;
        session.set_sync_selected(row_id, true);
        let patches = patches(&mut session, &mut PatchCache::default());
        let StatePatch::Selection {
            metrics, statusbar, ..
        } = patches
            .iter()
            .find(|patch| matches!(patch, StatePatch::Selection { .. }))
            .expect("selection patch")
        else {
            unreachable!()
        };
        assert_eq!(metrics.selected, session.sync_selected.len());
        assert_eq!(statusbar.selected, session.sync_selected.len());
    }

    #[test]
    fn settings_patch_refreshes_concurrency_in_the_statusbar() {
        let mut session = fixture_session();
        session.set_concurrency(8);
        let patches = patches(&mut session, &mut PatchCache::default());
        let StatePatch::Settings { statusbar, .. } = patches
            .iter()
            .find(|patch| matches!(patch, StatePatch::Settings { .. }))
            .expect("settings patch")
        else {
            unreachable!()
        };
        assert_eq!(statusbar.concurrency, 8);
    }

    #[test]
    fn revealing_a_token_keeps_the_editing_flag() {
        let mut session = fixture_session();
        let id = session
            .vault
            .tokens
            .first()
            .map(|token| token.id.clone())
            .expect("fixture token");
        session.begin_edit_token(&id);
        let _ = patches(&mut session, &mut PatchCache::default());
        session.toggle_revealed_token(&id);
        let patches = patches(&mut session, &mut PatchCache::default());
        let StatePatch::Form { form, editing, .. } = patches
            .iter()
            .find(|patch| matches!(patch, StatePatch::Form { .. }))
            .expect("form patch")
        else {
            unreachable!()
        };
        assert!(form.is_none());
        assert!(*editing);
    }

    #[test]
    fn vault_patch_carries_the_active_token_name() {
        // 不使用 activate_token：它需要写 DPAPI vault 文件，测试环境未必可写。
        // install_fixture 会标记 Vault 并把演示 Token 设为当前。
        let mut session = Session::for_tests();
        session.install_fixture();
        let patches = patches(&mut session, &mut PatchCache::default());
        let StatePatch::Vault { statusbar, .. } = patches
            .iter()
            .find(|patch| matches!(patch, StatePatch::Vault { .. }))
            .expect("vault patch")
        else {
            unreachable!()
        };
        assert_eq!(statusbar.token.as_deref(), Some("演示 Token"));
    }

    #[test]
    fn finished_check_clears_the_busy_state_through_events() {
        let mut session = online_session();
        session.check_status();
        assert!(session.checking);
        let effects = session.apply_events(vec![AppEvent::CheckFinished {
            session: session.session,
            total: 3,
        }]);
        assert!(!session.checking);
        assert!(!effects.is_empty());
        let patches = patches(&mut session, &mut PatchCache::default());
        let StatePatch::Progress { flags, .. } = progress_patch(&patches) else {
            unreachable!()
        };
        assert!(!flags.checking);
    }
}
