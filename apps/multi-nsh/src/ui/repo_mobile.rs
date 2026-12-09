//! The repositories page on phones: a single-column list with its own
//! search, vitals and filters, and a full-screen details page. It reuses
//! `gfs-state`'s table rows, filters and actions, so behavior matches the
//! desktop table.

use nsh_core::prelude::*;

use gfs_model::StatusFilter;
use gfs_settings::Page;

use crate::icons;
use crate::store::Store;
use crate::theme::{self, Palette};
use crate::ui::icon_motion::Motion;
use crate::ui::{details, metrics, titlebar, widgets};

const ROW_HEIGHT: f32 = 92.;
const LIST_RADIUS: f32 = 8.;

pub fn render(store: Store, palette: Palette) -> impl IntoElement {
    let inner = store.clone();
    dynamic(move || {
        inner.revision.get();
        if inner.mobile_detail.get() && inner.state.borrow().detail_repo().is_some() {
            detail_page(inner.clone(), palette)
        } else {
            list_page(inner.clone(), palette)
        }
    })
}

fn detail_page(store: Store, palette: Palette) -> View {
    let back_store = store.clone();
    let pane_store = store.clone();
    view()
        .size_full()
        .flex()
        .flex_col()
        .bg(palette.background)
        .child(
            view()
                .h(px(44.))
                .flex_shrink_0()
                .px(px(6.))
                .flex()
                .items_center()
                .gap(px(6.))
                .border_b_1()
                .border_color(palette.stroke)
                .bg(palette.surface)
                .child(
                    view()
                        .w(px(40.))
                        .h(px(40.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(6.))
                        .cursor_pointer()
                        .active(move |style| style.bg(palette.press))
                        .on_press(move |_: &PressEvent| back_store.close_mobile_detail())
                        .child(icons::icon(icons::chevron_left(), 20., palette.ink)),
                )
                .child(
                    text("仓库详情")
                        .text_size(palette.font(14.))
                        .font_weight(FontWeight::NORMAL),
                ),
        )
        .child(view().flex_1().min_h(px(0.)).child(dynamic(move || {
            pane_store.revision.get();
            details::render(pane_store.clone(), palette)
        })))
}

fn list_page(store: Store, palette: Palette) -> View {
    let header_store = store.clone();
    let header = dynamic(move || {
        header_store.revision.get();
        let (count, selected, loading) = {
            let state = header_store.state.borrow();
            (state.repos.len(), state.sync_selected.len(), state.loading)
        };
        let reload_store = header_store.clone();
        widgets::page_header(
            &palette,
            "仓库",
            format!("{count} 个仓库 · 已选 {selected}"),
            widgets::tool_button(
                &palette,
                "reload-repos",
                Motion::Spin(-360.),
                icons::refresh_cw(),
                loading,
                false,
            )
            .opacity(if loading { 0.5 } else { 1. })
            .on_press(move |_: &PressEvent| {
                if !loading {
                    reload_store.mutate(|state| state.load_repos());
                }
            }),
        )
    });
    let metrics_store = store.clone();
    let metrics_view = dynamic(move || {
        metrics_store.revision.get();
        metrics::render_mobile(metrics_store.clone(), palette)
    });
    let toolbar_store = store.clone();
    let toolbar = dynamic(move || {
        toolbar_store.revision.get();
        mobile_toolbar(toolbar_store.clone(), palette)
    });
    let body_store = store.clone();
    let body = dynamic(move || {
        body_store.revision.get();
        mobile_body(body_store.clone(), palette)
    });
    view()
        .size_full()
        .min_h(px(0.))
        .flex()
        .flex_col()
        .p(px(theme::PAGE_PADDING))
        .child(header)
        .child(
            view()
                .mt(px(8.))
                .flex_shrink_0()
                .child(titlebar::search_box(store, palette, true)),
        )
        .child(metrics_view)
        .child(toolbar)
        .child(view().flex_1().min_h(px(0.)).mt(px(8.)).child(body))
}

fn mobile_toolbar(store: Store, palette: Palette) -> View {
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
    let scope = widgets::segmented(
        &palette,
        widgets::SegmentStyle::Full,
        vec![
            widgets::Segment::new("Fork", only_forks)
                .icon(icons::git_fork())
                .on_click(move || scope_store.mutate(|state| state.set_only_forks(true))),
            widgets::Segment::new("全部", !only_forks)
                .icon(icons::list())
                .on_click({
                    let store = store.clone();
                    move || store.mutate(|state| state.set_only_forks(false))
                }),
        ],
    );
    let filters = [
        (StatusFilter::All, "全部", icons::list()),
        (StatusFilter::Behind, "落后", icons::arrow_down()),
        (StatusFilter::Ahead, "领先", icons::arrow_up()),
        (StatusFilter::Latest, "最新", icons::check()),
        (StatusFilter::Problem, "异常", icons::circle_alert()),
    ]
    .into_iter()
    .map(|(filter_value, label, _icon)| {
        let filter_store = store.clone();
        widgets::Segment::new(label, filter == filter_value)
            .count(counts.get(filter_value))
            .on_click(move || filter_store.mutate(|state| state.set_filter(filter_value)))
    })
    .collect::<Vec<_>>();
    let filter_view = widgets::segmented(&palette, widgets::SegmentStyle::Full, filters);
    let select_store = store.clone();
    let select_all = widgets::tool_button(
        &palette,
        "select-all",
        Motion::Pop,
        icons::check_check(),
        false,
        all_selected,
    )
    .opacity(if repos_empty || loading { 0.5 } else { 1. })
    .on_press(move |_: &PressEvent| {
        if !repos_empty && !loading {
            select_store.mutate(|state| state.select_all_visible(!all_selected));
        }
    });
    let check_disabled = loading || checking || syncing || repos_empty;
    let check_store = store.clone();
    let check = widgets::tool_button(
        &palette,
        "check-status",
        Motion::Spin(-360.),
        icons::refresh_cw(),
        checking,
        false,
    )
    .opacity(if check_disabled { 0.5 } else { 1. })
    .on_press(move |_: &PressEvent| {
        if !check_disabled {
            check_store.mutate(|state| state.check_status());
        }
    });
    let sync_disabled = checking || syncing || selected == 0;
    let sync_store = store.clone();
    let sync = widgets::tool_button(
        &palette,
        "sync-selected",
        Motion::Swing(-12.),
        icons::git_fork(),
        syncing,
        selected > 0,
    )
    .opacity(if sync_disabled { 0.5 } else { 1. })
    .on_press(move |_: &PressEvent| {
        if !sync_disabled {
            sync_store.request_confirm_sync();
        }
    });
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
                .gap(px(8.))
                .child(scope)
                .child(view().flex_1())
                .child(select_all)
                .child(check)
                .child(sync),
        )
        .child(filter_view)
}

