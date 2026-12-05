//! 前端命令：把用户操作映射到 `gfs_session::Session` 的同名方法。
//!
//! 命令参数用字符串表达枚举值（页面/筛选/排序/主题），避免给后端模型强加
//! serde 依赖；未知值返回错误，前端不会静默改变行为。

use gfs_model::{SortKey, StatusFilter};
use gfs_session::{Effect, Session};
use gfs_settings::{Page, ThemePref};
use serde::Deserialize;

#[derive(Deserialize, Debug)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum Command {
    SetPage {
        page: String,
    },
    ToggleNav,
    SetQuery {
        query: String,
    },
    ClearSearch,
    SetOnlyForks {
        only_forks: bool,
    },
    SetFilter {
        filter: String,
    },
    SetSort {
        key: String,
        descending: bool,
    },
    SelectDetail {
        id: u64,
    },
    ShowDetail {
        id: u64,
    },
    MoveDetail {
        delta: i32,
    },
    SelectDetailEdge {
        last: bool,
    },
    ToggleDetailSync,
    SetSyncSelected {
        id: u64,
        checked: bool,
    },
    SelectAllVisible {
        checked: bool,
    },
    CheckAll,
    CheckOne {
        id: u64,
    },
    SyncOne {
        id: u64,
    },
    RequestSync,
    ConfirmSync,
    LoadRepos,
    ConfirmDialog,
    CloseDialog,
    SaveToken {
        name: String,
        value: String,
    },
    EditToken {
        id: String,
    },
    CancelEditToken,
    ActivateToken {
        id: String,
    },
    DeleteToken {
        id: String,
    },
    OpenDeleteToken {
        id: String,
    },
    ToggleTokenMenu,
    CloseTokenMenu,
    ToggleRevealedToken {
        id: String,
    },
    SetTheme {
        theme: String,
    },
    SetFontScale {
        scale: f32,
    },
    SetConcurrency {
        amount: usize,
    },
    ToggleDetails,
    BeginDetailsDrag {
        x: f32,
    },
    DragDetails {
        x: f32,
    },
    EndDetailsDrag,
    ResetDetailsWidth,
    ToggleRepoColumn {
        key: String,
    },
    SetRepoAutoWidth {
        value: bool,
    },
    ToggleRepoFullWidth,
    ResetRepoColumns,
    SetColumnWidths {
        widths: Vec<WidthEntry>,
    },
    SetColumnOrder {
        visible: Vec<String>,
    },
    OpenHeaderMenu {
        key: String,
        x: f32,
        y: f32,
    },
    OpenRowMenu {
        row_ix: usize,
        column: Option<String>,
        x: f32,
        y: f32,
    },
    CloseTableMenu,
    MenuHover {
        index: usize,
        sub: bool,
    },
    MenuClick {
        index: usize,
        sub: bool,
    },
    CopyDetail {
        details: bool,
    },
    OpenUrl {
        url: String,
    },
    ClearToast {
        id: u64,
    },
    ViewportChanged {
        width: f32,
    },
}

#[derive(Deserialize, Debug)]
pub struct WidthEntry {
    pub key: String,
    pub width: f32,
}

