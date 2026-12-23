//! The repository details pane: widget surface, bracket-numbered sections,
//! hairline facts and fixed capsule actions.

use nsh_core::prelude::*;

use gfs_model::{StatusKind, format};

use crate::store::Store;
use crate::theme::{self, Palette};
use crate::ui::icons::{IconName, icon};
use crate::ui::widgets::{
    PillVariant, body_text, eyebrow, hairline, pill_button, red_dot, status_marker, tag,
};

pub fn render(store: Store, palette: Palette) -> impl IntoElement {
    let row = store.state.borrow().detail_repo().cloned();
    let Some(row) = row else {
        return empty_details(palette).into_element();
    };
    let status = store.state.borrow().status_of(row.id).cloned();
    let status_kind = status
        .as_ref()
        .map(|status| status.kind)
        .unwrap_or(StatusKind::Unknown);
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
    let mobile = store.mobile;
    let p = palette;
    let check_store = store.clone();
    let sync_store = store.clone();
    let html_url_click = html_url.clone();
    let status_marker_view: AnyElement =
        if mobile && matches!(status_kind, StatusKind::Behind | StatusKind::Problem) {
            red_dot(p, 7.).into_element()
        } else {
            status_marker(status_kind, p).into_element()
        };
    let header = view()
        .flex()
        .items_center()
        .gap(px(12.))
        .child(
            view()
                .w(px(44.))
                .h(px(44.))
                .flex_shrink_0()
                .rounded_full()
                .bg(p.tile2)
                .flex()
                .items_center()
                .justify_center()
                .child(icon(
                    if row.fork {
                        IconName::Fork
                    } else {
                        IconName::Repos
                    },
                    20.,
                    p.ink,
                )),
        )
        .child(
            view()
                .flex_1()
                .min_w(px(0.))
                .flex()
                .flex_col()
                .gap(px(3.))
                .when(p.detail_has_eyebrow(), |this| {
                    this.child(eyebrow("REPOSITORY", p))
                })
                .child(
                    text(row.full_name.to_string())
                        .w_full()
                        .overflow_hidden()
                        .truncate()
                        .font_family(if p.header_is_labeled() {
                            theme::DISPLAY
                        } else {
                            theme::SANS
                        })
                        .font_weight(p.weight(p.typography.detail_title_weight))
                        .text_size(p.font(p.typography.detail_title_size))
                        .line_height(px(p.font(p.typography.detail_title_size).0 * 1.2))
                        .text_color(p.ink)
                        .whitespace_nowrap(),
                ),
        )
        .child(tag(
            if row.private { "PRIVATE" } else { "PUBLIC" },
            p,
            row.private,
        ));
    let description = text(if row.description.is_empty() {
        "暂无描述".to_owned()
    } else {
        row.description.to_string()
    })
    .font_family(theme::SANS)
    .text_size(p.font(12.5))
    .line_height(px(p.font(12.5).0 * 1.55))
    .text_color(if row.description.is_empty() {
        p.faint
    } else {
        p.muted
    });

    let mut state_section = view()
        .flex()
        .flex_col()
        .gap(px(8.))
        .child(section_label(1, "同步状态", p))
        .child(
            view()
                .flex()
                .items_center()
                .gap(px(8.))
                .child(status_marker_view)
                .child(
                    text(status_text)
                        .font_family(theme::SANS)
                        .text_size(p.font(13.))
                        .text_color(p.ink),
                ),
        );
    if let Some(detail) = detail {
        state_section = state_section.child(
            view()
                .flex()
                .items_start()
                .gap(px(8.))
                .p(px(11.))
                .rounded(px(14.))
                .bg(p.tile2)
                .child(icon(IconName::Alert, 14., p.ink))
                .child(
                    text(detail)
                        .flex_1()
                        .font_family(theme::SANS)
                        .text_size(p.font(11.5))
                        .line_height(px(p.font(11.5).0 * 1.5))
                        .text_color(p.muted),
                ),
        );
    }

    let facts = view()
        .flex()
        .flex_col()
        .child(info_row("默认分支", row.default_branch.to_string(), p))
        .child(hairline(p))
        .child(info_row(
            "上游仓库",
            row.parent_full_name
                .as_ref()
                .map(|name| name.to_string())
                .unwrap_or_else(|| "—".to_owned()),
            p,
        ))
        .child(hairline(p))
        .child(info_row(
            "语言",
            row.language
                .as_ref()
                .map(|language| language.to_string())
                .unwrap_or_else(|| "—".to_owned()),
            p,
        ))
        .child(hairline(p))
        .child(info_row("Stars", row.stars.to_string(), p))
        .child(hairline(p))
        .child(info_row(
            "最新提交",
            row.latest_commit_at
                .map_or_else(|| "—".to_owned(), format::absolute_time),
            p,
        ));
    let addresses = view()
        .flex()
        .flex_col()
        .gap(px(2.))
        .child(address_row(
            "上游",
            upstream_url.clone().unwrap_or_else(|| "—".to_owned()),
            upstream_url,
            p,
        ))
        .child(address_row(
            "本项目",
            html_url.clone(),
            Some(html_url.clone()),
            p,
        ));
    let mut body = view()
        .flex()
        .flex_col()
        .gap(px(14.))
        .p(px(if mobile { 16. } else { 18. }))
        .child(header)
        .child(description)
        .child(state_section)
        .child(hairline(p))
        .child(
            view()
                .flex()
                .flex_col()
                .gap(px(8.))
                .child(section_label(2, "仓库信息", p))
                .child(facts),
        );
    if let Some(homepage) = row.homepage.clone() {
        let url = homepage.to_string();
        body = body.child(
            view()
                .flex()
                .items_center()
                .gap(px(6.))
                .cursor_pointer()
                .on_press(move |_: &PressEvent| {
                    std::mem::drop(open_url(url.clone()));
                })
                .child(icon(IconName::External, 14., p.ink))
                .child(
                    text(format::homepage_label(&homepage).unwrap_or_else(|| homepage.to_string()))
                        .font_family(theme::SANS)
                        .text_size(p.font(12.))
                        .text_color(p.ink)
                        .underline(),
                ),
        );
    }
    body = body.child(addresses);
    view()
        .size_full()
        .rounded(px(p.shape.panel_radius))
        .overflow_hidden()
        .bg(p.tile)
        .border(px(1.))
        .border_color(p.rule)
        .flex()
        .flex_col()
        .child(scroll().flex_1().scrollbar(true).child(body))
        .child(hairline(p))
        .child(
            view()
                .flex_shrink_0()
                .p(px(if mobile { 12. } else { 14. }))
                .flex()
                .items_center()
                .gap(px(8.))
                .child(view().flex_1().min_w(px(0.)).child(pill_button(
                    "打开",
                    PillVariant::Secondary,
                    mobile,
                    false,
                    false,
                    p,
                    move || {
                        std::mem::drop(open_url(html_url_click.clone()));
                    },
                )))
                .child(view().flex_1().min_w(px(0.)).child(pill_button(
                    "检查",
                    PillVariant::Secondary,
                    mobile,
                    actions_disabled,
                    busy_check,
                    p,
                    move || check_store.mutate(|state| state.check_single(id)),
                )))
                .child(view().flex_1().min_w(px(0.)).child(pill_button(
                    "同步",
                    PillVariant::Primary,
                    mobile,
                    actions_disabled,
                    busy_sync,
                    p,
                    move || sync_store.mutate(|state| state.sync_single(id)),
                ))),
        )
        .into_element()
}

