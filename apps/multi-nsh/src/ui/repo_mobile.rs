//! The repositories page on phones: Nothing-style header, dot-matrix
//! widgets, capsule filters and a hairline-separated repository list.

use nsh_core::prelude::*;

use gfs_model::StatusFilter;
use gfs_settings::Page;

use crate::store::Store;
use crate::theme::{self, GUTTER, Palette, WIDGET_GAP};
use crate::ui::icons::{IconName, icon};
use crate::ui::widgets::{
    IconButtonKind, PillVariant, body_text, checkbox, empty_visual, filter_chips, hairline,
    icon_button, loading_state, page_header, pill_button, segmented, status_marker,
};
use crate::ui::{details, metrics, shell};

const ROW_HEIGHT: f32 = 96.;

pub fn render(store: Store, palette: Palette) -> impl IntoElement {
    let inner = store.clone();
    dynamic(move || {
        inner.revision.get();
        if inner.mobile_detail.get() && inner.state.borrow().detail_repo().is_some() {
            detail_page(inner.clone(), palette).into_element()
        } else {
            list_page(inner.clone(), palette).into_element()
        }
    })
}

fn detail_page(store: Store, palette: Palette) -> impl IntoElement {
    let pane_store = store.clone();
    view()
        .size_full()
        .min_h(px(0.))
        .bg(palette.background)
        .px(px(GUTTER))
        .pt(px(10.))
        .pb(px(12.))
        .child(dynamic(move || {
            pane_store.revision.get();
            details::render(pane_store.clone(), palette)
        }))
}

fn list_page(store: Store, p: Palette) -> impl IntoElement {
    let (no_token, loading, count) = {
        let state = store.state.borrow();
        (
            state.active_token().is_none() && !state.fixture,
            state.loading,
            state.repos.len(),
        )
    };
    let header = page_header(
        "REPOSITORIES",
        "仓库",
        Some(count),
        "批量同步 Fork 到上游默认分支",
        p,
        true,
    );
    let search = view()
        .mt(px(12.))
        .child(shell::search_box(store.clone(), p, true));
    let body = if no_token {
        let add_store = store.clone();
        view()
            .flex_1()
            .min_h(px(0.))
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(12.))
            .child(empty_visual(p, 1.1))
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
            .child(pill_button(
                "添加 Token",
                PillVariant::Primary,
                true,
                false,
                false,
                p,
                move || add_store.set_page(Page::Tokens),
            ))
            .into_element()
    } else if loading {
        loading_state(
            p,
            "正在加载仓库…",
            "从 api.github.com 读取仓库列表与默认分支最新提交",
        )
        .into_element()
    } else {
        let metrics_store = store.clone();
        let metrics_view = dynamic(move || {
            metrics_store.revision.get();
            metrics::render_mobile(
                metrics_store.clone(),
                Palette::new(
                    metrics_store.dark.get(),
                    metrics_store.scale.get(),
                    &metrics_store.skin.get(),
                ),
            )
        });
        let toolbar_store = store.clone();
        let toolbar = dynamic(move || {
            toolbar_store.revision.get();
            mobile_toolbar(toolbar_store.clone(), p)
        });
        let list_store = store.clone();
        let list_view = dynamic(move || {
            list_store.revision.get();
            mobile_list(list_store.clone(), p)
        });
        view()
            .flex_1()
            .min_h(px(0.))
            .flex()
            .flex_col()
            .child(metrics_view)
            .child(toolbar)
            .child(view().flex_1().min_h(px(0.)).mt(px(10.)).child(list_view))
            .into_element()
    };
    view()
        .size_full()
        .min_h(px(0.))
        .bg(p.background)
        .flex()
        .flex_col()
        .px(px(GUTTER))
        .pt_safe_area_plus(px(12.))
        .pb(px(6.))
        .child(header)
        .child(search)
        .child(body)
}

