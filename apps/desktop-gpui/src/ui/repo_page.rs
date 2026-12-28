use std::time::Duration;

use gpui_kit::assets::IconName;
use gpui_kit::component::{Sizable, table::DataTable};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use gfs_model::{StatusFilter, StatusKind};
use gfs_settings::Page;

use crate::{
    app::ForkSyncApp,
    theme::{self, Palette},
    ui::{details, metrics, scroll_glide, widgets},
};

pub fn render(app: &ForkSyncApp, window: &mut Window, cx: &mut Context<ForkSyncApp>) -> AnyElement {
    let palette = Palette::current(cx);
    if palette.amie.is_some() {
        return crate::ui::amie_pages::repo_page(app, &palette, window, cx);
    }
    if palette.procreate.is_some() {
        return crate::ui::procreate_pages::repo_page(app, &palette, window, cx);
    }
    if palette.tailscale.is_some() {
        return crate::ui::tailscale_pages::repo_page(app, &palette, window, cx);
    }
    if palette.playdate.is_some() {
        return playdate_page(app, &palette, window, cx);
    }
    // 详情栏宽度：开关时做 200ms 过渡，拖动时立即跟手。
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
    let content = div()
        .flex_1()
        .min_h_0()
        .flex()
        .overflow_hidden()
        .when(palette.figma.is_some(), |this| this.mt(px(14.)))
        .child(table_panel(app, window, pane_width, cx))
        .when(pane_width > 0.5, |this| {
            this.child(
                div()
                    .w(px(pane_width))
                    .h_full()
                    .when(palette.nomos.is_some(), |this| {
                        this.ml(px(20.))
                            .pl(px(20.))
                            .border_l_1()
                            .border_color(palette.nomos.map_or(palette.hairline, |skin| skin.rule))
                    })
                    .when(palette.ikea.is_some(), |this| this.ml(px(16.)))
                    .when(palette.monzo.is_some(), |this| this.ml(px(20.)))
                    .when(palette.playstation.is_some(), |this| this.ml(px(20.)))
                    .when(palette.remarkable.is_some(), |this| {
                        this.ml(px(20.))
                            .pl(px(20.))
                            .border_l_1()
                            .border_color(palette.hairline)
                    })
                    .when(
                        palette.nomos.is_none()
                            && palette.ikea.is_none()
                            && palette.remarkable.is_none()
                            && palette.monzo.is_none()
                            && palette.playstation.is_none(),
                        |this| this.ml(px(12.)),
                    )
                    .flex_shrink_0()
                    .flex()
                    .flex_col()
                    .overflow_hidden()
                    .child(
                        div()
                            .flex_1()
                            .min_h_0()
                            .child(details::render(app, window, cx)),
                    ),
            )
        });
    div()
        .relative()
        .size_full()
        .min_h_0()
        .flex()
        .flex_col()
        .when(palette.framework.is_some(), |this| {
            this.px(px(20.)).pt(px(14.)).pb(px(12.))
        })
        .when(palette.feishu.is_some(), |this| {
            this.px(px(18.)).pt(px(14.)).pb(px(12.))
        })
        .when(palette.teenage.is_some(), |this| {
            this.px(px(20.)).pt(px(14.)).pb(px(12.))
        })
        .when(palette.nomos.is_some(), |this| {
            this.px(px(24.)).pt(px(16.)).pb(px(14.))
        })
        .when(palette.remarkable.is_some(), |this| {
            this.px(px(24.)).pt(px(14.)).pb(px(12.))
        })
        .when(palette.ikea.is_some(), |this| {
            this.px(px(16.)).pt(px(14.)).pb(px(12.))
        })
        .when(palette.monzo.is_some(), |this| {
            this.px(px(crate::ui::monzo::MARGIN))
                .pt(px(12.))
                .pb(px(14.))
        })
        .when(palette.playstation.is_some(), |this| {
            this.px(px(crate::ui::playstation::MARGIN))
                .pt(px(12.))
                .pb(px(10.))
        })
        .when(
            palette.framework.is_none()
                && palette.feishu.is_none()
                && palette.teenage.is_none()
                && palette.nomos.is_none()
                && palette.ikea.is_none()
                && palette.remarkable.is_none()
                && palette.monzo.is_none()
                && palette.playstation.is_none(),
            |this| this.p(px(theme::PAGE_PADDING)),
        )
        .child(widgets::page_header(
            &palette,
            "REPOSITORIES",
            "仓库",
            Some(app.metrics().repos),
            "批量同步 Fork 到上游默认分支",
            page_actions(app, &palette, cx),
        ))
        .when(palette.feishu.is_some(), |this| {
            let metrics = app.metrics();
            this.child(widgets::feishu_callout(
                &palette,
                IconName::Lightbulb,
                format!(
                    "今日概览：共 {} 个仓库，{} 个落后上游，已选 {} 个待同步。",
                    metrics.repos, metrics.behind, metrics.selected
                ),
            ))
        })
        .child(metrics::render(app, cx))
        .child(content)
        .when(app.details_drag.is_some(), |this| {
            this.child(drag_capture(cx))
        })
        .into_any_element()
}

