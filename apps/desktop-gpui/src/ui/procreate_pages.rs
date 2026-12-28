//! Procreate-inspired 皮肤的整页布局：仓库图库、详情画布、令牌画布与设置。
//!
//! 只借鉴色彩、字体、圆角与排版语言，不使用 Procreate 的商标、Logo 或业务素材。
//! 业务数据、元素 id、右键菜单、快捷键与原 GPUI 基准保持一致，只替换视觉结构。

use std::time::Duration;

use gpui_kit::assets::IconName;
use gpui_kit::component::{Icon, Sizable, table::DataTable, table::TableState};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use gfs_model::{StatusFilter, StatusKind};
use gfs_session::table::RowCells;
use gfs_settings::Page;

use crate::{
    app::ForkSyncApp,
    theme::{self, Palette},
    ui::{procreate, repo_table, scroll_glide, widgets},
};

mod details;
mod settings;
mod tokens;

type ProcreateTableState = TableState<repo_table::RepoDelegate>;
const DOCS_URL: &str =
    "https://docs.github.com/en/rest/repos/repos#sync-a-fork-branch-with-the-upstream-repository";

fn shell_card(palette: &Palette) -> Div {
    let p = palette.procreate.expect("procreate palette");
    div()
        .rounded(px(palette.shape.panel_radius))
        .border_1()
        .border_color(p.hair)
        .bg(p.chrome)
}

