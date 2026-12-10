//! 状态机与 Slint 界面的桥。
//!
//! - [`commit`]：命令/事件之后同步 `Ui` 快照、执行副作用、推进动效与 Toast；
//! - 表格的列/行/滚动条快照在这里生成，命中测试走 [`crate::table::TableView`]；
//! - 页面入场（160ms 淡入上浮）与图标悬浮动效按 16ms 的定时器推进，无动效时停表；
//! - 运行时事件用 `async_channel` 的接收端异步等待，空闲时不轮询。

use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gfs_model::{SortKey, StatusFilter, StatusKind, format};
use gfs_runtime::{AppEvent, Phase};
use gfs_settings::{Page, SavedWindow, ThemePref};
use gfs_state::motion::Pose;
use gfs_state::{AppState, Effect, Icon, KeyMods};
use slint::winit_030::WinitWindowAccessor;
use slint::{ComponentHandle, Model as _, Timer};

use crate::icon_motion::Registry;
use crate::measure;
use crate::scroll::{Axis, ScrollState, thumb};
use crate::table::{Cursor, Metrics, Rect, TableView};
use crate::theme::{self, ThemeState};
use crate::{
    AppWindow, ColumnView, DetailView, DialogView, MenuRow, RowView, SettingsView, TableMenuView,
    Theme, ToastView, TokenCardView, TokenRow, Ui,
};

/// 页面入场时长，与 GPUI 的 `page_enter` 一致。
const ENTER_DURATION: Duration = Duration::from_millis(160);
/// 窗口边界停止变化后保存设置的延迟。
const SAVE_DELAY: Duration = Duration::from_millis(400);
/// 动效帧间隔（对齐 GPUI 的 60fps 请求动画帧节奏）。
const ANIMATION_INTERVAL: Duration = Duration::from_millis(16);
/// 悬停提示：进入控件 500ms 后出现，离开 300ms 后消失（与 GPUI Tooltip 一致）。
const TOOLTIP_SHOW_DELAY: Duration = Duration::from_millis(500);
const TOOLTIP_HIDE_DELAY: Duration = Duration::from_millis(300);
/// 令牌页的安全说明文字（用于测量换行后的高度）。
const TOKEN_NOTE: &str = "Token 仅以密文保存在 %APPDATA%\\github-fork-sync\\tokens.dat，所有请求只发送给 api.github.com。";

/// 换行后的精确高度：行数 × 字号行高。parley 的高度向上取整，直接用会在
/// 多张卡片叠加时累积出 1–2px 的偏移；这里先按行高还原行数再相乘。
fn wrapped_height(text: &str, size: f32, line_height: f32, width: f32) -> f32 {
    let measured = measure::block_height(text, theme::FAMILY_SANS, size, 400., width);
    let line = size * line_height;
    let lines = (measured / line - 0.02).round().max(1.);
    lines * line
}

/// 悬停提示的当前状态：由悬停控件的 enter/leave 驱动，定时器在 tick 中推进。
pub struct TooltipState {
    pub text: String,
    pub x: f32,
    pub y: f32,
    pub shown: bool,
    pub leaving: bool,
    pub deadline: Option<Instant>,
}

/// 各端 UI 共享的运行期状态。
pub struct Shared {
    pub state: AppState,
    pub ui: Option<slint::Weak<AppWindow>>,
    pub theme: ThemeState,
    pub system_dark: bool,
    pub dark: bool,
    pub mica: bool,
    pub reduce_motion: bool,
    pub window_bounds: Option<SavedWindow>,
    pub save_at: Option<Instant>,
    /// 视图层最近一次呈现的页面（用于判断是否需要重播入场）。
    pub page: Page,
    pub enter_started: Instant,
    pub motion: Registry,
    /// 持有焦点的文本输入框。
    pub typing: HashSet<String>,
    pub animation_scheduled: bool,
    pub toast_armed: Option<u64>,
    pub save_armed: bool,
    /// 窗口逻辑尺寸（随窗口事件更新）。
    pub viewport: (f32, f32),
    /// 最近一次指针位置（窗口逻辑坐标）。
    pub pointer: (f32, f32),
    pub layout: Metrics,
    pub table: TableView,
    /// 表格列/行模型：复用同一个模型实例，只对变化的行调用 set_row_data，
    /// 避免每次悬停或选中都重建整张表（重建会销毁并重建所有单元格）。
    pub columns_view: Vec<ColumnView>,
    pub rows_model: Option<Rc<slint::VecModel<RowView>>>,
    /// 已写入的令牌卡片与设置卡片高度；值未变时不重写模型。
    pub token_cards_view: Vec<TokenCardView>,
    pub card_heights: [f32; 4],
    pub details_scroll: ScrollState,
    pub details_body: Rect,
    /// 详情正文内容高度（Rust 用 parley 测量换行后的文本）。
    pub details_content_height: f32,
    /// 详情测量缓存：仓库 id + 详情栏宽度（1/10 px 精度）。
    pub details_measured: Option<(u64, i32, i32)>,
    pub details_heights_cached: (f32, f32),
    pub tokens_scroll: ScrollState,
    /// 令牌页滚动视口（窗口逻辑坐标）。
    pub tokens_body: Rect,
    pub tokens_content_height: f32,
    /// 令牌页安全说明卡片高度（文字换行高度 + 24 内边距 + 2 描边）。
    pub tokens_note_height: f32,
    /// 令牌页说明高度的测量缓存：(字号缩放, 可用宽度, 高度)。
    pub tokens_note_cache: Option<(f32, f32, f32)>,
    /// 指针是否停在令牌页的滚动条上。
    pub tokens_hover: bool,
    /// 令牌输入框当前是否掩码显示（仅界面状态）。
    pub token_masked: bool,
    /// 设置卡片高度的测量缓存：字号缩放 + 四张卡片高度。
    pub settings_heights: Option<(f32, [f32; 4])>,
    pub tooltip: Option<TooltipState>,
}

impl Shared {
    pub fn ui(&self) -> Option<AppWindow> {
        self.ui.as_ref().and_then(|weak| weak.upgrade())
    }

    /// 导航宽度（与 Slint 侧一致）。
    fn nav(&self) -> f32 {
        if self.state.nav_expanded {
            gfs_state::layout::NAV_WIDTH
        } else {
            gfs_state::layout::NAV_RAIL
        }
    }

    /// 重新计算表格、详情栏与令牌页的几何。
    pub fn reflow(&mut self) {
        self.table.layout(&self.state, self.viewport, self.nav());
        self.layout_details();
        self.layout_tokens();
    }

    /// 令牌页滚动视口与内容高度（行高常量与 Slint 侧保持一致）。
    fn layout_tokens(&mut self) {
        let m = self.layout;
        let nav = self.nav();
        let top = m.titlebar + m.padding + m.page_header + 12.;
        let bottom = self.viewport.1 - m.status - m.padding;
        self.tokens_body = Rect {
            x: nav + m.padding,
            y: top,
            w: (self.viewport.0 - nav - 2. * m.padding).max(0.),
            h: (bottom - top).max(0.),
        };
        // 与 Slint 页面的行高公式一致：卡片高度由缩放后的文字行高驱动。
        let scale = self.state.settings.value.font_scale;
        let title_line = 13. * scale * 1.4;
        let label_line = 11.5 * scale * 1.4;
        let section_line = 12. * scale * 1.4;
        let header_row = title_line.max(20.);
        let footer_row = label_line.max(32.);
        let footer_y = 13. + header_row + 12. + label_line + 4. + 32. + 12.;
        let add_height = footer_y + footer_row + 13.;
        let list_top = add_height + 12. + 4. + section_line + 4. + 12.;
        let count = self.state.vault.tokens.len() as f32;
        let list = if count == 0. {
            56. + 12.5 * scale * 1.4
        } else {
            count * 58. + (count - 1.) * 12.
        };
        let note_width = (self.tokens_body.w - 26.).max(1.);
        // parley 换行测量比较贵；宽度/缩放不变时复用上次结果。
        let note_height = match self.tokens_note_cache {
            Some((cached_scale, cached_width, height))
                if (cached_scale - scale).abs() < 0.001
                    && (cached_width - note_width).abs() < 0.5 =>
            {
                height
            }
            _ => {
                let height = wrapped_height(TOKEN_NOTE, 11.5 * scale, 1.4, note_width) + 26.;
                self.tokens_note_cache = Some((scale, note_width, height));
                height
            }
        };
        self.tokens_note_height = note_height;
        self.tokens_content_height = list_top + list + 20. + note_height;
        let max = (self.tokens_content_height - self.tokens_body.h).max(0.);
        if self.tokens_scroll.offset.y > max {
            self.tokens_scroll.scroll_to(Axis::Vertical, max, max);
        }
    }

    fn details_pane(&self) -> Rect {
        let m = self.layout;
        let nav = self.nav();
        let details = if self.state.settings.value.details_shown {
            self.state
                .clamp_details_width(self.state.settings.value.details_width)
        } else {
            0.
        };
        let left = nav + m.padding;
        let card_top = m.card_top();
        let card_height = (self.viewport.1 - m.status - m.padding - card_top).max(0.);
        Rect {
            x: left + (self.viewport.0 - nav - 2. * m.padding - details).max(0.),
            y: card_top,
            w: details,
            h: card_height,
        }
    }

