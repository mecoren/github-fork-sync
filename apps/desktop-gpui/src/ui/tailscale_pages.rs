//! Tailscale-inspired 皮肤的整页布局：仓库拓扑总览、详情、令牌与设置。
//!
//! 只借鉴色彩、字体、圆角与排版语言，不使用 Tailscale 的商标、3×3 点阵 Logo 或业务素材。
//! 业务数据、元素 id、右键菜单、快捷键与原 GPUI 基准保持一致，只替换视觉结构：
//! 暖白纸上的白卡、点阵拓扑画布（上游 → 仓库 → 近黑结果节点）、14 根对数高度包条与等宽地址。

use std::time::Duration;

use gpui_kit::assets::IconName;
use gpui_kit::component::{Icon, Sizable, table::DataTable, table::TableState};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use time::OffsetDateTime;

use gfs_model::{RepoRow, RepoStatus, StatusFilter, StatusKind};
use gfs_session::table::{RowCells, TableData};
use gfs_settings::Page;

use crate::{
    app::ForkSyncApp,
    theme::{self, Palette},
    ui::{repo_table, scroll_glide, tailscale, widgets},
};

mod details;
mod settings;
mod tokens;

type TailscaleTableState = TableState<repo_table::RepoDelegate>;

const DOCS_URL: &str =
    "https://docs.github.com/en/rest/repos/repos#sync-a-fork-branch-with-the-upstream-repository";

pub use details::render as details_page;
pub use settings::render as settings_page;
pub use tokens::render as tokens_page;

/// 白卡：10 圆角 + 1px edge 描边 + 唯一的 0 1 2 轻影。
pub(crate) fn panel_card(palette: &Palette) -> Div {
    let Some(ts) = palette.tailscale else {
        return div();
    };
    div()
        .rounded(px(palette.shape.panel_radius))
        .border_1()
        .border_color(ts.edge)
        .bg(palette.surface1)
        .shadow(ts.card_shadow())
}

/// 36pt 圆角 8 图标块：白底 + 1px edge 描边；选中 / 当前态图标转蓝。
pub(crate) fn icon_tile(palette: &Palette, icon: IconName, size: f32, active: bool) -> Div {
    let Some(ts) = palette.tailscale else {
        return div();
    };
    div()
        .size(px(size))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(palette.shape.row_icon_radius))
        .border_1()
        .border_color(if active {
            palette.accent.opacity(0.45)
        } else {
            ts.edge
        })
        .bg(palette.surface1)
        .child(Icon::new(icon).size(px(size * 0.46)).text_color(if active {
            ts.blue_ink
        } else {
            palette.ink2
        }))
}

fn drag_capture(cx: &mut Context<ForkSyncApp>) -> AnyElement {
    let owner = cx.entity().downgrade();
    canvas(
        |_, _, _| {},
        move |_, _, window, _| {
            let moving = owner.clone();
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                if phase != DispatchPhase::Capture {
                    return;
                }
                let _ = moving.update(cx, |this, cx| {
                    if event.pressed_button == Some(MouseButton::Left) {
                        this.drag_details(f32::from(event.position.x), window, cx);
                    } else {
                        this.end_details_drag(window, cx);
                    }
                });
            });
            let ending = owner.clone();
            window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
                if phase == DispatchPhase::Capture && event.button == MouseButton::Left {
                    let _ = ending.update(cx, |this, cx| this.end_details_drag(window, cx));
                }
            });
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .right_0()
    .bottom_0()
    .into_any_element()
}

pub(crate) fn details_splitter(
    palette: &Palette,
    dragging: bool,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let edge = tailscale::edge(palette);
    let grip = div()
        .absolute()
        .top(relative(0.5))
        .mt(px(-16.))
        .left(px(7.))
        .w(px(2.))
        .h(px(32.))
        .rounded(px(1.))
        .bg(if dragging { palette.accent } else { edge })
        .when(!dragging, |grip| {
            grip.opacity(0.)
                .group_hover("details-splitter", |style| style.opacity(1.))
        });
    div()
        .id("details-splitter")
        .group("details-splitter")
        .absolute()
        .top_0()
        .bottom_0()
        .left(px(-14.))
        .w(px(16.))
        .cursor_col_resize()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, event: &MouseDownEvent, window, cx| {
                if event.click_count >= 2 {
                    this.reset_details_width(window, cx);
                } else {
                    this.begin_details_drag(f32::from(event.position.x), cx);
                }
                cx.stop_propagation();
            }),
        )
        .child(grip)
        .into_any_element()
}

