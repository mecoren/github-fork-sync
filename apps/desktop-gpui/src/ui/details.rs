use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use gfs_model::{StatusKind, format};

use crate::{
    app::ForkSyncApp,
    skin::EmptyStateStyle,
    theme::{self, Palette},
    ui::{ikea, widgets},
};

pub fn render(app: &ForkSyncApp, window: &mut Window, cx: &mut Context<ForkSyncApp>) -> AnyElement {
    let palette = Palette::current(cx);
    if palette.amie.is_some() {
        return crate::ui::amie_pages::details(app, &palette, cx);
    }
    if palette.remarkable.is_some() {
        return remarkable_details(app, &palette, cx);
    }
    if palette.playdate.is_some() {
        return playdate_details(app, &palette, cx);
    }
    if palette.ikea.is_some() {
        return ikea_details(app, &palette, cx);
    }
    if palette.monzo.is_some() {
        return monzo_details(app, &palette, window, cx);
    }
    if palette.procreate.is_some() {
        return crate::ui::procreate_pages::details_page(app, &palette, window, cx);
    }
    if palette.tailscale.is_some() {
        return crate::ui::tailscale_pages::details_page(app, &palette, window, cx);
    }
    if palette.playstation.is_some() {
        return crate::ui::playstation_pages::details_page(app, &palette, window, cx);
    }
    if palette.nomos.is_some() {
        return nomos_details(app, &palette, cx);
    }
    if palette.teenage.is_some() {
        return teenage_details(app, &palette, cx);
    }
    if palette.feishu.is_some() {
        return feishu_details(app, &palette, cx);
    }
    if palette.framework.is_some() {
        return framework_details(app, &palette, cx);
    }
    let glass = palette.glass_effect;
    let figma_skin = palette.figma;
    let figma = figma_skin.is_some();
    let labeled = palette.typography.detail_eyebrow;
    let Some(row) = app.detail_repo() else {
        let body = if palette.motif.empty_state == EmptyStateStyle::DotDisc {
            div()
                .size_full()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(10.))
                .child(
                    div()
                        .size(px(46.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded_full()
                        .border_1()
                        .border_color(palette.hairline)
                        .bg(palette.surface2)
                        .child(
                            Icon::new(IconName::Inbox)
                                .size(px(20.))
                                .text_color(palette.ink3),
                        ),
                )
                .child(
                    div()
                        .font_family(theme::display())
                        .text_size(theme::font(palette.typography.detail_title_size))
                        .font_weight(palette.weight(palette.typography.detail_title_weight))
                        .line_height(relative(1.2))
                        .text_color(palette.ink)
                        .child("选择仓库"),
                )
                .child(
                    div()
                        .max_w(px(240.))
                        .text_center()
                        .text_size(theme::font(12.))
                        .line_height(relative(1.55))
                        .text_color(palette.ink2)
                        .child("单击列表中的仓库查看详细信息、上游状态与操作。"),
                )
                .into_any_element()
        } else {
            widgets::empty_state(
                &palette,
                IconName::Inbox,
                "选择仓库",
                "单击列表中的仓库查看详细信息、上游状态与操作。",
                None,
            )
        };
        return palette
            .card(div().size_full().flex().flex_col().overflow_hidden())
            .child(body)
            .into_any_element();
    };
    let status = app.status_of(row.id);
    let status_kind = status
        .map(|status| status.kind)
        .unwrap_or(StatusKind::Unknown);
    let behind = status.map(|status| status.behind).unwrap_or(0);
    let status_text = status
        .map(|status| status.text.to_string())
        .unwrap_or_else(|| "未检查".into());
    let detail = status.and_then(|status| status.detail.clone());
    let id = row.id;
    // 该仓库自身是否处于检查/同步中：批量操作只点亮被选中的行。
    let busy_check =
        app.checking && status.is_some_and(|status| status.kind == StatusKind::Checking);
    let busy_sync = app.syncing && app.sync_selected.contains(&id);
    let actions_disabled = app.checking || app.syncing;
    let html_url = row.html_url.to_string();
    // 打开按钮同时承担左键默认打开与右键选择浏览器，两个回调各持一份地址。
    let menu_url = html_url.clone();
    // 上游仓库地址由完整名称拼出：GitHub 的仓库主页固定为 https://github.com/{owner}/{repo}。
    let upstream_url = row
        .parent_full_name
        .as_ref()
        .map(|name| format!("https://github.com/{name}"));

    palette
        .card(
            div()
                .relative()
                .size_full()
                .flex()
                .flex_col()
                .overflow_hidden(),
        )
        .child(
            div()
                .px(px(if glass { 18. } else { 16. }))
                .pt(px(if glass { 16. } else { 14. }))
                .pb(px(if glass { 14. } else { 12. }))
                .when(glass || figma, |this| {
                    this.border_b_1().border_color(palette.hairline)
                })
                .flex()
                .flex_col()
                .gap(px(if figma { 8. } else { 10. }))
                .child(
                    div()
                        .flex()
                        .items_start()
                        .gap(px(10.))
                        .child(if figma {
                            widgets::tile_icon(
                                &palette,
                                (row.id % 7) as usize,
                                if row.fork {
                                    IconName::GitFork
                                } else {
                                    IconName::Book
                                },
                                28.,
                            )
                        } else {
                            widgets::row_icon(
                                &palette,
                                if row.fork {
                                    IconName::GitFork
                                } else {
                                    IconName::Book
                                },
                                if glass { 40. } else { 30. },
                                if glass {
                                    palette.ink
                                } else if row.fork {
                                    palette.ink2
                                } else {
                                    palette.ink3
                                },
                            )
                        })
                        .child(
                            div()
                                .min_w_0()
                                .flex_1()
                                .flex()
                                .flex_col()
                                .gap(px(3.))
                                .when(labeled, |this| {
                                    this.child(
                                        div()
                                            .font_family(theme::mono())
                                            .text_size(theme::font(if figma { 11. } else { 9.5 }))
                                            .line_height(relative(1.3))
                                            .text_color(palette.ink3)
                                            .child(if figma { "INSPECTOR" } else { "REPOSITORY" }),
                                    )
                                })
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap(px(8.))
                                        .child(if labeled {
                                            div()
                                                .min_w_0()
                                                .flex_1()
                                                .overflow_hidden()
                                                .whitespace_nowrap()
                                                .text_ellipsis()
                                                .font_family(theme::display())
                                                .text_size(theme::font(
                                                    palette.typography.detail_title_size,
                                                ))
                                                .font_weight(
                                                    palette.weight(
                                                        palette.typography.detail_title_weight,
                                                    ),
                                                )
                                                .line_height(relative(1.2))
                                                .text_color(palette.ink)
                                                .child(row.full_name.to_string())
                                        } else if glass {
                                            div()
                                                .min_w(px(0.))
                                                .flex_1()
                                                .overflow_hidden()
                                                .whitespace_nowrap()
                                                .text_ellipsis()
                                                .font_family(theme::display())
                                                .text_size(theme::font(18.))
                                                .font_weight(FontWeight::BOLD)
                                                .line_height(relative(1.2))
                                                .text_color(palette.ink)
                                                .child(row.full_name.to_string())
                                        } else {
                                            div()
                                                .min_w(px(0.))
                                                .flex_1()
                                                .overflow_hidden()
                                                .whitespace_nowrap()
                                                .text_ellipsis()
                                                .text_size(theme::font(16.))
                                                .font_weight(theme::LABEL_WEIGHT)
                                                .line_height(relative(1.25))
                                                .text_color(palette.ink)
                                                .child(row.full_name.to_string())
                                        })
                                        .when(!glass, |this| {
                                            let private_bg = if let Some(skin) = figma_skin {
                                                if row.private {
                                                    skin.tile(1).0
                                                } else {
                                                    palette.surface2
                                                }
                                            } else if labeled && row.private {
                                                palette.paper
                                            } else {
                                                palette.canvas.opacity(0.)
                                            };
                                            let private_fg = if let Some(skin) = figma_skin {
                                                if row.private {
                                                    skin.tile(1).1
                                                } else {
                                                    palette.ink2
                                                }
                                            } else if labeled && row.private {
                                                palette.on_paper
                                            } else {
                                                palette.ink3
                                            };
                                            this.child(
                                                div()
                                                    .h(px(if figma { 18. } else { 20. }))
                                                    .px(px(if figma {
                                                        6.
                                                    } else if labeled {
                                                        8.
                                                    } else {
                                                        6.
                                                    }))
                                                    .flex()
                                                    .items_center()
                                                    .flex_shrink_0()
                                                    .rounded(px(if figma {
                                                        4.
                                                    } else {
                                                        palette.shape.chip_radius
                                                    }))
                                                    .border_1()
                                                    .border_color(if figma {
                                                        palette.canvas.opacity(0.)
                                                    } else if labeled && row.private {
                                                        palette.paper
                                                    } else {
                                                        palette.hairline
                                                    })
                                                    .bg(private_bg)
                                                    .text_size(theme::font(11.))
                                                    .text_color(private_fg)
                                                    .child(if row.private {
                                                        "Private"
                                                    } else {
                                                        "Public"
                                                    }),
                                            )
                                        }),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap(px(6.))
                                        .text_size(theme::font(12.5))
                                        .text_color(palette.ink2)
                                        .child(if figma {
                                            widgets::dot(
                                                widgets::figma_status_color(&palette, status_kind),
                                                7.,
                                            )
                                            .into_any_element()
                                        } else {
                                            widgets::status_symbol(
                                                &palette,
                                                status_kind,
                                                behind,
                                                13.,
                                            )
                                        })
                                        .child(
                                            div()
                                                .min_w_0()
                                                .overflow_hidden()
                                                .whitespace_nowrap()
                                                .text_ellipsis()
                                                .child(status_text),
                                        ),
                                ),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(px(6.))
                        .when(glass, |this| {
                            this.child(widgets::chip(
                                &palette,
                                None,
                                if row.private { "Private" } else { "Public" },
                            ))
                        })
                        .child(widgets::chip(
                            &palette,
                            Some(IconName::GitBranch),
                            row.default_branch.to_string(),
                        ))
                        .child(widgets::chip(
                            &palette,
                            Some(IconName::Code),
                            row.language
                                .as_ref()
                                .map(|language| language.to_string())
                                .unwrap_or_else(|| "—".into()),
                        ))
                        .child(widgets::chip(
                            &palette,
                            Some(IconName::Star),
                            row.stars.to_string(),
                        ))
                        .child(widgets::chip(
                            &palette,
                            Some(IconName::Clock),
                            row.latest_commit_at
                                .map_or_else(|| "—".to_owned(), format::absolute_time),
                        )),
                )
                .child(
                    div()
                        .text_size(theme::font(if figma {
                            12.5
                        } else if glass {
                            13.5
                        } else {
                            13.
                        }))
                        .line_height(relative(if figma { 1.45 } else { 1.55 }))
                        .text_color(if row.description.is_empty() {
                            palette.ink3
                        } else {
                            palette.ink2
                        })
                        .child(if row.description.is_empty() {
                            "暂无描述".to_owned()
                        } else {
                            row.description.to_string()
                        }),
                ),
        )
        .child(
            div()
                .flex_1()
                .min_h_0()
                .overflow_y_scrollbar()
                .px(px(if glass { 18. } else { 16. }))
                .pb(px(if glass { 18. } else { 16. }))
                .flex()
                .flex_col()
                .gap(px(if figma {
                    12.
                } else if glass {
                    16.
                } else {
                    18.
                }))
                .when_some(detail, |this, detail| {
                    this.child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(8.))
                            .child(widgets::section_label(&palette, "状态详情"))
                            .child(
                                div()
                                    .when(figma, |this| this.px(px(10.)).py(px(8.)))
                                    .when(!figma, |this| this.p(px(if glass { 12. } else { 10. })))
                                    .flex()
                                    .items_start()
                                    .gap(px(8.))
                                    .rounded(px(if let Some(skin) = figma_skin {
                                        skin.field_radius
                                    } else if glass {
                                        palette.tile_radius_lg()
                                    } else {
                                        10.
                                    }))
                                    .border_1()
                                    .border_color(if glass || figma {
                                        palette.canvas.opacity(0.)
                                    } else {
                                        palette.hairline
                                    })
                                    .bg(palette.surface2)
                                    .child(if figma {
                                        widgets::dot(
                                            widgets::figma_status_color(&palette, status_kind),
                                            7.,
                                        )
                                        .into_any_element()
                                    } else {
                                        widgets::status_symbol(&palette, status_kind, behind, 14.)
                                    })
                                    .child(
                                        div()
                                            .min_w(px(0.))
                                            .flex_1()
                                            .text_size(theme::font(12.5))
                                            .line_height(relative(1.5))
                                            .text_color(if figma {
                                                palette.ink
                                            } else {
                                                palette.ink2
                                            })
                                            .child(detail.to_string()),
                                    ),
                            ),
                    )
                })
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(8.))
                        .child(widgets::section_label(&palette, "链接"))
                        .child({
                            let links = div()
                                .flex()
                                .flex_col()
                                .gap(px(if glass && !figma { 8. } else { 6. }))
                                .child(address_row(
                                    &palette,
                                    "上游仓库",
                                    upstream_url.clone().unwrap_or_else(|| "—".into()),
                                    upstream_url,
                                    format!("details-upstream-url-{id}"),
                                    cx,
                                ))
                                .child(address_row(
                                    &palette,
                                    "本项目",
                                    html_url.clone(),
                                    Some(html_url.clone()),
                                    format!("details-repo-url-{id}"),
                                    cx,
                                ))
                                .when_some(row.homepage.clone(), |this, homepage| {
                                    let url = homepage.to_string();
                                    let label = format::homepage_label(&homepage)
                                        .unwrap_or_else(|| homepage.to_string());
                                    this.child(address_row(
                                        &palette,
                                        "主页",
                                        label,
                                        Some(url),
                                        format!("details-homepage-{id}"),
                                        cx,
                                    ))
                                });
                            if glass && !figma {
                                links
                                    .p(px(12.))
                                    .rounded(px(palette.tile_radius_lg()))
                                    .bg(palette.surface2)
                            } else {
                                links
                            }
                        }),
                ),
        )
        .child({
            let actions = div()
                .flex()
                .items_center()
                .gap(px(8.))
                .child(
                    div().flex_1().min_w_0().child(widgets::with_icon_probe(
                        widgets::icon_text_button(
                            "details-open",
                            "details-open",
                            IconName::SquareArrowOutUpRight,
                            "打开",
                            &palette,
                            widgets::Tone::Secondary,
                            false,
                        )
                        .w_full()
                        .tooltip(widgets::text_tooltip(
                            "在浏览器中打开仓库，右键可选择浏览器",
                        ))
                        .on_click(cx.listener(move |this, _, _, cx| this.open_url(&html_url, cx)))
                        .on_mouse_down(
                            MouseButton::Right,
                            cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                                cx.stop_propagation();
                                this.open_link_menu(Some(menu_url.clone()), event.position, cx);
                            }),
                        ),
                        "details-open",
                    )),
                )
                .child(
                    div().flex_1().min_w_0().child(widgets::with_icon_probe(
                        widgets::icon_text_button(
                            "details-check",
                            "details-check",
                            IconName::ListCheck,
                            "检查",
                            &palette,
                            widgets::Tone::Secondary,
                            busy_check,
                        )
                        .disabled(actions_disabled)
                        .w_full()
                        .tooltip(widgets::text_tooltip("检查此仓库的上游状态"))
                        .on_click(cx.listener(move |this, _, _, cx| this.check_single(id, cx))),
                        "details-check",
                    )),
                )
                .child(
                    div().flex_1().min_w_0().child(widgets::with_icon_probe(
                        widgets::icon_text_button(
                            "details-sync",
                            "details-sync",
                            IconName::GitFork,
                            "同步",
                            &palette,
                            if figma {
                                widgets::Tone::Select
                            } else {
                                widgets::Tone::Primary
                            },
                            busy_sync,
                        )
                        .disabled(actions_disabled)
                        .w_full()
                        .tooltip(widgets::text_tooltip("同步此 Fork 的默认分支"))
                        .on_click(cx.listener(move |this, _, _, cx| this.sync_single(id, cx))),
                        "details-sync",
                    )),
                );
            if glass {
                div().p(px(12.)).flex().items_center().child(
                    palette.glass_bar(actions.w_full().p(px(6.)), palette.shape.control_radius),
                )
            } else {
                actions
                    .px(px(12.))
                    .py(px(if figma { 12. } else { 10. }))
                    .border_t_1()
                    .border_color(palette.hairline)
            }
        })
        .child(details_splitter(app, &palette, cx))
        .into_any_element()
}