fn mobile_body(store: Store, palette: Palette) -> View {
    let (no_token, loading) = {
        let state = store.state.borrow();
        (
            state.active_token().is_none() && !state.fixture,
            state.loading,
        )
    };
    if no_token {
        let add_store = store;
        return view().flex_1().min_h(px(0.)).child(widgets::empty_state(
            &palette,
            icons::key_round(),
            "还没有可用的 Token",
            "先添加一个 GitHub Personal Access Token，再加载仓库。",
            Some(
                widgets::button(&palette, widgets::Tone::Accent)
                    .child(text("添加 Token"))
                    .on_press(move |_: &PressEvent| add_store.set_page(Page::Tokens)),
            ),
        ));
    }
    if loading {
        return view().flex_1().min_h(px(0.)).child(widgets::loading_state(
            &palette,
            "正在加载仓库…",
            "正在从 api.github.com 读取仓库列表与默认分支最新提交。",
        ));
    }
    let count_store = store.clone();
    let list_store = store.clone();
    let key_store = store.clone();
    let list = virtual_list(
        move || {
            count_store.revision.get();
            count_store.state.borrow().table.len()
        },
        move |at| repo_row(list_store.clone(), palette, at),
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
    .empty(widgets::empty_state(
        &palette,
        icons::inbox(),
        "暂无仓库",
        "选择一个 Token 后加载仓库，或调整搜索与筛选条件。",
        None,
    ));
    view()
        .flex_1()
        .min_h(px(0.))
        .flex()
        .overflow_hidden()
        .rounded(px(LIST_RADIUS))
        .border_1()
        .border_color(palette.stroke)
        .bg(palette.layer)
        .child(list)
}

fn repo_row(store: Store, palette: Palette, at: Position) -> View {
    let row_store = store.clone();
    let menu_store = store.clone();
    let bg_store = store.clone();
    view()
        .relative()
        .w_full()
        .h(px(ROW_HEIGHT))
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(8.))
        .px(px(12.))
        .border_b_1()
        .border_color(palette.stroke)
        .bg(move || {
            let index = at.index();
            bg_store.revision.get();
            let state = bg_store.state.borrow();
            let Some(cells) = state.table.cells.get(index) else {
                return Hsla::from(nsh_core::color::rgba(0x00000000));
            };
            if state.is_sync_selected(cells.id) {
                palette.hover
            } else {
                Hsla::from(nsh_core::color::rgba(0x00000000))
            }
        })
        .active(move |style| style.bg(palette.press))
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
        .child(mobile_checkbox(store.clone(), palette, at))
        .child(mobile_summary(store, palette, at))
        .child(icons::icon(icons::chevron_right(), 16., palette.faint))
}