// ===========================================================================
// 仓库总览（boards）：页头 → Hero 拓扑卡 + 包条 → 控制台下划线 Tab → 设备表
// ===========================================================================

pub fn repo_page(
    app: &ForkSyncApp,
    palette: &Palette,
    window: &mut Window,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let target = if app.settings.value.details_shown {
        // Tailscale 详情栏：三段拓扑需要横向空间，最小按 420 打开（仍可拖动调整更大）。
        crate::app::clamp_details_width(window, app, app.settings.value.details_width.max(420.))
    } else {
        0.
    };
    let policy = if app.details_drag.is_some() {
        gpui_kit::base::motion::Transition::new(Duration::ZERO)
    } else {
        gpui_kit::base::motion::Transition::new(Duration::from_millis(200))
    };
    let pane_width = f32::from(gpui_kit::base::motion::transition(
        "details-width",
        px(target),
        policy,
        window,
        cx,
    ));

    let nav_width = if app.nav_expanded {
        theme::NAV_WIDTH
    } else {
        theme::NAV_RAIL
    };
    let avail =
        (f32::from(window.viewport_size().width) - nav_width - tailscale::MARGIN * 2.).max(320.);

    let left = div()
        .flex_1()
        .min_w(px(0.))
        .min_h(px(0.))
        .h_full()
        .flex()
        .flex_col()
        .child(table_panel(app, palette, window, cx));

    let content = div()
        .flex_1()
        .min_h_0()
        .flex()
        .overflow_hidden()
        .child(left)
        .when(pane_width > 0.5, |this| {
            this.child(
                div()
                    .relative()
                    .w(px(pane_width))
                    .h_full()
                    .ml(px(16.))
                    .pl(px(16.))
                    .border_l_1()
                    .border_color(palette.hairline)
                    .flex_shrink_0()
                    .flex()
                    .flex_col()
                    .overflow_hidden()
                    .child(
                        div()
                            .flex_1()
                            .min_h_0()
                            .child(crate::ui::details::render(app, window, cx)),
                    ),
            )
        });

    div()
        .relative()
        .size_full()
        .min_h_0()
        .flex()
        .flex_col()
        .px(px(tailscale::MARGIN))
        .pt(px(12.))
        .pb(px(10.))
        .font_family(tailscale::sans())
        .child(tailscale::page_header(
            palette,
            "REPOS",
            "今日仓库".into(),
            Some(app.metrics().repos),
            "等宽地址 · 拓扑连线 · 近 14 天包条。".into(),
            page_actions(app, palette, cx),
        ))
        .child(metrics_band(app, palette, avail))
        .child(content)
        .when(app.details_drag.is_some(), |this| {
            this.child(drag_capture(cx))
        })
        .into_any_element()
}

fn page_actions(app: &ForkSyncApp, palette: &Palette, cx: &mut Context<ForkSyncApp>) -> Div {
    let Some(ts) = palette.tailscale else {
        return div();
    };
    let data = app.table_data();
    let ok_count = data
        .statuses
        .values()
        .filter(|status| matches!(status.kind, StatusKind::Latest | StatusKind::Synced))
        .count();
    let behind_count = data
        .statuses
        .values()
        .filter(|status| status.behind > 0)
        .count();
    let status_line = div()
        .flex()
        .items_center()
        .gap(px(5.))
        .child(div().size(px(6.)).rounded_full().bg(ts.green))
        .child(
            div()
                .font_family(tailscale::mono())
                .text_size(theme::font(11.5))
                .text_color(ts.ink0)
                .child(ok_count.to_string()),
        )
        .child(
            div()
                .text_size(theme::font(12.5))
                .text_color(palette.ink2)
                .child("已最新"),
        )
        .child(div().px(px(3.)).text_color(palette.ink3).child("·"))
        .child(
            div()
                .font_family(tailscale::mono())
                .text_size(theme::font(11.5))
                .text_color(if behind_count > 0 {
                    palette.accent_ink
                } else {
                    palette.ink2
                })
                .child(behind_count.to_string()),
        )
        .child(
            div()
                .text_size(theme::font(12.5))
                .text_color(palette.ink2)
                .child("落后"),
        );

    let check_disabled = app.loading || app.checking || app.syncing || app.repos.is_empty();
    let reload = widgets::with_icon_probe(
        widgets::icon_text_button(
            "reload-repos",
            "reload-repos",
            IconName::RefreshCw,
            "重新加载",
            palette,
            widgets::Tone::Secondary,
            app.loading,
        )
        .disabled(app.loading)
        .on_click(cx.listener(|this, _, _, cx| this.load_repos(cx))),
        "reload-repos",
    );
    let check = widgets::with_icon_probe(
        widgets::icon_text_button(
            "check-status",
            "check-status",
            IconName::ListCheck,
            "检查状态",
            palette,
            widgets::Tone::Secondary,
            app.checking,
        )
        .disabled(check_disabled)
        .on_click(cx.listener(|this, _, _, cx| this.check_status(cx))),
        "check-status",
    );
    let sync = widgets::with_icon_probe(
        widgets::icon_text_button(
            "sync-selected",
            "sync-selected",
            IconName::GitFork,
            format!("同步选中 ({})", app.sync_selected.len()),
            palette,
            widgets::Tone::Primary,
            app.syncing,
        )
        .disabled(app.checking || app.syncing || app.sync_selected.is_empty())
        .on_click(cx.listener(|this, _, _, cx| this.request_sync(cx))),
        "sync-selected",
    );
    div()
        .flex()
        .items_center()
        .gap(px(8.))
        .child(status_line)
        .child(div().h(px(18.)).w(px(1.)).bg(palette.hairline))
        .child(reload)
        .child(check)
        .child(sync)
}

