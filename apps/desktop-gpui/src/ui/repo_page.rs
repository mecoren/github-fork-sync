use std::time::Duration;

use gpui_kit::assets::IconName;
use gpui_kit::component::{Sizable, table::DataTable};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use gfs_model::StatusFilter;
use gfs_settings::Page;

use crate::{
    app::ForkSyncApp,
    theme::{self, Palette},
    ui::{details, metrics, scroll_glide, widgets},
};

pub fn render(app: &ForkSyncApp, window: &mut Window, cx: &mut Context<ForkSyncApp>) -> AnyElement {
    let palette = Palette::current(cx);
    let actions = widgets::with_icon_probe(
        widgets::icon_text_button(
            "reload-repos",
            "reload-repos",
            IconName::RefreshCw,
            "重新加载仓库",
            &palette,
            widgets::Tone::Plain,
            app.loading,
        )
        .disabled(app.loading)
        .on_click(cx.listener(|this, _, _, cx| this.load_repos(cx))),
        "reload-repos",
    );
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
    // 表格与详情栏共用同一张卡片，中间只留一条分隔线，和 Argus 的工作区一致。
    let content = div()
        .flex_1()
        .min_h_0()
        .flex()
        .overflow_hidden()
        .rounded(px(theme::CARD_RADIUS))
        .border_1()
        .border_color(palette.stroke)
        .bg(palette.layer)
        .child(table_card(app, window, pane_width, cx))
        .when(pane_width > 0.5, |this| {
            this.child(
                div()
                    .w(px(pane_width))
                    .h_full()
                    .flex_shrink_0()
                    .overflow_hidden()
                    .child(details::render(app, window, cx)),
            )
        });
    div()
        .relative()
        .size_full()
        .min_h_0()
        .flex()
        .flex_col()
        .p(px(theme::PAGE_PADDING))
        .child(widgets::page_header(
            &palette,
            "仓库",
            "批量同步 Fork 到上游默认分支",
            actions,
        ))
        .child(metrics::render(app, cx))
        .child(content)
        .when(app.details_drag.is_some(), |this| {
            this.child(drag_capture(cx))
        })
        .into_any_element()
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

/// Argus 风格的列宽拖拽指示：指针靠近列右缘 5px 内时，在该边缘画一条
/// 2px 的主题色竖线；拖动时固定在被拖的边上，并随列宽逐帧移动。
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
            // 组件自带的灰色拖拽边线占满整个表头高度。先用卡片面的不透明色
            // 盖住它（指针在列缘时表头格被把手遮挡，底色就是卡片面），再画
            // Argus 那样的短指示线。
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

/// 列右缘指示线：与 Argus 等长（表头高度减 12px），并垂直居中于表头。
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

fn table_card(
    app: &ForkSyncApp,
    window: &mut Window,
    pane_width: f32,
    cx: &mut Context<ForkSyncApp>,
) -> Div {
    let palette = Palette::current(cx);
    // 详情栏占用宽度后，工具栏可用空间变窄：按表格宽度逐级收起计数与文字，
    // 避免最右侧的检查/同步/详情按钮被卡片裁切。
    let nav = if app.nav_expanded {
        theme::NAV_WIDTH
    } else {
        theme::NAV_RAIL
    };
    let table_width =
        f32::from(window.viewport_size().width) - nav - 2. * theme::PAGE_PADDING - pane_width;
    let filter_style = widgets::segment_style(table_width);
    // 列表操作组在窄表格下收成图标按钮，避免筛选与右侧按钮互相挤压。
    let compact_actions = table_width < 980. * (f32::from(theme::font(13.)) / 13.);
    let toolbar = div()
        .h(px(48.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap_3()
        .px(px(12.))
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
        .child(div().w(px(1.)).h(px(20.)).bg(palette.stroke))
        .child(widgets::segmented(
            "repo-filter",
            &palette,
            filter_style,
            [
                (StatusFilter::All, "全部", IconName::List),
                (StatusFilter::Behind, "落后", IconName::ArrowDown),
                (StatusFilter::Ahead, "领先", IconName::ArrowUp),
                (StatusFilter::Latest, "最新", IconName::Check),
                (StatusFilter::Problem, "异常", IconName::CircleAlert),
            ]
            .into_iter()
            .map(|(filter, label, icon)| {
                widgets::Segment::new(
                    SharedString::from(format!("chip-{}", filter.label())),
                    label,
                    app.filter == filter,
                )
                .icon(icon)
                .count(app.counts.get(filter))
                .on_click(cx.listener(move |this, _, _, cx| this.set_filter(filter, cx)))
            })
            .collect(),
        ))
        .child(div().flex_1())
        .child(list_actions(app, &palette, compact_actions, cx))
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
        // Argus 进程列表在表头带底部有一条分隔线；行本身没有分隔线。
        div()
            .relative()
            .size_full()
            // 滚轮滑行层：绘制在表格之前，捕获阶段接管滚轮并按 Argus 的曲线推进，
            // 每帧只通知表格实体重绘。
            .child(scroll_glide::wheel_glide(
                vertical,
                horizontal,
                table.entity_id(),
            ))
            .child(
                DataTable::new(table)
                    .small()
                    .header_row_height(px(theme::HEADER_HEIGHT))
                    .bordered(false)
                    .fixed_cols_border(false)
                    .stripe(false)
                    .scrollbar_visible(true, true),
            )
            .child(
                div()
                    .absolute()
                    .top(px(theme::HEADER_HEIGHT - 1.))
                    .left_0()
                    .right_0()
                    .h(px(1.))
                    .bg(palette.stroke),
            )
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
                widgets::button("go-tokens", &palette, widgets::Tone::Accent)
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

    div()
        .flex_1()
        .min_w_0()
        .min_h_0()
        .flex()
        .flex_col()
        .overflow_hidden()
        .child(toolbar)
        .child(div().flex_1().min_h_0().child(body))
}

/// 列表卡片右上角的操作组：检查状态与同步选中。
/// 宽度不足时收成图标按钮，名称与选中数量放进 tooltip。
fn list_actions(
    app: &ForkSyncApp,
    palette: &Palette,
    compact: bool,
    cx: &mut Context<ForkSyncApp>,
) -> Div {
    let check_disabled = app.loading || app.checking || app.syncing || app.repos.is_empty();
    let sync_label = format!("同步选中 ({})", app.sync_selected.len());
    let check = if compact {
        widgets::with_icon_probe(
            widgets::tool_button(
                "check-status",
                palette,
                IconName::RefreshCw,
                app.checking,
                false,
            )
            .tooltip(widgets::text_tooltip("检查状态"))
            .disabled(check_disabled)
            .on_click(cx.listener(|this, _, _, cx| this.check_status(cx))),
            "check-status",
        )
    } else {
        widgets::with_icon_probe(
            widgets::icon_text_button(
                "check-status",
                "check-status",
                IconName::RefreshCw,
                "检查状态",
                palette,
                widgets::Tone::Plain,
                app.checking,
            )
            .disabled(check_disabled)
            .on_click(cx.listener(|this, _, _, cx| this.check_status(cx))),
            "check-status",
        )
    };
    let sync = if compact {
        widgets::with_icon_probe(
            widgets::tool_button(
                "sync-selected",
                palette,
                IconName::GitFork,
                app.syncing,
                false,
            )
            .tooltip(widgets::text_tooltip(sync_label))
            .disabled(app.checking || app.syncing || app.sync_selected.is_empty())
            .on_click(cx.listener(|this, _, _, cx| this.request_sync(cx))),
            "sync-selected",
        )
    } else {
        widgets::with_icon_probe(
            widgets::icon_text_button(
                "sync-selected",
                "sync-selected",
                IconName::GitFork,
                sync_label,
                palette,
                widgets::Tone::Accent,
                app.syncing,
            )
            .disabled(app.checking || app.syncing || app.sync_selected.is_empty())
            .on_click(cx.listener(|this, _, _, cx| this.request_sync(cx))),
            "sync-selected",
        )
    };
    div().flex().items_center().gap_2().child(check).child(sync)
}

#[cfg(test)]
mod tests {
    use super::column_edge_line;
    use gpui_kit::gpui::{Bounds, point, px, size};

    #[test]
    fn column_edge_line_is_vertically_centered() {
        let cell = Bounds::new(point(px(10.), px(20.)), size(px(130.), px(52.)));
        let line = column_edge_line(cell);
        // 与 Argus 等长：52 - 12 = 40。
        assert_eq!(line.size.height, px(40.));
        // 上下留白相同，垂直居中。
        assert_eq!(line.origin.y, px(26.));
        assert_eq!(line.origin.y - cell.origin.y, cell.bottom() - line.bottom());
        // 2px 宽，压在列右缘上。
        assert_eq!(line.origin.x, px(139.));
        assert_eq!(line.size.width, px(2.));
    }
}
