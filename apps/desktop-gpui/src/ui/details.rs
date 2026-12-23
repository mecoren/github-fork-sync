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
    ui::widgets,
};

pub fn render(
    app: &ForkSyncApp,
    _window: &mut Window,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let palette = Palette::current(cx);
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
        return div()
            .size_full()
            .flex()
            .flex_col()
            .overflow_hidden()
            .rounded(px(palette.shape.panel_radius))
            .border_1()
            .border_color(palette.hairline)
            .bg(palette.surface1)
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

    div()
        .relative()
        .size_full()
        .flex()
        .flex_col()
        .overflow_hidden()
        .rounded(px(palette.shape.panel_radius))
        .border_1()
        .border_color(palette.hairline)
        .bg(palette.surface1)
        .child(
            div()
                .px(px(16.))
                .pt(px(14.))
                .pb(px(12.))
                .flex()
                .flex_col()
                .gap(px(10.))
                .child(
                    div()
                        .flex()
                        .items_start()
                        .gap(px(10.))
                        .child(widgets::row_icon(
                            &palette,
                            if row.fork {
                                IconName::GitFork
                            } else {
                                IconName::Book
                            },
                            30.,
                            if row.fork { palette.ink2 } else { palette.ink3 },
                        ))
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
                                            .text_size(theme::font(9.5))
                                            .text_color(palette.ink3)
                                            .child("REPOSITORY"),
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
                                        } else {
                                            div()
                                                .min_w_0()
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
                                        .child(
                                            div()
                                                .h(px(20.))
                                                .px(px(if labeled { 8. } else { 6. }))
                                                .flex()
                                                .items_center()
                                                .flex_shrink_0()
                                                .rounded(px(palette.shape.chip_radius))
                                                .border_1()
                                                .border_color(if labeled && row.private {
                                                    palette.paper
                                                } else {
                                                    palette.hairline
                                                })
                                                .when(labeled && row.private, |this| {
                                                    this.bg(palette.paper)
                                                })
                                                .text_size(theme::font(11.))
                                                .text_color(if labeled && row.private {
                                                    palette.on_paper
                                                } else {
                                                    palette.ink3
                                                })
                                                .child(if row.private {
                                                    "Private"
                                                } else {
                                                    "Public"
                                                }),
                                        ),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap(px(6.))
                                        .text_size(theme::font(12.5))
                                        .text_color(palette.ink2)
                                        .child(widgets::status_symbol(
                                            &palette,
                                            status_kind,
                                            behind,
                                            13.,
                                        ))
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
                .pb(px(16.))
                .flex()
                .flex_col()
                .gap(px(18.))
                .when_some(detail, |this, detail| {
                    this.child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(8.))
                            .child(widgets::section_label(&palette, "状态详情"))
                            .child(
                                div()
                                    .p(px(10.))
                                    .flex()
                                    .items_start()
                                    .gap(px(8.))
                                    .rounded(px(10.))
                                    .border_1()
                                    .border_color(palette.hairline)
                                    .bg(palette.surface2)
                                    .child(widgets::status_symbol(
                                        &palette,
                                        status_kind,
                                        behind,
                                        14.,
                                    ))
                                    .child(
                                        div()
                                            .min_w_0()
                                            .flex_1()
                                            .text_size(theme::font(12.5))
                                            .line_height(relative(1.5))
                                            .text_color(palette.ink2)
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
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(6.))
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
                                }),
                        ),
                ),
        )
        .child(
            div()
                .px(px(12.))
                .py(px(10.))
                .flex()
                .items_center()
                .gap(px(8.))
                .border_t_1()
                .border_color(palette.hairline)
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
        .child(details_splitter(app, &palette, cx))
        .into_any_element()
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
    let value = div()
        .id(SharedString::from(element_id))
        .min_w_0()
        .flex_1()
        .overflow_hidden()
        .whitespace_nowrap()
        .text_ellipsis()
        .text_size(theme::font(12.5));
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
        .flex()
        .items_center()
        .gap(px(8.))
        .child(
            div()
                .w(px(60.))
                .flex_shrink_0()
                .text_size(theme::font(12.))
                .text_color(palette.ink3)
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
