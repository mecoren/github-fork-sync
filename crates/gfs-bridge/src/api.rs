//! 桥接 API：快照与命令。
//!
//! 这里不实现业务规则；每个命令都是 `AppState` 的直通调用。JNI 层只负责
//! 把 Java 字符串转成 Rust 字符串，再把结果转回 JSON。

use std::{
    path::PathBuf,
    sync::{
        Mutex, MutexGuard,
        atomic::{AtomicU64, Ordering},
    },
    time::Instant,
};

use gfs_settings::{SavedWindow, SettingsStore};
use gfs_state::{AppOptions, AppState, KeyMods};
use gfs_vault::VaultStore;
use serde::{Deserialize, Serialize};

use crate::dto::{
    self, DetailDto, EffectDto, MetaSnapshot, RowsSnapshot, TokenEditDto, WindowBoundsDto,
};

/// 启动配置。桌面端不传路径与密钥时使用平台默认目录/DPAPI；
/// Android 传入沙盒路径与 32 字节 AES 密钥。
#[derive(Debug, Clone, Deserialize)]
pub struct AppConfig {
    #[serde(default)]
    pub settings_path: Option<String>,
    #[serde(default)]
    pub vault_path: Option<String>,
    #[serde(default)]
    pub log_dir: Option<String>,
    #[serde(default)]
    pub vault_key: Vec<u8>,
    #[serde(default)]
    pub page: String,
    #[serde(default)]
    pub theme: Option<String>,
    #[serde(default)]
    pub fixture: bool,
    #[serde(default = "default_viewport")]
    pub viewport_width: f64,
}

fn default_viewport() -> f64 {
    1180.
}

/// 一个应用实例。Kotlin 侧只在启动时创建一次。
pub struct AppHandle {
    state: Mutex<AppState>,
    generation: AtomicU64,
}

/// 所有 UI → 状态机的命令。
#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Command {
    SetPage {
        page: String,
    },
    ToggleNav,
    SetTheme {
        theme: String,
    },
    SetFontScale {
        scale: f64,
    },
    SetConcurrency {
        amount: u32,
    },
    SetViewportWidth {
        width: f64,
    },
    QueryChanged {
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
    LoadRepos,
    CheckStatus,
    CheckSingle {
        id: i64,
    },
    RequestSync,
    SyncSingle {
        id: i64,
    },
    SetSyncSelected {
        id: i64,
        checked: bool,
    },
    SelectAllVisible {
        checked: bool,
    },
    ToggleDetails,
    BeginDetailsDrag {
        x: f64,
    },
    DragDetails {
        x: f64,
    },
    EndDetailsDrag,
    ResetDetailsWidth,
    SelectDetail {
        id: i64,
    },
    ShowDetail {
        id: i64,
    },
    MoveDetail {
        delta: i32,
    },
    SelectDetailEdge {
        last: bool,
    },
    CopyDetail {
        details: bool,
    },
    ToggleRepoColumn {
        key: String,
    },
    SetRepoAutoWidth {
        value: bool,
    },
    ToggleRepoFullWidth,
    ResetRepoColumns,
    MoveColumn {
        from: u32,
        to: u32,
    },
    SetColumnWidth {
        key: String,
        width: f64,
    },
    ApplyColumnWidths {
        widths: Vec<f64>,
    },
    OpenRepoHeaderMenu {
        key: String,
        x: f64,
        y: f64,
    },
    OpenRepoRowMenu {
        row_index: u32,
        column: Option<String>,
        x: f64,
        y: f64,
    },
    TableMenuHover {
        index: u32,
        sub: bool,
    },
    MenuClick {
        index: u32,
        sub: bool,
    },
    CloseTableMenu,
    MenuBack,
    SaveToken {
        name: String,
        value: String,
    },
    EditToken {
        id: String,
    },
    CancelEditToken,
    ToggleRevealToken {
        id: String,
    },
    ActivateToken {
        id: String,
    },
    ToggleTokenMenu,
    CloseTokenMenu,
    OpenDeleteToken {
        id: String,
    },
    DeleteToken {
        id: String,
    },
    ConfirmDialog,
    CloseDialog,
    HandleKey {
        key: String,
        control: bool,
        shift: bool,
        alt: bool,
        typing: bool,
    },
    SaveWindowBounds {
        x: f64,
        y: f64,
        width: f64,
        height: f64,
        maximized: bool,
    },
}

