use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::{
    app::ForkSyncApp,
    theme::{self, Palette},
    ui::widgets,
};

pub fn render(app: &ForkSyncApp, cx: &mut Context<ForkSyncApp>) -> AnyElement {
    let palette = Palette::current(cx);
    if palette.amie.is_some() {
        return crate::ui::amie_pages::statusbar(app, &palette, cx);
    }
    if palette.procreate.is_some() {
        return crate::ui::procreate_shell::statusbar(app, &palette, cx);
    }
    if palette.tailscale.is_some() {
        return crate::ui::tailscale_shell::statusbar(app, &palette, cx);
    }
    if palette.playstation.is_some() {
        return crate::ui::playstation_shell::statusbar(app, &palette, cx);
    }
    let status = app.statusbar();
    let progress_text = status.progress_text.clone().unwrap_or_default();
    let progress_share = status.progress_share;
    if let Some(pd) = palette.playdate {
        // Playdate 页脚：明黄机身底 + 上缘 2pt 丝印墨线；计数用像素字，进度是方块像素条。
        let segments = 14usize;
        let lit = ((progress_share.clamp(0., 1.)) * segments as f32).round() as usize;
        return div()
            .flex_shrink_0()
            .flex()
            .items_center()
            .gap(px(10.))
            .px(px(20.))
            .pt(px(5.))
            .pb(px(7.))
            .bg(pd.body)
            .border_t_2()
            .border_color(pd.ink)
            .text_size(theme::font(12.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(pd.ink)
            .child(status.token.unwrap_or_else(|| "未选择 Token".into()))
            .child(widgets::dot(pd.ink, 5.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(5.))
                    .child("仓库")
                    .child(crate::ui::playdate::pixel_text(
                        status.repos.to_string(),
                        2.,
                        pd.ink,
                    ))
                    .child("· FORK")
                    .child(crate::ui::playdate::pixel_text(
                        status.forks.to_string(),
                        2.,
                        pd.ink,
                    )),
            )
            .child(div().flex_1())
            .when_some(app.progress, |this, _| {
                this.child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .child(progress_text.clone())
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(2.))
                                .children((0..segments).map(|index| {
                                    div().size(px(5.)).flex_shrink_0().bg(if index < lit {
                                        pd.ink
                                    } else {
                                        pd.shade
                                    })
                                })),
                        )
                        .child(
                            app.progress
                                .map(|(phase, _, _)| gfs_session::phase_label(phase))
                                .unwrap_or(""),
                        ),
                )
            })
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(5.))
                    .child("已选")
                    .child(crate::ui::playdate::pixel_text(
                        status.selected.to_string(),
                        2.,
                        pd.ink,
                    ))
                    .child("· 并发")
                    .child(crate::ui::playdate::pixel_text(
                        status.concurrency.to_string(),
                        2.,
                        pd.ink,
                    )),
            )
            .into_any_element();
    }
    if let Some(rm) = palette.remarkable {
        // 纸墨页脚：Paper 底 + 上缘发丝线；进度为一条 1.5pt 墨色细线，已选数用衬线小数字。
        let token_label = status
            .token
            .clone()
            .unwrap_or_else(|| "未选择 Token".into());
        return div()
            .flex_shrink_0()
            .flex()
            .items_center()
            .gap(px(10.))
            .px(px(24.))
            .pt(px(7.))
            .pb(px(9.))
            .bg(palette.canvas)
            .border_t_1()
            .border_color(rm.hairline)
            .text_size(theme::font(12.))
            .text_color(rm.graphite)
            .child(if status.token.is_some() {
                widgets::dot(rm.ink, 5.)
            } else {
                div()
                    .size(px(6.))
                    .rounded_full()
                    .border_1()
                    .border_color(rm.graphite)
            })
            .child(token_label)
            .child(div().text_color(palette.ink3).child("·"))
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
                        .child(format!(
                            "{} {}",
                            progress_text,
                            app.progress
                                .map(|(phase, _, _)| gfs_session::phase_label(phase))
                                .unwrap_or("")
                        ))
                        .child(
                            div().relative().w(px(128.)).h(px(2.)).bg(rm.rule).child(
                                div()
                                    .absolute()
                                    .left_0()
                                    .top_0()
                                    .h(px(2.))
                                    .w(relative(progress_share))
                                    .bg(rm.ink),
                            ),
                        ),
                )
            })
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .child(div().child("已选"))
                    .child(
                        div()
                            .font_family(crate::ui::remarkable::serif())
                            .font_weight(FontWeight::NORMAL)
                            .text_size(theme::font(14.))
                            .text_color(rm.ink)
                            .child(status.selected.to_string()),
                    )
                    .child(div().text_color(palette.ink3).child("·"))
                    .child(format!("{} 并发", status.concurrency)),
            )
            .into_any_element();
    }
    if let Some(ikea) = palette.ikea {
        // IKEA 页脚：纸卷尺条——上半细黑刻度，下半单独一行印应用名，右侧同步摘要与蓝细进度线；
        // 印字在刻度下方，不盖住刻度。
        return div()
            .flex_shrink_0()
            .flex()
            .flex_col()
            .bg(palette.surface1)
            .border_t_1()
            .border_color(ikea.ink)
            .child(
                div()
                    .px(px(16.))
                    .pt(px(2.))
                    .child(crate::ui::ikea::tape_ticks(&palette, 8.)),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .px(px(16.))
                    .pb(px(6.))
                    .text_size(theme::font(11.5))
                    .text_color(palette.ink2)
                    .child(
                        div()
                            .whitespace_nowrap()
                            .font_family(crate::ui::ikea::numeric())
                            .text_size(theme::font(10.5))
                            .font_weight(FontWeight::BOLD)
                            .line_height(relative(1.))
                            .text_color(palette.ink)
                            .child("GITHUB FORK SYNC"),
                    )
                    .child(div().w(px(1.)).h(px(10.)).flex_shrink_0().bg(ikea.line))
                    .child(widgets::dot(
                        if status.token.is_some() {
                            ikea.blue
                        } else {
                            palette.ink3
                        },
                        6.,
                    ))
                    .child(status.token.unwrap_or_else(|| "未选择 Token".into()))
                    .child(div().text_color(palette.ink3).child("·"))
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
                                .child(format!(
                                    "{} {}",
                                    progress_text,
                                    app.progress
                                        .map(|(phase, _, _)| gfs_session::phase_label(phase))
                                        .unwrap_or("")
                                ))
                                .child(div().w(px(120.)).h(px(1.)).bg(ikea.ink).child(
                                    div().h(px(3.)).w(relative(progress_share)).bg(ikea.blue),
                                )),
                        )
                    })
                    .child(format!(
                        "已选 {} · {} 并发",
                        status.selected, status.concurrency
                    )),
            )
            .into_any_element();
    }
    if let Some(monzo) = palette.monzo {
        // Monzo 页脚：画布色无硬框账本摘要 + 珊瑚细胶囊进度条（小面积点状强调）。
        return div()
            .flex_shrink_0()
            .flex()
            .items_center()
            .gap(px(10.))
            .px(px(20.))
            .pt(px(4.))
            .pb(px(8.))
            .bg(palette.canvas)
            .font_family(crate::ui::monzo::sans())
            .text_size(theme::font(11.5))
            .text_color(palette.ink2)
            .child(widgets::dot(
                if status.token.is_some() {
                    palette.ok
                } else {
                    palette.ink3
                },
                6.,
            ))
            .child(status.token.unwrap_or_else(|| "未选择 Token".into()))
            .child(div().text_color(palette.ink3).child("·"))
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
                        .child(progress_text.clone())
                        .child(
                            div()
                                .w(px(120.))
                                .h(px(4.))
                                .rounded(px(999.))
                                .bg(palette.hairline)
                                .overflow_hidden()
                                .child(
                                    div()
                                        .h_full()
                                        .w(relative(progress_share))
                                        .rounded(px(999.))
                                        .bg(monzo.coral),
                                ),
                        ),
                )
            })
            .child(format!(
                "已选 {} · {} 并发",
                status.selected, status.concurrency
            ))
            .into_any_element();
    }
    if let Some(nomos) = palette.nomos {
        // Nomos 页脚：镀银表盘底 + 上缘发丝线；进度是一条 2pt 蓝钢细线，不铺色块。
        return div()
            .flex_shrink_0()
            .flex()
            .items_center()
            .gap(px(10.))
            .px(px(24.))
            .pt(px(7.))
            .pb(px(9.))
            .bg(palette.canvas)
            .border_t_1()
            .border_color(nomos.rule)
            .text_size(theme::font(11.5))
            .text_color(palette.ink2)
            .child(if status.token.is_some() {
                widgets::dot(palette.ink2, 5.)
            } else {
                widgets::dot(palette.ink3, 5.)
            })
            .child(status.token.unwrap_or_else(|| "未选择 Token".into()))
            .child(div().text_color(palette.ink3).child("·"))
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
                        .child(format!(
                            "{} {}",
                            progress_text,
                            app.progress
                                .map(|(phase, _, _)| gfs_session::phase_label(phase))
                                .unwrap_or("")
                        ))
                        .child(
                            div().relative().w(px(128.)).h(px(1.)).bg(nomos.rule).child(
                                div()
                                    .absolute()
                                    .left_0()
                                    .top(px(-0.5))
                                    .h(px(2.))
                                    .w(relative(progress_share))
                                    .bg(nomos.blue),
                            ),
                        ),
                )
            })
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .child(eyebrow_token(&palette, "已选"))
                    .child(
                        div()
                            .font_family(theme::display())
                            .font_weight(FontWeight::LIGHT)
                            .text_color(palette.ink)
                            .child(status.selected.to_string()),
                    )
                    .child(div().text_color(palette.ink3).child("·"))
                    .child(format!("{} 并发", status.concurrency)),
            )
            .into_any_element();
    }
    if let Some(feishu) = palette.feishu {
        // Feishu 页脚：白纸底 + 上缘发丝线、青色在线点、细进度轨与蓝 / 青 / 深靛三段签名色条。
        return div()
            .flex_shrink_0()
            .flex()
            .items_center()
            .gap(px(10.))
            .px(px(18.))
            .pt(px(6.))
            .pb(px(8.))
            .bg(palette.surface1)
            .border_t_1()
            .border_color(feishu.line_soft)
            .text_size(theme::font(12.))
            .text_color(palette.ink2)
            .child(widgets::dot(
                if status.token.is_some() {
                    feishu.teal_ink
                } else {
                    palette.ink3
                },
                6.,
            ))
            .child(status.token.unwrap_or_else(|| "未选择 Token".into()))
            .child(div().text_color(palette.ink3).child("·"))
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
                                .h(px(2.))
                                .rounded(px(1.))
                                .bg(feishu.line_soft)
                                .child(
                                    div()
                                        .h_full()
                                        .w(relative(progress_share))
                                        .rounded(px(1.))
                                        .bg(palette.accent),
                                ),
                        ),
                )
            })
            .child(widgets::feishu_brand_bar(&palette))
            .child(format!(
                "已选 {} · {} 并发",
                status.selected, status.concurrency
            ))
            .into_any_element();
    }
    if let Some(teenage) = palette.teenage {
        // TE 页脚：机身灰条 + 上缘发丝线；进度放进黑色小屏的点阵轨，右侧四色编码器刻字。
        let segments = 18usize;
        let lit = ((progress_share.clamp(0., 1.)) * segments as f32).round() as usize;
        return div()
            .flex_shrink_0()
            .flex()
            .items_center()
            .gap(px(10.))
            .px(px(20.))
            .pt(px(6.))
            .pb(px(8.))
            .bg(teenage.body)
            .border_t_1()
            .border_color(teenage.rule)
            .text_size(theme::font(12.))
            .font_weight(FontWeight::LIGHT)
            .text_color(palette.ink2)
            .child(widgets::dot(
                if status.token.is_some() {
                    teenage.green
                } else {
                    palette.ink3
                },
                6.,
            ))
            .child(status.token.unwrap_or_else(|| "未选择 Token".into()))
            .child(div().text_color(palette.ink3).child("·"))
            .child(format!(
                "{} 个仓库 / {} 个 Fork",
                status.repos, status.forks
            ))
            .child(div().flex_1())
            .when_some(app.progress, |this, _| {
                this.child(
                    div()
                        .h(px(22.))
                        .px(px(7.))
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .rounded(px(6.))
                        .bg(teenage.screen)
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .font_family(theme::mono())
                                .text_size(theme::font(9.))
                                .line_height(relative(1.))
                                .text_color(teenage.screen_dim)
                                .child(progress_text.clone()),
                        )
                        .child(div().flex().items_center().gap(px(1.5)).children(
                            (0..segments).map(|index| {
                                div().size(px(3.)).flex_shrink_0().bg(if index < lit {
                                    teenage.screen_ink
                                } else {
                                    teenage.screen_off
                                })
                            }),
                        ))
                        .child(
                            div()
                                .font_family(theme::mono())
                                .text_size(theme::font(9.))
                                .line_height(relative(1.))
                                .text_color(teenage.orange)
                                .child(
                                    app.progress
                                        .map(|(phase, _, _)| gfs_session::phase_label(phase))
                                        .unwrap_or(""),
                                ),
                        ),
                )
            })
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(4.))
                    .flex_shrink_0()
                    .child(widgets::dot(teenage.blue, 5.))
                    .child(widgets::dot(teenage.green, 5.))
                    .child(widgets::dot(teenage.screen_ink, 5.))
                    .child(widgets::dot(teenage.orange, 5.)),
            )
            .child(format!(
                "已选 {} · {} 并发",
                status.selected, status.concurrency
            ))
            .into_any_element();
    }
    let figma = palette.figma.is_some();
    let framework = palette.framework.is_some();
    div()
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(10.))
        .px(px(if figma || framework { 20. } else { 16. }))
        .pt(px(6.))
        .pb(px(8.))
        .when(figma || framework, |this| {
            this.bg(palette.canvas)
                .border_t_1()
                .border_color(palette.hairline)
        })
        .text_size(theme::font(if framework { 11.5 } else { 12. }))
        .text_color(if framework {
            palette.ink2
        } else {
            palette.ink3
        })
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
                        if framework {
                            palette.ink2
                        } else {
                            palette.accent_ink
                        },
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
                            .h(px(if framework { 2. } else { 3. }))
                            .rounded(px(if framework { 1. } else { 1.5 }))
                            .bg(if framework {
                                palette.surface2
                            } else if figma {
                                palette.hairline
                            } else {
                                palette.control
                            })
                            .child(
                                div()
                                    .h_full()
                                    .w(relative(progress_share))
                                    .rounded(px(if framework { 1. } else { 1.5 }))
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

/// 页脚小铭文：10px Medium、细字距（Nomos 使用）。
fn eyebrow_token(palette: &Palette, text: &str) -> Div {
    div()
        .text_size(theme::font(10.))
        .font_weight(FontWeight::MEDIUM)
        .line_height(relative(1.3))
        .text_color(palette.ink3)
        .child(crate::ui::nomos::tracked(text))
}