/// Nomos 检查器：没有卡片与封面；24 Light 仓库名 + 编号式眉题、单色状态行、细体描述、
/// 参数表（左列石墨灰标签 / 右列正文 / 发丝线分行）、链接行与三枚胶囊按钮
/// （打开 / 检查为发丝细框，同步为蓝钢细框主行动）。
/// 纸墨详情（横线正文 Ruled Body + 页码抬头）：无卡片，名称做大标题，参数排在 30pt 横线纸上，
/// 字坐在线上；链接为墨色下划线；底部 Paper 实底按钮条不让正文露出。
fn remarkable_details(
    app: &ForkSyncApp,
    palette: &Palette,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let Some(rm) = palette.remarkable else {
        return div().into_any_element();
    };
    let Some(row) = app.detail_repo() else {
        return div()
            .size_full()
            .flex()
            .flex_col()
            .overflow_hidden()
            .child(widgets::empty_state(
                palette,
                IconName::Inbox,
                "选择仓库",
                "单击列表中的仓库查看详细信息、上游状态与操作。",
                None,
            ))
            .into_any_element();
    };
    let status = app.status_of(row.id);
    let status_kind = status
        .map(|status| status.kind)
        .unwrap_or(StatusKind::Unknown);
    let behind = status.map(|status| status.behind).unwrap_or(0);
    let status_text = status
        .map(|status| status.text.to_string())
        .unwrap_or_else(|| "未检查".into());
    let detail = status.and_then(|status| status.detail.clone());
    let id = row.id;
    let busy_check =
        app.checking && status.is_some_and(|status| status.kind == StatusKind::Checking);
    let busy_sync = app.syncing && app.sync_selected.contains(&id);
    let actions_disabled = app.checking || app.syncing;
    let html_url = row.html_url.to_string();
    let menu_url = html_url.clone();
    let upstream_url = row
        .parent_full_name
        .as_ref()
        .map(|name| format!("https://github.com/{name}"));
    let language = row
        .language
        .as_ref()
        .map(|language| language.to_string())
        .unwrap_or_else(|| "—".into());
    let updated = row
        .latest_commit_at
        .map_or_else(|| "—".to_owned(), format::absolute_time);
    let data = app.table_data();
    let position = data
        .cells
        .iter()
        .position(|cell| cell.id == id)
        .map_or(1, |index| index + 1);
    let total_visible = data.cells.len().max(1);
    let folio_no = format!("No. {position:02} / {total_visible}");

    let header = div()
        .flex_shrink_0()
        .flex()
        .flex_col()
        .gap(px(5.))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(crate::ui::remarkable::note_label(palette, "仓库笔记"))
                .child(
                    div()
                        .font_family(crate::ui::remarkable::serif())
                        .text_size(theme::font(14.))
                        .line_height(relative(1.2))
                        .text_color(rm.graphite)
                        .child(folio_no),
                ),
        )
        .child(
            div()
                .min_w(px(0.))
                .flex()
                .items_center()
                .gap(px(9.))
                .child(
                    Icon::new(if row.fork {
                        IconName::GitFork
                    } else {
                        IconName::Book
                    })
                    .size(px(18.))
                    .flex_shrink_0()
                    .text_color(rm.graphite),
                )
                .child(
                    div()
                        .min_w(px(0.))
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .font_family(crate::ui::remarkable::serif())
                        .text_size(theme::font(25.))
                        .font_weight(FontWeight::LIGHT)
                        .line_height(relative(1.2))
                        .text_color(rm.ink)
                        .child(row.name.to_string()),
                ),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .text_size(theme::font(12.5))
                .text_color(rm.graphite)
                .child(format!("@{}", row.owner))
                .when(row.fork, |this| {
                    this.child(div().text_color(palette.ink3).child("·"))
                        .child(div().text_color(rm.graphite).child("Fork"))
                })
                .when(row.archived, |this| {
                    this.child(div().text_color(palette.ink3).child("·"))
                        .child(div().text_color(rm.graphite).child("已归档"))
                }),
        )
        .child(
            div()
                .text_size(theme::font(13.))
                .line_height(relative(1.6))
                .text_color(rm.graphite)
                .child(if row.description.is_empty() {
                    "暂无描述".to_owned()
                } else {
                    row.description.to_string()
                }),
        )
        .child(
            div()
                .pt(px(2.))
                .flex()
                .items_center()
                .gap(px(7.))
                .text_size(theme::font(13.))
                .text_color(rm.ink)
                .child(widgets::status_symbol(palette, status_kind, behind, 12.))
                .child(status_text.clone()),
        );

    // 横线正文：行容器严格 30px 高、文字底部对齐，横线画在每行底部上方 1px 处，让基线落在纸上。
    let field_row = |label: &'static str, value: AnyElement| {
        div()
            .h(px(crate::ui::remarkable::RULE_GAP))
            .px(px(14.))
            .flex()
            .items_end()
            .pb(px(4.))
            .child(
                div()
                    .w(px(74.))
                    .flex_shrink_0()
                    .pb(px(1.))
                    .text_size(theme::font(11.5))
                    .line_height(relative(1.3))
                    .text_color(rm.graphite)
                    .child(label),
            )
            .child(
                div()
                    .min_w(px(0.))
                    .flex_1()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .text_size(theme::font(13.))
                    .line_height(relative(1.3))
                    .text_color(rm.ink)
                    .child(value),
            )
    };
    let serif_val = |text: String| {
        div()
            .font_family(crate::ui::remarkable::serif())
            .text_size(theme::font(14.))
            .text_color(rm.ink)
            .child(text)
            .into_any_element()
    };
    let fields = div()
        .flex()
        .flex_col()
        .child(field_row(
            "状态",
            div().child(status_text.clone()).into_any_element(),
        ))
        .child(field_row(
            "默认分支",
            div()
                .child(row.default_branch.to_string())
                .into_any_element(),
        ))
        .child(field_row("语言", div().child(language).into_any_element()))
        .child(field_row("Stars", serif_val(row.stars.to_string())))
        .child(field_row(
            "最近提交",
            div()
                .text_size(theme::font(12.))
                .child(updated)
                .into_any_element(),
        ))
        .child(field_row(
            "上游仓库",
            div()
                .text_size(theme::font(12.))
                .child(
                    row.parent_full_name
                        .as_ref()
                        .map(|name| name.to_string())
                        .unwrap_or_else(|| "—".into()),
                )
                .into_any_element(),
        ));
    let ruled_page = crate::ui::remarkable::paper_sheet(
        palette,
        crate::ui::remarkable::Template::Ruled {
            gap: crate::ui::remarkable::RULE_GAP,
            start_y: crate::ui::remarkable::RULE_GAP - 1.,
        },
        div().pt(px(2.)).pb(px(2.)).child(fields),
    );

    let links = div()
        .flex()
        .flex_col()
        .border_t_1()
        .border_color(palette.hairline)
        .child(remarkable_link_row(
            palette,
            "上游仓库",
            row.parent_full_name
                .as_ref()
                .map(|name| name.to_string())
                .unwrap_or_else(|| "—".into()),
            upstream_url,
            format!("details-upstream-url-{id}"),
            cx,
        ))
        .child(remarkable_link_row(
            palette,
            "本项目",
            row.full_name.to_string(),
            Some(html_url.clone()),
            format!("details-repo-url-{id}"),
            cx,
        ))
        .when_some(row.homepage.clone(), |this, homepage| {
            let url = homepage.to_string();
            let label = format::homepage_label(&homepage).unwrap_or_else(|| homepage.to_string());
            this.child(remarkable_link_row(
                palette,
                "主页",
                label,
                Some(url),
                format!("details-homepage-{id}"),
                cx,
            ))
        });

    div()
        .relative()
        .size_full()
        .flex()
        .flex_col()
        .overflow_hidden()
        .pt(px(2.))
        .child(header)
        .child(
            div()
                .flex_1()
                .min_h_0()
                .overflow_y_scrollbar()
                .pt(px(11.))
                .pb(px(12.))
                .flex()
                .flex_col()
                .gap(px(14.))
                .when_some(detail, |this, detail| {
                    this.child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(6.))
                            .child(crate::ui::remarkable::note_label(palette, "状态批注"))
                            .child(
                                div()
                                    .pl(px(10.))
                                    .border_l_2()
                                    .border_color(palette.hairline_strong)
                                    .text_size(theme::font(12.5))
                                    .line_height(relative(1.55))
                                    .text_color(rm.graphite)
                                    .child(detail.to_string()),
                            ),
                    )
                })
                .child(ruled_page)
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(8.))
                        .child(crate::ui::remarkable::note_label(palette, "链接"))
                        .child(links),
                ),
        )
        .child(
            div()
                .flex_shrink_0()
                .pt(px(12.))
                .border_t_1()
                .border_color(palette.hairline)
                .bg(palette.canvas)
                .flex()
                .items_center()
                .gap(px(8.))
                .child(
                    div().flex_1().min_w(px(0.)).child(widgets::with_icon_probe(
                        widgets::icon_text_button(
                            "details-open",
                            "details-open",
                            IconName::SquareArrowOutUpRight,
                            "打开",
                            palette,
                            widgets::Tone::Secondary,
                            false,
                        )
                        .w_full()
                        .tooltip(widgets::text_tooltip(
                            "在浏览器中打开仓库，右键可选择浏览器",
                        ))
                        .on_click(cx.listener(move |this, _, _, cx| this.open_url(&html_url, cx)))
                        .on_mouse_down(
                            MouseButton::Right,
                            cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                                cx.stop_propagation();
                                this.open_link_menu(Some(menu_url.clone()), event.position, cx);
                            }),
                        ),
                        "details-open",
                    )),
                )
                .child(
                    div().flex_1().min_w(px(0.)).child(widgets::with_icon_probe(
                        widgets::icon_text_button(
                            "details-check",
                            "details-check",
                            IconName::ListCheck,
                            "检查",
                            palette,
                            widgets::Tone::Secondary,
                            busy_check,
                        )
                        .disabled(actions_disabled)
                        .w_full()
                        .tooltip(widgets::text_tooltip("检查此仓库的上游状态"))
                        .on_click(cx.listener(move |this, _, _, cx| this.check_single(id, cx))),
                        "details-check",
                    )),
                )
                .child(
                    div().flex_1().min_w(px(0.)).child(widgets::with_icon_probe(
                        widgets::icon_text_button(
                            "details-sync",
                            "details-sync",
                            IconName::GitFork,
                            "同步",
                            palette,
                            widgets::Tone::Primary,
                            busy_sync,
                        )
                        .disabled(actions_disabled)
                        .w_full()
                        .tooltip(widgets::text_tooltip("同步此 Fork 的默认分支"))
                        .on_click(cx.listener(move |this, _, _, cx| this.sync_single(id, cx))),
                        "details-sync",
                    )),
                ),
        )
        .child(details_splitter(app, palette, cx))
        .into_any_element()
}

/// 纸墨链接行：30pt 行高、发丝横线、左 Graphite 标签、右墨色下划线链接（点击打开、右键选浏览器）。
fn remarkable_link_row(
    palette: &Palette,
    label: &'static str,
    text: String,
    url: Option<String>,
    element_id: String,
    cx: &mut Context<ForkSyncApp>,
) -> Div {
    let value = div()
        .id(SharedString::from(element_id))
        .min_w(px(0.))
        .flex_1()
        .overflow_hidden()
        .whitespace_nowrap()
        .text_ellipsis()
        .text_size(theme::font(12.5))
        .line_height(relative(1.4));
    let value = match url {
        Some(url) => {
            let open = url.clone();
            let menu = url.clone();
            value
                .text_color(palette.ink)
                .underline()
                .cursor_pointer()
                .hover(move |style| style.text_color(palette.ink2))
                .tooltip(widgets::text_tooltip(url))
                .on_click(cx.listener(move |this, _, _, cx| this.open_url(&open, cx)))
                .on_mouse_down(
                    MouseButton::Right,
                    cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                        cx.stop_propagation();
                        this.open_link_menu(Some(menu.clone()), event.position, cx);
                    }),
                )
                .child(text)
        }
        None => value.text_color(palette.ink3).child(text),
    };
    div()
        .min_h(px(34.))
        .py(px(7.))
        .flex()
        .items_center()
        .gap(px(10.))
        .border_b_1()
        .border_color(
            palette
                .remarkable
                .map_or(palette.hairline, |skin| skin.rule),
        )
        .child(
            div()
                .w(px(74.))
                .flex_shrink_0()
                .text_size(theme::font(11.5))
                .line_height(relative(1.35))
                .text_color(palette.ink2)
                .child(label),
        )
        .child(value)
}