fn mobile_toolbar(store: Store, p: Palette) -> impl IntoElement {
    let (
        only_forks,
        filter,
        counts,
        selected,
        checking,
        syncing,
        loading,
        repos_empty,
        all_selected,
    ) = {
        let state = store.state.borrow();
        (
            state.only_forks,
            state.filter,
            state.counts,
            state.sync_selected.len(),
            state.checking,
            state.syncing,
            state.loading,
            state.repos.is_empty(),
            state.all_visible_selected(),
        )
    };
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
        true,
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
        match filter {
            StatusFilter::All => "all",
            StatusFilter::Behind => "behind",
            StatusFilter::Ahead => "ahead",
            StatusFilter::Latest => "latest",
            StatusFilter::Problem => "problem",
        }
        .to_owned(),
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
        true,
    );
    let select_store = store.clone();
    let select_all = icon_button(
        IconName::SelectAll,
        "全选当前列表",
        40.,
        IconButtonKind::Circle,
        repos_empty || loading,
        p,
        move || {
            select_store.mutate(|state| state.select_all_visible(!all_selected));
        },
    );
    let check_disabled = loading || checking || syncing || repos_empty;
    let check_store = store.clone();
    let check = icon_button(
        IconName::Refresh,
        "检查仓库状态",
        40.,
        IconButtonKind::Circle,
        check_disabled,
        p,
        move || check_store.mutate(|state| state.check_status()),
    );
    let sync_disabled = checking || syncing || selected == 0;
    let sync_store = store.clone();
    let sync = icon_button(
        IconName::Fork,
        "同步选中的 Fork",
        40.,
        IconButtonKind::Paper,
        sync_disabled,
        p,
        move || sync_store.request_confirm_sync(),
    );
    view()
        .mt(px(12.))
        .flex_shrink_0()
        .flex()
        .flex_col()
        .gap(px(WIDGET_GAP))
        .child(
            view()
                .flex()
                .items_center()
                .gap(px(8.))
                .child(view().w(px(168.)).flex_shrink_0().child(scope))
                .child(view().flex_1())
                .child(select_all)
                .child(check)
                .child(sync),
        )
        .child(
            scroll()
                .horizontal()
                .scrollbar(false)
                .w_full()
                .ml(px(-GUTTER))
                .mr(px(-GUTTER))
                .child(view().px(px(GUTTER)).child(filters)),
        )
}

fn mobile_list(store: Store, p: Palette) -> impl IntoElement {
    let count_store = store.clone();
    let list_store = store.clone();
    let key_store = store.clone();
    list(
        move || {
            count_store.revision.get();
            count_store.state.borrow().table.len()
        },
        move |at| repo_row(list_store.clone(), p, at),
    )
    .flex_1()
    .min_h(px(0.))
    .estimated_item_size(px(ROW_HEIGHT))
    .scrollbar(false)
    .smooth_wheel(true)
    .keys(move || {
        key_store.revision.get();
        key_store
            .state
            .borrow()
            .table
            .cells
            .iter()
            .map(|cells| cells.id)
            .collect::<Vec<_>>()
    })
    .empty(
        view()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(10.))
            .child(empty_visual(p, 1.05))
            .child(
                text("暂无仓库")
                    .font_family(theme::DISPLAY)
                    .font_weight(FontWeight::LIGHT)
                    .text_size(p.font(20.))
                    .text_color(p.ink),
            )
            .child(
                text("选择一个 Token 后加载仓库，或调整搜索与筛选条件。")
                    .font_family(theme::SANS)
                    .text_size(p.font(12.))
                    .text_color(p.muted),
            ),
    )
}

