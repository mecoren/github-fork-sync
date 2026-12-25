//! 状态机桥接：把 gfs-state 的 AppState 封装为 mirui Model，
//! 暴露响应式字段、快照读取器与全部用户命令。

use std::{
    sync::Arc,
    time::{Duration, Instant},
};

use gfs_model::{RepoRow, SortKey, SortOrder, StatusCounts, StatusFilter, StatusKind};
use gfs_runtime::{AppEvent, AppRuntime, Phase};
use gfs_settings::{Page, SavedWindow, SettingsStore, SkinPref, ThemePref};
use gfs_state::{
    AppState, DialogKind, Effect, KeyMods, TableMenuAction, TableMenuItem, ToastKind, state_table,
};
use gfs_vault::{TokenEntry, Vault, VaultStore};
use mirui::input::event::scroll::ScrollOffset;
use mirui::prelude::*;
use mirui::ui::IdMap;
use mirui::ui::widgets::TextDocument;
use time::OffsetDateTime;

use crate::platform::{self, WindowTracker};
use crate::theme;
use crate::ui::widgets::{NAV_RAIL, NAV_WIDTH, fs};

pub const ROW_HEIGHT: i32 = 30;
pub const HEADER_HEIGHT: i32 = 52;
pub const TITLEBAR_HEIGHT: i32 = 48;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FocusTarget {
    Search = 1,
    TokenName = 2,
    TokenValue = 4,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkMenuMode {
    Skin,
    Browser { url: bool },
}

#[derive(Clone)]
pub struct LinkMenuItem {
    pub key: String,
    pub label: String,
    pub checked: bool,
    pub separator: bool,
}

#[derive(Clone)]
pub struct LinkMenuView {
    pub mode: LinkMenuMode,
    pub items: Vec<LinkMenuItem>,
    /// 设置页选择默认浏览器时为 `None`，链接打开方式菜单为 `Some(url)`。
    pub url: Option<String>,
    pub x: i32,
    pub y: i32,
}

#[derive(Clone)]
pub struct ColumnView {
    pub index: usize,
    pub key: String,
    pub key_id: String,
    pub label: &'static str,
    pub width: i32,
    pub fixed_left: bool,
    pub movable: bool,
    pub sort: Option<bool>,
    pub summary: String,
}

#[derive(Clone)]
pub struct RowView {
    pub index: usize,
    pub key: u64,
    pub id: u64,
    pub fork: bool,
    pub name: Arc<str>,
    pub owner: Arc<str>,
    pub description: Arc<str>,
    pub status_text: Arc<str>,
    pub status_kind: StatusKind,
    pub updated: Arc<str>,
    pub homepage: Option<Arc<str>>,
    pub homepage_url: Option<Arc<str>>,
    pub selected: bool,
    pub active: bool,
}

#[derive(Clone)]
pub struct TableView {
    pub columns: Vec<ColumnView>,
    pub rows: Vec<RowView>,
    pub total_width: i32,
    pub content_height: i32,
}

#[derive(Clone)]
pub struct DetailView {
    pub row: RepoRow,
    pub status_kind: StatusKind,
    pub status_text: Arc<str>,
    pub status_detail: Option<Arc<str>>,
    pub status_behind: u32,
    pub status_ahead: u32,
    pub updated_relative: Arc<str>,
    pub updated_absolute: String,
    pub selected: bool,
    pub busy_check: bool,
    pub busy_sync: bool,
    pub upstream_url: Option<String>,
}

#[derive(Clone)]
pub struct TokenView {
    pub index: i32,
    pub key: String,
    pub id: String,
    pub name: String,
    pub shown: String,
    pub active: bool,
    pub revealed: bool,
    pub editing: bool,
}

#[derive(Clone)]
pub struct ToastView {
    pub kind: ToastKind,
    pub text: String,
}

#[derive(Clone)]
pub enum DialogAction {
    Confirm,
    Cancel,
}

#[derive(Clone)]
pub struct DialogView {
    pub title: String,
    pub body: String,
    pub confirm: String,
    pub danger: bool,
}

#[derive(Clone)]
pub struct MenuItemView {
    pub label: String,
    pub icon: i32,
    pub checked: bool,
    pub disabled: bool,
    pub separator: bool,
    pub hint: Option<String>,
    pub has_children: bool,
}

#[derive(Clone)]
pub struct MenuRow {
    pub index: usize,
    pub key: String,
    pub item: MenuItemView,
}

#[derive(Clone)]
pub struct MenuView {
    pub heading: String,
    pub items: Vec<MenuItemView>,
    pub sub_items: Vec<MenuItemView>,
    pub open_sub: Option<usize>,
    pub x: i32,
    pub y: i32,
    /// 主菜单里被打开子菜单项的下标，子菜单贴它右侧展开。
    pub sub_anchor: i32,
}

#[derive(Clone)]
pub struct SettingsView {
    pub theme: ThemePref,
    pub skin_id: String,
    pub skin_name: String,
    pub font_scale: i32,
    pub concurrency: usize,
    pub open_browser: Option<String>,
    pub browser_name: String,
}

pub struct TickOutcome {
    pub focus: Option<mirui::ecs::Entity>,
    pub theme: Option<String>,
    pub scroll_to_row: Option<Entity>,
}

#[model]
pub struct MiruiApp {
    state: AppState,
    pub search: model!(owned TextDocument),
    pub token_name: model!(owned TextDocument),
    pub token_value: model!(owned TextDocument),
    #[observe]
    pub rev: u64,
    #[observe]
    pub page: Page,
    #[observe]
    pub skin: String,
    #[observe]
    pub dark: bool,
    #[observe]
    pub viewport_width: i32,
    #[observe]
    pub viewport_height: i32,
    #[observe]
    pub nav_expanded: bool,
    #[observe]
    pub details_shown: bool,
    #[observe]
    pub details_width: i32,
    #[observe]
    pub scroll_y: i32,
    #[observe]
    pub scroll_x: i32,
    #[observe]
    pub table_view_h: i32,
    #[observe]
    pub table_view_w: i32,
    #[observe]
    pub focus_mask: u8,
    #[observe]
    pub hover_row: Option<u64>,
    #[observe]
    pub hover_edge: i32,
    #[observe]
    pub drag_col: i32,
    #[observe]
    pub font_scale: i32,
    #[observe]
    pub panel_radius: i32,
    #[observe]
    pub control_radius: i32,
    #[observe]
    pub chip_radius: i32,
    #[observe]
    pub icon_radius: i32,
    #[observe]
    pub table_radius: i32,
    #[observe]
    pub toast_radius: i32,
    #[observe]
    pub menu_radius: i32,
    #[observe]
    pub menu_item_radius: i32,
    #[observe]
    pub flat: bool,
    #[observe]
    pub glass: bool,
    #[observe]
    pub dot_matrix: bool,
    #[observe]
    pub labeled_header: bool,
    #[observe]
    pub disc_empty: bool,
    #[observe]
    pub theme_mode: ThemePref,
    #[observe]
    pub concurrency: usize,
    #[observe]
    pub metric_radius: i32,
    #[observe]
    pub checkbox_radius: i32,
    #[observe]
    pub inner_radius: i32,
    #[observe]
    pub page_title_px: i32,
    #[observe]
    pub detail_title_px: i32,
    #[observe]
    pub dialog_title_px: i32,
    #[observe]
    pub empty_title_px: i32,
    #[observe]
    pub hover_token: Option<String>,
    #[observe]
    pub token_input_revealed: bool,
    #[observe]
    pub token_name_len: i32,
    #[observe]
    pub token_value_len: i32,
    #[observe]
    pub token_name_field_w: i32,
    #[observe]
    pub token_value_field_w: i32,
    #[observe]
    pub menu_hover: i32,
    #[observe]
    pub menu_sub_hover: i32,
    #[observe]
    pub link_hover: i32,
    #[observe]
    pub token_hover: i32,
    #[observe]
    pub reorder_from: i32,
    #[observe]
    pub reorder_to: i32,
    #[observe]
    pub reorder_line: i32,
    link_menu: Option<LinkMenuView>,
    drag_col_key: Option<String>,
    drag_col_start_x: f32,
    drag_col_start_width: f32,
    pending_focus_search: bool,
    key_consumed: bool,
    pending_theme: Option<String>,
    pending_bounds: Option<SavedWindow>,
    save_deadline: Option<Instant>,
    last_system_dark: bool,
    toast_expired: bool,
}

#[model]
impl MiruiApp {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        settings: SettingsStore,
        vault: Vault,
        vault_store: VaultStore,
        runtime: AppRuntime,
        rx: async_channel::Receiver<AppEvent>,
        page: Page,
        fixture: bool,
        theme_override: Option<ThemePref>,
    ) -> Self {
        let mut state = AppState::with_options(
            settings,
            vault,
            vault_store,
            runtime,
            rx,
            gfs_state::AppOptions { page, fixture },
        );
        state.set_theme_override(theme_override);
        let system_dark = platform::system_dark();
        let dark = match state.theme() {
            ThemePref::Dark => true,
            ThemePref::Light => false,
            ThemePref::System => system_dark,
        };
        if fixture && std::env::var_os("GFS_NO_FIXTURE").is_none() {
            state.install_fixture();
        } else if state.active_token().is_some() {
            state.load_repos();
        }
        let mut search = TextDocument::new();
        let _ = search.set_capacity(512);
        let mut token_name = TextDocument::new();
        let _ = token_name.set_capacity(256);
        let mut token_value = TextDocument::new();
        let _ = token_value.set_capacity(1024);
        let skin = gfs_skin::resolve(
            state.settings.value.skin.as_str(),
            gfs_skin::ColorScheme::from_dark(dark),
        );
        let shape = skin.shape;
        let font_scale = (state.settings.value.font_scale * 100.0).round() as i32;
        Self {
            page: state.page,
            skin: skin.id.to_owned(),
            dark,
            font_scale,
            panel_radius: shape.panel_radius.round() as i32,
            control_radius: shape.control_radius.round() as i32,
            chip_radius: shape.chip_radius.round() as i32,
            icon_radius: shape.row_icon_radius.round() as i32,
            table_radius: shape.table_radius.round() as i32,
            toast_radius: shape.toast_radius.round() as i32,
            menu_radius: shape.menu_radius.round() as i32,
            menu_item_radius: shape.menu_item_radius.round() as i32,
            flat: shape.flat,
            glass: skin.materials.glass_effect,
            dot_matrix: matches!(skin.motif.number_style, gfs_skin::NumberStyle::DotMatrix),
            labeled_header: matches!(skin.motif.page_header, gfs_skin::PageHeaderStyle::Labeled),
            disc_empty: matches!(skin.motif.empty_state, gfs_skin::EmptyStateStyle::DotDisc),
            theme_mode: state.settings.value.theme,
            concurrency: state.settings.value.concurrency,
            metric_radius: if matches!(skin.motif.number_style, gfs_skin::NumberStyle::DotMatrix) {
                shape.panel_radius.round() as i32
            } else if skin.materials.glass_effect {
                (shape.panel_radius.round() as i32 - 6).max(8)
            } else {
                shape.control_radius.round() as i32
            },
            page_title_px: title_sizes(&skin, font_scale).0,
            detail_title_px: title_sizes(&skin, font_scale).1,
            dialog_title_px: title_sizes(&skin, font_scale).2,
            empty_title_px: title_sizes(&skin, font_scale).3,
            checkbox_radius: shape.checkbox_radius.round() as i32,
            inner_radius: if shape.flat {
                (shape.panel_radius.round() as i32 - 6).max(8)
            } else if skin.materials.glass_effect {
                (shape.panel_radius.round() as i32 - 8).max(8)
            } else {
                shape.control_radius.round() as i32
            },
            hover_token: None,
            token_input_revealed: false,
            token_name_len: 0,
            token_value_len: 0,
            token_name_field_w: 240,
            token_value_field_w: 520,
            menu_hover: -1,
            menu_sub_hover: -1,
            link_hover: -1,
            token_hover: -1,
            reorder_from: -1,
            reorder_to: -1,
            reorder_line: -1,
            nav_expanded: state.nav_expanded,
            details_shown: state.settings.value.details_shown,
            details_width: state.settings.value.details_width.round() as i32,
            rev: 0,
            viewport_width: 1180,
            viewport_height: 760,
            scroll_y: 0,
            scroll_x: 0,
            table_view_h: 480,
            table_view_w: 0,
            focus_mask: 0,
            hover_row: None,
            hover_edge: -1,
            drag_col: -1,
            link_menu: None,
            drag_col_key: None,
            drag_col_start_x: 0.0,
            drag_col_start_width: 0.0,
            pending_focus_search: false,
            key_consumed: false,
            pending_theme: None,
            pending_bounds: None,
            save_deadline: None,
            last_system_dark: system_dark,
            toast_expired: false,
            search: search.into(),
            token_name: token_name.into(),
            token_value: token_value.into(),
            state,
        }
    }

    // ---- 基础派生 ----

    fn touch(&mut self) {
        self.rev = self.rev.wrapping_add(1);
    }

    fn sync(&mut self) {
        let system_dark = platform::system_dark();
        self.last_system_dark = system_dark;
        let dark = match self.state.theme() {
            ThemePref::Dark => true,
            ThemePref::Light => false,
            ThemePref::System => system_dark,
        };
        self.dark = dark;
        self.page = self.state.page;
        let skin = gfs_skin::resolve(
            self.state.settings.value.skin.as_str(),
            gfs_skin::ColorScheme::from_dark(dark),
        )
        .id
        .to_owned();
        if self.skin != skin {
            self.skin = skin;
            self.queue_theme();
        }
        self.nav_expanded = self.state.nav_expanded;
        self.details_shown = self.state.settings.value.details_shown;
        self.details_width = self.state.settings.value.details_width.round() as i32;
        self.font_scale = (self.state.settings.value.font_scale * 100.0).round() as i32;
        self.theme_mode = self.state.theme();
        self.concurrency = self.state.settings.value.concurrency;
        let resolved = gfs_skin::resolve(
            self.state.settings.value.skin.as_str(),
            gfs_skin::ColorScheme::from_dark(dark),
        );
        let shape = resolved.shape;
        self.panel_radius = shape.panel_radius.round() as i32;
        self.control_radius = shape.control_radius.round() as i32;
        self.chip_radius = shape.chip_radius.round() as i32;
        self.icon_radius = shape.row_icon_radius.round() as i32;
        self.table_radius = shape.table_radius.round() as i32;
        self.toast_radius = shape.toast_radius.round() as i32;
        self.menu_radius = shape.menu_radius.round() as i32;
        self.menu_item_radius = shape.menu_item_radius.round() as i32;
        self.flat = shape.flat;
        self.glass = resolved.materials.glass_effect;
        self.dot_matrix = matches!(
            resolved.motif.number_style,
            gfs_skin::NumberStyle::DotMatrix
        );
        self.checkbox_radius = shape.checkbox_radius.round() as i32;
        self.inner_radius = if shape.flat {
            (shape.panel_radius.round() as i32 - 6).max(8)
        } else if resolved.materials.glass_effect {
            (shape.panel_radius.round() as i32 - 8).max(8)
        } else {
            shape.control_radius.round() as i32
        };
        self.metric_radius = if self.dot_matrix {
            shape.panel_radius.round() as i32
        } else if self.glass {
            (shape.panel_radius.round() as i32 - 6).max(8)
        } else {
            shape.control_radius.round() as i32
        };
        let titles = title_sizes(&resolved, self.font_scale);
        self.page_title_px = titles.0;
        self.detail_title_px = titles.1;
        self.dialog_title_px = titles.2;
        self.empty_title_px = titles.3;
        self.labeled_header = matches!(
            resolved.motif.page_header,
            gfs_skin::PageHeaderStyle::Labeled
        );
        self.disc_empty = matches!(
            resolved.motif.empty_state,
            gfs_skin::EmptyStateStyle::DotDisc
        );
        self.touch();
    }

    /// 当前皮肤下选中行/高亮块的强调色（含透明度）。
    pub fn accent_soft(&self) -> Color {
        let rgba = self.resolved_skin().palette.accent.with_alpha(36);
        Color::rgba(rgba.r, rgba.g, rgba.b, rgba.a)
    }

    pub fn hover_color(&self) -> Color {
        let rgba = self.resolved_skin().palette.hover;
        Color::rgba(rgba.r, rgba.g, rgba.b, rgba.a)
    }

    pub fn air_tint(&self, which: u8, alpha: u8) -> Color {
        let m = self.resolved_skin().materials;
        let base = match which {
            0 => m.air_ice,
            1 => m.air_mint,
            _ => m.air_silver,
        };
        let rgba = base.with_alpha(alpha);
        Color::rgba(rgba.r, rgba.g, rgba.b, rgba.a)
    }

    fn queue_theme(&mut self) {
        let scheme = gfs_skin::ColorScheme::from_dark(self.dark);
        let id = theme::theme_id(self.state.settings.value.skin.as_str(), scheme);
        self.pending_theme = Some(id);
    }

    pub fn pending_theme(&self) -> Option<String> {
        self.pending_theme.clone()
    }

    pub fn clear_pending_theme(&mut self) {
        self.pending_theme = None;
    }

    pub fn skin_id(&self) -> String {
        self.state.settings.value.skin.as_str().to_owned()
    }

    pub fn set_hover_token(&mut self, id: String, hovered: bool) {
        let next = if hovered {
            Some(id)
        } else if self.hover_token.as_deref() == Some(id.as_str()) {
            None
        } else {
            self.hover_token.clone()
        };
        if next != self.hover_token {
            self.hover_token = next;
            self.touch();
        }
    }

    pub fn hover_token_id(&self) -> Option<String> {
        self.hover_token.clone()
    }

    pub fn pick_color(&self, _rev: u64, token: ColorToken) -> Color {
        self.color(token)
    }

    pub fn color(&self, token: ColorToken) -> Color {
        theme::color_of(&self.resolved_skin(), token)
    }

    pub fn resolved_skin(&self) -> gfs_skin::ResolvedSkin {
        gfs_skin::resolve(
            self.state.settings.value.skin.as_str(),
            gfs_skin::ColorScheme::from_dark(self.dark),
        )
    }

    pub fn typing(&self) -> bool {
        self.focus_mask != 0
    }

    pub fn set_focus(&mut self, target: FocusTarget, focused: bool) {
        let bit = target as u8;
        let before = self.focus_mask;
        if focused {
            self.focus_mask |= bit;
        } else {
            self.focus_mask &= !bit;
        }
        if before != self.focus_mask {
            self.touch();
        }
    }

    pub fn on_root_resized(&mut self, width: f32, height: f32) {
        let w = width.round() as i32;
        let h = height.round() as i32;
        if w > 0 && (w != self.viewport_width || h != self.viewport_height) {
            self.viewport_width = w;
            self.viewport_height = h;
            self.state.set_viewport_width(width);
            let table_body = (h - TITLEBAR_HEIGHT - 48 - 60 - 78 - 48 - 32 - 24).max(120);
            self.table_view_h = table_body;
            self.touch();
        }
    }

    // ---- 页面与导航 ----

    pub fn set_page(&mut self, page: Page) {
        self.state.set_page(page);
        self.sync();
        self.drain_effects();
    }

    pub fn toggle_nav(&mut self) {
        self.state.toggle_nav();
        self.sync();
    }

    pub fn toggle_details(&mut self) {
        self.state.toggle_details();
        self.sync();
    }

    pub fn close_details(&mut self) {
        if self.state.settings.value.details_shown {
            self.state.toggle_details();
            self.sync();
        }
    }

    // ---- 搜索 ----

    pub fn sync_query_from_search(&mut self) {
        let text = self.search.read(|value| value.to_owned());
        if self.state.query != text {
            self.state.query = text;
            self.state.query_changed();
            self.scroll_y = 0;
            self.scroll_x = 0;
            self.sync();
        }
    }

    pub fn focus_search(&mut self) {
        self.pending_focus_search = true;
        self.state.effects.push(Effect::FocusSearch);
    }

    pub fn clear_search(&mut self) {
        let _ = self.search.set_text("");
        self.state.clear_search();
        self.scroll_y = 0;
        self.sync();
    }

    pub fn query(&self) -> String {
        self.state.query.clone()
    }

    // ---- 仓库筛选与排序 ----

    pub fn only_forks(&self) -> bool {
        self.state.only_forks
    }

    pub fn set_only_forks(&mut self, only: bool) {
        self.state.set_only_forks(only);
        self.scroll_y = 0;
        self.sync();
    }

    pub fn filter(&self) -> StatusFilter {
        self.state.filter
    }

    pub fn set_filter(&mut self, filter: StatusFilter) {
        self.state.set_filter(filter);
        self.scroll_y = 0;
        self.sync();
    }

    pub fn counts(&self) -> StatusCounts {
        self.state.counts
    }

    pub fn sort_key(&self) -> SortKey {
        self.state.sort.key
    }

    pub fn sort_descending(&self) -> bool {
        self.state.sort.descending
    }

    pub fn set_sort(&mut self, key: SortKey, descending: bool) {
        self.state.set_sort(key, descending);
        self.scroll_y = 0;
        self.sync();
    }

    pub fn toggle_sort(&mut self, key: SortKey) {
        let descending = if self.state.sort.key == key {
            !self.state.sort.descending
        } else {
            false
        };
        self.set_sort(key, descending);
    }

    // ---- 仓库快照 ----

    pub fn repos_len(&self) -> usize {
        self.state.repos.len()
    }

    pub fn view_len(&self) -> usize {
        self.state.view.len()
    }

    pub fn is_empty_view(&self) -> bool {
        self.state.view.is_empty()
    }

    pub fn active_token(&self) -> bool {
        self.state.vault.active().is_some()
    }

    pub fn active_token_name(&self) -> String {
        self.state
            .active_token_name()
            .unwrap_or("未选择 Token")
            .to_owned()
    }

    pub fn fixture(&self) -> bool {
        self.state.fixture
    }

    pub fn loading(&self) -> bool {
        self.state.loading
    }

    pub fn checking(&self) -> bool {
        self.state.checking
    }

    pub fn syncing(&self) -> bool {
        self.state.syncing
    }

    pub fn selected_count(&self) -> usize {
        self.state.sync_selected.len()
    }

    pub fn all_visible_selected(&self) -> bool {
        self.state.all_visible_selected()
    }

    pub fn some_visible_selected(&self) -> bool {
        self.state.selected_visible_count() > 0
    }

    pub fn metrics(&self) -> (usize, usize, usize, usize) {
        let repos = self.state.repos.len();
        let forks = self.state.repos.iter().filter(|row| row.fork).count();
        let behind = self
            .state
            .statuses
            .values()
            .filter(|status| status.kind == StatusKind::Behind)
            .count();
        let selected = self.state.sync_selected.len();
        (repos, forks, behind, selected)
    }

    pub fn progress(&self) -> Option<(String, f32)> {
        let (phase, done, total) = self.state.progress?;
        let label = match phase {
            Phase::Check => "检查状态",
            Phase::Sync => "同步 Fork",
        };
        let share = if total == 0 {
            0.0
        } else {
            (done as f32 / total as f32).clamp(0.0, 1.0)
        };
        Some((format!("{label} {done}/{total}"), share))
    }

    pub fn columns(&self) -> Vec<ColumnView> {
        let specs = self.state.columns();
        let sort = self.state.sort;
        let table = &self.state.table;
        specs
            .into_iter()
            .enumerate()
            .map(|(index, spec)| {
                let sort_mark = state_table::sort_key_for(&spec.key)
                    .and_then(|key| (sort.key == key).then_some(sort.descending));
                let summary = match spec.key.as_str() {
                    "name" => table.name_summary.to_string(),
                    "status" => table.behind_summary.to_string(),
                    "updated" => table.updated_summary.to_string(),
                    _ => String::new(),
                };
                let width = spec.width.round() as i32;
                let key_id = format!(
                    "{}:{}:{}:{:?}:{}",
                    index, spec.key, width, sort_mark, summary
                );
                ColumnView {
                    index,
                    key: spec.key.clone(),
                    key_id,
                    label: spec.label,
                    width,
                    fixed_left: spec.fixed_left,
                    movable: spec.movable,
                    sort: sort_mark,
                    summary,
                }
            })
            .collect()
    }

    pub fn table_show_counts(&self) -> bool {
        let scale = fs(self.font_scale, 13.0).max(1) as f32 / 13.0;
        self.state.table_width / scale >= 700.0
    }

    pub fn table_show_text(&self) -> bool {
        let scale = fs(self.font_scale, 13.0).max(1) as f32 / 13.0;
        self.state.table_width / scale >= 940.0
    }

    pub fn total_columns_width(&self) -> i32 {
        self.state
            .columns()
            .iter()
            .map(|c| c.width)
            .sum::<f32>()
            .round() as i32
    }

    pub fn table_rows(&self) -> Vec<RowView> {
        let table = &self.state.table;
        let view_len = table.len();
        let body_h = self.table_view_h.max(ROW_HEIGHT);
        let first = (self.scroll_y.max(0) / ROW_HEIGHT) as usize;
        let visible = (body_h as usize / ROW_HEIGHT as usize).max(1) + 2;
        let start = first.saturating_sub(2);
        let end = (first + visible + 2).min(view_len);
        let mut rows = Vec::with_capacity(end.saturating_sub(start));
        for index in start..end {
            let Some(cell) = table.cells.get(index) else {
                continue;
            };
            let selected = self.state.sync_selected.contains(&cell.id);
            let active =
                self.state.detail_id == Some(cell.id) && self.state.settings.value.details_shown;
            let mut key = (index as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15);
            key ^= cell.id;
            key = key.rotate_left(13) ^ u64::from(selected) ^ (u64::from(active) << 1);
            key = key.rotate_left(11) ^ u64::from(cell.fork);
            key = key.rotate_left(7) ^ u64::from(cell.status_kind as u8);
            for text in [
                cell.name.as_ref(),
                cell.owner.as_ref(),
                cell.description.as_deref().unwrap_or(""),
                cell.status_text.as_ref(),
                cell.updated.as_ref(),
            ] {
                for byte in text.bytes() {
                    key = (key ^ u64::from(byte)).wrapping_mul(0x100_0000_01b3);
                }
            }
            rows.push(RowView {
                index,
                key,
                id: cell.id,
                fork: cell.fork,
                name: cell.name.clone(),
                owner: cell.owner.clone(),
                description: cell.description.clone().unwrap_or_else(|| Arc::from("")),
                status_text: cell.status_text.clone(),
                status_kind: cell.status_kind,
                updated: cell.updated.clone(),
                homepage: cell.homepage.as_ref().map(|(label, _)| label.clone()),
                homepage_url: cell.homepage.as_ref().map(|(_, url)| url.clone()),
                selected,
                active,
            });
        }
        rows
    }

    pub fn table_content_height(&self) -> i32 {
        self.state.view.len() as i32 * ROW_HEIGHT
    }

    pub fn on_table_scroll(&mut self, y: f32, x: f32) {
        let y = y.round() as i32;
        let x = x.round() as i32;
        if self.scroll_y != y || self.scroll_x != x {
            self.scroll_y = y;
            self.scroll_x = x;
            self.touch();
        }
    }

    pub fn on_table_viewport(&mut self, width: f32, height: f32) {
        let w = width.round() as i32;
        let h = height.round() as i32;
        if w > 0 && (w != self.table_view_w || h != self.table_view_h) {
            self.table_view_w = w;
            if h > 0 {
                self.table_view_h = h;
            }
            self.touch();
        }
    }

    pub fn scroll_bar_metrics(&self) -> (i32, i32, i32, i32) {
        let content_h = self.table_content_height();
        let view_h = self.table_view_h.max(1);
        let total_w = self.total_columns_width().max(1);
        let view_w = if self.table_view_w > 0 {
            self.table_view_w
        } else {
            self.state.table_width.max(1.0).round() as i32
        };
        (content_h, view_h, total_w, view_w)
    }

    pub fn vertical_scroll_thumb(&self) -> (i32, i32) {
        let (content_h, view_h, _, _) = self.scroll_bar_metrics();
        if content_h <= view_h {
            return (0, 0);
        }
        let track = (view_h - 8).max(1);
        let thumb = ((view_h as i64 * view_h as i64 / content_h as i64) as i32).clamp(24, track);
        let max_scroll = (content_h - view_h).max(1);
        let y = 4
            + (self.scroll_y.clamp(0, max_scroll) as i64 * (track - thumb) as i64
                / max_scroll as i64) as i32;
        (y, thumb)
    }

    pub fn horizontal_scroll_thumb(&self) -> (i32, i32) {
        let (_, _, total_w, view_w) = self.scroll_bar_metrics();
        if total_w <= view_w {
            return (0, 0);
        }
        let track = (view_w - 8).max(1);
        let thumb = ((view_w as i64 * view_w as i64 / total_w as i64) as i32).clamp(24, track);
        let max_scroll = (total_w - view_w).max(1);
        let x = 4
            + (self.scroll_x.clamp(0, max_scroll) as i64 * (track - thumb) as i64
                / max_scroll as i64) as i32;
        (x, thumb)
    }

    pub fn h_scroll_thumb_x(&self) -> i32 {
        self.horizontal_scroll_thumb().0
    }

    pub fn h_scroll_thumb_w(&self) -> i32 {
        self.horizontal_scroll_thumb().1
    }

    pub fn v_scroll_thumb_y(&self) -> i32 {
        self.vertical_scroll_thumb().0
    }

    pub fn v_scroll_thumb_h(&self) -> i32 {
        self.vertical_scroll_thumb().1
    }

    pub fn table_scrollable_y(&self) -> bool {
        let (content_h, view_h, _, _) = self.scroll_bar_metrics();
        content_h > view_h
    }

    pub fn table_scrollable_x(&self) -> bool {
        let (_, _, total_w, view_w) = self.scroll_bar_metrics();
        total_w > view_w
    }

    pub fn select_row(&mut self, id: u64) {
        self.state.select_detail(id);
        self.sync();
    }

    pub fn toggle_sync(&mut self, id: u64, checked: bool) {
        self.state.set_sync_selected(id, checked);
        self.sync();
    }

    pub fn toggle_detail_sync(&mut self) {
        if let Some(id) = self.state.detail_id {
            let checked = !self.state.sync_selected.contains(&id);
            self.state.set_sync_selected(id, checked);
            self.sync();
        }
    }

    pub fn select_all_visible(&mut self, checked: bool) {
        self.state.select_all_visible(checked);
        self.sync();
    }

    pub fn load_repos(&mut self) {
        self.state.load_repos();
        self.drain_effects_for_state();
        self.sync();
    }

    pub fn check_status(&mut self) {
        self.state.check_status();
        self.drain_effects_for_state();
        self.sync();
    }

    pub fn request_sync(&mut self) {
        self.state.request_sync();
        self.sync();
    }

    pub fn detail(&self) -> Option<DetailView> {
        let row = self.state.detail_repo()?.clone();
        let status = self.state.status_of(row.id);
        let now = OffsetDateTime::now_utc();
        let status_kind = status.map(|s| s.kind).unwrap_or(StatusKind::Unknown);
        let busy_check =
            self.state.checking && status.is_some_and(|s| s.kind == StatusKind::Checking);
        let busy_sync = self.state.syncing && self.state.sync_selected.contains(&row.id);
        let selected = self.state.sync_selected.contains(&row.id);
        let upstream_url = row
            .parent_full_name
            .as_ref()
            .map(|name| format!("https://github.com/{name}"));
        Some(DetailView {
            status_text: Arc::from(
                status
                    .map(|s| s.text.to_string())
                    .unwrap_or_else(|| "未检查".to_owned()),
            ),
            status_detail: status.and_then(|s| s.detail.clone()),
            status_behind: status.map(|s| s.behind).unwrap_or(0),
            status_ahead: status.map(|s| s.ahead).unwrap_or(0),
            updated_relative: Arc::from(
                row.latest_commit_at
                    .map(|time| gfs_model::format::relative_time(time, now))
                    .unwrap_or_else(|| "—".to_owned()),
            ),
            updated_absolute: row
                .latest_commit_at
                .map(gfs_model::format::absolute_time)
                .unwrap_or_else(|| "—".to_owned()),
            status_kind,
            selected,
            busy_check,
            busy_sync,
            upstream_url,
            row,
        })
    }

    pub fn check_single(&mut self, id: u64) {
        self.state.check_single(id);
        self.sync();
    }

    pub fn sync_single(&mut self, id: u64) {
        self.state.sync_single(id);
        self.sync();
    }

    // ---- 菜单 ----

    fn item_view(item: &TableMenuItem) -> MenuItemView {
        MenuItemView {
            label: item.label.clone(),
            icon: item.icon.map(crate::icons::from_state).unwrap_or(-1),
            checked: item.checked,
            disabled: item.disabled,
            separator: item.separator,
            hint: item.hint.clone(),
            has_children: !item.children.is_empty(),
        }
    }

    pub fn menu(&self) -> Option<MenuView> {
        let menu = self.state.table_menu.as_ref()?;
        let items = menu.items.iter().map(Self::item_view).collect();
        let (sub_items, sub_anchor) = match menu.open_sub.and_then(|index| {
            menu.items
                .get(index)
                .map(|item| (index, item.children.iter().map(Self::item_view).collect()))
        }) {
            Some((index, items)) => (items, index as i32 + 1), // +1 跳过标题行
            None => (Vec::new(), 0),
        };
        Some(MenuView {
            heading: menu.heading.clone(),
            open_sub: menu.open_sub,
            items,
            sub_items,
            sub_anchor,
            x: menu.position.0.round() as i32,
            y: menu.position.1.round() as i32,
        })
    }

    pub fn open_header_menu(&mut self, key: &str, x: f32, y: f32) {
        self.link_menu = None;
        self.link_hover = -1;
        self.state.open_repo_header_menu(key, x, y);
        self.menu_hover = -1;
        self.menu_sub_hover = -1;
        self.sync();
    }

    pub fn open_row_menu(&mut self, row_ix: usize, column: Option<String>, x: f32, y: f32) {
        self.link_menu = None;
        self.link_hover = -1;
        self.state.open_repo_row_menu(row_ix, column, x, y);
        self.menu_hover = -1;
        self.menu_sub_hover = -1;
        self.sync();
    }

    pub fn set_menu_hover(&mut self, index: usize, sub: bool) {
        let index_i32 = index as i32;
        let hover_changed = if sub {
            self.menu_sub_hover != index_i32
        } else {
            self.menu_hover != index_i32 || self.menu_sub_hover != -1
        };
        if sub {
            self.menu_sub_hover = index_i32;
        } else {
            self.menu_hover = index_i32;
            self.menu_sub_hover = -1;
        }
        let open_before = self.state.table_menu.as_ref().and_then(|m| m.open_sub);
        self.state.table_menu_hover(index, sub);
        let open_after = self.state.table_menu.as_ref().and_then(|m| m.open_sub);
        if open_before != open_after || hover_changed {
            self.touch();
        }
    }

    pub fn menu_click(&mut self, index: usize, sub: bool) {
        self.state.table_menu_click(index, sub);
        self.menu_hover = -1;
        self.menu_sub_hover = -1;
        self.drain_effects();
        self.sync();
    }

    pub fn close_menu(&mut self) {
        self.state.close_table_menu();
        self.link_menu = None;
        self.menu_hover = -1;
        self.menu_sub_hover = -1;
        self.link_hover = -1;
        self.touch();
    }

    pub fn menu_hover_index(&self) -> i32 {
        self.menu_hover
    }

    pub fn menu_sub_hover_index(&self) -> i32 {
        self.menu_sub_hover
    }

    pub fn link_menu(&self) -> Option<LinkMenuView> {
        self.link_menu.clone()
    }

    pub fn open_skin_menu(&mut self, x: i32, y: i32) {
        self.state.close_table_menu();
        let current = self.state.settings.value.skin.as_str().to_owned();
        let items = gfs_skin::skins()
            .iter()
            .map(|skin| LinkMenuItem {
                key: format!("skin:{}:{}", skin.id, skin.id == current),
                label: skin.name.to_owned(),
                checked: skin.id == current,
                separator: false,
            })
            .collect();
        self.link_menu = Some(LinkMenuView {
            mode: LinkMenuMode::Skin,
            items,
            url: None,
            x,
            y,
        });
        self.link_hover = -1;
        self.touch();
    }

    pub fn open_browser_menu(&mut self, x: i32, y: i32, url: Option<String>) {
        self.state.close_table_menu();
        let configured = self.state.settings.value.open_browser.clone();
        let mut items = vec![LinkMenuItem {
            key: format!("default:{}", configured.is_none()),
            label: "系统默认浏览器".into(),
            checked: configured.is_none(),
            separator: false,
        }];
        for browser in gfs_platform::browser::installed() {
            let checked = configured.as_deref() == Some(browser.exe.as_str());
            items.push(LinkMenuItem {
                key: format!("{}:{}", browser.exe, checked),
                label: browser.name.clone(),
                checked,
                separator: false,
            });
        }
        self.link_menu = Some(LinkMenuView {
            mode: LinkMenuMode::Browser { url: url.is_some() },
            items,
            url,
            x,
            y,
        });
        self.link_hover = -1;
        self.touch();
    }

    pub fn link_menu_click(&mut self, index: usize) {
        let Some(menu) = self.link_menu.take() else {
            return;
        };
        self.link_hover = -1;
        match menu.mode {
            LinkMenuMode::Skin => {
                if let Some(spec) = gfs_skin::skins().get(index) {
                    self.state.set_skin(SkinPref::new(spec.id));
                    self.sync();
                    self.queue_theme();
                } else {
                    self.touch();
                }
            }
            LinkMenuMode::Browser { url: _ } => {
                let browser = index
                    .checked_sub(1)
                    .and_then(|i| gfs_platform::browser::installed().get(i))
                    .map(|browser| browser.exe.clone());
                match menu.url {
                    Some(url) => platform::open_url(&url, browser.as_deref()),
                    None => {
                        self.state.settings.value.open_browser = browser;
                        self.state.save_settings();
                    }
                }
                self.touch();
            }
        }
    }

    pub fn set_link_hover(&mut self, index: i32, hovered: bool) {
        let next = if hovered {
            index
        } else if self.link_hover == index {
            -1
        } else {
            self.link_hover
        };
        if next != self.link_hover {
            self.link_hover = next;
            self.touch();
        }
    }

    pub fn set_token_hover(&mut self, index: i32, hovered: bool) {
        let next = if hovered {
            index
        } else if self.token_hover == index {
            -1
        } else {
            self.token_hover
        };
        if next != self.token_hover {
            self.token_hover = next;
            self.touch();
        }
    }

    pub fn link_hover_index(&self) -> i32 {
        self.link_hover
    }

    pub fn token_hover_index(&self) -> i32 {
        self.token_hover
    }

    pub fn open_link_choices(&mut self, url: String, x: i32, y: i32) {
        self.open_browser_menu(x, y, Some(url));
    }

    pub fn open_url(&mut self, url: &str) {
        let browser = self.state.settings.value.open_browser.clone();
        platform::open_url(url, browser.as_deref());
    }

    pub fn close_link_menu(&mut self) {
        if self.link_menu.take().is_some() {
            self.link_hover = -1;
            self.touch();
        }
    }

    pub fn detail_present(&self) -> bool {
        self.state.detail_repo().is_some()
    }

    pub fn detail_id(&self) -> u64 {
        self.state.detail_id.unwrap_or(0)
    }

    pub fn detail_full_name(&self) -> String {
        self.state
            .detail_repo()
            .map(|row| row.full_name.to_string())
            .unwrap_or_default()
    }

    pub fn detail_name(&self) -> String {
        self.state
            .detail_repo()
            .map(|row| row.name.to_string())
            .unwrap_or_default()
    }

    pub fn detail_owner(&self) -> String {
        self.state
            .detail_repo()
            .map(|row| row.owner.to_string())
            .unwrap_or_default()
    }

    pub fn detail_url(&self) -> String {
        self.state
            .detail_repo()
            .map(|row| row.html_url.to_string())
            .unwrap_or_default()
    }

    pub fn detail_homepage(&self) -> String {
        self.state
            .detail_repo()
            .and_then(|row| row.homepage.as_deref())
            .map(|value| value.to_string())
            .unwrap_or_default()
    }

    pub fn detail_description(&self) -> String {
        self.state
            .detail_repo()
            .map(|row| row.description.to_string())
            .filter(|text| !text.is_empty())
            .unwrap_or_else(|| "暂无描述".into())
    }

    pub fn detail_has_description(&self) -> bool {
        self.state
            .detail_repo()
            .is_some_and(|row| !row.description.is_empty())
    }

    pub fn detail_default_branch(&self) -> String {
        self.state
            .detail_repo()
            .map(|row| row.default_branch.to_string())
            .unwrap_or_default()
    }

    pub fn detail_parent(&self) -> String {
        self.state
            .detail_repo()
            .map(|row| row.parent_full_name.as_deref().unwrap_or("—").to_string())
            .unwrap_or_else(|| "—".into())
    }

    pub fn detail_upstream_url(&self) -> String {
        self.state
            .detail_repo()
            .and_then(|row| row.parent_full_name.clone())
            .map(|name| format!("https://github.com/{name}"))
            .unwrap_or_default()
    }

    pub fn detail_language(&self) -> String {
        self.state
            .detail_repo()
            .map(|row| row.language.as_deref().unwrap_or("—").to_string())
            .unwrap_or_else(|| "—".into())
    }

    pub fn detail_stars(&self) -> i32 {
        self.state
            .detail_repo()
            .map(|row| row.stars as i32)
            .unwrap_or(0)
    }

    pub fn detail_private(&self) -> bool {
        self.state.detail_repo().is_some_and(|row| row.private)
    }

    pub fn detail_fork(&self) -> bool {
        self.state.detail_repo().is_some_and(|row| row.fork)
    }

    pub fn detail_status_kind(&self) -> StatusKind {
        self.state
            .detail_repo()
            .and_then(|row| self.state.status_of(row.id))
            .map(|status| status.kind)
            .unwrap_or(StatusKind::Unknown)
    }

    pub fn detail_status_text(&self) -> String {
        self.state
            .detail_repo()
            .and_then(|row| self.state.status_of(row.id))
            .map(|status| status.text.to_string())
            .unwrap_or_else(|| "未检查".into())
    }

    pub fn detail_status_detail(&self) -> String {
        self.state
            .detail_repo()
            .and_then(|row| self.state.status_of(row.id))
            .and_then(|status| status.detail.as_ref().map(|text| text.to_string()))
            .unwrap_or_default()
    }

    pub fn detail_status_counts(&self) -> String {
        self.state
            .detail_repo()
            .and_then(|row| self.state.status_of(row.id))
            .map(|status| format!("落后 {} · 领先 {}", status.behind, status.ahead))
            .unwrap_or_else(|| "尚未检查".into())
    }

    pub fn detail_updated_relative(&self) -> String {
        let now = OffsetDateTime::now_utc();
        self.state
            .detail_repo()
            .and_then(|row| row.latest_commit_at)
            .map(|time| gfs_model::format::relative_time(time, now))
            .unwrap_or_else(|| "—".into())
    }

    pub fn detail_updated_absolute(&self) -> String {
        self.state
            .detail_repo()
            .and_then(|row| row.latest_commit_at)
            .map(gfs_model::format::absolute_time)
            .unwrap_or_else(|| "—".into())
    }

    pub fn detail_selected(&self) -> bool {
        self.state
            .detail_id
            .is_some_and(|id| self.state.sync_selected.contains(&id))
    }

    pub fn detail_busy_check(&self) -> bool {
        self.state.checking && self.detail_status_kind() == StatusKind::Checking
    }

    pub fn detail_busy_sync(&self) -> bool {
        self.state
            .detail_id
            .is_some_and(|id| self.state.syncing && self.state.sync_selected.contains(&id))
    }

    pub fn detail_toggle_sync(&mut self) {
        self.toggle_detail_sync();
    }

    pub fn detail_check(&mut self) {
        let id = self.detail_id();
        if id != 0 {
            self.check_single(id);
        }
    }

    pub fn detail_sync(&mut self) {
        let id = self.detail_id();
        if id != 0 {
            self.sync_single(id);
        }
    }

    pub fn detail_copy(&mut self, details: bool) {
        self.state.copy_detail(details);
        self.drain_effects();
        self.sync();
    }

    pub fn detail_open(&mut self) {
        let url = self.detail_url();
        if !url.is_empty() {
            self.open_url(&url);
        }
    }

    pub fn detail_open_menu(&mut self, x: i32, y: i32) {
        let url = self.detail_url();
        if !url.is_empty() {
            self.open_browser_menu(x, y, Some(url));
        }
    }

    pub fn detail_open_upstream(&mut self) {
        let url = self.detail_upstream_url();
        if !url.is_empty() {
            self.open_url(&url);
        }
    }

    pub fn detail_open_upstream_menu(&mut self, x: i32, y: i32) {
        let url = self.detail_upstream_url();
        if !url.is_empty() {
            self.open_browser_menu(x, y, Some(url));
        }
    }

    pub fn detail_open_homepage(&mut self) {
        let url = self.detail_homepage();
        if !url.is_empty() {
            self.open_url(&url);
        }
    }

    pub fn detail_open_homepage_menu(&mut self, x: i32, y: i32) {
        let url = self.detail_homepage();
        if !url.is_empty() {
            self.open_browser_menu(x, y, Some(url));
        }
    }

    pub fn detail_reset_width(&mut self) {
        self.reset_details_width();
    }

    // ---- Token 菜单 ----

    pub fn token_menu_open(&self) -> bool {
        self.state.token_menu_open
    }

    pub fn toggle_token_menu(&mut self) {
        self.state.toggle_token_menu();
        self.touch();
    }

    pub fn close_token_menu(&mut self) {
        self.state.close_token_menu();
        self.touch();
    }

    // ---- Token 页 ----

    pub fn tokens(&self) -> Vec<TokenView> {
        self.state
            .vault
            .tokens
            .iter()
            .enumerate()
            .map(|(index, token): (usize, &TokenEntry)| {
                let revealed = self.state.revealed_token.as_deref() == Some(token.id.as_str());
                let active = self.state.vault.active_id.as_deref() == Some(token.id.as_str());
                let editing = self.state.editing_token.as_deref() == Some(token.id.as_str());
                let key = format!(
                    "{}:{}:{}:{}:{}:{}",
                    index, token.id, token.name, active, revealed, editing
                );
                TokenView {
                    index: index as i32,
                    key,
                    id: token.id.clone(),
                    name: token.name.clone(),
                    shown: if revealed {
                        token.value.clone()
                    } else {
                        gfs_model::format::mask_token(&token.value)
                    },
                    active,
                    revealed,
                    editing,
                }
            })
            .collect()
    }

    pub fn editing_token(&self) -> bool {
        self.state.editing_token.is_some()
    }

    pub fn tokens_content_height(&self) -> i32 {
        let rows = self.state.vault.tokens.len().max(1) as i32;
        210 + 70 + rows * 48 + 90
    }

    pub fn settings_content_height(&self) -> i32 {
        560
    }

    pub fn token_count(&self) -> i32 {
        self.state.vault.tokens.len() as i32
    }

    pub fn save_token_from_fields(&mut self) {
        let name = self.token_name.read(|value| value.to_owned());
        let value = self.token_value.read(|value| value.to_owned());
        if self.state.save_token(name, value) {
            let _ = self.token_name.set_text("");
            let _ = self.token_value.set_text("");
            self.token_name_len = 0;
            self.token_value_len = 0;
            self.token_input_revealed = false;
        }
        self.drain_effects_for_state();
        self.sync();
    }

    pub fn edit_token(&mut self, id: &str) {
        if let Some((name, value)) = self.state.edit_token(id) {
            let _ = self.token_name.set_text(&name);
            let _ = self.token_value.set_text(&value);
            self.token_name_len = name.chars().count() as i32;
            self.token_value_len = value.chars().count() as i32;
            self.token_input_revealed = false;
            self.sync();
        }
    }

    pub fn cancel_edit_token(&mut self) {
        self.state.cancel_edit_token();
        let _ = self.token_name.set_text("");
        let _ = self.token_value.set_text("");
        self.token_name_len = 0;
        self.token_value_len = 0;
        self.token_input_revealed = false;
        self.sync();
    }

    pub fn sync_token_fields(&mut self) {
        let name_len = self.token_name.read(|value| value.chars().count()) as i32;
        let value_len = self.token_value.read(|value| value.chars().count()) as i32;
        if name_len != self.token_name_len || value_len != self.token_value_len {
            self.token_name_len = name_len;
            self.token_value_len = value_len;
            self.touch();
        }
    }

    pub fn toggle_token_input_reveal(&mut self) {
        self.token_input_revealed = !self.token_input_revealed;
        self.touch();
    }

    pub fn clear_token_name(&mut self) {
        let _ = self.token_name.set_text("");
        self.token_name_len = 0;
        self.touch();
    }

    pub fn clear_token_value(&mut self) {
        let _ = self.token_value.set_text("");
        self.token_value_len = 0;
        self.touch();
    }

    pub fn on_token_field_resized(&mut self, which: i32, width: f32) {
        let w = width.round() as i32;
        if w <= 0 {
            return;
        }
        let changed = if which == 0 {
            let changed = w != self.token_name_field_w;
            self.token_name_field_w = w;
            changed
        } else {
            let changed = w != self.token_value_field_w;
            self.token_value_field_w = w;
            changed
        };
        if changed {
            self.touch();
        }
    }

    pub fn token_name_button_left(&self) -> i32 {
        (self.token_name_field_w - 27).max(0)
    }

    pub fn token_value_button_left(&self, clear: bool) -> i32 {
        if clear {
            (self.token_value_field_w - 27).max(0)
        } else {
            (self.token_value_field_w - 50).max(0)
        }
    }

    pub fn token_value_toggle_left(&self, has_value: bool) -> i32 {
        if has_value {
            (self.token_value_field_w - 50).max(0)
        } else {
            (self.token_value_field_w - 27).max(0)
        }
    }

    pub fn token_value_masked(&self) -> bool {
        self.token_value_len > 0
            && !self.token_input_revealed
            && (self.focus_mask & FocusTarget::TokenValue as u8) == 0
    }

    pub fn token_mask_text(&self) -> String {
        let count = self.token_value_len.clamp(0, 96) as usize;
        "•".repeat(count)
    }

    pub fn activate_token(&mut self, id: &str) {
        self.state.activate_token(id);
        self.drain_effects_for_state();
        self.sync();
    }

    pub fn toggle_reveal_token(&mut self, id: &str) {
        self.state.toggle_reveal_token(id);
        self.sync();
    }

    pub fn open_delete_token(&mut self, id: &str) {
        self.state.open_delete_token(id);
        self.sync();
    }

    // ---- 对话框 ----

    pub fn dialog(&self) -> Option<DialogView> {
        let dialog = self.state.dialog.as_ref()?;
        Some(match &dialog.kind {
            DialogKind::SyncConfirm => DialogView {
                title: "同步 Fork".into(),
                body: format!(
                    "将把 {} 个 Fork 的默认分支同步到上游最新提交。\n\n同步会通过 GitHub API 触发 fork 更新；遇到冲突或失败会保留在列表中并汇总结果。",
                    dialog.count
                ),
                confirm: "开始同步".into(),
                danger: false,
            },
            DialogKind::DeleteToken { name, .. } => DialogView {
                title: "删除 Token".into(),
                body: format!("确定要删除 Token「{name}」吗？删除后无法恢复。"),
                confirm: "删除".into(),
                danger: true,
            },
        })
    }

    pub fn confirm_dialog(&mut self) {
        self.state.confirm_dialog();
        self.drain_effects();
        self.sync();
    }

    pub fn close_dialog(&mut self) {
        self.state.close_dialog();
        self.sync();
    }

    // ---- 设置 ----

    pub fn settings_view(&self) -> SettingsView {
        let browser_name = self
            .state
            .settings
            .value
            .open_browser
            .as_deref()
            .and_then(|exe| {
                gfs_platform::browser::installed()
                    .iter()
                    .find(|browser| browser.exe == exe)
                    .map(|browser| browser.name.clone())
            })
            .unwrap_or_else(|| "系统默认浏览器".into());
        SettingsView {
            theme: self.state.settings.value.theme,
            skin_id: self.state.settings.value.skin.as_str().to_owned(),
            skin_name: gfs_skin::find(self.state.settings.value.skin.as_str())
                .map(|spec| spec.name.to_owned())
                .unwrap_or_else(|| "默认".into()),
            font_scale: (self.state.settings.value.font_scale * 100.0).round() as i32,
            concurrency: self.state.settings.value.concurrency,
            open_browser: self.state.settings.value.open_browser.clone(),
            browser_name,
        }
    }

    pub fn skin_display_name(&self) -> String {
        gfs_skin::find(self.state.settings.value.skin.as_str())
            .map(|spec| spec.name.to_owned())
            .unwrap_or_else(|| "默认".into())
    }

    pub fn browser_display_name(&self) -> String {
        self.settings_view().browser_name
    }

    pub fn set_theme_pref(&mut self, pref: ThemePref) {
        self.state.set_theme(pref);
        self.sync();
        self.queue_theme();
    }

    pub fn set_skin(&mut self, id: &str) {
        self.state.set_skin(SkinPref::new(id));
        self.sync();
        self.queue_theme();
    }

    pub fn set_font_scale(&mut self, scale: f32) {
        self.state.set_font_scale(scale);
        self.sync();
    }

    pub fn set_concurrency(&mut self, amount: usize) {
        self.state.set_concurrency(amount);
        self.sync();
    }

    pub fn open_docs(&mut self) {
        self.open_url(
            "https://docs.github.com/en/rest/repos/repos#sync-a-fork-branch-with-the-upstream-repository",
        );
    }

    // ---- Toast ----

    pub fn toast(&self) -> Option<ToastView> {
        let toast = self.state.toast.as_ref()?;
        Some(ToastView {
            kind: toast.kind,
            text: toast.text.clone(),
        })
    }

    // ---- 列宽拖拽与自适应 ----

    pub fn set_hover_edge(&mut self, index: i32) {
        if self.hover_edge != index {
            self.hover_edge = index;
            self.touch();
        }
    }

    pub fn set_drag_col(&mut self, index: i32) {
        self.drag_col = index;
        self.touch();
    }

    pub fn begin_column_drag(&mut self, key: String, index: i32, x: f32, width: i32) {
        self.drag_col_key = Some(key);
        self.drag_col = index;
        self.drag_col_start_x = x;
        self.drag_col_start_width = width as f32;
        self.touch();
    }

    pub fn drag_column_to(&mut self, x: f32) {
        let Some(key) = self.drag_col_key.clone() else {
            return;
        };
        let width = (self.drag_col_start_width + (x - self.drag_col_start_x))
            .clamp(state_table::min_width(&key), state_table::max_width(&key));
        if key == "name" || (self.state.columns().iter().any(|c| c.key == key)) {
            self.state
                .settings
                .value
                .repo_table
                .widths
                .insert(key, width);
            self.state.recalc_table_width();
            self.touch();
        }
    }

    pub fn end_column_drag(&mut self) {
        if self.drag_col_key.take().is_some() {
            self.state.save_settings();
            self.drag_col = -1;
            self.touch();
        }
    }

    pub fn begin_col_reorder(&mut self, index: i32, _x: f32, movable: bool) {
        if !movable || index < 2 {
            return;
        }
        self.reorder_from = index;
        self.reorder_to = index;
        self.reorder_line = -1;
        self.touch();
    }

    pub fn drag_col_reorder(&mut self, x: f32) {
        let from = self.reorder_from;
        if from < 0 {
            return;
        }
        let cols = self.state.columns();
        if cols.len() <= 2 {
            return;
        }
        let nav = if self.state.nav_expanded {
            NAV_WIDTH
        } else {
            NAV_RAIL
        };
        let content_x = x - (nav + 12) as f32 + self.scroll_x as f32;
        let mut acc = 0.0f32;
        let mut target = 2i32;
        for (i, col) in cols.iter().enumerate() {
            let mid = acc + col.width * 0.5;
            if i >= 2 && content_x >= mid {
                target = i as i32;
            }
            acc += col.width;
        }
        let max_idx = cols.len() as i32 - 1;
        let target = target.clamp(2, max_idx);
        let line = if target == from {
            -1
        } else if target > from {
            cols.iter()
                .take(target as usize + 1)
                .map(|col| col.width)
                .sum::<f32>()
                .round() as i32
        } else {
            cols.iter()
                .take(target as usize)
                .map(|col| col.width)
                .sum::<f32>()
                .round() as i32
        };
        if self.reorder_to != target || self.reorder_line != line {
            self.reorder_to = target;
            self.reorder_line = line;
            self.touch();
        }
    }

    pub fn end_col_reorder(&mut self) {
        let from = self.reorder_from;
        let to = self.reorder_to;
        if from >= 0 && to >= 0 && from != to {
            self.state.move_column(from as usize, to as usize);
        }
        self.reorder_from = -1;
        self.reorder_to = -1;
        self.reorder_line = -1;
        self.sync();
    }

    pub fn cancel_col_reorder(&mut self) {
        if self.reorder_from >= 0 {
            self.reorder_from = -1;
            self.reorder_to = -1;
            self.reorder_line = -1;
            self.touch();
        }
    }

    pub fn reorder_line_x(&self) -> i32 {
        self.reorder_line
    }

    pub fn reorder_active(&self) -> bool {
        self.reorder_from >= 0
    }

    pub fn fit_column(&mut self, key: &str) {
        let table = &self.state.table;
        let mut widest = state_table::cell_padding() * 2.0 + column_header_width(key);
        for cells in table.cells.iter() {
            let width = match key {
                "name" => {
                    26.0 + 9.0
                        + text_width(&cells.name, 13.5)
                        + 6.0
                        + text_width(&cells.owner, 12.0)
                }
                "status" => 13.0 + 6.0 + text_width(&cells.status_text, 12.5),
                "updated" => text_width(&cells.updated, 12.5),
                "description" => cells
                    .description
                    .as_ref()
                    .map(|text| text_width(text, 13.0))
                    .unwrap_or(0.0),
                "homepage" => cells
                    .homepage
                    .as_ref()
                    .map(|(label, _)| text_width(label, 13.0))
                    .unwrap_or(0.0),
                _ => 0.0,
            };
            widest = widest.max(width);
        }
        let max = state_table::max_width(key);
        self.state.set_column_width(key, widest.min(max));
        self.sync();
    }

    pub fn column_key_at(&self, index: i32) -> Option<String> {
        usize::try_from(index).ok().and_then(|index| {
            self.state
                .columns()
                .get(index)
                .map(|column| column.key.clone())
        })
    }

    pub fn fit_column_at(&mut self, index: i32) {
        if let Some(key) = self.column_key_at(index) {
            self.fit_column(&key);
        }
    }

    // ---- 详情栏拖拽 ----

    pub fn begin_details_drag(&mut self, x: f32) {
        self.state.begin_details_drag(x);
    }

    pub fn drag_details(&mut self, x: f32) {
        self.state.drag_details(x);
        self.details_width = self.state.settings.value.details_width.round() as i32;
    }

    pub fn end_details_drag(&mut self) {
        self.state.end_details_drag();
        self.sync();
    }

    pub fn reset_details_width(&mut self) {
        self.state.reset_details_width();
        self.sync();
    }

    // ---- 键盘 ----

    pub fn key_consumed(&self) -> bool {
        self.key_consumed
    }

    pub fn handle_key(
        &mut self,
        physical: Option<PhysicalKey>,
        modifiers: KeyModifiers,
        pressed: bool,
        repeat: Option<bool>,
    ) {
        self.key_consumed = false;
        if !pressed || repeat == Some(true) {
            return;
        }
        if physical == Some(PhysicalKey::Escape)
            && (self.link_menu.is_some() || self.state.table_menu.is_some())
            && self.link_menu.take().is_some()
        {
            self.touch();
            self.key_consumed = true;
            return;
        }
        let Some(name) = key_name(physical) else {
            return;
        };
        let mods = KeyMods {
            control: modifiers.control || modifiers.meta,
            shift: modifiers.shift,
            alt: modifiers.alt,
        };
        let typing = self.typing();
        let before_query = self.state.query.clone();
        let handled = self.state.handle_key(name, mods, typing);
        if handled {
            if self.state.query != before_query {
                let query = self.state.query.clone();
                if self.search.read(|value| value != query) {
                    let _ = self.search.set_text(&query);
                }
                self.scroll_y = 0;
                self.scroll_x = 0;
            }
            self.drain_effects_for_state();
            self.sync();
        }
        self.key_consumed = handled;
    }

    pub fn refresh(&mut self) {
        self.touch();
    }

    pub fn dismiss_toast(&mut self) {
        if self.state.toast.take().is_some() {
            self.touch();
        }
    }

    pub fn toast_error(&mut self, text: String) {
        self.state.push_toast(ToastKind::Error, text);
        self.sync();
    }

    pub fn request_scroll_to_detail(&mut self) {
        let index = self
            .state
            .detail_id
            .and_then(|id| {
                self.state.view.iter().position(|&row| {
                    self.state
                        .repos
                        .get(row as usize)
                        .is_some_and(|r| r.id == id)
                })
            })
            .map(|index| index.min(self.state.view.len().saturating_sub(1)) / 12 * 12);
        if let Some(index) = index {
            self.state.pending_scroll_to_row = Some(index);
        }
    }

    pub fn toggle_theme(&mut self) {
        let next = if self.dark {
            ThemePref::Light
        } else {
            ThemePref::Dark
        };
        self.set_theme_pref(next);
    }

    pub fn set_hover_row(&mut self, id: u64, hovered: bool) {
        let next = if hovered {
            Some(id)
        } else if self.hover_row == Some(id) {
            None
        } else {
            self.hover_row
        };
        if next != self.hover_row {
            self.hover_row = next;
            self.touch();
        }
    }

    pub fn has_menu(&self) -> bool {
        self.state.table_menu.is_some()
    }

    pub fn menu_heading_text(&self) -> String {
        self.state
            .table_menu
            .as_ref()
            .map(|menu| menu.heading.clone())
            .unwrap_or_default()
    }

    pub fn menu_rows(&self, sub: bool) -> Vec<MenuRow> {
        let Some(menu) = self.state.table_menu.as_ref() else {
            return Vec::new();
        };
        let source: Vec<&TableMenuItem> = if sub {
            menu.open_sub
                .and_then(|index| menu.items.get(index))
                .map(|item| item.children.iter().collect())
                .unwrap_or_default()
        } else {
            menu.items.iter().collect()
        };
        source
            .into_iter()
            .enumerate()
            .map(|(index, item)| {
                let view = Self::item_view(item);
                let key = format!(
                    "{}:{}:{}:{}:{}:{}:{}",
                    if sub { "s" } else { "m" },
                    index,
                    view.label,
                    view.checked,
                    view.disabled,
                    view.icon,
                    view.has_children
                );
                MenuRow {
                    index,
                    key,
                    item: view,
                }
            })
            .collect()
    }

    pub fn menu_has_sub(&self) -> bool {
        self.state
            .table_menu
            .as_ref()
            .is_some_and(|menu| menu.open_sub.is_some())
    }

    fn menu_size(&self) -> (i32, i32) {
        let Some(menu) = self.state.table_menu.as_ref() else {
            return (248, 40);
        };
        let mut h = 12 + 28;
        for item in &menu.items {
            h += if item.separator { 9 } else { 30 };
        }
        (248, h)
    }

    pub fn menu_panel_height(&self) -> i32 {
        self.menu_size().1.max(40)
    }

    pub fn menu_sub_panel_height(&self) -> i32 {
        let Some(menu) = self.state.table_menu.as_ref() else {
            return 40;
        };
        let mut h = 12;
        if let Some(item) = menu.open_sub.and_then(|index| menu.items.get(index)) {
            for child in &item.children {
                h += if child.separator { 9 } else { 30 };
            }
        }
        h.max(40)
    }

    pub fn menu_position(&self) -> (i32, i32) {
        let Some(menu) = self.state.table_menu.as_ref() else {
            return (8, 8);
        };
        let (w, h) = self.menu_size();
        let x = (menu.position.0.round() as i32).clamp(8, (self.viewport_width - w - 8).max(8));
        let y = (menu.position.1.round() as i32).clamp(8, (self.viewport_height - h - 8).max(8));
        (x, y)
    }

    pub fn menu_sub_position(&self) -> (i32, i32) {
        let (x, y) = self.menu_position();
        let Some(menu) = self.state.table_menu.as_ref() else {
            return (x, y);
        };
        let mut offset = 34;
        if let Some(open) = menu.open_sub {
            for item in menu.items.iter().take(open) {
                offset += if item.separator { 9 } else { 30 };
            }
        }
        let (w, _) = self.menu_size();
        let sub_w = 236;
        let sub_h = self.menu_sub_panel_height();
        let sub_x = (x + w + 4).min((self.viewport_width - sub_w - 8).max(8));
        let sub_y = (y + offset).min((self.viewport_height - sub_h - 8).max(8));
        (sub_x.max(8), sub_y.max(8))
    }

    pub fn token_menu_height(&self) -> i32 {
        let tokens = self.state.vault.tokens.len() as i32;
        let rows = if tokens == 0 { 30 } else { tokens * 32 };
        12 + 22 + rows + 1 + 32
    }

    pub fn token_menu_y(&self) -> i32 {
        let height = self.token_menu_height();
        (self.viewport_height - 31 - 8 - height).max(8)
    }

    pub fn link_items(&self) -> Vec<LinkMenuItem> {
        self.link_menu
            .as_ref()
            .map(|menu| menu.items.clone())
            .unwrap_or_default()
    }

    pub fn link_entries(&self) -> Vec<(i32, LinkMenuItem)> {
        self.link_menu
            .as_ref()
            .map(|menu| {
                menu.items
                    .iter()
                    .enumerate()
                    .map(|(index, item)| (index as i32, item.clone()))
                    .collect()
            })
            .unwrap_or_default()
    }

    pub fn link_panel_height(&self) -> i32 {
        self.link_menu
            .as_ref()
            .map(|menu| {
                let mut h = 12;
                for item in &menu.items {
                    h += if item.separator { 9 } else { 30 };
                }
                h.max(40)
            })
            .unwrap_or(40)
    }

    pub fn link_position(&self) -> (i32, i32) {
        let Some(menu) = self.link_menu.as_ref() else {
            return (8, 8);
        };
        let h = self.link_panel_height();
        let x = menu.x.clamp(8, (self.viewport_width - 236 - 8).max(8));
        let y = menu.y.clamp(8, (self.viewport_height - h - 8).max(8));
        (x, y)
    }

    pub fn link_is_skin(&self) -> bool {
        matches!(
            self.link_menu.as_ref().map(|menu| menu.mode),
            Some(LinkMenuMode::Skin)
        )
    }

    pub fn dialog_title(&self) -> String {
        self.dialog().map(|d| d.title).unwrap_or_default()
    }

    pub fn dialog_body(&self) -> String {
        self.dialog().map(|d| d.body).unwrap_or_default()
    }

    pub fn dialog_confirm(&self) -> String {
        self.dialog().map(|d| d.confirm).unwrap_or_default()
    }

    pub fn dialog_danger(&self) -> bool {
        self.dialog().map(|d| d.danger).unwrap_or(false)
    }

    pub fn detail_status_code(&self) -> i32 {
        crate::ui::widgets::status_code(self.detail_status_kind())
    }

    pub fn toast_code(&self) -> i32 {
        match self.state.toast.as_ref().map(|toast| toast.kind) {
            Some(ToastKind::Success) => 1,
            Some(ToastKind::Error) => 2,
            _ => 0,
        }
    }

    pub fn toast_icon(&self) -> i32 {
        match self.state.toast.as_ref().map(|toast| toast.kind) {
            Some(ToastKind::Info) => crate::icons::ICON_INFO,
            Some(ToastKind::Success) => crate::icons::ICON_CIRCLE_CHECK,
            Some(ToastKind::Error) => crate::icons::ICON_CIRCLE_X,
            None => crate::icons::ICON_INFO,
        }
    }

    pub fn toast_color(&self) -> ColorToken {
        match self.state.toast.as_ref().map(|toast| toast.kind) {
            Some(ToastKind::Success) => {
                if self.flat {
                    theme::INK
                } else {
                    theme::JADE
                }
            }
            Some(ToastKind::Error) => {
                if self.flat {
                    theme::INK
                } else {
                    theme::EMBER
                }
            }
            _ => theme::INK,
        }
    }

    pub fn toast_text(&self) -> String {
        self.state
            .toast
            .as_ref()
            .map(|toast| toast.text.clone())
            .unwrap_or_default()
    }

    pub fn toast_height(&self) -> i32 {
        let text = self
            .state
            .toast
            .as_ref()
            .map(|toast| toast.text.as_str())
            .unwrap_or("");
        let mut lines = 0i32;
        let mut any_line = false;
        for line in text.lines().chain(text.is_empty().then_some("")) {
            any_line = true;
            let mut width = 0.0f32;
            for ch in line.chars() {
                width += if ch.is_ascii() { 6.5 } else { 13.0 };
            }
            lines += (width / 304.0).ceil().max(1.0) as i32;
        }
        let _ = any_line;
        (24 + lines.max(1) * 19).clamp(42, 140)
    }

    pub fn toast_position(&self) -> (i32, i32) {
        let h = self.toast_height();
        (
            (self.viewport_width - 360 - 20).max(8),
            (self.viewport_height - 31 - 12 - h).max(8),
        )
    }

    pub fn wants_focus_search(&self) -> bool {
        self.pending_focus_search
    }

    pub fn clear_focus_search(&mut self) {
        self.pending_focus_search = false;
    }

    // ---- Effects 与节流 tick ----

    fn drain_effects_for_state(&mut self) {
        let effects = self.state.take_effects();
        self.apply_effects(effects);
    }

    fn drain_effects(&mut self) {
        self.drain_effects_for_state();
    }

    fn apply_effects(&mut self, effects: Vec<Effect>) {
        for effect in effects {
            match effect {
                Effect::OpenUrl(url) => {
                    let browser = self.state.settings.value.open_browser.clone();
                    platform::open_url(&url, browser.as_deref());
                }
                Effect::CopyText(text) => {
                    platform::copy_text(&text);
                }
                Effect::FocusSearch => {
                    self.pending_focus_search = true;
                }
                Effect::FitColumn(key) => {
                    self.fit_column(&key);
                }
            }
        }
    }

    pub fn tick_pending(&mut self) {
        self.tick_pump();
    }

    fn tick_pump(&mut self) {
        let mut changed = self.state.pump_events();
        let now = Instant::now();
        if self.state.expire_toast(now) {
            self.toast_expired = true;
            changed = true;
        }
        let effects = self.state.take_effects();
        if !effects.is_empty() {
            self.apply_effects(effects);
            changed = true;
        }
        if changed {
            self.sync();
        }
    }

    pub fn save_window_now(&mut self, tracker: &WindowTracker) {
        if let Some(bounds) = tracker.poll_bounds() {
            self.state.set_window_bounds(bounds);
        }
        self.state.save_settings();
    }

    pub fn tick(&mut self, tracker: &WindowTracker) {
        self.tick_pump();
        let now = Instant::now();
        if let Some(bounds) = tracker.poll_bounds() {
            self.pending_bounds = Some(bounds);
            self.save_deadline = Some(now + Duration::from_millis(400));
        }
        if let Some(deadline) = self.save_deadline
            && now >= deadline
        {
            if let Some(bounds) = self.pending_bounds.take() {
                self.state.set_window_bounds(bounds);
                self.state.save_settings();
            }
            self.save_deadline = None;
        }
        if self.state.theme() == ThemePref::System {
            let dark = platform::system_dark();
            if dark != self.last_system_dark {
                self.last_system_dark = dark;
                self.sync();
                self.queue_theme();
            }
        }
    }

    pub fn pending_scroll_row(&self) -> Option<usize> {
        self.state.pending_scroll_to_row
    }

    pub fn clear_scroll_row(&mut self) {
        self.state.pending_scroll_to_row = None;
    }
}