fn nomos_details(
    app: &ForkSyncApp,
    palette: &Palette,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let Some(nomos) = palette.nomos else {
        return div().into_any_element();
    };
    let Some(row) = app.detail_repo() else {
        return div()
            .size_full()
            .flex()
            .flex_col()
            .overflow_hidden()
            .child(widgets::empty_state(
                palette,
                IconName::Inbox,
                "选择仓库",
                "单击列表中的仓库查看详细信息、上游状态与操作。",
                None,
            ))
            .into_any_element();
    };
    let status = app.status_of(row.id);
    let status_kind = status
        .map(|status| status.kind)
        .unwrap_or(StatusKind::Unknown);
    let behind = status.map(|status| status.behind).unwrap_or(0);
    let status_text = status
        .map(|status| status.text.to_string())
        .unwrap_or_else(|| "未检查".into());
    let detail = status.and_then(|status| status.detail.clone());
    let id = row.id;
    let busy_check =
        app.checking && status.is_some_and(|status| status.kind == StatusKind::Checking);
    let busy_sync = app.syncing && app.sync_selected.contains(&id);
    let actions_disabled = app.checking || app.syncing;
    let html_url = row.html_url.to_string();
    let menu_url = html_url.clone();
    let upstream_url = row
        .parent_full_name
        .as_ref()
        .map(|name| format!("https://github.com/{name}"));
    let language = row
        .language
        .as_ref()
        .map(|language| language.to_string())
        .unwrap_or_else(|| "—".into());
    let updated = row
        .latest_commit_at
        .map_or_else(|| "—".to_owned(), format::absolute_time);

    let header = div()
        .flex_shrink_0()
        .flex()
        .flex_col()
        .gap(px(8.))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(crate::ui::nomos::eyebrow(palette, "仓库详情 · REPOSITORY"))
                .child(crate::ui::nomos::eyebrow(
                    palette,
                    if row.private { "PRIVATE" } else { "PUBLIC" },
                )),
        )
        .child(
            div()
                .text_size(theme::font(23.))
                .font_weight(FontWeight::LIGHT)
                .line_height(relative(1.25))
                .text_color(palette.ink)
                .child(row.full_name.to_string()),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(7.))
                .text_size(theme::font(12.5))
                .text_color(palette.ink2)
                .child(format!("@{}", row.owner))
                .when(row.fork, |this| {
                    this.child(div().text_color(palette.ink3).child("·"))
                        .child(div().text_color(palette.ink2).child("Fork"))
                })
                .when(row.archived, |this| {
                    this.child(div().text_color(palette.ink3).child("·"))
                        .child(div().text_color(palette.ink2).child("已归档"))
                }),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(7.))
                .text_size(theme::font(13.))
                .text_color(palette.ink2)
                .child(widgets::status_symbol(palette, status_kind, behind, 12.))
                .child(status_text.clone()),
        )
        .child(
            div()
                .text_size(theme::font(13.))
                .line_height(relative(1.6))
                .text_color(if row.description.is_empty() {
                    palette.ink3
                } else {
                    palette.ink2
                })
                .child(if row.description.is_empty() {
                    "暂无描述".to_owned()
                } else {
                    row.description.to_string()
                }),
        );

    let mut fields = div().flex().flex_col();
    fields = fields
        .child(crate::ui::nomos::caliber_row(
            palette,
            "状态",
            status_text.clone(),
        ))
        .child(crate::ui::nomos::caliber_row(
            palette,
            "默认分支",
            row.default_branch.to_string(),
        ))
        .child(crate::ui::nomos::caliber_row(palette, "语言", language))
        .child(crate::ui::nomos::caliber_row(
            palette,
            "Stars",
            row.stars.to_string(),
        ))
        .child(crate::ui::nomos::caliber_row(palette, "最近提交", updated))
        .child(crate::ui::nomos::caliber_row(
            palette,
            "上游仓库",
            row.parent_full_name
                .as_ref()
                .map(|name| name.to_string())
                .unwrap_or_else(|| "—".into()),
        ));

    let links = div()
        .flex()
        .flex_col()
        .border_t_1()
        .border_color(nomos.rule_soft)
        .child(nomos_link_row(
            palette,
            "上游仓库",
            row.parent_full_name
                .as_ref()
                .map(|name| name.to_string())
                .unwrap_or_else(|| "—".into()),
            upstream_url,
            format!("details-upstream-url-{id}"),
            cx,
        ))
        .child(nomos_link_row(
            palette,
            "本项目",
            row.full_name.to_string(),
            Some(html_url.clone()),
            format!("details-repo-url-{id}"),
            cx,
        ))
        .when_some(row.homepage.clone(), |this, homepage| {
            let url = homepage.to_string();
            let label = format::homepage_label(&homepage).unwrap_or_else(|| homepage.to_string());
            this.child(nomos_link_row(
                palette,
                "主页",
                label,
                Some(url),
                format!("details-homepage-{id}"),
                cx,
            ))
        });

    div()
        .relative()
        .size_full()
        .flex()
        .flex_col()
        .overflow_hidden()
        .child(header)
        .child(
            div()
                .flex_1()
                .min_h_0()
                .overflow_y_scrollbar()
                .pt(px(14.))
                .pb(px(14.))
                .flex()
                .flex_col()
                .gap(px(18.))
                .when_some(detail, |this, detail| {
                    this.child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(8.))
                            .child(widgets::section_label(palette, "状态详情"))
                            .child(
                                div()
                                    .pl(px(10.))
                                    .border_l_1()
                                    .border_color(nomos.rule)
                                    .text_size(theme::font(12.5))
                                    .line_height(relative(1.55))
                                    .text_color(palette.ink2)
                                    .child(detail.to_string()),
                            ),
                    )
                })
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(8.))
                        .child(widgets::section_label(palette, "参数 · CALIBER"))
                        .child(fields),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(8.))
                        .child(widgets::section_label(palette, "链接 · LINKS"))
                        .child(links),
                ),
        )
        .child(
            div()
                .flex_shrink_0()
                .pt(px(12.))
                .border_t_1()
                .border_color(nomos.rule)
                .flex()
                .items_center()
                .gap(px(8.))
                .child(
                    div().flex_1().min_w(px(0.)).child(widgets::with_icon_probe(
                        widgets::icon_text_button(
                            "details-open",
                            "details-open",
                            IconName::SquareArrowOutUpRight,
                            "打开",
                            palette,
                            widgets::Tone::Secondary,
                            false,
                        )
                        .w_full()
                        .tooltip(widgets::text_tooltip(
                            "在浏览器中打开仓库，右键可选择浏览器",
                        ))
                        .on_click(cx.listener(move |this, _, _, cx| this.open_url(&html_url, cx)))
                        .on_mouse_down(
                            MouseButton::Right,
                            cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                                cx.stop_propagation();
                                this.open_link_menu(Some(menu_url.clone()), event.position, cx);
                            }),
                        ),
                        "details-open",
                    )),
                )
                .child(
                    div().flex_1().min_w(px(0.)).child(widgets::with_icon_probe(
                        widgets::icon_text_button(
                            "details-check",
                            "details-check",
                            IconName::ListCheck,
                            "检查",
                            palette,
                            widgets::Tone::Secondary,
                            busy_check,
                        )
                        .disabled(actions_disabled)
                        .w_full()
                        .tooltip(widgets::text_tooltip("检查此仓库的上游状态"))
                        .on_click(cx.listener(move |this, _, _, cx| this.check_single(id, cx))),
                        "details-check",
                    )),
                )
                .child(
                    div().flex_1().min_w(px(0.)).child(widgets::with_icon_probe(
                        widgets::icon_text_button(
                            "details-sync",
                            "details-sync",
                            IconName::GitFork,
                            "同步",
                            palette,
                            widgets::Tone::Primary,
                            busy_sync,
                        )
                        .disabled(actions_disabled)
                        .w_full()
                        .tooltip(widgets::text_tooltip("同步此 Fork 的默认分支"))
                        .on_click(cx.listener(move |this, _, _, cx| this.sync_single(id, cx))),
                        "details-sync",
                    )),
                ),
        )
        .child(details_splitter(app, palette, cx))
        .into_any_element()
}

/// Monzo 详情（DESIGN.md §5 detail + §8.4 合并三块，拒绝卡片汤）：
/// ① 画布上直接排的身份区（圆头像、名称、超大 MoneyText、状态胶囊，不另套白卡）；
/// ② 「同屏对比」趋势白卡（14 圆头柱，当前选中为珊瑚柱并标数值）；
/// ③ 一张合并账本白卡（为什么落后 / 这是什么 / 来源 / 更新四段，发丝线分隔，slate 13 组标题）。
/// 底部是 canvas 渐隐托底上的珊瑚胶囊主按钮 + 白胶囊「打开」「检查」，保留详情拖拽把手。
fn monzo_details(
    app: &ForkSyncApp,
    palette: &Palette,
    _window: &mut Window,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    use crate::ui::monzo;

    let Some(monzo) = palette.monzo else {
        return div().into_any_element();
    };
    let top_bar = div()
        .flex_shrink_0()
        .px(px(16.))
        .pt(px(4.))
        .pb(px(6.))
        .flex()
        .items_center()
        .justify_between()
        .font_family(monzo::sans())
        .child(
            div()
                .text_size(theme::font(12.5))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(palette.ink2)
                .child("仓库账本 · 详情"),
        )
        .child(
            div()
                .id("monzo-details-close")
                .size(px(28.))
                .rounded_full()
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .text_color(palette.ink2)
                .hover(move |style| style.bg(palette.hover).text_color(palette.ink))
                .tooltip(widgets::text_tooltip("收起详情栏"))
                .on_click(cx.listener(|this, _, window, cx| {
                    this.toggle_details(window, cx);
                }))
                .child(Icon::new(IconName::PanelRight).size(px(15.))),
        );

    let Some(row) = app.detail_repo() else {
        return div()
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .overflow_hidden()
            .child(top_bar)
            .child(div().flex_1().min_h_0().child(widgets::empty_state(
                palette,
                IconName::Inbox,
                "选择仓库",
                "单击列表中的仓库，在账本里查看状态与同步操作。",
                None,
            )))
            .child(details_splitter(app, palette, cx))
            .into_any_element();
    };

    let status = app.status_of(row.id);
    let status_kind = status
        .map(|status| status.kind)
        .unwrap_or(StatusKind::Unknown);
    let behind = status.map(|status| status.behind).unwrap_or(0);
    let ahead = status.map(|status| status.ahead).unwrap_or(0);
    let status_text = status
        .map(|status| status.text.to_string())
        .unwrap_or_else(|| "未检查".into());
    let detail_note = status
        .and_then(|status| status.detail.as_ref())
        .map(|text| text.to_string());
    let id = row.id;
    let busy_check =
        app.checking && status.is_some_and(|status| status.kind == StatusKind::Checking);
    let busy_sync = app.syncing && app.sync_selected.contains(&id);
    let actions_disabled = app.checking || app.syncing;
    let html_url = row.html_url.to_string();
    let menu_url = html_url.clone();
    let upstream_url = row
        .parent_full_name
        .as_ref()
        .map(|name| format!("https://github.com/{name}"));
    let language = row
        .language
        .as_ref()
        .map(|language| language.to_string())
        .unwrap_or_else(|| "—".into());
    let updated = row
        .latest_commit_at
        .map_or_else(|| "—".to_owned(), format::absolute_time);
    let description = if row.description.trim().is_empty() {
        "暂无仓库描述。".to_owned()
    } else {
        row.description.to_string()
    };
    let branch = row.default_branch.to_string();
    let parent_name = row.parent_full_name.as_ref().map(|name| name.to_string());
    let parent_branch = row
        .parent_default_branch
        .as_ref()
        .map(|branch| branch.to_string())
        .unwrap_or_else(|| "—".into());
    let visibility = if row.archived {
        "已归档"
    } else if row.private {
        "私有"
    } else {
        "公开"
    };

    // 趋势柱数据：优先取当前列表里真实 `behind > 0` 的 13 个其他仓库（不足再补其它仓库），
    // 末柱为当前选中仓库（共 14 根），不伪造历史、也不让对比柱全塌成零值小点。
    let table_data = app.table_data();
    let behind_of = |cell_id: u64| {
        table_data
            .statuses
            .get(&cell_id)
            .map_or(0, |status| status.behind)
    };
    let mut others: Vec<u32> = table_data
        .cells
        .iter()
        .filter(|cell| cell.id != id && behind_of(cell.id) > 0)
        .take(13)
        .map(|cell| behind_of(cell.id))
        .collect();
    if others.len() < 13 {
        for cell in table_data.cells.iter().filter(|cell| cell.id != id) {
            if others.len() >= 13 {
                break;
            }
            others.push(behind_of(cell.id));
        }
    }
    others.resize(13, 0);
    others.push(behind);

    // ① 身份区（画布直排，无白卡）。
    let identity = div()
        .w_full()
        .flex()
        .flex_col()
        .items_center()
        .text_center()
        .pt(px(0.))
        .pb(px(2.))
        .child(monzo::avatar(
            palette,
            &row.name,
            if row.fork {
                IconName::GitFork
            } else {
                IconName::Book
            },
            60.,
        ))
        .child(
            div()
                .mt(px(7.))
                .max_w(px(300.))
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .font_family(monzo::display())
                .text_size(theme::font(22.))
                .font_weight(FontWeight::BOLD)
                .line_height(relative(1.2))
                .text_color(palette.ink)
                .child(row.name.to_string()),
        )
        .child(
            div()
                .mt(px(1.))
                .font_family(monzo::sans())
                .text_size(theme::font(12.5))
                .text_color(palette.ink2)
                .child(format!("@{}", row.owner)),
        )
        .child(div().mt(px(4.)).flex().justify_center().child(monzo::money(
            behind.to_string(),
            "次落后",
            40.,
            palette.ink,
        )))
        .child(
            div()
                .mt(px(8.))
                .flex()
                .items_center()
                .justify_center()
                .gap(px(8.))
                .child(
                    div()
                        .h(px(26.))
                        .px(px(11.))
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .rounded(px(999.))
                        .bg(monzo.glass_pill)
                        .font_family(monzo::sans())
                        .text_size(theme::font(12.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(palette.components.nav_selected_fg)
                        .child(widgets::dot(palette.status(status_kind), 6.))
                        .child(status_text.clone()),
                )
                .child(
                    div()
                        .h(px(26.))
                        .px(px(11.))
                        .flex()
                        .items_center()
                        .rounded(px(999.))
                        .bg(palette.surface1)
                        .font_family(monzo::sans())
                        .text_size(theme::font(12.))
                        .text_color(palette.ink2)
                        .child(branch.clone()),
                ),
        );

    // ② 趋势白卡。
    let trend_card = palette
        .card(div().w_full().p(px(14.)).flex().flex_col().gap(px(8.)))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .font_family(monzo::sans())
                .child(
                    div()
                        .text_size(theme::font(13.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(palette.ink2)
                        .child("同屏对比 · 落后提交"),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(5.))
                        .text_size(theme::font(11.5))
                        .text_color(palette.ink2)
                        .child(widgets::dot(monzo.coral, 6.))
                        .child("当前选中"),
                ),
        )
        .child(monzo::trend_bars(palette, &others, 78.))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .font_family(monzo::sans())
                .text_size(theme::font(11.))
                .text_color(palette.ink3)
                .child("同屏 13 个仓库（优先落后）")
                .child("当前选中仓库"),
        );

    // ③ 一张合并账本白卡：四段发丝线分隔，组标题 slate 13。
    let kv_row = |label: &str, value: SharedString| {
        div()
            .w_full()
            .py(px(4.))
            .flex()
            .items_center()
            .justify_between()
            .gap(px(12.))
            .font_family(monzo::sans())
            .text_size(theme::font(13.))
            .child(
                div()
                    .flex_shrink_0()
                    .text_color(palette.ink2)
                    .child(label.to_owned()),
            )
            .child(
                div()
                    .min_w_0()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(palette.ink)
                    .child(value),
            )
    };
    let section = |title: &str, body: AnyElement, divider: bool| {
        div()
            .w_full()
            .py(px(13.))
            .flex()
            .flex_col()
            .gap(px(6.))
            .font_family(monzo::sans())
            .when(divider, |this| {
                this.border_b_1().border_color(palette.hairline)
            })
            .child(
                div()
                    .text_size(theme::font(13.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(palette.ink2)
                    .child(title.to_owned()),
            )
            .child(body)
    };
    let why_body = div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(5.))
        .child(
            div()
                .font_family(monzo::sans())
                .text_size(theme::font(13.5))
                .line_height(relative(1.55))
                .text_color(palette.ink)
                .child(if behind > 0 {
                    format!("默认分支落后上游 {behind} 个提交，本地领先 {ahead} 个提交。")
                } else {
                    format!("{status_text} · 本地领先 {ahead} 个提交。")
                }),
        )
        .when_some(detail_note, |this, note| {
            this.child(
                div()
                    .font_family(monzo::sans())
                    .text_size(theme::font(12.5))
                    .line_height(relative(1.5))
                    .text_color(palette.ink2)
                    .child(note),
            )
        });
    let what_body = div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(5.))
        .child(
            div()
                .font_family(monzo::sans())
                .text_size(theme::font(13.5))
                .line_height(relative(1.55))
                .text_color(palette.ink)
                .child(description),
        )
        .child(
            div()
                .font_family(monzo::sans())
                .text_size(theme::font(12.5))
                .text_color(palette.ink2)
                .child(format!(
                    "语言 {} · Stars {} · {}",
                    language, row.stars, visibility
                )),
        );
    let source_body = div()
        .w_full()
        .flex()
        .flex_col()
        .child(kv_row("默认分支", branch.into()))
        .when_some(parent_name.clone(), |this, name| {
            this.child(kv_row("上游仓库", name.into()))
        })
        .child(kv_row("上游分支", parent_branch.into()))
        .when_some(upstream_url.clone(), |this, url| {
            let url_for_click = url.clone();
            this.child(
                div()
                    .id("monzo-source-link")
                    .py(px(4.))
                    .flex()
                    .items_center()
                    .justify_end()
                    .gap(px(4.))
                    .font_family(monzo::sans())
                    .text_size(theme::font(12.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(palette.ink)
                    .cursor_pointer()
                    .hover(move |style| style.text_color(monzo.coral_ink))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.open_url(&url_for_click, cx);
                    }))
                    .child("打开上游仓库")
                    .child(
                        Icon::new(IconName::SquareArrowOutUpRight)
                            .size(px(12.))
                            .text_color(palette.ink2),
                    ),
            )
        });
    let meta_body = div()
        .w_full()
        .flex()
        .flex_col()
        .child(kv_row("最近提交", updated.into()))
        .child(kv_row("仓库编号", format!("GH-{}", row.id).into()))
        .child(kv_row("可见性", visibility.to_owned().into()));

    let ledger_card = palette
        .card(div().w_full().px(px(16.)).py(px(2.)).flex().flex_col())
        .child(section("为什么落后", why_body.into_any_element(), true))
        .child(section("这是什么", what_body.into_any_element(), true))
        .child(section("来源", source_body.into_any_element(), true))
        .child(section("更新与属性", meta_body.into_any_element(), false));

    let scroll_body = div().flex_1().min_h_0().overflow_y_scrollbar().child(
        div()
            .w_full()
            .px(px(16.))
            .pb(px(8.))
            .flex()
            .flex_col()
            .gap(px(14.))
            .child(identity)
            .child(trend_card)
            .child(ledger_card),
    );

    let sync_label = if busy_sync {
        "同步中…"
    } else {
        "同步此仓库"
    };
    let coral_button = div()
        .id("details-sync")
        .w_full()
        .h(px(40.))
        .flex()
        .items_center()
        .justify_center()
        .gap(px(7.))
        .rounded(px(999.))
        .bg(monzo.coral)
        .font_family(monzo::sans())
        .text_size(theme::font(13.5))
        .font_weight(FontWeight::SEMIBOLD)
        .whitespace_nowrap()
        .text_color(monzo.on_coral)
        .when(actions_disabled, |this| this.opacity(0.4))
        .when(!actions_disabled, |this| {
            this.cursor_pointer()
                .hover(move |style| style.bg(theme::mix(monzo.coral, monzo.navy, 0.08)))
                .active(move |style| style.bg(theme::mix(monzo.coral, monzo.navy, 0.16)))
                .on_click(cx.listener(move |this, _, _, cx| this.sync_single(id, cx)))
        })
        .when(busy_sync, |this| {
            this.child(widgets::loading_spinner(
                "details-sync-busy",
                14.,
                monzo.on_coral,
            ))
        })
        .when(!busy_sync, |this| {
            this.child(
                Icon::new(IconName::GitFork)
                    .size(px(15.))
                    .text_color(monzo.on_coral),
            )
        })
        .child(sync_label);

    let footer = monzo::bottom_fade(
        palette,
        div()
            .flex()
            .items_center()
            .gap(px(8.))
            .font_family(monzo::sans())
            .child(
                div()
                    .w(px(78.))
                    .flex_shrink_0()
                    .child(widgets::with_icon_probe(
                        widgets::icon_text_button(
                            "details-open",
                            "details-open",
                            IconName::SquareArrowOutUpRight,
                            "打开",
                            palette,
                            widgets::Tone::Secondary,
                            false,
                        )
                        .w_full()
                        .tooltip(widgets::text_tooltip(
                            "在浏览器中打开仓库，右键可选择浏览器",
                        ))
                        .on_click(cx.listener(move |this, _, _, cx| this.open_url(&html_url, cx)))
                        .on_mouse_down(
                            MouseButton::Right,
                            cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                                cx.stop_propagation();
                                this.open_link_menu(Some(menu_url.clone()), event.position, cx);
                            }),
                        ),
                        "details-open",
                    )),
            )
            .child(
                div()
                    .w(px(78.))
                    .flex_shrink_0()
                    .child(widgets::with_icon_probe(
                        widgets::icon_text_button(
                            "details-check",
                            "details-check",
                            IconName::ListCheck,
                            "检查",
                            palette,
                            widgets::Tone::Secondary,
                            busy_check,
                        )
                        .disabled(actions_disabled)
                        .w_full()
                        .tooltip(widgets::text_tooltip("检查此仓库的上游状态"))
                        .on_click(cx.listener(move |this, _, _, cx| this.check_single(id, cx))),
                        "details-check",
                    )),
            )
            .child(div().flex_1().min_w_0().child(coral_button)),
    );

    div()
        .relative()
        .size_full()
        .min_h_0()
        .flex()
        .flex_col()
        .font_family(monzo::sans())
        .child(top_bar)
        .child(scroll_body)
        .child(footer)
        .child(details_splitter(app, palette, cx))
        .into_any_element()
}

