//! CPUI 桌面端应用：外壳、三个页面、表格/详情、覆盖层与输入映射。
//!
//! 所有业务状态来自 `gfs_state`；这里只负责绘制与把 CPUI 输入映射成状态机方法。

use std::time::{Duration, Instant};

mod overlays;

use cpui::{Color, CursorIcon, Font, Key, Rect, Response, Shortcut, Sizing, Ui};
use gfs_model::StatusFilter;
use gfs_settings::{Page, SavedWindow, ThemePref};
use gfs_state::{AppState, Effect, KeyMods, ToastKind};

use crate::fonts::Fonts;
use crate::icons::{self, Icon, WindowGlyph};
use crate::scroll::PIXELS_PER_LINE;
use crate::table::{Metrics, TableView};
use crate::theme::{self, Palette};
use crate::ui::{self, ButtonSpec, InputSpec, Tone};

const SAVE_DELAY: Duration = Duration::from_millis(400);
const ENTER_DURATION: Duration = Duration::from_millis(160);
const DETAILS_DURATION: Duration = Duration::from_millis(200);
const TOOLTIP_SHOW: Duration = Duration::from_millis(500);
const TOOLTIP_HIDE: Duration = Duration::from_millis(300);

struct TooltipState {
    text: String,
    since: Instant,
    pointer: (f32, f32),
    anchor: Option<Rect>,
    leaving: Option<Instant>,
}

pub struct ForkSyncApp {
    pub state: AppState,
    palette: Palette,
    fonts: Fonts,
    dark: bool,
    system_dark: bool,
    reduce_motion: bool,
    viewport: (f32, f32),
    table: TableView,
    enter_started: Instant,
    details_anim: f32,
    details_anim_from: f32,
    details_anim_target: f32,
    details_anim_started: Instant,
    details_anim_active: bool,
    shown_page: Page,
    focus_search: bool,
    typing: bool,
    window_configured: bool,
    save_at: Option<Instant>,
    saved_bounds: Option<SavedWindow>,
    table_pressed: bool,
    token_name: String,
    token_value: String,
    tooltip: Option<TooltipState>,
    hover_text: Option<String>,
    hover_anchor: Option<Rect>,
    pointer: Option<(f32, f32)>,
    frames: u64,
    stats_started: Instant,
    restore_maximized: bool,
    theme_scale: f32,
    appearance: Option<cpui::Appearance>,
}

impl ForkSyncApp {
    pub fn new(state: AppState, fonts: Fonts) -> Self {
        let system_dark = crate::platform::system_dark();
        let dark = resolve_dark(state.settings.value.theme, system_dark);
        let palette = Palette::build(dark);
        let metrics = Metrics {
            titlebar: theme::TITLEBAR_HEIGHT,
            status: theme::STATUS_HEIGHT,
            page_header: 32.0,
            metrics_band: theme::METRICS_HEIGHT,
            row: theme::ROW_HEIGHT,
            header: theme::HEADER_HEIGHT,
            toolbar: 48.0,
            padding: theme::PAGE_PADDING,
        };
        let details_anim = if state.settings.value.details_shown {
            state.clamp_details_width(state.settings.value.details_width)
        } else {
            0.0
        };
        let mut app = Self {
            state,
            palette,
            fonts,
            dark,
            system_dark,
            reduce_motion: crate::platform::reduce_motion(),
            viewport: (1180.0, 760.0),
            table: TableView::new(metrics),
            enter_started: Instant::now(),
            details_anim,
            details_anim_from: details_anim,
            details_anim_target: details_anim,
            details_anim_started: Instant::now(),
            details_anim_active: false,
            shown_page: Page::Repos,
            focus_search: false,
            typing: false,
            window_configured: false,
            save_at: None,
            saved_bounds: None,
            table_pressed: false,
            token_name: String::new(),
            token_value: String::new(),
            tooltip: None,
            hover_text: None,
            hover_anchor: None,
            pointer: None,
            frames: 0,
            stats_started: Instant::now(),
            restore_maximized: false,
            theme_scale: 0.0,
            appearance: None,
        };
        app.shown_page = app.state.page;
        app
    }

    pub fn restore_maximized(&mut self) {
        self.restore_maximized = true;
    }

    pub fn stats_start(&mut self, started: Instant) {
        self.stats_started = started;
    }

    fn nav_width(&self) -> f32 {
        if self.state.nav_expanded {
            theme::NAV_WIDTH
        } else {
            theme::NAV_RAIL
        }
    }

    fn details_target(&self) -> f32 {
        if self.state.settings.value.details_shown {
            self.state
                .clamp_details_width(self.state.settings.value.details_width)
        } else {
            0.0
        }
    }

    /// 详情栏宽度：开关时 200ms 过渡，拖动时立即跟手（与 GPUI/egui 一致）。
    fn details_width(&mut self) -> f32 {
        let target = self.details_target();
        if self.state.details_drag.is_some() {
            self.details_anim = target;
            self.details_anim_from = target;
            self.details_anim_target = target;
            self.details_anim_active = false;
            return target;
        }
        if (self.details_anim_target - target).abs() > 0.5 {
            self.details_anim_from = self.details_anim;
            self.details_anim_target = target;
            self.details_anim_started = Instant::now();
            self.details_anim_active = true;
        }
        if self.details_anim_active {
            if self.reduce_motion {
                self.details_anim = target;
                self.details_anim_active = false;
            } else {
                let t = (self.details_anim_started.elapsed().as_secs_f32()
                    / DETAILS_DURATION.as_secs_f32())
                .min(1.0);
                let eased = gfs_state::motion::ease_out(t);
                self.details_anim =
                    self.details_anim_from + (target - self.details_anim_from) * eased;
                if t >= 1.0 {
                    self.details_anim = target;
                    self.details_anim_active = false;
                }
            }
        }
        self.details_anim
    }

    fn sync_palette(&mut self) {
        let dark = resolve_dark(self.state.settings.value.theme, self.system_dark);
        if dark != self.dark {
            self.dark = dark;
            self.palette = Palette::build(dark);
        }
    }

    fn theme_pair(&self) -> (cpui::Theme, cpui::Theme) {
        let scale = self.state.settings.value.font_scale;
        (
            theme::cpui_theme(&Palette::build(false), scale),
            theme::cpui_theme(&Palette::build(true), scale),
        )
    }

    fn process_effects(&mut self, ui: &mut Ui<'_>) {
        for effect in self.state.take_effects() {
            match effect {
                Effect::OpenUrl(url) => crate::platform::open_url(&url),
                Effect::CopyText(text) => {
                    crate::platform::copy_text(&text);
                }
                Effect::FocusSearch => self.focus_search = true,
                Effect::FitColumn(key) => {
                    let width = self.fit_column(&key, ui);
                    self.state.set_column_width(&key, width);
                }
            }
        }
    }

    fn fit_column(&self, key: &str, ui: &Ui<'_>) -> f32 {
        let scale = self.state.settings.value.font_scale;
        let font = Font::ui(13.0 * scale);
        let mut width = 60.0f32;
        for cells in self.state.table.cells.iter().take(200) {
            let text = match key {
                "name" => format!("{} {}", cells.name, cells.owner),
                "status" => cells.status_text.to_string(),
                "updated" => cells.updated.to_string(),
                "description" => cells.description.as_deref().unwrap_or("").to_owned(),
                "homepage" => cells
                    .homepage
                    .as_ref()
                    .map(|(label, _)| label.to_string())
                    .unwrap_or_default(),
                _ => String::new(),
            };
            width = width.max(ui.font_system().measure(font, &text) + 28.0);
        }
        width.ceil().clamp(60.0, 900.0)
    }

    /// 保存窗口 bounds（400ms 防抖；最大化只记录标志）。
    fn observe_window(&mut self, ui: &Ui<'_>) {
        if !ui.window_focused() {
            return;
        }
        let maximized = ui.window_maximized();
        let Some((x, y)) = ui.window_position() else {
            return;
        };
        let (width, height) = ui.window_size();
        if self.saved_bounds.as_ref().is_none_or(|saved| {
            (saved.x - x).abs() > 0.5
                || (saved.y - y).abs() > 0.5
                || (saved.width - width).abs() > 0.5
                || (saved.height - height).abs() > 0.5
                || saved.maximized != maximized
        }) {
            self.saved_bounds = Some(SavedWindow {
                x,
                y,
                width,
                height,
                maximized,
            });
            self.state
                .set_window_bounds(self.saved_bounds.clone().unwrap());
            self.save_at = Some(Instant::now() + SAVE_DELAY);
        }
        if self
            .save_at
            .is_some_and(|deadline| Instant::now() >= deadline)
        {
            self.save_at = None;
            self.state.save_settings();
        }
    }