fn empty_details(p: Palette) -> impl IntoElement {
    view()
        .size_full()
        .rounded(px(p.shape.panel_radius))
        .bg(p.tile)
        .border(px(1.))
        .border_color(p.rule)
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(10.))
        .p(px(24.))
        .child(
            view()
                .w(px(46.))
                .h(px(46.))
                .rounded_full()
                .bg(p.tile2)
                .flex()
                .items_center()
                .justify_center()
                .child(icon(IconName::Repos, 20., p.muted)),
        )
        .child(
            text("选择仓库")
                .font_family(theme::DISPLAY)
                .font_weight(FontWeight::LIGHT)
                .text_size(p.font(20.))
                .text_color(p.ink),
        )
        .child(body_text(
            "单击列表中的仓库查看详细信息、上游状态与操作。",
            11.5,
            p.muted,
            p,
        ))
}

fn section_label(number: usize, title: &'static str, p: Palette) -> impl IntoElement {
    view()
        .flex()
        .items_center()
        .gap(px(7.))
        .child(
            text(format!("( {number} )"))
                .font_family(theme::MONO)
                .text_size(p.font(10.))
                .letter_spacing(px(0.6))
                .text_color(p.faint),
        )
        .child(
            text(title)
                .font_family(theme::SANS)
                .text_size(p.font(12.))
                .text_color(p.muted),
        )
}

fn info_row(label: &'static str, value: String, p: Palette) -> impl IntoElement {
    view()
        .h(px(34.))
        .flex()
        .items_center()
        .gap(px(8.))
        .child(
            view().w(px(70.)).flex_shrink_0().child(
                text(label)
                    .font_family(theme::SANS)
                    .text_size(p.font(11.))
                    .text_color(p.faint),
            ),
        )
        .child(
            text(value)
                .flex_1()
                .min_w(px(0.))
                .truncate()
                .font_family(theme::SANS)
                .text_size(p.font(12.))
                .text_color(p.ink)
                .whitespace_nowrap(),
        )
}

fn address_row(
    label: &'static str,
    value: String,
    url: Option<String>,
    p: Palette,
) -> impl IntoElement {
    let mut row = view().flex().items_center().gap(px(8.)).h(px(28.)).child(
        view().w(px(42.)).flex_shrink_0().child(
            text(label)
                .font_family(theme::SANS)
                .text_size(p.font(10.5))
                .text_color(p.faint),
        ),
    );
    if let Some(url) = url {
        row = row
            .cursor_pointer()
            .on_press(move |_: &PressEvent| {
                std::mem::drop(open_url(url.clone()));
            })
            .child(
                text(value)
                    .flex_1()
                    .min_w(px(0.))
                    .overflow_hidden()
                    .truncate()
                    .font_family(theme::MONO)
                    .text_size(p.font(10.5))
                    .text_color(p.muted)
                    .whitespace_nowrap(),
            )
            .child(icon(IconName::External, 12., p.faint));
    } else {
        row = row.child(
            text(value)
                .flex_1()
                .min_w(px(0.))
                .overflow_hidden()
                .truncate()
                .font_family(theme::MONO)
                .text_size(p.font(10.5))
                .text_color(p.faint)
                .whitespace_nowrap(),
        );
    }
    row
}