fn panel_card(palette: &Palette) -> Div {
    let p = palette.procreate.expect("procreate palette");
    div()
        .rounded(px(palette.shape.panel_radius))
        .border_1()
        .border_color(p.hair)
        .bg(p.panel)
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

fn details_splitter(
    palette: &Palette,
    dragging: bool,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let p = palette.procreate.expect("procreate palette");
    let grip = div()
        .absolute()
        .top(relative(0.5))
        .mt(px(-16.))
        .left(px(6.))
        .w(px(2.))
        .h(px(32.))
        .rounded(px(1.))
        .bg(if dragging { p.blue } else { p.ink3 })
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
        .left(px(-12.))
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
// 仓库图库（boards）：页头 → 绘图板 + 3 行笔刷库 → 分段工具栏 → 图库列表
// ===========================================================================

pub fn repo_page(
    app: &ForkSyncApp,
    palette: &Palette,
    window: &mut Window,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let target = if app.settings.value.details_shown {
        crate::app::clamp_details_width(window, app, app.settings.value.details_width)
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

    let left = div()
        .flex_1()
        .min_w(px(0.))
        .min_h(px(0.))
        .h_full()
        .flex()
        .flex_col()
        .child(table_panel(app, palette, window, pane_width, cx));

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
                    .ml(px(14.))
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
        .px(px(procreate::MARGIN))
        .pt(px(10.))
        .pb(px(8.))
        .font_family(procreate::sans())
        .child(procreate::page_header(
            palette,
            "图库 · 仓库",
            "仓库图库",
            Some(app.metrics().repos),
            "每个仓库是一支笔，落后提交数决定笔压。",
            page_actions(app, palette, cx),
        ))
        .child(procreate_metrics(app, palette, cx))
        .child(content)
        .when(app.details_drag.is_some(), |this| {
            this.child(drag_capture(cx))
        })
        .into_any_element()
}

fn page_actions(app: &ForkSyncApp, palette: &Palette, cx: &mut Context<ForkSyncApp>) -> Div {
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
        .gap(px(6.))
        .child(reload)
        .child(check)
        .child(sync)
}

struct BrushEntry {
    id: u64,
    name: String,
    behind: u32,
    ahead: u32,
    fork: bool,
}

fn brush_entries(app: &ForkSyncApp) -> Vec<BrushEntry> {
    let data = app.table_data();
    data.cells
        .iter()
        .map(|cell| {
            let status = data.statuses.get(&cell.id);
            BrushEntry {
                id: cell.id,
                name: cell.name.to_string(),
                behind: status.map_or(0, |s| s.behind),
                ahead: status.map_or(0, |s| s.ahead),
                fork: cell.fork,
            }
        })
        .collect()
}

/// 绘图板（BrushBoard）：左 40pt 侧栏刻度 + 蓝压感笔触画布（顶部 ×N、下方名称与 why）；
/// 右 3 行笔刷库列表（按落后降序，当前选中行整行蓝底）。
fn procreate_metrics(
    app: &ForkSyncApp,
    palette: &Palette,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let Some(p) = palette.procreate else {
        return div().into_any_element();
    };
    let entries = brush_entries(app);
    let mut ranked: Vec<usize> = (0..entries.len()).collect();
    ranked.sort_by(|a, b| entries[*b].behind.cmp(&entries[*a].behind));
    let current_ix = app
        .detail_id
        .and_then(|id| entries.iter().position(|entry| entry.id == id))
        .or_else(|| ranked.first().copied());
    let current = current_ix.map(|ix| &entries[ix]);
    let current_id = current.map(|entry| entry.id);
    let max_behind = entries.iter().map(|entry| entry.behind).max().unwrap_or(0);
    let current_behind = current.map_or(0, |entry| entry.behind);
    let why = if let Some(entry) = current {
        format!(
            "默认分支落后上游 {} 个提交，本地领先 {} 个 · 末点为当前仓库（√ 尺度）",
            entry.behind, entry.ahead
        )
    } else {
        "选择一个 Token 并加载仓库后，这里会画出第一笔。".to_owned()
    };
    // 当前仓库永远作最后一个点（笔尖在右），前面最多 13 个对比仓库；不伪造 14 天历史。
    let values: Vec<u32> = current
        .map(|entry| {
            let mut values: Vec<u32> = entries
                .iter()
                .filter(|other| other.id != entry.id)
                .take(13)
                .map(|other| other.behind)
                .collect();
            values.push(entry.behind);
            values
        })
        .unwrap_or_default();

    let canvas = procreate::canvas_surface(palette, 170.)
        .when(values.is_empty(), |this| {
            this.child(procreate::drawing_grid(palette)).child(
                div()
                    .size_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .font_family(procreate::sans())
                    .text_size(theme::font(12.))
                    .text_color(p.canvas_ink2)
                    .child("空画布 · 加载仓库后画出第一笔"),
            )
        })
        .when(!values.is_empty(), |this| {
            this.child(procreate::stroke_canvas(&values, p.blue, 0x5052_4F43))
                .child(
                    div()
                        .absolute()
                        .top(px(7.))
                        .left(px(8.))
                        .px(px(5.))
                        .py(px(2.))
                        .rounded(px(3.))
                        .bg(p.void)
                        .flex()
                        .flex_col()
                        .font_family(procreate::sans())
                        .child(
                            procreate::tabular(div())
                                .text_size(theme::font(17.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .line_height(relative(1.1))
                                .text_color(p.stroke)
                                .child(format!("×{current_behind}")),
                        )
                        .child(
                            div()
                                .text_size(theme::font(10.))
                                .line_height(relative(1.2))
                                .text_color(p.canvas_ink2)
                                .child("当前仓库 · 末点为笔尖"),
                        ),
                )
        });

    let board =
        div()
            .flex_1()
            .min_w(px(0.))
            .h(px(252.))
            .flex()
            .rounded(px(palette.shape.panel_radius))
            .border_1()
            .border_color(p.hair)
            .bg(p.chrome)
            .overflow_hidden()
            .child(div().h_full().w(px(42.)).flex_shrink_0().pt(px(10.)).child(
                procreate::scale_ruler(palette, 170., max_behind, current_behind),
            ))
            .child(
                div()
                    .min_w(px(0.))
                    .flex_1()
                    .h_full()
                    .pt(px(10.))
                    .pr(px(10.))
                    .pb(px(8.))
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .child(canvas)
                    .child(div().flex_1())
                    .child(
                        div()
                            .min_w(px(0.))
                            .flex()
                            .flex_col()
                            .gap(px(1.))
                            .font_family(procreate::sans())
                            .child(
                                div()
                                    .min_w(px(0.))
                                    .overflow_hidden()
                                    .whitespace_nowrap()
                                    .text_ellipsis()
                                    .text_size(theme::font(12.))
                                    .line_height(relative(1.3))
                                    .text_color(p.ink2)
                                    .child(why),
                            ),
                    ),
            );

    let mut ordered = Vec::with_capacity(ranked.len());
    if let Some(ix) = current_ix {
        ordered.push(ix);
    }
    ordered.extend(ranked.iter().copied().filter(|ix| Some(*ix) != current_ix));
    let list_rows: Vec<AnyElement> = ordered
        .iter()
        .take(3)
        .enumerate()
        .map(|(rank, &ix)| {
            let entry = &entries[ix];
            let selected = current_id == Some(entry.id);
            let id = entry.id;
            let fg = if selected { p.on_blue } else { p.ink };
            let fg2 = if selected {
                p.on_blue.opacity(0.76)
            } else {
                p.ink2
            };
            let preview = procreate::brush_preview(
                &[entry.behind.max(1); 4],
                if selected { p.on_blue } else { p.stroke },
                19 + rank as u32,
            );
            div()
                .id(("procreate-brush-row", rank))
                .h(px(64.))
                .w_full()
                .flex_shrink_0()
                .flex()
                .items_center()
                .gap(px(10.))
                .px(px(8.))
                .rounded(px(8.))
                .cursor_pointer()
                .font_family(procreate::sans())
                .when(selected, |this| this.bg(p.row_selected))
                .when(!selected, |this| {
                    this.hover(move |style| style.bg(p.row_hover))
                })
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.show_detail(id, window, cx);
                }))
                .child(procreate::app_tile(
                    palette,
                    if entry.fork {
                        IconName::GitFork
                    } else {
                        IconName::Book
                    },
                    34.,
                    selected,
                ))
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
                                .text_size(theme::font(14.))
                                .font_weight(FontWeight::MEDIUM)
                                .line_height(relative(1.2))
                                .text_color(fg)
                                .child(entry.name.clone()),
                        )
                        .child(
                            div()
                                .min_w(px(0.))
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .text_ellipsis()
                                .text_size(theme::font(11.5))
                                .text_color(fg2)
                                .child(format!("{} → {}", entry.ahead, entry.behind)),
                        ),
                )
                .child(preview)
                .child(
                    div()
                        .flex_shrink_0()
                        .flex()
                        .flex_col()
                        .items_end()
                        .font_family(procreate::sans())
                        .child(
                            procreate::tabular(div())
                                .text_size(theme::font(13.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .line_height(relative(1.15))
                                .text_color(fg)
                                .child(format!("×{}", entry.behind)),
                        )
                        .child(
                            div()
                                .text_size(theme::font(10.))
                                .text_color(fg2)
                                .child("落后"),
                        ),
                )
                .into_any_element()
        })
        .collect();

    let right = div()
        .w(px(338.))
        .h(px(252.))
        .flex_shrink_0()
        .flex()
        .flex_col()
        .p(px(8.))
        .rounded(px(palette.shape.panel_radius))
        .border_1()
        .border_color(p.hair)
        .bg(p.chrome)
        .font_family(procreate::sans())
        .child(
            div()
                .h(px(30.))
                .flex_shrink_0()
                .px(px(8.))
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_size(theme::font(14.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(p.ink)
                        .child("笔刷库"),
                )
                .child(
                    div()
                        .text_size(theme::font(11.))
                        .text_color(p.ink2)
                        .child("按落后降序"),
                ),
        )
        .when(list_rows.is_empty(), |this| {
            this.child(
                div()
                    .flex_1()
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(theme::font(12.))
                    .text_color(p.ink2)
                    .child("暂无笔刷"),
            )
        })
        .children(list_rows)
        .child(div().flex_1())
        .child(
            div()
                .h(px(44.))
                .flex_shrink_0()
                .px(px(8.))
                .flex()
                .items_center()
                .justify_between()
                .border_t_1()
                .border_color(p.hair)
                .child(
                    div()
                        .text_size(theme::font(11.5))
                        .text_color(p.ink2)
                        .child(format!(
                            "{} 个仓库 · {} 个落后",
                            app.repos.len(),
                            app.metrics().behind
                        )),
                )
                .child(
                    div()
                        .text_size(theme::font(11.5))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(p.stroke)
                        .child(format!("已选 {}", app.metrics().selected)),
                ),
        );

    div()
        .flex_shrink_0()
        .w_full()
        .h(px(palette.shape.metrics_height))
        .mb(px(12.))
        .flex()
        .gap(px(14.))
        .child(board)
        .child(right)
        .into_any_element()
}

fn table_panel(
    app: &ForkSyncApp,
    palette: &Palette,
    _window: &mut Window,
    pane_width: f32,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let Some(p) = palette.procreate else {
        return div().into_any_element();
    };
    let toolbar = div()
        .h(px(46.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(14.))
        .px(px(12.))
        .border_b_1()
        .border_color(p.hair)
        .child(widgets::segmented(
            "repo-scope",
            palette,
            widgets::SegmentStyle::Full,
            [
                (true, "Fork", IconName::GitFork),
                (false, "全部", IconName::List),
            ]
            .into_iter()
            .map(|(only_forks, label, icon)| {
                widgets::Segment::new(
                    SharedString::from(if only_forks {
                        "scope-forks"
                    } else {
                        "scope-all"
                    }),
                    label,
                    app.only_forks == only_forks,
                )
                .icon(icon)
                .on_click(cx.listener(move |this, _, _, cx| this.set_only_forks(only_forks, cx)))
            })
            .collect(),
        ))
        .child(div().h(px(18.)).w(px(1.)).flex_shrink_0().bg(p.hair))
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
            .map(|(filter, label, symbol)| {
                let segment = widgets::Segment::new(
                    SharedString::from(format!("chip-{}", filter.label())),
                    label,
                    app.filter == filter,
                )
                .count(app.counts.get(filter))
                .on_click(cx.listener(move |this, _, _, cx| this.set_filter(filter, cx)));
                match symbol {
                    Some(kind) => segment.symbol(kind, 0),
                    None => segment.icon(IconName::List),
                }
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
    let _ = pane_width;

    let body: AnyElement = if app.vault.active().is_none() && !app.fixture {
        procreate::state(
            palette,
            Some(IconName::KeyRound),
            "还没有可用的 Token",
            "先添加一个 GitHub Personal Access Token，再加载仓库。",
            Some(
                widgets::button("go-tokens", palette, widgets::Tone::Primary)
                    .child("添加 Token")
                    .on_click(cx.listener(|this, _, _, cx| this.set_page(Page::Tokens, cx)))
                    .into_any_element(),
            ),
            false,
        )
    } else if app.loading {
        widgets::loading_state(
            palette,
            "正在加载仓库…",
            "正在从 api.github.com 读取仓库列表与默认分支最新提交。",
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

    shell_card(palette)
        .flex_1()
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
                .font_family(procreate::sans())
                .text_size(theme::font(12.))
                .text_color(p.ink2)
                .child(format!("图库 · 当前列表 {count} 个仓库"))
                .child(format!("合计落后 {total_behind} 次")),
        )
        .child(div().h(px(1.)).flex_shrink_0().bg(p.hair))
        .child(div().flex_1().min_h_0().child(body))
        .into_any_element()
}

// ===========================================================================
// 仓库表：自定义行 / 单元格 / 表头（保留 DataTable 的排序、列宽与右键菜单）
// ===========================================================================

pub fn repo_th_label(
    palette: &Palette,
    _key: &str,
    label: SharedString,
    right: bool,
    active: bool,
    descending: bool,
) -> Div {
    let p = palette.procreate.expect("procreate palette");
    let mut row = div()
        .w_full()
        .h_full()
        .flex()
        .items_center()
        .gap(px(3.))
        .whitespace_nowrap()
        .font_family(procreate::sans())
        .text_size(theme::font(11.5))
        .font_weight(FontWeight::MEDIUM)
        .line_height(relative(1.2))
        .text_color(if active { p.ink } else { p.ink2 });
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
            .text_color(p.blue),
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
    cx: &mut Context<ProcreateTableState>,
) -> Stateful<Div> {
    let p = palette.procreate.expect("procreate palette");
    let id = cells.id;
    let app_owner: WeakEntity<ForkSyncApp> = (*owner).clone();
    let menu_owner = app_owner.clone();
    div()
        .id(SharedString::from(cells.row_id.clone()))
        .relative()
        .w_full()
        .h_full()
        .font_family(procreate::sans())
        .text_color(if detail_selected { p.on_blue } else { p.ink })
        // 选中即蓝：以绝对底层铺蓝，避免表格自带的 hover 覆盖选中底色。
        .when(detail_selected, |this| {
            this.child(
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .top_0()
                    .bottom_0()
                    .bg(p.row_selected),
            )
        })
        .when(!detail_selected && sync_selected, |this| {
            this.bg(p.row_hover)
        })
        // 行间发丝线（选中蓝行上换成白 18% 细线）。
        .child(
            div()
                .absolute()
                .left(px(8.))
                .right(px(8.))
                .bottom_0()
                .h(px(1.))
                .bg(if detail_selected {
                    p.on_blue.opacity(0.18)
                } else {
                    p.hair
                }),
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
    cx: &mut Context<ProcreateTableState>,
) -> AnyElement {
    let p = palette.procreate.expect("procreate palette");
    let app = owner.upgrade();
    let detail_selected = app
        .as_ref()
        .is_some_and(|app| app.read(cx).detail_id == Some(cells.id));
    let fg = if detail_selected { p.on_blue } else { p.ink };
    let fg2 = if detail_selected {
        p.on_blue.opacity(0.76)
    } else {
        p.ink2
    };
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
                        .child(procreate_checkbox(palette, checked, false, detail_selected)),
                )
                .into_any_element()
        }
        "name" => {
            let icon = if cells.fork {
                IconName::GitFork
            } else {
                IconName::Book
            };
            div()
                .size_full()
                .flex()
                .items_center()
                .gap(px(10.))
                .pl(px(6.))
                .pr(px(10.))
                .font_family(procreate::sans())
                .child(procreate::app_tile(palette, icon, 34., detail_selected))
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
                                .font_weight(FontWeight::MEDIUM)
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
                                .text_size(theme::font(12.))
                                .line_height(relative(1.2))
                                .text_color(fg2)
                                .child(SharedString::from(cells.owner.clone())),
                        ),
                )
                .into_any_element()
        }
        "status" => {
            let (behind, ahead) = app
                .as_ref()
                .and_then(|app| {
                    let data = app.read(cx).table_data();
                    data.statuses
                        .get(&cells.id)
                        .map(|status| (status.behind, status.ahead))
                })
                .unwrap_or((0, 0));
            let mut col = div()
                .size_full()
                .flex()
                .flex_col()
                .items_end()
                .justify_center()
                .gap(px(1.))
                .pr(px(8.))
                .font_family(procreate::sans());
            if behind > 0 || cells.status_kind == StatusKind::Behind {
                col = col.child(
                    div()
                        .flex()
                        .items_baseline()
                        .gap(px(4.))
                        .child(
                            procreate::tabular(div())
                                .text_size(theme::font(20.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .line_height(relative(1.))
                                .text_color(fg)
                                .child(behind.to_string()),
                        )
                        .child(
                            div()
                                .text_size(theme::font(10.5))
                                .text_color(fg2)
                                .child("落后"),
                        ),
                );
            } else {
                let color = if detail_selected {
                    p.on_blue
                } else {
                    match cells.status_kind {
                        StatusKind::Latest | StatusKind::Synced => palette.ok,
                        StatusKind::Problem => palette.urgent,
                        _ => p.ink2,
                    }
                };
                col = col.child(
                    div()
                        .text_size(theme::font(12.5))
                        .font_weight(FontWeight::MEDIUM)
                        .line_height(relative(1.2))
                        .text_color(color)
                        .whitespace_nowrap()
                        .child(SharedString::from(cells.status_text.clone())),
                );
            }
            col = col.child(
                procreate::tabular(div())
                    .text_size(theme::font(11.))
                    .line_height(relative(1.1))
                    .text_color(fg2)
                    .child(format!("{ahead} → {behind}")),
            );
            col.into_any_element()
        }
        "updated" => div()
            .size_full()
            .flex()
            .items_center()
            .justify_end()
            .font_family(procreate::sans())
            .child(
                procreate::tabular(div())
                    .text_size(theme::font(12.))
                    .text_color(fg2)
                    .child(SharedString::from(cells.updated.clone())),
            )
            .into_any_element(),
        "description" => div()
            .min_w(px(0.))
            .overflow_hidden()
            .whitespace_nowrap()
            .text_ellipsis()
            .font_family(procreate::sans())
            .text_size(theme::font(12.5))
            .text_color(if cells.description.is_some() {
                fg2
            } else {
                p.ink3
            })
            .child(SharedString::from(
                cells.description.clone().unwrap_or_else(|| "—".into()),
            ))
            .into_any_element(),
        "homepage" => {
            let Some((label, url)) = &cells.homepage else {
                return div()
                    .font_family(procreate::sans())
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
                .font_family(procreate::sans())
                .text_size(theme::font(12.))
                .text_color(fg)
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

fn procreate_checkbox(
    palette: &Palette,
    checked: bool,
    indeterminate: bool,
    selected_row: bool,
) -> Div {
    let p = palette.procreate.expect("procreate palette");
    let active = checked || indeterminate;
    let (border, bg) = if selected_row {
        if active {
            (p.on_blue, p.on_blue)
        } else {
            (p.on_blue, p.on_blue.opacity(0.))
        }
    } else if active {
        (p.blue, p.blue)
    } else {
        (p.ink3, p.ink3.opacity(0.))
    };
    div()
        .size(px(16.))
        .rounded(px(palette.shape.checkbox_radius))
        .border(px(1.5))
        .border_color(border)
        .bg(bg)
        .flex()
        .items_center()
        .justify_center()
        .when(checked, |this| {
            this.child(
                Icon::new(IconName::Check)
                    .size(px(10.))
                    .text_color(if selected_row { p.blue } else { p.on_blue }),
            )
        })
        .when(!checked && indeterminate, |this| {
            this.child(
                div()
                    .w(px(7.))
                    .h(px(1.5))
                    .bg(if selected_row { p.blue } else { p.on_blue }),
            )
        })
}

pub(crate) fn checkbox_face(palette: &Palette, checked: bool, indeterminate: bool) -> Div {
    procreate_checkbox(palette, checked, indeterminate, false)
}

pub use details::render as details_page;
pub use settings::render as settings_page;
pub use tokens::render as tokens_page;
