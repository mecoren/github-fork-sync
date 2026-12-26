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
    let glass = palette.glass_effect;
    let figma = palette.figma.is_some();
    let framework = palette.framework.is_some();
    let base = div()
        .w(px(if figma || framework { 440. } else { 420. }))
        .p(px(if figma || framework {
            24.
        } else if glass {
            20.
        } else {
            18.
        }))
        .flex()
        .flex_col()
        .gap(px(if figma || framework {
            16.
        } else if glass {
            14.
        } else {
            12.
        }));
    let panel = if framework {
        let skin = palette.framework.expect("framework dialog");
        base.rounded(px(palette.shape.panel_radius))
            .border_1()
            .border_color(palette.hairline)
            .bg(palette.flyout)
            .shadow(skin.contact_shadow())
    } else if let Some(skin) = palette.figma {
        base.rounded(px(palette.shape.panel_radius))
            .border_1()
            .border_color(palette.hairline)
            .bg(palette.flyout)
            .shadow(skin.float_shadow())
    } else if glass {
        palette.card(base).bg(palette.layer_strong).shadow(vec![
            BoxShadow::new(px(0.), px(16.), palette.shadow_strong).blur_radius(px(36.)),
            BoxShadow {
                color: palette.rim_top,
                offset: point(px(0.), px(1.)),
                blur_radius: px(0.),
                spread_radius: px(0.),
                inset: true,
            },
        ])
    } else {
        base.rounded(px(palette.shape.panel_radius))
            .border_1()
            .border_color(palette.hairline_strong)
            .bg(palette.surface1)
            .when(!palette.shape.flat, |this| this.shadow_lg())
    };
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
                panel
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(10.))
                            .child(if framework {
                                widgets::row_icon(
                                    &palette,
                                    if danger {
                                        IconName::TriangleAlert
                                    } else {
                                        IconName::GitFork
                                    },
                                    28.,
                                    palette.ink,
                                )
                            } else if figma {
                                widgets::tile_icon(
                                    &palette,
                                    if danger { 4 } else { 0 },
                                    if danger {
                                        IconName::TriangleAlert
                                    } else {
                                        IconName::GitFork
                                    },
                                    28.,
                                )
                            } else {
                                widgets::row_icon(
                                    &palette,
                                    if danger {
                                        IconName::TriangleAlert
                                    } else {
                                        IconName::GitFork
                                    },
                                    if glass { 34. } else { 28. },
                                    if danger {
                                        if labeled || glass {
                                            palette.ink
                                        } else {
                                            palette.urgent
                                        }
                                    } else if glass {
                                        palette.ink
                                    } else {
                                        palette.ink2
                                    },
                                )
                            })
                            .child(
                                div()
                                    .min_w_0()
                                    .flex_1()
                                    .when(labeled || glass, |this| {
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
                                    .when(!labeled && !glass, |this| {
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
                            .text_size(theme::font(if figma || framework {
                                13.
                            } else if glass {
                                13.5
                            } else {
                                13.
                            }))
                            .line_height(relative(if figma || framework { 1.6 } else { 1.55 }))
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