    fn title_bar(&mut self, ui: &mut Ui<'_>) {
        let palette = self.palette;
        let viewport = self.viewport;
        let page = self.state.page;
        let token = self
            .state
            .active_token_name()
            .unwrap_or("未选择 Token")
            .to_owned();
        let nav = self.nav_width();
        let _ = nav;
        ui.row()
            .w_fill()
            .h(theme::TITLEBAR_HEIGHT)
            .items_center()
            .pl(12)
            .pr(0)
            .gap(10)
            .drag_window()
            .children(|ui| {
                icons::paint(ui, Icon::GitFork, 24.0, palette.accent);
                ui.text("GitHub Fork 同步")
                    .text_size(14.0)
                    .text_color(palette.ink);
                ui.text(token).text_size(12.0).text_color(palette.muted);
                ui.spacer();
                if page == Page::Repos {
                    let width = (viewport.0 * 0.30).clamp(180.0, 480.0);
                    let result = ui::input(
                        ui,
                        &mut self.state.query,
                        &palette,
                        InputSpec {
                            placeholder: "搜索仓库…",
                            width: Some(width),
                            pad_left: 9.0,
                            pad_right: 7.0,
                            icon: Some(Icon::Search),
                            hint: Some("Ctrl+F"),
                            filled: false,
                        },
                    );
                    if result.changed {
                        self.state.query_changed();
                    }
                    if result.focused {
                        self.typing = true;
                    }
                    if self.focus_search {
                        ui.focus(&result.input);
                        self.focus_search = false;
                    }
                } else {
                    ui.spacer();
                }
                ui.spacer();
                // GPUI：窗口按钮行 46×32 贴顶，下面 16px 留作拖拽区；不能垂直居中。
                ui.column().h(theme::TITLEBAR_HEIGHT).children(|ui| {
                    ui.row().h(32.0).children(|ui| {
                        self.caption_button(
                            ui,
                            Icon::Contrast,
                            WindowGlyph::Minimize,
                            "主题",
                            false,
                        );
                        self.caption_button(
                            ui,
                            Icon::ArrowDown,
                            WindowGlyph::Minimize,
                            "最小化",
                            false,
                        );
                        self.caption_button(
                            ui,
                            Icon::ArrowUp,
                            WindowGlyph::Maximize,
                            "最大化",
                            false,
                        );
                        self.caption_button(ui, Icon::Trash, WindowGlyph::Close, "关闭", true);
                    });
                    ui.spacer();
                });
            });
    }

    fn caption_button(
        &mut self,
        ui: &mut Ui<'_>,
        icon: Icon,
        glyph: WindowGlyph,
        tooltip: &'static str,
        close: bool,
    ) -> Response {
        let palette = self.palette;
        let maximized = ui.window_maximized();
        let response = ui.canvas(46, 32).paint(move |p| {
            let r = p.response();
            let bg = if close {
                if r.pressed() {
                    palette.danger.alpha(0.9)
                } else if r.hovered() {
                    palette.danger
                } else {
                    palette.background.alpha(0.0)
                }
            } else if r.pressed() {
                palette.press
            } else if r.hovered() {
                palette.control_hover
            } else {
                palette.background.alpha(0.0)
            };
            let color = if close && (r.hovered() || r.pressed()) {
                palette.on_danger
            } else {
                palette.ink
            };
            if bg.a > 0.0 {
                p.rect(Rect::new(0.0, 0.0, 46.0, 32.0), bg);
            }
            if tooltip == "主题" {
                icons::draw(p, icon, Rect::new(17.0, 10.0, 12.0, 12.0), color);
            } else {
                let glyph = if glyph == WindowGlyph::Maximize && maximized {
                    WindowGlyph::Restore
                } else {
                    glyph
                };
                icons::draw_window_glyph(p, glyph, Rect::new(18.0, 11.0, 10.0, 10.0), color);
            }
            if glyph == WindowGlyph::Maximize && maximized {
                // 还原字形：两条错位方框。
                let _ = icon;
            }
        });
        self.hover_tooltip(&response, tooltip);
        if response.clicked() {
            match tooltip {
                "主题" => {
                    let next = if self.dark {
                        ThemePref::Light
                    } else {
                        ThemePref::Dark
                    };
                    self.state.set_theme(next);
                    self.sync_palette();
                    let (light, dark) = self.theme_pair();
                    ui.set_themes(light, dark);
                    ui.set_appearance(if self.dark {
                        cpui::Appearance::Dark
                    } else {
                        cpui::Appearance::Light
                    });
                }
                "最小化" => ui.minimize_window(),
                "最大化" => ui.set_window_maximized(!maximized),
                "关闭" => ui.close_window(),
                _ => {}
            }
        }
        if response.hovered() {
            ui.set_cursor(CursorIcon::Default);
        }
        response
    }

    fn hover_tooltip(&mut self, response: &Response, text: &str) {
        if response.hovered() {
            self.hover_text = Some(text.to_owned());
            self.hover_anchor = Some(response.rect());
        }
    }

    fn nav(&mut self, ui: &mut Ui<'_>, height: f32) {
        let palette = self.palette;
        let expanded = self.state.nav_expanded;
        let page = self.state.page;
        let pointer = self.pointer.map(|(x, y)| (x, y - theme::TITLEBAR_HEIGHT));
        let entries = [
            ("", Icon::Menu, None),
            ("仓库", Icon::GitFork, Some(Page::Repos)),
            ("令牌", Icon::KeyRound, Some(Page::Tokens)),
            ("设置", Icon::Settings, Some(Page::Settings)),
        ];
        let nav_width = self.nav_width();
        let token_name = self.state.active_token_name().unwrap_or("").to_owned();
        let has_token = !token_name.is_empty();
        let response = ui.canvas(nav_width, height).paint(move |p| {
            let mut y = 8.0;
            for (label, icon, target) in entries.iter() {
                let rect = Rect::new(4.0, y, nav_width - 8.0, 36.0);
                let selected = target.is_some_and(|target| target == page);
                let hovered = pointer.is_some_and(|(x, py)| {
                    x >= rect.x && x < rect.right() && py >= rect.y && py < rect.bottom()
                });
                if selected {
                    p.rounded(rect, 4.0, palette.hover_strong);
                } else if hovered {
                    p.rounded(rect, 4.0, palette.hover);
                }
                let color = if selected { palette.ink } else { palette.muted };
                let icon_x = if expanded {
                    12.0
                } else {
                    (nav_width - 14.0) / 2.0
                };
                ui::draw_icon_hover(
                    p,
                    &format!("nav:{label}"),
                    *icon,
                    Rect::new(icon_x, y + 11.0, 14.0, 14.0),
                    color,
                    hovered,
                );
                if expanded && !label.is_empty() {
                    p.text(
                        Font::ui(13.0),
                        (12.0 + 14.0 + 12.0, y + (36.0 - 13.0 * ui::LINE) / 2.0),
                        *label,
                        color,
                    );
                }
                if selected {
                    p.rounded(Rect::new(0.0, y + 10.0, 3.0, 16.0), 2.0, palette.accent);
                }
                y += 40.0;
            }
            // 底部 Token 状态。
            let footer = Rect::new(4.0, height - 8.0 - 36.0, nav_width - 8.0, 36.0);
            let footer_hover = pointer.is_some_and(|(x, py)| {
                x >= footer.x && x < footer.right() && py >= footer.y && py < footer.bottom()
            });
            if footer_hover {
                p.rounded(footer, 4.0, palette.hover);
            }
            let dot = if has_token {
                palette.success
            } else {
                palette.faint
            };
            let cx = if expanded { 18.0 } else { nav_width / 2.0 };
            ui::dot(p, (cx, footer.y + 18.0), 3.5, dot);
            if expanded {
                p.text(
                    Font::ui(12.5),
                    (30.0, footer.y + (36.0 - 12.5 * ui::LINE) / 2.0),
                    if has_token {
                        &token_name
                    } else {
                        "未选择 Token"
                    },
                    palette.muted,
                );
                icons::draw(
                    p,
                    Icon::ChevronDown,
                    Rect::new(nav_width - 24.0, footer.y + 12.0, 12.0, 12.0),
                    palette.faint,
                );
            }
        });
        if response.hovered() {
            if pointer.is_some_and(|(x, y)| {
                let footer_y = height - 44.0;
                y >= footer_y && x < nav_width
            }) {
                ui.set_cursor(CursorIcon::Pointer);
            } else if pointer.is_some_and(|(x, y)| x < nav_width && y >= 8.0 && y < 168.0) {
                ui.set_cursor(CursorIcon::Pointer);
            }
        }
        if response.clicked()
            && let Some((x, y)) = pointer
            && x < nav_width
        {
            if y >= height - 44.0 {
                if self.state.vault.tokens.is_empty() {
                    self.state.set_page(Page::Tokens);
                } else {
                    self.state.toggle_token_menu();
                }
            } else if y >= 8.0 && y < 48.0 {
                self.state.toggle_nav();
            } else {
                let index = ((y - 8.0) / 40.0).floor() as isize - 1;
                let page = match index {
                    0 => Some(Page::Repos),
                    1 => Some(Page::Tokens),
                    2 => Some(Page::Settings),
                    _ => None,
                };
                if let Some(page) = page {
                    self.state.set_page(page);
                }
            }
        }
    }

