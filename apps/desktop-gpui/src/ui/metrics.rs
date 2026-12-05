use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::{
    app::ForkSyncApp,
    theme::{self, Palette},
    ui::widgets,
};

pub fn render(app: &ForkSyncApp, cx: &mut Context<ForkSyncApp>) -> AnyElement {
    let palette = Palette::current(cx);
    let forks = app.repos.iter().filter(|row| row.fork).count();
    let behind = app.counts.behind;
    let selected = app.sync_selected.len();
    div()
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
            app.repos.len().to_string(),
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
        .into_any_element()
}

/// Argus 的 vitals 卡带里的一列：圆点标签、display 字体大数字、下方说明。
fn metric(
    palette: &Palette,
    label: &str,
    value: String,
    hint: &str,
    color: Hsla,
    divided: bool,
) -> AnyElement {
    div()
        .flex_1()
        .min_w_0()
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
            div()
                .h(theme::font(12.) * 1.4)
                .flex()
                .items_center()
                .gap(px(6.))
                .text_size(theme::font(12.))
                .text_color(palette.muted)
                .child(widgets::dot(color, 6.))
                .child(label.to_owned()),
        )
        .child(
            div()
                .min_w_0()
                .overflow_hidden()
                .whitespace_nowrap()
                .font_family(theme::display())
                .text_size(theme::font(22.))
                .font_weight(FontWeight(330.))
                .line_height(relative(1.05))
                .text_color(palette.ink)
                .child(value),
        )
        .child(
            div()
                .min_w_0()
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .text_size(theme::font(12.))
                .text_color(palette.muted)
                .child(hint.to_owned()),
        )
        .into_any_element()
}