fn repo_of(data: &TableData, id: u64) -> Option<&RepoRow> {
    data.rows.iter().find(|row| row.id == id)
}

fn focus_id(app: &ForkSyncApp, data: &TableData) -> Option<u64> {
    app.detail_id
        .filter(|id| data.cells.iter().any(|cell| cell.id == *id))
        .or_else(|| {
            data.cells
                .iter()
                .max_by_key(|cell| {
                    data.statuses
                        .get(&cell.id)
                        .map_or(0, |status| status.behind)
                })
                .map(|cell| cell.id)
        })
        .or_else(|| data.cells.first().map(|cell| cell.id))
}

/// 三段拓扑数据：上游节点 ⋯ `tracks` ⋯ 仓库节点 —— `-N` —— 近黑结果节点（落后数 + 本地领先）。
pub(crate) fn focus_topology(
    cell: &RowCells,
    repo: Option<&RepoRow>,
    status: Option<&RepoStatus>,
) -> tailscale::TopologyData {
    let name = repo
        .map(|row| row.name.to_string())
        .unwrap_or_else(|| cell.name.to_string());
    let default_branch = repo
        .map(|row| row.default_branch.to_string())
        .unwrap_or_else(|| "main".to_owned());
    let (parent_title, parent_branch) = match repo.and_then(|row| {
        row.parent_full_name.as_ref().map(|parent| {
            (
                parent.to_string(),
                row.parent_default_branch
                    .as_ref()
                    .map(|branch| branch.to_string())
                    .unwrap_or_else(|| "—".to_owned()),
            )
        })
    }) {
        Some((full, branch)) => (
            full.rsplit('/').next().unwrap_or(full.as_str()).to_owned(),
            branch,
        ),
        None => ("no upstream".to_owned(), "—".to_owned()),
    };
    let behind = status.map_or(0, |status| status.behind);
    let ahead = status.map_or(0, |status| status.ahead);
    let kind = status.map_or(StatusKind::Unknown, |status| status.kind);
    let result_sub = if behind > 0 {
        format!("本地领先 +{ahead}")
    } else if matches!(kind, StatusKind::Unknown | StatusKind::Checking) {
        "待检查".to_owned()
    } else {
        "已是最新".to_owned()
    };
    tailscale::TopologyData {
        trigger_label: "UPSTREAM".into(),
        trigger_title: parent_title.into(),
        trigger_sub: parent_branch.into(),
        app_label: if cell.fork { "FORK" } else { "REPO" }.into(),
        app_title: name.into(),
        app_sub: default_branch.into(),
        result_label: "BEHIND".into(),
        result_value: behind.to_string().into(),
        result_sub: result_sub.into(),
        left_link: "tracks".into(),
        left_dashed: true,
        left_active: false,
        right_link: if behind > 0 {
            format!("-{behind}")
        } else {
            "0".to_owned()
        }
        .into(),
        right_active: behind > 0,
    }
}

pub(crate) fn status_state_label(kind: StatusKind) -> &'static str {
    match kind {
        StatusKind::Behind => "BEHIND",
        StatusKind::Ahead => "AHEAD",
        StatusKind::Latest | StatusKind::Synced => "UP TO DATE",
        StatusKind::Problem => "PROBLEM",
        StatusKind::Checking => "CHECKING",
        StatusKind::Unknown => "UNCHECKED",
    }
}

