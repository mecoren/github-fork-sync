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
        .when(palette.framework.is_some(), |this| {
            this.px(px(20.)).pt(px(14.)).pb(px(12.))
        })
        .when(palette.framework.is_none(), |this| {
            this.p(px(theme::PAGE_PADDING))
        })
        .child(widgets::page_header(
            &palette,
            "REPOSITORIES",
            "仓库",
            Some(app.metrics().repos),
            "批量同步 Fork 到上游默认分支",
            page_actions(app, &palette, cx),
        ))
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
    let check_disabled = app.loading || app.checking || app.syncing || app.repos.is_empty();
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
    let gap = if pane_width > 0.5 { 12. } else { 0. };
    let table_width =
        f32::from(window.viewport_size().width) - nav - 2. * theme::PAGE_PADDING - pane_width - gap;
    let filter_style = widgets::segment_style(table_width);
    let header_height = theme::header_height(&palette);
    let toolbar = div()
        .h(px(theme::toolbar_height(&palette)))
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(8.))
        .px(px(
            if palette.glass_effect || palette.figma.is_some() || palette.framework.is_some() {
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
            .child(
                div()
                    .absolute()
                    .top(px(header_height - 1.))
                    .left_0()
                    .right_0()
                    .h(px(1.))
                    .bg(palette.hairline),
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
        .child(div().flex_1().min_h_0().child(body))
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