impl Command {
    pub fn apply(self, session: &mut Session) -> Result<Vec<Effect>, String> {
        Ok(match self {
            Command::SetPage { page } => session.set_page(parse_page(&page)?),
            Command::ToggleNav => session.toggle_nav(),
            Command::SetQuery { query } => session.set_query(query),
            Command::ClearSearch => session.clear_search(),
            Command::SetOnlyForks { only_forks } => session.set_only_forks(only_forks),
            Command::SetFilter { filter } => session.set_filter(parse_filter(&filter)?),
            Command::SetSort { key, descending } => {
                session.set_sort(parse_sort_key(&key)?, descending)
            }
            Command::SelectDetail { id } => session.select_detail(id),
            Command::ShowDetail { id } => session.show_detail(id),
            Command::MoveDetail { delta } => session.move_detail(delta as isize),
            Command::SelectDetailEdge { last } => session.select_detail_edge(last),
            Command::ToggleDetailSync => session.toggle_detail_sync(),
            Command::SetSyncSelected { id, checked } => session.set_sync_selected(id, checked),
            Command::SelectAllVisible { checked } => session.select_all_visible(checked),
            Command::CheckAll => session.check_status(),
            Command::CheckOne { id } => session.check_single(id),
            Command::SyncOne { id } => session.sync_single(id),
            Command::RequestSync => session.request_sync(),
            Command::ConfirmSync => session.confirm_sync(),
            Command::LoadRepos => session.load_repos(),
            Command::ConfirmDialog => session.confirm_dialog(),
            Command::CloseDialog => session.close_dialog(),
            Command::SaveToken { name, value } => session.save_token(&name, &value),
            Command::EditToken { id } => session.begin_edit_token(&id),
            Command::CancelEditToken => session.cancel_edit_token(),
            Command::ActivateToken { id } => session.activate_token(&id),
            Command::DeleteToken { id } => session.delete_token(&id),
            Command::OpenDeleteToken { id } => session.open_delete_token(&id),
            Command::ToggleTokenMenu => session.toggle_token_menu(),
            Command::CloseTokenMenu => session.close_token_menu(),
            Command::ToggleRevealedToken { id } => session.toggle_revealed_token(&id),
            Command::SetTheme { theme } => session.set_theme(parse_theme(&theme)?),
            Command::SetFontScale { scale } => session.set_font_scale(scale),
            Command::SetConcurrency { amount } => session.set_concurrency(amount),
            Command::ToggleDetails => session.toggle_details(),
            Command::BeginDetailsDrag { x } => session.begin_details_drag(x),
            Command::DragDetails { x } => session.drag_details(x),
            Command::EndDetailsDrag => session.end_details_drag(),
            Command::ResetDetailsWidth => session.reset_details_width(),
            Command::ToggleRepoColumn { key } => session.toggle_repo_column(&key),
            Command::SetRepoAutoWidth { value } => session.set_repo_auto_width(value),
            Command::ToggleRepoFullWidth => session.toggle_repo_full_width(),
            Command::ResetRepoColumns => session.reset_repo_columns(),
            Command::SetColumnWidths { widths } => session.apply_column_widths(
                &widths
                    .into_iter()
                    .map(|entry| (entry.key, entry.width))
                    .collect::<Vec<_>>(),
            ),
            Command::SetColumnOrder { visible } => session.set_column_order(&visible),
            Command::OpenHeaderMenu { key, x, y } => session.open_repo_header_menu(&key, x, y),
            Command::OpenRowMenu {
                row_ix,
                column,
                x,
                y,
            } => session.open_repo_row_menu(row_ix, column, x, y),
            Command::CloseTableMenu => session.close_table_menu(),
            Command::MenuHover { index, sub } => session.table_menu_hover(index, sub),
            Command::MenuClick { index, sub } => session.table_menu_click(index, sub),
            Command::CopyDetail { details } => session.copy_detail(details),
            Command::OpenUrl { url } => vec![Effect::OpenUrl(url)],
            Command::ClearToast { id } => session.clear_toast(id),
            Command::ViewportChanged { width } => {
                session.set_viewport_width(width);
                Vec::new()
            }
        })
    }
}

fn parse_page(value: &str) -> Result<Page, String> {
    match value {
        "repos" => Ok(Page::Repos),
        "tokens" => Ok(Page::Tokens),
        "settings" => Ok(Page::Settings),
        other => Err(format!("unknown page: {other}")),
    }
}

fn parse_theme(value: &str) -> Result<ThemePref, String> {
    match value {
        "system" => Ok(ThemePref::System),
        "light" => Ok(ThemePref::Light),
        "dark" => Ok(ThemePref::Dark),
        other => Err(format!("unknown theme: {other}")),
    }
}

fn parse_filter(value: &str) -> Result<StatusFilter, String> {
    match value {
        "all" => Ok(StatusFilter::All),
        "behind" => Ok(StatusFilter::Behind),
        "ahead" => Ok(StatusFilter::Ahead),
        "latest" => Ok(StatusFilter::Latest),
        "problem" => Ok(StatusFilter::Problem),
        other => Err(format!("unknown filter: {other}")),
    }
}

fn parse_sort_key(value: &str) -> Result<SortKey, String> {
    match value {
        "name" => Ok(SortKey::Name),
        "status" => Ok(SortKey::Status),
        "updated" => Ok(SortKey::Updated),
        "description" => Ok(SortKey::Description),
        "homepage" => Ok(SortKey::Homepage),
        other => Err(format!("unknown sort key: {other}")),
    }
}
