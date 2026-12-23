//! The repositories page (desktop): Nothing-style header, dot-matrix vitals,
//! capsule toolbar and the hairline data grid/details workspace.

use nsh_core::prelude::*;

use gfs_model::StatusFilter;
use gfs_settings::Page;

use crate::store::Store;
use crate::theme::{self, GUTTER, Palette, WIDGET_GAP};
use crate::ui::icons::IconName;
use crate::ui::widgets::{
    IconButtonKind, PillVariant, body_text, empty_visual, filter_chips, hairline, icon_button,
    loading_state, page_header, pill_button, segmented,
};
use crate::ui::{details, metrics, repo_table};

pub fn render(store: Store, palette: Palette) -> impl IntoElement {
    let header_store = store.clone();
    let header = dynamic(move || {
        header_store.revision.get();
        let count = header_store.state.borrow().repos.len();
        page_header(
            "REPOSITORIES",
            "仓库",
            Some(count),
            "批量同步 Fork 到上游默认分支",
            palette,
            false,
        )
    });
    let metrics_store = store.clone();
    let metrics_view = dynamic(move || {
        metrics_store.revision.get();
        metrics::render(metrics_store.clone(), palette)
    });
    let toolbar_store = store.clone();
    let toolbar = dynamic(move || {
        toolbar_store.revision.get();
        toolbar(toolbar_store.clone(), palette)
    });
    let body_store = store.clone();
    let body = dynamic(move || {
        body_store.revision.get();
        body(body_store.clone(), palette)
    });
    let content = view()
        .relative()
        .flex_1()
        .min_w(px(0.))
        .min_h(px(0.))
        .flex()
        .child(
            view()
                .relative()
                .flex_1()
                .min_w(px(0.))
                .min_h(px(0.))
                .rounded(px(palette.shape.panel_radius))
                .overflow_hidden()
                .bg(palette.tile)
                .border(px(1.))
                .border_color(palette.rule)
                .child(
                    view()
                        .size_full()
                        .min_h(px(0.))
                        .flex()
                        .flex_col()
                        .child(toolbar)
                        .child(hairline(palette))
                        .child(body),
                ),
        );
    let detail_store = store.clone();
    let details_view = when(
        move || store.details_width.get() > 0.5,
        move || {
            let pane_store = detail_store.clone();
            view()
                .w(move || Length::from(px(pane_store.details_width.get())))
                .h_full()
                .flex_shrink_0()
                .ml(px(WIDGET_GAP))
                .overflow_hidden()
                .child(dynamic(move || {
                    pane_store.revision.get();
                    details::render(pane_store.clone(), palette)
                }))
        },
    );
    let drag_store = store.clone();
    let drag_end_store = store.clone();
    let drag_dragging = store.clone();
    let drag_overlay = when(
        move || drag_dragging.details_dragging.get(),
        move || {
            let store = drag_store.clone();
            let end_store = drag_end_store.clone();
            view()
                .absolute()
                .inset(px(0.))
                .cursor(Cursor::ColResize)
                .on_mouse_move(move |event: &MouseEvent| {
                    store.drag_details(event.page_position.x.0)
                })
                .on_mouse_up(move |_: &MouseEvent| end_store.end_details_drag())
        },
    );
    let splitter_pos = store.clone();
    let splitter_store = store.clone();
    let splitter_reset = store.clone();
    let splitter = when(
        move || splitter_pos.details_width.get() > 0.5,
        move || {
            let press_store = splitter_store.clone();
            let reset_store = splitter_reset.clone();
            view()
                .group()
                .absolute()
                .top(px(0.))
                .bottom(px(0.))
                .right(move || Length::from(px(splitter_pos.details_width.get() + WIDGET_GAP - 4.)))
                .w(px(8.))
                .cursor(Cursor::ColResize)
                .on_press(move |event: &PressEvent| {
                    if event.clicks >= 2 {
                        reset_store.reset_details_width();
                    } else {
                        press_store.begin_details_drag(event.page_position.x.0);
                    }
                })
                .child(
                    view()
                        .absolute()
                        .left(px(3.))
                        .top(px(0.))
                        .w(px(2.))
                        .h(px(32.))
                        .rounded(px(1.))
                        .bg(palette.ink)
                        .opacity(0.)
                        .group_hover(move |s| s.opacity(0.8)),
                )
        },
    );
    let content = content
        .child(details_view)
        .child(splitter)
        .child(drag_overlay);
    view()
        .relative()
        .size_full()
        .min_h(px(0.))
        .flex()
        .flex_col()
        .bg(palette.background)
        .px(px(GUTTER))
        .pt(px(14.))
        .pb(px(10.))
        .child(header)
        .child(metrics_view)
        .child(content)
}