/// 初始化日志、设置、Token 保险库与运行时，并完成首次数据加载。
pub fn create_app(config: AppConfig) -> anyhow::Result<AppHandle> {
    init_logger(config.log_dir.as_deref());

    let (settings_store, settings_warning) = match config.settings_path.as_deref() {
        Some(path) => SettingsStore::load_from(PathBuf::from(path)),
        None => SettingsStore::load(),
    };
    // `--theme` 等价物：只在本次运行生效，不覆盖用户保存的偏好。
    let theme_override = config.theme.as_deref().and_then(dto::parse_theme);

    let vault_store = build_vault_store(&config)?;
    let (vault, vault_warning) = vault_store.load();
    let (runtime, rx) = gfs_runtime::AppRuntime::new()?;
    // 空字符串表示沿用设置里的 start_page，与 GPUI / Flutter 端一致。
    let page = if config.page.trim().is_empty() {
        settings_store.value.start_page
    } else {
        dto::parse_page(&config.page)
    };
    let options = AppOptions {
        page,
        fixture: config.fixture,
    };
    let mut state =
        AppState::with_options(settings_store, vault, vault_store, runtime, rx, options);
    state.set_theme_override(theme_override);
    let viewport = config.viewport_width.max(320.) as f32;
    state.set_viewport_width(viewport);

    if config.fixture {
        state.install_fixture();
    } else if state.active_token().is_some() {
        state.load_repos();
    }
    if let Some(warning) = settings_warning {
        state.push_toast(gfs_state::ToastKind::Error, warning);
    }
    if let Some(warning) = vault_warning {
        state.push_toast(gfs_state::ToastKind::Error, warning);
    }

    Ok(AppHandle {
        state: Mutex::new(state),
        generation: AtomicU64::new(1),
    })
}

pub fn create_app_from_json(json: &str) -> anyhow::Result<AppHandle> {
    let config: AppConfig = serde_json::from_str(json)?;
    create_app(config)
}

fn init_logger(dir: Option<&str>) {
    let _ = match dir {
        Some(dir) => gfs_settings::logger::init_at(dir),
        None => gfs_settings::logger::init(),
    };
}

fn build_vault_store(config: &AppConfig) -> anyhow::Result<VaultStore> {
    match config.vault_path.as_deref() {
        Some(path) => {
            let path = PathBuf::from(path);
            if config.vault_key.is_empty() {
                Ok(VaultStore::at(path))
            } else {
                VaultStore::at_with_key_bytes(path, &config.vault_key)
            }
        }
        None if config.vault_key.is_empty() => Ok(VaultStore::new()),
        None => anyhow::bail!("使用注入密钥时必须同时提供 Token 文件路径"),
    }
}

impl AppHandle {
    fn lock(&self) -> MutexGuard<'_, AppState> {
        self.state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn mutate<T>(&self, update: impl FnOnce(&mut AppState) -> T) -> T {
        let mut state = self.lock();
        let value = update(&mut state);
        self.generation.fetch_add(1, Ordering::Relaxed);
        value
    }

    fn revision(&self, state: &AppState) -> u64 {
        dto::table_revision(&state.table, &state.view, state.statuses.len())
    }

    // ---- 快照 ----