    fn status_bar(&mut self, ui: &mut Ui<'_>) {
        let palette = self.palette;
        let scale = self.state.settings.value.font_scale;
        let token = self
            .state
            .active_token_name()
            .unwrap_or("未选择 Token")
            .to_owned();
        let repos = self.state.repos.len();
        let forks = self.state.repos.iter().filter(|row| row.fork).count();
        let progress = self.state.progress;
        let selected = self.state.selected_visible_count();
        let concurrency = self.state.settings.value.concurrency;
        ui.row()
            .w_fill()
            .px(16)
            .pt(6)
            .pb(8)
            .gap(12)
            .items_center()
            .children(|ui| {
                let dot = if token.is_empty() {
                    palette.faint
                } else {
                    palette.success
                };
                ui.canvas(6, 6).paint(move |p| {
                    ui::dot(p, (3.0, 3.0), 3.0, dot);
                });
                ui.text(token)
                    .text_size(12.0 * scale)
                    .text_color(palette.faint);
                ui.text("·")
                    .text_size(12.0 * scale)
                    .text_color(palette.faint);
                ui.text(format!("{repos} 个仓库 / {forks} 个 Fork"))
                    .text_size(12.0 * scale)
                    .text_color(palette.faint);
                ui.spacer();
                if let Some((phase, done, total)) = progress {
                    let verb = match phase {
                        gfs_runtime::Phase::Check => "检查",
                        gfs_runtime::Phase::Sync => "同步",
                    };
                    ui.canvas(12, 12).paint(|p| {
                        ui::draw_spinner(
                            p,
                            Rect::new(0.0, 0.0, 12.0, 12.0),
                            palette.accent,
                            Instant::now(),
                        );
                    });
                    ui.text(format!("{verb} {done}/{total} {verb}中"))
                        .text_size(12.0 * scale)
                        .text_color(palette.faint);
                    ui.canvas(120, 3).paint(move |p| {
                        p.rounded(Rect::new(0.0, 0.0, 120.0, 3.0), 1.5, palette.stroke);
                        let share = if total == 0 {
                            0.0
                        } else {
                            done as f32 / total as f32
                        };
                        p.rounded(Rect::new(0.0, 0.0, 120.0 * share, 3.0), 1.5, palette.accent);
                    });
                }
                ui.text(format!("已选 {selected} · {concurrency} 并发"))
                    .text_size(12.0 * scale)
                    .text_color(palette.faint);
            });
    }

    fn page_header(&mut self, ui: &mut Ui<'_>, title: &str, subtitle: &str) {
        let palette = self.palette;
        ui.row()
            .w_fill()
            .h(32.0)
            .items_center()
            .gap(16.0)
            .children(|ui| {
                ui.row().items_baseline().gap(8.0).children(|ui| {
                    ui.text(title)
                        .text_size(20.0 * self.state.settings.value.font_scale)
                        .font(self.fonts.display)
                        .text_color(palette.ink);
                    ui.text(subtitle)
                        .text_size(12.0 * self.state.settings.value.font_scale)
                        .text_color(palette.muted)
                        .truncate();
                });
                ui.spacer();
                if self.state.page == Page::Repos {
                    let palette_copy = palette;
                    let busy = self.state.loading;
                    let button = ui::button(
                        ui,
                        &palette_copy,
                        ButtonSpec {
                            label: "重新加载仓库",
                            icon: Some(Icon::RefreshCw),
                            tone: Tone::Plain,
                            width: None,
                            busy,
                            size: 13.0 * self.state.settings.value.font_scale,
                        },
                    );
                    if button.clicked() {
                        self.state.load_repos();
                    }
                }
            });
    }

    fn metrics_band(&mut self, ui: &mut Ui<'_>) {
        let palette = self.palette;
        let repos = self.state.repos.len();
        let forks = self.state.repos.iter().filter(|row| row.fork).count();
        let behind = self.state.counts.behind;
        let selected = self.state.selected_visible_count();
        let scale = self.state.settings.value.font_scale;
        ui.row()
            .w_fill()
            .h(theme::METRICS_HEIGHT)
            .rounded(theme::CARD_RADIUS)
            .border(1.0, palette.stroke)
            .bg(palette.surface)
            .children(|ui| {
                let cards = [
                    ("仓库总数", repos, "已加载到本地的仓库", palette.ink),
                    ("Fork 数", forks, "可检查与同步的 Fork", palette.accent),
                    ("落后上游", behind, "默认分支落后于上游", palette.warning),
                    ("已选 Fork", selected, "将参与批量同步", palette.accent),
                ];
                for (index, (label, value, hint, dot)) in cards.into_iter().enumerate() {
                    if index > 0 {
                        ui.canvas(1, theme::METRICS_HEIGHT).paint(move |p| {
                            p.rect(
                                Rect::new(0.0, 0.0, 1.0, theme::METRICS_HEIGHT),
                                palette.stroke,
                            );
                        });
                    }
                    ui.column()
                        .w_fill()
                        .h_fill()
                        .px(12.0)
                        .justify_center()
                        .gap(3.0)
                        .children(|ui| {
                            ui.row()
                                .h(12.0 * 1.4)
                                .items_center()
                                .gap(6.0)
                                .children(|ui| {
                                    ui.canvas(6, 6).paint(move |p| {
                                        ui::dot(p, (3.0, 3.0), 3.0, dot);
                                    });
                                    ui.text(label)
                                        .text_size(12.0 * scale)
                                        .text_color(palette.muted);
                                });
                            ui.text(value.to_string())
                                .text_size(22.0 * scale)
                                .font(self.fonts.metric)
                                .text_color(palette.ink);
                            ui.text(hint)
                                .text_size(12.0 * scale)
                                .text_color(palette.muted)
                                .truncate();
                        });
                }
            });
    }

    fn repos_page(&mut self, ui: &mut Ui<'_>) {
        let palette = self.palette;
        let viewport = self.viewport;
        let nav = self.nav_width();
        let scale = self.state.settings.value.font_scale;
        let content_height = (viewport.1
            - gfs_state::layout::status_bar_height(scale)
            - theme::PAGE_PADDING
            - self.metrics_card_top())
        .max(0.0);
        self.page_header(ui, "仓库", "批量同步 Fork 到上游默认分支");
        ui.canvas(Sizing::FILL, 12.0).paint(|_| {});
        self.metrics_band(ui);
        ui.canvas(Sizing::FILL, 12.0).paint(|_| {});
        let details = self.details_width();
        if self.details_anim_active {
            ui.request_repaint_after(Duration::from_millis(16));
        }
        let table_width = (viewport.0 - nav - 2.0 * theme::PAGE_PADDING - details).max(0.0);
        ui.row()
            .w_fill()
            .h(content_height)
            .rounded(theme::CARD_RADIUS)
            .border(1.0, palette.stroke)
            .bg(palette.layer)
            .overflow_hidden()
            .children(|ui| {
                ui.column().w(table_width).h_fill().children(|ui| {
                    self.table_toolbar(ui);
                    self.table_body(ui);
                });
                if details > 0.0 {
                    self.details_pane(ui, details, content_height);
                }
            });
    }

    fn metrics_card_top(&self) -> f32 {
        theme::TITLEBAR_HEIGHT + theme::PAGE_PADDING + 32.0 + 12.0 + theme::METRICS_HEIGHT + 12.0
    }