/// IKEA 详情吊牌：1.5pt 墨框竖卡、顶部正中穿绳孔；图标 + 大写品名 + 描述 + 巨号落后数 +
/// 货号框；底部两格自提信息框（默认分支 | 最近提交）；下方为共用分隔线的参数 / 链接表与三枚胶囊按钮。
fn ikea_details(app: &ForkSyncApp, palette: &Palette, cx: &mut Context<ForkSyncApp>) -> AnyElement {
    let Some(ikea) = palette.ikea else {
        return div().into_any_element();
    };
    let Some(row) = app.detail_repo() else {
        return div()
            .size_full()
            .flex()
            .flex_col()
            .overflow_hidden()
            .child(widgets::empty_state(
                palette,
                IconName::Inbox,
                "选择仓库",
                "单击列表中的仓库查看详细信息、上游状态与操作。",
                None,
            ))
            .into_any_element();
    };
    let status = app.status_of(row.id);
    let status_kind = status
        .map(|status| status.kind)
        .unwrap_or(StatusKind::Unknown);
    let behind = status.map(|status| status.behind).unwrap_or(0);
    let status_text = status
        .map(|status| status.text.to_string())
        .unwrap_or_else(|| "未检查".into());
    let detail = status.and_then(|status| status.detail.clone());
    let id = row.id;
    let busy_check =
        app.checking && status.is_some_and(|status| status.kind == StatusKind::Checking);
    let busy_sync = app.syncing && app.sync_selected.contains(&id);
    let actions_disabled = app.checking || app.syncing;
    let html_url = row.html_url.to_string();
    let menu_url = html_url.clone();
    let upstream_url = row
        .parent_full_name
        .as_ref()
        .map(|name| format!("https://github.com/{name}"));
    let language = row
        .language
        .as_ref()
        .map(|language| language.to_string())
        .unwrap_or_else(|| "—".into());
    let updated = row
        .latest_commit_at
        .map_or_else(|| "—".to_owned(), format::absolute_time);
    let tag_ink = if palette.dark { palette.ink } else { ikea.ink };
    let icon = if row.fork {
        IconName::GitFork
    } else {
        IconName::Book
    };

    let mut fields = div().flex().flex_col();
    for (label, value) in [
        ("状态", status_text.clone()),
        ("默认分支", row.default_branch.to_string()),
        ("语言", language),
        ("Stars", row.stars.to_string()),
        (
            "上游仓库",
            row.parent_full_name
                .as_ref()
                .map(|name| name.to_string())
                .unwrap_or_else(|| "—".into()),
        ),
    ] {
        fields = fields.child(ikea_info_row(palette, label, value));
    }
    let links = div()
        .flex()
        .flex_col()
        .child(ikea_link_row(
            palette,
            "上游仓库",
            row.parent_full_name
                .as_ref()
                .map(|name| name.to_string())
                .unwrap_or_else(|| "—".into()),
            upstream_url,
            format!("details-upstream-url-{id}"),
            cx,
        ))
        .child(ikea_link_row(
            palette,
            "本项目",
            row.full_name.to_string(),
            Some(html_url.clone()),
            format!("details-repo-url-{id}"),
            cx,
        ))
        .when_some(row.homepage.clone(), |this, homepage| {
            let url = homepage.to_string();
            let label = format::homepage_label(&homepage).unwrap_or_else(|| homepage.to_string());
            this.child(ikea_link_row(
                palette,
                "主页",
                label,
                Some(url),
                format!("details-homepage-{id}"),
                cx,
            ))
        });

    let card = ikea::frame(
        palette,
        div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .child(
                div()
                    .flex()
                    .justify_center()
                    .pt(px(6.))
                    .child(ikea::tag_hole(palette)),
            )
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scrollbar()
                    .px(px(16.))
                    .pb(px(12.))
                    .flex()
                    .flex_col()
                    .gap(px(12.))
                    .child(
                        div()
                            .flex()
                            .items_start()
                            .gap(px(12.))
                            .child(
                                div()
                                    .size(px(52.))
                                    .flex_shrink_0()
                                    .rounded(px(0.))
                                    .bg(ikea.shelf)
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .child(Icon::new(icon).size(px(28.)).text_color(palette.ink)),
                            )
                            .child(
                                div()
                                    .min_w(px(0.))
                                    .flex_1()
                                    .flex()
                                    .flex_col()
                                    .gap(px(2.))
                                    .child(
                                        div()
                                            .min_w(px(0.))
                                            .overflow_hidden()
                                            .whitespace_nowrap()
                                            .text_ellipsis()
                                            .font_family(theme::display())
                                            .text_size(theme::font(24.))
                                            .font_weight(FontWeight::BOLD)
                                            .line_height(relative(1.1))
                                            .text_color(palette.ink)
                                            .child(row.name.to_uppercase()),
                                    )
                                    .child(
                                        div()
                                            .text_size(theme::font(12.))
                                            .line_height(relative(1.4))
                                            .text_color(palette.ink2)
                                            .child(format!("@{} · {}", row.owner, row.full_name)),
                                    )
                                    .when(row.archived, |this| {
                                        this.child(
                                            div()
                                                .text_size(theme::font(11.))
                                                .font_weight(FontWeight::BOLD)
                                                .text_color(ikea.new)
                                                .child("已归档"),
                                        )
                                    }),
                            ),
                    )
                    .child(
                        div()
                            .text_size(theme::font(13.))
                            .line_height(relative(1.55))
                            .text_color(if row.description.is_empty() {
                                palette.ink3
                            } else {
                                palette.ink2
                            })
                            .child(if row.description.is_empty() {
                                "暂无描述".to_owned()
                            } else {
                                row.description.to_string()
                            }),
                    )
                    .child(
                        div()
                            .flex()
                            .items_end()
                            .justify_between()
                            .gap(px(10.))
                            .pt(px(2.))
                            .child(
                                div()
                                    .min_w(px(0.))
                                    .flex()
                                    .flex_col()
                                    .gap(px(2.))
                                    .child(
                                        div()
                                            .text_size(theme::font(11.5))
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(palette.ink2)
                                            .child("落后上游"),
                                    )
                                    .child(ikea::price(
                                        palette,
                                        behind.to_string(),
                                        "次",
                                        62.,
                                        tag_ink,
                                    )),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .items_end()
                                    .gap(px(3.))
                                    .child(ikea::sku_text(palette, format!("GH-{id}")))
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap(px(5.))
                                            .text_size(theme::font(11.5))
                                            .text_color(palette.ink2)
                                            .child(widgets::status_symbol(
                                                palette,
                                                status_kind,
                                                behind,
                                                11.,
                                            ))
                                            .child(status_text.clone()),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .border_t_1()
                            .border_color(ikea.ink)
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(px(0.))
                                    .px(px(8.))
                                    .py(px(7.))
                                    .flex()
                                    .flex_col()
                                    .gap(px(1.))
                                    .child(
                                        div()
                                            .text_size(theme::font(10.5))
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(palette.ink3)
                                            .child("默认分支"),
                                    )
                                    .child(
                                        div()
                                            .text_size(theme::font(12.5))
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(palette.ink)
                                            .child(row.default_branch.to_string()),
                                    ),
                            )
                            .child(div().w(px(1.)).bg(ikea.ink))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(px(0.))
                                    .px(px(8.))
                                    .py(px(7.))
                                    .flex()
                                    .flex_col()
                                    .gap(px(1.))
                                    .child(
                                        div()
                                            .text_size(theme::font(10.5))
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(palette.ink3)
                                            .child("最近提交"),
                                    )
                                    .child(
                                        div()
                                            .text_size(theme::font(12.))
                                            .line_height(relative(1.3))
                                            .text_color(palette.ink)
                                            .child(updated),
                                    ),
                            ),
                    )
                    .when_some(detail, |this, detail| {
                        this.child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(2.))
                                .child(widgets::section_label(palette, "说明 · NOTE"))
                                .child(
                                    div()
                                        .text_size(theme::font(12.5))
                                        .line_height(relative(1.55))
                                        .text_color(palette.ink2)
                                        .child(detail.to_string()),
                                ),
                        )
                    })
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(2.))
                            .child(widgets::section_label(palette, "参数 · SPEC"))
                            .child(fields),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(2.))
                            .child(widgets::section_label(palette, "链接 · LINKS"))
                            .child(links),
                    ),
            )
            .child(
                div()
                    .flex_shrink_0()
                    .border_t_1()
                    .border_color(ikea.ink)
                    .px(px(12.))
                    .py(px(10.))
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(
                        div().flex_1().min_w(px(0.)).child(widgets::with_icon_probe(
                            widgets::icon_text_button(
                                "details-open",
                                "details-open",
                                IconName::SquareArrowOutUpRight,
                                "打开",
                                palette,
                                widgets::Tone::Secondary,
                                false,
                            )
                            .w_full()
                            .tooltip(widgets::text_tooltip(
                                "在浏览器中打开仓库，右键可选择浏览器",
                            ))
                            .on_click(
                                cx.listener(move |this, _, _, cx| this.open_url(&html_url, cx)),
                            )
                            .on_mouse_down(
                                MouseButton::Right,
                                cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                                    cx.stop_propagation();
                                    this.open_link_menu(Some(menu_url.clone()), event.position, cx);
                                }),
                            ),
                            "details-open",
                        )),
                    )
                    .child(
                        div().flex_1().min_w(px(0.)).child(widgets::with_icon_probe(
                            widgets::icon_text_button(
                                "details-check",
                                "details-check",
                                IconName::ListCheck,
                                "检查",
                                palette,
                                widgets::Tone::Secondary,
                                busy_check,
                            )
                            .disabled(actions_disabled)
                            .w_full()
                            .tooltip(widgets::text_tooltip("检查此仓库的上游状态"))
                            .on_click(cx.listener(move |this, _, _, cx| this.check_single(id, cx))),
                            "details-check",
                        )),
                    )
                    .child(
                        div().flex_1().min_w(px(0.)).child(widgets::with_icon_probe(
                            widgets::icon_text_button(
                                "details-sync",
                                "details-sync",
                                IconName::GitFork,
                                "同步",
                                palette,
                                widgets::Tone::Primary,
                                busy_sync,
                            )
                            .disabled(actions_disabled)
                            .w_full()
                            .tooltip(widgets::text_tooltip("同步此 Fork 的默认分支"))
                            .on_click(cx.listener(move |this, _, _, cx| this.sync_single(id, cx))),
                            "details-sync",
                        )),
                    ),
            ),
    );
    div()
        .relative()
        .size_full()
        .flex()
        .flex_col()
        .overflow_hidden()
        .child(card.flex_1().min_h_0().flex().flex_col())
        .child(details_splitter(app, palette, cx))
        .into_any_element()
}

