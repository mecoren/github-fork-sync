//! 指标带：仓库总数、Fork 数、落后上游、已选 Fork。

use rune::{El, col, row, text};

use crate::{
    app::ForkSyncApp,
    theme::{self, TextStyles},
    ui::widgets,
};

pub fn render(app: &ForkSyncApp, styles: &TextStyles) -> El {
    let p = styles.state.palette;
    let repos = app.state.repos.len();
    let forks = app.state.repos.iter().filter(|row| row.fork).count();
    let behind = app.state.counts.behind;
    let selected = app.state.sync_selected.len();
    row()
        .h(theme::METRICS_HEIGHT)
        .w_full()
        .my(12.)
        .clip_soft(theme::CARD_RADIUS)
        .radius(theme::CARD_RADIUS)
        .border(1., p.stroke)
        .fill(p.surface)
        .child(metric(
            styles,
            "仓库总数",
            repos.to_string(),
            "已加载到本地的仓库",
            p.ink,
            false,
        ))
        .child(metric(
            styles,
            "Fork 数",
            forks.to_string(),
            "可检查与同步的 Fork",
            p.accent,
            true,
        ))
        .child(metric(
            styles,
            "落后上游",
            behind.to_string(),
            "默认分支落后于上游",
            p.warning,
            true,
        ))
        .child(metric(
            styles,
            "已选 Fork",
            selected.to_string(),
            "将参与批量同步",
            p.accent,
            true,
        ))
}

fn metric(
    styles: &TextStyles,
    label: &str,
    value: String,
    hint: &str,
    color: rune::Color,
    divided: bool,
) -> El {
    let p = styles.state.palette;
    let mut cell = col()
        .grow(1.)
        .min_w(0.)
        .h_full()
        .justify_center()
        .gap(3.)
        .px(12.);
    if divided {
        cell = cell.border_sides([0., 0., 0., 1.], p.stroke);
    }
    cell.child(
        row()
            .h(styles.state.font(12.) * 1.4)
            .center_y()
            .gap(6.)
            .child(widgets::dot(color, 6.))
            .child(
                text(label.to_owned())
                    .font(styles.plain(12.))
                    .color(p.muted),
            ),
    )
    .child(
        text(value)
            .font(styles.display_weight(22., 330.))
            .color(p.ink)
            .truncate(),
    )
    .child(
        text(hint.to_owned())
            .font(styles.plain(12.))
            .color(p.muted)
            .truncate(),
    )
}
