//! The repositories page: page header, vitals, the filter toolbar and the
//! table/details workspace card.

use nsh_core::prelude::*;

use gfs_model::StatusFilter;
use gfs_settings::Page;

use crate::icons;
use crate::store::Store;
use crate::theme::{self, Palette};
use crate::ui::icon_motion::Motion;
use crate::ui::{details, metrics, repo_table, widgets};

pub fn render(store: Store, palette: Palette) -> View {
    let header_store = store.clone();
    let header = dynamic(move || {
        header_store.revision.get();
        page_header(header_store.clone(), palette)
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
    let body = body(body_store, palette);
    let content = view()
        .flex_1()
        .min_h(px(0.))
        .flex()
        .overflow_hidden()
        .rounded(px(theme::CARD_RADIUS))
        .border_1()
        .border_color(palette.stroke)
        .bg(palette.layer)
        .child(
            view()
                .flex_1()
                .min_w(px(0.))
                .min_h(px(0.))
                .flex()
                .flex_col()
                .overflow_hidden()
                .child(toolbar)
                .child(body),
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
                .bg(Hsla::from(nsh_core::color::rgba(0x00000000)))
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
                        .bg(palette.stroke_strong)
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
        .child(header)
        .child(metrics_view)
        .child(content)
}

fn page_header(store: Store, palette: Palette) -> View {
    let loading = store.state.borrow().loading;
    widgets::page_header(
        &palette,
        "仓库",
        "批量同步 Fork 到上游默认分支",
        widgets::icon_text_button(
            &palette,
            widgets::Tone::Plain,
            ("reload-repos", Motion::Spin(-360.)),
            icons::refresh_cw(),
            "重新加载仓库",
            loading,
            !loading,
        )
        .on_press(move |_: &PressEvent| {
            store.mutate(|state| state.load_repos());
        }),
    )
}

fn toolbar(store: Store, palette: Palette) -> View {
    let (
        state_width,
        scale,
        only_forks,
        filter,
        counts,
        checking,
        syncing,
        loading,
        repos_empty,
        selected,
        details_shown,
        nav_expanded,
    ) = {
        let state = store.state.borrow();
        (
            state.table_width,
            state.settings.value.font_scale,
            state.only_forks,
            state.filter,
            state.counts,
            state.checking,
            state.syncing,
            state.loading,
            state.repos.is_empty(),
            state.sync_selected.len(),
            state.settings.value.details_shown,
            state.nav_expanded,
        )
    };
    // The state's table width comes from the saved toggle, while the pane
    // animates: measure from what is on screen (viewport, nav and the pane's
    // current width) so the filters make room for the actions as it moves.
    let measured = {
        let nav = if nav_expanded {
            theme::NAV_WIDTH
        } else {
            theme::NAV_RAIL
        };
        (store.viewport.get().0 - nav - 2. * theme::PAGE_PADDING - store.details_width.get())
            .max(0.)
    };
    let table_width = if measured > 1. { measured } else { state_width };
    let style = widgets::SegmentStyle::for_width(table_width, scale);
    let compact_actions = table_width < 980. * scale;
    let scope_store = store.clone();
    let scope = widgets::segmented(
        &palette,
        style,
        vec![
            widgets::Segment::new(
                if style == widgets::SegmentStyle::Icons {
                    ""
                } else {
                    "Fork"
                },
                only_forks,
            )
            .icon(icons::git_fork())
            .on_click(move || scope_store.mutate(|state| state.set_only_forks(true))),
            widgets::Segment::new(
                if style == widgets::SegmentStyle::Icons {
                    ""
                } else {
                    "全部"
                },
                !only_forks,
            )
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
    .map(|(filter_value, label, icon)| {
        let filter_store = store.clone();
        widgets::Segment::new(
            if style == widgets::SegmentStyle::Icons {
                ""
            } else {
                label
            },
            filter == filter_value,
        )
        .icon(icon)
        .count(counts.get(filter_value))
        .on_click(move || filter_store.mutate(|state| state.set_filter(filter_value)))
    })
    .collect::<Vec<_>>();
    let filter_view = widgets::segmented(&palette, style, filters);
    let check_disabled = loading || checking || syncing || repos_empty;
    let sync_label = format!("同步选中 ({selected})");
    let check = if compact_actions {
        let check_store = store.clone();
        widgets::tool_button(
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
        })
    } else {
        let check_store = store.clone();
        widgets::icon_text_button(
            &palette,
            widgets::Tone::Plain,
            ("check-status", Motion::Spin(-360.)),
            icons::refresh_cw(),
            "检查状态",
            checking,
            !check_disabled,
        )
        .on_press(move |_: &PressEvent| {
            if !check_disabled {
                check_store.mutate(|state| state.check_status());
            }
        })
    };
    let sync_disabled = checking || syncing || selected == 0;
    let sync = if compact_actions {
        let sync_store = store.clone();
        widgets::tool_button(
            &palette,
            "sync-selected",
            Motion::Swing(-12.),
            icons::git_fork(),
            syncing,
            false,
        )
        .opacity(if sync_disabled { 0.5 } else { 1. })
        .on_press(move |_: &PressEvent| {
            if !sync_disabled {
                sync_store.request_confirm_sync();
            }
        })
    } else {
        let sync_store = store.clone();
        widgets::icon_text_button(
            &palette,
            widgets::Tone::Accent,
            ("sync-selected", Motion::Swing(-12.)),
            icons::git_fork(),
            sync_label,
            syncing,
            !sync_disabled,
        )
        .on_press(move |_: &PressEvent| {
            if !sync_disabled {
                sync_store.request_confirm_sync();
            }
        })
    };
    let toggle_store = store.clone();
    view()
        .h(px(theme::TOOLBAR_HEIGHT))
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(12.))
        .px(px(12.))
        // The filters take whatever room is left and clip: the actions stay
        // pinned at the card's right edge, so checking, syncing and the
        // details toggle never move out from under the pointer or get cut
        // off when the details pane or a narrow window leaves little room.
        .child(
            view()
                .flex_1()
                .min_w(px(0.))
                .flex()
                .items_center()
                .gap(px(12.))
                .overflow_hidden()
                .child(scope)
                .child(
                    view()
                        .w(px(1.))
                        .h(px(20.))
                        .flex_shrink_0()
                        .bg(palette.stroke),
                )
                .child(filter_view),
        )
        .child(
            view()
                .flex_shrink_0()
                .flex()
                .items_center()
                .gap(px(8.))
                .child(check)
                .child(sync),
        )
        .child(
            widgets::tool_button(
                &palette,
                "toggle-details",
                Motion::Nudge(2., 0.),
                icons::panel_right(),
                false,
                details_shown,
            )
            .on_press(move |_: &PressEvent| toggle_store.toggle_details()),
        )
}

fn body(store: Store, palette: Palette) -> View {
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
                view().flex_1().min_h(px(0.)).child(widgets::empty_state(
                    &palette,
                    icons::key_round(),
                    "还没有可用的 Token",
                    "先添加一个 GitHub Personal Access Token，再加载仓库。",
                    Some(
                        widgets::button(&palette, widgets::Tone::Accent)
                            .child(text("添加 Token"))
                            .on_press(move |_: &PressEvent| {
                                page_store.set_page(Page::Tokens);
                            }),
                    ),
                ))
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
                view().flex_1().min_h(px(0.)).child(widgets::loading_state(
                    &palette,
                    "正在加载仓库…",
                    "正在从 api.github.com 读取仓库列表与默认分支最新提交。",
                ))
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
                    repo_table::render(table_store.clone(), palette)
                }))
            }
        },
    );
    view()
        .flex_1()
        .min_h(px(0.))
        .child(empty)
        .child(loading)
        .child(table)
}