/// 页面标题栏右侧的唯一操作组：重新加载、检查状态为次级按钮，
/// 同步选中是整页唯一的主题蓝主按钮。
fn page_actions(app: &ForkSyncApp, palette: &Palette, cx: &mut Context<ForkSyncApp>) -> Div {
    if palette.teenage.is_some() {
        return teenage_page_actions(app, palette, cx);
    }
    let secondary_tone = if palette.nomos.is_some() {
        widgets::Tone::Ghost
    } else {
        widgets::Tone::Secondary
    };
    let reload = widgets::with_icon_probe(
        widgets::icon_text_button(
            "reload-repos",
            "reload-repos",
            IconName::RefreshCw,
            "重新加载",
            palette,
            secondary_tone,
            app.loading,
        )
        .disabled(app.loading)
        .on_click(cx.listener(|this, _, _, cx| this.load_repos(cx))),
        "reload-repos",
    );
    let check_disabled = app.loading || app.checking || app.syncing || app.repos.is_empty();
    let check = widgets::with_icon_probe(
        widgets::icon_text_button(
            "check-status",
            "check-status",
            IconName::ListCheck,
            "检查状态",
            palette,
            secondary_tone,
            app.checking,
        )
        .disabled(check_disabled)
        .on_click(cx.listener(|this, _, _, cx| this.check_status(cx))),
        "check-status",
    );
    let sync_label = format!("同步选中 ({})", app.sync_selected.len());
    let sync = widgets::with_icon_probe(
        widgets::icon_text_button(
            "sync-selected",
            "sync-selected",
            IconName::GitFork,
            sync_label,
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
        .child(reload)
        .child(check)
        .child(sync)
}

/// TE 页面动作组：一条机身灰键盘条，放白键（重新加载 / 检查状态 / 同步选中）
/// 与一颗只画右箭头的橙色方键，构成页面唯一主动作。
fn teenage_page_actions(
    app: &ForkSyncApp,
    palette: &Palette,
    cx: &mut Context<ForkSyncApp>,
) -> Div {
    let Some(teenage) = palette.teenage else {
        return div();
    };
    let sync_disabled = app.checking || app.syncing || app.sync_selected.is_empty();
    let reload = widgets::with_icon_probe(
        widgets::teenage_key_button(
            "reload-repos",
            "reload-repos",
            Some(IconName::RefreshCw),
            "重新加载",
            palette,
            widgets::TeenageKey::White,
            app.loading,
        )
        .disabled(app.loading)
        .on_click(cx.listener(|this, _, _, cx| this.load_repos(cx))),
        "reload-repos",
    );
    let check_disabled = app.loading || app.checking || app.syncing || app.repos.is_empty();
    let check = widgets::with_icon_probe(
        widgets::teenage_key_button(
            "check-status",
            "check-status",
            Some(IconName::ListCheck),
            "检查状态",
            palette,
            widgets::TeenageKey::White,
            app.checking,
        )
        .disabled(check_disabled)
        .on_click(cx.listener(|this, _, _, cx| this.check_status(cx))),
        "check-status",
    );
    let sync_label = format!("同步选中 ({})", app.sync_selected.len());
    let sync = widgets::with_icon_probe(
        widgets::teenage_key_button(
            "sync-selected",
            "sync-selected",
            Some(IconName::GitFork),
            sync_label,
            palette,
            widgets::TeenageKey::White,
            app.syncing,
        )
        .disabled(sync_disabled)
        .on_click(cx.listener(|this, _, _, cx| this.request_sync(cx))),
        "sync-selected",
    );
    let sync_go = widgets::with_icon_probe(
        widgets::teenage_square_key(
            "sync-selected-go",
            "sync-selected-go",
            IconName::ChevronRight,
            palette,
            widgets::TeenageKey::Orange,
            app.syncing,
        )
        .disabled(sync_disabled)
        .tooltip(widgets::text_tooltip("同步选中的 Fork 到上游默认分支"))
        .on_click(cx.listener(|this, _, _, cx| this.request_sync(cx))),
        "sync-selected-go",
    );
    div()
        .flex()
        .items_center()
        .gap(px(6.))
        .p(px(4.))
        .rounded(px(palette.shape.menu_radius))
        .border_1()
        .border_color(teenage.rule)
        .bg(teenage.body)
        .child(reload)
        .child(check)
        .child(sync)
        .child(sync_go)
}

/// 拖动详情栏分隔条时接管整个窗口的移动与松开事件，指针离开分隔条也不会丢拖。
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
                        // 松开发生在窗口外时，下一次移动事件里按钮已不再按下。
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
    .size_0()
    .into_any_element()
}

/// 列宽拖拽指示：指针靠近列右缘 5px 内时，在该边缘画一条 2px 的主题蓝竖线；
/// 拖动时固定在被拖的边上，并随列宽逐帧移动。
fn column_edge_overlay(cx: &mut Context<ForkSyncApp>) -> AnyElement {
    let owner = cx.entity().downgrade();
    canvas(
        |_, _, _| {},
        move |_, _, window, cx| {
            let moving = owner.clone();
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
                if phase != DispatchPhase::Capture {
                    return;
                }
                let _ = moving.update(cx, |this, cx| {
                    this.track_repo_column_edge(event.position, cx)
                });
            });
            let pressing = owner.clone();
            window.on_mouse_event(move |event: &MouseDownEvent, phase, _, cx| {
                if phase == DispatchPhase::Capture && event.button == MouseButton::Left {
                    let _ = pressing.update(cx, |this, cx| this.begin_repo_column_drag(cx));
                }
            });
            let releasing = owner.clone();
            window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
                if phase == DispatchPhase::Capture && event.button == MouseButton::Left {
                    let _ = releasing
                        .update(cx, |this, cx| this.end_repo_column_drag(event.position, cx));
                }
            });

            let Some(app) = owner.upgrade() else {
                return;
            };
            let app = app.read(cx);
            let Some(index) = app.repo_edge_drag.or(app.repo_edge_hover) else {
                return;
            };
            let Some(cell) = app.repo_header_bounds.borrow().get(&index).copied() else {
                return;
            };
            let palette = Palette::current(cx);
            let color = if app.repo_edge_drag == Some(index) {
                palette.accent
            } else {
                palette.accent.opacity(0.8)
            };
            let x = cell.right() - px(1.);
            // 组件自带的灰色拖拽边线占满整个表头高度。先用面板面的不透明色
            // 盖住它（指针在列缘时表头格被把手遮挡，底色就是面板面），再画
            // 短指示线。
            window.paint_quad(fill(
                Bounds::new(
                    point(x, cell.top()),
                    size(px(2.), cell.size.height - px(1.)),
                ),
                palette.surface,
            ));
            window.paint_quad(fill(column_edge_line(cell), color));
        },
    )
    .absolute()
    .inset_0()
    .into_any_element()
}