/// 状态的中文短语（不含落后数字，避免与拓扑结果节点重复报数）。
pub(crate) fn status_short_label(kind: StatusKind) -> &'static str {
    match kind {
        StatusKind::Behind => "落后",
        StatusKind::Ahead => "领先",
        StatusKind::Latest | StatusKind::Synced => "已是最新",
        StatusKind::Problem => "异常",
        StatusKind::Checking => "检查中",
        StatusKind::Unknown => "未检查",
    }
}

fn status_color(palette: &Palette, kind: StatusKind) -> Hsla {
    let ts = palette.tailscale.expect("tailscale status color");
    match kind {
        StatusKind::Latest | StatusKind::Synced => ts.green,
        StatusKind::Behind | StatusKind::Ahead | StatusKind::Checking => palette.accent,
        StatusKind::Problem => palette.urgent,
        StatusKind::Unknown => palette.ink3,
    }
}

/// Hero 拓扑卡：点阵画布（上游 ⋯ 仓库 —— 近黑结果节点）+ why 原句 + 近 14 天提交包条。
fn metrics_band(app: &ForkSyncApp, palette: &Palette, avail: f32) -> AnyElement {
    let Some(ts) = palette.tailscale else {
        return div().into_any_element();
    };
    let data = app.table_data();
    let today = OffsetDateTime::now_local().unwrap_or_else(|_| OffsetDateTime::now_utc());
    let buckets = tailscale::commit_day_window(
        data.rows.iter().filter_map(|row| row.latest_commit_at),
        today,
    );
    let active_days = buckets.iter().filter(|&&value| value > 0).count();

    let focus = focus_id(app, &data);
    let cell = focus.and_then(|id| data.cells.iter().find(|cell| cell.id == id));
    let repo = focus.and_then(|id| repo_of(&data, id));
    let status = focus.and_then(|id| data.statuses.get(&id));
    let behind = status.map_or(0, |status| status.behind);
    let ahead = status.map_or(0, |status| status.ahead);
    let kind = status.map_or(StatusKind::Unknown, |status| status.kind);
    let state_color = status_color(palette, kind);
    let default_branch = repo
        .map(|row| row.default_branch.to_string())
        .unwrap_or_else(|| "main".to_owned());
    let status_text = status
        .map(|status| status.text.to_string())
        .unwrap_or_else(|| "尚未检查".to_owned());
    let why = if cell.is_none() {
        "加载仓库后，这里会画出上游到仓库的连线与近 14 天提交包条。".to_owned()
    } else if behind > 0 {
        format!("默认分支 {default_branch} 落后上游 {behind} 个提交，本地领先 {ahead} 个。")
    } else if status.is_some() {
        format!("{status_text} · 本地领先 {ahead} 个提交。")
    } else {
        "尚未检查状态，点击「检查状态」对比上游与本地分支。".to_owned()
    };

    // 节点宽度按可用宽度计算，保证三段节点 + 两条链路（最小 22）铺满画布不溢出。
    let node_width = ((avail - 100.) / 3.).clamp(100., 196.);
    let canvas_block: AnyElement = match (cell, focus) {
        (Some(cell), Some(_)) => {
            let topology = focus_topology(cell, repo, status);
            tailscale::topology(palette, &topology, node_width, 900.).into_any_element()
        }
        _ => tailscale::topology_canvas(
            palette,
            div()
                .h(px(86.))
                .w_full()
                .flex()
                .items_center()
                .justify_center()
                .font_family(tailscale::sans())
                .text_size(theme::font(12.5))
                .text_color(palette.ink2)
                .child("等待仓库：登录后画出上游 → 仓库 → 落后的拓扑"),
        )
        .into_any_element(),
    };

    let card = palette.card(div());
    card.flex_shrink_0()
        .w_full()
        .mb(px(14.))
        .flex()
        .flex_col()
        .child(
            div()
                .px(px(16.))
                .pt(px(11.))
                .pb(px(10.))
                .flex()
                .items_center()
                .justify_between()
                .gap(px(12.))
                .child(
                    div()
                        .font_family(tailscale::mono())
                        .text_size(theme::font(10.5))
                        .text_color(palette.ink2)
                        .child(format!("TOPOLOGY / {}", tailscale::today_iso())),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .child(div().size(px(6.)).rounded_full().bg(state_color))
                        .child(
                            div()
                                .font_family(tailscale::mono())
                                .text_size(theme::font(10.5))
                                .text_color(palette.ink2)
                                .child(status_state_label(kind)),
                        ),
                ),
        )
        .child(div().px(px(16.)).child(canvas_block))
        .child(
            div()
                .px(px(16.))
                .pt(px(10.))
                .pb(px(12.))
                .flex()
                .items_center()
                .gap(px(16.))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .font_family(tailscale::sans())
                        .text_size(theme::font(13.))
                        .line_height(relative(1.5))
                        .text_color(if cell.is_some() {
                            ts.ink0
                        } else {
                            palette.ink2
                        })
                        .child(why),
                )
                .child(
                    div()
                        .flex_shrink_0()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .child(
                            div()
                                .font_family(tailscale::sans())
                                .text_size(theme::font(11.5))
                                .text_color(palette.ink2)
                                .child("近 14 天提交"),
                        )
                        .child(tailscale::packet_strip(palette, &buckets, 22.))
                        .child(
                            div()
                                .font_family(tailscale::mono())
                                .text_size(theme::font(11.))
                                .text_color(palette.ink2)
                                .child(format!("{active_days}/14")),
                        ),
                ),
        )
        .into_any_element()
}