    fn layout_details(&mut self) {
        let pane = self.details_pane();
        let (description_height, detail_height) = self.details_heights();
        let has_detail = self.details_texts().1.is_some();
        let has_homepage = self
            .state
            .detail_repo()
            .is_some_and(|row| row.homepage.is_some());
        // 与 GPUI 的详情正文高度公式一致。
        let content = 16.
            + 33.5
            + 12.
            + if has_detail {
                detail_height + 20. + 12.
            } else {
                0.
            }
            + 5. * 27.5
            + if has_homepage { 12. + 16.8 } else { 0. }
            + 32.;
        let header = 12. + 20. + 8. + description_height + 8. + 17. + 4. + 17. + 12. + 1.;
        let body_h = (pane.h - header - 56.).max(0.);
        self.details_body = Rect {
            x: pane.x,
            y: pane.y + header,
            w: pane.w,
            h: body_h,
        };
        self.details_content_height = content;
        let max = (content - body_h).max(0.);
        if self.details_scroll.offset.y > max {
            self.details_scroll.scroll_to(Axis::Vertical, max, max);
        }
    }

    /// 详情栏需要的两段文本：描述与失败详情。
    fn details_texts(&self) -> (String, Option<String>) {
        let Some(row) = self.state.detail_repo() else {
            return (String::new(), None);
        };
        let description = if row.description.is_empty() {
            "暂无描述".to_owned()
        } else {
            row.description.to_string()
        };
        let detail = self
            .state
            .status_of(row.id)
            .and_then(|status| status.detail.as_ref().map(|detail| detail.to_string()));
        (description, detail)
    }

    /// 描述与详情框文本换行后的高度（缓存：同一仓库与宽度只测一次）。
    fn details_heights(&mut self) -> (f32, f32) {
        let Some(row) = self.state.detail_repo() else {
            return (0., 0.);
        };
        let width = (self.details_pane().w - 32.).max(0.);
        let scale = self.state.settings.value.font_scale;
        let key = (row.id, (width * 10.) as i32, (scale * 1000.) as i32);
        if self.details_measured == Some(key) {
            return self.details_heights_cached;
        }
        let (description, detail) = self.details_texts();
        let description_height = if width > 0. {
            measure::block_height(&description, theme::FAMILY_SANS, 12. * scale, 400., width)
        } else {
            0.
        };
        let detail_height = match detail.as_deref() {
            Some(detail) if width > 0. => measure::block_height(
                detail,
                theme::FAMILY_SANS,
                11.5 * scale,
                400.,
                (width - 30.).max(1.),
            ),
            _ => 0.,
        };
        self.details_measured = Some(key);
        self.details_heights_cached = (description_height, detail_height);
        (description_height, detail_height)
    }

    pub fn sync(&mut self) {
        let Some(ui) = self.ui() else { return };
        self.reflow();
        let g = ui.global::<Ui>();
        let state = &self.state;
        g.set_page(page_index(state.page));
        g.set_nav_expanded(state.nav_expanded);
        let token = state.active_token_name().unwrap_or_default().to_owned();
        g.set_active_token(token.as_str().into());
        g.set_has_token(!token.is_empty());
        g.set_has_tokens(!state.vault.tokens.is_empty());
        g.set_token_menu_open(state.token_menu_open);
        if g.get_query().as_str() != state.query {
            g.set_query(state.query.as_str().into());
        }
        g.set_query_filled(!state.query.trim().is_empty());
        g.set_viewport_width(self.viewport.0);
        g.set_viewport_height(self.viewport.1);
        g.set_status_left(
            format!(
                "{} 个仓库 / {} 个 Fork",
                state.repos.len(),
                state.repos.iter().filter(|row| row.fork).count()
            )
            .into(),
        );
        g.set_status_selected(
            format!(
                "已选 {} · {} 并发",
                state.sync_selected.len(),
                state.settings.value.concurrency
            )
            .into(),
        );
        let (progress, share) = match state.progress {
            Some((phase, done, total)) => {
                let (verb, gerund) = match phase {
                    Phase::Check => ("检查", "检查中"),
                    Phase::Sync => ("同步", "同步中"),
                };
                (
                    format!("{verb} {done}/{total} {gerund}"),
                    if total == 0 {
                        0.
                    } else {
                        done as f32 / total as f32
                    },
                )
            }
            None => (String::new(), 0.),
        };
        g.set_status_progress(progress.as_str().into());
        g.set_progress_share(share);
        g.set_reduced_motion(self.reduce_motion);
        self.sync_repos(&g);
        self.sync_tokens(&g);
        self.sync_overlays(&g);
    }

    /// 令牌页与设置页快照。输入框草稿不在这里写回：用户键入的值只在
    /// 编辑/取消/保存回调里重置，避免任意同步清空正在输入的文本。
    fn sync_tokens(&mut self, g: &Ui) {
        // 设置卡片高度：提示文字在 220px 列内换行（关于卡片 400px）。
        let scale = self.state.settings.value.font_scale;
        let heights = match self.settings_heights {
            Some((cached, heights)) if (cached - scale).abs() < 0.001 => heights,
            _ => {
                let hints = [
                    ("跟随系统或固定亮/暗主题", 220.),
                    ("调整整个界面的字号与布局比例", 220.),
                    ("检查与同步时同时请求的仓库数量", 220.),
                    ("Rust + Slint · Windows 原生单文件应用", 400.),
                ];
                let mut heights = [0.; 4];
                for (index, (hint, width)) in hints.iter().enumerate() {
                    heights[index] = 26.
                        + 13. * scale * 1.4
                        + 4.
                        + wrapped_height(hint, 12. * scale, 1.4, *width);
                }
                self.settings_heights = Some((scale, heights));
                heights
            }
        };
        if heights != self.card_heights {
            self.card_heights = heights;
            let height_model: Vec<f32> = heights.to_vec();
            g.set_settings_card_heights(slint::ModelRc::new(slint::VecModel::from(height_model)));
        }
        let state = &self.state;
        let active = state.vault.active_id.as_deref();
        let revealed = state.revealed_token.as_deref();
        let cards: Vec<TokenCardView> = state
            .vault
            .tokens
            .iter()
            .map(|token| TokenCardView {
                id: token.id.as_str().into(),
                name: token.name.as_str().into(),
                value: if revealed == Some(token.id.as_str()) {
                    token.value.as_str().into()
                } else {
                    format::mask_token(&token.value).into()
                },
                active: active == Some(token.id.as_str()),
                revealed: revealed == Some(token.id.as_str()),
            })
            .collect();
        // 令牌卡片同样复用模型：重写会让卡片整体重建（悬停/滚动时抖动）。
        let cards_changed = cards.len() != self.token_cards_view.len()
            || cards
                .iter()
                .zip(&self.token_cards_view)
                .any(|(new, old)| !token_card_eq(new, old));
        if cards_changed {
            self.token_cards_view = cards.clone();
            g.set_token_cards(slint::ModelRc::new(slint::VecModel::from(cards)));
        }
        g.set_editing_token(state.editing_token.is_some());
        g.set_token_masked(self.token_masked);
        let scale = state.settings.value.font_scale;
        g.set_settings(SettingsView {
            theme_index: match state.settings.value.theme {
                ThemePref::System => 0,
                ThemePref::Light => 1,
                ThemePref::Dark => 2,
            },
            scale_index: if (scale - 1.).abs() < 0.01 {
                0
            } else if (scale - 1.1).abs() < 0.01 {
                1
            } else {
                2
            },
            concurrency_index: match state.settings.value.concurrency {
                2 => 0,
                4 => 1,
                _ => 2,
            },
        });
        // 令牌页滚动条（10px 覆盖式，与详情栏同一套几何）。
        let max = (self.tokens_content_height - self.tokens_body.h).max(0.);
        g.set_tokens_note_height(self.tokens_note_height);
        g.set_tokens_scroll_y(self.tokens_scroll.offset.y);
        g.set_tokens_scroll_visible(max > 0.5);
        g.set_tokens_scroll_hover(self.tokens_hover);
        match thumb(
            self.tokens_scroll.offset.y,
            max,
            self.tokens_body.h,
            self.tokens_body.h,
            self.tokens_content_height,
        ) {
            Some((start, length)) => {
                g.set_tokens_scroll_thumb(start);
                g.set_tokens_scroll_length(length);
            }
            None => {
                g.set_tokens_scroll_thumb(0.);
                g.set_tokens_scroll_length(0.);
            }
        }
    }

    /// 鼠标按下时立刻收起提示（GPUI 的 Tooltip 也不会跨过点击保留）。
    fn hide_tooltip(&mut self) {
        if self.tooltip.take().is_some()
            && let Some(ui) = self.ui()
        {
            ui.global::<Ui>().set_tooltip_visible(false);
        }
    }

    /// 控件悬停提示：进入时排 500ms 后显示；离开时若已显示则 300ms 后隐藏。
    pub fn tooltip_hover(&mut self, text: &str, x: f32, y: f32, entered: bool) {
        if text.is_empty() {
            return;
        }
        let now = Instant::now();
        if entered {
            let same = self
                .tooltip
                .as_ref()
                .is_some_and(|state| state.text == text);
            if !same {
                self.tooltip = Some(TooltipState {
                    text: text.to_owned(),
                    x,
                    y,
                    shown: false,
                    leaving: false,
                    deadline: Some(now + TOOLTIP_SHOW_DELAY),
                });
                if let Some(ui) = self.ui() {
                    ui.global::<Ui>().set_tooltip_visible(false);
                }
            } else if let Some(state) = self.tooltip.as_mut() {
                state.leaving = false;
                state.x = x;
                state.y = y;
                if !state.shown {
                    state.deadline = Some(now + TOOLTIP_SHOW_DELAY);
                }
            }
        } else if let Some(state) = self.tooltip.as_mut()
            && state.text == text
        {
            if state.shown {
                state.leaving = true;
                state.deadline = Some(now + TOOLTIP_HIDE_DELAY);
            } else {
                self.tooltip = None;
            }
        }
    }

