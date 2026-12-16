use std::time::{Duration, Instant};

use async_channel::Receiver;
use eframe::egui;
use gfs_runtime::{AppEvent, AppRuntime};
use gfs_settings::{Page, SavedWindow, SettingsStore, ThemePref};
use gfs_vault::Vault;

use crate::{
    fonts,
    icons::{IconCache, MotionRegistry},
    platform,
    state::{AppState, Effect, KeyMods, ToastKind},
    theme::{self, Palette, ThemeState},
    ui::{nav, repo_page, settings_page, statusbar, titlebar, tokens_page},
    ui_state::{UiState, search_id, token_name_id, token_value_id},
};

#[allow(dead_code)]
pub struct ForkSyncEguiApp {
    pub state: AppState,
    pub ui_state: UiState,
    pub theme: ThemeState,
    pub icons: IconCache,
    pub motion: MotionRegistry,
    pub hwnd: Option<isize>,
    pub system_dark: bool,
    pub reduce_motion: bool,
    pub fonts: fonts::FontReport,
    pub japanese_fonts_loaded: bool,
    pub last_dwm_dark: bool,
    pub stats: crate::bench::Stats,
}

impl ForkSyncEguiApp {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        settings: SettingsStore,
        vault: Vault,
        vault_store: gfs_vault::VaultStore,
        runtime: AppRuntime,
        rx: Receiver<AppEvent>,
        theme_override: Option<ThemePref>,
        mica_requested: bool,
        font_scale: f32,
        settings_warning: Option<String>,
        vault_warning: Option<String>,
        started: Instant,
    ) -> Self {
        let font_report = fonts::install(&cc.egui_ctx);
        let system_dark = system_is_dark(&cc.egui_ctx);
        let dark = resolve_dark(theme_override.unwrap_or(settings.value.theme), system_dark);
        let theme = ThemeState::new(dark, font_scale);
        theme.apply(&cc.egui_ctx);
        let hwnd = platform::hwnd(cc);
        if let Some(hwnd) = hwnd {
            platform::configure_window(hwnd, dark, mica_requested);
        }
        let reduce_motion = platform::reduce_motion();
        let args: Vec<String> = std::env::args().collect();
        let page = args
            .iter()
            .position(|arg| arg == "--page")
            .and_then(|index| args.get(index + 1))
            .map(|value| match value.as_str() {
                "tokens" => Page::Tokens,
                "settings" => Page::Settings,
                _ => Page::Repos,
            })
            .unwrap_or(settings.value.start_page);
        let mut state = AppState::new(settings, vault, vault_store, runtime, rx, page);
        state.set_theme_override(theme_override);
        state.set_viewport_width(1180.);
        if let Some(warning) = settings_warning {
            state.push_toast(ToastKind::Error, warning);
        }
        if let Some(warning) = vault_warning {
            state.push_toast(ToastKind::Error, warning);
        }
        if state.fixture && std::env::var_os("GFS_NO_FIXTURE").is_none() {
            state.install_fixture();
        } else if state.active_token().is_some() {
            state.load_repos();
        }
        let mut motion = MotionRegistry::default();
        motion.set_still(reduce_motion);
        let stats = crate::bench::Stats::new(started);
        let mut ui_state = UiState::new(page);
        ui_state.window_bounds = state.settings.value.window;
        Self {
            state,
            ui_state,
            theme,
            icons: IconCache::default(),
            motion,
            hwnd,
            system_dark,
            reduce_motion,
            fonts: font_report,
            japanese_fonts_loaded: false,
            last_dwm_dark: dark,
            stats,
        }
    }

    fn background(&self) -> egui::Color32 {
        // 与 GPUI 的窗口表面一致：主题底色始终不透明，标题栏和导航
        // 都直接叠在这层底色上。
        self.theme.palette.background.to_color32()
    }

    pub fn palette(&self) -> Palette {
        self.theme.palette
    }

    pub fn scale(&self) -> f32 {
        self.theme.scale
    }

    fn sync_system_theme(&mut self, ctx: &egui::Context) {
        self.system_dark = system_is_dark(ctx);
        if self.state.theme() == ThemePref::System
            && self.ui_state.theme_check.elapsed() > Duration::from_millis(250)
        {
            self.ui_state.theme_check = Instant::now();
            let dark = self.system_dark;
            if dark != self.theme.dark {
                self.apply_theme(ctx, dark);
            }
        }
        if (self.state.settings.value.font_scale - self.theme.scale).abs() > 0.001 {
            self.apply_theme(ctx, self.theme.dark);
        }
    }

    pub fn apply_theme(&mut self, ctx: &egui::Context, dark: bool) {
        self.theme = ThemeState::new(dark, self.state.settings.value.font_scale);
        self.theme.apply(ctx);
        self.motion.set_still(self.reduce_motion);
        if let Some(hwnd) = self.hwnd
            && self.last_dwm_dark != dark
        {
            platform::update_dark_mode(hwnd, dark);
            self.last_dwm_dark = dark;
        }
        ctx.request_repaint();
    }

    pub fn toggle_theme(&mut self, ctx: &egui::Context) {
        let next = if self.state.theme() == ThemePref::Dark {
            ThemePref::Light
        } else {
            ThemePref::Dark
        };
        self.state.set_theme(next);
        self.apply_theme(ctx, resolve_dark(next, self.system_dark));
    }

    fn handle_window_resize(&self, ctx: &egui::Context) {
        let rect = self.ui_state.viewport_rect;
        let Some(pos) = ctx.input(|input| input.pointer.hover_pos()) else {
            return;
        };
        let Some(direction) = platform::resize_edge(pos, rect, 6.) else {
            return;
        };
        let cursor = match direction {
            egui::ResizeDirection::North => egui::CursorIcon::ResizeNorth,
            egui::ResizeDirection::South => egui::CursorIcon::ResizeSouth,
            egui::ResizeDirection::East => egui::CursorIcon::ResizeEast,
            egui::ResizeDirection::West => egui::CursorIcon::ResizeWest,
            egui::ResizeDirection::NorthEast => egui::CursorIcon::ResizeNorthEast,
            egui::ResizeDirection::NorthWest => egui::CursorIcon::ResizeNorthWest,
            egui::ResizeDirection::SouthEast => egui::CursorIcon::ResizeSouthEast,
            egui::ResizeDirection::SouthWest => egui::CursorIcon::ResizeSouthWest,
        };
        ctx.set_cursor_icon(cursor);
        if ctx.input(|input| input.pointer.primary_pressed()) {
            ctx.send_viewport_cmd(egui::ViewportCommand::BeginResize(direction));
        }
    }

    fn handle_keys(&mut self, ctx: &egui::Context) {
        let typing = ctx.memory(|memory| {
            memory.has_focus(search_id())
                || memory.has_focus(token_name_id())
                || memory.has_focus(token_value_id())
        });
        if ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
            self.state.handle_key("escape", KeyMods::default(), typing);
        }
        let ctrl = egui::Modifiers {
            ctrl: true,
            ..Default::default()
        };
        let ctrl_shift = egui::Modifiers {
            ctrl: true,
            shift: true,
            ..Default::default()
        };
        if ctx.input_mut(|input| input.consume_key(ctrl, egui::Key::F)) {
            self.state.handle_key(
                "f",
                KeyMods {
                    control: true,
                    ..Default::default()
                },
                typing,
            );
        }
        if ctx.input_mut(|input| input.consume_key(ctrl, egui::Key::B)) {
            self.state.handle_key(
                "b",
                KeyMods {
                    control: true,
                    ..Default::default()
                },
                typing,
            );
        }
        for (key, name) in [
            (egui::Key::Num1, "1"),
            (egui::Key::Num2, "2"),
            (egui::Key::Num3, "3"),
        ] {
            if ctx.input_mut(|input| input.consume_key(ctrl, key)) {
                self.state.handle_key(
                    name,
                    KeyMods {
                        control: true,
                        ..Default::default()
                    },
                    typing,
                );
            }
        }
        if !typing {
            if ctx.input_mut(|input| input.consume_key(ctrl, egui::Key::A)) {
                self.state.handle_key(
                    "a",
                    KeyMods {
                        control: true,
                        ..Default::default()
                    },
                    false,
                );
            }
            if ctx.input_mut(|input| input.consume_key(ctrl_shift, egui::Key::C)) {
                self.state.handle_key(
                    "c",
                    KeyMods {
                        control: true,
                        shift: true,
                        ..Default::default()
                    },
                    false,
                );
            } else if ctx.input_mut(|input| input.consume_key(ctrl, egui::Key::C)) {
                self.state.handle_key(
                    "c",
                    KeyMods {
                        control: true,
                        ..Default::default()
                    },
                    false,
                );
            }
            if ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Slash)) {
                self.state.handle_key("/", KeyMods::default(), false);
            }
            if ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Space)) {
                self.state.handle_key("space", KeyMods::default(), false);
            }
        }
        if !typing && self.state.page == Page::Repos && self.state.dialog.is_none() {
            let none = egui::Modifiers::NONE;
            for (key, name) in [
                (egui::Key::ArrowUp, "up"),
                (egui::Key::ArrowDown, "down"),
                (egui::Key::Home, "home"),
                (egui::Key::End, "end"),
                (egui::Key::PageUp, "pageup"),
                (egui::Key::PageDown, "pagedown"),
            ] {
                if ctx.input_mut(|input| input.consume_key(none, key)) {
                    self.state.handle_key(name, KeyMods::default(), false);
                }
            }
        }
        if self.ui_state.search_focus {
            self.ui_state.search_focus = false;
            ctx.memory_mut(|memory| memory.request_focus(search_id()));
        }
    }

    fn apply_effects(&mut self, ctx: &egui::Context) {
        for effect in self.state.take_effects() {
            match effect {
                Effect::OpenUrl(url) => {
                    ctx.open_url(egui::OpenUrl::new_tab(url));
                }
                Effect::CopyText(text) => {
                    ctx.copy_text(text);
                }
                Effect::FocusSearch => {
                    ctx.memory_mut(|memory| memory.request_focus(search_id()));
                }
                Effect::FitColumn(key) => {
                    self.fit_column(ctx, &key);
                }
            }
        }
    }

    pub fn fit_column(&mut self, ctx: &egui::Context, key: &str) {
        let Some(column) = self
            .state
            .columns()
            .into_iter()
            .find(|column| column.key == key)
        else {
            return;
        };
        let mut width = crate::fonts::text_width(
            ctx,
            crate::state_table::column_label(key),
            theme::sans_font(self.scale() * 12.),
        );
        if crate::state_table::sort_key_for(key).is_some() {
            width += 14.;
        }
        let summary = match key {
            "name" => Some(self.state.table.name_summary.clone()),
            "status" => Some(self.state.table.behind_summary.clone()),
            "updated" => Some(self.state.table.updated_summary.clone()),
            _ => None,
        };
        if let Some(summary) = summary {
            width = width.max(crate::fonts::text_width(
                ctx,
                &summary,
                theme::display_font(self.scale() * 15.),
            ));
        }
        let mut widest: f32 = 0.;
        for cells in self.state.table.cells.iter() {
            let cell = match key {
                "name" => {
                    let name = crate::fonts::text_width(
                        ctx,
                        &cells.name,
                        theme::sans_font(self.scale() * 13.),
                    );
                    let owner = crate::fonts::text_width(
                        ctx,
                        &cells.owner,
                        theme::sans_font(self.scale() * 12.),
                    );
                    16. + 8. + name + 6. + owner
                }
                "status" => {
                    7. + 7.
                        + crate::fonts::text_width(
                            ctx,
                            &cells.status_text,
                            theme::sans_font(self.scale() * 12.),
                        )
                }
                "updated" => crate::fonts::text_width(
                    ctx,
                    &cells.updated,
                    theme::sans_font(self.scale() * 12.),
                ),
                "description" => crate::fonts::text_width(
                    ctx,
                    cells.description.as_deref().unwrap_or("—"),
                    theme::sans_font(self.scale() * 12.),
                ),
                "homepage" => crate::fonts::text_width(
                    ctx,
                    cells
                        .homepage
                        .as_ref()
                        .map(|(label, _)| &**label)
                        .unwrap_or("—"),
                    theme::sans_font(self.scale() * 12.),
                ),
                _ => 0.,
            };
            widest = widest.max(cell);
        }
        let ppp = ctx.pixels_per_point();
        let content = (width.max(widest) + 2.).ceil();
        let padded = (content * ppp).ceil() / ppp + 20.;
        let final_width = padded.clamp(column.min_width, column.max_width);
        self.state.set_column_width(key, final_width);
    }

    fn update_window_bounds(&mut self, ctx: &egui::Context) {
        let Some(outer) = ctx.input(|input| input.viewport().outer_rect) else {
            return;
        };
        let maximized = ctx
            .input(|input| input.viewport().maximized)
            .unwrap_or(false);
        let mut bounds = SavedWindow {
            x: outer.left(),
            y: outer.top(),
            width: outer.width(),
            height: outer.height(),
            maximized,
        };
        // 最大化时 outer_rect 是整屏尺寸，不能写入窗口化尺寸；
        // 只更新 maximized 标记，保留上次窗口化 bounds，避免下次启动先创建超大窗口。
        if maximized && let Some(last) = self.ui_state.window_bounds.as_ref() {
            bounds.x = last.x;
            bounds.y = last.y;
            bounds.width = last.width;
            bounds.height = last.height;
        }
        if self.ui_state.first_frame {
            self.ui_state.first_frame = false;
            self.ui_state.window_bounds = Some(bounds);
            self.state.set_window_bounds(bounds);
            return;
        }
        let changed = self.ui_state.window_bounds.as_ref().is_none_or(|last| {
            (last.x - bounds.x).abs() > 0.5
                || (last.y - bounds.y).abs() > 0.5
                || (last.width - bounds.width).abs() > 0.5
                || (last.height - bounds.height).abs() > 0.5
                || last.maximized != bounds.maximized
        });
        if changed {
            self.ui_state.window_bounds = Some(bounds);
            self.state.set_window_bounds(bounds);
            self.ui_state.save_at = Some(Instant::now() + Duration::from_millis(400));
        }
        if self
            .ui_state
            .save_at
            .is_some_and(|deadline| Instant::now() >= deadline)
        {
            self.ui_state.save_at = None;
            self.state.save_settings();
        }
    }

    fn maybe_load_japanese_fonts(&mut self, ctx: &egui::Context) {
        if self.japanese_fonts_loaded || std::env::var_os("GFS_NO_CJK").is_some() {
            return;
        }
        let needs = self.state.repos.iter().any(|row| {
            fonts::contains_japanese(&row.name)
                || fonts::contains_japanese(&row.owner)
                || fonts::contains_japanese(&row.description)
        }) || self
            .state
            .vault
            .tokens
            .iter()
            .any(|token| fonts::contains_japanese(&token.name));
        if needs {
            self.fonts = fonts::install_with_japanese(ctx, true);
            self.japanese_fonts_loaded = true;
            ctx.request_repaint();
        }
    }

    fn request_repaints(&self, ctx: &egui::Context) {
        if self.state.loading || self.state.checking || self.state.syncing {
            ctx.request_repaint_after(Duration::from_millis(16));
        }
        if self.ui_state.page_entering()
            || self.ui_state.nav.active()
            || self.ui_state.details.active()
            || self.motion.active()
        {
            ctx.request_repaint();
        }
        if let Some(toast) = &self.state.toast {
            let now = Instant::now();
            if toast.deadline > now {
                ctx.request_repaint_after(toast.deadline - now);
            }
        }
    }
}

