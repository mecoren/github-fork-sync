//! The 12px status line below the pages: token, repository counts, the
//! current check/sync progress and the selection/concurrency summary.

use nsh_core::prelude::*;

use crate::store::Store;
use crate::theme::Palette;
use crate::ui::widgets;

pub fn render(store: Store, palette: Palette) -> View {
    let (token, repos, forks, selected, concurrency, progress) = {
        let state = store.state.borrow();
        (
            state.active_token_name().map(ToOwned::to_owned),
            state.repos.len(),
            state.repos.iter().filter(|row| row.fork).count(),
            state.sync_selected.len(),
            state.settings.value.concurrency,
            state.progress,
        )
    };
    let mut bar = view()
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(12.))
        .px(px(16.))
        .pt(px(6.))
        .pb(px(8.))
        .text_size(palette.font(12.))
        .text_color(palette.faint)
        .child(widgets::dot(
            if token.is_some() {
                palette.success
            } else {
                palette.faint
            },
            6.,
        ))
        .child(text(token.unwrap_or_else(|| "未选择 Token".to_owned())))
        .child(text("·"))
        .child(text(format!("{repos} 个仓库 / {forks} 个 Fork")))
        .child(view().flex_1());
    if let Some((phase, done, total)) = progress {
        let share = if total == 0 {
            0.
        } else {
            done as f32 / total as f32
        };
        let (verb, label) = match phase {
            gfs_runtime::Phase::Check => ("检查", "检查中"),
            gfs_runtime::Phase::Sync => ("同步", "同步中"),
        };
        bar = bar.child(
            view()
                .flex()
                .items_center()
                .gap(px(8.))
                .child(widgets::spinner(12., palette.accent))
                .child(text(format!("{verb} {done}/{total} {label}")))
                .child(
                    view()
                        .w(px(120.))
                        .h(px(3.))
                        .rounded(px(1.5))
                        .bg(palette.stroke)
                        .child(
                            view()
                                .h_full()
                                .w(px(120. * share))
                                .rounded(px(1.5))
                                .bg(palette.accent),
                        ),
                ),
        );
    }
    bar.child(text(format!("已选 {selected} · {concurrency} 并发")))
}