fn table_panel(
    app: &ForkSyncApp,
    palette: &Palette,
    _window: &mut Window,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    if palette.tailscale.is_none() {
        return div().into_any_element();
    }
    let toolbar = div()
        .h(px(46.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(14.))
        .px(px(14.))
        .child(widgets::segmented(
            "repo-scope",
            palette,
            widgets::SegmentStyle::Full,
            [
                (true, "Fork", IconName::GitFork),
                (false, "全部", IconName::List),
            ]
            .into_iter()
            .map(|(only_forks, label, _icon)| {
                widgets::Segment::new(
                    SharedString::from(if only_forks {
                        "scope-forks"
                    } else {
                        "scope-all"
                    }),
                    label,
                    app.only_forks == only_forks,
                )
                .on_click(cx.listener(move |this, _, _, cx| this.set_only_forks(only_forks, cx)))
            })
            .collect(),
        ))
        .child(
            div()
                .h(px(18.))
                .w(px(1.))
                .flex_shrink_0()
                .bg(palette.hairline),
        )
        .child(widgets::segmented(
            "repo-filter",
            palette,
            widgets::SegmentStyle::Full,
            [
                (StatusFilter::All, "全部", None),
                (StatusFilter::Behind, "落后", Some(StatusKind::Behind)),
                (StatusFilter::Ahead, "领先", Some(StatusKind::Ahead)),
                (StatusFilter::Latest, "最新", Some(StatusKind::Latest)),
                (StatusFilter::Problem, "异常", Some(StatusKind::Problem)),
            ]
            .into_iter()
            .map(|(filter, label, _symbol)| {
                widgets::Segment::new(
                    SharedString::from(format!("chip-{}", filter.label())),
                    label,
                    app.filter == filter,
                )
                .count(app.counts.get(filter))
                .on_click(cx.listener(move |this, _, _, cx| this.set_filter(filter, cx)))
            })
            .collect(),
        ))
        .child(div().flex_1())
        .child(widgets::with_icon_probe(
            widgets::tool_button(
                "toggle-details",
                palette,
                IconName::PanelRight,
                false,
                app.settings.value.details_shown,
            )
            .tooltip(widgets::text_tooltip("显示或隐藏详情栏"))
            .on_click(cx.listener(|this, _, window, cx| this.toggle_details(window, cx))),
            "toggle-details",
        ));

    let body: AnyElement = if app.vault.active().is_none() && !app.fixture {
        tailscale::state(
            palette,
            Some(IconName::KeyRound),
            "还没有可用的 Token".into(),
            "先添加一个 GitHub Personal Access Token，再加载仓库。".into(),
            Some(
                widgets::button("go-tokens", palette, widgets::Tone::Primary)
                    .child("添加 Token")
                    .on_click(cx.listener(|this, _, _, cx| this.set_page(Page::Tokens, cx)))
                    .into_any_element(),
            ),
            false,
        )
    } else if app.loading {
        tailscale::state(
            palette,
            None,
            "正在加载仓库…".into(),
            "正在从 api.github.com 读取仓库列表与默认分支最新提交。".into(),
            None,
            true,
        )
    } else if let Some(table) = &app.table {
        let (vertical, horizontal) = {
            let state = table.read(cx);
            (
                state.vertical_scroll_handle.0.borrow().base_handle.clone(),
                state.horizontal_scroll_handle.base_handle().clone(),
            )
        };
        div()
            .relative()
            .size_full()
            .child(scroll_glide::wheel_glide(
                vertical,
                horizontal,
                table.entity_id(),
            ))
            .child(
                DataTable::new(table)
                    .with_size(px(theme::row_height(palette)))
                    .header_row_height(px(theme::header_height(palette)))
                    .bordered(false)
                    .fixed_cols_border(false)
                    .stripe(false)
                    .scrollbar_visible(true, true),
            )
            .into_any_element()
    } else {
        div().size_full().into_any_element()
    };

    let data = app.table_data();
    let total_behind: u32 = data
        .cells
        .iter()
        .filter_map(|cell| data.statuses.get(&cell.id))
        .map(|status| status.behind)
        .fold(0u32, u32::saturating_add);
    let count = data.cells.len();

    let card = palette.card(div());
    card.flex_1()
        .min_h_0()
        .w_full()
        .flex()
        .flex_col()
        .overflow_hidden()
        .child(toolbar)
        .child(
            div()
                .h(px(30.))
                .flex_shrink_0()
                .px(px(14.))
                .flex()
                .items_center()
                .justify_between()
                .gap(px(12.))
                .font_family(tailscale::sans())
                .text_size(theme::font(11.5))
                .text_color(palette.ink2)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .child(
                            div()
                                .font_family(tailscale::mono())
                                .text_size(theme::font(10.))
                                .text_color(palette.ink3)
                                .child("LIST"),
                        )
                        .child(format!("{count} 个仓库 / {} 个落后", app.metrics().behind)),
                )
                .child(format!("合计落后 {total_behind} 次")),
        )
        .child(div().h(px(1.)).flex_shrink_0().bg(palette.hairline))
        .child(div().flex_1().min_h_0().child(body))
        .into_any_element()
}