    fn table_toolbar(&mut self, ui: &mut Ui<'_>) {
        let palette = self.palette;
        let scale = self.state.settings.value.font_scale;
        let compact = self.table.rect.w < 980.0 * scale;
        let style = segment_style(self.table.rect.w, scale);
        ui.row()
            .w_fill()
            .h(48.0)
            .px(12.0)
            .gap(12.0)
            .items_center()
            .children(|ui| {
                // Fork / 全部（标签按分段层级显示，图标项保持 GPUI 的 30px 宽）。
                let scope_items = [
                    ui::SegmentItem {
                        label: "Fork",
                        count: None,
                        icon: Some(Icon::GitFork),
                        enabled: true,
                    },
                    ui::SegmentItem {
                        label: "全部",
                        count: None,
                        icon: Some(Icon::List),
                        enabled: true,
                    },
                ];
                let scope = ui::segment_group(
                    ui,
                    &palette,
                    ui::SegmentGroupSpec {
                        key: "repo-scope",
                        items: &scope_items,
                        selected: usize::from(!self.state.only_forks),
                        show_label: style != Segment::Icons,
                        show_count: false,
                        size: 13.0 * scale,
                        reduce_motion: self.reduce_motion,
                    },
                );
                if let Some(index) = scope.hovered {
                    if style != Segment::Full {
                        self.hover_tooltip(&scope.response, scope_items[index].label);
                    }
                }
                if let Some(index) = scope.clicked {
                    self.state.set_only_forks(index == 0);
                }
                ui.canvas(1, 20).paint(move |p| {
                    p.rect(Rect::new(0.0, 0.0, 1.0, 20.0), palette.stroke);
                });
                // 状态筛选
                let filters = [
                    (StatusFilter::All, "全部", Icon::List),
                    (StatusFilter::Behind, "落后", Icon::ArrowDown),
                    (StatusFilter::Ahead, "领先", Icon::ArrowUp),
                    (StatusFilter::Latest, "最新", Icon::Check),
                    (StatusFilter::Problem, "异常", Icon::CircleAlert),
                ];
                let filter_items: Vec<ui::SegmentItem<'_>> = filters
                    .iter()
                    .map(|&(filter, label, icon)| ui::SegmentItem {
                        label,
                        count: match style {
                            Segment::Full => Some(self.state.counts.get(filter)),
                            _ => None,
                        },
                        icon: Some(icon),
                        enabled: true,
                    })
                    .collect();
                let selected = filters
                    .iter()
                    .position(|(filter, _, _)| *filter == self.state.filter)
                    .unwrap_or(0);
                let filter_group = ui::segment_group(
                    ui,
                    &palette,
                    ui::SegmentGroupSpec {
                        key: "repo-filter",
                        items: &filter_items,
                        selected,
                        show_label: style != Segment::Icons,
                        show_count: style == Segment::Full,
                        size: 13.0 * scale,
                        reduce_motion: self.reduce_motion,
                    },
                );
                if let Some(index) = filter_group.hovered {
                    if style != Segment::Full {
                        let (_, label, _) = filters[index];
                        let count = filter_items[index]
                            .count
                            .map(|count| format!(" {count}"))
                            .unwrap_or_default();
                        self.hover_tooltip(&filter_group.response, &format!("{label}{count}"));
                    }
                }
                if let Some(index) = filter_group.clicked {
                    self.state.set_filter(filters[index].0);
                }
                ui.spacer();
                if compact {
                    let check = ui::icon_button(ui, &palette, Icon::RefreshCw, Tone::Plain, false);
                    if check.hovered() {
                        self.hover_tooltip(&check, "检查状态");
                    }
                    if check.clicked() {
                        self.state.check_status();
                    }
                    let sync = ui::icon_button(ui, &palette, Icon::GitFork, Tone::Accent, false);
                    if sync.hovered() {
                        self.hover_tooltip(&sync, "同步选中的 Fork");
                    }
                    if sync.clicked() {
                        self.state.request_sync();
                    }
                    let panel = ui::icon_button(
                        ui,
                        &palette,
                        Icon::PanelRight,
                        Tone::Plain,
                        self.state.settings.value.details_shown,
                    );
                    if panel.hovered() {
                        self.hover_tooltip(&panel, "显示/隐藏详情栏");
                    }
                    if panel.clicked() {
                        self.state.toggle_details();
                    }
                } else {
                    let busy = self.state.checking;
                    let check = ui::button(
                        ui,
                        &palette,
                        ButtonSpec {
                            label: "检查状态",
                            icon: Some(Icon::RefreshCw),
                            tone: Tone::Plain,
                            width: None,
                            busy,
                            size: 13.0 * scale,
                        },
                    );
                    if check.clicked() {
                        self.state.check_status();
                    }
                    let selected = self.state.sync_selected.len();
                    let sync = ui::button(
                        ui,
                        &palette,
                        ButtonSpec {
                            label: &format!("同步选中 ({selected})"),
                            icon: Some(Icon::GitFork),
                            tone: Tone::Accent,
                            width: None,
                            busy: self.state.syncing,
                            size: 13.0 * scale,
                        },
                    );
                    if sync.clicked() {
                        self.state.request_sync();
                    }
                    let panel = ui::icon_button(
                        ui,
                        &palette,
                        Icon::PanelRight,
                        Tone::Plain,
                        self.state.settings.value.details_shown,
                    );
                    if panel.clicked() {
                        self.state.toggle_details();
                    }
                }
            });
    }

    fn table_body(&mut self, ui: &mut Ui<'_>) {
        let palette = self.palette;
        let no_token = self.state.active_token().is_none() && !self.state.fixture;
        let empty = self.state.table.cells.is_empty();
        let loading = self.state.loading;
        let response = if no_token {
            None
        } else if loading && empty {
            None
        } else {
            Some(crate::table_paint::paint(
                ui,
                &self.table,
                &self.state,
                &palette,
                self.fonts.display,
            ))
        };
        if let Some(response) = response {
            self.table_input(ui, &response);
        } else {
            // 空态：占满表格区域。
            ui.column()
                .w_fill()
                .h_fill()
                .justify_center()
                .items_center()
                .gap(10.0)
                .children(|ui| {
                    if loading {
                        ui.canvas(40, 40).paint(move |p| {
                            ui::draw_spinner(
                                p,
                                Rect::new(0.0, 0.0, 40.0, 40.0),
                                palette.faint,
                                Instant::now(),
                            );
                        });
                        ui.text("正在加载仓库…")
                            .text_size(13.5)
                            .text_color(palette.ink);
                        ui.text("正在从 api.github.com 获取数据")
                            .text_size(12.5)
                            .text_color(palette.muted);
                    } else if no_token {
                        icons::paint(ui, Icon::KeyRound, 40.0, palette.faint);
                        ui.text("还没有可用的 Token").text_size(13.5);
                        ui.text("先在「令牌」页添加一个 GitHub Token。")
                            .text_size(12.5)
                            .text_color(palette.muted);
                        if ui::button(
                            ui,
                            &palette,
                            ButtonSpec {
                                label: "添加 Token",
                                icon: Some(Icon::KeyRound),
                                tone: Tone::Accent,
                                width: None,
                                busy: false,
                                size: 13.0,
                            },
                        )
                        .clicked()
                        {
                            self.state.set_page(Page::Tokens);
                        }
                    } else {
                        icons::paint(ui, Icon::Inbox, 40.0, palette.faint);
                        ui.text("暂无仓库").text_size(13.5);
                        ui.text("选择一个 Token 后加载仓库，或调整搜索与筛选条件。")
                            .text_size(12.5)
                            .text_color(palette.muted);
                    }
                });
        }
    }

    fn table_input(&mut self, ui: &mut Ui<'_>, response: &Response) {
        let now = Instant::now();
        if self.table.tick(now) {
            ui.request_repaint_after(Duration::from_millis(16));
        }
        if let Some(row) = self.state.take_scroll_target() {
            self.table.scroll_to_row(row);
        }
        let Some(pointer) = ui.pointer() else {
            return;
        };
        let inside = self.table.contains(pointer);
        if inside {
            self.table.pointer_move(pointer, &mut self.state);
            if let Some(column) = self
                .table
                .hover_column
                .and_then(|index| self.table.columns.get(index))
            {
                self.hover_text = Some(column.label.to_owned());
            }
            if self.state.details_drag.is_none() {
                if self.table.dragging_scrollbar()
                    || self.table.resize.is_some()
                    || self.table.drag.is_some()
                {
                    ui.request_repaint_after(Duration::from_millis(16));
                }
            }
        }
        match self.table.cursor {
            crate::table::Cursor::Pointer => ui.set_cursor(CursorIcon::Pointer),
            crate::table::Cursor::ResizeHorizontal => ui.set_cursor(CursorIcon::ResizeColumn),
            crate::table::Cursor::Default => ui.set_cursor(CursorIcon::Default),
        }
        let input = ui.input();
        let pressed = input.pressed;
        let released = input.released;
        let secondary = input.secondary;
        let down = input.down;
        let (scroll, scroll_x, shift) = (input.scroll, input.scroll_x, input.shift);
        if pressed && inside {
            self.table.left_press(pointer, now, &mut self.state);
            self.table_pressed = true;
        }
        if down && self.table_pressed {
            self.table.maybe_start_column_drag(pointer);
            if let Some((index, start_x, start_width)) = self.table.resize {
                let column = &self.table.columns[index];
                let width =
                    (start_width + (pointer.0 - start_x)).clamp(column.min_width, column.max_width);
                let key = column.key.clone();
                self.state
                    .settings
                    .value
                    .repo_table
                    .widths
                    .insert(key, width);
            }
            if self.table.dragging_scrollbar() {
                let travel = (
                    self.table
                        .horizontal_thumb()
                        .map(|(_, length)| {
                            (self.table.rect.w - crate::table::SCROLLBAR - length).max(0.0)
                        })
                        .unwrap_or(0.0),
                    self.table
                        .vertical_thumb()
                        .map(|(_, length)| (self.table.body.h - length).max(0.0))
                        .unwrap_or(0.0),
                );
                self.table.scroll.bar_pointer(
                    pointer,
                    self.table.max_y(),
                    self.table.max_x(),
                    travel,
                );
            }
            ui.request_repaint_after(Duration::from_millis(16));
        }
        if released && self.table_pressed {
            self.table.left_release(pointer, &mut self.state);
            self.table_pressed = false;
            self.state.save_settings();
        }
        if secondary && inside {
            self.table.right_press(pointer, &mut self.state);
        }
        let _ = pressed;
        // CPUI 的滚轮像素值换算为 Chromium 行数；Shift 转为水平。
        if (scroll != 0.0 || scroll_x != 0.0) && inside {
            // CPUI 的 scroll 正方向向下；ScrollState 沿用 winit（向上为正）语义。
            let dy = -scroll / PIXELS_PER_LINE;
            let dx = -scroll_x / PIXELS_PER_LINE;
            if self.table.wheel(pointer, dx, dy, shift) {
                ui.request_repaint_after(Duration::from_millis(16));
            }
        }
        let _ = response;
    }