impl eframe::App for ForkSyncEguiApp {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.state.pump_events() {
            ctx.request_repaint();
        }
        self.maybe_load_japanese_fonts(ctx);
        let now = Instant::now();
        if self.state.expire_toast(now) {
            ctx.request_repaint();
        }
        self.sync_system_theme(ctx);
        self.update_window_bounds(ctx);
        self.request_repaints(ctx);
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.stats.frame();
        let rect = ui.max_rect();
        self.ui_state.viewport_rect = rect;
        self.handle_window_resize(&ctx);
        self.state.set_viewport_width(rect.width());
        self.ui_state.page_changed(self.state.page);
        self.handle_keys(&ctx);

        let painter = ui.painter();
        painter.rect_filled(rect, 0., self.background());
        if std::env::var_os("GFS_EMPTY_UI").is_some() {
            return;
        }

        let titlebar_rect =
            egui::Rect::from_min_size(rect.min, egui::vec2(rect.width(), theme::TITLEBAR_HEIGHT));
        titlebar::render(self, ui, titlebar_rect);

        let body =
            egui::Rect::from_min_max(egui::pos2(rect.left(), titlebar_rect.bottom()), rect.max);
        let nav_width = if self.state.nav_expanded {
            theme::NAV_WIDTH
        } else {
            theme::NAV_RAIL
        };
        let nav_rect = egui::Rect::from_min_size(body.min, egui::vec2(nav_width, body.height()));
        nav::render(self, ui, nav_rect);
        let content_rect =
            egui::Rect::from_min_max(egui::pos2(nav_rect.right(), body.top()), body.max);
        let statusbar_height = gfs_state::layout::status_bar_height(self.scale());
        let page_rect = egui::Rect::from_min_max(
            content_rect.min,
            egui::pos2(
                content_rect.right(),
                content_rect.bottom() - statusbar_height,
            ),
        );
        let status_rect = egui::Rect::from_min_max(
            egui::pos2(content_rect.left(), page_rect.bottom()),
            content_rect.max,
        );

