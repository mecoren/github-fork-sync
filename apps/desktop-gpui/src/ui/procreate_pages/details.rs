//! Procreate 详情栏（canvas 模式）：工具栏 → 侧栏刻度 + 大画布压感笔触 →
//! 名称 + ×N → 图层列表（首行蓝底选中）→ 图层内容面板 → 底部同步按钮（保留拖拽把手）。

use gpui_kit::assets::IconName;
use gpui_kit::component::{Icon, scroll::ScrollableElement as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use gfs_model::{StatusKind, format};

use crate::{
    app::ForkSyncApp,
    theme::{self, Palette},
    ui::{procreate, widgets},
};

use super::{details_splitter, panel_card, shell_card};

pub fn render(
    app: &ForkSyncApp,
    palette: &Palette,
    _window: &mut Window,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let Some(p) = palette.procreate else {
        return div().into_any_element();
    };
    let top_bar = div()
        .h(px(40.))
        .flex_shrink_0()
        .px(px(14.))
        .flex()
        .items_center()
        .justify_between()
        .font_family(procreate::sans())
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(7.))
                .text_size(theme::font(12.))
                .text_color(p.ink2)
                .child(
                    Icon::new(IconName::PenTool)
                        .size(px(13.))
                        .text_color(p.ink2),
                )
                .child("画布 · 仓库详情"),
        )
        .child(
            div()
                .id("procreate-details-close")
                .size(px(28.))
                .rounded(px(6.))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .text_color(p.ink2)
                .hover(move |style| style.bg(p.row_hover).text_color(p.ink))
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
            .min_h_0()
            .flex()
            .flex_col()
            .font_family(procreate::sans())
            .child(top_bar)
            .child(
                div().flex_1().min_h_0().p(px(12.)).child(
                    procreate::canvas_surface(palette, 280.)
                        .child(procreate::drawing_grid(palette))
                        .child(
                            div()
                                .size_full()
                                .flex()
                                .flex_col()
                                .items_center()
                                .justify_center()
                                .gap(px(8.))
                                .child(
                                    Icon::new(IconName::Plus)
                                        .size(px(24.))
                                        .text_color(p.canvas_ink2),
                                )
                                .child(
                                    div()
                                        .font_family(procreate::display())
                                        .text_size(theme::font(16.))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(p.stroke)
                                        .child("选择一支笔"),
                                )
                                .child(
                                    div()
                                        .max_w(px(240.))
                                        .text_center()
                                        .text_size(theme::font(12.))
                                        .line_height(relative(1.5))
                                        .text_color(p.canvas_ink2)
                                        .child("单击图库里的仓库，在黑色画布上查看它的压感笔触与图层。"),
                                ),
                        ),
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

    // 压感笔触数据：当前列表里优先取 behind > 0 的 13 个其他仓库（不足补其它），末点 = 当前仓库。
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
    let max_value = others.iter().copied().max().unwrap_or(0).max(1);
    let seed = (id as u32).wrapping_mul(2654435761) ^ 0x5052_4F43;

    // ① 画布模式：侧栏刻度 + 黑色画布（蓝笔触 + 左上 ×N）。
    let canvas_block = div()
        .w_full()
        .flex()
        .items_start()
        .gap(px(6.))
        .child(procreate::scale_ruler(palette, 192., max_value, behind))
        .child(
            procreate::canvas_surface(palette, 192.)
                .flex_1()
                .child(procreate::stroke_canvas(&others, p.blue, seed))
                .child(
                    div()
                        .absolute()
                        .top(px(9.))
                        .left(px(10.))
                        .px(px(6.))
                        .py(px(3.))
                        .rounded(px(3.))
                        .bg(p.void)
                        .flex()
                        .flex_col()
                        .font_family(procreate::sans())
                        .child(
                            procreate::tabular(div())
                                .text_size(theme::font(18.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .line_height(relative(1.1))
                                .text_color(p.stroke)
                                .child(format!("×{behind}")),
                        )
                        .child(
                            div()
                                .text_size(theme::font(10.))
                                .text_color(p.canvas_ink2)
                                .child("当前笔触 · 列表 14 个仓库"),
                        ),
                ),
        );

    // ② 名称 + 倍数（大字只给 28pt 名称与数字）。
    let identity = div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(2.))
        .font_family(procreate::sans())
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(9.))
                .child(
                    div()
                        .min_w(px(0.))
                        .flex_1()
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .font_family(procreate::display())
                        .text_size(theme::font(palette.typography.detail_title_size))
                        .font_weight(palette.weight(palette.typography.detail_title_weight))
                        .line_height(relative(1.12))
                        .text_color(p.ink)
                        .child(row.name.to_string()),
                )
                .child(
                    procreate::tabular(div())
                        .flex_shrink_0()
                        .text_size(theme::font(16.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(p.ink2)
                        .child(format!("×{behind}")),
                ),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(7.))
                .text_size(theme::font(12.))
                .text_color(p.ink2)
                .child(format!("@{}", row.owner))
                .child(div().text_color(p.ink3).child("·"))
                .child(branch.clone())
                .child(div().text_color(p.ink3).child("·"))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(5.))
                        .child(widgets::dot(palette.status(status_kind), 6.))
                        .child(status_text.clone()),
                ),
        );

    // ③ 图层面板：4 行（首行蓝底选中），每行左侧 44×34 小黑画布缩略图。
    let why_summary = if behind > 0 {
        format!("默认分支落后上游 {behind} 个提交，本地领先 {ahead} 个。")
    } else {
        format!("{status_text} · 本地领先 {ahead} 个提交。")
    };
    let source_summary = match &parent_name {
        Some(parent) => format!("{branch} ← {parent} / {parent_branch}"),
        None => format!("{branch} · 没有上游仓库"),
    };
    let layers = shell_card(palette)
        .w_full()
        .p(px(6.))
        .flex()
        .flex_col()
        .child(
            div()
                .h(px(34.))
                .px(px(8.))
                .flex()
                .items_center()
                .justify_between()
                .font_family(procreate::sans())
                .child(
                    div()
                        .text_size(theme::font(15.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(p.ink)
                        .child("图层"),
                )
                .child(
                    div()
                        .text_size(theme::font(11.5))
                        .text_color(p.ink2)
                        .child("4 层 · 首层为当前说明"),
                ),
        )
        .child(procreate::layer_row(
            palette,
            0,
            procreate::ThumbKind::Stroke,
            "为什么落后",
            why_summary.clone(),
            true,
        ))
        .child(procreate::layer_row(
            palette,
            1,
            procreate::ThumbKind::Icon(if row.fork {
                IconName::GitFork
            } else {
                IconName::Book
            }),
            "这是什么",
            description.clone(),
            false,
        ))
        .child(procreate::layer_row(
            palette,
            2,
            procreate::ThumbKind::Text,
            "来源",
            source_summary,
            false,
        ))
        .child(procreate::layer_row(
            palette,
            3,
            procreate::ThumbKind::Solid,
            "更新与属性",
            format!("{language} · {updated} · {visibility}"),
            false,
        ));

    // ④ 图层内容面板：保留全部信息与链接。
    let kv_row = |label: &str, value: SharedString| {
        div()
            .w_full()
            .py(px(3.))
            .flex()
            .items_center()
            .justify_between()
            .gap(px(12.))
            .font_family(procreate::sans())
            .text_size(theme::font(12.5))
            .child(
                div()
                    .flex_shrink_0()
                    .text_color(p.ink2)
                    .child(label.to_owned()),
            )
            .child(
                div()
                    .min_w(px(0.))
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(p.ink)
                    .child(value),
            )
    };
    let section = |title: &str, body: AnyElement, divider: bool| {
        div()
            .w_full()
            .py(px(11.))
            .flex()
            .flex_col()
            .gap(px(5.))
            .font_family(procreate::sans())
            .when(divider, |this| this.border_b_1().border_color(p.hair))
            .child(
                div()
                    .text_size(theme::font(12.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.ink2)
                    .child(title.to_owned()),
            )
            .child(body)
    };
    let why_body = div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(4.))
        .child(
            div()
                .font_family(procreate::sans())
                .text_size(theme::font(13.))
                .line_height(relative(1.5))
                .text_color(p.ink)
                .child(why_summary),
        )
        .when_some(detail_note.clone(), |this, note| {
            this.child(
                div()
                    .font_family(procreate::sans())
                    .text_size(theme::font(12.))
                    .line_height(relative(1.45))
                    .text_color(p.ink2)
                    .child(note),
            )
        });
    let what_body = div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(4.))
        .child(
            div()
                .font_family(procreate::sans())
                .text_size(theme::font(13.))
                .line_height(relative(1.5))
                .text_color(p.ink)
                .child(description.clone()),
        )
        .child(
            div()
                .font_family(procreate::sans())
                .text_size(theme::font(12.))
                .text_color(p.ink2)
                .child(format!(
                    "语言 {language} · Stars {} · {visibility}",
                    row.stars
                )),
        );
    let source_body = div()
        .w_full()
        .flex()
        .flex_col()
        .font_family(procreate::sans())
        .child(kv_row("默认分支", branch.clone().into()))
        .when_some(parent_name.clone(), |this, name| {
            this.child(kv_row("上游仓库", name.into()))
        })
        .child(kv_row("上游分支", parent_branch.clone().into()))
        .when_some(upstream_url.clone(), |this, url| {
            let url_for_click = url.clone();
            this.child(
                div()
                    .id("procreate-source-link")
                    .py(px(4.))
                    .flex()
                    .items_center()
                    .justify_end()
                    .gap(px(4.))
                    .font_family(procreate::sans())
                    .text_size(theme::font(12.5))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(p.ink)
                    .cursor_pointer()
                    .hover(move |style| style.text_color(p.blue))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.open_url(&url_for_click, cx);
                    }))
                    .child("打开上游仓库")
                    .child(
                        Icon::new(IconName::SquareArrowOutUpRight)
                            .size(px(12.))
                            .text_color(p.ink2),
                    ),
            )
        });
    let meta_body = div()
        .w_full()
        .flex()
        .flex_col()
        .font_family(procreate::sans())
        .child(kv_row("最近提交", updated.clone().into()))
        .child(kv_row("仓库编号", format!("GH-{id}").into()))
        .child(kv_row("可见性", visibility.to_owned().into()));

    let inspector = panel_card(palette)
        .w_full()
        .px(px(14.))
        .py(px(4.))
        .flex()
        .flex_col()
        .child(section("为什么落后", why_body.into_any_element(), true))
        .child(section("这是什么", what_body.into_any_element(), true))
        .child(section("来源", source_body.into_any_element(), true))
        .child(section("更新与属性", meta_body.into_any_element(), false));

    let scroll_body = div().flex_1().min_h_0().overflow_y_scrollbar().child(
        div()
            .w_full()
            .px(px(12.))
            .pt(px(2.))
            .pb(px(10.))
            .flex()
            .flex_col()
            .gap(px(12.))
            .child(canvas_block)
            .child(identity)
            .child(layers)
            .child(inspector),
    );

    // ⑤ 底部动作：打开 / 检查 / 同步此仓库（保留 ids 与右键浏览器菜单）。
    let footer = div()
        .flex_shrink_0()
        .px(px(12.))
        .py(px(10.))
        .border_t_1()
        .border_color(p.hair)
        .bg(p.bg)
        .flex()
        .items_center()
        .gap(px(6.))
        .font_family(procreate::sans())
        .child(
            div()
                .w(px(74.))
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
                .w(px(74.))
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
        .child(
            div().flex_1().min_w(px(0.)).child(widgets::with_icon_probe(
                widgets::icon_text_button(
                    "details-sync",
                    "details-sync",
                    IconName::GitFork,
                    if busy_sync {
                        "同步中…"
                    } else {
                        "同步此仓库"
                    },
                    palette,
                    widgets::Tone::Primary,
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
        .font_family(procreate::sans())
        .child(top_bar)
        .child(scroll_body)
        .child(footer)
        .child(details_splitter(palette, app.details_drag.is_some(), cx))
        .into_any_element()
}