    fn details_pane(&mut self, ui: &mut Ui<'_>, width: f32, height: f32) {
        let palette = self.palette;
        let scale = self.state.settings.value.font_scale;
        let detail = self.state.detail_repo().cloned();
        let status = self
            .state
            .detail_id
            .and_then(|id| self.state.status_of(id).cloned());
        ui.stack().w(width).h(height).children(|ui| {
            ui.column()
                .w(width)
                .h(height)
                .bg(palette.layer)
                .children(|ui| {
                    if let Some(row) = detail {
                        let homepage = row.homepage.clone();
                        ui.column()
                            .w_fill()
                            .px(16.0)
                            .py(12.0)
                            .gap(8.0)
                            .children(|ui| {
                                ui.row().gap(8.0).items_center().children(|ui| {
                                    icons::paint(
                                        ui,
                                        if row.fork { Icon::GitFork } else { Icon::Book },
                                        20.0,
                                        if row.fork {
                                            palette.accent
                                        } else {
                                            palette.muted
                                        },
                                    );
                                    ui.text(row.full_name.clone())
                                        .text_size(14.0)
                                        .text_color(palette.ink)
                                        .truncate();
                                    ui.spacer();
                                    ui.row()
                                        .h(18.0)
                                        .px(7.0)
                                        .rounded(9.0)
                                        .bg(palette.hover_strong)
                                        .items_center()
                                        .children(|ui| {
                                            ui.text(if row.private { "Private" } else { "Public" })
                                                .text_size(10.5)
                                                .text_color(palette.muted);
                                        });
                                });
                                let description = if row.description.is_empty() {
                                    "暂无描述"
                                } else {
                                    row.description.as_ref()
                                };
                                ui.text(description.to_owned())
                                    .text_size(12.0 * scale)
                                    .text_color(palette.muted);
                                let upstream = row
                                    .parent_full_name
                                    .as_deref()
                                    .map(|name| format!("https://github.com/{name}"));
                                let project = format!("https://github.com/{}", row.full_name);
                                self.address_row(ui, "上游仓库", upstream.as_deref(), true);
                                self.address_row(ui, "本项目", Some(&project), true);
                            });
                        ui.canvas(Sizing::FILL, 1.0).paint(|p| {
                            p.rect(Rect::new(0.0, 0.0, p.size().0, 1.0), palette.stroke);
                        });
                        ui.scroll().fill().children(|ui| {
                            ui.column().w_fill().p(16.0).gap(12.0).children(|ui| {
                                if let Some(status) = status.as_ref() {
                                    ui.row()
                                        .h(16.0 + 12.5 * scale * ui::LINE)
                                        .rounded(6.0)
                                        .px(10.0)
                                        .gap(7.0)
                                        .items_center()
                                        .children(|ui| {
                                            let color = palette.status(status.kind);
                                            ui.canvas(7, 7).paint(move |p| {
                                                ui::dot(p, (3.5, 3.5), 3.5, color);
                                            });
                                            ui.text(status.text.clone())
                                                .text_size(12.5 * scale)
                                                .text_color(palette.ink);
                                        });
                                    if let Some(detail) = status.detail.as_deref() {
                                        ui.column()
                                            .w_fill()
                                            .rounded(6.0)
                                            .border(1.0, palette.danger.alpha(0.35))
                                            .bg(palette.danger.alpha(0.08))
                                            .p(10.0)
                                            .children(|ui| {
                                                ui.text(detail.to_owned())
                                                    .text_size(11.5 * scale)
                                                    .text_color(palette.ink);
                                            });
                                    }
                                }
                                self.info_row(ui, "默认分支", &row.default_branch);
                                self.info_row(
                                    ui,
                                    "上游仓库",
                                    row.parent_full_name.as_deref().unwrap_or("—"),
                                );
                                self.info_row(ui, "语言", row.language.as_deref().unwrap_or("—"));
                                self.info_row(ui, "Stars", &row.stars.to_string());
                                self.info_row(
                                    ui,
                                    "最新提交",
                                    &row.latest_commit_at
                                        .map(gfs_model::format::absolute_time)
                                        .unwrap_or_else(|| "—".into()),
                                );
                                if let Some(homepage) = homepage.as_deref() {
                                    ui.text(homepage.to_owned())
                                        .text_size(12.0 * scale)
                                        .text_color(palette.accent);
                                }
                            });
                        });
                        ui.canvas(Sizing::FILL, 1.0).paint(|p| {
                            p.rect(Rect::new(0.0, 0.0, p.size().0, 1.0), palette.stroke);
                        });
                        ui.row().w_fill().p(12.0).gap(8.0).children(|ui| {
                            let open = ui::button(
                                ui,
                                &palette,
                                ButtonSpec {
                                    label: "打开",
                                    icon: Some(Icon::SquareArrowOutUpRight),
                                    tone: Tone::Plain,
                                    width: Some((width - 40.0) / 3.0),
                                    busy: false,
                                    size: 13.0 * scale,
                                },
                            );
                            if open.clicked() {
                                crate::platform::open_url(&row.html_url);
                            }
                            let check = ui::button(
                                ui,
                                &palette,
                                ButtonSpec {
                                    label: "检查",
                                    icon: Some(Icon::RefreshCw),
                                    tone: Tone::Plain,
                                    width: Some((width - 40.0) / 3.0),
                                    busy: self.state.checking,
                                    size: 13.0 * scale,
                                },
                            );
                            if check.clicked() {
                                self.state.check_single(row.id);
                            }
                            let sync = ui::button(
                                ui,
                                &palette,
                                ButtonSpec {
                                    label: "同步",
                                    icon: Some(Icon::GitFork),
                                    tone: Tone::Accent,
                                    width: Some((width - 40.0) / 3.0),
                                    busy: self.state.syncing,
                                    size: 13.0 * scale,
                                },
                            );
                            if sync.clicked() {
                                self.state.sync_single(row.id);
                            }
                        });
                    } else {
                        ui.column()
                            .fill()
                            .justify_center()
                            .items_center()
                            .gap(10.0)
                            .children(|ui| {
                                icons::paint(ui, Icon::Inbox, 40.0, palette.faint);
                                ui.text("选择仓库").text_size(13.5).text_color(palette.ink);
                                ui.text("单击列表中的仓库查看详情。")
                                    .text_size(12.5)
                                    .text_color(palette.muted);
                            });
                    }
                });
            // splitter 覆盖在左缘 8px。
            let splitter = ui.canvas(8, height).paint(move |p| {
                p.rect(Rect::new(0.0, 0.0, 1.0, height), palette.stroke);
                let r = p.response();
                if r.hovered() || r.pressed() {
                    p.rounded(
                        Rect::new(3.0, height / 2.0 - 16.0, 2.0, 32.0),
                        1.0,
                        palette.accent,
                    );
                }
            });
            if splitter.hovered() {
                ui.set_cursor(CursorIcon::ResizeColumn);
            }
            if splitter.double_clicked() {
                self.state.reset_details_width();
            }
            if ui.input().pressed
                && let Some((x, _)) = ui.pointer()
                && splitter.hovered()
            {
                self.state.begin_details_drag(x);
            }
            if let Some((_, _)) = self.state.details_drag
                && ui.input().down
                && let Some((x, _)) = ui.pointer()
            {
                self.state.drag_details(x);
                ui.request_repaint_after(Duration::from_millis(16));
            } else if self.state.details_drag.is_some() && !ui.input().down {
                self.state.end_details_drag();
            }
        });
    }

