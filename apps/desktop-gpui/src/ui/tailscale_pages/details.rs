//! Tailscale 详情栏（detail）：设备头（图标 / 名字 / 等宽地址 / 状态点 / 胶囊）→ what 一段 →
//! 拓扑画布讲 why → 同屏对比走势卡 → 等宽键值块 → 底部实心动作栏（保留拖拽把手）。

use gpui_kit::assets::IconName;
use gpui_kit::component::{Icon, scroll::ScrollableElement as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use gfs_model::{RepoRow, RepoStatus, StatusKind};

use crate::{
    app::ForkSyncApp,
    theme::{self, Palette},
    ui::tailscale,
};

use super::{
    details_splitter, focus_topology, icon_tile, panel_card, status_short_label, status_state_label,
};

fn status_dot_color(palette: &Palette, kind: StatusKind) -> Hsla {
    let Some(ts) = palette.tailscale else {
        return palette.ink3;
    };
    match kind {
        StatusKind::Latest | StatusKind::Synced => ts.green,
        StatusKind::Behind | StatusKind::Ahead | StatusKind::Checking => palette.accent,
        StatusKind::Problem => palette.urgent,
        StatusKind::Unknown => palette.ink3,
    }
}

/// 详情用三段拓扑：字段来源与列表 Hero 一致（上游 → 仓库 → 近黑结果节点）。
fn row_topology(row: &RepoRow, status: Option<&RepoStatus>) -> tailscale::TopologyData {
    let branch = row.default_branch.to_string();
    let (parent_title, parent_branch) = match row.parent_full_name.as_ref() {
        Some(parent) => (
            parent
                .rsplit('/')
                .next()
                .unwrap_or(parent.as_ref())
                .to_owned(),
            row.parent_default_branch
                .as_ref()
                .map(|branch| branch.to_string())
                .unwrap_or_else(|| "—".to_owned()),
        ),
        None => ("no upstream".to_owned(), "—".to_owned()),
    };
    let behind = status.map_or(0, |status| status.behind);
    let ahead = status.map_or(0, |status| status.ahead);
    let kind = status.map_or(StatusKind::Unknown, |status| status.kind);
    let result_sub = if behind > 0 {
        format!("本地领先 +{ahead}")
    } else if matches!(kind, StatusKind::Unknown | StatusKind::Checking) {
        "待检查".to_owned()
    } else {
        "已是最新".to_owned()
    };
    tailscale::TopologyData {
        trigger_label: "UPSTREAM".into(),
        trigger_title: parent_title.into(),
        trigger_sub: parent_branch.into(),
        app_label: if row.fork { "FORK" } else { "REPO" }.into(),
        app_title: row.name.to_string().into(),
        app_sub: branch.into(),
        result_label: "BEHIND".into(),
        result_value: behind.to_string().into(),
        result_sub: result_sub.into(),
        left_link: "tracks".into(),
        left_dashed: true,
        left_active: false,
        right_link: if behind > 0 {
            format!("-{behind}")
        } else {
            "0".to_owned()
        }
        .into(),
        right_active: behind > 0,
    }
}

pub fn render(
    app: &ForkSyncApp,
    palette: &Palette,
    window: &mut Window,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let Some(ts) = palette.tailscale else {
        return div().into_any_element();
    };
    let top_bar = div()
        .h(px(40.))
        .flex_shrink_0()
        .px(px(14.))
        .flex()
        .items_center()
        .justify_between()
        .border_b_1()
        .border_color(palette.hairline)
        .font_family(tailscale::sans())
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .child(
                    div()
                        .font_family(tailscale::mono())
                        .text_size(theme::font(10.5))
                        .text_color(palette.ink2)
                        .child("DEVICE"),
                )
                .child(div().text_color(palette.ink3).child("/"))
                .child(
                    div()
                        .text_size(theme::font(12.))
                        .text_color(palette.ink2)
                        .child("仓库详情"),
                ),
        )
        .child(
            div()
                .id("tailscale-details-close")
                .size(px(28.))
                .rounded(px(6.))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .text_color(palette.ink2)
                .hover(move |style| style.bg(palette.hover).text_color(ts.ink0))
                .tooltip(crate::ui::widgets::text_tooltip("收起详情栏"))
                .on_click(cx.listener(|this, _, window, cx| {
                    this.toggle_details(window, cx);
                }))
                .child(Icon::new(IconName::PanelRight).size(px(15.))),
        );

    let Some(row) = app.detail_repo() else {
        return div()
            .relative()
            .size_full()
            .min_h_0()
            .flex()
            .flex_col()
            .font_family(tailscale::sans())
            .child(top_bar)
            .child(
                div().flex_1().min_h_0().p(px(12.)).child(
                    panel_card(palette)
                        .w_full()
                        .p(px(10.))
                        .child(tailscale::topology_canvas(
                            palette,
                            div()
                                .h(px(260.))
                                .w_full()
                                .flex()
                                .flex_col()
                                .items_center()
                                .justify_center()
                                .gap(px(8.))
                                .child(icon_tile(palette, IconName::GitFork, 44., false))
                                .child(
                                    div()
                                        .text_size(theme::font(17.))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(ts.ink0)
                                        .child("选择一台设备"),
                                )
                                .child(
                                    div()
                                        .max_w(px(250.))
                                        .text_center()
                                        .font_family(tailscale::sans())
                                        .text_size(theme::font(12.5))
                                        .line_height(relative(1.5))
                                        .text_color(palette.ink2)
                                        .child(
                                            "单击列表里的仓库，查看它和上游之间的连线与落后原因。",
                                        ),
                                ),
                        )),
                ),
            )
            .child(details_splitter(palette, app.details_drag.is_some(), cx))
            .into_any_element();
    };

    let status = app.status_of(row.id);
    let status_kind = status
        .map(|status| status.kind)
        .unwrap_or(StatusKind::Unknown);
    let behind = status.map(|status| status.behind).unwrap_or(0);
    let ahead = status.map(|status| status.ahead).unwrap_or(0);
    // 头部状态只写短语（落后 / 已是最新…），具体数字留给拓扑链路标签与结果节点。
    let status_text = status_short_label(status_kind).to_owned();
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
        .map(|stamp| tailscale::iso_date(stamp.date()))
        .unwrap_or_else(|| "—".to_owned());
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
        "archived"
    } else if row.private {
        "private"
    } else {
        "public"
    };
    let address = format!("{}/{}", row.owner, row.name);

    // 节点宽度按详情栏宽度计算，保证 3 节点 + 2 条最小链路完整落在画布内。
    let pane_width =
        crate::app::clamp_details_width(window, app, app.settings.value.details_width.max(420.));
    let node_width = ((pane_width - 140.) / 3.).clamp(72., 130.);
    let max_inner = (pane_width - 80.).max(220.);

    let status_color = status_dot_color(palette, status_kind);
    let appear = if row.fork { "fork" } else { "repo" };
    let header = div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(6.))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(10.))
                .child(icon_tile(
                    palette,
                    if row.fork {
                        IconName::GitFork
                    } else {
                        IconName::Book
                    },
                    44.,
                    false,
                ))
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
                                .font_family(tailscale::display())
                                .text_size(theme::font(
                                    palette.typography.detail_title_size.min(22.),
                                ))
                                .font_weight(palette.weight(palette.typography.detail_title_weight))
                                .line_height(relative(1.12))
                                .text_color(ts.ink0)
                                .child(row.name.to_string()),
                        )
                        .child(
                            div()
                                .min_w(px(0.))
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .text_ellipsis()
                                .font_family(tailscale::mono())
                                .text_size(theme::font(11.))
                                .line_height(relative(1.25))
                                .text_color(palette.ink2)
                                .child(address),
                        ),
                ),
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(6.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .child(div().size(px(6.)).rounded_full().bg(status_color))
                        .child(
                            div()
                                .font_family(tailscale::sans())
                                .text_size(theme::font(12.5))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(ts.ink0)
                                .child(status_text.clone()),
                        ),
                )
                .child(tailscale::tag_capsule(palette, appear, false))
                .child(tailscale::tag_capsule(palette, visibility, false))
                .when(row.stars > 0, |this| {
                    this.child(tailscale::tag_capsule(
                        palette,
                        format!("stars {}", row.stars),
                        false,
                    ))
                }),
        );

    let what = div()
        .w_full()
        .font_family(tailscale::sans())
        .text_size(theme::font(13.5))
        .line_height(relative(1.55))
        .text_color(if row.description.trim().is_empty() {
            palette.ink2
        } else {
            palette.ink
        })
        .child(description);

    let why = if behind > 0 {
        format!("默认分支 {branch} 落后上游 {behind} 个提交，本地领先 {ahead} 个。")
    } else if status.is_some() {
        format!("{status_text} · 本地领先 {ahead} 个提交。")
    } else {
        "尚未检查状态，点击「检查」对比上游与本地分支。".to_owned()
    };

    // 拓扑画布（why）：白卡内一块暖白纸色点阵区 + 节点浮在上面。
    let topology = {
        let table_data = app.table_data();
        let data = match table_data.cells.iter().find(|cell| cell.id == id) {
            Some(cell) => focus_topology(cell, Some(row), status),
            None => row_topology(row, status),
        };
        tailscale::topology(palette, &data, node_width, max_inner)
    };
    let why_card = panel_card(palette)
        .w_full()
        .flex()
        .flex_col()
        .child(
            div()
                .px(px(12.))
                .pt(px(10.))
                .pb(px(8.))
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .font_family(tailscale::mono())
                        .text_size(theme::font(10.))
                        .text_color(palette.ink2)
                        .child("TOPOLOGY"),
                )
                .child(
                    div()
                        .font_family(tailscale::mono())
                        .text_size(theme::font(10.))
                        .text_color(palette.ink2)
                        .child(status_state_label(status_kind)),
                ),
        )
        .child(div().px(px(12.)).child(topology))
        .child(
            div()
                .px(px(12.))
                .pt(px(8.))
                .pb(px(12.))
                .flex()
                .flex_col()
                .gap(px(4.))
                .child(
                    div()
                        .font_family(tailscale::sans())
                        .text_size(theme::font(13.))
                        .line_height(relative(1.5))
                        .text_color(palette.ink)
                        .child(why),
                )
                .when_some(detail_note.clone(), |this, note| {
                    this.child(
                        div()
                            .font_family(tailscale::sans())
                            .text_size(theme::font(12.))
                            .line_height(relative(1.45))
                            .text_color(palette.ink2)
                            .child(note),
                    )
                }),
        );

    // 走势卡：同屏真实落后数（末点绿色带光环 = 当前仓库），无面积渐变。
    let series = tailscale::same_screen_series(&app.table_data(), id, 14);
    let trend = panel_card(palette)
        .w_full()
        .p(px(12.))
        .flex()
        .flex_col()
        .gap(px(6.))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(8.))
                .child(
                    div()
                        .font_family(tailscale::sans())
                        .text_size(theme::font(13.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(ts.ink0)
                        .child("同屏对比 · 落后提交数"),
                )
                .child(
                    div()
                        .font_family(tailscale::mono())
                        .text_size(theme::font(10.))
                        .text_color(palette.ink2)
                        .child("last = current"),
                ),
        )
        .child(tailscale::trend_line(palette, &series, 128.))
        .child(
            div()
                .font_family(tailscale::sans())
                .text_size(theme::font(11.5))
                .line_height(relative(1.45))
                .text_color(palette.ink2)
                .child("每个点是一个仓库的落后提交数，末点绿色为当前仓库。"),
        );

    // 等宽键值块：默认分支 / 上游 / 语言 / Stars / 可见性 / 最近提交 / 仓库编号。
    let kv = |label: &'static str, value: SharedString, mono: bool| {
        div()
            .w_full()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(10.))
            .child(
                div()
                    .flex_shrink_0()
                    .font_family(tailscale::sans())
                    .text_size(theme::font(11.5))
                    .text_color(palette.ink2)
                    .child(label),
            )
            .child(
                div()
                    .min_w(px(0.))
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .font_family(if mono {
                        tailscale::mono()
                    } else {
                        tailscale::sans()
                    })
                    .text_size(theme::font(if mono { 11.5 } else { 12.5 }))
                    .text_color(ts.ink0)
                    .child(value),
            )
    };
    let kv_card = panel_card(palette)
        .w_full()
        .px(px(14.))
        .py(px(12.))
        .flex()
        .flex_col()
        .gap(px(10.))
        .child(
            div()
                .w_full()
                .flex()
                .gap(px(18.))
                .child(
                    div()
                        .min_w(px(0.))
                        .flex_1()
                        .flex()
                        .flex_col()
                        .gap(px(8.))
                        .child(kv("默认分支", branch.clone().into(), true))
                        .child(kv(
                            "上游仓库",
                            parent_name.clone().unwrap_or_else(|| "—".to_owned()).into(),
                            true,
                        ))
                        .child(kv("上游分支", parent_branch.clone().into(), true))
                        .child(kv("语言", language.clone().into(), language.is_ascii())),
                )
                .child(
                    div()
                        .min_w(px(0.))
                        .flex_1()
                        .flex()
                        .flex_col()
                        .gap(px(8.))
                        .child(kv("stars", row.stars.to_string().into(), true))
                        .child(kv("可见性", visibility.to_owned().into(), true))
                        .child(kv("最近提交", updated.clone().into(), true))
                        .child(kv("仓库编号", format!("#{id}").into(), true)),
                ),
        )
        .when_some(upstream_url.clone(), |this, url| {
            let url_for_click = url.clone();
            this.child(div().w_full().h(px(1.)).bg(palette.hairline))
                .child(
                    div()
                        .id("tailscale-source-link")
                        .flex()
                        .items_center()
                        .justify_end()
                        .gap(px(5.))
                        .cursor_pointer()
                        .font_family(tailscale::sans())
                        .text_size(theme::font(12.5))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(ts.blue_ink)
                        .hover(move |style| style.opacity(0.72))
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

    let scroll_body = div().flex_1().min_h_0().overflow_y_scrollbar().child(
        div()
            .w_full()
            .px(px(12.))
            .pt(px(12.))
            .pb(px(12.))
            .flex()
            .flex_col()
            .gap(px(12.))
            .child(header)
            .child(what)
            .child(why_card)
            .child(trend)
            .child(kv_card),
    );

    // 底部实心栏：打开 / 检查 / 同步此仓库（保留 ids 与右键浏览器菜单）。
    let footer = div()
        .flex_shrink_0()
        .px(px(12.))
        .py(px(10.))
        .border_t_1()
        .border_color(ts.edge)
        .bg(palette.surface1)
        .flex()
        .items_center()
        .gap(px(6.))
        .font_family(tailscale::sans())
        .child(
            div()
                .w(px(74.))
                .flex_shrink_0()
                .child(crate::ui::widgets::with_icon_probe(
                    crate::ui::widgets::icon_text_button(
                        "details-open",
                        "details-open",
                        IconName::SquareArrowOutUpRight,
                        "打开",
                        palette,
                        crate::ui::widgets::Tone::Secondary,
                        false,
                    )
                    .w_full()
                    .tooltip(crate::ui::widgets::text_tooltip(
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
                .w(px(74.))
                .flex_shrink_0()
                .child(crate::ui::widgets::with_icon_probe(
                    crate::ui::widgets::icon_text_button(
                        "details-check",
                        "details-check",
                        IconName::ListCheck,
                        "检查",
                        palette,
                        crate::ui::widgets::Tone::Secondary,
                        busy_check,
                    )
                    .disabled(actions_disabled)
                    .w_full()
                    .tooltip(crate::ui::widgets::text_tooltip("检查此仓库的上游状态"))
                    .on_click(cx.listener(move |this, _, _, cx| this.check_single(id, cx))),
                    "details-check",
                )),
        )
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .child(crate::ui::widgets::with_icon_probe(
                    crate::ui::widgets::icon_text_button(
                        "details-sync",
                        "details-sync",
                        IconName::GitFork,
                        if busy_sync {
                            "同步中…"
                        } else {
                            "同步此仓库"
                        },
                        palette,
                        crate::ui::widgets::Tone::Primary,
                        busy_sync,
                    )
                    .disabled(actions_disabled)
                    .w_full()
                    .on_click(cx.listener(move |this, _, _, cx| this.sync_single(id, cx))),
                    "details-sync",
                )),
        );

    div()
        .relative()
        .size_full()
        .min_h_0()
        .flex()
        .flex_col()
        .overflow_hidden()
        .font_family(tailscale::sans())
        .child(top_bar)
        .child(scroll_body)
        .child(footer)
        .child(details_splitter(palette, app.details_drag.is_some(), cx))
        .into_any_element()
}