    /// 字号缩放后重新读取与主题相关的布局常量（状态栏高度随字号变化）。
    pub fn refresh_metrics(&mut self) {
        let Some(ui) = self.ui() else { return };
        let t = ui.global::<Theme>();
        self.layout = Metrics {
            titlebar: t.get_titlebar_height(),
            status: t.get_status_height(),
            page_header: t.get_page_header_height(),
            metrics_band: t.get_metrics_height(),
            row: t.get_row_height(),
            header: t.get_header_height(),
            toolbar: t.get_toolbar_height(),
            padding: gfs_state::layout::PAGE_PADDING,
        };
        self.table.metrics = self.layout;
    }

    /// 浮层快照：Token 下拉、右键菜单、对话框与 Toast。
    fn sync_overlays(&mut self, g: &Ui) {
        let active = self.state.vault.active_id.clone();
        let tokens: Vec<TokenRow> = self
            .state
            .vault
            .tokens
            .iter()
            .map(|token| TokenRow {
                name: token.name.as_str().into(),
                selected: active.as_deref() == Some(token.id.as_str()),
            })
            .collect();
        g.set_token_rows(slint::ModelRc::new(slint::VecModel::from(tokens)));

        // 右键菜单：与 GPUI 相同的位置钳制与子菜单翻边。
        const MENU_WIDTH: f32 = 250.;
        const SUB_GAP: f32 = 4.;
        let (vw, vh) = self.viewport;
        match &self.state.table_menu {
            Some(menu) => {
                let (rows, height) = menu_rows(&menu.items);
                let x = menu.position.0.clamp(4., (vw - MENU_WIDTH - 4.).max(4.));
                let y = menu.position.1.clamp(4., (vh - height - 4.).max(4.));
                let sub = menu
                    .open_sub
                    .and_then(|index| menu.items.get(index))
                    .filter(|item| !item.children.is_empty())
                    .map(|item| {
                        let (sub_rows, sub_height) = menu_rows(&item.children);
                        let sub_x = if x + MENU_WIDTH + SUB_GAP + MENU_WIDTH <= vw {
                            x + MENU_WIDTH + SUB_GAP
                        } else {
                            (x - MENU_WIDTH - SUB_GAP).max(4.)
                        };
                        let sub_y = (y + item_top(&menu.items, menu.open_sub.unwrap_or(0)))
                            .clamp(4., (vh - sub_height - 4.).max(4.));
                        (sub_rows, sub_height, sub_x, sub_y)
                    });
                let (sub_rows, sub_height, sub_x, sub_y) = match sub {
                    Some((rows, height, x, y)) => (rows, height, x, y),
                    None => (Vec::new(), 0., 0., 0.),
                };
                g.set_menu_rows(slint::ModelRc::new(slint::VecModel::from(rows)));
                g.set_menu_sub_rows(slint::ModelRc::new(slint::VecModel::from(sub_rows)));
                g.set_table_menu(TableMenuView {
                    visible: true,
                    x,
                    y,
                    width: MENU_WIDTH,
                    height,
                    sub_x,
                    sub_y,
                    sub_height,
                });
            }
            None => {
                g.set_table_menu(TableMenuView {
                    visible: false,
                    x: 0.,
                    y: 0.,
                    width: MENU_WIDTH,
                    height: 0.,
                    sub_x: 0.,
                    sub_y: 0.,
                    sub_height: 0.,
                });
            }
        }

        // 对话框：文案与 GPUI 一致。
        match &self.state.dialog {
            Some(dialog) => {
                let (title, body, confirm, danger, icon) = match &dialog.kind {
                    gfs_state::DialogKind::SyncConfirm => (
                        "同步选中的 Fork".to_owned(),
                        format!(
                            "确定同步 {} 个 Fork？

将把它们的默认分支更新到上游最新；如果 Fork 有本地改动，可能产生合并提交或冲突。",
                            dialog.count
                        ),
                        "开始同步",
                        false,
                        Icon::GitFork,
                    ),
                    gfs_state::DialogKind::DeleteToken { name, .. } => (
                        "删除 Token".to_owned(),
                        format!("确定删除「{name}」？此操作无法撤销。"),
                        "删除",
                        true,
                        Icon::TriangleAlert,
                    ),
                };
                let width = 440.;
                let body_height = measure::block_height_with(
                    &body,
                    theme::FAMILY_SANS,
                    12.5,
                    400.,
                    1.6,
                    width - 40.,
                );
                let height = 20. + 20. + 16. + body_height + 16. + 32. + 20.;
                g.set_dialog(DialogView {
                    visible: true,
                    title: title.as_str().into(),
                    body: body.as_str().into(),
                    body_height,
                    confirm: confirm.into(),
                    danger,
                    icon_id: icon.id(),
                    width,
                    height,
                });
            }
            None => {
                g.set_dialog(DialogView {
                    visible: false,
                    title: "".into(),
                    body: "".into(),
                    body_height: 0.,
                    confirm: "".into(),
                    danger: false,
                    icon_id: 0,
                    width: 440.,
                    height: 0.,
                });
            }
        }

        // Toast：高度按正文换行测量。
        match &self.state.toast {
            Some(toast) => {
                let kind = match toast.kind {
                    gfs_state::ToastKind::Info => 0,
                    gfs_state::ToastKind::Success => 1,
                    gfs_state::ToastKind::Error => 2,
                };
                let text_height = measure::block_height_with(
                    &toast.text,
                    theme::FAMILY_SANS,
                    12.,
                    400.,
                    1.45,
                    360. - 24. - 14. - 8.,
                );
                let height = (text_height.max(14.) + 24.).max(38.);
                g.set_toast(ToastView {
                    visible: true,
                    kind,
                    text: toast.text.as_str().into(),
                    height,
                });
            }
            None => {
                g.set_toast(ToastView {
                    visible: false,
                    kind: 0,
                    text: "".into(),
                    height: 0.,
                });
            }
        }
    }

    /// 仓库页的全部快照：指标带、工具栏、表格与详情栏。
    fn sync_repos(&mut self, g: &Ui) {
        let state = &self.state;
        let forks = state.repos.iter().filter(|row| row.fork).count();
        g.set_metric_repos(state.repos.len().to_string().into());
        g.set_metric_forks(forks.to_string().into());
        g.set_metric_behind(state.counts.behind.to_string().into());
        g.set_metric_selected(state.sync_selected.len().to_string().into());
        g.set_only_forks(state.only_forks);
        g.set_filter_index(filter_index(state.filter));
        g.set_count_all(state.counts.all as i32);
        g.set_count_behind(state.counts.behind as i32);
        g.set_count_ahead(state.counts.ahead as i32);
        g.set_count_latest(state.counts.latest as i32);
        g.set_count_problem(state.counts.problem as i32);
        g.set_loading(state.loading);
        g.set_checking(state.checking);
        g.set_syncing(state.syncing);
        g.set_has_repos(!state.repos.is_empty());
        g.set_sync_count(state.sync_selected.len() as i32);
        let scale = self.state.settings.value.font_scale;
        let table_width = self.table.rect.w.max(0.);
        g.set_segment_level(segment_level(table_width, scale));
        g.set_toolbar_compact(table_width < 980. * scale);
        g.set_details_shown(state.settings.value.details_shown);
        g.set_details_width(self.details_pane().w);
        g.set_details_dragging(state.details_drag.is_some());
        g.set_no_token_state(state.vault.active().is_none() && !state.fixture);

        // 表格几何与滚动。
        if let Some(row) = self.state.take_scroll_target() {
            self.table.scroll_to_row(row);
        }
        let offset = self.table.scroll.offset;
        g.set_table_scroll_x(offset.x);
        g.set_table_scroll_y(offset.y);
        g.set_table_fixed_width(self.table.fixed_width);
        g.set_hover_row(self.table.hover_row.map_or(-1, |row| row as i32));
        g.set_hover_column(self.table.hover_column.map_or(-1, |column| column as i32));
        g.set_homepage_hover_row(self.table.homepage_hover_row.map_or(-1, |row| row as i32));
        g.set_table_cursor(match self.table.cursor {
            Cursor::ResizeHorizontal => 1,
            Cursor::Pointer => 2,
            Cursor::Default => 0,
        });
        g.set_table_empty(
            self.state.table.is_empty()
                && !self.state.loading
                && !(self.state.vault.active().is_none() && !self.state.fixture),
        );
        g.set_all_selected(self.state.all_visible_selected());
        g.set_some_selected(self.state.selected_visible_count() > 0);
        g.set_column_pressed(self.table.resize.is_some());
        let edge_x = self
            .table
            .edge_hover
            .or(self.table.edge_drag)
            .filter(|index| *index < self.table.columns.len())
            .map(|index| self.table.column_x(index) + self.table.columns[index].width - 1.);
        g.set_column_edge_x(edge_x.unwrap_or(-1.));
        g.set_column_edge_dragging(self.table.edge_drag.is_some());
        self.sync_columns(g);
        self.sync_rows(g);
        self.sync_scrollbars(g);
        self.sync_details(g);
    }