    fn address_row(&mut self, ui: &mut Ui<'_>, label: &str, value: Option<&str>, link: bool) {
        let palette = self.palette;
        let scale = self.state.settings.value.font_scale;
        ui.row().gap(8.0).items_center().children(|ui| {
            ui.text(label)
                .text_size(11.5 * scale)
                .text_color(palette.muted)
                .w(56.0);
            let text = value.unwrap_or("—");
            if link && value.is_some() {
                let response = ui
                    .text(text.to_owned())
                    .text_size(11.5 * scale)
                    .text_color(palette.accent)
                    .truncate()
                    .response();
                if response.clicked() {
                    crate::platform::open_url(text);
                }
            } else {
                ui.text(text.to_owned())
                    .text_size(11.5 * scale)
                    .text_color(palette.muted)
                    .truncate();
            }
        });
    }

    fn info_row(&mut self, ui: &mut Ui<'_>, label: &str, value: &str) {
        let palette = self.palette;
        let scale = self.state.settings.value.font_scale;
        ui.row()
            .w_fill()
            .py(5.0)
            .gap(12.0)
            .items_center()
            .children(|ui| {
                ui.text(label)
                    .text_size(12.0 * scale)
                    .text_color(palette.muted)
                    .w(76.0);
                ui.text(value.to_owned())
                    .text_size(12.5 * scale)
                    .text_color(palette.ink)
                    .truncate();
            });
    }

    fn tokens_page(&mut self, ui: &mut Ui<'_>) {
        let palette = self.palette;
        let scale = self.state.settings.value.font_scale;
        self.page_header(
            ui,
            "令牌",
            "Token 使用当前 Windows 用户的 DPAPI 加密保存在本机",
        );
        ui.canvas(Sizing::FILL, 12.0).paint(|_| {});
        ui.scroll().fill().children(|ui| {
            ui.column().w_fill().gap(12.0).children(|ui| {
                // 添加/编辑卡片
                ui.column()
                    .w_fill()
                    .px(16.0)
                    .py(12.0)
                    .rounded(6.0)
                    .border(
                        1.0,
                        if self.state.editing_token.is_some() {
                            palette.accent.alpha(0.6)
                        } else {
                            palette.stroke
                        },
                    )
                    .bg(palette.layer)
                    .gap(12.0)
                    .children(|ui| {
                        ui.row().gap(8.0).items_center().children(|ui| {
                            icons::paint(ui, Icon::KeyRound, 20.0, palette.accent);
                            ui.text(if self.state.editing_token.is_some() {
                                "编辑 Token"
                            } else {
                                "添加 Token"
                            })
                            .text_size(13.0 * scale)
                            .text_color(palette.ink);
                        });
                        ui.row().w_fill().gap(12.0).items_start().children(|ui| {
                            ui.column().w(240.0).gap(4.0).children(|ui| {
                                ui.text("名称")
                                    .text_size(11.5 * scale)
                                    .text_color(palette.muted);
                                let result = ui::input(
                                    ui,
                                    &mut self.token_name,
                                    &palette,
                                    InputSpec {
                                        placeholder: "例如：工作账号",
                                        width: Some(240.0),
                                        pad_left: 10.0,
                                        pad_right: 10.0,
                                        icon: None,
                                        hint: None,
                                        filled: false,
                                    },
                                );
                                if result.focused {
                                    self.typing = true;
                                }
                            });
                            ui.column().w_fill().gap(4.0).children(|ui| {
                                ui.text("Token")
                                    .text_size(11.5 * scale)
                                    .text_color(palette.muted);
                                let filled = !self.token_value.is_empty();
                                let result = ui::input(
                                    ui,
                                    &mut self.token_value,
                                    &palette,
                                    InputSpec {
                                        placeholder: "ghp_…",
                                        width: None,
                                        pad_left: 10.0,
                                        pad_right: 34.0,
                                        icon: None,
                                        hint: None,
                                        filled,
                                    },
                                );
                                if result.focused {
                                    self.typing = true;
                                }
                            });
                        });
                        ui.row().w_fill().gap(12.0).items_center().children(|ui| {
                            ui.text("Token 会立即加密保存；权限建议 repo。")
                                .text_size(11.5 * scale)
                                .text_color(palette.faint);
                            ui.spacer();
                            if self.state.editing_token.is_some() {
                                let cancel = ui::button(
                                    ui,
                                    &palette,
                                    ButtonSpec {
                                        label: "取消",
                                        icon: None,
                                        tone: Tone::Plain,
                                        width: None,
                                        busy: false,
                                        size: 13.0 * scale,
                                    },
                                );
                                if cancel.clicked() {
                                    self.state.cancel_edit_token();
                                    self.token_name.clear();
                                    self.token_value.clear();
                                }
                            }
                            let label = if self.state.editing_token.is_some() {
                                "保存修改"
                            } else {
                                "保存 Token"
                            };
                            let save = ui::button(
                                ui,
                                &palette,
                                ButtonSpec {
                                    label,
                                    icon: None,
                                    tone: Tone::Accent,
                                    width: None,
                                    busy: false,
                                    size: 13.0 * scale,
                                },
                            );
                            if save.clicked() {
                                let name = self.token_name.clone();
                                let value = self.token_value.clone();
                                if self.state.save_token(name, value) {
                                    self.token_name.clear();
                                    self.token_value.clear();
                                }
                            }
                        });
                    });
                let tokens = self.state.vault.tokens.clone();
                if tokens.is_empty() {
                    ui.column()
                        .w_fill()
                        .py(28.0)
                        .items_center()
                        .children(|ui| {
                            ui.text("还没有保存任何 Token。")
                                .text_size(12.5 * scale)
                                .text_color(palette.faint);
                        });
                } else {
                    ui.text(format!(
                        "已保存的 Token（{}）",
                        tokens.len()
                    ))
                    .text_size(12.0 * scale)
                    .text_color(palette.muted);
                    for token in tokens {
                        let active = self.state.vault.active_id.as_deref() == Some(token.id.as_str());
                        let revealed = self.state.revealed_token.as_deref() == Some(token.id.as_str());
                        let value = if revealed {
                            token.value.clone()
                        } else {
                            gfs_model::format::mask_token(&token.value)
                        };
                        ui.row()
                            .w_fill()
                            .px(16.0)
                            .py(12.0)
                            .rounded(6.0)
                            .border(
                                1.0,
                                if active {
                                    palette.accent.alpha(0.55)
                                } else {
                                    palette.stroke
                                },
                            )
                            .bg(palette.layer)
                            .gap(12.0)
                            .items_center()
                            .children(|ui| {
                                ui.canvas(8, 8).paint(move |p| {
                                    ui::dot(
                                        p,
                                        (4.0, 4.0),
                                        4.0,
                                        if active { palette.success } else { palette.faint },
                                    );
                                });
                                ui.text(token.name.clone())
                                    .text_size(12.5 * scale)
                                    .text_color(palette.ink)
                                    .w(160.0)
                                    .truncate();
                                ui.text(value)
                                    .mono()
                                    .text_size(11.5 * scale)
                                    .text_color(palette.muted)
                                    .truncate();
                                ui.spacer();
                                if active {
                                    ui.row()
                                        .h(18.0)
                                        .px(7.0)
                                        .rounded(9.0)
                                        .bg(palette.accent.alpha(0.14))
                                        .items_center()
                                        .children(|ui| {
                                            ui.text("当前")
                                                .text_size(10.5 * scale)
                                                .text_color(palette.accent);
                                        });
                                } else {
                                    let use_token = ui::button(
                                        ui,
                                        &palette,
                                        ButtonSpec {
                                            label: "设为当前",
                                            icon: None,
                                            tone: Tone::Plain,
                                            width: None,
                                            busy: false,
                                            size: 13.0 * scale,
                                        },
                                    );
                                    if use_token.clicked() {
                                        self.state.activate_token(&token.id);
                                    }
                                }
                                let eye = ui::icon_button(
                                    ui,
                                    &palette,
                                    if revealed { Icon::EyeOff } else { Icon::Eye },
                                    Tone::Ghost,
                                    false,
                                );
                                if eye.clicked() {
                                    self.state.toggle_reveal_token(&token.id);
                                }
                                let edit = ui::icon_button(
                                    ui,
                                    &palette,
                                    Icon::Pencil,
                                    Tone::Ghost,
                                    false,
                                );
                                if edit.clicked()
                                    && let Some((name, value)) = self.state.edit_token(&token.id)
                                {
                                    self.token_name = name;
                                    self.token_value = value;
                                }
                                let trash = ui::icon_button(
                                    ui,
                                    &palette,
                                    Icon::Trash,
                                    Tone::Ghost,
                                    false,
                                );
                                if trash.clicked() {
                                    self.state.open_delete_token(&token.id);
                                }
                            });
                    }
                }
                ui.column()
                    .w_fill()
                    .p(12.0)
                    .rounded(6.0)
                    .border(1.0, palette.stroke)
                    .bg(palette.layer)
                    .children(|ui| {
                        ui.text("Token 仅以密文保存在 %APPDATA%\\github-fork-sync\\tokens.dat，所有请求只发送给 api.github.com。")
                            .text_size(11.5 * scale)
                            .text_color(palette.muted);
                    });
            });
        });
    }

