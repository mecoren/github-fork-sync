//! The repositories page on phones: search, vitals, filters and a
//! single-column miuix card list, plus the full-screen details page.

use nsh_core::prelude::*;
use nsh_miuix::theme::semantic::{ON_SURFACE, PRIMARY};
use nsh_miuix::*;

use gfs_model::StatusFilter;
use gfs_settings::Page;

use crate::store::Store;
use crate::theme::{self, Palette};
use crate::ui::{details, metrics};

const ROW_HEIGHT: f32 = 112.;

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
        .p(px(theme::PAGE_PADDING))
        .child(dynamic(move || {
            pane_store.revision.get();
            details::render(pane_store.clone(), palette)
        }))
}

fn list_page(store: Store, palette: Palette) -> impl IntoElement {
    let _ = palette;
    let search_store = store.clone();
    let search = search_bar()
        .value(SharedString::from(store.state.borrow().query.clone()))
        .placeholder("搜索仓库…")
        .cancel_text("清除")
        .on_change(move |value: &SharedString| {
            search_store.set_query(value.to_string());
        })
        .element_ref(&store.search_ref);
    let metrics_store = store.clone();
    let metrics_view = dynamic(move || {
        metrics_store.revision.get();
        metrics::render_mobile(
            metrics_store.clone(),
            Palette::new(metrics_store.dark.get(), metrics_store.scale.get()),
        )
    });
    let toolbar_store = store.clone();
    let toolbar = dynamic(move || {
        toolbar_store.revision.get();
        mobile_toolbar(toolbar_store.clone())
    });
    let body_store = store.clone();
    let body = dynamic(move || {
        body_store.revision.get();
        mobile_body(body_store.clone()).into_element()
    });
    view()
        .size_full()
        .min_h(px(0.))
        .flex()
        .flex_col()
        .p(px(theme::PAGE_PADDING))
        .child(search)
        .child(metrics_view)
        .child(toolbar)
        .child(view().flex_1().min_h(px(0.)).mt(px(8.)).child(body))
}

fn mobile_toolbar(store: Store) -> impl IntoElement {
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
    let scope = tab_row()
        .value(if only_forks { "fork" } else { "all" })
        .variant(TabRowVariant::GlassSegmented)
        .on_change(move |value: &SharedString| {
            scope_store.mutate(|state| state.set_only_forks(value.as_str() == "fork"));
        })
        .child(tab().value("fork").child("Fork"))
        .child(tab().value("all").child("全部"));
    let filters_store = store.clone();
    let filters = tab_row()
        .value(match filter {
            StatusFilter::All => "all",
            StatusFilter::Behind => "behind",
            StatusFilter::Ahead => "ahead",
            StatusFilter::Latest => "latest",
            StatusFilter::Problem => "problem",
        })
        .variant(TabRowVariant::GlassSegmented)
        .scrollable(true)
        .on_change(move |value: &SharedString| {
            let filter = match value.as_str() {
                "behind" => StatusFilter::Behind,
                "ahead" => StatusFilter::Ahead,
                "latest" => StatusFilter::Latest,
                "problem" => StatusFilter::Problem,
                _ => StatusFilter::All,
            };
            filters_store.mutate(|state| state.set_filter(filter));
        })
        .child(
            tab()
                .value("all")
                .child(format!("全部 {}", counts.get(StatusFilter::All))),
        )
        .child(
            tab()
                .value("behind")
                .child(format!("落后 {}", counts.get(StatusFilter::Behind))),
        )
        .child(
            tab()
                .value("ahead")
                .child(format!("领先 {}", counts.get(StatusFilter::Ahead))),
        )
        .child(
            tab()
                .value("latest")
                .child(format!("最新 {}", counts.get(StatusFilter::Latest))),
        )
        .child(
            tab()
                .value("problem")
                .child(format!("异常 {}", counts.get(StatusFilter::Problem))),
        );
    let select_store = store.clone();
    let select_all = icon_button()
        .icon(IconName::new_static("SelectAll"))
        .disabled(repos_empty || loading)
        .on_press(move || {
            select_store.mutate(|state| state.select_all_visible(!all_selected));
        });
    let check_disabled = loading || checking || syncing || repos_empty;
    let check_store = store.clone();
    let check = icon_button()
        .icon(IconName::Refresh)
        .disabled(check_disabled)
        .on_press(move || check_store.mutate(|state| state.check_status()));
    let sync_disabled = checking || syncing || selected == 0;
    let sync_store = store.clone();
    let sync = icon_button()
        .icon(IconName::new_static("Share"))
        .disabled(sync_disabled)
        .on_press(move || sync_store.request_confirm_sync());
    view()
        .mt(px(8.))
        .flex_shrink_0()
        .flex()
        .flex_col()
        .gap(px(8.))
        .child(
            view()
                .flex()
                .items_center()
                .gap(px(6.))
                .child(view().flex_1().min_w(px(0.)).child(scope))
                .child(select_all)
                .child(check)
                .child(sync),
        )
        .child(filters)
}