    fn sync_columns(&mut self, g: &Ui) {
        let state = &self.state;
        let table = &state.table;
        let mut columns: Vec<ColumnView> = Vec::with_capacity(self.table.columns.len());
        for (index, column) in self.table.columns.iter().enumerate() {
            let (summary, has_summary) = match column.key.as_str() {
                "name" => (table.name_summary.to_string(), true),
                "status" => (table.behind_summary.to_string(), true),
                "updated" => (table.updated_summary.to_string(), true),
                _ => (String::new(), false),
            };
            let active = sort_key_for(&column.key).is_some_and(|sort| sort == state.sort.key);
            columns.push(ColumnView {
                index: index as i32,
                key: column.key.as_str().into(),
                label: column.label.into(),
                x: self.table.column_x(index),
                width: column.width,
                fixed: column.fixed_left,
                summary: summary.as_str().into(),
                has_summary,
                right: matches!(column.key.as_str(), "status" | "updated"),
                active,
                descending: active && state.sort.descending,
            });
        }
        // 列只在宽度/排序/汇总变化时重写模型；每次同步都重置会重建表头并按
        // 新模型重新绑定，悬停或选中时白做一轮。
        let changed = columns.len() != self.columns_view.len()
            || columns
                .iter()
                .zip(&self.columns_view)
                .any(|(new, old)| !column_eq(new, old));
        if changed {
            self.columns_view = columns.clone();
            g.set_columns(slint::ModelRc::new(slint::VecModel::from(columns)));
        }
    }

    fn sync_rows(&mut self, g: &Ui) {
        let state = &self.state;
        let table = &state.table;
        let scroll_y = self.table.scroll.offset.y;
        let row_height = self.table.metrics.row;
        let first = (scroll_y / row_height).floor().max(0.) as usize;
        let visible = (self.table.body.h / row_height).ceil() as usize + 2;
        let last = (first + visible).min(table.len());
        let detail_id = state.detail_id;
        let mut rows: Vec<RowView> = Vec::with_capacity(last.saturating_sub(first));
        for index in first..last {
            let Some(cells) = table.cells.get(index) else {
                continue;
            };
            let y = index as f32 * row_height - scroll_y;
            rows.push(RowView {
                index: index as i32,
                y,
                detail: detail_id == Some(cells.id),
                checked: state.sync_selected.contains(&cells.id),
                name: cells.name.as_ref().into(),
                owner: cells.owner.as_ref().into(),
                fork: cells.fork,
                status: cells.status_text.as_ref().into(),
                kind: status_kind_index(cells.status_kind),
                updated: cells.updated.as_ref().into(),
                description: cells
                    .description
                    .as_ref()
                    .map(|text| text.to_string())
                    .unwrap_or_default()
                    .into(),
                homepage_label: cells
                    .homepage
                    .as_ref()
                    .map(|(label, _)| label.to_string())
                    .unwrap_or_default()
                    .into(),
                has_homepage: cells.homepage.is_some(),
            });
        }
        // 复用同一个模型：只对变化的行调用 set_row_data。整模型重建会销毁并
        // 重建所有已实例化的行与单元格，是点击行打开详情栏时卡顿的主因。
        match &self.rows_model {
            Some(model) if model.row_count() == rows.len() => {
                for (index, row) in rows.into_iter().enumerate() {
                    let changed = !model.row_data(index).is_some_and(|old| row_eq(&old, &row));
                    if changed {
                        model.set_row_data(index, row);
                    }
                }
            }
            _ => {
                let model = Rc::new(slint::VecModel::from(rows));
                self.rows_model = Some(model.clone());
                g.set_rows(slint::ModelRc::from(model));
            }
        }
    }

    fn sync_scrollbars(&mut self, g: &Ui) {
        let vertical = self.table.vertical_thumb();
        g.set_v_scroll_visible(vertical.is_some());
        match vertical {
            Some((start, length)) => {
                g.set_v_scroll_thumb(start);
                g.set_v_scroll_length(length);
            }
            None => {
                g.set_v_scroll_thumb(0.);
                g.set_v_scroll_length(0.);
            }
        }
        let over_v = self.table.max_y() > 0.
            && self.pointer.0 >= self.table.rect.right() - 10.
            && self.pointer.1 >= self.table.body.y
            && self.pointer.1 < self.table.body.bottom();
        g.set_v_scroll_hover(self.table.scroll.v_drag || over_v);
        let horizontal = self.table.horizontal_thumb();
        g.set_h_scroll_visible(horizontal.is_some());
        match horizontal {
            Some((start, length)) => {
                g.set_h_scroll_thumb(start);
                g.set_h_scroll_length(length);
            }
            None => {
                g.set_h_scroll_thumb(0.);
                g.set_h_scroll_length(0.);
            }
        }
        let over_h = self.table.max_x() > 0.
            && self.pointer.1 >= self.table.rect.bottom() - 10.
            && self.pointer.0 >= self.table.rect.x
            && self.pointer.0 < self.table.rect.right() - 10.;
        g.set_h_scroll_hover(self.table.scroll.h_drag || over_h);
    }

    fn sync_details(&mut self, g: &Ui) {
        let state = &self.state;
        let row = state.detail_repo().cloned();
        match row {
            None => {
                g.set_detail(DetailView {
                    open: false,
                    fork: false,
                    full_name: "".into(),
                    description: "".into(),
                    description_height: 0.,
                    detail_height: 0.,
                    has_upstream: false,
                    upstream_url: "".into(),
                    repo_url: "".into(),
                    status_text: "".into(),
                    status_kind: 0,
                    has_detail: false,
                    detail: "".into(),
                    default_branch: "".into(),
                    upstream: "".into(),
                    language: "".into(),
                    stars: "".into(),
                    latest: "".into(),
                    homepage: "".into(),
                    homepage_label: "".into(),
                    has_homepage: false,
                    content_height: 0.,
                });
                g.set_details_v_scroll_visible(false);
            }
            Some(row) => {
                let status = state.status_of(row.id).cloned();
                let (description_height, detail_height) = self.details_heights();
                let (description, detail) = self.details_texts();
                let status_text = status
                    .as_ref()
                    .map(|status| status.text.to_string())
                    .unwrap_or_else(|| "未检查".to_owned());
                let upstream_url = row
                    .parent_full_name
                    .as_ref()
                    .map(|name| format!("https://github.com/{name}"))
                    .unwrap_or_default();
                let homepage = row
                    .homepage
                    .as_ref()
                    .map(|url| url.to_string())
                    .unwrap_or_default();
                let homepage_label = row
                    .homepage
                    .as_ref()
                    .map(|url| {
                        gfs_model::format::homepage_label(url).unwrap_or_else(|| url.to_string())
                    })
                    .unwrap_or_default();
                let upstream = row
                    .parent_full_name
                    .as_ref()
                    .map(|name| name.to_string())
                    .unwrap_or_else(|| "—".to_owned());
                let language = row
                    .language
                    .as_ref()
                    .map(|language| language.to_string())
                    .unwrap_or_else(|| "—".to_owned());
                let latest = row
                    .latest_commit_at
                    .map_or_else(|| "—".to_owned(), gfs_model::format::absolute_time);
                let detail_open = detail.is_some();
                g.set_detail(DetailView {
                    open: true,
                    fork: row.fork,
                    full_name: row.full_name.as_ref().into(),
                    description: description.as_str().into(),
                    description_height,
                    detail_height,
                    has_upstream: row.parent_full_name.is_some(),
                    upstream_url: upstream_url.as_str().into(),
                    repo_url: row.html_url.as_ref().into(),
                    status_text: status_text.as_str().into(),
                    status_kind: status
                        .as_ref()
                        .map_or(0, |status| status_kind_index(status.kind)),
                    has_detail: detail_open,
                    detail: detail.unwrap_or_default().into(),
                    default_branch: row.default_branch.as_ref().into(),
                    upstream: upstream.as_str().into(),
                    language: language.as_str().into(),
                    stars: row.stars.to_string().into(),
                    latest: latest.as_str().into(),
                    homepage: homepage.as_str().into(),
                    homepage_label: homepage_label.as_str().into(),
                    has_homepage: row.homepage.is_some(),
                    content_height: self.details_content_height,
                });
                g.set_details_scroll_y(self.details_scroll.offset.y);
                let body_h = self.details_body.h;
                let content = self.details_content_height.max(body_h);
                let thumb = thumb(
                    self.details_scroll.offset.y,
                    (self.details_content_height - body_h).max(0.),
                    body_h,
                    body_h,
                    content,
                );
                g.set_details_v_scroll_visible(thumb.is_some());
                match thumb {
                    Some((start, length)) => {
                        g.set_details_scroll_thumb(start);
                        g.set_details_scroll_length(length);
                    }
                    None => {
                        g.set_details_scroll_thumb(0.);
                        g.set_details_scroll_length(0.);
                    }
                }
                let over = self.details_scroll.v_drag
                    || (body_h > 0.
                        && self.pointer.0 >= self.details_body.right() - 10.
                        && self.details_body.contains(self.pointer));
                g.set_details_scroll_hover(over);
            }
        }
    }