    fn settings_page(&mut self, ui: &mut Ui<'_>) {
        let palette = self.palette;
        let scale = self.state.settings.value.font_scale;
        self.page_header(ui, "设置", "外观、字号、并发与关于信息");
        ui.canvas(Sizing::FILL, 12.0).paint(|_| {});
        ui.scroll().fill().children(|ui| {
            ui.column().w_fill().gap(12.0).children(|ui| {
                Self::settings_row(
                    ui,
                    palette,
                    scale,
                    "外观",
                    "跟随系统或固定亮/暗主题",
                    |ui| {
                        let prefs = [
                            (ThemePref::System, "系统", Icon::Monitor),
                            (ThemePref::Light, "亮色", Icon::Sun),
                            (ThemePref::Dark, "暗色", Icon::Moon),
                        ];
                        let items: Vec<ui::SegmentItem<'_>> = prefs
                            .iter()
                            .map(|&(_, label, icon)| ui::SegmentItem {
                                label,
                                count: None,
                                icon: Some(icon),
                                enabled: true,
                            })
                            .collect();
                        let selected = prefs
                            .iter()
                            .position(|(pref, _, _)| *pref == self.state.settings.value.theme)
                            .unwrap_or(0);
                        let group = ui::segment_group(
                            ui,
                            &palette,
                            ui::SegmentGroupSpec {
                                key: "settings-theme",
                                items: &items,
                                selected,
                                show_label: true,
                                show_count: false,
                                size: 13.0 * scale,
                                reduce_motion: self.reduce_motion,
                            },
                        );
                        if let Some(index) = group.clicked {
                            self.state.set_theme(prefs[index].0);
                            self.sync_palette();
                            let (light, dark) = self.theme_pair();
                            ui.set_themes(light, dark);
                        }
                    },
                );
                Self::settings_row(
                    ui,
                    palette,
                    scale,
                    "字号缩放",
                    "调整整个界面的字号与布局比例",
                    |ui| {
                        let values = [(1.0, "100%"), (1.1, "110%"), (1.25, "125%")];
                        let items: Vec<ui::SegmentItem<'_>> = values
                            .iter()
                            .map(|&(_, label)| ui::SegmentItem {
                                label,
                                count: None,
                                icon: None,
                                enabled: true,
                            })
                            .collect();
                        let selected = values
                            .iter()
                            .position(|(value, _)| {
                                (self.state.settings.value.font_scale - *value).abs() < 0.01
                            })
                            .unwrap_or(0);
                        let group = ui::segment_group(
                            ui,
                            &palette,
                            ui::SegmentGroupSpec {
                                key: "settings-scale",
                                items: &items,
                                selected,
                                show_label: true,
                                show_count: false,
                                size: 13.0 * scale,
                                reduce_motion: self.reduce_motion,
                            },
                        );
                        if let Some(index) = group.clicked {
                            self.state.set_font_scale(values[index].0);
                            self.sync_palette();
                            let (light, dark) = self.theme_pair();
                            ui.set_themes(light, dark);
                        }
                    },
                );
                Self::settings_row(
                    ui,
                    palette,
                    scale,
                    "并发数",
                    "检查与同步时同时请求的仓库数量",
                    |ui| {
                        let values = [2usize, 4, 8];
                        let labels = ["2", "4", "8"];
                        let items: Vec<ui::SegmentItem<'_>> = labels
                            .iter()
                            .map(|label| ui::SegmentItem {
                                label,
                                count: None,
                                icon: None,
                                enabled: true,
                            })
                            .collect();
                        let selected = values
                            .iter()
                            .position(|value| self.state.settings.value.concurrency == *value)
                            .unwrap_or(0);
                        let group = ui::segment_group(
                            ui,
                            &palette,
                            ui::SegmentGroupSpec {
                                key: "settings-concurrency",
                                items: &items,
                                selected,
                                show_label: true,
                                show_count: false,
                                size: 13.0 * scale,
                                reduce_motion: self.reduce_motion,
                            },
                        );
                        if let Some(index) = group.clicked {
                            self.state.set_concurrency(values[index]);
                        }
                    },
                );
                ui.row()
                    .w_fill()
                    .p(16.0)
                    .py(12.0)
                    .rounded(6.0)
                    .border(1.0, palette.stroke)
                    .bg(palette.layer)
                    .gap(12.0)
                    .items_center()
                    .children(|ui| {
                        icons::paint(ui, Icon::Info, 20.0, palette.accent);
                        ui.column().gap(4.0).children(|ui| {
                            ui.text(format!("GitHub Fork 同步 {}", env!("CARGO_PKG_VERSION")))
                                .text_size(13.0 * scale)
                                .text_color(palette.ink);
                            ui.text("Rust + CPUI 0.1.4 · Windows 原生单文件应用")
                                .text_size(12.0 * scale)
                                .text_color(palette.muted);
                        });
                        ui.spacer();
                        let docs = ui::button(
                            ui,
                            &palette,
                            ButtonSpec {
                                label: "GitHub API 文档",
                                icon: Some(Icon::SquareArrowOutUpRight),
                                tone: Tone::Plain,
                                width: None,
                                busy: false,
                                size: 13.0 * scale,
                            },
                        );
                        if docs.clicked() {
                            crate::platform::open_url("https://docs.github.com/rest/repos/repos");
                        }
                    });
            });
        });
    }

