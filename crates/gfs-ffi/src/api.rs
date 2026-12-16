//! Flutter 桥接 API。
//!
//! 所有命令都是 [`gfs_state::AppState`] 的直通调用，桥接层不实现业务规则；
//! Dart 通过 `meta` / `rows` 拉取快照，通过 `pump` 驱动 16ms 事件批处理。

use std::{
    path::PathBuf,
    sync::{
        Mutex, MutexGuard,
        atomic::{AtomicU64, Ordering},
    },
    time::Instant,
};

use flutter_rust_bridge::frb;
use gfs_settings::SettingsStore;
use gfs_state::{AppOptions, AppState, KeyMods};
use gfs_vault::VaultStore;

use crate::dto::{
    self, AppConfig, DetailDto, EffectDto, MetaSnapshot, PageDto, ProgressDto, RowsSnapshot,
    SyncSummaryDto, TokenEditDto,
};

/// 一个应用实例。Dart 侧只在启动时创建一次。
#[frb(opaque)]
pub struct AppHandle {
    state: Mutex<AppState>,
    generation: AtomicU64,
}

#[frb(sync)]
pub fn app_version() -> String {
    dto::app_version()
}

#[frb(sync)]
pub fn nav_pages() -> Vec<PageDto> {
    dto::nav_pages()
}