    /// 命令后的内部收尾：页面变化时重播入场、同步快照、执行副作用。
    fn settle(&mut self) {
        if self.page != self.state.page {
            self.page = self.state.page;
            self.enter_started = Instant::now();
            if self.tooltip.take().is_some()
                && let Some(ui) = self.ui()
            {
                ui.global::<Ui>().set_tooltip_visible(false);
            }
        }
        self.sync();
        self.run_effects();
    }

    fn run_effects(&mut self) {
        let effects = self.state.take_effects();
        for effect in effects {
            match effect {
                Effect::OpenUrl(url) => crate::platform::open_url(&url),
                Effect::CopyText(text) => crate::platform::copy_text(&text),
                Effect::FocusSearch => {
                    if let Some(ui) = self.ui() {
                        ui.invoke_focus_search();
                    }
                }
                Effect::FitColumn(key) => self.fit_column(&key),
            }
        }
    }

    /// 列宽自适应：标题/汇总与全部单元格里最宽的内容 + 2 + 20（与 GPUI 一致）。
    fn fit_column(&mut self, key: &str) {
        let Some(column) = self
            .state
            .columns()
            .into_iter()
            .find(|column| column.key == key)
        else {
            return;
        };
        let scale = self.state.settings.value.font_scale;
        let mut width = measure::text_width(
            gfs_state::column_label(key),
            theme::FAMILY_SANS,
            12. * scale,
            400.,
        );
        if sort_key_for(key).is_some() {
            width += 14.;
        }
        let summary = match key {
            "name" => Some(self.state.table.name_summary.to_string()),
            "status" => Some(self.state.table.behind_summary.to_string()),
            "updated" => Some(self.state.table.updated_summary.to_string()),
            _ => None,
        };
        if let Some(summary) = summary {
            width = width.max(measure::text_width(
                &summary,
                theme::FAMILY_DISPLAY,
                15. * scale,
                400.,
            ));
        }
        let mut widest: f32 = 0.;
        for cells in self.state.table.cells.iter() {
            let cell = match key {
                "name" => {
                    let name =
                        measure::text_width(&cells.name, theme::FAMILY_SANS, 13. * scale, 400.);
                    let owner =
                        measure::text_width(&cells.owner, theme::FAMILY_SANS, 12. * scale, 400.);
                    16. + 8. + name + 6. + owner
                }
                "status" => {
                    7. + 7.
                        + measure::text_width(
                            &cells.status_text,
                            theme::FAMILY_SANS,
                            12. * scale,
                            400.,
                        )
                }
                "updated" => {
                    measure::text_width(&cells.updated, theme::FAMILY_SANS, 12. * scale, 400.)
                }
                "description" => measure::text_width(
                    cells.description.as_deref().unwrap_or("—"),
                    theme::FAMILY_SANS,
                    12. * scale,
                    400.,
                ),
                "homepage" => measure::text_width(
                    cells
                        .homepage
                        .as_ref()
                        .map(|(label, _)| &**label)
                        .unwrap_or("—"),
                    theme::FAMILY_SANS,
                    12. * scale,
                    400.,
                ),
                _ => 0.,
            };
            widest = widest.max(cell);
        }
        let content = (width.max(widest) + 2.).ceil();
        let padded = content + 20.;
        let final_width = padded.clamp(column.min_width, column.max_width);
        self.state.set_column_width(key, final_width);
    }

    pub fn pointer(&mut self, x: f32, y: f32) {
        let Some(ui) = self.ui() else { return };
        let g = ui.global::<Ui>();
        g.set_pointer_x(x);
        g.set_pointer_y(y);
    }

    pub fn set_maximized(&mut self, maximized: bool) {
        if let Some(ui) = self.ui() {
            ui.global::<Ui>().set_maximized(maximized);
        }
    }

    pub fn system_theme_changed(&mut self, system_dark: bool) {
        self.system_dark = system_dark;
        if self.state.settings.value.theme == ThemePref::System {
            self.apply_theme(system_dark);
        }
    }

    pub fn apply_theme(&mut self, dark: bool) {
        self.dark = dark;
        self.theme = ThemeState::new(dark, self.state.settings.value.font_scale);
        if let Some(ui) = self.ui() {
            self.theme.push(&ui);
        }
        self.motion.set_still(self.reduce_motion);
    }

    pub fn toggle_theme(&mut self) {
        let next = if self.state.settings.value.theme == ThemePref::Dark {
            ThemePref::Light
        } else {
            ThemePref::Dark
        };
        self.state.set_theme(next);
        self.apply_theme(resolve_dark(next, self.system_dark));
    }

    pub fn toggle_maximize(&mut self) {
        if let Some(ui) = self.ui() {
            ui.window().with_winit_window(|window| {
                let maximized = window.is_maximized();
                window.set_maximized(!maximized);
            });
        }
    }

    pub fn minimize(&mut self) {
        if let Some(ui) = self.ui() {
            ui.window()
                .with_winit_window(|window| window.set_minimized(true));
        }
    }

    pub fn close_window(&mut self) {
        self.state.save_settings();
        let _ = slint::quit_event_loop();
    }

    /// 窗口外框（逻辑坐标）变化：最大化时保留上次窗口化尺寸。
    pub fn window_bounds_changed(&mut self, outer: (f32, f32), size: (f32, f32), maximized: bool) {
        let mut bounds = SavedWindow {
            x: outer.0,
            y: outer.1,
            width: size.0,
            height: size.1,
            maximized,
        };
        if maximized && let Some(last) = self.window_bounds.as_ref() {
            bounds.x = last.x;
            bounds.y = last.y;
            bounds.width = last.width;
            bounds.height = last.height;
        }
        let changed = self.window_bounds.as_ref().is_none_or(|last| {
            (last.x - bounds.x).abs() > 0.5
                || (last.y - bounds.y).abs() > 0.5
                || (last.width - bounds.width).abs() > 0.5
                || (last.height - bounds.height).abs() > 0.5
                || last.maximized != bounds.maximized
        });
        if !changed {
            return;
        }
        self.window_bounds = Some(bounds);
        self.state.set_window_bounds(bounds);
        self.save_at = Some(Instant::now() + SAVE_DELAY);
    }

    fn animation_active(&self, now: Instant) -> bool {
        (!self.reduce_motion && now.saturating_duration_since(self.enter_started) < ENTER_DURATION)
            || self.motion.playing(now).is_some()
            || self.table.scroll.active()
            || self.details_scroll.active()
            || self.tokens_scroll.active()
            || self
                .tooltip
                .as_ref()
                .is_some_and(|state| state.deadline.is_some())
    }
}

/// 命令/事件之后调用：同步界面、执行副作用、推进动效、订阅 Toast 与窗口保存。
pub fn commit(shared: &Rc<RefCell<Shared>>) {
    shared.borrow_mut().settle();
    ensure_animations(shared);
    arm_toast(shared);
    arm_window_save(shared);
}