/// IKEA 参数行：共用 1px 墨线分隔，左列 84px 粗体小标签，右列正文。
fn ikea_info_row(palette: &Palette, label: &'static str, value: String) -> Div {
    let ikea = palette.ikea.expect("ikea palette");
    div()
        .min_h(px(36.))
        .py(px(6.))
        .flex()
        .items_center()
        .gap(px(10.))
        .border_b_1()
        .border_color(ikea.line)
        .child(
            div()
                .w(px(76.))
                .flex_shrink_0()
                .text_size(theme::font(11.5))
                .font_weight(FontWeight::BOLD)
                .text_color(palette.ink3)
                .child(label),
        )
        .child(
            div()
                .min_w(px(0.))
                .flex_1()
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .text_size(theme::font(12.5))
                .line_height(relative(1.35))
                .text_color(palette.ink)
                .child(value),
        )
}

/// IKEA 链接行：蓝字链接（点击打开、右键选浏览器）。
fn ikea_link_row(
    palette: &Palette,
    label: &'static str,
    text: String,
    url: Option<String>,
    element_id: String,
    cx: &mut Context<ForkSyncApp>,
) -> Div {
    let ikea = palette.ikea.expect("ikea palette");
    let value = div()
        .id(SharedString::from(element_id))
        .min_w(px(0.))
        .flex_1()
        .overflow_hidden()
        .whitespace_nowrap()
        .text_ellipsis()
        .text_size(theme::font(12.5))
        .line_height(relative(1.4));
    let value = match url {
        Some(url) => {
            let open = url.clone();
            let menu = url.clone();
            value
                .text_color(ikea.blue)
                .font_weight(FontWeight::BOLD)
                .cursor_pointer()
                .hover(move |style| style.text_color(palette.ink))
                .tooltip(widgets::text_tooltip(url))
                .on_click(cx.listener(move |this, _, _, cx| this.open_url(&open, cx)))
                .on_mouse_down(
                    MouseButton::Right,
                    cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                        cx.stop_propagation();
                        this.open_link_menu(Some(menu.clone()), event.position, cx);
                    }),
                )
                .child(text)
        }
        None => value.text_color(palette.ink3).child(text),
    };
    div()
        .min_h(px(36.))
        .py(px(6.))
        .flex()
        .items_center()
        .gap(px(10.))
        .border_b_1()
        .border_color(ikea.line)
        .child(
            div()
                .w(px(76.))
                .flex_shrink_0()
                .text_size(theme::font(11.5))
                .font_weight(FontWeight::BOLD)
                .text_color(palette.ink3)
                .child(label),
        )
        .child(value)
}

/// Nomos 链接行：40px 参数表行，左 84px 石墨灰标签，右 12.5 蓝钢链接（点击打开、右键选浏览器）。
fn nomos_link_row(
    palette: &Palette,
    label: &'static str,
    text: String,
    url: Option<String>,
    element_id: String,
    cx: &mut Context<ForkSyncApp>,
) -> Div {
    let value = div()
        .id(SharedString::from(element_id))
        .min_w(px(0.))
        .flex_1()
        .overflow_hidden()
        .whitespace_nowrap()
        .text_ellipsis()
        .text_size(theme::font(12.5))
        .line_height(relative(1.4));
    let value = match url {
        Some(url) => {
            let open = url.clone();
            let menu = url.clone();
            value
                .text_color(palette.accent_ink)
                .cursor_pointer()
                .hover(move |style| style.text_color(palette.ink))
                .tooltip(widgets::text_tooltip(url))
                .on_click(cx.listener(move |this, _, _, cx| this.open_url(&open, cx)))
                .on_mouse_down(
                    MouseButton::Right,
                    cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                        cx.stop_propagation();
                        this.open_link_menu(Some(menu.clone()), event.position, cx);
                    }),
                )
                .child(text)
        }
        None => value.text_color(palette.ink3).child(text),
    };
    div()
        .min_h(px(40.))
        .py(px(8.))
        .flex()
        .items_center()
        .gap(px(12.))
        .border_b_1()
        .border_color(
            palette
                .nomos
                .map_or(palette.hairline, |skin| skin.rule_soft),
        )
        .child(
            div()
                .w(px(84.))
                .flex_shrink_0()
                .text_size(theme::font(12.))
                .line_height(relative(1.35))
                .text_color(palette.ink3)
                .child(label),
        )
        .child(value)
}

/// Framework 检查器：sheet 面板 + 发丝线；模块卡图标、等宽 `INSPECTOR` 眉题、17 Semibold
/// 仓库名、料号式 PRIVATE/PUBLIC 标签、规格表链接行与 ink 胶囊操作栏。
fn framework_details(
    app: &ForkSyncApp,
    palette: &Palette,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let Some(row) = app.detail_repo() else {
        return palette
            .card(div().size_full().flex().flex_col().overflow_hidden())
            .child(widgets::empty_state(
                palette,
                IconName::Inbox,
                "选择仓库",
                "单击列表中的仓库查看详细信息、上游状态与操作。",
                None,
            ))
            .into_any_element();
    };
    let status = app.status_of(row.id);
    let status_kind = status
        .map(|status| status.kind)
        .unwrap_or(StatusKind::Unknown);
    let status_text = status
        .map(|status| status.text.to_string())
        .unwrap_or_else(|| "未检查".into());
    let detail = status.and_then(|status| status.detail.clone());
    let id = row.id;
    let busy_check =
        app.checking && status.is_some_and(|status| status.kind == StatusKind::Checking);
    let busy_sync = app.syncing && app.sync_selected.contains(&id);
    let actions_disabled = app.checking || app.syncing;
    let html_url = row.html_url.to_string();
    let menu_url = html_url.clone();
    let upstream_url = row
        .parent_full_name
        .as_ref()
        .map(|name| format!("https://github.com/{name}"));
    let status_color = match status_kind {
        StatusKind::Latest | StatusKind::Synced | StatusKind::Behind | StatusKind::Problem => {
            palette.ink
        }
        StatusKind::Ahead | StatusKind::Checking => palette.ink2,
        StatusKind::Unknown => palette.ink3,
    };

    palette
        .card(
            div()
                .relative()
                .size_full()
                .flex()
                .flex_col()
                .overflow_hidden(),
        )
        .child(
            div()
                .px(px(16.))
                .pt(px(14.))
                .pb(px(12.))
                .border_b_1()
                .border_color(palette.hairline)
                .flex()
                .flex_col()
                .gap(px(8.))
                .child(
                    div()
                        .flex()
                        .items_start()
                        .gap(px(10.))
                        .child(widgets::row_icon(
                            palette,
                            if row.fork {
                                IconName::GitFork
                            } else {
                                IconName::Book
                            },
                            30.,
                            palette.ink,
                        ))
                        .child(
                            div()
                                .min_w(px(0.))
                                .flex_1()
                                .flex()
                                .flex_col()
                                .gap(px(3.))
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap(px(6.))
                                        .child(
                                            div()
                                                .font_family(theme::mono())
                                                .font_weight(FontWeight::MEDIUM)
                                                .text_size(theme::font(10.5))
                                                .line_height(relative(1.2))
                                                .text_color(palette.ink3)
                                                .child("INSPECTOR"),
                                        )
                                        .child(
                                            div()
                                                .text_size(theme::font(11.))
                                                .line_height(relative(1.2))
                                                .text_color(palette.ink3)
                                                .child("零件详情"),
                                        ),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap(px(8.))
                                        .child(
                                            div()
                                                .min_w(px(0.))
                                                .flex_1()
                                                .overflow_hidden()
                                                .whitespace_nowrap()
                                                .text_ellipsis()
                                                .font_family(theme::display())
                                                .text_size(theme::font(
                                                    palette.typography.detail_title_size,
                                                ))
                                                .font_weight(
                                                    palette.weight(
                                                        palette.typography.detail_title_weight,
                                                    ),
                                                )
                                                .line_height(relative(1.2))
                                                .text_color(palette.ink)
                                                .child(row.full_name.to_string()),
                                        )
                                        .child(
                                            div()
                                                .h(px(18.))
                                                .px(px(5.))
                                                .flex()
                                                .items_center()
                                                .flex_shrink_0()
                                                .rounded(px(palette.shape.chip_radius))
                                                .border_1()
                                                .border_color(if row.private {
                                                    palette.ink
                                                } else {
                                                    palette.hairline
                                                })
                                                .bg(if row.private {
                                                    palette.surface2
                                                } else {
                                                    palette.surface1
                                                })
                                                .font_family(theme::mono())
                                                .text_size(theme::font(9.5))
                                                .line_height(relative(1.))
                                                .text_color(palette.ink2)
                                                .child(if row.private {
                                                    "PRIVATE"
                                                } else {
                                                    "PUBLIC"
                                                }),
                                        ),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap(px(6.))
                                        .text_size(theme::font(12.5))
                                        .text_color(status_color)
                                        .child(widgets::framework_status_symbol(
                                            palette,
                                            status_kind,
                                            12.,
                                        ))
                                        .child(
                                            div()
                                                .min_w(px(0.))
                                                .overflow_hidden()
                                                .whitespace_nowrap()
                                                .text_ellipsis()
                                                .child(status_text),
                                        ),
                                ),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(px(6.))
                        .child(widgets::chip(
                            palette,
                            Some(IconName::GitBranch),
                            row.default_branch.to_string(),
                        ))
                        .child(widgets::chip(
                            palette,
                            Some(IconName::Code),
                            row.language
                                .as_ref()
                                .map(|language| language.to_string())
                                .unwrap_or_else(|| "—".into()),
                        ))
                        .child(widgets::chip(
                            palette,
                            Some(IconName::Star),
                            row.stars.to_string(),
                        ))
                        .child(widgets::chip(
                            palette,
                            Some(IconName::Clock),
                            row.latest_commit_at
                                .map_or_else(|| "—".to_owned(), format::absolute_time),
                        )),
                )
                .child(
                    div()
                        .text_size(theme::font(13.))
                        .line_height(relative(1.55))
                        .text_color(if row.description.is_empty() {
                            palette.ink3
                        } else {
                            palette.ink2
                        })
                        .child(if row.description.is_empty() {
                            "暂无描述".to_owned()
                        } else {
                            row.description.to_string()
                        }),
                ),
        )
        .child(
            div()
                .flex_1()
                .min_h_0()
                .overflow_y_scrollbar()
                .px(px(16.))
                .pb(px(14.))
                .flex()
                .flex_col()
                .gap(px(14.))
                .when_some(detail, |this, detail| {
                    this.child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(8.))
                            .child(widgets::section_label(palette, "状态详情"))
                            .child(
                                div()
                                    .px(px(10.))
                                    .py(px(8.))
                                    .flex()
                                    .items_start()
                                    .gap(px(8.))
                                    .rounded(px(palette.shape.segment_track_radius))
                                    .border_1()
                                    .border_color(palette.hairline)
                                    .bg(palette.surface2)
                                    .child(widgets::framework_status_symbol(
                                        palette,
                                        status_kind,
                                        13.,
                                    ))
                                    .child(
                                        div()
                                            .min_w(px(0.))
                                            .flex_1()
                                            .text_size(theme::font(12.5))
                                            .line_height(relative(1.5))
                                            .text_color(palette.ink)
                                            .child(detail.to_string()),
                                    ),
                            ),
                    )
                })
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(6.))
                        .child(widgets::section_label(palette, "链接"))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .border_t_1()
                                .border_color(palette.hairline)
                                .child(framework_address_row(
                                    palette,
                                    "上游仓库",
                                    upstream_url.clone().unwrap_or_else(|| "—".into()),
                                    upstream_url,
                                    format!("details-upstream-url-{id}"),
                                    cx,
                                ))
                                .child(framework_address_row(
                                    palette,
                                    "本项目",
                                    html_url.clone(),
                                    Some(html_url.clone()),
                                    format!("details-repo-url-{id}"),
                                    cx,
                                ))
                                .when_some(row.homepage.clone(), |this, homepage| {
                                    let url = homepage.to_string();
                                    let label = format::homepage_label(&homepage)
                                        .unwrap_or_else(|| homepage.to_string());
                                    this.child(framework_address_row(
                                        palette,
                                        "主页",
                                        label,
                                        Some(url),
                                        format!("details-homepage-{id}"),
                                        cx,
                                    ))
                                }),
                        ),
                ),
        )
        .child(
            div()
                .px(px(12.))
                .py(px(12.))
                .border_t_1()
                .border_color(palette.hairline)
                .flex()
                .items_center()
                .gap(px(8.))
                .child(
                    div().flex_1().min_w(px(0.)).child(widgets::with_icon_probe(
                        widgets::icon_text_button(
                            "details-open",
                            "details-open",
                            IconName::SquareArrowOutUpRight,
                            "打开",
                            palette,
                            widgets::Tone::Secondary,
                            false,
                        )
                        .w_full()
                        .tooltip(widgets::text_tooltip(
                            "在浏览器中打开仓库，右键可选择浏览器",
                        ))
                        .on_click(cx.listener(move |this, _, _, cx| this.open_url(&html_url, cx)))
                        .on_mouse_down(
                            MouseButton::Right,
                            cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                                cx.stop_propagation();
                                this.open_link_menu(Some(menu_url.clone()), event.position, cx);
                            }),
                        ),
                        "details-open",
                    )),
                )
                .child(
                    div().flex_1().min_w(px(0.)).child(widgets::with_icon_probe(
                        widgets::icon_text_button(
                            "details-check",
                            "details-check",
                            IconName::ListCheck,
                            "检查",
                            palette,
                            widgets::Tone::Secondary,
                            busy_check,
                        )
                        .disabled(actions_disabled)
                        .w_full()
                        .tooltip(widgets::text_tooltip("检查此仓库的上游状态"))
                        .on_click(cx.listener(move |this, _, _, cx| this.check_single(id, cx))),
                        "details-check",
                    )),
                )
                .child(
                    div().flex_1().min_w(px(0.)).child(widgets::with_icon_probe(
                        widgets::icon_text_button(
                            "details-sync",
                            "details-sync",
                            IconName::GitFork,
                            "同步",
                            palette,
                            widgets::Tone::Primary,
                            busy_sync,
                        )
                        .disabled(actions_disabled)
                        .w_full()
                        .tooltip(widgets::text_tooltip("同步此 Fork 的默认分支"))
                        .on_click(cx.listener(move |this, _, _, cx| this.sync_single(id, cx))),
                        "details-sync",
                    )),
                ),
        )
        .child(details_splitter(app, palette, cx))
        .into_any_element()
}

