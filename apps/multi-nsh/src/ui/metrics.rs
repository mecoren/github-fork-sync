//! The 78px vitals strip: totals, forks, behind-upstream and selected.

use nsh_core::prelude::*;

use crate::store::Store;
use crate::theme::{self, Palette};
use crate::ui::widgets;

pub fn render(store: Store, palette: Palette) -> View {
    let (repos, forks, behind, selected) = {
        let state = store.state.borrow();
        (
            state.repos.len(),
            state.repos.iter().filter(|row| row.fork).count(),
            state.counts.behind,
            state.sync_selected.len(),
        )
    };
    view()
        .h(px(theme::METRICS_HEIGHT))
        .flex_shrink_0()
        .my(px(12.))
        .flex()
        .overflow_hidden()
        .rounded(px(theme::CARD_RADIUS))
        .border_1()
        .border_color(palette.stroke)
        .bg(palette.surface)
        .child(metric(
            &palette,
            "仓库总数",
            repos.to_string(),
            "已加载到本地的仓库",
            palette.ink,
            false,
        ))
        .child(metric(
            &palette,
            "Fork 数",
            forks.to_string(),
            "可检查与同步的 Fork",
            palette.accent,
            true,
        ))
        .child(metric(
            &palette,
            "落后上游",
            behind.to_string(),
            "默认分支落后于上游",
            palette.warning,
            true,
        ))
        .child(metric(
            &palette,
            "已选 Fork",
            selected.to_string(),
            "将参与批量同步",
            palette.accent,
            true,
        ))
}

/// The phone vitals: the same four numbers in a 2x2 card, without the
/// long hints that do not fit a narrow screen.
pub fn render_mobile(store: Store, palette: Palette) -> View {
    let (repos, forks, behind, selected) = {
        let state = store.state.borrow();
        (
            state.repos.len(),
            state.repos.iter().filter(|row| row.fork).count(),
            state.counts.behind,
            state.sync_selected.len(),
        )
    };
    view()
        .mt(px(12.))
        .flex_shrink_0()
        .flex()
        .flex_col()
        .rounded(px(theme::CARD_RADIUS))
        .border_1()
        .border_color(palette.stroke)
        .bg(palette.surface)
        .child(
            view()
                .flex()
                .child(mobile_metric(
                    &palette,
                    "仓库总数",
                    repos.to_string(),
                    palette.ink,
                    false,
                ))
                .child(mobile_metric(
                    &palette,
                    "Fork 数",
                    forks.to_string(),
                    palette.accent,
                    true,
                )),
        )
        .child(view().h(px(1.)).bg(palette.stroke))
        .child(
            view()
                .flex()
                .child(mobile_metric(
                    &palette,
                    "落后上游",
                    behind.to_string(),
                    palette.warning,
                    false,
                ))
                .child(mobile_metric(
                    &palette,
                    "已选 Fork",
                    selected.to_string(),
                    palette.accent,
                    true,
                )),
        )
}

fn mobile_metric(
    palette: &Palette,
    label: &str,
    value: String,
    color: Hsla,
    divided: bool,
) -> View {
    view()
        .flex_1()
        .min_w(px(0.))
        .h(px(54.))
        .flex()
        .flex_col()
        .justify_center()
        .gap(px(2.))
        .px(px(12.))
        .when(divided, |this| {
            this.border_l_1().border_color(palette.stroke)
        })
        .child(
            view()
                .flex()
                .items_center()
                .gap(px(6.))
                .text_size(palette.font(11.))
                .text_color(palette.muted)
                .child(widgets::dot(color, 6.))
                .child(text(label.to_owned())),
        )
        .child(
            text(value)
                .min_w(px(0.))
                .overflow_hidden()
                .whitespace_nowrap()
                .font_family(theme::DISPLAY)
                .text_size(palette.font(20.))
                .font_weight(FontWeight(330))
                .line_height(px(palette.font(20.).0 * 1.05))
                .text_color(palette.ink),
        )
}

fn metric(
    palette: &Palette,
    label: &str,
    value: String,
    hint: &str,
    color: Hsla,
    divided: bool,
) -> View {
    view()
        .flex_1()
        .min_w(px(0.))
        .h_full()
        .flex()
        .flex_col()
        .justify_center()
        .gap(px(3.))
        .px(px(12.))
        .when(divided, |this| {
            this.border_l_1().border_color(palette.stroke)
        })
        .child(
            view()
                .h(px(palette.font(12.).0 * 1.4))
                .flex()
                .items_center()
                .gap(px(6.))
                .text_size(palette.font(12.))
                .text_color(palette.muted)
                .child(widgets::dot(color, 6.))
                .child(text(label.to_owned())),
        )
        .child(
            text(value)
                .min_w(px(0.))
                .overflow_hidden()
                .whitespace_nowrap()
                .font_family(theme::DISPLAY)
                .text_size(palette.font(22.))
                .font_weight(FontWeight(330))
                .line_height(px(palette.font(22.).0 * 1.05))
                .text_color(palette.ink),
        )
        .child(
            text(hint.to_owned())
                .min_w(px(0.))
                .overflow_hidden()
                .truncate()
                .text_size(palette.font(12.))
                .text_color(palette.muted),
        )
}