/// 注册全部界面回调。
pub fn bind(ui: &AppWindow, shared: &Rc<RefCell<Shared>>) {
    let g = ui.global::<Ui>();

    {
        let shared = shared.clone();
        g.on_set_page(move |page| {
            let page = page_from_index(page);
            {
                let mut app = shared.borrow_mut();
                if app.state.page != page {
                    app.state.set_page(page);
                }
            }
            commit(&shared);
        });
    }
    {
        let shared = shared.clone();
        g.on_toggle_nav(move || {
            shared.borrow_mut().state.toggle_nav();
            commit(&shared);
        });
    }
    {
        let shared = shared.clone();
        g.on_toggle_theme(move || {
            shared.borrow_mut().toggle_theme();
            commit(&shared);
        });
    }
    {
        let shared = shared.clone();
        g.on_toggle_token_menu(move || {
            shared.borrow_mut().state.toggle_token_menu();
            commit(&shared);
        });
    }
    {
        let shared = shared.clone();
        g.on_close_token_menu(move || {
            shared.borrow_mut().state.close_token_menu();
            commit(&shared);
        });
    }
    {
        let shared = shared.clone();
        g.on_query_changed(move |query| {
            let mut app = shared.borrow_mut();
            app.state.query = query.to_string();
            app.state.query_changed();
            drop(app);
            commit(&shared);
        });
    }
    {
        let shared = shared.clone();
        g.on_clear_search(move || {
            shared.borrow_mut().state.clear_search();
            commit(&shared);
        });
    }
    {
        let shared = shared.clone();
        g.on_minimize(move || shared.borrow_mut().minimize());
    }
    {
        let shared = shared.clone();
        g.on_toggle_maximize(move || shared.borrow_mut().toggle_maximize());
    }
    {
        let shared = shared.clone();
        g.on_close_window(move || shared.borrow_mut().close_window());
    }
    {
        let shared = shared.clone();
        g.on_begin_resize(move |direction| {
            let direction = resize_direction(direction);
            if let Some(ui) = shared.borrow().ui() {
                ui.window().with_winit_window(|window| {
                    let _ = window.drag_resize_window(direction);
                });
            }
        });
    }
    {
        let shared = shared.clone();
        g.on_icon_hover(move |control, id, hovered| {
            let Some(icon) = Icon::from_id(id) else {
                return;
            };
            shared
                .borrow_mut()
                .motion
                .hover(control.as_str(), icon, hovered);
            ensure_animations(&shared);
        });
    }
    {
        let shared = shared.clone();
        g.on_icon_enter(move |control, id| {
            let Some(icon) = Icon::from_id(id) else {
                return;
            };
            shared.borrow_mut().motion.enter(control.as_str(), icon);
            ensure_animations(&shared);
        });
    }
    {
        let shared = shared.clone();
        g.on_text_focus(move |control, focused| {
            let typing = {
                let mut app = shared.borrow_mut();
                if focused {
                    app.typing.insert(control.to_string());
                } else {
                    app.typing.remove(control.as_str());
                }
                !app.typing.is_empty()
            };
            if let Some(ui) = shared.borrow().ui() {
                ui.global::<Ui>().set_typing(typing);
            }
        });
    }
    // —— 仓库页
    {
        let shared = shared.clone();
        g.on_reload_repos(move || {
            shared.borrow_mut().state.load_repos();
            commit(&shared);
        });
    }
    {
        let shared = shared.clone();
        g.on_set_only_forks(move |only| {
            shared.borrow_mut().state.set_only_forks(only);
            commit(&shared);
        });
    }
    {
        let shared = shared.clone();
        g.on_set_filter(move |index| {
            let filter = match index {
                1 => StatusFilter::Behind,
                2 => StatusFilter::Ahead,
                3 => StatusFilter::Latest,
                4 => StatusFilter::Problem,
                _ => StatusFilter::All,
            };
            shared.borrow_mut().state.set_filter(filter);
            commit(&shared);
        });
    }
    {
        let shared = shared.clone();
        g.on_toggle_details(move || {
            shared.borrow_mut().state.toggle_details();
            commit(&shared);
        });
    }
    {
        let shared = shared.clone();
        g.on_check_status(move || {
            shared.borrow_mut().state.check_status();
            commit(&shared);
        });
    }
    {
        let shared = shared.clone();
        g.on_sync_selected(move || {
            shared.borrow_mut().state.request_sync();
            commit(&shared);
        });
    }
    {
        let shared = shared.clone();
        g.on_open_url(move |url| {
            shared
                .borrow_mut()
                .state
                .effects
                .push(Effect::OpenUrl(url.to_string()));
            commit(&shared);
        });
    }
    {
        let shared = shared.clone();
        g.on_details_open(move || {
            let url = shared
                .borrow()
                .state
                .detail_repo()
                .map(|row| row.html_url.to_string());
            if let Some(url) = url {
                shared.borrow_mut().state.effects.push(Effect::OpenUrl(url));
                commit(&shared);
            }
        });
    }
    {
        let shared = shared.clone();
        g.on_details_check(move || {
            let id = shared.borrow().state.detail_repo().map(|row| row.id);
            if let Some(id) = id {
                shared.borrow_mut().state.check_single(id);
                commit(&shared);
            }
        });
    }
    {
        let shared = shared.clone();
        g.on_details_sync(move || {
            let id = shared.borrow().state.detail_repo().map(|row| row.id);
            if let Some(id) = id {
                shared.borrow_mut().state.sync_single(id);
                commit(&shared);
            }
        });
    }
    {
        let shared = shared.clone();
        g.on_menu_hover(move |index, sub| {
            shared
                .borrow_mut()
                .state
                .table_menu_hover(index as usize, sub);
            commit(&shared);
        });
    }
    {
        let shared = shared.clone();
        g.on_menu_click(move |index, sub| {
            shared
                .borrow_mut()
                .state
                .table_menu_click(index as usize, sub);
            commit(&shared);
        });
    }
    {
        let shared = shared.clone();
        g.on_menu_close(move || {
            shared.borrow_mut().state.close_table_menu();
            commit(&shared);
        });
    }
    {
        let shared = shared.clone();
        g.on_dialog_cancel(move || {
            shared.borrow_mut().state.close_dialog();
            commit(&shared);
        });
    }
    {
        let shared = shared.clone();
        g.on_dialog_confirm(move || {
            shared.borrow_mut().state.confirm_dialog();
            commit(&shared);
        });
    }
    {
        let shared = shared.clone();
        g.on_token_activate(move |index| {
            let id = shared
                .borrow()
                .state
                .vault
                .tokens
                .get(index as usize)
                .map(|token| token.id.clone());
            if let Some(id) = id {
                shared.borrow_mut().state.activate_token(&id);
                commit(&shared);
            }
        });
    }
    // —— 令牌页与设置页
    {
        let shared = shared.clone();
        g.on_toggle_token_mask(move || {
            let masked = {
                let mut app = shared.borrow_mut();
                app.token_masked = !app.token_masked;
                app.token_masked
            };
            if let Some(ui) = shared.borrow().ui() {
                ui.global::<Ui>().set_token_masked(masked);
            }
        });
    }
    {
        let shared = shared.clone();
        g.on_clear_token_value(move || {
            if let Some(ui) = shared.borrow().ui() {
                ui.global::<Ui>().set_token_value("".into());
            }
        });
    }
    {
        let shared = shared.clone();
        g.on_save_token(move || {
            let values = shared.borrow().ui().map(|ui| {
                let g = ui.global::<Ui>();
                (
                    g.get_token_name().to_string(),
                    g.get_token_value().to_string(),
                )
            });
            let Some((name, value)) = values else { return };
            let saved = shared.borrow_mut().state.save_token(name, value);
            if saved && let Some(ui) = shared.borrow().ui() {
                let g = ui.global::<Ui>();
                g.set_token_name("".into());
                g.set_token_value("".into());
            }
            commit(&shared);
        });
    }
    {
        let shared = shared.clone();
        g.on_cancel_token_edit(move || {
            shared.borrow_mut().state.cancel_edit_token();
            if let Some(ui) = shared.borrow().ui() {
                let g = ui.global::<Ui>();
                g.set_token_name("".into());
                g.set_token_value("".into());
            }
            commit(&shared);
        });
    }
    {
        let shared = shared.clone();
        g.on_token_edit(move |id| {
            let values = shared.borrow_mut().state.edit_token(id.as_str());
            if let Some((name, value)) = values
                && let Some(ui) = shared.borrow().ui()
            {
                let g = ui.global::<Ui>();
                g.set_token_name(name.into());
                g.set_token_value(value.into());
            }
            commit(&shared);
        });
    }
    {
        let shared = shared.clone();
        g.on_token_reveal(move |id| {
            shared.borrow_mut().state.toggle_reveal_token(id.as_str());
            commit(&shared);
        });
    }
    {
        let shared = shared.clone();
        g.on_token_delete(move |id| {
            shared.borrow_mut().state.open_delete_token(id.as_str());
            commit(&shared);
        });
    }
    {
        let shared = shared.clone();
        g.on_token_set_active(move |id| {
            shared.borrow_mut().state.activate_token(id.as_str());
            commit(&shared);
        });
    }
    {
        let shared = shared.clone();
        g.on_set_theme_pref(move |index| {
            let preference = match index {
                1 => ThemePref::Light,
                2 => ThemePref::Dark,
                _ => ThemePref::System,
            };
            let dark = crate::resolve_dark(preference, shared.borrow().system_dark);
            {
                let mut app = shared.borrow_mut();
                app.state.set_theme(preference);
                app.apply_theme(dark);
            }
            commit(&shared);
        });
    }
    {
        let shared = shared.clone();
        g.on_set_scale_index(move |index| {
            let scale = match index {
                1 => 1.1,
                2 => 1.25,
                _ => 1.0,
            };
            {
                let mut app = shared.borrow_mut();
                app.state.set_font_scale(scale);
                let dark = app.dark;
                app.apply_theme(dark);
                app.refresh_metrics();
            }
            commit(&shared);
        });
    }
    {
        let shared = shared.clone();
        g.on_set_concurrency_index(move |index| {
            let amount = match index {
                0 => 2,
                1 => 4,
                _ => 8,
            };
            shared.borrow_mut().state.set_concurrency(amount);
            commit(&shared);
        });
    }
    {
        let shared = shared.clone();
        g.on_tooltip_hover(move |text, x, y, entered| {
            shared
                .borrow_mut()
                .tooltip_hover(text.as_str(), x, y, entered);
            ensure_animations(&shared);
        });
    }
    {
        let shared = shared.clone();
        g.on_open_docs(move || {
            shared.borrow_mut().state.effects.push(Effect::OpenUrl(
                "https://docs.github.com/en/rest/repos/repos#sync-a-fork-branch-with-the-upstream-repository"
                    .to_owned(),
            ));
            commit(&shared);
        });
    }
    {
        let shared = shared.clone();
        g.on_begin_details_drag(move || {
            let pointer = shared.borrow().pointer;
            shared.borrow_mut().state.begin_details_drag(pointer.0);
            commit(&shared);
        });
    }
    {
        let shared = shared.clone();
        g.on_drag_details(move |x| {
            shared.borrow_mut().state.drag_details(x);
            commit(&shared);
        });
    }
    {
        let shared = shared.clone();
        g.on_end_details_drag(move || {
            shared.borrow_mut().state.end_details_drag();
            commit(&shared);
        });
    }
    {
        let shared = shared.clone();
        g.on_reset_details_width(move || {
            shared.borrow_mut().state.reset_details_width();
            commit(&shared);
        });
    }
}

/// 键盘快捷键：状态机决定是否消费；返回 true 时调用方要阻止事件继续传给 Slint。
pub fn handle_key(shared: &Rc<RefCell<Shared>>, key: &str, modifiers: KeyMods) -> bool {
    let handled = {
        let mut app = shared.borrow_mut();
        let typing = !app.typing.is_empty();
        app.state.handle_key(key, modifiers, typing)
    };
    if handled {
        commit(shared);
    }
    handled
}