/// Playdate 检查器：右侧一块反射屏（反白状态条 → 像素名次图标 + 仓库名 → 大号落后像素读数与
/// 真实领先 / 落后柱图 → 抖动的「这是什么 / 为什么 / 参数 / 链接」），屏下方是机身键帽动作组。
fn playdate_details(
    app: &ForkSyncApp,
    palette: &Palette,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let Some(pd) = palette.playdate else {
        return div().into_any_element();
    };
    let Some(row) = app.detail_repo() else {
        return div()
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .child(crate::ui::playdate::backdrop(pd, 8.))
            .child(
                crate::ui::playdate::face(pd, 8.)
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .overflow_hidden()
                    .child(div().flex_1().min_h_0().child(widgets::empty_state(
                        palette,
                        IconName::Inbox,
                        "选择仓库",
                        "单击列表中的仓库查看详细信息、上游状态与操作。",
                        None,
                    ))),
            )
            .into_any_element();
    };
    let status = app.status_of(row.id);
    let status_kind = status
        .map(|status| status.kind)
        .unwrap_or(StatusKind::Unknown);
    let behind = status.map(|status| status.behind).unwrap_or(0);
    let ahead = status.map(|status| status.ahead).unwrap_or(0);
    let status_text = status
        .map(|status| status.text.to_string())
        .unwrap_or_else(|| "未检查".into());
    let detail = status.and_then(|status| status.detail.clone());
    let id = row.id;
    let busy_check =
        app.checking && status.is_some_and(|status| status.kind == StatusKind::Checking);
    let busy_sync = app.syncing && app.sync_selected.contains(&id);
    let actions_disabled = app.checking || app.syncing;
    let html_url = row.html_url.to_string();
    let menu_url = html_url.clone();
    let upstream_url = row
        .parent_full_name
        .as_ref()
        .map(|name| format!("https://github.com/{name}"));
    let language = row
        .language
        .as_ref()
        .map(|language| language.to_string())
        .unwrap_or_else(|| "—".into());
    let updated = row
        .latest_commit_at
        .map_or_else(|| "—".to_owned(), format::absolute_time);
    let mark = match status_kind {
        StatusKind::Behind => "↓",
        StatusKind::Ahead => "↑",
        StatusKind::Latest | StatusKind::Synced => "·",
        StatusKind::Problem => "!",
        StatusKind::Checking | StatusKind::Unknown => "?",
    };
    let spec_row = |label: &'static str, value: String| {
        div()
            .min_h(px(30.))
            .py(px(4.))
            .flex()
            .items_center()
            .justify_between()
            .gap(px(10.))
            .child(
                div()
                    .flex_shrink_0()
                    .text_size(theme::font(11.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(pd.pixel)
                    .child(label),
            )
            .child(
                div()
                    .min_w(px(0.))
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .text_size(theme::font(12.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(pd.pixel)
                    .child(value),
            )
    };

    let status_bar = crate::ui::playdate::inverted_bar(
        pd,
        div()
            .flex()
            .items_center()
            .gap(px(6.))
            .child("仓库详情")
            .child("·")
            .child("github"),
        div()
            .flex()
            .items_center()
            .gap(px(5.))
            .child(if row.private { "private" } else { "public" })
            .when(row.archived, |this| this.child("· archived")),
    );

    let mut chart_bars = Vec::new();
    if behind > 0 || ahead > 0 {
        chart_bars.push(crate::ui::playdate::Bar {
            label: "落后".into(),
            value: behind,
            solid: true,
            show_value: true,
        });
        chart_bars.push(crate::ui::playdate::Bar {
            label: "领先".into(),
            value: ahead,
            solid: false,
            show_value: true,
        });
    }

    let mut content = div()
        .flex_1()
        .min_h_0()
        .overflow_y_scrollbar()
        .px(px(14.))
        .pt(px(12.))
        .pb(px(12.))
        .flex()
        .flex_col()
        .gap(px(12.))
        .text_color(pd.pixel)
        .child(
            div()
                .flex()
                .items_start()
                .gap(px(10.))
                .child(
                    div()
                        .size(px(38.))
                        .flex_shrink_0()
                        .rounded(px(4.))
                        .border_2()
                        .border_color(pd.pixel)
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(crate::ui::playdate::pixel_art(
                            &[
                                "#########",
                                "#.......#",
                                "#.##....#",
                                "#.#.....#",
                                "#.###...#",
                                "#.......#",
                                "#########",
                            ],
                            3.,
                            pd.pixel,
                        )),
                )
                .child(
                    div()
                        .min_w(px(0.))
                        .flex_1()
                        .flex()
                        .flex_col()
                        .gap(px(3.))
                        .child(
                            div()
                                .text_size(theme::font(11.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(pd.pixel)
                                .child(format!(
                                    "{} · {}",
                                    row.owner,
                                    if row.fork { "FORK" } else { "SOURCE" }
                                )),
                        )
                        .child(
                            div()
                                .min_w(px(0.))
                                .text_size(theme::font(20.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .line_height(relative(1.15))
                                .text_color(pd.pixel)
                                .child(row.full_name.to_string()),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(6.))
                                .child(crate::ui::playdate::pixel_text(mark, 2., pd.pixel))
                                .child(
                                    div()
                                        .min_w(px(0.))
                                        .overflow_hidden()
                                        .whitespace_nowrap()
                                        .text_ellipsis()
                                        .text_size(theme::font(12.))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(pd.pixel)
                                        .child(status_text),
                                ),
                        ),
                ),
        )
        .child(
            div()
                .flex()
                .items_end()
                .gap(px(12.))
                .child(crate::ui::playdate::pixel_text(
                    behind.to_string(),
                    5.,
                    pd.pixel,
                ))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(2.))
                        .pb(px(4.))
                        .child(
                            div()
                                .text_size(theme::font(12.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(pd.pixel)
                                .child("落后上游的提交数"),
                        )
                        .child(
                            div()
                                .text_size(theme::font(11.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(pd.pixel)
                                .child(format!("★ {}", row.stars)),
                        ),
                ),
        );
    if !chart_bars.is_empty() {
        content = content.child(crate::ui::playdate::pixel_bars(palette, &chart_bars, 78.));
    }
    content = content.child(crate::ui::playdate::dither_rule(pd));
    content = content.child(
        div()
            .flex()
            .flex_col()
            .gap(px(4.))
            .child(
                div()
                    .text_size(theme::font(12.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(pd.pixel)
                    .child("这是什么"),
            )
            .child(
                div()
                    .text_size(theme::font(12.))
                    .font_weight(FontWeight::NORMAL)
                    .line_height(relative(1.5))
                    .text_color(pd.pixel)
                    .child(if row.description.is_empty() {
                        "暂无描述".to_owned()
                    } else {
                        row.description.to_string()
                    }),
            ),
    );
    if let Some(detail) = detail {
        content = content.child(
            div()
                .flex()
                .flex_col()
                .gap(px(4.))
                .child(
                    div()
                        .text_size(theme::font(12.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(pd.pixel)
                        .child("为什么"),
                )
                .child(
                    div()
                        .text_size(theme::font(12.))
                        .font_weight(FontWeight::NORMAL)
                        .line_height(relative(1.5))
                        .text_color(pd.pixel)
                        .child(detail.to_string()),
                ),
        );
    }
    content = content.child(
        div()
            .flex()
            .flex_col()
            .child(
                div()
                    .text_size(theme::font(12.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(pd.pixel)
                    .child("参数"),
            )
            .child(
                div()
                    .mt(px(4.))
                    .flex()
                    .flex_col()
                    .child(spec_row("默认分支", row.default_branch.to_string()))
                    .child(div().h(px(2.)).child(crate::ui::playdate::dither_canvas(
                        pd.pixel,
                        crate::ui::playdate::Dither::Quarter,
                        2.,
                    )))
                    .child(spec_row("语言", language))
                    .child(div().h(px(2.)).child(crate::ui::playdate::dither_canvas(
                        pd.pixel,
                        crate::ui::playdate::Dither::Quarter,
                        2.,
                    )))
                    .child(spec_row("Stars", row.stars.to_string()))
                    .child(div().h(px(2.)).child(crate::ui::playdate::dither_canvas(
                        pd.pixel,
                        crate::ui::playdate::Dither::Quarter,
                        2.,
                    )))
                    .child(spec_row("最近提交", updated))
                    .when_some(row.parent_full_name.clone(), |this, parent| {
                        this.child(div().h(px(2.)).child(crate::ui::playdate::dither_canvas(
                            pd.pixel,
                            crate::ui::playdate::Dither::Quarter,
                            2.,
                        )))
                        .child(spec_row("上游仓库", parent.to_string()))
                    }),
            ),
    );
    content = content.child(
        div()
            .flex()
            .flex_col()
            .child(
                div()
                    .text_size(theme::font(12.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(pd.pixel)
                    .child("链接"),
            )
            .child(playdate_link_row(
                SharedString::from(format!("details-upstream-url-{id}")),
                pd,
                "upstream",
                upstream_url.clone().unwrap_or_else(|| "—".into()),
                upstream_url,
                cx,
            ))
            .child(playdate_link_row(
                SharedString::from(format!("details-repo-url-{id}")),
                pd,
                "this repo",
                html_url.clone(),
                Some(html_url.clone()),
                cx,
            ))
            .when_some(row.homepage.clone(), |this, homepage| {
                let url = homepage.to_string();
                let label =
                    format::homepage_label(&homepage).unwrap_or_else(|| homepage.to_string());
                this.child(playdate_link_row(
                    SharedString::from(format!("details-homepage-{id}")),
                    pd,
                    "homepage",
                    label,
                    Some(url),
                    cx,
                ))
            }),
    );

    let actions = div()
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(8.))
        .pt(px(10.))
        .child(widgets::with_icon_probe(
            widgets::icon_text_button(
                "details-open",
                "details-open",
                IconName::SquareArrowOutUpRight,
                "打开",
                palette,
                widgets::Tone::Secondary,
                false,
            )
            .tooltip(widgets::text_tooltip(
                "在浏览器中打开仓库，右键可选择浏览器",
            ))
            .on_click(cx.listener(move |this, _, _, cx| this.open_url(&html_url, cx)))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                    cx.stop_propagation();
                    this.open_link_menu(Some(menu_url.clone()), event.position, cx);
                }),
            ),
            "details-open",
        ))
        .child(widgets::with_icon_probe(
            widgets::icon_text_button(
                "details-check",
                "details-check",
                IconName::ListCheck,
                "检查",
                palette,
                widgets::Tone::Secondary,
                busy_check,
            )
            .disabled(actions_disabled)
            .tooltip(widgets::text_tooltip("检查此仓库的上游状态"))
            .on_click(cx.listener(move |this, _, _, cx| this.check_single(id, cx))),
            "details-check",
        ))
        .child(widgets::with_icon_probe(
            widgets::icon_text_button(
                "details-sync",
                "details-sync",
                IconName::GitFork,
                "同步",
                palette,
                widgets::Tone::Primary,
                busy_sync,
            )
            .disabled(actions_disabled)
            .tooltip(widgets::text_tooltip("同步此 Fork 的默认分支"))
            .on_click(cx.listener(move |this, _, _, cx| this.sync_single(id, cx))),
            "details-sync",
        ));

    div()
        .relative()
        .size_full()
        .flex()
        .flex_col()
        .child(crate::ui::playdate::backdrop(pd, 8.))
        .child(
            crate::ui::playdate::face(pd, 8.)
                .flex_1()
                .min_h_0()
                .flex()
                .flex_col()
                .overflow_hidden()
                .child(status_bar)
                .child(content),
        )
        .child(actions)
        .into_any_element()
}

fn playdate_link_row(
    id: SharedString,
    pd: crate::theme::PlaydateSkin,
    label: &'static str,
    value: String,
    url: Option<String>,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let mut row = div()
        .id(id)
        .min_h(px(30.))
        .py(px(4.))
        .flex()
        .items_center()
        .justify_between()
        .gap(px(10.))
        .child(
            div()
                .flex_shrink_0()
                .text_size(theme::font(11.5))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(pd.pixel)
                .child(label),
        )
        .child(
            div()
                .min_w(px(0.))
                .flex()
                .items_center()
                .gap(px(4.))
                .child(
                    div()
                        .min_w(px(0.))
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .text_size(theme::font(12.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(pd.pixel)
                        .child(value),
                )
                .when(url.is_some(), |this| {
                    this.child(crate::ui::playdate::pixel_text("→", 2., pd.pixel))
                }),
        );
    if let Some(url) = url {
        let click_url = url.clone();
        let menu_url = url.clone();
        row = row
            .cursor_pointer()
            .hover(move |style| style.opacity(0.7))
            .on_click(cx.listener(move |this, _, _, cx| this.open_url(&click_url, cx)))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                    cx.stop_propagation();
                    this.open_link_menu(Some(menu_url.clone()), event.position, cx);
                }),
            );
    }
    row.into_any_element()
}

fn teenage_heading(palette: &Palette, number: usize, label: &'static str) -> Div {
    div()
        .flex()
        .items_baseline()
        .gap(px(6.))
        .child(
            div()
                .text_size(theme::font(10.5))
                .font_weight(FontWeight::LIGHT)
                .line_height(relative(1.2))
                .text_color(palette.ink3)
                .child(format!("(({number}))")),
        )
        .child(
            div()
                .text_size(theme::font(12.5))
                .font_weight(FontWeight::LIGHT)
                .line_height(relative(1.2))
                .text_color(palette.ink2)
                .child(label),
        )
}

fn teenage_status_word(kind: StatusKind) -> &'static str {
    match kind {
        StatusKind::Behind => "behind",
        StatusKind::Ahead => "ahead",
        StatusKind::Latest => "latest",
        StatusKind::Synced => "synced",
        StatusKind::Problem => "problem",
        StatusKind::Checking => "checking",
        StatusKind::Unknown => "unknown",
    }
}

/// TE 检查器：白页 + 发丝线，型号页头 → 细体仓库名与状态 → 黑色状态小屏（点阵柱 +
/// 四色编码器条）→ `((1))` 说明 / 规格表 / 链接列表 → 机身条白键 + 橙色方键动作栏。
fn teenage_details(
    app: &ForkSyncApp,
    palette: &Palette,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let Some(teenage) = palette.teenage else {
        return div().into_any_element();
    };
    let Some(row) = app.detail_repo() else {
        return palette
            .card(div().size_full().flex().flex_col().overflow_hidden())
            .child(widgets::empty_state(
                palette,
                IconName::Inbox,
                "选择仓库",
                "单击列表中的仓库查看详细信息、上游状态与操作。",
                None,
            ))
            .into_any_element();
    };
    let status = app.status_of(row.id);
    let status_kind = status
        .map(|status| status.kind)
        .unwrap_or(StatusKind::Unknown);
    let behind = status.map(|status| status.behind).unwrap_or(0);
    let ahead = status.map(|status| status.ahead).unwrap_or(0);
    let status_text = status
        .map(|status| status.text.to_string())
        .unwrap_or_else(|| "未检查".into());
    let detail = status.and_then(|status| status.detail.clone());
    let id = row.id;
    let busy_check =
        app.checking && status.is_some_and(|status| status.kind == StatusKind::Checking);
    let busy_sync = app.syncing && app.sync_selected.contains(&id);
    let actions_disabled = app.checking || app.syncing;
    let html_url = row.html_url.to_string();
    let menu_url = html_url.clone();
    let upstream_url = row
        .parent_full_name
        .as_ref()
        .map(|name| format!("https://github.com/{name}"));
    let icon = if row.fork {
        IconName::GitFork
    } else {
        IconName::Book
    };
    let status_color = widgets::teenage_status_color(palette, status_kind);
    let language = row
        .language
        .as_ref()
        .map(|language| language.to_string())
        .unwrap_or_else(|| "—".into());
    let updated = row
        .latest_commit_at
        .map_or_else(|| "—".to_owned(), format::absolute_time);
    let branch_label = row.default_branch.to_string();
    let branch_short: String = branch_label.chars().take(5).collect();
    let language_short: String = language.chars().take(5).collect();

    let spec_row = |label: &'static str, value: String| {
        div()
            .min_h(px(32.))
            .py(px(5.))
            .flex()
            .items_center()
            .justify_between()
            .gap(px(10.))
            .border_b_1()
            .border_color(palette.hairline)
            .child(
                div()
                    .flex_shrink_0()
                    .text_size(theme::font(11.5))
                    .font_weight(FontWeight::LIGHT)
                    .text_color(palette.ink3)
                    .child(label),
            )
            .child(
                div()
                    .min_w(px(0.))
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .text_size(theme::font(12.5))
                    .font_weight(FontWeight::LIGHT)
                    .text_color(palette.ink)
                    .child(value),
            )
    };

    let screen = div()
        .w_full()
        .h(px(128.))
        .flex_shrink_0()
        .rounded(px(10.))
        .bg(teenage.screen)
        .px(px(13.))
        .py(px(11.))
        .flex()
        .flex_col()
        .justify_between()
        .overflow_hidden()
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .font_family(theme::mono())
                .text_size(theme::font(9.5))
                .line_height(relative(1.))
                .text_color(teenage.screen_dim)
                .child("((02))  repo unit")
                .child("ST–1"),
        )
        .child(
            div()
                .flex()
                .items_end()
                .gap(px(14.))
                .child(
                    div()
                        .min_w(px(0.))
                        .flex_1()
                        .flex()
                        .flex_col()
                        .gap(px(1.))
                        .child(
                            div()
                                .font_family(theme::display())
                                .text_size(theme::font(38.))
                                .font_weight(FontWeight::THIN)
                                .line_height(relative(0.92))
                                .text_color(teenage.screen_ink)
                                .child(teenage_status_word(status_kind)),
                        )
                        .child(
                            div()
                                .text_size(theme::font(10.5))
                                .font_weight(FontWeight::LIGHT)
                                .line_height(relative(1.15))
                                .text_color(teenage.screen_dim)
                                .child("upstream status"),
                        ),
                )
                .child(widgets::teenage_dot_bars(
                    palette,
                    &[
                        behind as f32,
                        ahead as f32,
                        row.stars as f32,
                        if app.sync_selected.contains(&id) {
                            1.
                        } else {
                            0.
                        },
                    ],
                    &["behind", "ahead", "stars", "pick"],
                    Some(0),
                    6,
                    3.,
                    2.,
                    6.,
                )),
        )
        .child(widgets::teenage_encoder_strip(
            palette,
            [
                ("branch", branch_short),
                ("lang", language_short),
                ("stars", row.stars.to_string()),
                ("behind", behind.to_string()),
            ],
        ));

    let mut section_number = 1usize;
    let what = {
        let number = section_number;
        section_number += 1;
        div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(teenage_heading(palette, number, "what it is"))
            .child(
                div()
                    .text_size(theme::font(13.))
                    .font_weight(FontWeight::LIGHT)
                    .line_height(relative(1.55))
                    .text_color(if row.description.is_empty() {
                        palette.ink3
                    } else {
                        palette.ink2
                    })
                    .child(if row.description.is_empty() {
                        "暂无描述".to_owned()
                    } else {
                        row.description.to_string()
                    }),
            )
    };
    let why = detail.map(|detail| {
        let number = section_number;
        section_number += 1;
        div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(teenage_heading(palette, number, "why"))
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap(px(7.))
                    .child(widgets::dot(status_color, 6.))
                    .child(
                        div()
                            .min_w(px(0.))
                            .flex_1()
                            .text_size(theme::font(12.5))
                            .font_weight(FontWeight::LIGHT)
                            .line_height(relative(1.5))
                            .text_color(palette.ink2)
                            .child(detail.to_string()),
                    ),
            )
    });
    let specs_number = section_number;
    section_number += 1;
    let links_number = section_number;
    let specs = div()
        .flex()
        .flex_col()
        .gap(px(6.))
        .child(teenage_heading(palette, specs_number, "spec list"))
        .child(
            div()
                .flex()
                .flex_col()
                .border_t_1()
                .border_color(palette.hairline)
                .child(spec_row("default branch", branch_label.clone()))
                .child(spec_row("language", language.clone()))
                .child(spec_row("stars", row.stars.to_string()))
                .child(spec_row("latest commit", updated))
                .child(spec_row(
                    "visibility",
                    if row.private { "private" } else { "public" }.to_owned(),
                ))
                .when_some(row.parent_full_name.clone(), |this, parent| {
                    this.child(spec_row("upstream", parent.to_string()))
                }),
        );
    let links = div()
        .flex()
        .flex_col()
        .gap(px(6.))
        .child(teenage_heading(palette, links_number, "links"))
        .child(
            div()
                .flex()
                .flex_col()
                .border_t_1()
                .border_color(palette.hairline)
                .child(teenage_link_row(
                    palette,
                    "upstream",
                    upstream_url.clone().unwrap_or_else(|| "—".into()),
                    upstream_url,
                    format!("details-upstream-url-{id}"),
                    cx,
                ))
                .child(teenage_link_row(
                    palette,
                    "this repo",
                    html_url.clone(),
                    Some(html_url.clone()),
                    format!("details-repo-url-{id}"),
                    cx,
                ))
                .when_some(row.homepage.clone(), |this, homepage| {
                    let url = homepage.to_string();
                    let label =
                        format::homepage_label(&homepage).unwrap_or_else(|| homepage.to_string());
                    this.child(teenage_link_row(
                        palette,
                        "homepage",
                        label,
                        Some(url),
                        format!("details-homepage-{id}"),
                        cx,
                    ))
                }),
        );

    palette
        .card(
            div()
                .relative()
                .size_full()
                .flex()
                .flex_col()
                .overflow_hidden(),
        )
        .child(
            div()
                .flex_shrink_0()
                .px(px(14.))
                .pt(px(12.))
                .pb(px(10.))
                .border_b_1()
                .border_color(palette.hairline)
                .flex()
                .flex_col()
                .gap(px(8.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .text_size(theme::font(10.5))
                        .font_weight(FontWeight::LIGHT)
                        .line_height(relative(1.1))
                        .text_color(palette.ink3)
                        .child(
                            div()
                                .flex()
                                .items_baseline()
                                .gap(px(5.))
                                .child(
                                    div()
                                        .text_size(theme::font(11.5))
                                        .font_weight(FontWeight::NORMAL)
                                        .text_color(palette.ink)
                                        .child("ST–1"),
                                )
                                .child("repo"),
                        )
                        .child("inspector"),
                )
                .child(
                    div()
                        .flex()
                        .items_start()
                        .gap(px(10.))
                        .child(widgets::row_icon(palette, icon, 34., palette.ink2))
                        .child(
                            div()
                                .min_w(px(0.))
                                .flex_1()
                                .flex()
                                .flex_col()
                                .gap(px(3.))
                                .child(
                                    div()
                                        .text_size(theme::font(10.))
                                        .font_weight(FontWeight::LIGHT)
                                        .line_height(relative(1.15))
                                        .text_color(palette.ink3)
                                        .child(format!("((01))  {}", row.owner)),
                                )
                                .child(
                                    div()
                                        .min_w(px(0.))
                                        .font_family(theme::display())
                                        .text_size(theme::font(
                                            palette.typography.detail_title_size,
                                        ))
                                        .font_weight(
                                            palette.weight(palette.typography.detail_title_weight),
                                        )
                                        .line_height(relative(1.12))
                                        .text_color(palette.ink)
                                        .child(row.full_name.to_string()),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap(px(6.))
                                        .text_size(theme::font(12.))
                                        .font_weight(FontWeight::LIGHT)
                                        .line_height(relative(1.2))
                                        .text_color(palette.ink2)
                                        .child(widgets::dot(status_color, 6.))
                                        .child(
                                            div()
                                                .min_w(px(0.))
                                                .overflow_hidden()
                                                .whitespace_nowrap()
                                                .text_ellipsis()
                                                .child(status_text),
                                        )
                                        .child(
                                            div()
                                                .flex_shrink_0()
                                                .text_color(palette.ink3)
                                                .child("·"),
                                        )
                                        .child(
                                            div().flex_shrink_0().text_color(palette.ink3).child(
                                                if row.private { "private" } else { "public" },
                                            ),
                                        )
                                        .when(row.archived, |this| {
                                            this.child(
                                                div()
                                                    .flex_shrink_0()
                                                    .text_color(palette.ink3)
                                                    .child("· archived"),
                                            )
                                        }),
                                ),
                        ),
                ),
        )
        .child(
            div()
                .flex_1()
                .min_h_0()
                .overflow_y_scrollbar()
                .px(px(14.))
                .pt(px(12.))
                .pb(px(14.))
                .flex()
                .flex_col()
                .gap(px(16.))
                .child(screen)
                .child(what)
                .when_some(why, |this, why| this.child(why))
                .child(specs)
                .child(links),
        )
        .child(
            div()
                .flex_shrink_0()
                .px(px(10.))
                .py(px(9.))
                .border_t_1()
                .border_color(teenage.rule)
                .bg(teenage.body)
                .flex()
                .items_center()
                .gap(px(6.))
                .child(
                    div().flex_1().min_w(px(0.)).child(widgets::with_icon_probe(
                        widgets::teenage_key_button(
                            "details-open",
                            "details-open",
                            Some(IconName::SquareArrowOutUpRight),
                            "打开",
                            palette,
                            widgets::TeenageKey::White,
                            false,
                        )
                        .w_full()
                        .tooltip(widgets::text_tooltip(
                            "在浏览器中打开仓库，右键可选择浏览器",
                        ))
                        .on_click(cx.listener(move |this, _, _, cx| this.open_url(&html_url, cx)))
                        .on_mouse_down(
                            MouseButton::Right,
                            cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                                cx.stop_propagation();
                                this.open_link_menu(Some(menu_url.clone()), event.position, cx);
                            }),
                        ),
                        "details-open",
                    )),
                )
                .child(
                    div().flex_1().min_w(px(0.)).child(widgets::with_icon_probe(
                        widgets::teenage_key_button(
                            "details-check",
                            "details-check",
                            Some(IconName::ListCheck),
                            "检查",
                            palette,
                            widgets::TeenageKey::White,
                            busy_check,
                        )
                        .disabled(actions_disabled)
                        .w_full()
                        .tooltip(widgets::text_tooltip("检查此仓库的上游状态"))
                        .on_click(cx.listener(move |this, _, _, cx| this.check_single(id, cx))),
                        "details-check",
                    )),
                )
                .child(widgets::with_icon_probe(
                    widgets::teenage_square_key(
                        "details-sync",
                        "details-sync",
                        IconName::ChevronRight,
                        palette,
                        widgets::TeenageKey::Orange,
                        busy_sync,
                    )
                    .disabled(actions_disabled)
                    .tooltip(widgets::text_tooltip("同步此 Fork 的默认分支"))
                    .on_click(cx.listener(move |this, _, _, cx| this.sync_single(id, cx))),
                    "details-sync",
                )),
        )
        .child(details_splitter(app, palette, cx))
        .into_any_element()
}

/// TE 链接行：规格表式 32px 横线行，左小写标签，右墨色可点地址（与整页黑白一致）。
fn teenage_link_row(
    palette: &Palette,
    label: &'static str,
    text: String,
    url: Option<String>,
    element_id: String,
    cx: &mut Context<ForkSyncApp>,
) -> Div {
    let value = div()
        .id(SharedString::from(element_id))
        .min_w(px(0.))
        .flex_1()
        .overflow_hidden()
        .whitespace_nowrap()
        .text_ellipsis()
        .text_size(theme::font(12.5))
        .font_weight(FontWeight::LIGHT)
        .line_height(relative(1.4));
    let value = match url {
        Some(url) => {
            let open = url.clone();
            let menu = url.clone();
            value
                .text_color(palette.accent_ink)
                .cursor_pointer()
                .tooltip(widgets::text_tooltip(url))
                .on_click(cx.listener(move |this, _, _, cx| this.open_url(&open, cx)))
                .on_mouse_down(
                    MouseButton::Right,
                    cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                        cx.stop_propagation();
                        this.open_link_menu(Some(menu.clone()), event.position, cx);
                    }),
                )
                .child(text)
        }
        None => value.text_color(palette.ink3).child(text),
    };
    div()
        .h(px(32.))
        .flex()
        .items_center()
        .gap(px(8.))
        .border_b_1()
        .border_color(palette.hairline)
        .child(
            div()
                .w(px(72.))
                .flex_shrink_0()
                .text_size(theme::font(11.5))
                .font_weight(FontWeight::LIGHT)
                .text_color(palette.ink3)
                .child(label),
        )
        .child(value)
}

/// Feishu 检查器：白纸卡片 + 清透青蓝封面（图标压边 50%，3pt 白环）+ 18 Semibold 仓库名 +
/// 浅底深字状态 / 可见性标签 + 引用块描述 + 高亮块状态详情 + 两列字段网格 + 链接列表。
fn feishu_details(
    app: &ForkSyncApp,
    palette: &Palette,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let Some(feishu) = palette.feishu else {
        return div().into_any_element();
    };
    let Some(row) = app.detail_repo() else {
        return palette
            .card(div().size_full().flex().flex_col().overflow_hidden())
            .child(widgets::empty_state(
                palette,
                IconName::Inbox,
                "选择仓库",
                "单击列表中的仓库查看详细信息、上游状态与操作。",
                None,
            ))
            .into_any_element();
    };
    let status = app.status_of(row.id);
    let status_kind = status
        .map(|status| status.kind)
        .unwrap_or(StatusKind::Unknown);
    let status_text = status
        .map(|status| status.text.to_string())
        .unwrap_or_else(|| "未检查".into());
    let detail = status.and_then(|status| status.detail.clone());
    let id = row.id;
    let busy_check =
        app.checking && status.is_some_and(|status| status.kind == StatusKind::Checking);
    let busy_sync = app.syncing && app.sync_selected.contains(&id);
    let actions_disabled = app.checking || app.syncing;
    let html_url = row.html_url.to_string();
    let menu_url = html_url.clone();
    let upstream_url = row
        .parent_full_name
        .as_ref()
        .map(|name| format!("https://github.com/{name}"));
    let icon = if row.fork {
        IconName::GitFork
    } else {
        IconName::Book
    };

    palette
        .card(
            div()
                .relative()
                .size_full()
                .flex()
                .flex_col()
                .overflow_hidden(),
        )
        // 封面：清透青蓝硬边光晕，高 64px。
        .child(
            div()
                .relative()
                .h(px(64.))
                .w_full()
                .flex_shrink_0()
                .overflow_hidden()
                .child(widgets::feishu_cover_aura(palette)),
        )
        .child(
            div()
                .flex_shrink_0()
                .px(px(14.))
                .pb(px(8.))
                .flex()
                .flex_col()
                .gap(px(6.))
                .child(
                    div().mt(px(-19.)).flex().items_end().gap(px(10.)).child(
                        // 3pt 白环 + 极轻投影，图标压在封面下沿。
                        div()
                            .flex_shrink_0()
                            .rounded(px(14.))
                            .bg(palette.surface1)
                            .p(px(3.))
                            .shadow(feishu.card_shadow())
                            .child(widgets::feishu_tile(
                                palette,
                                (row.id % 5) as usize,
                                icon,
                                38.,
                            )),
                    ),
                )
                .child(
                    div()
                        .font_family(theme::display())
                        .text_size(theme::font(palette.typography.detail_title_size))
                        .font_weight(palette.weight(palette.typography.detail_title_weight))
                        .line_height(relative(1.3))
                        .text_color(palette.ink)
                        .child(row.full_name.to_string()),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap(px(6.))
                        .child(widgets::feishu_mention(palette, format!("@{}", row.owner)))
                        .child(widgets::feishu_status_tag(
                            palette,
                            status_kind,
                            status_text,
                        ))
                        .child(widgets::feishu_tag(
                            palette,
                            if row.private {
                                widgets::FeishuTag::Orange
                            } else {
                                widgets::FeishuTag::Teal
                            },
                            if row.private { "私有" } else { "公开" },
                        ))
                        .when(row.archived, |this| {
                            this.child(widgets::feishu_tag(
                                palette,
                                widgets::FeishuTag::Neutral,
                                "已归档",
                            ))
                        }),
                )
                // 引用块：左侧 2pt 发丝线 + 13 N600 文本，承载「它是什么」。
                .child(
                    div()
                        .pl(px(10.))
                        .border_l_1()
                        .border_color(palette.hairline)
                        .text_size(theme::font(13.))
                        .line_height(relative(1.55))
                        .text_color(if row.description.is_empty() {
                            palette.ink3
                        } else {
                            palette.ink2
                        })
                        .child(if row.description.is_empty() {
                            "暂无描述".to_owned()
                        } else {
                            row.description.to_string()
                        }),
                ),
        )
        .child(
            div()
                .flex_1()
                .min_h_0()
                .overflow_y_scrollbar()
                .px(px(14.))
                .pb(px(12.))
                .flex()
                .flex_col()
                .gap(px(10.))
                .when_some(detail, |this, detail| {
                    this.child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(8.))
                            .child(widgets::section_label(palette, "状态详情"))
                            .child(widgets::feishu_callout(
                                palette,
                                IconName::Lightbulb,
                                detail.to_string(),
                            )),
                    )
                })
                .child({
                    let field = |icon: IconName, label: &'static str, value: String| {
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .flex()
                            .flex_col()
                            .gap(px(2.))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(4.))
                                    .child(Icon::new(icon).size(px(12.)).text_color(palette.ink3))
                                    .child(
                                        div()
                                            .text_size(theme::font(12.))
                                            .text_color(palette.ink3)
                                            .child(label),
                                    ),
                            )
                            .child(
                                div()
                                    .min_w(px(0.))
                                    .overflow_hidden()
                                    .whitespace_nowrap()
                                    .text_ellipsis()
                                    .text_size(theme::font(13.))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(palette.ink)
                                    .child(value),
                            )
                    };
                    let language = row
                        .language
                        .as_ref()
                        .map(|language| language.to_string())
                        .unwrap_or_else(|| "—".into());
                    let updated = row
                        .latest_commit_at
                        .map_or_else(|| "—".to_owned(), format::absolute_time);
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(8.))
                        .child(widgets::section_label(palette, "字段"))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(10.))
                                .child(
                                    div()
                                        .flex()
                                        .gap(px(10.))
                                        .child(field(
                                            IconName::GitBranch,
                                            "默认分支",
                                            row.default_branch.to_string(),
                                        ))
                                        .child(field(IconName::Code, "语言", language)),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .gap(px(10.))
                                        .child(field(
                                            IconName::Star,
                                            "Stars",
                                            row.stars.to_string(),
                                        ))
                                        .child(field(IconName::Clock, "最近提交", updated)),
                                ),
                        )
                })
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(6.))
                        .child(widgets::section_label(palette, "链接"))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .border_t_1()
                                .border_color(feishu.line_soft)
                                .child(feishu_link_row(
                                    palette,
                                    "上游仓库",
                                    upstream_url.clone().unwrap_or_else(|| "—".into()),
                                    upstream_url,
                                    format!("details-upstream-url-{id}"),
                                    cx,
                                ))
                                .child(feishu_link_row(
                                    palette,
                                    "本项目",
                                    html_url.clone(),
                                    Some(html_url.clone()),
                                    format!("details-repo-url-{id}"),
                                    cx,
                                ))
                                .when_some(row.homepage.clone(), |this, homepage| {
                                    let url = homepage.to_string();
                                    let label = format::homepage_label(&homepage)
                                        .unwrap_or_else(|| homepage.to_string());
                                    this.child(feishu_link_row(
                                        palette,
                                        "主页",
                                        label,
                                        Some(url),
                                        format!("details-homepage-{id}"),
                                        cx,
                                    ))
                                }),
                        ),
                ),
        )
        .child(
            div()
                .px(px(12.))
                .py(px(12.))
                .border_t_1()
                .border_color(feishu.line_soft)
                .flex()
                .items_center()
                .gap(px(8.))
                .child(
                    div().flex_1().min_w(px(0.)).child(widgets::with_icon_probe(
                        widgets::icon_text_button(
                            "details-open",
                            "details-open",
                            IconName::SquareArrowOutUpRight,
                            "打开",
                            palette,
                            widgets::Tone::Secondary,
                            false,
                        )
                        .w_full()
                        .tooltip(widgets::text_tooltip(
                            "在浏览器中打开仓库，右键可选择浏览器",
                        ))
                        .on_click(cx.listener(move |this, _, _, cx| this.open_url(&html_url, cx)))
                        .on_mouse_down(
                            MouseButton::Right,
                            cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                                cx.stop_propagation();
                                this.open_link_menu(Some(menu_url.clone()), event.position, cx);
                            }),
                        ),
                        "details-open",
                    )),
                )
                .child(
                    div().flex_1().min_w(px(0.)).child(widgets::with_icon_probe(
                        widgets::icon_text_button(
                            "details-check",
                            "details-check",
                            IconName::ListCheck,
                            "检查",
                            palette,
                            widgets::Tone::Secondary,
                            busy_check,
                        )
                        .disabled(actions_disabled)
                        .w_full()
                        .tooltip(widgets::text_tooltip("检查此仓库的上游状态"))
                        .on_click(cx.listener(move |this, _, _, cx| this.check_single(id, cx))),
                        "details-check",
                    )),
                )
                .child(
                    div().flex_1().min_w(px(0.)).child(widgets::with_icon_probe(
                        widgets::icon_text_button(
                            "details-sync",
                            "details-sync",
                            IconName::GitFork,
                            "同步",
                            palette,
                            widgets::Tone::Primary,
                            busy_sync,
                        )
                        .disabled(actions_disabled)
                        .w_full()
                        .tooltip(widgets::text_tooltip("同步此 Fork 的默认分支"))
                        .on_click(cx.listener(move |this, _, _, cx| this.sync_single(id, cx))),
                        "details-sync",
                    )),
                ),
        )
        .child(details_splitter(app, palette, cx))
        .into_any_element()
}

