use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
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
            .bg(gpui_kit::gpui::black().opacity(0.28))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(
                div()
                    .w(px(440.))
                    .rounded(px(8.))
                    .border_1()
                    .border_color(palette.stroke)
                    .bg(palette.flyout)
                    .p(px(20.))
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                Icon::new(if danger {
                                    IconName::TriangleAlert
                                } else {
                                    IconName::GitFork
                                })
                                .size_5()
                                .text_color(if danger {
                                    palette.danger
                                } else {
                                    palette.accent
                                }),
                            )
                            .child(
                                div()
                                    .text_size(theme::font(15.))
                                    .font_weight(theme::LABEL_WEIGHT)
                                    .child(title.to_owned()),
                            ),
                    )
                    .child(
                        div()
                            .text_size(theme::font(12.5))
                            .line_height(relative(1.6))
                            .text_color(palette.muted)
                            .child(body),
                    )
                    .child(
                        div()
                            .flex()
                            .justify_end()
                            .gap_2()
                            .child(
                                widgets::button("dialog-cancel", &palette, widgets::Tone::Plain)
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
                                        widgets::Tone::Accent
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