/// 运行时事件：批量应用后统一提交。
pub fn apply_events(shared: &Rc<RefCell<Shared>>, events: Vec<AppEvent>) {
    shared.borrow_mut().state.apply_events(events);
    commit(shared);
}

/// 启动运行时事件泵：阻塞等待事件 → 批量取空 → 交给状态机；不轮询、空闲不占 CPU。
pub fn start_event_pump(shared: Rc<RefCell<Shared>>) {
    // 状态机里的接收端在本端不再使用（只用 apply_events），这里的克隆独占事件。
    let rx = shared.borrow().state.rx.clone();
    slint::spawn_local(async move {
        while let Ok(first) = rx.recv().await {
            let mut events = vec![first];
            while let Ok(event) = rx.try_recv() {
                events.push(event);
            }
            apply_events(&shared, events);
        }
    })
    .expect("spawn event pump");
}

// —— 指针交互：表格与详情栏的命中测试在 Rust 侧完成。

/// 指针移动到 (x, y)（窗口逻辑坐标）；返回是否需要重绘。
pub fn pointer_moved(shared: &Rc<RefCell<Shared>>, x: f32, y: f32) {
    let changed = {
        let mut guard = shared.borrow_mut();
        let app = &mut *guard;
        app.pointer = (x, y);
        if let Some(ui) = app.ui() {
            let g = ui.global::<Ui>();
            g.set_pointer_x(x);
            g.set_pointer_y(y);
        }
        if app.tokens_scroll.v_drag {
            app.tokens_scroll.set_pointer((x, y));
            true
        } else if app.table.dragging_scrollbar() {
            app.table.pointer_move((x, y), &mut app.state);
            app.table.maybe_start_column_drag((x, y));
            true
        } else if app.table.drag.is_some() || app.table.resize.is_some() {
            app.table.pointer_move((x, y), &mut app.state);
            true
        } else {
            let table_changed = app.table.pointer_move((x, y), &mut app.state);
            let details_changed = details_pointer(app);
            let tokens_changed = tokens_pointer(app);
            table_changed || details_changed || tokens_changed
        }
    };
    if changed {
        shared.borrow_mut().sync();
    }
}

fn details_pointer(app: &mut Shared) -> bool {
    let p = app.pointer;
    let over = app.details_body.h > 0. && app.details_body.contains(p);
    let max = (app.details_content_height - app.details_body.h).max(0.);
    if max <= 0. {
        return false;
    }
    let was = app.details_scroll.v_drag;
    let over_track = over && p.0 >= app.details_body.right() - 10.;
    if was || over_track {
        // 仅调整悬停与拖动（拖动在按下时开始）。
        return over_track || was;
    }
    false
}

/// 令牌页滚动条悬停状态（仅令牌页生效）。
fn tokens_pointer(app: &mut Shared) -> bool {
    let p = app.pointer;
    let over = app.state.page == Page::Tokens
        && app.tokens_body.h > 0.
        && app.tokens_content_height > app.tokens_body.h + 0.5
        && app.tokens_body.contains(p)
        && p.0 >= app.tokens_body.right() - 10.;
    if over != app.tokens_hover {
        app.tokens_hover = over;
        return true;
    }
    false
}

/// 左键按下；返回是否由表格/详情栏消费。
pub fn left_pressed(shared: &Rc<RefCell<Shared>>, x: f32, y: f32) -> bool {
    let handled = {
        let mut guard = shared.borrow_mut();
        let app = &mut *guard;
        app.pointer = (x, y);
        app.hide_tooltip();
        // 令牌页滚动条：在轨道内按下时开始拖动或按页滚动。
        if app.state.page == Page::Tokens {
            let max = (app.tokens_content_height - app.tokens_body.h).max(0.);
            if max > 0.
                && app.tokens_body.h > 0.
                && app.tokens_body.contains((x, y))
                && x >= app.tokens_body.right() - 10.
                && let Some((start, length)) = thumb(
                    app.tokens_scroll.offset.y,
                    max,
                    app.tokens_body.h,
                    app.tokens_body.h,
                    app.tokens_content_height,
                )
            {
                let top = app.tokens_body.y + start;
                if y >= top && y < top + length {
                    app.tokens_scroll.set_pointer((x, y));
                    app.tokens_scroll.v_drag = true;
                } else {
                    let target = if y < top {
                        app.tokens_scroll.offset.y - app.tokens_body.h * 0.9
                    } else {
                        app.tokens_scroll.offset.y + app.tokens_body.h * 0.9
                    };
                    app.tokens_scroll.scroll_to(Axis::Vertical, target, max);
                }
                app.sync();
                return true;
            }
            return false;
        }
        if app.state.page != Page::Repos {
            return false;
        }
        // 详情栏滚动条：在轨道内按下时开始拖动或按页滚动。
        let details_max = (app.details_content_height - app.details_body.h).max(0.);
        if details_max > 0.
            && app.details_body.h > 0.
            && x >= app.details_body.right() - 10.
            && app.details_body.contains((x, y))
            && let Some((start, length)) = thumb(
                app.details_scroll.offset.y,
                details_max,
                app.details_body.h,
                app.details_body.h,
                app.details_content_height,
            )
        {
            let top = app.details_body.y + start;
            if y >= top && y < top + length {
                app.details_scroll.set_pointer((x, y));
                app.details_scroll.v_drag = true;
            } else {
                let target = if y < top {
                    app.details_scroll.offset.y - app.details_body.h * 0.9
                } else {
                    app.details_scroll.offset.y + app.details_body.h * 0.9
                };
                app.details_scroll
                    .scroll_to(Axis::Vertical, target, details_max);
            }
            app.sync();
            return true;
        }
        app.table.left_press((x, y), Instant::now(), &mut app.state)
    };
    if handled {
        commit(shared);
    }
    handled
}

/// 左键松开；返回是否由表格/详情栏消费。
pub fn left_released(shared: &Rc<RefCell<Shared>>, x: f32, y: f32) -> bool {
    let handled = {
        let mut guard = shared.borrow_mut();
        let app = &mut *guard;
        app.pointer = (x, y);
        if app.tokens_scroll.v_drag {
            app.tokens_scroll.v_drag = false;
            app.sync();
            return true;
        }
        if app.state.page != Page::Repos {
            return false;
        }
        if app.details_scroll.v_drag {
            app.details_scroll.v_drag = false;
            app.sync();
            return true;
        }
        app.table.left_release((x, y), &mut app.state)
    };
    if handled {
        commit(shared);
    }
    handled
}

/// 右键按下；返回是否由表格消费。
pub fn right_pressed(shared: &Rc<RefCell<Shared>>, x: f32, y: f32) -> bool {
    let handled = {
        let mut guard = shared.borrow_mut();
        let app = &mut *guard;
        app.pointer = (x, y);
        app.hide_tooltip();
        if app.state.page == Page::Repos {
            app.table.right_press((x, y), &mut app.state)
        } else {
            false
        }
    };
    if handled {
        commit(shared);
    }
    handled
}

/// 滚轮：表格优先，其次详情栏；返回是否消费。
pub fn wheel(shared: &Rc<RefCell<Shared>>, dx: f32, dy: f32, shift: bool) -> bool {
    let handled = {
        let mut guard = shared.borrow_mut();
        let app = &mut *guard;
        let p = app.pointer;
        if app.state.page == Page::Tokens {
            if app.tokens_body.h > 0. && app.tokens_body.contains(p) {
                let max = (app.tokens_content_height - app.tokens_body.h).max(0.);
                if max > 0. {
                    app.tokens_scroll
                        .wheel(dx, dy, shift, crate::scroll::Offset { x: 0., y: max });
                }
                true
            } else {
                false
            }
        } else if app.state.page != Page::Repos {
            false
        } else if app.table.wheel(p, dx, dy, shift) {
            true
        } else if app.details_body.h > 0. && app.details_body.contains(p) {
            let max = (app.details_content_height - app.details_body.h).max(0.);
            if max > 0. {
                app.details_scroll
                    .wheel(dx, dy, shift, crate::scroll::Offset { x: 0., y: max });
            }
            true
        } else {
            false
        }
    };
    if handled {
        ensure_animations(shared);
        shared.borrow_mut().sync();
    }
    handled
}

/// 让页面入场、图标动效与滚动滑行的定时器在需要时运行。
pub fn ensure_animations(shared: &Rc<RefCell<Shared>>) {
    if !shared.borrow().animation_active(Instant::now()) {
        return;
    }
    schedule_tick(shared.clone());
}

fn schedule_tick(shared: Rc<RefCell<Shared>>) {
    if shared.borrow().animation_scheduled {
        return;
    }
    shared.borrow_mut().animation_scheduled = true;
    Timer::single_shot(ANIMATION_INTERVAL, move || tick(shared));
}