/// Feishu 链接行：34px 横线行，左 56px 中文名，右 12.5 主蓝链接。
fn feishu_link_row(
    palette: &Palette,
    label: &'static str,
    text: String,
    url: Option<String>,
    element_id: String,
    cx: &mut Context<ForkSyncApp>,
) -> Div {
    let value = div()
        .id(SharedString::from(element_id))
        .min_w(px(0.))
        .flex_1()
        .overflow_hidden()
        .whitespace_nowrap()
        .text_ellipsis()
        .text_size(theme::font(12.5))
        .line_height(relative(1.4));
    let value = match url {
        Some(url) => {
            let open = url.clone();
            let menu = url.clone();
            value
                .text_color(palette.accent_ink)
                .cursor_pointer()
                .tooltip(widgets::text_tooltip(url))
                .on_click(cx.listener(move |this, _, _, cx| this.open_url(&open, cx)))
                .on_mouse_down(
                    MouseButton::Right,
                    cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                        cx.stop_propagation();
                        this.open_link_menu(Some(menu.clone()), event.position, cx);
                    }),
                )
                .child(text)
        }
        None => value.text_color(palette.ink3).child(text),
    };
    div()
        .h(px(30.))
        .flex()
        .items_center()
        .gap(px(8.))
        .border_b_1()
        .border_color(
            palette
                .feishu
                .map_or(palette.hairline, |skin| skin.line_soft),
        )
        .child(
            div()
                .w(px(56.))
                .flex_shrink_0()
                .text_size(theme::font(12.))
                .text_color(palette.ink3)
                .child(label),
        )
        .child(value)
}