    fn settings_row(
        ui: &mut Ui<'_>,
        palette: Palette,
        scale: f32,
        title: &str,
        hint: &str,
        controls: impl FnOnce(&mut Ui<'_>),
    ) {
        ui.row()
            .w_fill()
            .px(16.0)
            .py(12.0)
            .rounded(6.0)
            .border(1.0, palette.stroke)
            .bg(palette.layer)
            .gap(16.0)
            .items_center()
            .children(|ui| {
                ui.column().w(220.0).gap(4.0).children(|ui| {
                    ui.text(title)
                        .text_size(13.0 * scale)
                        .text_color(palette.ink);
                    ui.text(hint)
                        .text_size(12.0 * scale)
                        .text_color(palette.muted);
                });
                ui.spacer();
                controls(ui);
            });
    }

    fn page(&mut self, ui: &mut Ui<'_>) {
        let nav = self.nav_width();
        let body_height = (self.viewport.1 - theme::TITLEBAR_HEIGHT).max(0.0);
        if self.state.page != self.shown_page {
            self.shown_page = self.state.page;
            self.enter_started = Instant::now();
        }
        let elapsed = self.enter_started.elapsed();
        let motion = if self.reduce_motion {
            1.0
        } else {
            (elapsed.as_secs_f32() / ENTER_DURATION.as_secs_f32()).min(1.0)
        };
        let eased = 1.0 - (1.0 - motion).powi(3);
        if motion < 1.0 {
            ui.request_repaint_after(Duration::from_millis(16));
        }
        ui.row().w_fill().h(body_height).children(|ui| {
            self.nav(ui, body_height);
            ui.column().w_fill().h_fill().children(|ui| {
                ui.column()
                    .w_fill()
                    .fill()
                    .p(theme::PAGE_PADDING)
                    .gap(0.0)
                    .opacity(0.4 + 0.6 * eased)
                    .offset(0.0, 6.0 * (1.0 - eased))
                    .children(|ui| match self.state.page {
                        Page::Repos => self.repos_page(ui),
                        Page::Tokens => self.tokens_page(ui),
                        Page::Settings => self.settings_page(ui),
                    });
                self.status_bar(ui);
            });
        });
        let _ = nav;
    }

    fn overlays(&mut self, ui: &mut Ui<'_>) {
        self.overlays_impl(ui);
    }

    fn tooltip_overlay(&mut self, ui: &mut Ui<'_>) {
        let Some(tooltip) = self.tooltip.as_ref() else {
            return;
        };
        if tooltip.leaving.is_some() || tooltip.since.elapsed() < TOOLTIP_SHOW {
            return;
        }
        let palette = self.palette;
        let text = tooltip.text.clone();
        let viewport = self.viewport;
        let width = 8.0 + ui.font_system().measure(Font::ui(14.0), &text);
        let x = (tooltip.pointer.0 + 13.0)
            .min(viewport.0 - width - 4.0)
            .max(4.0);
        let y = (tooltip.pointer.1 + 13.0).min(viewport.1 - 34.0).max(4.0);
        ui.overlay(cpui::Place::At(x, y)).children(|ui| {
            let _ = ui.canvas(width, 30.0).paint(move |p| {
                p.rounded(Rect::new(0.0, 0.0, width, 30.0), 6.0, palette.tip);
                ui::stroke_rounded(
                    p,
                    Rect::new(0.0, 0.0, width, 30.0),
                    6.0,
                    1.0,
                    palette.stroke,
                );
                p.text(
                    Font::ui(14.0),
                    (4.0, (30.0 - 14.0 * ui::LINE) / 2.0),
                    text.clone(),
                    palette.ink,
                );
            });
        });
    }

    fn update_tooltip(&mut self, ui: &mut Ui<'_>) {
        let now = Instant::now();
        if let Some(text) = self.hover_text.take() {
            let pointer = self.pointer.unwrap_or((0.0, 0.0));
            let anchor = self.hover_anchor.take();
            match self.tooltip.as_mut() {
                Some(tooltip) if tooltip.text == text => {
                    tooltip.pointer = pointer;
                    tooltip.anchor = anchor;
                    tooltip.leaving = None;
                    if now.duration_since(tooltip.since) < TOOLTIP_SHOW {
                        ui.request_repaint_after(TOOLTIP_SHOW - now.duration_since(tooltip.since));
                    }
                }
                _ => {
                    self.tooltip = Some(TooltipState {
                        text,
                        since: now,
                        pointer,
                        anchor,
                        leaving: None,
                    });
                    ui.request_repaint_after(TOOLTIP_SHOW);
                }
            }
        } else if let Some(tooltip) = self.tooltip.as_mut() {
            if tooltip.leaving.is_none() {
                tooltip.leaving = Some(now);
            }
            if tooltip
                .leaving
                .is_some_and(|since| now.duration_since(since) >= TOOLTIP_HIDE)
            {
                self.tooltip = None;
            } else {
                ui.request_repaint_after(Duration::from_millis(16));
            }
        }
    }

    fn handle_keys(&mut self, ui: &mut Ui<'_>) {
        let typing = self.typing;
        let mods = KeyMods {
            control: false,
            shift: false,
            alt: false,
        };
        let mut fired: Option<(&'static str, KeyMods)> = None;
        if ui.shortcut_pressed(Shortcut::command('f')) {
            fired = Some((
                "f",
                KeyMods {
                    control: true,
                    ..mods
                },
            ));
        } else if ui.shortcut_pressed(Shortcut::command('b')) {
            fired = Some((
                "b",
                KeyMods {
                    control: true,
                    ..mods
                },
            ));
        } else if ui.shortcut_pressed(Shortcut::command('1')) {
            fired = Some((
                "1",
                KeyMods {
                    control: true,
                    ..mods
                },
            ));
        } else if ui.shortcut_pressed(Shortcut::command('2')) {
            fired = Some((
                "2",
                KeyMods {
                    control: true,
                    ..mods
                },
            ));
        } else if ui.shortcut_pressed(Shortcut::command('3')) {
            fired = Some((
                "3",
                KeyMods {
                    control: true,
                    ..mods
                },
            ));
        } else if ui.shortcut_pressed(Shortcut::command('c').shift()) {
            fired = Some((
                "c",
                KeyMods {
                    control: true,
                    shift: true,
                    alt: false,
                },
            ));
        } else if ui.shortcut_pressed(Shortcut::command('c')) {
            fired = Some((
                "c",
                KeyMods {
                    control: true,
                    ..mods
                },
            ));
        } else if ui.shortcut_pressed(Shortcut::command('a')) {
            fired = Some((
                "a",
                KeyMods {
                    control: true,
                    ..mods
                },
            ));
        } else if ui.shortcut_pressed(Shortcut::new('/')) {
            fired = Some(("/", KeyMods::default()));
        } else if ui.key_pressed(Key::Escape) {
            fired = Some(("escape", KeyMods::default()));
        } else if ui.key_pressed(Key::Space) {
            fired = Some(("space", KeyMods::default()));
        } else if ui.key_pressed(Key::Up) {
            fired = Some(("up", KeyMods::default()));
        } else if ui.key_pressed(Key::Down) {
            fired = Some(("down", KeyMods::default()));
        } else if ui.key_pressed(Key::Home) {
            fired = Some(("home", KeyMods::default()));
        } else if ui.key_pressed(Key::End) {
            fired = Some(("end", KeyMods::default()));
        } else if ui.key_pressed(Key::PageUp) {
            fired = Some(("pageup", KeyMods::default()));
        } else if ui.key_pressed(Key::PageDown) {
            fired = Some(("pagedown", KeyMods::default()));
        }
        if let Some((key, mut mods)) = fired {
            mods.control = mods.control || ui.input().command;
            mods.shift = mods.shift || ui.input().shift;
            if self.state.handle_key(key, mods, typing) {
                self.process_effects(ui);
            }
        }
        self.typing = false;
    }
}

impl cpui::App for ForkSyncApp {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        self.frames += 1;
        let now = Instant::now();
        if self.frames == 1 {
            log::info!(
                "cpui startup: {} ms",
                self.stats_started.elapsed().as_millis()
            );
        }
        let size = ui.window_size();
        if (self.viewport.0 - size.0).abs() > 0.5 || (self.viewport.1 - size.1).abs() > 0.5 {
            self.viewport = size;
            self.state.set_viewport_width(size.0);
        }
        self.pointer = ui.pointer();
        self.state.pump_events();
        self.state.expire_toast(now);
        self.process_effects(ui);
        self.table
            .layout(&self.state, self.viewport, self.nav_width());
        self.sync_palette();
        if self.state.settings.value.theme == ThemePref::System {
            let dark = ui.theme().is_dark();
            if dark != self.dark {
                self.dark = dark;
                self.palette = Palette::build(dark);
            }
        }
        let palette = self.palette;
        let scale = self.state.settings.value.font_scale;
        ui::begin_icon_motion_frame();
        ui::set_icon_motion_reduce(self.reduce_motion);
        let appearance = match self.state.settings.value.theme {
            ThemePref::System => cpui::Appearance::System,
            ThemePref::Light => cpui::Appearance::Light,
            ThemePref::Dark => cpui::Appearance::Dark,
        };
        if self.appearance != Some(appearance) {
            ui.set_appearance(appearance);
            self.appearance = Some(appearance);
        }
        if (self.theme_scale - scale).abs() > 0.001 {
            let (light, dark) = self.theme_pair();
            ui.set_themes(light, dark);
            self.theme_scale = scale;
        }
        if self.restore_maximized && self.frames <= 2 {
            ui.set_window_maximized(true);
            self.restore_maximized = false;
        }
        if !self.window_configured
            && let Some(hwnd) = crate::platform::find_main_window("GitHub Fork 同步")
        {
            crate::platform::configure_window(hwnd, self.dark, false);
            self.window_configured = true;
        }
        ui.column()
            .fill()
            .bg(palette.background)
            .text_color(palette.ink)
            .text_size(13.0 * scale)
            .children(|ui| {
                self.title_bar(ui);
                self.page(ui);
                self.overlays(ui);
            });
        if ui::icon_motion_active() {
            ui.request_repaint_after(Duration::from_millis(16));
        }
        self.observe_window(ui);
        self.handle_keys(ui);
        if self.state.loading || self.state.checking || self.state.syncing {
            ui.request_repaint_after(Duration::from_millis(16));
        }
        if self.state.toast.is_some() {
            ui.request_repaint_after(Duration::from_millis(100));
        }
        if let Some(save_at) = self.save_at {
            let delay = save_at.saturating_duration_since(now);
            ui.request_repaint_after(delay.max(Duration::from_millis(16)));
        }
        self.update_tooltip(ui);
    }

    fn close_requested(&mut self, _window: cpui::Window) -> bool {
        self.state.save_settings();
        true
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Segment {
    Full,
    WithoutCounts,
    Icons,
}

fn segment_style(width: f32, scale: f32) -> Segment {
    if width >= gfs_state::layout::SEGMENT_FULL_WIDTH * scale {
        Segment::Full
    } else if width >= gfs_state::layout::SEGMENT_WITHOUT_COUNTS_WIDTH * scale {
        Segment::WithoutCounts
    } else {
        Segment::Icons
    }
}

fn resolve_dark(pref: ThemePref, system_dark: bool) -> bool {
    match pref {
        ThemePref::System => system_dark,
        ThemePref::Light => false,
        ThemePref::Dark => true,
    }
}