fn mobile_body(store: Store) -> impl IntoElement {
    let (no_token, loading) = {
        let state = store.state.borrow();
        (
            state.active_token().is_none() && !state.fixture,
            state.loading,
        )
    };
    if no_token {
        let add_store = store;
        return view()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(10.))
            .p(px(24.))
            .child(
                miuix_text()
                    .text_type(MiuixTextType::Subtitle)
                    .child("还没有可用的 Token"),
            )
            .child(
                miuix_text()
                    .tone(MiuixTextTone::Secondary)
                    .child("先添加一个 GitHub Personal Access Token，再加载仓库。"),
            )
            .child(
                button()
                    .variant(ButtonVariant::Primary)
                    .on_press(move || add_store.set_page(Page::Tokens))
                    .child("添加 Token"),
            )
            .into_element();
    }
    if loading {
        return view()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(10.))
            .child(progress_indicator().indeterminate(true).looping(true))
            .child(
                miuix_text()
                    .tone(MiuixTextTone::Secondary)
                    .child("正在加载仓库…"),
            )
            .child(
                miuix_text()
                    .text_type(MiuixTextType::Footnote1)
                    .tone(MiuixTextTone::Muted)
                    .child("正在从 api.github.com 读取仓库列表与默认分支最新提交。"),
            )
            .into_element();
    }
    let count_store = store.clone();
    let list_store = store.clone();
    let key_store = store.clone();
    list(
        move || {
            count_store.revision.get();
            count_store.state.borrow().table.len()
        },
        move |at| repo_row(list_store.clone(), at),
    )
    .flex_1()
    .min_h(px(0.))
    .estimated_item_size(px(ROW_HEIGHT))
    .scrollbar(true)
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
            .gap(px(8.))
            .child(
                miuix_text()
                    .text_type(MiuixTextType::Subtitle)
                    .child("暂无仓库"),
            )
            .child(
                miuix_text()
                    .tone(MiuixTextTone::Secondary)
                    .child("选择一个 Token 后加载仓库，或调整搜索与筛选条件。"),
            )
            .into_element(),
    )
    .into_element()
}

fn repo_row(store: Store, at: Position) -> impl IntoElement {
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
    let checkbox = checkbox()
        .checked(selected)
        .on_change(move |checked: &bool| {
            check_store.suppress_row_click.set(true);
            let index = at.index();
            let (id, old) = {
                let state = check_store.state.borrow();
                let Some(cells) = state.table.cells.get(index) else {
                    return;
                };
                (cells.id, state.is_sync_selected(cells.id))
            };
            let _ = old;
            check_store.mutate(|state| state.set_sync_selected(id, *checked));
        });
    view()
        .h(px(ROW_HEIGHT))
        .w_full()
        .flex_shrink_0()
        .px(px(6.))
        .py(px(4.))
        .child(
            card().padded(true).child(
                view()
                    .h(px(72.))
                    .flex()
                    .items_center()
                    .gap(px(8.))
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
                    .child(checkbox)
                    .child(mobile_summary(store, at)),
            ),
        )
        .into_element()
}

fn mobile_summary(store: Store, at: Position) -> impl IntoElement {
    let name_store = store.clone();
    let owner_store = store.clone();
    let fork_store = store.clone();
    let status_dot_store = store.clone();
    let status_text_store = store.clone();
    let updated_store = store.clone();
    let description_store = store;
    view()
        .flex_1()
        .min_w(px(0.))
        .flex()
        .flex_col()
        .gap(px(1.))
        .child(
            view()
                .flex()
                .items_center()
                .gap(px(6.))
                .child(
                    view()
                        .w(px(14.))
                        .h(px(14.))
                        .flex_shrink_0()
                        .text_color(theme().color(PRIMARY))
                        .child(icon().name(IconName::Book)),
                )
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
                    .text_size(px(14.))
                    .text_color(theme().color(ON_SURFACE)),
                )
                .child(view().flex_1())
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
                            .map(|cells| cells.owner.to_string())
                            .unwrap_or_default()
                    })
                    .max_w(px(140.))
                    .overflow_hidden()
                    .truncate()
                    .text_size(px(11.5))
                    .text_color(
                        theme().color(nsh_miuix::theme::semantic::ON_SURFACE_VARIANT_SUMMARY),
                    ),
                )
                .child(
                    view()
                        .text_color(theme().color(PRIMARY))
                        .opacity(move || {
                            fork_store.revision.get();
                            let index = at.index();
                            if fork_store
                                .state
                                .borrow()
                                .table
                                .cells
                                .get(index)
                                .is_some_and(|cells| cells.fork)
                            {
                                1.0_f32
                            } else {
                                0.0_f32
                            }
                        })
                        .child(icon().name(IconName::new_static("Share")).pixel_size(13.)),
                ),
        )
        .child(
            view()
                .flex()
                .items_center()
                .gap(px(6.))
                .child(view().w(px(6.)).h(px(6.)).rounded_full().bg(move || {
                    status_dot_store.revision.get();
                    let index = at.index();
                    let state = status_dot_store.state.borrow();
                    let kind = state
                        .table
                        .cells
                        .get(index)
                        .map(|cells| cells.status_kind)
                        .unwrap_or(gfs_model::StatusKind::Unknown);
                    Palette::new(
                        status_dot_store.dark.get_untracked(),
                        status_dot_store.scale.get_untracked(),
                    )
                    .status(kind)
                }))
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
                    .text_size(px(11.5))
                    .text_color(theme().color(ON_SURFACE)),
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
                    .text_size(px(11.5))
                    .text_color(
                        theme().color(nsh_miuix::theme::semantic::ON_SURFACE_VARIANT_SUMMARY),
                    ),
                ),
        )
        .child(
            text(move || {
                description_store.revision.get();
                let index = at.index();
                description_store
                    .state
                    .borrow()
                    .table
                    .cells
                    .get(index)
                    .and_then(|cells| cells.description.as_ref().map(|d| d.to_string()))
                    .unwrap_or_else(|| "—".to_owned())
            })
            .w_full()
            .overflow_hidden()
            .whitespace_nowrap()
            .truncate()
            .text_size(px(11.5))
            .text_color(theme().color(nsh_miuix::theme::semantic::ON_SURFACE_VARIANT_SUMMARY)),
        )
        .into_element()
}
