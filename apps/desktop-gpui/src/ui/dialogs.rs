use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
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
    if let Some(rm) = palette.remarkable {
        // 纸墨对话框：Sheet 纸底、发丝细框、2px 圆角、纸接触影；危险只用文字提示与墨框确认，不写红字。
        return Some(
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
                        .w(px(440.))
                        .p(px(24.))
                        .flex()
                        .flex_col()
                        .gap(px(16.))
                        .rounded(px(palette.shape.panel_radius))
                        .border_1()
                        .border_color(palette.hairline)
                        .bg(rm.sheet)
                        .shadow(rm.paper_shadow())
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(6.))
                                .child(crate::ui::remarkable::note_label(
                                    &palette,
                                    if danger {
                                        "请确认 · 此操作需谨慎"
                                    } else {
                                        "请确认"
                                    },
                                ))
                                .child(
                                    div()
                                        .text_size(theme::font(
                                            palette.typography.dialog_title_size,
                                        ))
                                        .font_weight(FontWeight::LIGHT)
                                        .line_height(relative(1.3))
                                        .text_color(rm.ink)
                                        .child(title.to_owned()),
                                ),
                        )
                        .child(
                            div()
                                .text_size(theme::font(13.))
                                .line_height(relative(1.6))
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
                                    .on_click(
                                        cx.listener(|this, _, _, cx| this.confirm_dialog(cx)),
                                    ),
                                ),
                        ),
                )
                .into_any_element(),
        );
    }
    if let Some(ikea) = palette.ikea {
        // IKEA 对话框：白纸直角牌 + 1.5pt 墨框、无投影；危险操作在眉题前放一颗「新品」红点，
        // 取消为白底墨框胶囊，确认走动作蓝 / 红底白字胶囊。
        return Some(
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
                        .w(px(440.))
                        .p(px(24.))
                        .flex()
                        .flex_col()
                        .gap(px(16.))
                        .rounded(px(0.))
                        .border_2()
                        .border_color(ikea.ink)
                        .bg(palette.surface1)
                        .child(
                            div()
                                .flex()
                                .items_start()
                                .gap(px(9.))
                                .when(danger, |this| {
                                    this.child(
                                        div()
                                            .mt(px(6.))
                                            .size(px(6.))
                                            .flex_shrink_0()
                                            .rounded_full()
                                            .bg(ikea.new),
                                    )
                                })
                                .child(
                                    div()
                                        .min_w(px(0.))
                                        .flex_1()
                                        .flex()
                                        .flex_col()
                                        .gap(px(5.))
                                        .child(
                                            div()
                                                .text_size(theme::font(11.5))
                                                .font_weight(FontWeight::BOLD)
                                                .line_height(relative(1.3))
                                                .text_color(palette.ink2)
                                                .child(if danger {
                                                    "请确认 · CONFIRM"
                                                } else {
                                                    "确认 · CONFIRM"
                                                }),
                                        )
                                        .child(
                                            div()
                                                .text_size(theme::font(
                                                    palette.typography.dialog_title_size,
                                                ))
                                                .font_weight(
                                                    palette.weight(
                                                        palette.typography.dialog_title_weight,
                                                    ),
                                                )
                                                .line_height(relative(1.25))
                                                .text_color(palette.ink)
                                                .child(title.to_owned()),
                                        ),
                                ),
                        )
                        .child(
                            div()
                                .text_size(theme::font(13.))
                                .line_height(relative(1.6))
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
                                    .on_click(
                                        cx.listener(|this, _, _, cx| this.confirm_dialog(cx)),
                                    ),
                                ),
                        ),
                )
                .into_any_element(),
        );
    }
    if let Some(ts) = palette.tailscale {
        // Tailscale 对话框：暖白纸上的白卡（10 圆角 + 1px edge + 轻影），等宽小眉标 + 17 Semibold 标题；
        // 危险只用一颗红点提示，确认 / 取消走蓝 / 白描边 8 圆角按钮。
        return Some(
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
                        .flex()
                        .flex_col()
                        .rounded(px(palette.shape.panel_radius))
                        .border_1()
                        .border_color(ts.edge)
                        .bg(palette.surface1)
                        .shadow(ts.float_shadow())
                        .font_family(theme::sans())
                        .child(
                            div()
                                .px(px(20.))
                                .pt(px(16.))
                                .flex()
                                .flex_col()
                                .gap(px(4.))
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap(px(6.))
                                        .font_family(theme::mono())
                                        .text_size(theme::font(10.))
                                        .line_height(relative(1.2))
                                        .text_color(if danger {
                                            palette.urgent
                                        } else {
                                            palette.ink2
                                        })
                                        .when(danger, |this| {
                                            this.child(
                                                div()
                                                    .size(px(6.))
                                                    .flex_shrink_0()
                                                    .rounded_full()
                                                    .bg(palette.urgent),
                                            )
                                        })
                                        .child(if danger {
                                            "CONFIRM · DANGER"
                                        } else {
                                            "CONFIRM"
                                        }),
                                )
                                .child(
                                    div()
                                        .text_size(theme::font(
                                            palette.typography.dialog_title_size,
                                        ))
                                        .font_weight(
                                            palette.weight(palette.typography.dialog_title_weight),
                                        )
                                        .line_height(relative(1.25))
                                        .text_color(ts.ink0)
                                        .child(title.to_owned()),
                                ),
                        )
                        .child(
                            div()
                                .px(px(20.))
                                .pt(px(10.))
                                .text_size(theme::font(13.))
                                .line_height(relative(1.6))
                                .text_color(palette.ink2)
                                .child(body),
                        )
                        .child(
                            div()
                                .px(px(16.))
                                .py(px(14.))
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
                                    .on_click(
                                        cx.listener(|this, _, _, cx| this.confirm_dialog(cx)),
                                    ),
                                ),
                        ),
                )
                .into_any_element(),
        );
    }
    if let Some(p) = palette.procreate {
        // Procreate 对话框：浮出面板灰 + 13 圆角 + 发丝线 + 柔影、顶部居中小标题；
        // 危险只用一颗小圆点，确认走蓝 / 红 8pt 圆角按钮，禁用 40%。
        return Some(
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
                        .flex()
                        .flex_col()
                        .rounded(px(palette.shape.panel_radius))
                        .border_1()
                        .border_color(p.hair)
                        .bg(p.panel)
                        .shadow(p.float_shadow())
                        .font_family(crate::ui::procreate::sans())
                        .child(
                            div()
                                .relative()
                                .h(px(46.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .gap(px(7.))
                                .border_b_1()
                                .border_color(p.hair)
                                .when(danger, |this| {
                                    this.child(
                                        div()
                                            .size(px(7.))
                                            .flex_shrink_0()
                                            .rounded_full()
                                            .bg(palette.urgent),
                                    )
                                })
                                .child(
                                    div()
                                        .text_size(theme::font(
                                            palette.typography.dialog_title_size,
                                        ))
                                        .font_weight(
                                            palette.weight(palette.typography.dialog_title_weight),
                                        )
                                        .line_height(relative(1.2))
                                        .text_color(p.ink)
                                        .child(title.to_owned()),
                                ),
                        )
                        .child(
                            div()
                                .px(px(24.))
                                .pt(px(18.))
                                .text_size(theme::font(13.))
                                .line_height(relative(1.6))
                                .text_color(p.ink2)
                                .child(body),
                        )
                        .child(
                            div()
                                .px(px(18.))
                                .py(px(16.))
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
                                    .on_click(
                                        cx.listener(|this, _, _, cx| this.confirm_dialog(cx)),
                                    ),
                                ),
                        ),
                )
                .into_any_element(),
        );
    }
    if let Some(monzo) = palette.monzo {
        // Monzo 对话框：白 22 圆角无硬框 + 柔影；危险只做一颗珊瑚圆点提示，胶囊按钮禁用 40%。
        return Some(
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
                        .w(px(440.))
                        .p(px(24.))
                        .flex()
                        .flex_col()
                        .gap(px(16.))
                        .rounded(px(palette.shape.panel_radius))
                        .bg(palette.surface1)
                        .shadow(monzo.float_shadow())
                        .font_family(crate::ui::monzo::sans())
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(9.))
                                .when(danger, |this| {
                                    this.child(
                                        div()
                                            .size(px(8.))
                                            .flex_shrink_0()
                                            .rounded_full()
                                            .bg(monzo.coral),
                                    )
                                })
                                .child(
                                    div()
                                        .min_w_0()
                                        .text_size(theme::font(
                                            palette.typography.dialog_title_size,
                                        ))
                                        .font_weight(
                                            palette.weight(palette.typography.dialog_title_weight),
                                        )
                                        .line_height(relative(1.25))
                                        .text_color(palette.ink)
                                        .child(title.to_owned()),
                                ),
                        )
                        .child(
                            div()
                                .text_size(theme::font(13.5))
                                .line_height(relative(1.6))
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
                                    .on_click(
                                        cx.listener(|this, _, _, cx| this.confirm_dialog(cx)),
                                    ),
                                ),
                        ),
                )
                .into_any_element(),
        );
    }
    if let Some(nomos) = palette.nomos {
        // Nomos 对话框：磨砂镀层面 + 发丝细框、2px 直角、无投影；危险操作只用一颗红点提示，
        // 确认按钮走墨色细框（红不写字），取消为发丝细框。
        return Some(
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
                        .w(px(440.))
                        .p(px(24.))
                        .flex()
                        .flex_col()
                        .gap(px(16.))
                        .rounded(px(palette.shape.panel_radius))
                        .border_1()
                        .border_color(nomos.rule)
                        .bg(nomos.frosted)
                        .child(
                            div()
                                .flex()
                                .items_start()
                                .gap(px(10.))
                                .when(danger, |this| {
                                    this.child(
                                        div()
                                            .mt(px(5.))
                                            .size(px(4.))
                                            .flex_shrink_0()
                                            .rounded_full()
                                            .bg(nomos.red),
                                    )
                                })
                                .child(
                                    div()
                                        .min_w(px(0.))
                                        .flex_1()
                                        .flex()
                                        .flex_col()
                                        .gap(px(6.))
                                        .child(crate::ui::nomos::eyebrow(
                                            &palette,
                                            if danger {
                                                "CONFIRM · 请确认"
                                            } else {
                                                "CONFIRM · 确认"
                                            },
                                        ))
                                        .child(
                                            div()
                                                .text_size(theme::font(
                                                    palette.typography.dialog_title_size,
                                                ))
                                                .font_weight(
                                                    palette.weight(
                                                        palette.typography.dialog_title_weight,
                                                    ),
                                                )
                                                .line_height(relative(1.3))
                                                .text_color(palette.ink)
                                                .child(title.to_owned()),
                                        ),
                                ),
                        )
                        .child(
                            div()
                                .text_size(theme::font(13.))
                                .line_height(relative(1.6))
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
                                    .on_click(
                                        cx.listener(|this, _, _, cx| this.confirm_dialog(cx)),
                                    ),
                                ),
                        ),
                )
                .into_any_element(),
        );
    }
    let glass = palette.glass_effect;
    let figma = palette.figma.is_some();
    let framework = palette.framework.is_some();
    let feishu = palette.feishu.is_some();
    let teenage = palette.teenage.is_some();
    let base = div()
        .w(px(if figma || framework || feishu || teenage {
            440.
        } else {
            420.
        }))
        .p(px(if figma || framework || feishu || teenage {
            24.
        } else if glass {
            20.
        } else {
            18.
        }))
        .flex()
        .flex_col()
        .gap(px(if figma || framework || feishu || teenage {
            16.
        } else if glass {
            14.
        } else {
            12.
        }));
    let panel = if palette.amie.is_some() {
        // Amie 对话框：浮起白纸 16 圆角 + #EDEBE6 发丝线 + 双层柔影。
        base.rounded(px(16.))
            .border_1()
            .border_color(palette.hairline)
            .bg(palette.flyout)
            .shadow(crate::ui::amie::card_shadow(&palette))
    } else if let Some(pd) = palette.playdate {
        // Playdate 浮层：黄机身线稿卡 + 2pt 丝印墨描边 + 8pt 圆角，无模糊投影。
        base.rounded(px(palette.shape.panel_radius))
            .border_2()
            .border_color(pd.ink)
            .bg(pd.body)
    } else if palette.teenage.is_some() {
        // TE 浮层：白纸 + 发丝线 + 12pt 圆角，无投影；按键用白页灰键 / 橙色主键。
        base.rounded(px(palette.shape.panel_radius))
            .border_1()
            .border_color(palette.hairline)
            .bg(palette.flyout)
    } else if let Some(skin) = palette.feishu {
        base.rounded(px(palette.shape.panel_radius))
            .border_1()
            .border_color(skin.card_border)
            .bg(palette.flyout)
            .shadow(skin.float_shadow())
    } else if framework {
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
                            .child(if let Some(skin) = palette.feishu {
                                let icon = if danger {
                                    IconName::TriangleAlert
                                } else {
                                    IconName::GitFork
                                };
                                let (bg, fg) = if danger {
                                    (skin.red_wash, skin.red_ink)
                                } else {
                                    (skin.blue_wash, skin.primary)
                                };
                                div()
                                    .size(px(36.))
                                    .flex_shrink_0()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .rounded(px(10.))
                                    .bg(bg)
                                    .child(Icon::new(icon).size(px(18.)).text_color(fg))
                                    .into_any_element()
                            } else if framework {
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
                            .text_size(theme::font(if figma || framework || feishu || teenage {
                                13.
                            } else if glass {
                                13.5
                            } else {
                                13.
                            }))
                            .line_height(relative(if figma || framework || feishu || teenage {
                                1.6
                            } else {
                                1.55
                            }))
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
