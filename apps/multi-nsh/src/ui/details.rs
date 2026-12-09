//! The right-hand repository details: header, scrollable facts, actions
//! and the draggable 8px splitter on its left edge.

use nsh_core::element::scroll;
use nsh_core::prelude::*;

use gfs_model::{StatusKind, format};

use crate::icons;
use crate::store::Store;
use crate::theme::Palette;
use crate::ui::icon_motion::Motion;
use crate::ui::widgets;

pub fn render(store: Store, palette: Palette) -> View {
    let row = store.state.borrow().detail_repo().cloned();
    let Some(row) = row else {
        return view()
            .size_full()
            .border_l_1()
            .border_color(palette.stroke)
            .bg(palette.layer)
            .child(widgets::empty_state(
                &palette,
                icons::inbox(),
                "选择仓库",
                "单击列表中的仓库查看详细信息、上游状态与操作。",
                None,
            ));
    };
    let status = store.state.borrow().status_of(row.id).cloned();
    let status_kind = status
        .as_ref()
        .map(|status| status.kind)
        .unwrap_or(StatusKind::Unknown);
    let status_color = palette.status(status_kind);
    let status_text = status
        .as_ref()
        .map(|status| status.text.to_string())
        .unwrap_or_else(|| "未检查".to_owned());
    let detail = status
        .as_ref()
        .and_then(|status| status.detail.as_ref().map(|detail| detail.to_string()));
    let busy_check = store.state.borrow().checking
        && status
            .as_ref()
            .is_some_and(|status| status.kind == StatusKind::Checking);
    let (checking, syncing, sync_selected) = {
        let state = store.state.borrow();
        (
            state.checking,
            state.syncing,
            state.sync_selected.contains(&row.id),
        )
    };
    let busy_sync = syncing && sync_selected;
    let actions_disabled = checking || syncing;
    let html_url = row.html_url.to_string();
    let upstream_url = row
        .parent_full_name
        .as_ref()
        .map(|name| format!("https://github.com/{name}"));
    let id = row.id;

    let check_store = store.clone();
    let sync_store = store.clone();
    let html_url_click = html_url.clone();
    view()
        .relative()
        .size_full()
        .border_l_1()
        .border_color(palette.stroke)
        .bg(palette.layer)
        .flex()
        .flex_col()
        .overflow_hidden()
        .child(
            view()
                .px(px(16.))
                .py(px(12.))
                .flex()
                .flex_col()
                .gap(px(8.))
                .border_b_1()
                .border_color(palette.stroke)
                .child(
                    view()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .child(icons::icon(
                            if row.fork {
                                icons::git_fork()
                            } else {
                                icons::book()
                            },
                            20.,
                            palette.accent,
                        ))
                        .child(
                            text(row.full_name.to_string())
                                .min_w(px(0.))
                                .flex_1()
                                .overflow_hidden()
                                .truncate()
                                .text_size(palette.font(14.))
                                .font_weight(FontWeight::NORMAL),
                        )
                        .child(
                            text(if row.private { "Private" } else { "Public" })
                                .px(px(7.))
                                .h(px(18.))
                                .flex()
                                .items_center()
                                .rounded(px(9.))
                                .bg(palette.hover_strong)
                                .text_size(palette.font(10.5))
                                .text_color(palette.muted),
                        ),
                )
                .child(
                    text(if row.description.is_empty() {
                        "暂无描述".to_owned()
                    } else {
                        row.description.to_string()
                    })
                    .text_size(palette.font(12.))
                    .text_color(palette.muted),
                )
                .child(
                    view()
                        .flex()
                        .flex_col()
                        .gap(px(4.))
                        .child(address_row(
                            &palette,
                            "上游仓库",
                            upstream_url.clone().unwrap_or_else(|| "—".to_owned()),
                            upstream_url,
                        ))
                        .child(address_row(
                            &palette,
                            "本项目",
                            html_url.clone(),
                            Some(html_url.clone()),
                        )),
                ),
        )
        .child(
            scroll()
                .flex_1()
                .min_h(px(0.))
                .scrollbar(true)
                .p(px(16.))
                .flex()
                .flex_col()
                .gap(px(12.))
                .child(
                    view()
                        .flex()
                        .items_center()
                        .gap(px(7.))
                        .px(px(10.))
                        .py(px(8.))
                        .rounded(px(6.))
                        .text_color(palette.ink)
                        .text_size(palette.font(12.5))
                        .child(widgets::dot(status_color, 7.))
                        .child(text(status_text)),
                )
                .when_some(detail, |this, detail| {
                    this.child(
                        view()
                            .rounded(px(6.))
                            .border_1()
                            .border_color(palette.danger.opacity(0.35))
                            .bg(palette.danger.opacity(0.08))
                            .p(px(10.))
                            .text_size(palette.font(11.5))
                            .text_color(palette.ink)
                            .child(text(detail)),
                    )
                })
                .child(
                    view()
                        .flex()
                        .flex_col()
                        .child(widgets::info_row(
                            &palette,
                            "默认分支",
                            text(row.default_branch.to_string()),
                        ))
                        .child(widgets::info_row(
                            &palette,
                            "上游仓库",
                            text(
                                row.parent_full_name
                                    .as_ref()
                                    .map(|name| name.to_string())
                                    .unwrap_or_else(|| "—".to_owned()),
                            ),
                        ))
                        .child(widgets::info_row(
                            &palette,
                            "语言",
                            text(
                                row.language
                                    .as_ref()
                                    .map(|language| language.to_string())
                                    .unwrap_or_else(|| "—".to_owned()),
                            ),
                        ))
                        .child(widgets::info_row(
                            &palette,
                            "Stars",
                            text(row.stars.to_string()),
                        ))
                        .child(widgets::info_row(
                            &palette,
                            "最新提交",
                            text(
                                row.latest_commit_at
                                    .map_or_else(|| "—".to_owned(), format::absolute_time),
                            ),
                        )),
                )
                .when_some(row.homepage.clone(), |this, homepage| {
                    let url = homepage.to_string();
                    this.child(
                        text(
                            format::homepage_label(&homepage)
                                .unwrap_or_else(|| homepage.to_string()),
                        )
                        .text_size(palette.font(12.))
                        .text_color(palette.accent)
                        .cursor_pointer()
                        .on_press(move |_: &PressEvent| {
                            std::mem::drop(open_url(url.clone()));
                        }),
                    )
                }),
        )
        .child(
            view()
                .p(px(12.))
                .flex()
                .items_center()
                .gap(px(8.))
                .border_t_1()
                .border_color(palette.stroke)
                .child(
                    view().flex_1().min_w(px(0.)).child(
                        widgets::icon_text_button(
                            &palette,
                            widgets::Tone::Plain,
                            ("open-repo", Motion::Nudge(1.5, -1.5)),
                            icons::square_arrow_out_up_right(),
                            "打开",
                            false,
                            true,
                        )
                        .w_full()
                        .on_press(move |_: &PressEvent| {
                            std::mem::drop(open_url(html_url_click.clone()));
                        }),
                    ),
                )
                .child(
                    view().flex_1().min_w(px(0.)).child(
                        widgets::icon_text_button(
                            &palette,
                            widgets::Tone::Plain,
                            ("check-repo", Motion::Spin(-360.)),
                            icons::refresh_cw(),
                            "检查",
                            busy_check,
                            !actions_disabled,
                        )
                        .w_full()
                        .on_press(move |_: &PressEvent| {
                            check_store.mutate(|state| state.check_single(id));
                        }),
                    ),
                )
                .child(
                    view().flex_1().min_w(px(0.)).child(
                        widgets::icon_text_button(
                            &palette,
                            widgets::Tone::Accent,
                            ("sync-repo", Motion::Swing(-12.)),
                            icons::git_fork(),
                            "同步",
                            busy_sync,
                            !actions_disabled,
                        )
                        .w_full()
                        .on_press(move |_: &PressEvent| {
                            sync_store.mutate(|state| state.sync_single(id));
                        }),
                    ),
                ),
        )
}

fn address_row(palette: &Palette, label: &'static str, value: String, url: Option<String>) -> View {
    let value_color = if url.is_some() {
        palette.accent
    } else {
        palette.muted
    };
    let mut text_view = text(value)
        .flex_1()
        .min_w(px(0.))
        .overflow_hidden()
        .truncate()
        .text_size(palette.font(11.5))
        .text_color(value_color);
    if let Some(url) = url {
        text_view = text_view.cursor_pointer().on_press(move |_: &PressEvent| {
            std::mem::drop(open_url(url.clone()));
        });
    }
    view()
        .flex()
        .items_center()
        .gap(px(8.))
        .child(
            text(label.to_owned())
                .w(px(56.))
                .flex_shrink_0()
                .text_size(palette.font(11.5))
                .text_color(palette.muted),
        )
        .child(text_view)
}
