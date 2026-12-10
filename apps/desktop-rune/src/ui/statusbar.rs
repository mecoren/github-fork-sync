//! 状态栏：Token、仓库计数、检查/同步进度与并发。

use rune::{El, el, row, text};

use crate::{app::ForkSyncApp, theme::TextStyles, ui::widgets};

pub fn render(app: &ForkSyncApp, styles: &TextStyles) -> El {
    let p = styles.state.palette;
    let token = app.active_token_name();
    let repos = app.state.repos.len();
    let forks = app.state.repos.iter().filter(|row| row.fork).count();
    let selected = app.state.sync_selected.len();
    let concurrency = app.state.settings.value.concurrency;
    let mut bar = row()
        .h(gfs_state::layout::status_bar_height(
            app.state.settings.value.font_scale,
        ))
        .w_full()
        .px(16.)
        .pt(6.)
        .pb(8.)
        .gap(12.)
        .center_y()
        .child(widgets::dot(
            if token.is_some() { p.success } else { p.faint },
            6.,
        ))
        .child(
            text(token.unwrap_or("未选择 Token").to_owned())
                .font(styles.plain(12.))
                .color(p.faint),
        )
        .child(text("·").font(styles.plain(12.)).color(p.faint))
        .child(
            text(format!("{} 个仓库 / {} 个 Fork", repos, forks))
                .font(styles.plain(12.))
                .color(p.faint),
        )
        .child(el().grow(1.));
    if let Some((phase, done, total)) = app.state.progress {
        let share = if total == 0 {
            0.
        } else {
            done as f32 / total as f32
        };
        let phase_label = match phase {
            gfs_runtime::Phase::Check => "检查中",
            gfs_runtime::Phase::Sync => "同步中",
        };
        let progress_text = match phase {
            gfs_runtime::Phase::Check => format!("检查 {done}/{total}"),
            gfs_runtime::Phase::Sync => format!("同步 {done}/{total}"),
        };
        bar = bar
            .child(widgets::loading_spinner(
                "statusbar-progress",
                12.,
                p.accent,
            ))
            .child(
                text(format!("{progress_text} {phase_label}"))
                    .font(styles.plain(12.))
                    .color(p.faint),
            )
            .child(
                el().w(120.)
                    .h(3.)
                    .radius(1.5)
                    .fill(p.stroke)
                    .child(el().h_full().w(120. * share).radius(1.5).fill(p.accent)),
            );
    }
    bar.child(
        text(format!("已选 {} · {} 并发", selected, concurrency))
            .font(styles.plain(12.))
            .color(p.faint),
    )
}
