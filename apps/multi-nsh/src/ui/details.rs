//! The right-hand repository details: header, scrollable facts and
//! actions, built with miuix text, cards, badges and buttons.

use nsh_core::prelude::*;
use nsh_miuix::theme::semantic::{ERROR_CONTAINER, ON_SURFACE, PRIMARY, SURFACE_VARIANT};
use nsh_miuix::*;

use gfs_model::{StatusKind, format};

use crate::store::Store;
use crate::theme::Palette;

pub fn render(store: Store, palette: Palette) -> impl IntoElement {
    let row = store.state.borrow().detail_repo().cloned();
    let Some(row) = row else {
        return view()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(8.))
            .child(
                miuix_text()
                    .text_type(MiuixTextType::Subtitle)
                    .child("选择仓库"),
            )
            .child(
                miuix_text()
                    .tone(MiuixTextTone::Secondary)
                    .child("单击列表中的仓库查看详细信息、上游状态与操作。"),
            )
            .into_element();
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
    let header = view()
        .flex()
        .items_center()
        .gap(px(8.))
        .child(
            view()
                .text_color(theme().color(PRIMARY))
                .child(icon().name(IconName::Book)),
        )
        .child(
            view().flex_1().min_w(px(0.)).child(
                miuix_text()
                    .text_type(MiuixTextType::Subtitle)
                    .child(row.full_name.to_string()),
            ),
        )
        .child(
            badge()
                .variant(BadgeVariant::Secondary)
                .text(if row.private { "Private" } else { "Public" }),
        );
    let addresses = view()
        .flex()
        .flex_col()
        .gap(px(4.))
        .child(address_row(
            "上游仓库",
            upstream_url.clone().unwrap_or_else(|| "—".to_owned()),
            upstream_url,
        ))
        .child(address_row(
            "本项目",
            html_url.clone(),
            Some(html_url.clone()),
        ));
    let facts = view()
        .flex()
        .flex_col()
        .child(info_row("默认分支", row.default_branch.to_string()))
        .child(info_row(
            "上游仓库",
            row.parent_full_name
                .as_ref()
                .map(|name| name.to_string())
                .unwrap_or_else(|| "—".to_owned()),
        ))
        .child(info_row(
            "语言",
            row.language
                .as_ref()
                .map(|language| language.to_string())
                .unwrap_or_else(|| "—".to_owned()),
        ))
        .child(info_row("Stars", row.stars.to_string()))
        .child(info_row(
            "最新提交",
            row.latest_commit_at
                .map_or_else(|| "—".to_owned(), format::absolute_time),
        ));
    let status_row = view()
        .flex()
        .items_center()
        .gap(px(7.))
        .child(view().w(px(7.)).h(px(7.)).rounded_full().bg(status_color))
        .child(miuix_text().child(status_text));
    let mut body =
        view()
            .flex()
            .flex_col()
            .gap(px(12.))
            .p(px(16.))
            .child(header)
            .child(miuix_text().tone(MiuixTextTone::Secondary).child(
                if row.description.is_empty() {
                    "暂无描述".to_owned()
                } else {
                    row.description.to_string()
                },
            ))
            .child(addresses)
            .child(horizontal_divider().inset(0.))
            .child(status_row);
    if let Some(detail) = detail {
        body = body.child(
            view()
                .rounded(px(10.))
                .p(px(10.))
                .bg(theme().color(ERROR_CONTAINER))
                .child(
                    miuix_text()
                        .text_type(MiuixTextType::Footnote1)
                        .child(detail),
                ),
        );
    }
    body = body.child(facts);
    if let Some(homepage) = row.homepage.clone() {
        let url = homepage.to_string();
        body = body.child(
            text(format::homepage_label(&homepage).unwrap_or_else(|| homepage.to_string()))
                .text_color(theme().color(PRIMARY))
                .cursor_pointer()
                .on_press(move |_: &PressEvent| {
                    std::mem::drop(open_url(url.clone()));
                }),
        );
    }
    view()
        .size_full()
        .rounded(px(16.))
        .overflow_hidden()
        .bg(theme().color(SURFACE_VARIANT))
        .child(
            view()
                .size_full()
                .flex()
                .flex_col()
                .child(scroll_area().mode(ScrollbarMode::Always).child(body))
                .child(horizontal_divider().inset(0.))
                .child(
                    view()
                        .flex_shrink_0()
                        .p(px(12.))
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .child(
                            view().flex_1().min_w(px(0.)).child(
                                button()
                                    .variant(ButtonVariant::Default)
                                    .on_press(move || {
                                        std::mem::drop(open_url(html_url_click.clone()));
                                    })
                                    .child("打开"),
                            ),
                        )
                        .child(
                            view().flex_1().min_w(px(0.)).child(
                                button()
                                    .variant(ButtonVariant::Default)
                                    .disabled(actions_disabled)
                                    .loading(busy_check)
                                    .on_press(move || {
                                        check_store.mutate(|state| state.check_single(id))
                                    })
                                    .child("检查"),
                            ),
                        )
                        .child(
                            view().flex_1().min_w(px(0.)).child(
                                button()
                                    .variant(ButtonVariant::Primary)
                                    .disabled(actions_disabled)
                                    .loading(busy_sync)
                                    .on_press(move || {
                                        sync_store.mutate(|state| state.sync_single(id))
                                    })
                                    .child("同步"),
                            ),
                        ),
                ),
        )
        .into_element()
}

fn address_row(label: &'static str, value: String, url: Option<String>) -> impl IntoElement {
    let mut value_view = text(value)
        .flex_1()
        .min_w(px(0.))
        .overflow_hidden()
        .truncate()
        .text_size(px(12.))
        .text_color(theme().color(ON_SURFACE));
    if let Some(url) = url {
        value_view = value_view
            .text_color(theme().color(PRIMARY))
            .cursor_pointer()
            .on_press(move |_: &PressEvent| {
                std::mem::drop(open_url(url.clone()));
            });
    }
    view()
        .flex()
        .items_center()
        .gap(px(8.))
        .child(
            miuix_text()
                .text_type(MiuixTextType::Footnote2)
                .tone(MiuixTextTone::Muted)
                .child(label),
        )
        .child(value_view)
}

fn info_row(label: &'static str, value: String) -> impl IntoElement {
    view()
        .h(px(32.))
        .flex()
        .items_center()
        .gap(px(8.))
        .child(
            view().w(px(72.)).flex_shrink_0().child(
                miuix_text()
                    .text_type(MiuixTextType::Footnote2)
                    .tone(MiuixTextTone::Muted)
                    .child(label),
            ),
        )
        .child(miuix_text().text_type(MiuixTextType::Body2).child(value))
}