    pub fn meta(&self) -> MetaSnapshot {
        let state = self.lock();
        let table_revision = self.revision(&state);
        let columns = state.columns();
        let selected_count = state
            .repos
            .iter()
            .filter(|row| row.fork && state.sync_selected.contains(&row.id))
            .count();
        MetaSnapshot {
            generation: self.generation.load(Ordering::Relaxed) as i64,
            table_revision: table_revision as i64,
            page: dto::page_key(state.page).to_owned(),
            nav_expanded: state.nav_expanded,
            fixture: state.fixture,
            theme: dto::theme_key(state.theme()).to_owned(),
            font_scale: state.settings.value.font_scale as f64,
            concurrency: state.settings.value.concurrency as u32,
            query: state.query.clone(),
            only_forks: state.only_forks,
            filter: dto::filter_key(state.filter).to_owned(),
            sort_key: dto::sort_key_key(state.sort.key).to_owned(),
            sort_descending: state.sort.descending,
            loading: state.loading,
            checking: state.checking,
            syncing: state.syncing,
            progress: state.progress.map(progress_dto),
            counts: dto::counts_dto(state.counts),
            repo_count: state.repos.len() as u32,
            fork_count: state.repos.iter().filter(|row| row.fork).count() as u32,
            selected_count: selected_count as u32,
            visible_selected: state.selected_visible_count() as u32,
            all_visible_selected: state.all_visible_selected(),
            selected_ids: state.sync_selected.iter().map(|id| *id as i64).collect(),
            detail_id: state.detail_id.map(|id| id as i64),
            details_shown: state.settings.value.details_shown,
            details_width: state.settings.value.details_width as f64,
            tokens: dto::tokens_dto(&state.vault, state.revealed_token.as_deref()),
            active_token_name: state.active_token_name().map(str::to_owned),
            editing_token: state.editing_token.clone(),
            revealed_token: state.revealed_token.clone(),
            token_menu_open: state.token_menu_open,
            dialog: state.dialog.as_ref().map(dto::dialog_dto),
            toast: state.toast.as_ref().map(dto::toast_dto),
            menu: state.table_menu.as_ref().map(dto::menu_dto),
            columns: dto::columns_dto(columns, &state.settings.value),
            layout: dto::layout_dto(&state.settings.value),
            detail: detail_dto(&state),
            name_summary: state.table.name_summary.to_string(),
            behind_summary: state.table.behind_summary.to_string(),
            updated_summary: state.table.updated_summary.to_string(),
            sync_summary: dto::SyncSummaryDto {
                updated: state.last_sync.0 as u32,
                latest: state.last_sync.1 as u32,
                conflict: state.last_sync.2 as u32,
                failed: state.last_sync.3 as u32,
            },
            view_len: state.view.len() as u32,
            viewport_width: state.viewport_width as f64,
            table_width: state.table_width as f64,
        }
    }

    pub fn rows(&self) -> RowsSnapshot {
        let state = self.lock();
        let revision = self.revision(&state);
        RowsSnapshot {
            table_revision: revision as i64,
            rows: state.table.cells.iter().map(dto::row_dto).collect(),
        }
    }

    pub fn table_revision(&self) -> i64 {
        let state = self.lock();
        self.revision(&state) as i64
    }

    /// 驱动事件泵：批量 drain 运行时事件并清理过期 Toast。返回是否有变化。
    pub fn pump(&self) -> bool {
        let mut state = self.lock();
        let mut changed = state.pump_events();
        changed |= state.expire_toast(Instant::now());
        drop(state);
        if changed {
            self.generation.fetch_add(1, Ordering::Relaxed);
        }
        changed
    }

    pub fn take_effects(&self) -> Vec<EffectDto> {
        let mut state = self.lock();
        state
            .take_effects()
            .into_iter()
            .map(dto::effect_dto)
            .collect()
    }

    pub fn take_scroll_target(&self) -> Option<i64> {
        self.lock().take_scroll_target().map(|index| index as i64)
    }

    pub fn window_bounds(&self) -> Option<WindowBoundsDto> {
        let state = self.lock();
        state
            .settings
            .value
            .window
            .as_ref()
            .map(|window| WindowBoundsDto {
                x: window.x as f64,
                y: window.y as f64,
                width: window.width as f64,
                height: window.height as f64,
                maximized: window.maximized,
            })
    }

    // ---- JSON 包装（JNI 使用） ----

    pub fn meta_json(&self) -> String {
        serde_json::to_string(&self.meta()).expect("meta snapshot serializes")
    }

    pub fn rows_json(&self) -> String {
        serde_json::to_string(&self.rows()).expect("rows snapshot serializes")
    }

    pub fn effects_json(&self) -> String {
        serde_json::to_string(&self.take_effects()).expect("effects serialize")
    }