// ===========================================================================
// 设备表：自定义表头 / 行 / 单元格（保留 DataTable 的排序、列宽与右键菜单）
// ===========================================================================

pub fn repo_th_label(
    palette: &Palette,
    _key: &str,
    label: SharedString,
    right: bool,
    active: bool,
    descending: bool,
) -> Div {
    let Some(ts) = palette.tailscale else {
        return div();
    };
    let mut row = div()
        .w_full()
        .h_full()
        .flex()
        .items_center()
        .gap(px(4.))
        .whitespace_nowrap()
        .font_family(tailscale::sans())
        .text_size(theme::font(12.))
        .font_weight(FontWeight::MEDIUM)
        .line_height(relative(1.2))
        .text_color(if active { ts.ink0 } else { palette.ink2 });
    if right {
        row = row.justify_end();
    }
    row = row.child(label);
    if active {
        row = row.child(
            Icon::new(if descending {
                IconName::ChevronDown
            } else {
                IconName::ChevronUp
            })
            .size(px(11.))
            .text_color(palette.accent),
        );
    }
    row
}

pub fn repo_row(
    owner: &WeakEntity<ForkSyncApp>,
    palette: &Palette,
    row_ix: usize,
    cells: &RowCells,
    detail_selected: bool,
    sync_selected: bool,
    cx: &mut Context<TailscaleTableState>,
) -> Stateful<Div> {
    let Some(ts) = palette.tailscale else {
        return div().id(SharedString::from(cells.row_id.clone()));
    };
    let id = cells.id;
    let app_owner: WeakEntity<ForkSyncApp> = (*owner).clone();
    let menu_owner = app_owner.clone();
    div()
        .id(SharedString::from(cells.row_id.clone()))
        .relative()
        .w_full()
        .h_full()
        .font_family(tailscale::sans())
        .text_color(ts.ink0)
        // 选中行整行铺 blue-50（绝对底层，不被表格自带 hover 覆盖）。
        .when(detail_selected, |this| {
            this.child(
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .top_0()
                    .bottom_0()
                    .bg(ts.blue_wash),
            )
        })
        .when(!detail_selected && sync_selected, |this| {
            this.bg(palette.hover)
        })
        .child(
            div()
                .absolute()
                .left(px(8.))
                .right(px(8.))
                .bottom_0()
                .h(px(1.))
                .bg(palette.hairline),
        )
        .on_mouse_down(
            MouseButton::Right,
            cx.listener(move |state, event: &MouseDownEvent, window, cx| {
                cx.stop_propagation();
                let owner = menu_owner.clone();
                let column = state
                    .delegate_mut()
                    .context_column
                    .take()
                    .map(|key| key.to_string());
                let position = event.position;
                window.defer(cx, move |window, cx| {
                    let _ = owner.update(cx, |app, cx| {
                        app.open_repo_row_menu(row_ix, column, position, window, cx)
                    });
                });
            }),
        )
        .on_click(move |event, window, cx| {
            if !event.standard_click() {
                return;
            }
            let owner = app_owner.clone();
            window.defer(cx, move |window, cx| {
                let _ = owner.update(cx, |app, cx| app.select_detail(id, window, cx));
            });
        })
}