fn mobile_checkbox(store: Store, palette: Palette, at: Position) -> View {
    let checked_store = store.clone();
    let checked = move || {
        checked_store.revision.get();
        let index = at.index();
        let state = checked_store.state.borrow();
        state
            .table
            .cells
            .get(index)
            .is_some_and(|cells| state.is_sync_selected(cells.id))
    };
    let border = {
        let checked = checked.clone();
        move || {
            if checked() {
                palette.accent
            } else {
                palette.stroke_strong
            }
        }
    };
    let fill = {
        let checked = checked.clone();
        move || {
            if checked() {
                palette.accent
            } else {
                palette.background
            }
        }
    };
    let mark = move || if checked() { 1.0_f32 } else { 0.0_f32 };
    let click_store = store;
    view()
        .w(px(34.))
        .h(px(44.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .on_press(move |_: &PressEvent| {
            click_store.suppress_row_click.set(true);
            let index = at.index();
            let (id, checked) = {
                let state = click_store.state.borrow();
                let Some(cells) = state.table.cells.get(index) else {
                    return;
                };
                (cells.id, state.is_sync_selected(cells.id))
            };
            click_store.mutate(|state| state.set_sync_selected(id, !checked));
        })
        .child(
            view()
                .w(px(20.))
                .h(px(20.))
                .rounded(px(5.))
                .border_1()
                .border_color(border)
                .bg(fill)
                .flex()
                .items_center()
                .justify_center()
                .child(icons::icon(icons::check(), 13., palette.on_accent).opacity(mark)),
        )
}

fn mobile_summary(store: Store, palette: Palette, at: Position) -> View {
    let name_store = store.clone();
    let owner_store = store.clone();
    let fork_store = store.clone();
    let status_dot_store = store.clone();
    let status_text_store = store.clone();
    let updated_store = store.clone();
    let description_store = store.clone();
    let description_color_store = store;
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
                .child(view().w(px(14.)).h(px(14.)).flex_shrink_0().child(
                    icons::icon(icons::git_fork(), 14., palette.accent).opacity(move || {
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
                    }),
                ))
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
                    .text_size(palette.font(14.))
                    .font_weight(FontWeight::NORMAL),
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
                    .max_w(px(150.))
                    .overflow_hidden()
                    .truncate()
                    .text_size(palette.font(11.5))
                    .text_color(palette.muted),
                ),
        )
        .child(
            view()
                .flex()
                .items_center()
                .gap(px(6.))
                .text_size(palette.font(11.5))
                .child(
                    view()
                        .w(px(6.))
                        .h(px(6.))
                        .rounded(px(3.))
                        .flex_shrink_0()
                        .bg(move || {
                            status_dot_store.revision.get();
                            let index = at.index();
                            let state = status_dot_store.state.borrow();
                            let kind = state
                                .table
                                .cells
                                .get(index)
                                .map(|cells| cells.status_kind)
                                .unwrap_or(gfs_model::StatusKind::Unknown);
                            palette.status(kind)
                        }),
                )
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
                    .text_color(palette.ink),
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
                    .text_color(palette.faint),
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
                    .map(|cells| {
                        cells
                            .description
                            .as_ref()
                            .map(|description| description.to_string())
                            .unwrap_or_else(|| "—".to_owned())
                    })
                    .unwrap_or_default()
            })
            .w_full()
            .overflow_hidden()
            .whitespace_nowrap()
            .truncate()
            .text_size(palette.font(11.5))
            .text_color(move || {
                description_color_store.revision.get();
                let index = at.index();
                let state = description_color_store.state.borrow();
                match state.table.cells.get(index) {
                    Some(cells) if cells.description.is_some() => palette.muted,
                    _ => palette.faint,
                }
            }),
        )
}