        let entering = self.ui_state.page_entering();
        let alpha = if entering {
            self.ui_state.page_alpha()
        } else {
            1.
        };
        let offset = if entering {
            self.ui_state.page_offset()
        } else {
            0.
        };
        let page_palette = if alpha < 0.999 {
            self.theme.palette.faded(alpha)
        } else {
            self.theme.palette
        };
        let page_rect = page_rect.translate(egui::vec2(0., offset));
        match self.state.page {
            Page::Repos => repo_page::render(self, ui, page_rect, &page_palette),
            Page::Tokens => tokens_page::render(self, ui, page_rect, &page_palette),
            Page::Settings => settings_page::render(self, ui, page_rect, &page_palette),
        }
        if entering {
            ctx.request_repaint();
        }
        statusbar::render(self, ui, status_rect);

        // 顶层浮层：与 GPUI 顺序一致。
        crate::ui::dialogs::render(self, ui, rect);
        crate::ui::toasts::render(self, ui, rect);
        nav::render_token_menu(self, ui, rect);
        crate::ui::table_menu::render(self, ui, rect);

        self.apply_effects(&ctx);
        self.request_repaints(&ctx);
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        let color = self.theme.palette.background;
        [color.r, color.g, color.b, 1.]
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.state.save_settings();
    }
}

fn resolve_dark(preference: ThemePref, system_dark: bool) -> bool {
    match preference {
        ThemePref::Light => false,
        ThemePref::Dark => true,
        ThemePref::System => system_dark,
    }
}

fn system_is_dark(ctx: &egui::Context) -> bool {
    ctx.system_theme() == Some(egui::Theme::Dark)
}