pub fn repo_cell(
    palette: &Palette,
    row_ix: usize,
    key: &str,
    cells: &RowCells,
    owner: &WeakEntity<ForkSyncApp>,
    cx: &mut Context<TailscaleTableState>,
) -> AnyElement {
    let Some(ts) = palette.tailscale else {
        return div().into_any_element();
    };
    let app = owner.upgrade();
    let detail_selected = app
        .as_ref()
        .is_some_and(|app| app.read(cx).detail_id == Some(cells.id));
    let fg = ts.ink0;
    let fg2 = palette.ink2;
    let table_data = app.as_ref().map(|app| app.read(cx).table_data());
    let repo = table_data
        .as_ref()
        .and_then(|data| data.rows.iter().find(|row| row.id == cells.id));
    let content: AnyElement = match key {
        "select" => {
            let checked = app
                .as_ref()
                .is_some_and(|app| app.read(cx).is_sync_selected(cells.id));
            let id = cells.id;
            let click_owner = owner.clone();
            div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(
                    div()
                        .id(SharedString::from(cells.checkbox_id.clone()))
                        .cursor_pointer()
                        .on_click(move |event, window, cx| {
                            if !event.standard_click() {
                                return;
                            }
                            cx.stop_propagation();
                            let owner = click_owner.clone();
                            window.defer(cx, move |_, cx| {
                                let _ = owner
                                    .update(cx, |app, cx| app.set_sync_selected(id, !checked, cx));
                            });
                        })
                        .child(tailscale_checkbox(palette, checked, false)),
                )
                .into_any_element()
        }
        "name" => {
            let icon = if cells.fork {
                IconName::GitFork
            } else {
                IconName::Book
            };
            let address = format!("{}/{}", cells.owner, cells.name);
            div()
                .size_full()
                .flex()
                .items_center()
                .gap(px(10.))
                .pl(px(4.))
                .pr(px(10.))
                .font_family(tailscale::sans())
                .child(icon_tile(palette, icon, 36., detail_selected))
                .child(
                    div()
                        .min_w(px(0.))
                        .flex_1()
                        .flex()
                        .flex_col()
                        .gap(px(1.))
                        .child(
                            div()
                                .min_w(px(0.))
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .text_ellipsis()
                                .text_size(theme::font(15.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .line_height(relative(1.2))
                                .text_color(fg)
                                .child(SharedString::from(cells.name.clone())),
                        )
                        .child(
                            div()
                                .min_w(px(0.))
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .text_ellipsis()
                                .font_family(tailscale::mono())
                                .text_size(theme::font(11.))
                                .line_height(relative(1.25))
                                .text_color(fg2)
                                .child(address),
                        ),
                )
                .into_any_element()
        }
        "status" => {
            let (behind, ahead, kind) = app
                .as_ref()
                .and_then(|app| {
                    let data = app.read(cx).table_data();
                    data.statuses
                        .get(&cells.id)
                        .map(|status| (status.behind, status.ahead, status.kind))
                })
                .unwrap_or((0, 0, cells.status_kind));
            let today = OffsetDateTime::now_local().unwrap_or_else(|_| OffsetDateTime::now_utc());
            let buckets = tailscale::commit_day_window(
                repo.and_then(|row| row.latest_commit_at).into_iter(),
                today,
            );
            let top_line: AnyElement = if behind > 0 {
                div()
                    .flex()
                    .items_baseline()
                    .gap(px(3.))
                    .child(
                        div()
                            .font_family(tailscale::mono())
                            .text_size(theme::font(15.))
                            .font_weight(FontWeight::MEDIUM)
                            .line_height(relative(1.))
                            .text_color(fg)
                            .child(behind.to_string()),
                    )
                    .child(
                        div()
                            .font_family(tailscale::sans())
                            .text_size(theme::font(10.5))
                            .text_color(fg2)
                            .child("落后"),
                    )
                    .into_any_element()
            } else {
                div()
                    .font_family(tailscale::sans())
                    .text_size(theme::font(12.5))
                    .font_weight(FontWeight::MEDIUM)
                    .line_height(relative(1.2))
                    .text_color(if kind == StatusKind::Problem {
                        palette.urgent
                    } else {
                        fg2
                    })
                    .whitespace_nowrap()
                    .child(SharedString::from(cells.status_text.clone()))
                    .into_any_element()
            };
            div()
                .size_full()
                .flex()
                .items_center()
                .justify_end()
                .gap(px(10.))
                .child(tailscale::packet_strip(palette, &buckets, 14.))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .items_end()
                        .justify_center()
                        .gap(px(1.))
                        .child(top_line)
                        .child(
                            div()
                                .font_family(tailscale::mono())
                                .text_size(theme::font(11.))
                                .line_height(relative(1.1))
                                .text_color(fg2)
                                .child(format!("{ahead} → {behind}")),
                        ),
                )
                .into_any_element()
        }
        "updated" => {
            let iso = repo
                .and_then(|row| row.latest_commit_at)
                .map(|stamp| tailscale::iso_date(stamp.date()))
                .unwrap_or_else(|| "—".to_owned());
            div()
                .size_full()
                .flex()
                .items_center()
                .justify_end()
                .child(
                    div()
                        .font_family(tailscale::mono())
                        .text_size(theme::font(11.))
                        .text_color(fg2)
                        .child(iso),
                )
                .into_any_element()
        }
        "description" => div()
            .min_w(px(0.))
            .overflow_hidden()
            .whitespace_nowrap()
            .text_ellipsis()
            .font_family(tailscale::sans())
            .text_size(theme::font(12.5))
            .text_color(if cells.description.is_some() {
                fg2
            } else {
                palette.ink3
            })
            .child(SharedString::from(
                cells.description.clone().unwrap_or_else(|| "—".into()),
            ))
            .into_any_element(),
        "homepage" => {
            let Some((label, url)) = &cells.homepage else {
                return div()
                    .font_family(tailscale::sans())
                    .text_size(theme::font(12.))
                    .text_color(fg2)
                    .child("—")
                    .into_any_element();
            };
            let open = url.clone();
            let menu = url.clone();
            let click_owner = owner.clone();
            let menu_owner = owner.clone();
            div()
                .id(SharedString::from(
                    cells.homepage_id.clone().unwrap_or_default(),
                ))
                .min_w(px(0.))
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .font_family(tailscale::sans())
                .text_size(theme::font(12.))
                .text_color(ts.blue_ink)
                .cursor_pointer()
                .hover(move |style| style.opacity(0.72))
                .child(SharedString::from(label.clone()))
                .on_click(move |event, window, cx| {
                    if !event.standard_click() {
                        return;
                    }
                    let owner = click_owner.clone();
                    let url = open.clone();
                    window.defer(cx, move |_, cx| {
                        let _ = owner.update(cx, |app, cx| app.open_url(&url, cx));
                    });
                })
                .on_mouse_down(MouseButton::Right, move |event, window, cx| {
                    cx.stop_propagation();
                    let owner = menu_owner.clone();
                    let url = menu.clone();
                    let position = event.position;
                    window.defer(cx, move |_, cx| {
                        let _ = owner.update(cx, |app, cx| {
                            app.open_link_menu(Some(url.to_string()), position, cx)
                        });
                    });
                })
                .into_any_element()
        }
        _ => div().into_any_element(),
    };
    let _ = row_ix;
    let context_key = SharedString::from(key.to_owned());
    div()
        .size_full()
        .min_w(px(0.))
        .flex()
        .items_center()
        .when(key != "select", |this| {
            this.on_mouse_down(
                MouseButton::Right,
                cx.listener(move |state, _, _, _| {
                    state.delegate_mut().context_column = Some(context_key.clone());
                }),
            )
        })
        .child(content)
        .into_any_element()
}

fn tailscale_checkbox(palette: &Palette, checked: bool, indeterminate: bool) -> Div {
    let Some(ts) = palette.tailscale else {
        return div();
    };
    let active = checked || indeterminate;
    div()
        .size(px(16.))
        .flex_shrink_0()
        .rounded(px(palette.shape.checkbox_radius))
        .border(px(1.5))
        .border_color(if active { palette.accent } else { ts.edge })
        .bg(if active {
            palette.accent
        } else {
            palette.surface1
        })
        .flex()
        .items_center()
        .justify_center()
        .when(checked, |this| {
            this.child(
                Icon::new(IconName::Check)
                    .size(px(10.))
                    .text_color(palette.on_action),
            )
        })
        .when(!checked && indeterminate, |this| {
            this.child(div().w(px(7.)).h(px(1.5)).bg(palette.on_action))
        })
}

pub(crate) fn checkbox_face(palette: &Palette, checked: bool, indeterminate: bool) -> Div {
    tailscale_checkbox(palette, checked, indeterminate)
}