fn title_sizes(skin: &gfs_skin::ResolvedSkin, font_scale: i32) -> (i32, i32, i32, i32) {
    let dot = matches!(skin.motif.number_style, gfs_skin::NumberStyle::DotMatrix);
    let glass = skin.materials.glass_effect;
    let page = fs(
        font_scale,
        if dot {
            26.0
        } else if glass {
            28.0
        } else {
            20.0
        },
    );
    let detail = fs(font_scale, if glass || dot { 18.0 } else { 16.0 });
    let dialog = fs(font_scale, if glass || dot { 20.0 } else { 16.0 });
    let empty = fs(
        font_scale,
        if dot {
            22.0
        } else if glass {
            20.0
        } else {
            14.5
        },
    );
    (page, detail, dialog, empty)
}

fn text_width(text: &str, size: f32) -> f32 {
    let mut width = 0.0;
    for ch in text.chars() {
        width += if ch.is_ascii_punctuation() {
            size * 0.45
        } else if ch.is_ascii() {
            size * 0.56
        } else {
            size * 1.0
        };
    }
    width
}

fn column_header_width(key: &str) -> f32 {
    let label = state_table::column_label(key);
    let mut width = text_width(label, 12.0);
    if state_table::sort_key_for(key).is_some() {
        width += 15.0;
    }
    width.max(24.0)
}

