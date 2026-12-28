//! PlayStation 详情栏（主机游戏主页结构）：
//! 顶栏 → 76pt 图标 + 来源眉标 → 34 Light 名称（多行不截断）→ **行动排紧跟标题**
//! （PS Blue 胶囊「× 打开 GitHub」持有全屏唯一焦点框 + 玻璃「△ 检查」「□ 同步」）→
//! 乘号键 × 落后数 + 针状序列 → 两张玻璃信息卡（仓库信息 / 同步状态）→ 页底按键提示。

use gpui_kit::assets::IconName;
use gpui_kit::component::{Icon, scroll::ScrollableElement as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use gfs_model::format;

use crate::{
    app::ForkSyncApp,
    theme::{self, Palette},
    ui::{
        playstation::{self, FaceSymbol},
        widgets,
    },
};

use super::{details_splitter, glass_panel, hint_item, kv_row, link_row};

pub fn render(
    app: &ForkSyncApp,
    palette: &Palette,
    _window: &mut Window,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let Some(ps) = palette.playstation else {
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
        .font_family(playstation::sans())
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .child(
                    div()
                        .text_size(theme::font(10.5))
                        .font_weight(FontWeight::MEDIUM)
                        .line_height(relative(1.3))
                        .text_color(ps.mist)
                        .child(playstation::wide_label("DETAIL")),
                )
                .child(div().text_color(ps.mist.opacity(0.6)).child("·"))
                .child(
                    div()
                        .text_size(theme::font(12.))
                        .text_color(ps.mist)
                        .child("仓库详情"),
                ),
        )
        .child(
            div()
                .id("playstation-details-close")
                .size(px(28.))
                .rounded_full()
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .text_color(ps.mist)
                .hover(move |style| style.bg(ps.row_selected).text_color(ps.white))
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
            .font_family(playstation::sans())
            .child(top_bar)
            .child(
                div().flex_1().min_h_0().p(px(12.)).child(
                    glass_panel(palette)
                        .w_full()
                        .h_full()
                        .flex()
                        .flex_col()
                        .items_center()
                        .justify_center()
                        .gap(px(10.))
                        .child(playstation::face_disc(palette, 104.))
                        .child(
                            div()
                                .font_family(playstation::display())
                                .text_size(theme::font(22.))
                                .font_weight(FontWeight::LIGHT)
                                .line_height(relative(1.2))
                                .text_color(ps.white)
                                .child("选择一个仓库"),
                        )
                        .child(
                            div()
                                .max_w(px(250.))
                                .text_center()
                                .font_family(playstation::sans())
                                .text_size(theme::font(12.5))
                                .line_height(relative(1.55))
                                .text_color(ps.mist)
                                .child("单击列表里的仓库，像打开一张主机游戏主页那样查看落后、上游与动作。"),
                        ),
                ),
            )
            .child(details_splitter(palette, app.details_drag.is_some(), cx))
            .into_any_element();
    };

    let status = app.status_of(row.id);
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
        app.checking && status.is_some_and(|status| status.kind == gfs_model::StatusKind::Checking);
    let busy_sync = app.syncing && app.sync_selected.contains(&id);
    let actions_disabled = app.checking || app.syncing;
    let html_url = row.html_url.to_string();
    let menu_url = html_url.clone();
    let upstream_url = row
        .parent_full_name
        .as_ref()
        .map(|name| format!("https://github.com/{name}"));
    let parent_name = row
        .parent_full_name
        .as_ref()
        .map(|name| name.to_string())
        .unwrap_or_else(|| "—".into());
    let branch = row.default_branch.to_string();
    let language = row
        .language
        .as_ref()
        .map(|language| language.to_string())
        .unwrap_or_else(|| "—".into());
    let updated = row
        .latest_commit_at
        .map(|stamp| {
            let date = stamp.date();
            format!(
                "{:04}-{:02}-{:02}",
                date.year(),
                u8::from(date.month()),
                date.day()
            )
        })
        .unwrap_or_else(|| "—".to_owned());
    let visibility = if row.archived {
        "已归档"
    } else if row.private {
        "私有"
    } else {
        "公开"
    };
    let owner = row.owner.to_string();
    let name = row.name.to_string();
    let description = if row.description.trim().is_empty() {
        "暂无仓库描述。".to_owned()
    } else {
        row.description.to_string()
    };
    let homepage = row.homepage.clone();

    // 头部：76pt 图标 + 来源 / 可见性眉标 → 34 Light 名称（换行不截断）→ 副题与描述。
    let header = div()
        .w_full()
        .flex()
        .items_start()
        .gap(px(14.))
        .child(playstation::repo_tile(
            palette,
            if row.fork {
                IconName::GitFork
            } else {
                IconName::Book
            },
            76.,
        ))
        .child(
            div()
                .min_w(px(0.))
                .flex_1()
                .flex()
                .flex_col()
                .gap(px(4.))
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap(px(6.))
                        .font_family(playstation::sans())
                        .text_size(theme::font(10.5))
                        .font_weight(FontWeight::MEDIUM)
                        .line_height(relative(1.3))
                        .text_color(ps.mist)
                        .child(playstation::wide_label(if row.fork {
                            "FORK"
                        } else {
                            "REPOSITORY"
                        }))
                        .child(div().text_color(ps.mist.opacity(0.6)).child("·"))
                        .child(format!("{owner} / {visibility}")),
                )
                .child(
                    // 多行标题永不截断：名称换行显示，不用省略号。
                    div()
                        .w_full()
                        .font_family(playstation::display())
                        .text_size(theme::font(32.))
                        .font_weight(FontWeight::LIGHT)
                        .line_height(relative(1.12))
                        .text_color(ps.white)
                        .child(name),
                )
                .child(
                    div()
                        .font_family(playstation::sans())
                        .text_size(theme::font(12.5))
                        .line_height(relative(1.45))
                        .text_color(ps.mist)
                        .child(format!("默认分支 {branch} · {status_text}")),
                )
                .child(
                    div()
                        .font_family(playstation::sans())
                        .text_size(theme::font(12.5))
                        .line_height(relative(1.5))
                        .text_color(if row.description.trim().is_empty() {
                            ps.mist
                        } else {
                            ps.white.opacity(0.92)
                        })
                        .child(description),
                ),
        );

    // 行动排紧跟标题：主行动「× 打开 GitHub」持有本屏唯一焦点框（一屏一框铁律）。
    let open_url = html_url.clone();
    let open_pill = playstation::console_button(
        "details-open",
        palette,
        true,
        Some(FaceSymbol::Cross),
        "打开 GitHub",
        false,
    )
    .tooltip(widgets::text_tooltip(
        "在浏览器中打开仓库，右键可选择浏览器",
    ))
    .on_click(cx.listener(move |this, _, _, cx| this.open_url(&open_url, cx)))
    .on_mouse_down(
        MouseButton::Right,
        cx.listener(move |this, event: &MouseDownEvent, _, cx| {
            cx.stop_propagation();
            this.open_link_menu(Some(menu_url.clone()), event.position, cx);
        }),
    );
    let open_ring = playstation::focus_ring(palette, palette.shape.control_radius, open_pill);

    let mut check_pill = playstation::console_button(
        "details-check",
        palette,
        false,
        Some(FaceSymbol::Triangle),
        if busy_check { "检查中…" } else { "检查" },
        actions_disabled,
    )
    .tooltip(widgets::text_tooltip("检查此仓库的上游状态"));
    if !actions_disabled {
        check_pill =
            check_pill.on_click(cx.listener(move |this, _, _, cx| this.check_single(id, cx)));
    }
    let mut sync_pill = playstation::console_button(
        "details-sync",
        palette,
        false,
        Some(FaceSymbol::Square),
        if busy_sync { "同步中…" } else { "同步" },
        actions_disabled,
    )
    .tooltip(widgets::text_tooltip("同步此 Fork 的默认分支"));
    if !actions_disabled {
        sync_pill = sync_pill.on_click(cx.listener(move |this, _, _, cx| this.sync_single(id, cx)));
    }
    let action_row = div()
        .w_full()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(10.))
        .child(open_ring)
        .child(check_pill)
        .child(sync_pill);

    // 乘号键 × 落后数 + 针状序列：同屏仓库落后数排序，末根白色 = 当前仓库。
    let mut needle_values: Vec<u32> = app
        .repos
        .iter()
        .filter(|repo| repo.id != id)
        .map(|repo| app.status_of(repo.id).map_or(0, |status| status.behind))
        .collect();
    needle_values.sort_unstable_by(|a, b| b.cmp(a));
    needle_values.truncate(11);
    needle_values.push(behind);
    let needle_count = needle_values.len();
    let number_row = div()
        .w_full()
        .flex()
        .items_center()
        .gap(px(14.))
        .child(playstation::key_number(
            palette,
            behind.to_string(),
            Some("次落后"),
            50.,
            ps.white,
        ))
        .child(
            div()
                .min_w(px(0.))
                .flex_1()
                .flex()
                .flex_col()
                .items_end()
                .gap(px(4.))
                .child(playstation::needles(palette, &needle_values, 132., 50.))
                .child(
                    div()
                        .font_family(playstation::sans())
                        .text_size(theme::font(10.))
                        .text_color(ps.mist)
                        .child(format!("同屏 {needle_count} 个仓库 · 末根 = 当前")),
                ),
        );

    // 两张玻璃信息卡：仓库信息（□）/ 同步状态（○），符号只出现在信息卡标题。
    let info_card = glass_panel(palette)
        .w_full()
        .px(px(14.))
        .py(px(10.))
        .flex()
        .flex_col()
        .gap(px(7.))
        .child(playstation::card_title(
            palette,
            FaceSymbol::Square,
            "仓库信息",
            Some(playstation::wide_label("INFO").into()),
        ))
        .child(kv_row(palette, "默认分支", branch.clone().into()))
        .child(kv_row(palette, "语言", language.into()))
        .child(kv_row(palette, "Stars", row.stars.to_string().into()))
        .child(kv_row(palette, "可见性", visibility.to_owned().into()))
        .child(kv_row(palette, "最近提交", updated.into()));

    let mut status_card = glass_panel(palette)
        .w_full()
        .px(px(14.))
        .py(px(10.))
        .flex()
        .flex_col()
        .gap(px(7.))
        .child(playstation::card_title(
            palette,
            FaceSymbol::Circle,
            "同步状态",
            Some(status_text.clone().into()),
        ))
        .child(
            div()
                .w_full()
                .flex()
                .flex_col()
                .gap(px(3.))
                .child(
                    div()
                        .font_family(playstation::sans())
                        .text_size(theme::font(12.5))
                        .line_height(relative(1.5))
                        .text_color(ps.white)
                        .child(format!("落后 {behind} 个提交 · 本地领先 {ahead} 个")),
                )
                .when_some(detail_note, |this, note| {
                    this.child(
                        div()
                            .font_family(playstation::sans())
                            .text_size(theme::font(11.5))
                            .line_height(relative(1.45))
                            .text_color(ps.mist)
                            .child(note),
                    )
                }),
        )
        .child(div().w_full().h(px(1.)).bg(ps.glass_rim))
        .child(link_row(
            palette,
            "上游仓库",
            parent_name,
            upstream_url,
            format!("details-upstream-url-{id}"),
            cx,
        ))
        .child(link_row(
            palette,
            "本项目",
            html_url.clone(),
            Some(html_url),
            format!("details-repo-url-{id}"),
            cx,
        ));
    if let Some(homepage) = homepage {
        let url = homepage.to_string();
        let label = format::homepage_label(&homepage).unwrap_or_else(|| homepage.to_string());
        status_card = status_card.child(link_row(
            palette,
            "主页",
            label,
            Some(url),
            format!("details-homepage-{id}"),
            cx,
        ));
    }

    // 页底按键提示：× 打开 / ○ 返回 / △ 检查 / □ 同步（与上方行动排一一对应）。
    let hint_open_url = row.html_url.to_string();
    let mut hint_check = hint_item(
        "ps-hint-check",
        palette,
        FaceSymbol::Triangle,
        "检查",
        actions_disabled,
    );
    if !actions_disabled {
        hint_check =
            hint_check.on_click(cx.listener(move |this, _, _, cx| this.check_single(id, cx)));
    }
    let mut hint_sync = hint_item(
        "ps-hint-sync",
        palette,
        FaceSymbol::Square,
        "同步",
        actions_disabled,
    );
    if !actions_disabled {
        hint_sync = hint_sync.on_click(cx.listener(move |this, _, _, cx| this.sync_single(id, cx)));
    }
    let hint_bar = div()
        .flex_shrink_0()
        .px(px(14.))
        .py(px(10.))
        .border_t_1()
        .border_color(palette.hairline)
        .flex()
        .items_center()
        .justify_center()
        .gap(px(18.))
        .child(
            hint_item("ps-hint-open", palette, FaceSymbol::Cross, "打开", false)
                .on_click(cx.listener(move |this, _, _, cx| this.open_url(&hint_open_url, cx))),
        )
        .child(
            hint_item("ps-hint-back", palette, FaceSymbol::Circle, "返回", false)
                .on_click(cx.listener(|this, _, window, cx| this.toggle_details(window, cx))),
        )
        .child(hint_check)
        .child(hint_sync);

    let scroll_body = div().flex_1().min_h_0().overflow_y_scrollbar().child(
        div()
            .w_full()
            .px(px(14.))
            .pt(px(12.))
            .pb(px(12.))
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(header)
            .child(action_row)
            .child(number_row)
            .child(info_card)
            .child(status_card),
    );

    div()
        .relative()
        .size_full()
        .min_h_0()
        .flex()
        .flex_col()
        .overflow_hidden()
        .font_family(playstation::sans())
        .child(top_bar)
        .child(scroll_body)
        .child(hint_bar)
        .child(details_splitter(palette, app.details_drag.is_some(), cx))
        .into_any_element()
}
