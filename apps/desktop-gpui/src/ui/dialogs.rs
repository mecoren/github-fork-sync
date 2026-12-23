use gpui_kit::assets::IconName;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::{
    app::ForkSyncApp,
    theme::{self, Palette},
    ui::widgets,
};

pub use gfs_session::{Dialog, DialogKind};

pub fn render(
    app: &ForkSyncApp,
    _window: &mut Window,
    cx: &mut Context<ForkSyncApp>,
) -> Option<AnyElement> {
    let dialog = app.dialog.as_ref()?;
    let palette = Palette::current(cx);
    let labeled = palette.typography.detail_eyebrow;
    let title = dialog.title();
    let body = dialog.body();
    let confirm_label = dialog.confirm_label();
    let danger = dialog.danger();
    Some(
        div()
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .bg(palette.scrim)
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(
                div()
                    .w(px(420.))
                    .rounded(px(palette.shape.panel_radius))
                    .border_1()
                    .border_color(palette.hairline_strong)
                    .bg(palette.surface1)
                    .when(!palette.shape.flat, |this| this.shadow_lg())
                    .p(px(18.))
                    .flex()
                    .flex_col()
                    .gap(px(12.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(10.))
                            .child(widgets::row_icon(
                                &palette,
                                if danger {
                                    IconName::TriangleAlert
                                } else {
                                    IconName::GitFork
                                },
                                28.,
                                if danger {
                                    if labeled { palette.ink } else { palette.urgent }
                                } else {
                                    palette.ink2
                                },
                            ))
                            .child(
                                div()
                                    .min_w_0()
                                    .flex_1()
                                    .when(labeled, |this| {
                                        this.font_family(theme::display())
                                            .font_weight(
                                                palette
                                                    .weight(palette.typography.dialog_title_weight),
                                            )
                                            .text_size(theme::font(
                                                palette.typography.dialog_title_size,
                                            ))
                                            .line_height(relative(1.2))
                                    })
                                    .when(!labeled, |this| {
                                        this.text_size(theme::font(
                                            palette.typography.dialog_title_size,
                                        ))
                                        .font_weight(
                                            palette.weight(palette.typography.dialog_title_weight),
                                        )
                                    })
                                    .text_color(palette.ink)
                                    .child(title.to_owned()),
                            ),
                    )
                    .child(
                        div()
                            .text_size(theme::font(13.))
                            .line_height(relative(1.55))
                            .text_color(palette.ink2)
                            .child(body),
                    )
                    .child(
                        div()
                            .pt(px(4.))
                            .flex()
                            .justify_end()
                            .gap(px(8.))
                            .child(
                                widgets::button(
                                    "dialog-cancel",
                                    &palette,
                                    widgets::Tone::Secondary,
                                )
                                .child("取消")
                                .on_click(cx.listener(|this, _, _, cx| this.close_dialog(cx))),
                            )
                            .child(
                                widgets::button(
                                    "dialog-confirm",
                                    &palette,
                                    if danger {
                                        widgets::Tone::Danger
                                    } else {
                                        widgets::Tone::Primary
                                    },
                                )
                                .child(confirm_label)
                                .on_click(cx.listener(|this, _, _, cx| this.confirm_dialog(cx))),
                            ),
                    ),
            )
            .into_any_element(),
    )
}