fn key_name(physical: Option<PhysicalKey>) -> Option<&'static str> {
    Some(match physical? {
        PhysicalKey::Escape => "escape",
        PhysicalKey::KeyF => "f",
        PhysicalKey::KeyB => "b",
        PhysicalKey::Digit1 | PhysicalKey::Numpad1 => "1",
        PhysicalKey::Digit2 | PhysicalKey::Numpad2 => "2",
        PhysicalKey::Digit3 | PhysicalKey::Numpad3 => "3",
        PhysicalKey::KeyA => "a",
        PhysicalKey::KeyC => "c",
        PhysicalKey::Slash => "/",
        PhysicalKey::Space => "space",
        PhysicalKey::ArrowUp => "up",
        PhysicalKey::ArrowDown => "down",
        PhysicalKey::Home => "home",
        PhysicalKey::End => "end",
        PhysicalKey::PageUp => "pageup",
        PhysicalKey::PageDown => "pagedown",
        _ => return None,
    })
}

// 让编译器确认 gfs_state 的排序结构在本端被使用。
const _: fn(SortOrder) = |_| {};

/// 主定时器：每 50ms 唤醒一帧，驱动事件泵与窗口状态同步。
#[timer(every = 50)]
pub fn app_tick(app: model!(MiruiApp)) {
    app.tick_pending();
}

