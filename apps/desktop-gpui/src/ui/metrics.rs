use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use gfs_session::Metrics;

use crate::{
    app::ForkSyncApp,
    skin::{MetricLayout, NumberStyle},
    theme::{self, Palette},
    ui::{dot_matrix, widgets},
};

pub fn render(app: &ForkSyncApp, cx: &mut Context<ForkSyncApp>) -> AnyElement {
    let palette = Palette::current(cx);
    let metrics = app.metrics();
    if palette.motif.metric_layout == MetricLayout::WidgetTiles {
        return widget_tiles(app, &palette, metrics);
    }
    if palette.glass_effect {
        return apple_metrics(&palette, metrics);
    }
    div()
        .h(px(palette.shape.metrics_height))
        .flex_shrink_0()
        .my(px(14.))
        .flex()
        .overflow_hidden()
        .rounded(px(palette.shape.panel_radius))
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

/// Apple 指标带：26pt 内容卡片内嵌四块 16pt 同心 tile，数字为 28 Semibold 等宽墨色。
fn apple_metrics(palette: &Palette, metrics: Metrics) -> AnyElement {
    let card = palette.card(
        div()
            .h(px(palette.shape.metrics_height))
            .flex_shrink_0()
            .my(px(14.))
            .flex()
            .p(px(10.))
            .gap(px(8.)),
    );
    card.child(apple_metric(
        palette,
        "仓库总数",
        metrics.repos.to_string(),
        "已加载到本地的仓库",
        palette.ink3,
    ))
    .child(apple_metric(
        palette,
        "Fork 数",
        metrics.forks.to_string(),
        "可检查与同步的 Fork",
        palette.ink2,
    ))
    .child(apple_metric(
        palette,
        "落后上游",
        metrics.behind.to_string(),
        "默认分支落后于上游",
        palette.warn,
    ))
    .child(apple_metric(
        palette,
        "已选 Fork",
        metrics.selected.to_string(),
        "将参与批量同步",
        palette.accent_ink,
    ))
    .into_any_element()
}

/// 指标卡片内的同心 tile：tile 底、label 前的语义点、28 Semibold 大数字与说明。
fn apple_metric(
    palette: &Palette,
    label: &str,
    value: String,
    hint: &str,
    color: Hsla,
) -> AnyElement {
    div()
        .flex_1()
        .min_w_0()
        .h_full()
        .flex()
        .flex_col()
        .justify_center()
        .gap(px(3.))
        .px(px(14.))
        .rounded(px(palette.tile_radius_lg()))
        .bg(palette.surface2)
        .child(
            div()
                .h(theme::font(12.) * 1.4)
                .flex()
                .items_center()
                .gap(px(6.))
                .text_size(theme::font(12.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(palette.ink2)
                .child(widgets::dot(color, 6.))
                .child(label.to_owned()),
        )
        .child(
            div()
                .min_w_0()
                .overflow_hidden()
                .whitespace_nowrap()
                .font_family(theme::display())
                .text_size(theme::font(28.))
                .font_weight(FontWeight::SEMIBOLD)
                .line_height(relative(1.1))
                .text_color(palette.ink)
                .child(value),
        )
        .child(
            div()
                .min_w(px(0.))
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .text_size(theme::font(12.))
                .text_color(palette.ink3)
                .child(hint.to_owned()),
        )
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

/// 单色皮肤的指标区：四块独立 26px widget，一块反白主读数，四个数字统一采用点阵字模。
///
/// 全屏只允许这一块反白；红色只给反白块的数据信号点，没有可见数据时由空态红点承担。
fn widget_tiles(app: &ForkSyncApp, palette: &Palette, metrics: Metrics) -> AnyElement {
    let behind = metrics.behind.to_string();
    let selected = metrics.selected.to_string();
    let repos = metrics.repos.to_string();
    let forks = metrics.forks.to_string();
    let matrix = palette.motif.number_style == NumberStyle::DotMatrix;
    let pitch = if matrix {
        matrix_pitch(&[
            behind.as_str(),
            selected.as_str(),
            repos.as_str(),
            forks.as_str(),
        ])
    } else {
        None
    };
    let live = metrics.repos > 0 && app.counts.get(app.filter) > 0;
    div()
        .h(px(palette.shape.metrics_height))
        .flex_shrink_0()
        .my(px(14.))
        .flex()
        .gap(px(10.))
        .child(metric_widget(
            palette,
            "落后上游",
            "BEHIND",
            &behind,
            "默认分支落后于上游",
            true,
            pitch,
            live,
        ))
        .child(metric_widget(
            palette,
            "已选 Fork",
            "SELECTED",
            &selected,
            "将参与批量同步",
            false,
            pitch,
            false,
        ))
        .child(metric_widget(
            palette,
            "仓库总数",
            "TOTAL",
            &repos,
            "已加载到本地的仓库",
            false,
            pitch,
            false,
        ))
        .child(metric_widget(
            palette,
            "Fork 数",
            "FORKS",
            &forks,
            "可检查与同步的 Fork",
            false,
            pitch,
            false,
        ))
        .into_any_element()
}

fn matrix_pitch(values: &[&str]) -> Option<(f32, f32)> {
    if !values.iter().all(|value| dot_matrix::supports(value)) {
        return None;
    }
    let longest = values
        .iter()
        .map(|value| value.chars().count())
        .max()
        .unwrap_or(0);
    if longest <= 5 {
        Some((4., 1.5))
    } else if longest == 6 {
        Some((3.5, 1.2))
    } else {
        None
    }
}

#[allow(clippy::too_many_arguments)]
fn metric_widget(
    palette: &Palette,
    label: &str,
    eyebrow: &str,
    value: &str,
    hint: &str,
    inverted: bool,
    pitch: Option<(f32, f32)>,
    live: bool,
) -> AnyElement {
    let bg = if inverted {
        palette.paper
    } else {
        palette.surface1
    };
    let fg = if inverted {
        palette.on_paper
    } else {
        palette.ink
    };
    let muted = if inverted {
        palette.on_paper.opacity(0.78)
    } else {
        palette.ink2
    };
    let faint = if inverted {
        palette.on_paper.opacity(0.55)
    } else {
        palette.ink3
    };
    let hint_color = if inverted {
        palette.on_paper.opacity(0.62)
    } else {
        palette.ink3
    };
    let dot_off = if inverted {
        palette.paper_dot_off
    } else {
        palette.dot_off
    };
    let number = pitch
        .and_then(|(dot, gap)| dot_matrix::dot_number(value, dot, gap, fg, dot_off))
        .unwrap_or_else(|| {
            div()
                .min_w_0()
                .overflow_hidden()
                .whitespace_nowrap()
                .font_family(theme::display())
                .text_size(theme::font(24.))
                .font_weight(FontWeight::NORMAL)
                .line_height(relative(1.1))
                .text_color(fg)
                .child(value.to_owned())
                .into_any_element()
        });
    let top = div()
        .flex()
        .items_center()
        .gap(px(6.))
        .child(
            div()
                .text_size(theme::font(12.))
                .text_color(muted)
                .whitespace_nowrap()
                .child(label.to_owned()),
        )
        .child(div().flex_1())
        .child(
            div()
                .font_family(theme::mono())
                .text_size(theme::font(9.))
                .text_color(faint)
                .whitespace_nowrap()
                .child(eyebrow.to_owned()),
        )
        .when(live, |this| this.child(widgets::dot(palette.red, 6.)));
    div()
        .flex_1()
        .min_w_0()
        .h_full()
        .flex()
        .flex_col()
        .justify_between()
        .p(px(16.))
        .rounded(px(palette.shape.panel_radius))
        .bg(bg)
        .child(top)
        .child(number)
        .child(
            div()
                .min_w_0()
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .text_size(theme::font(11.))
                .text_color(hint_color)
                .child(hint.to_owned()),
        )
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::matrix_pitch;

    #[test]
    fn dot_matrix_pitch_steps_down_for_long_counts() {
        assert_eq!(matrix_pitch(&["119", "3"]), Some((4., 1.5)));
        assert_eq!(matrix_pitch(&["123456", "3"]), Some((3.5, 1.2)));
        assert_eq!(matrix_pitch(&["1234567", "3"]), None);
        assert_eq!(matrix_pitch(&["1,200", "3"]), None);
    }
}