fn tick(shared: Rc<RefCell<Shared>>) {
    let now = Instant::now();
    let (enter, playing, animating, scroll_changed, tooltip_update) = {
        let mut app = shared.borrow_mut();
        app.animation_scheduled = false;
        let mut tooltip_update: Option<Option<(String, f32, f32)>> = None;
        if let Some(state) = app.tooltip.as_mut()
            && let Some(deadline) = state.deadline
            && now >= deadline
        {
            state.deadline = None;
            if state.leaving {
                tooltip_update = Some(None);
            } else if !state.shown {
                state.shown = true;
                tooltip_update = Some(Some((state.text.clone(), state.x, state.y)));
            }
        }
        if matches!(tooltip_update, Some(None)) {
            app.tooltip = None;
        }
        let elapsed = now.saturating_duration_since(app.enter_started);
        let t = (elapsed.as_secs_f32() / ENTER_DURATION.as_secs_f32()).min(1.);
        let enter = if app.reduce_motion {
            1.
        } else {
            1. - (1. - t).powi(3)
        };
        let playing = app.motion.playing(now).map(|play| (play.key, play.pose));
        let details_offset = crate::scroll::Offset {
            x: 0.,
            y: (app.details_content_height - app.details_body.h).max(0.),
        };
        let tokens_offset = crate::scroll::Offset {
            x: 0.,
            y: (app.tokens_content_height - app.tokens_body.h).max(0.),
        };
        let table_changed = app.table.tick(now);
        let details_scroll_changed = app.details_scroll.tick(now, details_offset);
        let tokens_scroll_changed = app.tokens_scroll.tick(now, tokens_offset);
        let scroll_changed = table_changed || details_scroll_changed || tokens_scroll_changed;
        let animating = app.animation_active(now);
        (enter, playing, animating, scroll_changed, tooltip_update)
    };

    if let Some(ui) = shared.borrow().ui() {
        let g = ui.global::<Ui>();
        g.set_enter(enter);
        match &playing {
            Some((key, pose)) => write_pose(&g, key, pose),
            None => {
                if g.get_motion() >= 0. {
                    g.set_motion(-1.);
                }
            }
        }
    }
    if scroll_changed {
        shared.borrow_mut().sync();
    }
    if let Some(update) = tooltip_update
        && let Some(ui) = shared.borrow().ui()
    {
        let g = ui.global::<Ui>();
        match update {
            Some((text, x, y)) => {
                g.set_tooltip_text(text.as_str().into());
                g.set_tooltip_x(x);
                g.set_tooltip_y(y);
                g.set_tooltip_visible(true);
            }
            None => g.set_tooltip_visible(false),
        }
    }
    if animating {
        schedule_tick(shared);
    }
}

fn write_pose(g: &Ui, key: &str, pose: &Pose) {
    g.set_motion_key(key.into());
    g.set_motion(1.);
    g.set_motion_scale(pose.scale.0);
    g.set_motion_scale_y(pose.scale.1);
    g.set_motion_turn(pose.turn.to_degrees());
    g.set_motion_dx(pose.shift.0);
    g.set_motion_dy(pose.shift.1);
    g.set_motion_alpha(pose.alpha);
}

/// Toast 到期后清空；未到期则续订。
fn arm_toast(shared: &Rc<RefCell<Shared>>) {
    let (id, remaining) = {
        let app = shared.borrow();
        let Some(toast) = app.state.toast.as_ref() else {
            return;
        };
        (
            toast.id,
            toast.deadline.saturating_duration_since(Instant::now()),
        )
    };
    if shared.borrow().toast_armed == Some(id) {
        return;
    }
    shared.borrow_mut().toast_armed = Some(id);
    let weak = shared.clone();
    Timer::single_shot(remaining, move || {
        weak.borrow_mut().toast_armed = None;
        let expired = weak.borrow_mut().state.expire_toast(Instant::now());
        if expired {
            commit(&weak);
        } else {
            arm_toast(&weak);
        }
    });
}

/// 窗口边界停止变化 400ms 后保存设置。
/// 供输入过滤器在窗口尺寸/位置变化后调用。
pub fn arm_window_save(shared: &Rc<RefCell<Shared>>) {
    {
        let app = shared.borrow();
        if app.save_at.is_none() || app.save_armed {
            return;
        }
    }
    shared.borrow_mut().save_armed = true;
    let weak = shared.clone();
    Timer::single_shot(SAVE_DELAY, move || {
        weak.borrow_mut().save_armed = false;
        let due = {
            let app = weak.borrow();
            app.save_at
                .is_some_and(|deadline| Instant::now() >= deadline)
        };
        if due {
            let mut app = weak.borrow_mut();
            app.save_at = None;
            app.state.save_settings();
        } else if weak.borrow().save_at.is_some() {
            arm_window_save(&weak);
        }
    });
}

pub fn page_index(page: Page) -> i32 {
    match page {
        Page::Repos => 0,
        Page::Tokens => 1,
        Page::Settings => 2,
    }
}

fn page_from_index(index: i32) -> Page {
    match index {
        1 => Page::Tokens,
        2 => Page::Settings,
        _ => Page::Repos,
    }
}

/// 菜单项 → 界面行（含分隔行），返回菜单面高度。
fn menu_rows(items: &[gfs_state::TableMenuItem]) -> (Vec<MenuRow>, f32) {
    const ROW: f32 = 30.;
    const INSET: f32 = 4.;
    let mut y = INSET;
    let mut rows = Vec::with_capacity(items.len());
    for (index, item) in items.iter().enumerate() {
        if item.separator {
            rows.push(MenuRow {
                index: index as i32,
                y,
                height: 1. + INSET * 2.,
                separator: true,
                label: "".into(),
                icon_id: -1,
                checked: false,
                disabled: false,
                hint: "".into(),
                has_children: false,
            });
            y += 1. + INSET * 2.;
        } else {
            rows.push(MenuRow {
                index: index as i32,
                y,
                height: ROW,
                separator: false,
                label: item.label.as_str().into(),
                icon_id: item.icon.map_or(-1, Icon::id),
                checked: item.checked,
                disabled: item.disabled,
                hint: item.hint.clone().unwrap_or_default().into(),
                has_children: !item.children.is_empty(),
            });
            y += ROW;
        }
    }
    (rows, y + INSET)
}

/// 第 `index` 项在菜单面内的顶部偏移。
fn item_top(items: &[gfs_state::TableMenuItem], index: usize) -> f32 {
    const ROW: f32 = 30.;
    const INSET: f32 = 4.;
    INSET
        + items
            .iter()
            .take(index)
            .map(|item| if item.separator { 1. + INSET * 2. } else { ROW })
            .sum::<f32>()
}

/// 表格行内容比较：只有字段真正变化才写回模型。
fn row_eq(a: &RowView, b: &RowView) -> bool {
    a.index == b.index
        && a.y == b.y
        && a.detail == b.detail
        && a.checked == b.checked
        && a.name == b.name
        && a.owner == b.owner
        && a.fork == b.fork
        && a.status == b.status
        && a.kind == b.kind
        && a.updated == b.updated
        && a.description == b.description
        && a.homepage_label == b.homepage_label
        && a.has_homepage == b.has_homepage
}

/// 表格列内容比较（宽度拖动时会变，其余字段只在排序/筛选后变）。
fn column_eq(a: &ColumnView, b: &ColumnView) -> bool {
    a.index == b.index
        && a.key == b.key
        && a.label == b.label
        && a.x == b.x
        && a.width == b.width
        && a.fixed == b.fixed
        && a.summary == b.summary
        && a.has_summary == b.has_summary
        && a.right == b.right
        && a.active == b.active
        && a.descending == b.descending
}

fn token_card_eq(a: &TokenCardView, b: &TokenCardView) -> bool {
    a.id == b.id
        && a.name == b.name
        && a.value == b.value
        && a.active == b.active
        && a.revealed == b.revealed
}

fn filter_index(filter: StatusFilter) -> i32 {
    match filter {
        StatusFilter::All => 0,
        StatusFilter::Behind => 1,
        StatusFilter::Ahead => 2,
        StatusFilter::Latest => 3,
        StatusFilter::Problem => 4,
    }
}

fn status_kind_index(kind: StatusKind) -> i32 {
    match kind {
        StatusKind::Unknown => 0,
        StatusKind::Behind => 1,
        StatusKind::Ahead | StatusKind::Checking => 2,
        StatusKind::Latest | StatusKind::Synced => 3,
        StatusKind::Problem => 4,
    }
}

/// 分段控件的紧凑层级：宽表格完整、稍窄去掉计数、更窄只留图标。
fn segment_level(table_width: f32, scale: f32) -> i32 {
    if table_width >= gfs_state::layout::SEGMENT_FULL_WIDTH * scale {
        2
    } else if table_width >= gfs_state::layout::SEGMENT_WITHOUT_COUNTS_WIDTH * scale {
        1
    } else {
        0
    }
}

fn sort_key_for(key: &str) -> Option<SortKey> {
    gfs_state::sort_key_for(key)
}

/// 边缘方向与 winit 的缩放方向对应（0 西、1 西北、2 北、3 东北、4 东、5 东南、6 南、7 西南）。
fn resize_direction(direction: i32) -> slint::winit_030::winit::window::ResizeDirection {
    use slint::winit_030::winit::window::ResizeDirection;
    match direction {
        0 => ResizeDirection::West,
        1 => ResizeDirection::NorthWest,
        2 => ResizeDirection::North,
        3 => ResizeDirection::NorthEast,
        4 => ResizeDirection::East,
        5 => ResizeDirection::SouthEast,
        6 => ResizeDirection::South,
        _ => ResizeDirection::SouthWest,
    }
}

fn resolve_dark(preference: ThemePref, system_dark: bool) -> bool {
    match preference {
        ThemePref::Light => false,
        ThemePref::Dark => true,
        ThemePref::System => system_dark,
    }
}