    pub fn window_bounds_json(&self) -> Option<String> {
        self.window_bounds()
            .map(|bounds| serde_json::to_string(&bounds).expect("window bounds serialize"))
    }

    /// 返回命令结果；无返回值的命令返回 `None`。
    pub fn command_json(&self, json: &str) -> anyhow::Result<Option<String>> {
        let command: Command = serde_json::from_str(json)?;
        let value = self.command(command);
        if value.is_null() {
            Ok(None)
        } else {
            Ok(Some(serde_json::to_string(&value)?))
        }
    }

    // ---- 命令 ----

    pub fn command(&self, command: Command) -> serde_json::Value {
        use serde_json::json;

        match command {
            Command::SetPage { page } => {
                self.mutate(|state| state.set_page(dto::parse_page(&page)))
            }
            Command::ToggleNav => self.mutate(AppState::toggle_nav),
            Command::SetTheme { theme } => {
                if let Some(theme) = dto::parse_theme(&theme) {
                    self.mutate(|state| state.set_theme(theme));
                }
            }
            Command::SetFontScale { scale } => {
                self.mutate(|state| state.set_font_scale(scale as f32))
            }
            Command::SetConcurrency { amount } => {
                self.mutate(|state| state.set_concurrency(amount as usize))
            }
            Command::SetViewportWidth { width } => {
                self.mutate(|state| state.set_viewport_width(width.max(320.) as f32))
            }
            Command::QueryChanged { query } => self.mutate(|state| {
                state.query = query;
                state.query_changed();
            }),
            Command::ClearSearch => self.mutate(AppState::clear_search),
            Command::SetOnlyForks { only_forks } => {
                self.mutate(|state| state.set_only_forks(only_forks))
            }
            Command::SetFilter { filter } => {
                self.mutate(|state| state.set_filter(dto::parse_filter(&filter)))
            }
            Command::SetSort { key, descending } => {
                if let Some(key) = dto::parse_sort_key(&key) {
                    self.mutate(|state| state.set_sort(key, descending));
                }
            }
            Command::LoadRepos => self.mutate(AppState::load_repos),
            Command::CheckStatus => self.mutate(AppState::check_status),
            Command::CheckSingle { id } => self.mutate(|state| state.check_single(id as u64)),
            Command::RequestSync => self.mutate(AppState::request_sync),
            Command::SyncSingle { id } => self.mutate(|state| state.sync_single(id as u64)),
            Command::SetSyncSelected { id, checked } => {
                self.mutate(|state| state.set_sync_selected(id as u64, checked))
            }
            Command::SelectAllVisible { checked } => {
                self.mutate(|state| state.select_all_visible(checked))
            }
            Command::ToggleDetails => self.mutate(AppState::toggle_details),
            Command::BeginDetailsDrag { x } => {
                self.mutate(|state| state.begin_details_drag(x as f32))
            }
            Command::DragDetails { x } => self.mutate(|state| state.drag_details(x as f32)),
            Command::EndDetailsDrag => self.mutate(AppState::end_details_drag),
            Command::ResetDetailsWidth => self.mutate(AppState::reset_details_width),
            Command::SelectDetail { id } => self.mutate(|state| state.select_detail(id as u64)),
            Command::ShowDetail { id } => self.mutate(|state| state.show_detail(id as u64)),
            Command::MoveDetail { delta } => self.mutate(|state| state.move_detail(delta as isize)),
            Command::SelectDetailEdge { last } => {
                self.mutate(|state| state.select_detail_edge(last))
            }
            Command::CopyDetail { details } => self.mutate(|state| state.copy_detail(details)),
            Command::ToggleRepoColumn { key } => {
                self.mutate(|state| state.toggle_repo_column(&key))
            }
            Command::SetRepoAutoWidth { value } => {
                self.mutate(|state| state.set_repo_auto_width(value))
            }
            Command::ToggleRepoFullWidth => self.mutate(AppState::toggle_repo_full_width),
            Command::ResetRepoColumns => self.mutate(AppState::reset_repo_columns),
            Command::MoveColumn { from, to } => {
                self.mutate(|state| state.move_column(from as usize, to as usize))
            }
            Command::SetColumnWidth { key, width } => {
                self.mutate(|state| state.set_column_width(&key, width as f32))
            }
            Command::ApplyColumnWidths { widths } => {
                let widths: Vec<f32> = widths.into_iter().map(|width| width as f32).collect();
                self.mutate(|state| state.apply_widths(&widths))
            }
            Command::OpenRepoHeaderMenu { key, x, y } => {
                self.mutate(|state| state.open_repo_header_menu(&key, x as f32, y as f32))
            }
            Command::OpenRepoRowMenu {
                row_index,
                column,
                x,
                y,
            } => self.mutate(|state| {
                state.open_repo_row_menu(row_index as usize, column, x as f32, y as f32)
            }),
            Command::TableMenuHover { index, sub } => {
                self.mutate(|state| state.table_menu_hover(index as usize, sub))
            }
            Command::MenuClick { index, sub } => {
                self.mutate(|state| state.table_menu_click(index as usize, sub))
            }
            Command::CloseTableMenu => self.mutate(AppState::close_table_menu),
            Command::MenuBack => self.mutate(AppState::close_table_submenu),
            Command::SaveToken { name, value } => {
                let saved = self.mutate(|state| state.save_token(name, value));
                return json!(saved);
            }
            Command::EditToken { id } => {
                let edit = self.mutate(|state| {
                    state.edit_token(&id).map(|(name, value)| TokenEditDto {
                        id: id.clone(),
                        name,
                        value,
                    })
                });
                return json!(edit);
            }
            Command::CancelEditToken => self.mutate(AppState::cancel_edit_token),
            Command::ToggleRevealToken { id } => {
                self.mutate(|state| state.toggle_reveal_token(&id))
            }
            Command::ActivateToken { id } => self.mutate(|state| state.activate_token(&id)),
            Command::ToggleTokenMenu => self.mutate(AppState::toggle_token_menu),
            Command::CloseTokenMenu => self.mutate(AppState::close_token_menu),
            Command::OpenDeleteToken { id } => self.mutate(|state| state.open_delete_token(&id)),
            Command::DeleteToken { id } => self.mutate(|state| state.delete_token(&id)),
            Command::ConfirmDialog => self.mutate(AppState::confirm_dialog),
            Command::CloseDialog => self.mutate(AppState::close_dialog),
            Command::HandleKey {
                key,
                control,
                shift,
                alt,
                typing,
            } => {
                let handled = self.mutate(|state| {
                    state.handle_key(
                        &key,
                        KeyMods {
                            control,
                            shift,
                            alt,
                        },
                        typing,
                    )
                });
                return json!(handled);
            }
            Command::SaveWindowBounds {
                x,
                y,
                width,
                height,
                maximized,
            } => self.mutate(|state| {
                state.set_window_bounds(SavedWindow {
                    x: x as f32,
                    y: y as f32,
                    width: width as f32,
                    height: height as f32,
                    maximized,
                });
                state.save_settings();
            }),
        }
        serde_json::Value::Null
    }
}

fn progress_dto(progress: (gfs_runtime::Phase, usize, usize)) -> dto::ProgressDto {
    let (phase, done, total) = progress;
    dto::ProgressDto {
        phase: match phase {
            gfs_runtime::Phase::Check => "check".to_owned(),
            gfs_runtime::Phase::Sync => "sync".to_owned(),
        },
        done: done as u32,
        total: total as u32,
    }
}

fn detail_dto(state: &AppState) -> Option<DetailDto> {
    let row = state.detail_repo()?;
    let status = state.status_of(row.id);
    Some(dto::detail_dto(
        row,
        status,
        state.checking,
        state.syncing,
        state.sync_selected.contains(&row.id),
    ))
}

/// 供 JNI/测试使用：页面、版本等静态信息。
pub fn app_config_json() -> String {
    serde_json::to_string(&dto::app_config_view()).expect("app config serializes")
}

/// 供 JNI 使用：版本号。
pub fn app_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

/// 供测试使用：序列化任意可序列化值。
pub fn to_json<T: Serialize>(value: &T) -> String {
    serde_json::to_string(value).expect("value serializes")
}
