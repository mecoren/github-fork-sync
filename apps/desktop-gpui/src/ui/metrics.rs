use gpui_kit::*;

use crate::{
    app::ForkSyncApp,
    theme::{self, Palette},
    ui::widgets,
};

pub fn render(app: &ForkSyncApp, cx: &mut Context<ForkSyncApp>) -> AnyElement {
    let palette = Palette::current(cx);
    let metrics = app.metrics();
    div()
        .h(px(theme::METRICS_HEIGHT))
        .flex_shrink_0()
        .my(px(14.))
        .flex()
        .overflow_hidden()
        .rounded(px(theme::PANEL_RADIUS))
        .border_1()
        .border_color(palette.hairline)
        .bg(palette.surface1)
        .child(metric(
            &palette,
            "仓库总数",
            metrics.repos.to_string(),
            "已加载到本地的仓库",
            palette.ink3,
        ))
        .child(metric(
            &palette,
            "Fork 数",
            metrics.forks.to_string(),
            "可检查与同步的 Fork",
            palette.ink2,
        ))
        .child(metric(
            &palette,
            "落后上游",
            metrics.behind.to_string(),
            "默认分支落后于上游",
            palette.warn,
        ))
        .child(metric(
            &palette,
            "已选 Fork",
            metrics.selected.to_string(),
            "将参与批量同步",
            palette.accent_ink,
        ))
        .into_any_element()
}

/// 数据面板里的一列：状态点 + 指标名、表格数字大数字、下方说明。
fn metric(palette: &Palette, label: &str, value: String, hint: &str, color: Hsla) -> AnyElement {
    div()
        .flex_1()
        .min_w_0()
        .h_full()
        .flex()
        .flex_col()
        .justify_center()
        .gap(px(2.))
        .px(px(16.))
        .child(
            div()
                .h(theme::font(12.) * 1.4)
                .flex()
                .items_center()
                .gap(px(6.))
                .text_size(theme::font(12.))
                .text_color(palette.ink3)
                .child(widgets::dot(color, 6.))
                .child(label.to_owned()),
        )
        .child(
            div()
                .min_w_0()
                .overflow_hidden()
                .whitespace_nowrap()
                .font_family(theme::display())
                .text_size(theme::font(24.))
                .font_weight(theme::TITLE_WEIGHT)
                .line_height(relative(1.1))
                .text_color(palette.ink)
                .child(value),
        )
        .child(
            div()
                .min_w_0()
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .text_size(theme::font(11.5))
                .text_color(palette.ink3)
                .child(hint.to_owned()),
        )
        .into_any_element()
}
