//! Dart 侧消费的数据结构。
//!
//! 这里只做「状态 → 可渲染数据」的映射，不复制任何业务规则：
//! 过滤、排序、状态机、错误文案全部来自 `gfs-state` / `gfs-model`。

use std::sync::Arc;

use gfs_model::{RepoRow, RepoStatus, StatusKind, format};
use gfs_settings::{Page, Settings, ThemePref};
use gfs_state::{
    Dialog as StateDialog, DialogKind, Effect, TableMenuItem, TableMenuState, Toast, ToastKind,
};

/// 启动配置。移动端由 Dart 传入沙盒路径与安全存储中的数据密钥。
pub struct AppConfig {
    /// 设置文件完整路径；为空时使用平台默认目录。
    pub settings_path: Option<String>,
    /// Token 文件完整路径；为空时使用平台默认目录。
    pub vault_path: Option<String>,
    /// 日志目录；为空时使用平台默认目录。
    pub log_dir: Option<String>,
    /// AES-256 数据密钥（32 字节）。移动端必填；Windows 桌面调试可留空走 DPAPI。
    pub vault_key: Vec<u8>,
    /// 起始页：repos | tokens | settings；为空时沿用设置里的 start_page。
    pub page: String,
    /// 临时覆盖主题：light | dark；为空沿用设置。
    pub theme: Option<String>,
    /// 演示模式：500 条模拟数据，检查/同步走本地模拟。
    pub fixture: bool,
    /// 初始视口宽度，用于推算列宽与详情面板宽度。
    pub viewport_width: f64,
}

/// 全量元数据快照：除表格单元格以外的所有界面状态。
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MetaSnapshot {
    pub generation: i64,
    pub table_revision: i64,
    pub page: String,
    pub nav_expanded: bool,
    pub fixture: bool,
    pub theme: String,
    pub font_scale: f64,
    pub concurrency: u32,
    pub query: String,
    pub only_forks: bool,
    pub filter: String,
    pub sort_key: String,
    pub sort_descending: bool,
    pub loading: bool,
    pub checking: bool,
    pub syncing: bool,
    pub progress: Option<ProgressDto>,
    pub counts: CountsDto,
    pub repo_count: u32,
    pub fork_count: u32,
    pub selected_count: u32,
    pub visible_selected: u32,
    pub all_visible_selected: bool,
    pub selected_ids: Vec<i64>,
    pub detail_id: Option<i64>,
    pub details_shown: bool,
    /// 详情栏宽度：桌面端拖动与恢复默认时使用。
    pub details_width: f64,
    pub tokens: Vec<TokenDto>,
    pub active_token_name: Option<String>,
    pub editing_token: Option<String>,
    pub revealed_token: Option<String>,
    pub token_menu_open: bool,
    pub dialog: Option<DialogDto>,
    pub toast: Option<ToastDto>,
    pub menu: Option<MenuDto>,
    pub columns: Vec<ColumnDto>,
    pub layout: LayoutDto,
    pub detail: Option<DetailDto>,
    pub sync_summary: SyncSummaryDto,
    pub view_len: u32,
    pub viewport_width: f64,
    pub table_width: f64,
    pub name_summary: String,
    pub behind_summary: String,
    pub updated_summary: String,
}