/// Framework 链接行：规格表式 0.5pt 横线分行，左列中文名 11.5、右列等宽 11 地址。
fn framework_address_row(
    palette: &Palette,
    label: &'static str,
    text: String,
    url: Option<String>,
    element_id: String,
    cx: &mut Context<ForkSyncApp>,
) -> Div {
    let value = div()
        .id(SharedString::from(element_id))
        .min_w(px(0.))
        .flex_1()
        .overflow_hidden()
        .whitespace_nowrap()
        .text_ellipsis()
        .font_family(theme::mono())
        .text_size(theme::font(11.))
        .line_height(relative(1.4));
    let value = match url {
        Some(url) => {
            let open = url.clone();
            let menu = url.clone();
            value
                .text_color(palette.ink)
                .cursor_pointer()
                .tooltip(widgets::text_tooltip(url))
                .on_click(cx.listener(move |this, _, _, cx| this.open_url(&open, cx)))
                .on_mouse_down(
                    MouseButton::Right,
                    cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                        cx.stop_propagation();
                        this.open_link_menu(Some(menu.clone()), event.position, cx);
                    }),
                )
                .child(text)
        }
        None => value.text_color(palette.ink3).child(text),
    };
    div()
        .h(px(36.))
        .flex()
        .items_center()
        .gap(px(8.))
        .border_b_1()
        .border_color(palette.hairline)
        .child(
            div()
                .w(px(56.))
                .flex_shrink_0()
                .text_size(theme::font(11.5))
                .text_color(palette.ink3)
                .child(label),
        )
        .child(value)
}

/// 详情头部的一行仓库地址：标签固定宽度，地址可点击，超宽时省略并保留完整 tooltip。
fn address_row(
    palette: &Palette,
    label: &'static str,
    text: String,
    url: Option<String>,
    element_id: String,
    cx: &mut Context<ForkSyncApp>,
) -> Div {
    let figma = palette.figma;
    let mut value = div()
        .id(SharedString::from(element_id))
        .min_w_0()
        .flex_1()
        .overflow_hidden()
        .whitespace_nowrap()
        .text_ellipsis()
        .text_size(theme::font(if figma.is_some() { 11. } else { 12.5 }));
    if figma.is_some() {
        value = value.font_family(theme::mono());
    }
    let value = match url {
        Some(url) => {
            let open = url.clone();
            let menu = url.clone();
            value
                .text_color(palette.accent_ink)
                .cursor_pointer()
                .tooltip(widgets::text_tooltip(url))
                .on_click(cx.listener(move |this, _, _, cx| this.open_url(&open, cx)))
                .on_mouse_down(
                    MouseButton::Right,
                    cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                        cx.stop_propagation();
                        this.open_link_menu(Some(menu.clone()), event.position, cx);
                    }),
                )
                .child(text)
        }
        None => value
            .text_color(if figma.is_some() {
                palette.ink2
            } else {
                palette.ink3
            })
            .child(text),
    };
    div()
        .flex()
        .items_center()
        .gap(px(8.))
        .when_some(figma, |this, skin| {
            this.px(px(8.))
                .py(px(6.))
                .rounded(px(skin.field_radius))
                .bg(palette.surface2)
        })
        .child(
            div()
                .w(px(if figma.is_some() {
                    52.
                } else if palette.glass_effect {
                    64.
                } else {
                    60.
                }))
                .flex_shrink_0()
                .text_size(theme::font(if figma.is_some() { 11. } else { 12. }))
                .when(palette.glass_effect, |this| {
                    this.font_weight(FontWeight::MEDIUM)
                })
                .text_color(if palette.glass_effect {
                    palette.ink2
                } else {
                    palette.ink3
                })
                .child(label),
        )
        .child(value)
}

/// 详情栏左缘的 8px 拖拽带：悬停显示 2×32 的握把，拖动改宽度，双击恢复默认。
fn details_splitter(
    app: &ForkSyncApp,
    palette: &Palette,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let dragging = app.details_drag.is_some();
    let grip = div()
        .absolute()
        .top(relative(0.5))
        .mt(px(-16.))
        .left(px(3.))
        .w(px(2.))
        .h(px(32.))
        .rounded(px(1.))
        .bg(if dragging {
            palette.accent
        } else {
            palette.hairline_strong
        })
        .when(!dragging, |grip| {
            grip.opacity(0.)
                .group_hover("details-splitter", |style| style.opacity(1.))
        });
    div()
        .id("details-splitter")
        .group("details-splitter")
        .absolute()
        .top_0()
        .bottom_0()
        .left(px(-8.))
        .w(px(16.))
        .cursor_col_resize()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, event: &MouseDownEvent, window, cx| {
                if event.click_count >= 2 {
                    this.reset_details_width(window, cx);
                } else {
                    this.begin_details_drag(f32::from(event.position.x), cx);
                }
                cx.stop_propagation();
            }),
        )
        .child(grip)
        .into_any_element()
}