/// 列右缘指示线：表头高度减 12px，并垂直居中于表头。
fn column_edge_line(cell: Bounds<Pixels>) -> Bounds<Pixels> {
    let height = cell.size.height - px(12.);
    Bounds::new(
        point(
            cell.right() - px(1.),
            cell.top() + (cell.size.height - height) / 2.,
        ),
        size(px(2.), height),
    )
}

fn table_panel(
    app: &ForkSyncApp,
    window: &mut Window,
    pane_width: f32,
    cx: &mut Context<ForkSyncApp>,
) -> Div {
    let palette = Palette::current(cx);
    // 详情栏占用宽度后，工具栏可用空间变窄：按表格宽度逐级收起计数与文字，
    // 避免最右侧工具栏按钮被面板裁切。
    let nav = if app.nav_expanded {
        theme::NAV_WIDTH
    } else {
        theme::NAV_RAIL
    };
    let page_margin = if palette.nomos.is_some() || palette.remarkable.is_some() {
        24.
    } else if palette.playstation.is_some() {
        crate::ui::playstation::MARGIN
    } else if palette.ikea.is_some() || palette.monzo.is_some() {
        if palette.monzo.is_some() {
            crate::ui::monzo::MARGIN
        } else {
            16.
        }
    } else {
        theme::PAGE_PADDING
    };
    let gap = if pane_width > 0.5 {
        if palette.nomos.is_some()
            || palette.remarkable.is_some()
            || palette.monzo.is_some()
            || palette.playstation.is_some()
        {
            20.
        } else if palette.ikea.is_some() {
            16.
        } else {
            12.
        }
    } else {
        0.
    };
    let table_width =
        f32::from(window.viewport_size().width) - nav - 2. * page_margin - pane_width - gap;
    // Feishu 视图标签栏是文字下划线标签：略放宽阈值，详情栏展开时仍保留文字标签。
    // Nomos 分段是一排文字 + 蓝色短针：始终显示文字与计数。
    let filter_style = if palette.nomos.is_some()
        || palette.ikea.is_some()
        || palette.remarkable.is_some()
        || palette.monzo.is_some()
        || palette.playstation.is_some()
    {
        widgets::SegmentStyle::Full
    } else if palette.feishu.is_some() {
        widgets::segment_style(table_width + 160.)
    } else {
        widgets::segment_style(table_width)
    };
    let header_height = theme::header_height(&palette);
    let toolbar = div()
        .h(px(theme::toolbar_height(&palette)))
        .flex_shrink_0()
        .when(palette.remarkable.is_some(), |this| {
            this.border_b_1().border_color(palette.hairline)
        })
        .when(palette.playstation.is_some(), |this| {
            this.border_b_1().border_color(palette.hairline)
        })
        .flex()
        .items_center()
        .gap(px(if palette.monzo.is_some() {
            10.
        } else if palette.playstation.is_some() {
            14.
        } else if palette.nomos.is_some() || palette.remarkable.is_some() {
            18.
        } else if palette.ikea.is_some() {
            12.
        } else {
            8.
        }))
        .px(px(
            if palette.monzo.is_some() || palette.playstation.is_some() {
                16.
            } else if palette.nomos.is_some() || palette.remarkable.is_some() {
                0.
            } else if palette.glass_effect
                || palette.figma.is_some()
                || palette.framework.is_some()
                || palette.feishu.is_some()
                || palette.teenage.is_some()
                || palette.ikea.is_some()
            {
                12.
            } else {
                10.
            },
        ))
        .child(widgets::segmented(
            "repo-scope",
            &palette,
            filter_style,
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
        .when(
            palette.nomos.is_some() || palette.remarkable.is_some(),
            |this| {
                this.child(
                    div()
                        .h(px(14.))
                        .w(px(1.))
                        .flex_shrink_0()
                        .bg(palette.nomos.map_or(palette.hairline, |skin| skin.rule)),
                )
            },
        )
        .child(widgets::segmented(
            "repo-filter",
            &palette,
            filter_style,
            [
                (StatusFilter::All, "全部", None),
                (StatusFilter::Behind, "落后", Some((StatusKind::Behind, 0))),
                (StatusFilter::Ahead, "领先", Some((StatusKind::Ahead, 0))),
                (StatusFilter::Latest, "最新", Some((StatusKind::Latest, 0))),
                (
                    StatusFilter::Problem,
                    "异常",
                    Some((StatusKind::Problem, 0)),
                ),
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
                    Some((kind, behind)) => segment.symbol(kind, behind),
                    None => segment.icon(IconName::List),
                }
            })
            .collect(),
        ))
        .child(div().flex_1())
        .child(widgets::with_icon_probe(
            widgets::tool_button(
                "toggle-details",
                &palette,
                IconName::PanelRight,
                false,
                app.settings.value.details_shown,
            )
            .tooltip(widgets::text_tooltip("显示或隐藏详情栏"))
            .on_click(cx.listener(|this, _, window, cx| this.toggle_details(window, cx))),
            "toggle-details",
        ));

    let table = if let Some(table) = &app.table {
        let (vertical, horizontal) = {
            let state = table.read(cx);
            (
                state.vertical_scroll_handle.0.borrow().base_handle.clone(),
                state.horizontal_scroll_handle.base_handle().clone(),
            )
        };
        // 滚轮滑行层：绘制在表格之前，捕获阶段接管滚轮并推进，
        // 每帧只通知表格实体重绘。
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
                    .with_size(px(theme::row_height(&palette)))
                    .header_row_height(px(header_height))
                    .bordered(false)
                    .fixed_cols_border(false)
                    .stripe(false)
                    .scrollbar_visible(true, true),
            )
            .when(palette.monzo.is_none(), |this| {
                this.child(
                    div()
                        .absolute()
                        .top(px(header_height - 1.))
                        .left_0()
                        .right_0()
                        .h(px(1.))
                        .bg(palette
                            .feishu
                            .map_or(palette.hairline, |skin| skin.line_soft)),
                )
            })
            .child(column_edge_overlay(cx))
            .into_any_element()
    } else {
        div().size_full().into_any_element()
    };

    let body = if app.vault.active().is_none() && !app.fixture {
        widgets::empty_state(
            &palette,
            IconName::KeyRound,
            "还没有可用的 Token",
            "先添加一个 GitHub Personal Access Token，再加载仓库。",
            Some(
                widgets::button("go-tokens", &palette, widgets::Tone::Primary)
                    .child("添加 Token")
                    .on_click(cx.listener(|this, _, _, cx| this.set_page(Page::Tokens, cx)))
                    .into_any_element(),
            ),
        )
    } else if app.loading {
        widgets::loading_state(
            &palette,
            "正在加载仓库…",
            "正在从 api.github.com 读取仓库列表与默认分支最新提交。",
        )
    } else {
        table
    };

    palette
        .card(
            div()
                .flex_1()
                .min_w_0()
                .min_h_0()
                .flex()
                .flex_col()
                .overflow_hidden(),
        )
        .child(toolbar)
        .when(palette.monzo.is_some(), |this| {
            // LedgerGroup 组头：左「今天 · 事实」，右「合计落后」，13 Semibold slate，无感叹号。
            let data = app.table_data();
            let visible = data.cells.len();
            let total: u32 = data
                .cells
                .iter()
                .filter_map(|cell| data.statuses.get(&cell.id))
                .map(|status| status.behind)
                .fold(0u32, u32::saturating_add);
            this.child(
                div()
                    .px(px(16.))
                    .pt(px(2.))
                    .pb(px(8.))
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .justify_between()
                    .font_family(crate::ui::monzo::sans())
                    .text_size(theme::font(13.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(palette.ink2)
                    .child(format!(
                        "今天 · 列表 {visible} 个仓库 · {} 个在落后",
                        app.metrics().behind
                    ))
                    .child(format!("合计落后 {total} 次")),
            )
        })
        .when(palette.playstation.is_some(), |this| {
            // 主机榜单组头：左侧「BOARD · 榜单」+ 可见仓库数，右侧合计落后；10.5 宽字距 Mist。
            let data = app.table_data();
            let visible = data.cells.len();
            let total: u32 = data
                .cells
                .iter()
                .filter_map(|cell| data.statuses.get(&cell.id))
                .map(|status| status.behind)
                .fold(0u32, u32::saturating_add);
            this.child(
                div()
                    .px(px(16.))
                    .pt(px(10.))
                    .pb(px(4.))
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .justify_between()
                    .font_family(crate::ui::playstation::sans())
                    .text_size(theme::font(10.5))
                    .font_weight(FontWeight::MEDIUM)
                    .line_height(relative(1.3))
                    .text_color(palette.ink2)
                    .child(format!(
                        "{} · {} 个仓库 / {} 个落后",
                        crate::ui::playstation::wide_label("BOARD"),
                        visible,
                        app.metrics().behind
                    ))
                    .child(format!("合计落后 {total} 次")),
            )
        })
        .child(div().flex_1().min_h_0().child(body))
}

/// Playdate 仓库页：明黄机身页头 + 机身上的分段工具栏 + 一块反射屏
///（反白状态条 → 最需同步仓库的像素读数与真实状态柱图 → 抖动分隔 → 系统菜单式表），
/// 屏右侧留 26pt 让位区并骑一根摇柄；详情栏是第二块屏（检查器）。
fn playdate_page(
    app: &ForkSyncApp,
    palette: &Palette,
    window: &mut Window,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let Some(pd) = palette.playdate else {
        return div().into_any_element();
    };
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
    let metrics = app.metrics();

    // 机身工具栏：两个分段直接印在黄机身上，选中即反白条；右侧是详情栏开关键帽。
    let toolbar = div()
        .h(px(44.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(12.))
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

    // 反白状态条（24pt 高）：左产品名，右真实仓库数。
    let status_bar = crate::ui::playdate::inverted_bar(
        pd,
        div()
            .flex()
            .items_center()
            .gap(px(6.))
            .child("fork sync")
            .child("·")
            .child("仓库"),
        div()
            .flex()
            .items_center()
            .gap(px(5.))
            .child("共")
            .child(crate::ui::playdate::pixel_text(
                metrics.repos.to_string(),
                2.,
                pd.screen,
            ))
            .child("个"),
    );

    // 屏内数据带：最需同步的第 1 名（真实最大落后数）+ 真实状态分布柱图（落后实心=今天）。
    let data = app.table_data();
    let top_repo = data
        .cells
        .iter()
        .filter_map(|cell| {
            data.statuses
                .get(&cell.id)
                .map(|status| (cell, status.behind))
        })
        .max_by_key(|(_, behind)| *behind);
    let top_behind = top_repo.map_or(0, |(_, behind)| behind);
    let top_name = top_repo
        .map(|(cell, _)| format!("{}/{}", cell.owner, cell.name))
        .unwrap_or_else(|| "暂无可排行的仓库".into());
    let counts = app.counts;
    let raw = [
        ("落后", counts.behind, true),
        ("领先", counts.ahead, false),
        ("最新", counts.latest, false),
        ("异常", counts.problem, false),
    ];
    let max_index = raw
        .iter()
        .enumerate()
        .max_by_key(|(_, (_, value, _))| *value)
        .map_or(0, |(index, _)| index);
    let bars: Vec<crate::ui::playdate::Bar> = raw
        .iter()
        .enumerate()
        .map(|(index, (label, value, solid))| crate::ui::playdate::Bar {
            label: (*label).into(),
            value: *value as u32,
            solid: *solid,
            show_value: index == 0 || index == max_index,
        })
        .collect();
    let board = div()
        .flex_shrink_0()
        .flex()
        .flex_col()
        .gap(px(10.))
        .child(
            div()
                .flex()
                .items_end()
                .gap(px(14.))
                .child(crate::ui::playdate::pixel_text(
                    top_behind.to_string(),
                    5.,
                    pd.pixel,
                ))
                .child(
                    div()
                        .min_w(px(0.))
                        .flex_1()
                        .flex()
                        .flex_col()
                        .gap(px(2.))
                        .child(
                            div()
                                .min_w(px(0.))
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .text_ellipsis()
                                .text_size(theme::font(15.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .line_height(relative(1.15))
                                .text_color(pd.pixel)
                                .child(top_name),
                        )
                        .child(
                            div()
                                .text_size(theme::font(11.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .line_height(relative(1.3))
                                .text_color(pd.pixel)
                                .child("落后提交 · 最需同步的第 1 名"),
                        ),
                )
                .child(
                    div()
                        .flex_shrink_0()
                        .flex()
                        .flex_col()
                        .items_end()
                        .gap(px(3.))
                        .child(
                            div()
                                .text_size(theme::font(11.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(pd.pixel)
                                .child(format!("已选 {} 个待同步", metrics.selected)),
                        )
                        .child(crate::ui::playdate::pixel_text(
                            format!("{}/{}", metrics.behind, metrics.repos),
                            2.,
                            pd.pixel,
                        )),
                ),
        )
        .when(metrics.repos > 0, |this| {
            this.child(crate::ui::playdate::pixel_bars(palette, &bars, 92.))
        })
        .child(crate::ui::playdate::dither_rule(pd));

    let table = if let Some(table) = &app.table {
        let (vertical, horizontal) = {
            let state = table.read(cx);
            (
                state.vertical_scroll_handle.0.borrow().base_handle.clone(),
                state.horizontal_scroll_handle.base_handle().clone(),
            )
        };
        let header_height = theme::header_height(palette);
        div()
            .relative()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .child(scroll_glide::wheel_glide(
                vertical,
                horizontal,
                table.entity_id(),
            ))
            .child(
                DataTable::new(table)
                    .with_size(px(theme::row_height(palette)))
                    .header_row_height(px(header_height))
                    .bordered(false)
                    .fixed_cols_border(false)
                    .stripe(false)
                    .scrollbar_visible(true, true),
            )
            .child(
                div()
                    .absolute()
                    .top(px(header_height - 2.))
                    .left_0()
                    .right_0()
                    .h(px(2.))
                    .bg(pd.pixel),
            )
            .child(column_edge_overlay(cx))
            .into_any_element()
    } else {
        div().flex_1().into_any_element()
    };

    let body = if app.vault.active().is_none() && !app.fixture {
        widgets::empty_state(
            palette,
            IconName::KeyRound,
            "还没有可用的 Token",
            "先添加一个 GitHub Personal Access Token，再加载仓库。",
            Some(
                widgets::button("go-tokens", palette, widgets::Tone::Primary)
                    .child("添加 Token")
                    .on_click(cx.listener(|this, _, _, cx| this.set_page(Page::Tokens, cx)))
                    .into_any_element(),
            ),
        )
    } else if app.loading {
        widgets::loading_state(
            palette,
            "正在加载仓库…",
            "正在从 api.github.com 读取仓库列表与默认分支最新提交。",
        )
    } else {
        table
    };

    let screen_body = div()
        .flex_1()
        .min_h_0()
        .flex()
        .flex_col()
        .child(status_bar)
        .child(
            div()
                .flex_1()
                .min_h_0()
                .flex()
                .flex_col()
                .gap(px(10.))
                .pl(px(14.))
                .pr(px(28.))
                .pt(px(12.))
                .pb(px(10.))
                .child(board)
                .child(body),
        );

    let main = div()
        .relative()
        .flex_1()
        .min_w_0()
        .h_full()
        .flex()
        .flex_col()
        .mr(px(34.))
        .child(crate::ui::playdate::backdrop(pd, 8.))
        .child(
            crate::ui::playdate::face(pd, 8.)
                .flex_1()
                .min_h_0()
                .flex()
                .flex_col()
                .overflow_hidden()
                .child(screen_body),
        )
        .child(
            div()
                .absolute()
                .right(px(-30.))
                .bottom(px(64.))
                .child(crate::ui::playdate::crank(palette)),
        );

    let content = div()
        .flex_1()
        .min_h_0()
        .flex()
        .overflow_hidden()
        .child(main)
        .when(pane_width > 0.5, |this| {
            this.child(
                div()
                    .w(px(pane_width))
                    .h_full()
                    .ml(px(12.))
                    .flex_shrink_0()
                    .flex()
                    .flex_col()
                    .overflow_hidden()
                    .child(
                        div()
                            .flex_1()
                            .min_h_0()
                            .child(details::render(app, window, cx)),
                    ),
            )
        });

    div()
        .relative()
        .size_full()
        .min_h_0()
        .flex()
        .flex_col()
        .px(px(20.))
        .pt(px(14.))
        .pb(px(12.))
        .child(widgets::page_header(
            palette,
            "REPOSITORIES",
            "仓库",
            Some(metrics.repos),
            "批量同步 Fork 到上游默认分支",
            page_actions(app, palette, cx),
        ))
        .child(toolbar)
        .child(content)
        .when(app.details_drag.is_some(), |this| {
            this.child(drag_capture(cx))
        })
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::column_edge_line;
    use gpui_kit::gpui::{Bounds, point, px, size};

    #[test]
    fn column_edge_line_is_vertically_centered() {
        let cell = Bounds::new(point(px(10.), px(20.)), size(px(130.), px(52.)));
        let line = column_edge_line(cell);
        // 表头高度减 12：52 - 12 = 40。
        assert_eq!(line.size.height, px(40.));
        // 上下留白相同，垂直居中。
        assert_eq!(line.origin.y, px(26.));
        assert_eq!(line.origin.y - cell.origin.y, cell.bottom() - line.bottom());
        // 2px 宽，压在列右缘上。
        assert_eq!(line.origin.x, px(139.));
        assert_eq!(line.size.width, px(2.));
    }
}