fn toolbar(store: Store, p: Palette) -> impl IntoElement {
    let (only_forks, filter, counts, checking, syncing, selected, table_width) = {
        let state = store.state.borrow();
        (
            state.only_forks,
            state.filter,
            state.counts,
            state.checking,
            state.syncing,
            state.sync_selected.len(),
            state.table_width,
        )
    };
    // 表格窄于 940 时把筛选胶囊折到第二行，避免与操作按钮互相挤压。
    let compact = table_width < 940.;
    let scope_store = store.clone();
    let scope = segmented(
        p,
        vec![
            ("fork".to_owned(), "Fork".to_owned()),
            ("all".to_owned(), "全部".to_owned()),
        ],
        if only_forks { "fork" } else { "all" }.to_owned(),
        move |value| {
            scope_store.mutate(|state| state.set_only_forks(value == "fork"));
        },
        true,
        false,
    );
    let filters_store = store.clone();
    let filters = filter_chips(
        p,
        vec![
            (
                "all".to_owned(),
                format!("全部 {}", counts.get(StatusFilter::All)),
            ),
            (
                "behind".to_owned(),
                format!("落后 {}", counts.get(StatusFilter::Behind)),
            ),
            (
                "ahead".to_owned(),
                format!("领先 {}", counts.get(StatusFilter::Ahead)),
            ),
            (
                "latest".to_owned(),
                format!("最新 {}", counts.get(StatusFilter::Latest)),
            ),
            (
                "problem".to_owned(),
                format!("异常 {}", counts.get(StatusFilter::Problem)),
            ),
        ],
        filter_key(filter).to_owned(),
        move |value| {
            let filter = match value.as_str() {
                "behind" => StatusFilter::Behind,
                "ahead" => StatusFilter::Ahead,
                "latest" => StatusFilter::Latest,
                "problem" => StatusFilter::Problem,
                _ => StatusFilter::All,
            };
            filters_store.mutate(|state| state.set_filter(filter));
        },
        false,
    );
    let check_disabled = checking || syncing;
    let sync_disabled = checking || syncing || selected == 0;
    let check_store = store.clone();
    let sync_store = store.clone();
    let details_store = store.clone();
    let details_open = store.details_width.get() > 0.5;
    let actions = view()
        .flex()
        .items_center()
        .gap(px(8.))
        .child(pill_button(
            "检查状态",
            PillVariant::Secondary,
            false,
            check_disabled,
            checking,
            p,
            move || check_store.mutate(|state| state.check_status()),
        ))
        .child(pill_button(
            format!("同步选中 ({selected})"),
            PillVariant::Primary,
            false,
            sync_disabled,
            syncing,
            p,
            move || sync_store.request_confirm_sync(),
        ))
        .child(icon_button(
            IconName::Sidebar,
            if details_open {
                "隐藏详情"
            } else {
                "显示详情"
            },
            34.,
            if details_open {
                IconButtonKind::Paper
            } else {
                IconButtonKind::Circle
            },
            false,
            p,
            move || details_store.toggle_details(),
        ));
    if compact {
        view()
            .flex_shrink_0()
            .flex()
            .flex_col()
            .gap(px(8.))
            .px(px(12.))
            .py(px(10.))
            .child(
                view()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .child(view().w(px(160.)).flex_shrink_0().child(scope))
                    .child(view().flex_1())
                    .child(actions),
            )
            .child(
                scroll()
                    .horizontal()
                    .scrollbar(false)
                    .w_full()
                    .h(px(32.))
                    .child(view().flex().items_center().child(filters)),
            )
    } else {
        view()
            .h(px(50.))
            .flex_shrink_0()
            .flex()
            .items_center()
            .gap(px(10.))
            .px(px(12.))
            .child(view().w(px(160.)).flex_shrink_0().child(scope))
            .child(view().w(px(1.)).h(px(20.)).flex_shrink_0().bg(p.rule))
            .child(
                scroll()
                    .horizontal()
                    .scrollbar(false)
                    .flex_1()
                    .min_w(px(0.))
                    .child(view().flex().items_center().child(filters)),
            )
            .child(actions)
    }
}

fn filter_key(filter: StatusFilter) -> &'static str {
    match filter {
        StatusFilter::All => "all",
        StatusFilter::Behind => "behind",
        StatusFilter::Ahead => "ahead",
        StatusFilter::Latest => "latest",
        StatusFilter::Problem => "problem",
    }
}

fn body(store: Store, p: Palette) -> impl IntoElement {
    let (no_token, loading) = {
        let state = store.state.borrow();
        (
            state.active_token().is_none() && !state.fixture,
            state.loading,
        )
    };
    if no_token {
        let page_store = store.clone();
        return view()
            .flex_1()
            .min_h(px(0.))
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(12.))
            .p(px(24.))
            .child(empty_visual(p, 1.15))
            .child(
                text("还没有可用的 Token")
                    .font_family(theme::DISPLAY)
                    .font_weight(FontWeight::LIGHT)
                    .text_size(p.font(22.))
                    .text_color(p.ink),
            )
            .child(body_text(
                "先添加一个 GitHub Personal Access Token，再加载仓库。",
                12.,
                p.muted,
                p,
            ))
            .child(view().mt(px(4.)).child(pill_button(
                "添加 Token",
                PillVariant::Primary,
                false,
                false,
                false,
                p,
                move || page_store.set_page(Page::Tokens),
            )))
            .into_element();
    }
    if loading {
        return loading_state(
            p,
            "正在加载仓库…",
            "从 api.github.com 读取仓库列表与默认分支最新提交",
        )
        .into_element();
    }
    let table_store = store.clone();
    view()
        .flex_1()
        .min_h(px(0.))
        .flex()
        .flex_col()
        .child(dynamic(move || {
            table_store.table_epoch.get();
            repo_table::render(
                table_store.clone(),
                Palette::new(
                    table_store.dark.get(),
                    table_store.scale.get(),
                    &table_store.skin.get(),
                ),
            )
        }))
        .into_element()
}