/// 每帧系统：拉取运行时事件、过期 Toast、防抖保存窗口几何、同步系统明暗并派发焦点/主题/滚动命令。
#[system]
pub fn app_sync_system(
    app: model!(MiruiApp),
    tracker: res!(WindowTracker),
    ids: res!(mirui::ui::IdMap),
    commands: commands!(),
) {
    app.tick(&tracker);
    if let Some(theme) = app.pending_theme() {
        commands.set_theme(theme);
        app.clear_pending_theme();
    }
    if app.wants_focus_search() {
        if let Some(entity) = ids.get("toolbar-search") {
            commands.focus(entity);
        }
        app.clear_focus_search();
    }
    if let Some(index) = app.pending_scroll_row() {
        if let Some(entity) = ids.get("table-scroll") {
            commands.scroll_to(
                entity,
                ScrollOffset {
                    x: Fixed::ZERO,
                    y: Fixed::from_int(index as i32 * ROW_HEIGHT),
                },
            );
        }
        app.clear_scroll_row();
    }
}

/// 应用级键盘快捷键：输入框聚焦时仅放行非文本编辑快捷键。
#[event]
pub fn app_quit(app: model!(MiruiApp), tracker: res!(WindowTracker)) {
    app.save_window_now(&tracker);
}

#[event]
pub fn app_key(
    input: event!(Key),
    app: model!(MiruiApp),
    ids: res!(IdMap),
    commands: commands!(),
) -> bool {
    let modifiers = input.modifiers.unwrap_or_default();
    app.handle_key(input.physical, modifiers, input.pressed, input.repeat);
    if app.wants_focus_search() {
        if let Some(entity) = ids.get("toolbar-search") {
            commands.focus(entity);
        }
        app.clear_focus_search();
    }
    if let Some(theme) = app.pending_theme() {
        commands.set_theme(theme);
        app.clear_pending_theme();
    }
    app.key_consumed()
}

