//! 指标带：26pt 内容卡片内嵌四块 16pt 同心 tile，数字为半粗等宽墨色；
//! 标签前的状态点沿用 GPUI 的语义色（总数 ink-3、Fork ink-2、落后 warning、已选 accent）。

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
    let tiles = widgets::card(
        row().h(theme::METRICS_HEIGHT).w_full().padding(10.).gap(8.),
        &p,
    );
    tiles
        .child(metric(
            styles,
            "仓库总数",
            repos.to_string(),
            "已加载到本地的仓库",
            p.faint,
        ))
        .child(metric(
            styles,
            "Fork 数",
            forks.to_string(),
            "可检查与同步的 Fork",
            p.muted,
        ))
        .child(metric(
            styles,
            "落后上游",
            behind.to_string(),
            "默认分支落后于上游",
            p.warning,
        ))
        .child(metric(
            styles,
            "已选 Fork",
            selected.to_string(),
            "将参与批量同步",
            p.accent,
        ))
}

fn metric(styles: &TextStyles, label: &str, value: String, hint: &str, color: rune::Color) -> El {
    let p = styles.state.palette;
    col()
        .grow(1.)
        .min_w(0.)
        .h_full()
        .justify_center()
        .gap(1.)
        .px(14.)
        .radius(theme::TILE_RADIUS_LG)
        .continuous_corners()
        .fill(p.tile)
        .child(
            row()
                .center_y()
                .gap(6.)
                .child(widgets::dot(color, 6.))
                .child(
                    text(label.to_owned())
                        .font(styles.medium(12.))
                        .color(p.muted)
                        .truncate(),
                ),
        )
        .child(text(value).font(styles.hero(28.)).color(p.ink).truncate())
        .child(
            text(hint.to_owned())
                .font(styles.plain(12.))
                .color(p.faint)
                .truncate(),
        )
}
