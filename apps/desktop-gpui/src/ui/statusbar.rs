use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use gfs_runtime::Phase;

use crate::{
    app::ForkSyncApp,
    theme::{self, Palette},
    ui::widgets,
};

pub fn render(app: &ForkSyncApp, cx: &mut Context<ForkSyncApp>) -> AnyElement {
    let palette = Palette::current(cx);
    let selected = app.sync_selected.len();
    let progress_text = app
        .progress
        .map(|(phase, done, total)| match phase {
            Phase::Check => format!("检查 {done}/{total}"),
            Phase::Sync => format!("同步 {done}/{total}"),
        })
        .unwrap_or_default();
    let progress_share = app
        .progress
        .map(|(_, done, total)| {
            if total == 0 {
                0.
            } else {
                done as f32 / total as f32
            }
        })
        .unwrap_or(0.);
    div()
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap_3()
        .px(px(16.))
        .pt(px(6.))
        .pb(px(8.))
        .text_size(theme::font(12.))
        .text_color(palette.faint)
        .child(widgets::dot(
            if app.active_token_name().is_some() {
                palette.success
            } else {
                palette.faint
            },
            6.,
        ))
        .child(app.active_token_name().unwrap_or("未选择 Token").to_owned())
        .child("·")
        .child(format!(
            "{} 个仓库 / {} 个 Fork",
            app.repos.len(),
            app.repos.iter().filter(|row| row.fork).count()
        ))
        .child(div().flex_1())
        .when_some(app.progress, |this, _| {
            this.child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(widgets::loading_spinner(
                        "statusbar-progress",
                        12.,
                        palette.accent,
                    ))
                    .child(format!(
                        "{} {}",
                        progress_text,
                        match app.progress.map(|(phase, _, _)| phase) {
                            Some(Phase::Check) => "检查中",
                            Some(Phase::Sync) => "同步中",
                            None => "",
                        }
                    ))
                    .child(
                        div()
                            .w(px(120.))
                            .h(px(3.))
                            .rounded(px(1.5))
                            .bg(palette.stroke)
                            .child(
                                div()
                                    .h_full()
                                    .w(relative(progress_share))
                                    .rounded(px(1.5))
                                    .bg(palette.accent),
                            ),
                    ),
            )
        })
        .child(format!(
            "已选 {} · {} 并发",
            selected, app.settings.value.concurrency
        ))
        .into_any_element()
}