/// 行/单元格右键：打开状态机的表头或行菜单。
#[event]
pub fn row_pointer_down(
    input: event!(PointerDown),
    app: model!(MiruiApp),
    row: usize,
    column_index: i32,
) -> bool {
    if input.button != PointerButton::Secondary {
        return false;
    }
    let column = if column_index >= 0 {
        app.column_key_at(column_index)
    } else {
        None
    };
    app.open_row_menu(row, column, input.x.to_f32(), input.y.to_f32());
    true
}

#[event]
pub fn header_pointer_down(input: event!(PointerDown), app: model!(MiruiApp), index: i32) -> bool {
    if input.button != PointerButton::Secondary {
        return false;
    }
    if let Some(key) = app.column_key_at(index) {
        app.open_header_menu(&key, input.x.to_f32(), input.y.to_f32());
        true
    } else {
        false
    }
}

#[event]
pub fn menu_hover_event(
    input: event!(HoverChanged),
    app: model!(MiruiApp),
    index: usize,
    sub: bool,
) {
    if input.hovered {
        app.set_menu_hover(index, sub);
    }
}

#[event]
pub fn link_hover_event(input: event!(HoverChanged), app: model!(MiruiApp), index: i32) {
    app.set_link_hover(index, input.hovered);
}

#[event]
pub fn token_field_resized(input: event!(SizeChanged), app: model!(MiruiApp), which: i32) {
    app.on_token_field_resized(which, input.new.width.to_f32());
}

