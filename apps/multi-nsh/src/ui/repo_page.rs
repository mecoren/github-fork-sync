//! The repositories page: vitals, the miuix filter/segment toolbar and the
//! table/details workspace card.

use nsh_core::prelude::*;
use nsh_miuix::theme::semantic::{DIVIDER_LINE, OUTLINE, SURFACE_VARIANT};
use nsh_miuix::*;

use gfs_model::StatusFilter;
use gfs_settings::Page;

use crate::store::Store;
use crate::theme::{self, Palette};
use crate::ui::{details, metrics, repo_table};

pub fn render(store: Store, palette: Palette) -> impl IntoElement {
    let metrics_store = store.clone();
    let metrics_view = dynamic(move || {
        metrics_store.revision.get();
        metrics::render(metrics_store.clone(), palette)
    });
    let toolbar_store = store.clone();
    let toolbar = dynamic(move || {
        toolbar_store.revision.get();
        toolbar(toolbar_store.clone())
    });
    let body_store = store.clone();
    let body = body(body_store);
    let content = view().flex_1().min_w(px(0.)).min_h(px(0.)).flex().child(
        view()
            .relative()
            .flex_1()
            .min_w(px(0.))
            .min_h(px(0.))
            .rounded(px(16.))
            .overflow_hidden()
            .bg(theme().color(SURFACE_VARIANT))
            .child(
                view()
                    .size_full()
                    .min_h(px(0.))
                    .flex()
                    .flex_col()
                    .child(toolbar)
                    .child(
                        view()
                            .h(px(1.))
                            .flex_shrink_0()
                            .bg(theme().color(DIVIDER_LINE)),
                    )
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
                .right(move || Length::from(px(splitter_pos.details_width.get() - 4.)))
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
                        .bg(theme().color(OUTLINE))
                        .opacity(0.)
                        .group_hover(move |s| s.opacity(1.)),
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
        .p(px(theme::PAGE_PADDING))
        .child(metrics_view)
        .child(content)
}

fn toolbar(store: Store) -> impl IntoElement {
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
    // 表格窄于 940 时把筛选页签放到第二行：一行塞不下 5 个筛选页签
    // 和一排操作按钮，会被裁成只剩半项。桌面最小窗口同样走这条分支。
    let compact = table_width < 940.;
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
        .value(SharedString::from(filter_key(filter)))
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
    let check_disabled = checking || syncing;
    let sync_disabled = checking || syncing || selected == 0;
    let check_store = store.clone();
    let sync_store = store.clone();
    let details_store = store.clone();
    let size = if compact {
        nsh_miuix::Size::Sm
    } else {
        nsh_miuix::Size::Md
    };
    let check = button()
        .variant(ButtonVariant::Default)
        .size(size)
        .disabled(check_disabled)
        .loading(checking)
        .on_press(move || check_store.mutate(|state| state.check_status()))
        .child("检查状态");
    let sync = button()
        .variant(ButtonVariant::Primary)
        .size(size)
        .disabled(sync_disabled)
        .loading(syncing)
        .on_press(move || sync_store.request_confirm_sync())
        .child(format!("同步选中 ({selected})"));
    let details = icon_button()
        .icon(IconName::Sidebar)
        .on_press(move || details_store.toggle_details());
    let actions = view()
        .flex()
        .items_center()
        .gap(px(8.))
        .child(check)
        .child(sync)
        .child(details);
    if compact {
        view()
            .flex_shrink_0()
            .flex()
            .flex_col()
            .gap(px(8.))
            .px(px(10.))
            .py(px(6.))
            .child(
                view()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(view().w(px(168.)).flex_shrink_0().child(scope))
                    .child(view().flex_1())
                    .child(actions),
            )
            .child(view().w_full().min_w(px(0.)).child(filters))
    } else {
        view()
            .h(px(theme::TOOLBAR_HEIGHT))
            .flex_shrink_0()
            .flex()
            .items_center()
            .gap(px(10.))
            .px(px(10.))
            .child(view().w(px(200.)).flex_shrink_0().child(scope))
            .child(
                view()
                    .w(px(1.))
                    .h(px(20.))
                    .flex_shrink_0()
                    .bg(theme().color(DIVIDER_LINE)),
            )
            .child(
                view()
                    .flex_1()
                    .min_w(px(0.))
                    .overflow_hidden()
                    .child(filters),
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

fn body(store: Store) -> impl IntoElement {
    let empty_store = store.clone();
    let empty = when(
        move || {
            empty_store.revision.get();
            let state = empty_store.state.borrow();
            state.active_token().is_none() && !state.fixture
        },
        {
            let store = store.clone();
            move || {
                let page_store = store.clone();
                view()
                    .flex_1()
                    .min_h(px(0.))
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
                            .on_press(move || page_store.set_page(Page::Tokens))
                            .child("添加 Token"),
                    )
            }
        },
    );
    let loading_store = store.clone();
    let loading = when(
        move || {
            loading_store.revision.get();
            let state = loading_store.state.borrow();
            !(state.active_token().is_none() && !state.fixture) && state.loading
        },
        {
            let store = store.clone();
            move || {
                let _ = store;
                view()
                    .flex_1()
                    .min_h(px(0.))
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
            }
        },
    );
    let table_store = store.clone();
    let table = when(
        move || {
            let _ = table_store.revision.get();
            let state = table_store.state.borrow();
            !(state.active_token().is_none() && !state.fixture) && !state.loading
        },
        {
            let store = store.clone();
            move || {
                let table_store = store.clone();
                view().flex_1().min_h(px(0.)).child(dynamic(move || {
                    table_store.table_epoch.get();
                    repo_table::render(
                        table_store.clone(),
                        Palette::new(table_store.dark.get(), table_store.scale.get()),
                    )
                }))
            }
        },
    );
    view()
        .flex_1()
        .min_h(px(0.))
        .flex()
        .flex_col()
        .bg(theme().color(SURFACE_VARIANT))
        .child(empty)
        .child(loading)
        .child(table)
}
