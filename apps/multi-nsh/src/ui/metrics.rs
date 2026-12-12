//! The vitals strip: totals, forks, behind-upstream and selected, as
//! miuix cards.

use nsh_core::prelude::*;
use nsh_miuix::theme::semantic::SUCCESS;
use nsh_miuix::theme::semantic::{ON_SURFACE_VARIANT_SUMMARY, PRIMARY};
use nsh_miuix::*;

use crate::store::Store;
use crate::theme::Palette;

pub fn render(store: Store, _palette: Palette) -> impl IntoElement {
    let (repos, forks, behind, selected) = counts(&store);
    view()
        .flex_shrink_0()
        .my(px(12.))
        .flex()
        .gap(px(12.))
        .child(metric_box(metric(
            "仓库总数",
            repos,
            "已加载到本地的仓库",
            ON_SURFACE_VARIANT_SUMMARY,
        )))
        .child(metric_box(metric(
            "Fork 数",
            forks,
            "可检查与同步的 Fork",
            PRIMARY,
        )))
        .child(metric_box(metric(
            "落后上游",
            behind,
            "默认分支落后于上游",
            SUCCESS,
        )))
        .child(metric_box(metric(
            "已选 Fork",
            selected,
            "将参与批量同步",
            PRIMARY,
        )))
}

pub fn render_mobile(store: Store, _palette: Palette) -> impl IntoElement {
    let (repos, forks, behind, selected) = counts(&store);
    view()
        .mt(px(12.))
        .flex_shrink_0()
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(
            view()
                .flex()
                .gap(px(12.))
                .child(metric_box(metric_mobile(
                    "仓库总数",
                    repos,
                    ON_SURFACE_VARIANT_SUMMARY,
                )))
                .child(metric_box(metric_mobile("Fork 数", forks, PRIMARY))),
        )
        .child(
            view()
                .flex()
                .gap(px(12.))
                .child(metric_box(metric_mobile("落后上游", behind, SUCCESS)))
                .child(metric_box(metric_mobile("已选 Fork", selected, PRIMARY))),
        )
}

fn metric_box(content: impl IntoElement) -> impl IntoElement {
    view().flex_1().min_w(px(0.)).child(content)
}

fn counts(store: &Store) -> (usize, usize, usize, usize) {
    let state = store.state.borrow();
    (
        state.repos.len(),
        state.repos.iter().filter(|row| row.fork).count(),
        state.counts.behind,
        state.sync_selected.len(),
    )
}

fn metric(
    label: &'static str,
    value: usize,
    hint: &'static str,
    color: nsh_miuix::theme::Token<nsh_miuix::theme::kind::Color>,
) -> impl IntoElement {
    card().padded(true).child(
        view()
            .flex()
            .flex_col()
            .gap(px(2.))
            .min_w(px(0.))
            .child(
                view()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .child(
                        view()
                            .w(px(6.))
                            .h(px(6.))
                            .rounded_full()
                            .bg(theme().color(color)),
                    )
                    .child(
                        miuix_text()
                            .text_type(MiuixTextType::Footnote2)
                            .tone(MiuixTextTone::Secondary)
                            .child(label),
                    ),
            )
            .child(
                miuix_text()
                    .text_type(MiuixTextType::Title2)
                    .child(value.to_string()),
            )
            .child(
                miuix_text()
                    .text_type(MiuixTextType::Footnote2)
                    .tone(MiuixTextTone::Muted)
                    .child(hint),
            ),
    )
}

fn metric_mobile(
    label: &'static str,
    value: usize,
    color: nsh_miuix::theme::Token<nsh_miuix::theme::kind::Color>,
) -> impl IntoElement {
    card().padded(true).child(
        view()
            .flex_1()
            .min_w(px(0.))
            .flex()
            .flex_col()
            .gap(px(2.))
            .child(
                view()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .child(
                        view()
                            .w(px(6.))
                            .h(px(6.))
                            .rounded_full()
                            .bg(theme().color(color)),
                    )
                    .child(
                        miuix_text()
                            .text_type(MiuixTextType::Footnote2)
                            .tone(MiuixTextTone::Muted)
                            .child(label),
                    ),
            )
            .child(
                miuix_text()
                    .text_type(MiuixTextType::Title3)
                    .child(value.to_string()),
            ),
    )
}