#[event]
pub fn token_hover_event(input: event!(HoverChanged), app: model!(MiruiApp), index: i32) {
    app.set_token_hover(index, input.hovered);
}

#[event]
pub fn menu_click_event(app: model!(MiruiApp), index: usize, sub: bool) {
    app.menu_click(index, sub);
}

#[event]
pub fn header_tap(app: model!(MiruiApp), index: i32) {
    if let Some(key) = app.column_key_at(index)
        && let Some(sort_key) = state_table::sort_key_for(&key)
    {
        app.toggle_sort(sort_key);
    }
}

#[event]
pub fn header_drag_start(input: event!(DragStart), app: model!(MiruiApp), index: i32, width: i32) {
    if let Some(key) = app.column_key_at(index) {
        app.begin_column_drag(key, index, input.x.to_f32(), width);
    }
}

#[event]
pub fn header_drag_move(input: event!(DragMove), app: model!(MiruiApp)) {
    app.drag_column_to(input.x.to_f32());
}

#[event]
pub fn header_drag_end(input: event!(DragEnd), app: model!(MiruiApp)) {
    let _ = input;
    app.end_column_drag();
}

#[event]
pub fn header_drag_cancel(input: event!(DragCancel), app: model!(MiruiApp)) {
    let _ = input;
    app.end_column_drag();
}