/// 初始化日志、设置、Token 保险库与运行时，并完成首次数据加载。
#[frb(sync)]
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
    // 空字符串表示“沿用设置里的 start_page”，与 GPUI 端一致；
    // 显式 --page 仍优先，供截图/测试固定起始页。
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

    #[frb(sync)]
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
            sync_summary: SyncSummaryDto {
                updated: state.last_sync.0 as u32,
                latest: state.last_sync.1 as u32,
                conflict: state.last_sync.2 as u32,
                failed: state.last_sync.3 as u32,
            },
            view_len: state.view.len() as u32,
            viewport_width: state.viewport_width as f64,
            table_width: state.table_width as f64,
            name_summary: state.table.name_summary.to_string(),
            behind_summary: state.table.behind_summary.to_string(),
            updated_summary: state.table.updated_summary.to_string(),
        }
    }

    #[frb(sync)]
    pub fn rows(&self) -> RowsSnapshot {
        let state = self.lock();
        let revision = self.revision(&state);
        RowsSnapshot {
            table_revision: revision as i64,
            rows: state.table.cells.iter().map(dto::row_dto).collect(),
        }
    }

    #[frb(sync)]
    pub fn table_revision(&self) -> i64 {
        let state = self.lock();
        self.revision(&state) as i64
    }

    /// 驱动事件泵：批量 drain 运行时事件并清理过期 Toast。返回是否有变化。
    #[frb(sync)]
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

    #[frb(sync)]
    pub fn take_effects(&self) -> Vec<EffectDto> {
        let mut state = self.lock();
        state
            .take_effects()
            .into_iter()
            .map(dto::effect_dto)
            .collect()
    }

    #[frb(sync)]
    pub fn take_scroll_target(&self) -> Option<i64> {
        self.lock().take_scroll_target().map(|index| index as i64)
    }

    // ---- 页面 / 外观 ----

    #[frb(sync)]
    pub fn set_page(&self, page: String) {
        self.mutate(|state| state.set_page(dto::parse_page(&page)));
    }

    #[frb(sync)]
    pub fn toggle_nav(&self) {
        self.mutate(AppState::toggle_nav);
    }

    #[frb(sync)]
    pub fn set_theme(&self, theme: String) {
        if let Some(theme) = dto::parse_theme(&theme) {
            self.mutate(|state| state.set_theme(theme));
        }
    }

    #[frb(sync)]
    pub fn set_font_scale(&self, scale: f64) {
        self.mutate(|state| state.set_font_scale(scale as f32));
    }

    #[frb(sync)]
    pub fn set_concurrency(&self, amount: u32) {
        self.mutate(|state| state.set_concurrency(amount as usize));
    }

    #[frb(sync)]
    pub fn set_viewport_width(&self, width: f64) {
        let width = width.max(320.) as f32;
        self.mutate(|state| state.set_viewport_width(width));
    }

    /// 上次保存的窗口 bounds；桌面端启动时恢复，移动端忽略。
    #[frb(sync)]
    pub fn window_bounds(&self) -> Option<dto::WindowBoundsDto> {
        let state = self.lock();
        state
            .settings
            .value
            .window
            .as_ref()
            .map(|window| dto::WindowBoundsDto {
                x: window.x as f64,
                y: window.y as f64,
                width: window.width as f64,
                height: window.height as f64,
                maximized: window.maximized,
            })
    }

    /// 写入内存并立即落盘；桌面端在 bounds 变化 400ms 防抖与退出时调用。
    #[frb(sync)]
    pub fn save_window_bounds(&self, x: f64, y: f64, width: f64, height: f64, maximized: bool) {
        self.mutate(|state| {
            state.set_window_bounds(gfs_settings::SavedWindow {
                x: x as f32,
                y: y as f32,
                width: width as f32,
                height: height as f32,
                maximized,
            });
            state.save_settings();
        });
    }

    // ---- 仓库列表 ----

    #[frb(sync)]
    pub fn query_changed(&self, query: String) {
        self.mutate(|state| {
            state.query = query;
            state.query_changed();
        });
    }

    #[frb(sync)]
    pub fn clear_search(&self) {
        self.mutate(AppState::clear_search);
    }

    #[frb(sync)]
    pub fn set_only_forks(&self, only_forks: bool) {
        self.mutate(|state| state.set_only_forks(only_forks));
    }

    #[frb(sync)]
    pub fn set_filter(&self, filter: String) {
        let filter = dto::parse_filter(&filter);
        self.mutate(|state| state.set_filter(filter));
    }

    #[frb(sync)]
    pub fn set_sort(&self, key: String, descending: bool) {
        if let Some(key) = dto::parse_sort_key(&key) {
            self.mutate(|state| state.set_sort(key, descending));
        }
    }

    #[frb(sync)]
    pub fn load_repos(&self) {
        self.mutate(AppState::load_repos);
    }

    #[frb(sync)]
    pub fn check_status(&self) {
        self.mutate(AppState::check_status);
    }

    #[frb(sync)]
    pub fn check_single(&self, id: i64) {
        self.mutate(|state| state.check_single(id as u64));
    }

    #[frb(sync)]
    pub fn request_sync(&self) {
        self.mutate(AppState::request_sync);
    }

    #[frb(sync)]
    pub fn sync_single(&self, id: i64) {
        self.mutate(|state| state.sync_single(id as u64));
    }

    #[frb(sync)]
    pub fn set_sync_selected(&self, id: i64, checked: bool) {
        self.mutate(|state| state.set_sync_selected(id as u64, checked));
    }

    #[frb(sync)]
    pub fn select_all_visible(&self, checked: bool) {
        self.mutate(|state| state.select_all_visible(checked));
    }

    #[frb(sync)]
    pub fn toggle_details(&self) {
        self.mutate(AppState::toggle_details);
    }

    /// 详情栏宽度拖动：桌面端传窗口逻辑坐标；移动端不使用。
    #[frb(sync)]
    pub fn begin_details_drag(&self, x: f64) {
        self.mutate(|state| state.begin_details_drag(x as f32));
    }

    #[frb(sync)]
    pub fn drag_details(&self, x: f64) {
        self.mutate(|state| state.drag_details(x as f32));
    }

    #[frb(sync)]
    pub fn end_details_drag(&self) {
        self.mutate(AppState::end_details_drag);
    }

    #[frb(sync)]
    pub fn reset_details_width(&self) {
        self.mutate(AppState::reset_details_width);
    }

    #[frb(sync)]
    pub fn select_detail(&self, id: i64) {
        self.mutate(|state| state.select_detail(id as u64));
    }

    #[frb(sync)]
    pub fn show_detail(&self, id: i64) {
        self.mutate(|state| state.show_detail(id as u64));
    }

    #[frb(sync)]
    pub fn move_detail(&self, delta: i32) {
        self.mutate(|state| state.move_detail(delta as isize));
    }

    #[frb(sync)]
    pub fn select_detail_edge(&self, last: bool) {
        self.mutate(|state| state.select_detail_edge(last));
    }

    #[frb(sync)]
    pub fn copy_detail(&self, details: bool) {
        self.mutate(|state| state.copy_detail(details));
    }

    // ---- 列与排序 ----

    #[frb(sync)]
    pub fn toggle_repo_column(&self, key: String) {
        self.mutate(|state| state.toggle_repo_column(&key));
    }

    #[frb(sync)]
    pub fn set_repo_auto_width(&self, value: bool) {
        self.mutate(|state| state.set_repo_auto_width(value));
    }

    #[frb(sync)]
    pub fn toggle_repo_full_width(&self) {
        self.mutate(AppState::toggle_repo_full_width);
    }

    #[frb(sync)]
    pub fn reset_repo_columns(&self) {
        self.mutate(AppState::reset_repo_columns);
    }

    #[frb(sync)]
    pub fn move_column(&self, from: u32, to: u32) {
        self.mutate(|state| state.move_column(from as usize, to as usize));
    }

    #[frb(sync)]
    pub fn set_column_width(&self, key: String, width: f64) {
        self.mutate(|state| state.set_column_width(&key, width as f32));
    }

    // ---- 表格菜单（移动端以底部操作面板呈现） ----

    #[frb(sync)]
    pub fn open_repo_header_menu(&self, key: String, x: f64, y: f64) {
        self.mutate(|state| state.open_repo_header_menu(&key, x as f32, y as f32));
    }

    #[frb(sync)]
    pub fn open_repo_row_menu(&self, row_index: u32, column: Option<String>, x: f64, y: f64) {
        self.mutate(|state| {
            state.open_repo_row_menu(row_index as usize, column, x as f32, y as f32)
        });
    }

    /// 桌面端悬停展开子菜单；移动端用点击。
    #[frb(sync)]
    pub fn table_menu_hover(&self, index: u32, sub: bool) {
        self.mutate(|state| state.table_menu_hover(index as usize, sub));
    }

    #[frb(sync)]
    pub fn menu_click(&self, index: u32, sub: bool) {
        self.mutate(|state| state.table_menu_click(index as usize, sub));
    }

    #[frb(sync)]
    pub fn close_table_menu(&self) {
        self.mutate(AppState::close_table_menu);
    }

    #[frb(sync)]
    pub fn menu_back(&self) {
        self.mutate(AppState::close_table_submenu);
    }

    // ---- Token ----

    #[frb(sync)]
    pub fn save_token(&self, name: String, value: String) -> bool {
        self.mutate(|state| state.save_token(name, value))
    }

    #[frb(sync)]
    pub fn edit_token(&self, id: String) -> Option<TokenEditDto> {
        self.mutate(|state| {
            state.edit_token(&id).map(|(name, value)| TokenEditDto {
                id: id.clone(),
                name,
                value,
            })
        })
    }

    #[frb(sync)]
    pub fn cancel_edit_token(&self) {
        self.mutate(AppState::cancel_edit_token);
    }

    #[frb(sync)]
    pub fn toggle_reveal_token(&self, id: String) {
        self.mutate(|state| state.toggle_reveal_token(&id));
    }

    #[frb(sync)]
    pub fn activate_token(&self, id: String) {
        self.mutate(|state| state.activate_token(&id));
    }

    #[frb(sync)]
    pub fn toggle_token_menu(&self) {
        self.mutate(AppState::toggle_token_menu);
    }

    #[frb(sync)]
    pub fn close_token_menu(&self) {
        self.mutate(AppState::close_token_menu);
    }

    #[frb(sync)]
    pub fn open_delete_token(&self, id: String) {
        self.mutate(|state| state.open_delete_token(&id));
    }

    #[frb(sync)]
    pub fn delete_token(&self, id: String) {
        self.mutate(|state| state.delete_token(&id));
    }

    // ---- 对话框 ----

    #[frb(sync)]
    pub fn confirm_dialog(&self) {
        self.mutate(AppState::confirm_dialog);
    }

    #[frb(sync)]
    pub fn close_dialog(&self) {
        self.mutate(AppState::close_dialog);
    }

    // ---- 键盘（桌面端兼容入口，移动端可用于外接键盘与测试） ----

    #[frb(sync)]
    pub fn handle_key(
        &self,
        key: String,
        control: bool,
        shift: bool,
        alt: bool,
        typing: bool,
    ) -> bool {
        self.mutate(|state| {
            state.handle_key(
                &key,
                KeyMods {
                    control,
                    shift,
                    alt,
                },
                typing,
            )
        })
    }
}

fn progress_dto(progress: (gfs_runtime::Phase, usize, usize)) -> ProgressDto {
    let (phase, done, total) = progress;
    ProgressDto {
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
