use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::{
    app::ForkSyncApp,
    theme::{self, Palette},
    ui::widgets,
};

pub fn render(app: &ForkSyncApp, cx: &mut Context<ForkSyncApp>) -> AnyElement {
    let palette = Palette::current(cx);
    let status = app.statusbar();
    let figma = palette.figma.is_some();
    let progress_text = status.progress_text.clone().unwrap_or_default();
    let progress_share = status.progress_share;
    div()
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(10.))
        .px(px(if figma { 20. } else { 16. }))
        .pt(px(6.))
        .pb(px(8.))
        .when(figma, |this| {
            this.bg(palette.canvas)
                .border_t_1()
                .border_color(palette.hairline)
        })
        .text_size(theme::font(12.))
        .text_color(palette.ink3)
        .child(widgets::dot(
            if status.token.is_some() {
                palette.ok
            } else {
                palette.ink3
            },
            6.,
        ))
        .child(status.token.unwrap_or_else(|| "未选择 Token".into()))
        .child("·")
        .child(format!(
            "{} 个仓库 / {} 个 Fork",
            status.repos, status.forks
        ))
        .child(div().flex_1())
        .when_some(app.progress, |this, _| {
            this.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(widgets::loading_spinner(
                        "statusbar-progress",
                        12.,
                        palette.accent_ink,
                    ))
                    .child(format!(
                        "{} {}",
                        progress_text,
                        app.progress
                            .map(|(phase, _, _)| gfs_session::phase_label(phase))
                            .unwrap_or("")
                    ))
                    .child(
                        div()
                            .w(px(120.))
                            .h(px(3.))
                            .rounded(px(1.5))
                            .bg(if figma {
                                palette.hairline
                            } else {
                                palette.control
                            })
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
            status.selected, status.concurrency
        ))
        .into_any_element()
}