#[event]
pub fn header_fit(app: model!(MiruiApp), index: i32) {
    app.fit_column_at(index);
}

#[event]
pub fn header_reorder_start(
    input: event!(DragStart),
    app: model!(MiruiApp),
    index: i32,
    movable: bool,
) {
    app.begin_col_reorder(index, input.x.to_f32(), movable);
}

#[event]
pub fn header_reorder_move(input: event!(DragMove), app: model!(MiruiApp)) {
    app.drag_col_reorder(input.x.to_f32());
}

#[event]
pub fn header_reorder_end(input: event!(DragEnd), app: model!(MiruiApp)) {
    let _ = input;
    app.end_col_reorder();
}

#[event]
pub fn header_reorder_cancel(input: event!(DragCancel), app: model!(MiruiApp)) {
    let _ = input;
    app.cancel_col_reorder();
}

#[event]
pub fn select_all_toggle(app: model!(MiruiApp)) {
    let checked = !app.all_visible_selected();
    app.select_all_visible(checked);
}

#[event]
pub fn details_drag_start(input: event!(DragStart), app: model!(MiruiApp)) {
    app.begin_details_drag(input.x.to_f32());
}

#[event]
pub fn details_drag_move(input: event!(DragMove), app: model!(MiruiApp)) {
    app.drag_details(input.x.to_f32());
}