fn repo_row(store: Store, p: Palette, at: Position) -> impl IntoElement {
    let row_store = store.clone();
    let menu_store = store.clone();
    let checked_store = store.clone();
    let selected = move || {
        checked_store.revision.get();
        let index = at.index();
        let state = checked_store.state.borrow();
        state
            .table
            .cells
            .get(index)
            .is_some_and(|cells| state.is_sync_selected(cells.id))
    };
    let check_store = store.clone();
    let check = checkbox(
        p,
        selected,
        move || false,
        move |checked: bool| {
            check_store.suppress_row_click.set(true);
            let index = at.index();
            let id = check_store
                .state
                .borrow()
                .table
                .cells
                .get(index)
                .map(|cells| cells.id);
            if let Some(id) = id {
                check_store.mutate(|state| state.set_sync_selected(id, checked));
            }
        },
    );
    let is_fork_store = store.clone();
    let is_fork = move || {
        is_fork_store.revision.get();
        let index = at.index();
        is_fork_store
            .state
            .borrow()
            .table
            .cells
            .get(index)
            .is_some_and(|cells| cells.fork)
    };
    let repo_icon_store = store.clone();
    let repo_icon = dynamic(move || {
        let fork = is_fork();
        let _ = repo_icon_store.revision.get();
        icon(
            if fork {
                IconName::Fork
            } else {
                IconName::Repos
            },
            16.,
            if fork { p.ink } else { p.muted },
        )
    });
    let name_store = store.clone();
    let owner_store = store.clone();
    let desc_store = store.clone();
    let status_text_store = store.clone();
    let updated_store = store.clone();
    let marker_store = store.clone();
    let marker = dynamic(move || {
        marker_store.revision.get();
        let index = at.index();
        let kind = marker_store
            .state
            .borrow()
            .table
            .cells
            .get(index)
            .map(|cells| cells.status_kind)
            .unwrap_or(gfs_model::StatusKind::Unknown);
        status_marker(kind, p)
    });
    view()
        .h(px(ROW_HEIGHT))
        .w_full()
        .flex_shrink_0()
        .flex()
        .flex_col()
        .justify_center()
        .on_press(move |_: &PressEvent| {
            if row_store.take_row_click_suppressed() {
                return;
            }
            let index = at.index();
            let id = row_store
                .state
                .borrow()
                .table
                .cells
                .get(index)
                .map(|cells| cells.id);
            if let Some(id) = id {
                row_store.open_mobile_detail(id);
            }
        })
        .on_context_menu(move |event: &ContextMenuEvent| {
            menu_store.open_repo_row_menu(
                at.index(),
                None,
                event.page_position.x.0,
                event.page_position.y.0,
            );
        })
        .child(
            view()
                .flex_1()
                .min_h(px(0.))
                .flex()
                .items_center()
                .gap(px(10.))
                .child(
                    view()
                        .w(px(26.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(check),
                )
                .child(
                    view()
                        .w(px(38.))
                        .h(px(38.))
                        .flex_shrink_0()
                        .rounded_full()
                        .bg(p.tile)
                        .border(px(1.))
                        .border_color(p.rule)
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(repo_icon),
                )
                .child(
                    view()
                        .flex_1()
                        .min_w(px(0.))
                        .flex()
                        .flex_col()
                        .gap(px(3.))
                        .child(
                            view()
                                .flex()
                                .items_center()
                                .gap(px(7.))
                                .child(
                                    text(move || {
                                        name_store.revision.get();
                                        let index = at.index();
                                        name_store
                                            .state
                                            .borrow()
                                            .table
                                            .cells
                                            .get(index)
                                            .map(|cells| cells.name.to_string())
                                            .unwrap_or_default()
                                    })
                                    .min_w(px(0.))
                                    .overflow_hidden()
                                    .truncate()
                                    .font_family(theme::SANS)
                                    .text_size(p.font(14.5))
                                    .text_color(p.ink)
                                    .whitespace_nowrap(),
                                )
                                .child(
                                    text(move || {
                                        owner_store.revision.get();
                                        let index = at.index();
                                        owner_store
                                            .state
                                            .borrow()
                                            .table
                                            .cells
                                            .get(index)
                                            .map(|cells| format!("· {}", cells.owner))
                                            .unwrap_or_default()
                                    })
                                    .min_w(px(0.))
                                    .overflow_hidden()
                                    .truncate()
                                    .font_family(theme::SANS)
                                    .text_size(p.font(11.))
                                    .text_color(p.faint)
                                    .whitespace_nowrap(),
                                ),
                        )
                        .child(
                            text(move || {
                                desc_store.revision.get();
                                let index = at.index();
                                desc_store
                                    .state
                                    .borrow()
                                    .table
                                    .cells
                                    .get(index)
                                    .and_then(|cells| {
                                        cells.description.as_ref().map(|d| d.to_string())
                                    })
                                    .unwrap_or_else(|| "—".to_owned())
                            })
                            .w_full()
                            .overflow_hidden()
                            .truncate()
                            .font_family(theme::SANS)
                            .text_size(p.font(11.5))
                            .text_color(p.muted)
                            .whitespace_nowrap(),
                        ),
                )
                .child(
                    view()
                        .flex_shrink_0()
                        .flex()
                        .flex_col()
                        .items_end()
                        .gap(px(4.))
                        .child(
                            view()
                                .flex()
                                .items_center()
                                .gap(px(6.))
                                .child(marker)
                                .child(
                                    text(move || {
                                        status_text_store.revision.get();
                                        let index = at.index();
                                        status_text_store
                                            .state
                                            .borrow()
                                            .table
                                            .cells
                                            .get(index)
                                            .map(|cells| cells.status_text.to_string())
                                            .unwrap_or_default()
                                    })
                                    .font_family(theme::SANS)
                                    .text_size(p.font(11.))
                                    .text_color(p.muted)
                                    .whitespace_nowrap(),
                                ),
                        )
                        .child(
                            text(move || {
                                updated_store.revision.get();
                                let index = at.index();
                                updated_store
                                    .state
                                    .borrow()
                                    .table
                                    .cells
                                    .get(index)
                                    .map(|cells| cells.updated.to_string())
                                    .unwrap_or_default()
                            })
                            .font_family(theme::MONO)
                            .text_size(p.font(9.5))
                            .text_color(p.faint)
                            .whitespace_nowrap(),
                        ),
                ),
        )
        .child(hairline(p))
}