/// 表格行快照：仅在 `table_revision` 变化时重新拉取。
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RowsSnapshot {
    pub table_revision: i64,
    pub rows: Vec<RowDto>,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProgressDto {
    pub phase: String,
    pub done: u32,
    pub total: u32,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CountsDto {
    pub all: u32,
    pub behind: u32,
    pub ahead: u32,
    pub latest: u32,
    pub problem: u32,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncSummaryDto {
    pub updated: u32,
    pub latest: u32,
    pub conflict: u32,
    pub failed: u32,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RowDto {
    pub id: i64,
    pub fork: bool,
    pub name: String,
    pub owner: String,
    pub description: Option<String>,
    pub status_text: String,
    pub status_kind: String,
    pub updated: String,
    pub homepage_label: Option<String>,
    pub homepage_url: Option<String>,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ColumnDto {
    pub key: String,
    pub label: String,
    pub description: String,
    pub width: f64,
    pub hidden: bool,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LayoutDto {
    pub order: Vec<String>,
    pub hidden: Vec<String>,
    pub auto_width: bool,
    pub full_width: bool,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TokenDto {
    pub id: String,
    pub name: String,
    pub masked: String,
    pub active: bool,
    pub revealed: bool,
    /// 仅在 `revealed` 为真时给出明文，避免不必要的密钥扩散。
    pub value: Option<String>,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TokenEditDto {
    pub id: String,
    pub name: String,
    pub value: String,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DetailDto {
    pub id: i64,
    pub full_name: String,
    pub fork: bool,
    pub description: String,
    pub html_url: String,
    pub upstream_name: Option<String>,
    pub upstream_url: Option<String>,
    pub homepage: Option<String>,
    pub homepage_label: Option<String>,
    pub default_branch: String,
    pub private: bool,
    pub language: Option<String>,
    pub stars: u32,
    pub latest_commit: Option<String>,
    pub status_kind: String,
    pub status_text: String,
    pub status_detail: Option<String>,
    pub busy_check: bool,
    pub busy_sync: bool,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DialogDto {
    pub kind: String,
    pub count: u32,
    pub token_name: Option<String>,
    pub token_id: Option<String>,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ToastDto {
    pub id: i64,
    pub kind: String,
    pub text: String,
    pub remaining_ms: u32,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MenuDto {
    pub heading: String,
    pub items: Vec<MenuItemDto>,
    pub open_sub: Option<u32>,
    pub sub_items: Vec<MenuItemDto>,
    /// 菜单锚点（窗口逻辑坐标），桌面端按此定位；移动端忽略。
    pub x: f64,
    pub y: f64,
}

/// 上次窗口位置/尺寸；桌面端启动时用于恢复。
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WindowBoundsDto {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub maximized: bool,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MenuItemDto {
    pub label: String,
    pub icon: Option<String>,
    pub checked: bool,
    pub disabled: bool,
    pub separator: bool,
    pub hint: Option<String>,
    pub has_children: bool,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EffectDto {
    /// open_url | copy_text | focus_search | fit_column
    pub kind: String,
    pub text: String,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PageDto {
    pub key: String,
    pub label: String,
    pub icon: String,
}

pub fn app_version() -> String {
    env!("CARGO_PKG_VERSION").to_owned()
}

pub fn nav_pages() -> Vec<PageDto> {
    [Page::Repos, Page::Tokens, Page::Settings]
        .into_iter()
        .map(|page| PageDto {
            key: page_key(page).to_owned(),
            label: gfs_state::page_label(page).to_owned(),
            icon: gfs_state::page_icon(page).asset().to_owned(),
        })
        .collect()
}

pub fn page_key(page: Page) -> &'static str {
    match page {
        Page::Repos => "repos",
        Page::Tokens => "tokens",
        Page::Settings => "settings",
    }
}

pub fn parse_page(value: &str) -> Page {
    match value {
        "tokens" => Page::Tokens,
        "settings" => Page::Settings,
        _ => Page::Repos,
    }
}

pub fn theme_key(theme: ThemePref) -> &'static str {
    match theme {
        ThemePref::System => "system",
        ThemePref::Light => "light",
        ThemePref::Dark => "dark",
    }
}

pub fn parse_theme(value: &str) -> Option<ThemePref> {
    match value {
        "system" => Some(ThemePref::System),
        "light" => Some(ThemePref::Light),
        "dark" => Some(ThemePref::Dark),
        _ => None,
    }
}

pub fn filter_key(filter: gfs_model::StatusFilter) -> &'static str {
    use gfs_model::StatusFilter::*;
    match filter {
        All => "all",
        Behind => "behind",
        Ahead => "ahead",
        Latest => "latest",
        Problem => "problem",
    }
}

pub fn parse_filter(value: &str) -> gfs_model::StatusFilter {
    use gfs_model::StatusFilter::*;
    match value {
        "behind" => Behind,
        "ahead" => Ahead,
        "latest" => Latest,
        "problem" => Problem,
        _ => All,
    }
}

pub fn sort_key_key(key: gfs_model::SortKey) -> &'static str {
    use gfs_model::SortKey::*;
    match key {
        Name => "name",
        Status => "status",
        Updated => "updated",
        Description => "description",
        Homepage => "homepage",
    }
}

pub fn parse_sort_key(value: &str) -> Option<gfs_model::SortKey> {
    use gfs_model::SortKey::*;
    match value {
        "name" => Some(Name),
        "status" => Some(Status),
        "updated" => Some(Updated),
        "description" => Some(Description),
        "homepage" => Some(Homepage),
        _ => None,
    }
}

pub fn status_key(kind: StatusKind) -> &'static str {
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

pub fn counts_dto(counts: gfs_model::StatusCounts) -> CountsDto {
    CountsDto {
        all: counts.all as u32,
        behind: counts.behind as u32,
        ahead: counts.ahead as u32,
        latest: counts.latest as u32,
        problem: counts.problem as u32,
    }
}

pub fn columns_dto(columns: Vec<gfs_state::ColumnSpec>, settings: &Settings) -> Vec<ColumnDto> {
    columns
        .into_iter()
        .filter(|column| column.key != "select")
        .map(|column| ColumnDto {
            hidden: settings.repo_table.is_hidden(&column.key),
            description: gfs_state::state_table::column_description(&column.key).to_owned(),
            width: column.width as f64,
            key: column.key,
            label: column.label.to_owned(),
        })
        .collect()
}

pub fn layout_dto(settings: &Settings) -> LayoutDto {
    LayoutDto {
        order: settings.repo_table.order.clone(),
        hidden: settings.repo_table.hidden.clone(),
        auto_width: settings.repo_table.auto_width,
        full_width: settings.repo_table.full_width,
    }
}

pub fn tokens_dto(vault: &gfs_vault::Vault, revealed: Option<&str>) -> Vec<TokenDto> {
    vault
        .tokens
        .iter()
        .map(|token| {
            let is_revealed = revealed == Some(token.id.as_str());
            TokenDto {
                id: token.id.clone(),
                name: token.name.clone(),
                masked: format::mask_token(&token.value),
                active: vault.active_id.as_deref() == Some(token.id.as_str()),
                revealed: is_revealed,
                value: is_revealed.then(|| token.value.clone()),
            }
        })
        .collect()
}

pub fn dialog_dto(dialog: &StateDialog) -> DialogDto {
    match &dialog.kind {
        DialogKind::SyncConfirm => DialogDto {
            kind: "sync".to_owned(),
            count: dialog.count as u32,
            token_name: None,
            token_id: None,
        },
        DialogKind::DeleteToken { id, name } => DialogDto {
            kind: "delete_token".to_owned(),
            count: 0,
            token_name: Some(name.clone()),
            token_id: Some(id.clone()),
        },
    }
}

pub fn toast_key(kind: ToastKind) -> &'static str {
    match kind {
        ToastKind::Info => "info",
        ToastKind::Success => "success",
        ToastKind::Error => "error",
    }
}

pub fn toast_dto(toast: &Toast) -> ToastDto {
    let remaining = toast
        .deadline
        .saturating_duration_since(std::time::Instant::now());
    ToastDto {
        id: toast.id as i64,
        kind: toast_key(toast.kind).to_owned(),
        text: toast.text.clone(),
        remaining_ms: remaining.as_millis().min(u32::MAX as u128) as u32,
    }
}

pub fn menu_dto(menu: &TableMenuState) -> MenuDto {
    let sub_items = menu
        .open_sub
        .and_then(|index| menu.items.get(index))
        .map(|item| item.children.iter().map(menu_item_dto).collect())
        .unwrap_or_default();
    MenuDto {
        heading: menu.heading.clone(),
        items: menu.items.iter().map(menu_item_dto).collect(),
        open_sub: menu.open_sub.map(|index| index as u32),
        sub_items,
        x: menu.position.0 as f64,
        y: menu.position.1 as f64,
    }
}

fn menu_item_dto(item: &TableMenuItem) -> MenuItemDto {
    MenuItemDto {
        label: item.label.clone(),
        icon: item.icon.map(|icon| icon.asset().to_owned()),
        checked: item.checked,
        disabled: item.disabled,
        separator: item.separator,
        hint: item.hint.clone(),
        has_children: !item.children.is_empty(),
    }
}

pub fn effect_dto(effect: Effect) -> EffectDto {
    match effect {
        Effect::OpenUrl(url) => EffectDto {
            kind: "open_url".to_owned(),
            text: url,
        },
        Effect::CopyText(text) => EffectDto {
            kind: "copy_text".to_owned(),
            text,
        },
        Effect::FocusSearch => EffectDto {
            kind: "focus_search".to_owned(),
            text: String::new(),
        },
        Effect::FitColumn(key) => EffectDto {
            kind: "fit_column".to_owned(),
            text: key,
        },
    }
}

pub fn row_dto(cell: &gfs_state::state_table::RowCells) -> RowDto {
    RowDto {
        id: cell.id as i64,
        fork: cell.fork,
        name: cell.name.to_string(),
        owner: cell.owner.to_string(),
        description: cell.description.as_ref().map(|text| text.to_string()),
        status_text: cell.status_text.to_string(),
        status_kind: status_key(cell.status_kind).to_owned(),
        updated: cell.updated.to_string(),
        homepage_label: cell.homepage.as_ref().map(|(label, _)| label.to_string()),
        homepage_url: cell.homepage.as_ref().map(|(_, url)| url.to_string()),
    }
}

pub fn detail_dto(
    row: &RepoRow,
    status: Option<&RepoStatus>,
    checking: bool,
    syncing: bool,
    sync_selected: bool,
) -> DetailDto {
    let kind = status.map_or(StatusKind::Unknown, |status| status.kind);
    let upstream_url = row
        .parent_full_name
        .as_ref()
        .map(|name| format!("https://github.com/{name}"));
    DetailDto {
        id: row.id as i64,
        full_name: row.full_name.to_string(),
        fork: row.fork,
        description: row.description.to_string(),
        html_url: row.html_url.to_string(),
        upstream_name: row.parent_full_name.as_ref().map(|name| name.to_string()),
        upstream_url,
        homepage: row.homepage.as_ref().map(|url| url.to_string()),
        homepage_label: row
            .homepage
            .as_ref()
            .map(|url| format::homepage_label(url).unwrap_or_else(|| url.to_string())),
        default_branch: row.default_branch.to_string(),
        private: row.private,
        language: row.language.as_ref().map(|language| language.to_string()),
        stars: row.stars,
        latest_commit: row.latest_commit_at.map(format::absolute_time),
        status_kind: status_key(kind).to_owned(),
        status_text: status.map_or_else(|| "未检查".to_owned(), |status| status.text.to_string()),
        status_detail: status.and_then(|status| status.detail.as_ref().map(|d| d.to_string())),
        busy_check: checking && kind == StatusKind::Checking,
        busy_sync: syncing && sync_selected,
    }
}

/// 表格快照的稳定标识：任一内部 Arc 被替换或重建时间变化都会换一个新值。
pub fn table_revision(
    table: &gfs_state::TableData,
    view: &Arc<Vec<u32>>,
    statuses_len: usize,
) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    (Arc::as_ptr(&table.cells) as usize).hash(&mut hasher);
    table.now.unix_timestamp_nanos().hash(&mut hasher);
    (Arc::as_ptr(view) as usize).hash(&mut hasher);
    statuses_len.hash(&mut hasher);
    hasher.finish()
}