#[event]
pub fn details_drag_end(input: event!(DragEnd), app: model!(MiruiApp)) {
    let _ = input;
    app.end_details_drag();
}

#[event]
pub fn details_drag_cancel(input: event!(DragCancel), app: model!(MiruiApp)) {
    let _ = input;
    app.end_details_drag();
}

#[event]
pub fn row_select_event(app: model!(MiruiApp), id: u64) {
    app.select_row(id);
}

#[event]
pub fn row_hover_event(input: event!(HoverChanged), app: model!(MiruiApp), id: u64) {
    app.set_hover_row(id, input.hovered);
}

#[event]
pub fn toggle_sync_event(
    input: event!(mirui::ui::widgets::checkbox::Toggled),
    app: model!(MiruiApp),
    id: u64,
    fork: bool,
) {
    if fork {
        app.toggle_sync(id, input.now);
    } else {
        app.refresh();
    }
}

#[event]
pub fn select_all_event(
    input: event!(mirui::ui::widgets::checkbox::Toggled),
    app: model!(MiruiApp),
) {
    app.select_all_visible(input.now);
}

#[event]
pub fn header_hover_event(input: event!(HoverChanged), app: model!(MiruiApp), index: i32) {
    if input.hovered {
        app.set_hover_edge(index);
    } else if app.hover_edge() == index {
        app.set_hover_edge(-1);
    }
}

pub fn menu_action_label(action: &TableMenuAction) -> &'static str {
    match action {
        TableMenuAction::ShowDetail(_) => "查看详情",
        TableMenuAction::OpenUrl(_) => "打开",
        TableMenuAction::Copy(_) => "复制",
        TableMenuAction::Check(_) => "检查",
        TableMenuAction::ToggleSync { .. } => "同步选择",
        TableMenuAction::Sync(_) => "同步",
        TableMenuAction::SelectAll(_) => "全选",
        TableMenuAction::Sort { .. } => "排序",
        TableMenuAction::ToggleColumn(_) => "列",
        TableMenuAction::FitColumn(_) => "自适应",
        TableMenuAction::SetAutoWidth(_) => "自动宽度",
        TableMenuAction::ToggleFullWidth => "全宽",
        TableMenuAction::ResetColumns => "重置列",
    }
}
