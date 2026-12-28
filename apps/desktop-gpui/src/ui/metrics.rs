use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use gfs_model::StatusKind;
use gfs_session::Metrics;

use crate::{
    app::ForkSyncApp,
    skin::{MetricLayout, NumberStyle},
    theme::{self, Palette},
    ui::{dot_matrix, widgets},
};

pub fn render(app: &ForkSyncApp, cx: &mut Context<ForkSyncApp>) -> AnyElement {
    let palette = Palette::current(cx);
    if palette.amie.is_some() {
        return crate::ui::amie_pages::week_band(app, &palette, cx);
    }
    let metrics = app.metrics();
    if palette.remarkable.is_some() {
        // 批注页数据：取当前筛选视图（cells 与 view 一一对应）各仓库的真实落后提交数。
        let data = app.table_data();
        let series: Vec<(String, u32)> = data
            .cells
            .iter()
            .map(|cell| {
                let behind = data
                    .statuses
                    .get(&cell.id)
                    .map_or(0, |status| status.behind);
                (cell.name.to_string(), behind)
            })
            .collect();
        return crate::ui::remarkable::annotated_metrics(&palette, metrics, series);
    }
    if palette.ikea.is_some() {
        return ikea_metrics(app, &palette, metrics);
    }
    if palette.playstation.is_some() {
        return playstation_metrics(app, &palette, cx, metrics);
    }
    if palette.monzo.is_some() {
        return monzo_metrics(app, &palette, cx, metrics);
    }
    if palette.nomos.is_some() {
        return nomos_metrics(&palette, metrics);
    }
    if palette.teenage.is_some() {
        return teenage_metrics(app, &palette, metrics);
    }
    if palette.feishu.is_some() {
        return feishu_metrics(&palette, metrics);
    }
    if palette.framework.is_some() {
        return framework_metrics(&palette, metrics, app.detail_id.is_some());
    }
    if palette.motif.metric_layout == MetricLayout::CanvasBand {
        return figma_metrics(&palette, metrics);
    }
    if palette.motif.metric_layout == MetricLayout::WidgetTiles {
        return widget_tiles(app, &palette, metrics);
    }
    if palette.glass_effect {
        return apple_metrics(&palette, metrics);
    }
    div()
        .h(px(palette.shape.metrics_height))
        .flex_shrink_0()
        .my(px(14.))
        .flex()
        .overflow_hidden()
        .rounded(px(palette.shape.panel_radius))
        .border_1()
        .border_color(palette.hairline)
        .bg(palette.surface1)
        .child(metric(
            &palette,
            "仓库总数",
            metrics.repos.to_string(),
            "已加载到本地的仓库",
            palette.ink3,
        ))
        .child(metric(
            &palette,
            "Fork 数",
            metrics.forks.to_string(),
            "可检查与同步的 Fork",
            palette.ink2,
        ))
        .child(metric(
            &palette,
            "落后上游",
            metrics.behind.to_string(),
            "默认分支落后于上游",
            palette.warn,
        ))
        .child(metric(
            &palette,
            "已选 Fork",
            metrics.selected.to_string(),
            "将参与批量同步",
            palette.accent_ink,
        ))
        .into_any_element()
}

/// PlayStation 指标带（DESIGN.md boards / Home Row / 针状序列 / 焦点框一屏一个）：
/// 一块玻璃面板内：顶部按落后数排序的图标横排（第一名放大 84pt 并持有全屏唯一焦点框，
/// 其余 56pt / 75% 透明度）；下方紧凑英雄区（眉标、名称、副题 + × 按键 62 Thin 大数字）与
/// 右侧 12 根对数针状序列（PS Blue 55%，末根白色 = 榜首）。点击图标可直接选中并展开详情。
fn playstation_metrics(
    app: &ForkSyncApp,
    palette: &Palette,
    cx: &mut Context<ForkSyncApp>,
    metrics: Metrics,
) -> AnyElement {
    use crate::ui::playstation;

    let Some(ps) = palette.playstation else {
        return div().into_any_element();
    };
    let mut ranked: Vec<_> = app.repos.iter().collect();
    ranked.sort_by(|a, b| {
        let ab = app.status_of(a.id).map_or(0, |s| s.behind);
        let bb = app.status_of(b.id).map_or(0, |s| s.behind);
        bb.cmp(&ab).then_with(|| a.full_name.cmp(&b.full_name))
    });
    let Some(hero) = ranked.first().copied() else {
        return div()
            .flex_shrink_0()
            .mt(px(2.))
            .mb(px(14.))
            .h(px(palette.shape.metrics_height))
            .w_full()
            .rounded(px(palette.shape.panel_radius))
            .border_1()
            .border_color(ps.glass_rim)
            .bg(ps.glass)
            .flex()
            .items_center()
            .justify_center()
            .gap(px(18.))
            .child(playstation::face_cluster(palette, 84.))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .child(
                        div()
                            .font_family(playstation::display())
                            .text_size(theme::font(22.))
                            .font_weight(FontWeight::LIGHT)
                            .text_color(ps.white)
                            .child("还没有可展示的仓库"),
                    )
                    .child(
                        div()
                            .font_family(playstation::sans())
                            .text_size(theme::font(12.5))
                            .text_color(ps.mist)
                            .child("先添加 Token 并加载仓库，主机把落后最多的一项放在焦点上。"),
                    ),
            )
            .into_any_element();
    };
    let hero_behind = app.status_of(hero.id).map_or(0, |s| s.behind);
    let detail_has_ring = app.settings.value.details_shown && app.detail_id.is_some();
    let show_ring = !detail_has_ring;

    // 图标横排：按落后数排序取前 6 个；第一名放大并持有焦点框。
    let home_tiles = ranked
        .iter()
        .take(6)
        .enumerate()
        .map(|(index, row)| {
            let first = index == 0;
            let size = if first {
                playstation::HOME_FIRST
            } else {
                playstation::HOME_OTHER
            };
            let id = row.id;
            let tile = playstation::app_tile(palette, &row.name, size, !first);
            let tile = if first && show_ring {
                playstation::focus_ring(palette, size * 0.22, tile).into_any_element()
            } else {
                tile.into_any_element()
            };
            div()
                .id(("ps-home-tile", index))
                .flex()
                .flex_col()
                .items_center()
                .gap(px(5.))
                .flex_shrink_0()
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.show_detail(id, window, cx);
                }))
                .child(tile)
                .child(
                    div()
                        .max_w(px(if first { 96. } else { 74. }))
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .font_family(playstation::sans())
                        .text_size(theme::font(if first { 12. } else { 10.5 }))
                        .font_weight(if first {
                            FontWeight::MEDIUM
                        } else {
                            FontWeight::NORMAL
                        })
                        .text_color(if first { ps.white } else { ps.mist })
                        .child(if first {
                            row.name.to_string()
                        } else {
                            row.owner.to_string()
                        }),
                )
        })
        .collect::<Vec<_>>();

    // 针状序列：取前 12 个仓库，把榜首移到最后作为白色末根（= 今天 / 当前焦点）。
    let mut needle_values: Vec<u32> = ranked
        .iter()
        .skip(1)
        .take(11)
        .map(|row| app.status_of(row.id).map_or(0, |s| s.behind))
        .collect();
    needle_values.push(hero_behind);

    let fork_note = if hero.fork { "Fork" } else { "上游仓库" };
    let subtitle = format!("@{} · {}", hero.owner, fork_note);
    let hero_block = div()
        .min_w(px(0.))
        .flex()
        .flex_col()
        .gap(px(2.))
        .child(
            div()
                .font_family(playstation::sans())
                .text_size(theme::font(10.5))
                .font_weight(FontWeight::MEDIUM)
                .line_height(relative(1.3))
                .text_color(ps.mist)
                .child(format!(
                    "{} · 落后焦点 #1",
                    playstation::wide_label("NOW PLAYING")
                )),
        )
        .child(
            div()
                .min_w(px(0.))
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .font_family(playstation::display())
                .text_size(theme::font(26.))
                .font_weight(FontWeight::LIGHT)
                .line_height(relative(1.15))
                .text_color(ps.white)
                .child(hero.name.to_string()),
        )
        .child(
            div()
                .font_family(playstation::sans())
                .text_size(theme::font(12.))
                .line_height(relative(1.35))
                .text_color(ps.mist)
                .child(format!(
                    "{subtitle} · {} 个仓库 / {} 个 Fork",
                    metrics.repos, metrics.forks
                )),
        );

    div()
        .flex_shrink_0()
        .mt(px(2.))
        .mb(px(14.))
        .h(px(palette.shape.metrics_height))
        .w_full()
        .rounded(px(palette.shape.panel_radius))
        .border_1()
        .border_color(ps.glass_rim)
        .bg(ps.glass)
        .px(px(20.))
        .py(px(14.))
        .flex()
        .flex_col()
        .justify_between()
        .overflow_hidden()
        .child(
            div()
                .flex()
                .items_end()
                .justify_between()
                .gap(px(16.))
                .child(div().flex().items_end().gap(px(14.)).children(home_tiles))
                .child(
                    div()
                        .pb(px(4.))
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .font_family(playstation::sans())
                        .text_size(theme::font(10.5))
                        .text_color(ps.mist)
                        .child(playstation::hint_chip(
                            palette,
                            playstation::FaceSymbol::Circle,
                            "主机首页",
                        ))
                        .child(
                            div()
                                .text_size(theme::font(11.))
                                .child(format!("{} 个在落后", metrics.behind)),
                        ),
                ),
        )
        .child(
            div()
                .min_w(px(0.))
                .flex()
                .items_center()
                .gap(px(18.))
                .child(div().min_w(px(0.)).flex_1().child(hero_block))
                .child(playstation::key_number(
                    palette,
                    hero_behind.to_string(),
                    Some("次落后"),
                    62.,
                    ps.white,
                ))
                .child(
                    div()
                        .flex_shrink_0()
                        .flex()
                        .flex_col()
                        .items_end()
                        .gap(px(4.))
                        .child(playstation::needles(palette, &needle_values, 260., 78.))
                        .child(
                            div()
                                .font_family(playstation::sans())
                                .text_size(theme::font(10.))
                                .text_color(ps.mist)
                                .child("同屏 12 个仓库 · 末根 = 榜首"),
                        ),
                ),
        )
        .into_any_element()
}

/// Monzo 指标带：左侧严格 1.586:1 的 CoralCard（全页唯一一块整面珊瑚，点击展开榜首仓库详情），
/// 右侧上方三枚定高 136 淡彩罐 Pots + 下方定高 96 汇总白卡（136 + 16 + 96 = 248，绝不拉成横幅）。
fn monzo_metrics(
    app: &ForkSyncApp,
    palette: &Palette,
    cx: &mut Context<ForkSyncApp>,
    metrics: Metrics,
) -> AnyElement {
    let Some(monzo) = palette.monzo else {
        return div().into_any_element();
    };
    let hero = app
        .repos
        .iter()
        .max_by_key(|row| app.status_of(row.id).map_or(0, |status| status.behind));
    let hero_id = hero.map(|row| row.id);
    let behind = hero.map_or(0, |row| {
        app.status_of(row.id).map_or(0, |status| status.behind)
    });
    let name = hero
        .map(|row| row.full_name.to_string())
        .unwrap_or_else(|| "还没有加载仓库".to_owned());
    let mut past: Vec<u32> = app
        .repos
        .iter()
        .map(|row| app.status_of(row.id).map_or(0, |status| status.behind))
        .collect();
    past.sort_unstable_by(|a, b| b.cmp(a));
    past.truncate(13);
    let total_commits_behind: u32 = app
        .repos
        .iter()
        .map(|row| app.status_of(row.id).map_or(0, |status| status.behind))
        .fold(0u32, u32::saturating_add);
    let card_w = crate::ui::monzo::CARD_HEIGHT * crate::ui::monzo::CORAL_RATIO;
    let card = crate::ui::monzo::coral_card(
        palette,
        crate::ui::monzo::CoralCardData {
            eyebrow: "今天落后最多 · LEDGER".into(),
            value: behind,
            unit: "次落后".into(),
            name: name.into(),
            serial: format!("{} → {}", metrics.forks, metrics.repos).into(),
            past,
        },
        card_w,
        crate::ui::monzo::CARD_HEIGHT,
    );
    let card_slot = div()
        .id("monzo-coral-card")
        .flex_shrink_0()
        .tooltip(widgets::text_tooltip("查看该仓库的账本详情"))
        .when_some(hero_id, |this, id| {
            this.cursor_pointer()
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.show_detail(id, window, cx);
                }))
        })
        .child(card);

    let pots = div()
        .w_full()
        .h(px(136.))
        .flex()
        .items_stretch()
        .gap(px(14.))
        .child(div().flex_1().min_w_0().child(crate::ui::monzo::pot(
            palette,
            monzo.pot_peach,
            IconName::ListCheck,
            format!("{} 个已选", metrics.selected),
            "勾选仓库将参与批量同步",
            136.,
            false,
        )))
        .child(div().flex_1().min_w_0().child(crate::ui::monzo::pot(
            palette,
            monzo.pot_mint,
            IconName::GitFork,
            format!("{} 个 Fork", metrics.forks),
            "可检查与同步的上游副本",
            136.,
            false,
        )))
        .child(div().flex_1().min_w_0().child(crate::ui::monzo::pot(
            palette,
            monzo.pot_lilac,
            IconName::Book,
            format!("{} 个仓库", metrics.repos),
            format!("{} 个正落后上游", metrics.behind),
            136.,
            false,
        )));

    let summary = palette
        .card(
            div()
                .w_full()
                .h(px(96.))
                .px(px(18.))
                .flex()
                .items_center()
                .justify_between(),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(
                    div()
                        .font_family(crate::ui::monzo::sans())
                        .text_size(theme::font(12.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(palette.ink2)
                        .child("账本合计 · 全部仓库落后提交"),
                )
                .child(crate::ui::monzo::money(
                    total_commits_behind.to_string(),
                    "次",
                    30.,
                    palette.ink,
                )),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .items_end()
                .gap(px(3.))
                .child(crate::ui::monzo::money(
                    metrics.selected.to_string(),
                    "个已选",
                    24.,
                    palette.ink,
                ))
                .child(
                    div()
                        .font_family(crate::ui::monzo::sans())
                        .text_size(theme::font(11.5))
                        .text_color(palette.ink2)
                        .child("点击珊瑚卡查看榜首详情"),
                ),
        );

    div()
        .flex_shrink_0()
        .mt(px(2.))
        .mb(px(14.))
        .h(px(palette.shape.metrics_height))
        .w_full()
        .flex()
        .items_center()
        .gap(px(16.))
        .child(card_slot)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .h(px(palette.shape.metrics_height))
                .flex()
                .flex_col()
                .justify_between()
                .child(pots)
                .child(summary),
        )
        .into_any_element()
}

/// IKEA 黄价签：每屏唯一一块满宽 #FFDB00 价签，1.5pt 墨框、18px 内边距。
/// 品名取落后最多的仓库（大写粗体），价格是巨号落后数（≥ 描述字号 7 倍），
/// 符号 / 单位只有数字 0.34 倍并顶端对齐大写高度；左上是类别小字 + 红色「需同步」。
fn ikea_metrics(app: &ForkSyncApp, palette: &Palette, metrics: Metrics) -> AnyElement {
    let Some(ikea) = palette.ikea else {
        return div().into_any_element();
    };
    let hero = app
        .repos
        .iter()
        .max_by_key(|row| app.status_of(row.id).map_or(0, |status| status.behind));
    let behind = hero.map_or(0, |row| {
        app.status_of(row.id).map_or(0, |status| status.behind)
    });
    let name = hero
        .map(|row| row.name.to_uppercase())
        .unwrap_or_else(|| "FORK SYNC".into());
    let desc = match hero {
        Some(row) => format!(
            "@{} · {} 个仓库中的落后第一名",
            row.owner,
            metrics.repos.max(1)
        ),
        None => "还没有加载仓库".to_owned(),
    };
    let tag_ink = ikea.on_yellow;
    let muted_ink = theme::mix(tag_ink, ikea.yellow, 0.16);
    let icon = if hero.is_some_and(|row| row.fork) {
        IconName::GitFork
    } else {
        IconName::GitBranch
    };
    div()
        .flex_shrink_0()
        .mt(px(14.))
        .h(px(palette.shape.metrics_height))
        .w_full()
        .flex()
        .flex_col()
        .justify_between()
        .rounded(px(0.))
        .border_2()
        .border_color(ikea.ink)
        .bg(ikea.yellow)
        .px(px(18.))
        .py(px(12.))
        .text_color(tag_ink)
        .child(
            div()
                .flex()
                .items_start()
                .justify_between()
                .gap(px(12.))
                .child(
                    div()
                        .min_w(px(0.))
                        .flex()
                        .flex_col()
                        .gap(px(1.))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(8.))
                                .text_size(theme::font(12.5))
                                .font_weight(FontWeight::BOLD)
                                .line_height(relative(1.25))
                                .child("今日最大落后")
                                .when(behind > 0, |this| {
                                    this.child(div().text_color(ikea.new).child("需同步"))
                                }),
                        )
                        .child(
                            div()
                                .min_w(px(0.))
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .text_ellipsis()
                                .font_family(theme::display())
                                .text_size(theme::font(27.))
                                .font_weight(FontWeight::BOLD)
                                .line_height(relative(1.15))
                                .child(name),
                        )
                        .child(
                            div()
                                .min_w(px(0.))
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .text_ellipsis()
                                .text_size(theme::font(12.5))
                                .line_height(relative(1.35))
                                .text_color(muted_ink)
                                .child(desc),
                        ),
                )
                .child(
                    div()
                        .flex_shrink_0()
                        .pr(px(4.))
                        .child(Icon::new(icon).size(px(44.)).text_color(tag_ink)),
                ),
        )
        .child(
            div()
                .flex()
                .items_end()
                .justify_between()
                .gap(px(12.))
                .child(crate::ui::ikea::price(
                    palette,
                    behind.to_string(),
                    "次",
                    92.,
                    tag_ink,
                ))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .items_end()
                        .gap(px(1.))
                        .pb(px(4.))
                        .text_size(theme::font(11.5))
                        .font_weight(FontWeight::BOLD)
                        .line_height(relative(1.3))
                        .text_color(tag_ink)
                        .child(format!("落后上游 · 共 {} 个", metrics.behind))
                        .child(
                            div()
                                .font_weight(FontWeight::NORMAL)
                                .text_color(muted_ink)
                                .child(format!("Fork {} 个", metrics.forks)),
                        ),
                ),
        )
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(10.))
                .pt(px(5.))
                .border_t_1()
                .border_color(tag_ink)
                .text_size(theme::font(11.5))
                .font_weight(FontWeight::BOLD)
                .line_height(relative(1.25))
                .child(format!(
                    "仓库 {} 个 · Fork {} 个 · 已选 {} 个",
                    metrics.repos, metrics.forks, metrics.selected
                ))
                .child(
                    div()
                        .font_family(crate::ui::ikea::numeric())
                        .text_size(theme::font(10.5))
                        .child(format!("待同步 {}", metrics.selected)),
                ),
        )
        .into_any_element()
}

/// Nomos 表盘带：左侧 204px 增长表盘（分针 = 落后上游、时针 = 已选 Fork、
/// 6 点副表盘 = 落后占比），右侧三栏指针读数与一行说明；上下各一条发丝线，没有卡片。
fn nomos_metrics(palette: &Palette, metrics: Metrics) -> AnyElement {
    let Some(nomos) = palette.nomos else {
        return div().into_any_element();
    };
    let total = metrics.repos.max(1);
    let percent = if metrics.repos > 0 {
        (metrics.behind * 100 + total / 2) / total
    } else {
        0
    };
    let reading = |label: &'static str, value: String, unit: &'static str, note: SharedString| {
        div()
            .min_w(px(132.))
            .flex()
            .flex_col()
            .gap(px(4.))
            .child(crate::ui::nomos::eyebrow(palette, label))
            .child(
                div()
                    .flex()
                    .items_baseline()
                    .gap(px(5.))
                    .child(
                        div()
                            .font_family(theme::display())
                            .text_size(theme::font(32.))
                            .font_weight(FontWeight::LIGHT)
                            .line_height(relative(1.))
                            .text_color(palette.ink)
                            .child(value),
                    )
                    .child(
                        div()
                            .text_size(theme::font(11.))
                            .text_color(palette.ink3)
                            .child(unit),
                    ),
            )
            .child(
                div()
                    .text_size(theme::font(11.5))
                    .line_height(relative(1.4))
                    .text_color(palette.ink2)
                    .child(note),
            )
    };
    div()
        .h(px(palette.shape.metrics_height))
        .flex_shrink_0()
        .border_t_1()
        .border_b_1()
        .border_color(nomos.rule)
        .py(px(14.))
        .flex()
        .items_center()
        .gap(px(40.))
        .child(crate::ui::nomos::dial(
            palette,
            204.,
            metrics.selected.min(u32::MAX as usize) as u32,
            metrics.behind.min(u32::MAX as usize) as u32,
            format!("{percent}%"),
            "落后占比",
            "FORK SYNC",
        ))
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .flex()
                .flex_col()
                .gap(px(18.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(crate::ui::nomos::eyebrow(palette, "01 · 同步表盘"))
                        .child(crate::ui::nomos::eyebrow(palette, "对数刻度 1 – 1000")),
                )
                .child(
                    div()
                        .flex()
                        .items_start()
                        .gap(px(40.))
                        .child(reading(
                            "分针 · 落后上游",
                            metrics.behind.to_string(),
                            "个仓库",
                            "默认分支落后于上游".into(),
                        ))
                        .child(reading(
                            "时针 · 已选 Fork",
                            metrics.selected.to_string(),
                            "个仓库",
                            "将参与批量同步".into(),
                        ))
                        .child(reading(
                            "仓库总数",
                            metrics.repos.to_string(),
                            "个仓库",
                            format!("其中 {} 个 Fork", metrics.forks).into(),
                        )),
                )
                .child(
                    div()
                        .text_size(theme::font(12.))
                        .line_height(relative(1.55))
                        .text_color(palette.ink2)
                        .child("分针指向落后上游，时针指向已选 Fork；6 点副表盘显示落后占比。"),
                ),
        )
        .into_any_element()
}

/// TE 状态小屏：黑底 10pt 圆角，内部等宽字 + 3pt 方点点阵柱，下沿四色编码器参数条。
/// 巨型细数字只给仓库总数；参数条给 forks / latest / pick / behind 四格，
/// 橙格 behind 对应屏上唯一橙色柱，不重复巨型数字。
fn teenage_metrics(app: &ForkSyncApp, palette: &Palette, metrics: Metrics) -> AnyElement {
    let Some(teenage) = palette.teenage else {
        return div().into_any_element();
    };
    // 六根点阵柱：状态分布 + 已选数量；落后柱为全屏唯一橙色声明。
    let mut behind = 0usize;
    let mut ahead = 0usize;
    let mut latest = 0usize;
    let mut problem = 0usize;
    let mut unknown = 0usize;
    for row in app.repos.iter() {
        match app.statuses.get(&row.id).map(|status| status.kind) {
            Some(StatusKind::Behind) => behind += 1,
            Some(StatusKind::Ahead) => ahead += 1,
            Some(StatusKind::Latest | StatusKind::Synced) => latest += 1,
            Some(StatusKind::Problem) => problem += 1,
            _ => unknown += 1,
        }
    }
    let values = [
        behind as f32,
        ahead as f32,
        latest as f32,
        problem as f32,
        unknown as f32,
        metrics.selected as f32,
    ];
    let labels = ["behind", "ahead", "latest", "problem", "unknown", "pick"];
    div()
        .h(px(palette.shape.metrics_height))
        .flex_shrink_0()
        .my(px(12.))
        .rounded(px(10.))
        .bg(teenage.screen)
        .px(px(16.))
        .py(px(12.))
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
                .child("((01))  status board")
                .child("ST–1"),
        )
        .child(
            div()
                .flex()
                .items_end()
                .gap(px(20.))
                .child(
                    div()
                        .flex_shrink_0()
                        .flex()
                        .flex_col()
                        .gap(px(1.))
                        .child(
                            div()
                                .font_family(theme::display())
                                .text_size(theme::font(56.))
                                .font_weight(FontWeight::THIN)
                                .line_height(relative(0.86))
                                .text_color(teenage.screen_ink)
                                .child(metrics.repos.to_string()),
                        )
                        .child(
                            div()
                                .text_size(theme::font(11.))
                                .font_weight(FontWeight::LIGHT)
                                .line_height(relative(1.15))
                                .text_color(teenage.screen_dim)
                                .child("repos"),
                        ),
                )
                .child(div().flex_1().min_w(px(0.)).flex().justify_end().child(
                    widgets::teenage_dot_bars(palette, &values, &labels, Some(0), 8, 3., 2., 8.),
                )),
        )
        .child(widgets::teenage_encoder_strip(
            palette,
            [
                ("forks", metrics.forks.to_string()),
                ("latest", latest.to_string()),
                ("pick", metrics.selected.to_string()),
                ("behind", metrics.behind.to_string()),
            ],
        ))
        .into_any_element()
}

/// Feishu 仪表盘指标卡：四张白纸卡片，小字段名 + 24 Semibold 数字 + 注释；
/// 「落后上游」数字用深靛，其余为墨色，彩色只落在 22px 圆角图标块上。
fn feishu_metrics(palette: &Palette, metrics: Metrics) -> AnyElement {
    let Some(feishu) = palette.feishu else {
        return div().into_any_element();
    };
    let cards = [
        (
            "仓库总数",
            metrics.repos,
            "已加载到本地的仓库",
            0usize,
            IconName::Book,
            palette.ink,
        ),
        (
            "Fork 数",
            metrics.forks,
            "可检查与同步的 Fork",
            3,
            IconName::GitFork,
            palette.ink,
        ),
        (
            "落后上游",
            metrics.behind,
            "默认分支落后于上游",
            2,
            IconName::CircleAlert,
            feishu.indigo,
        ),
        (
            "已选 Fork",
            metrics.selected,
            "将参与批量同步",
            1,
            IconName::CheckCheck,
            palette.ink,
        ),
    ];
    div()
        .h(px(palette.shape.metrics_height))
        .flex_shrink_0()
        .my(px(12.))
        .flex()
        .gap(px(10.))
        .children(
            cards
                .into_iter()
                .map(|(label, value, note, tile_index, icon, value_color)| {
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .h_full()
                        .rounded(px(10.))
                        .border_1()
                        .border_color(feishu.card_border)
                        .bg(palette.surface1)
                        .shadow(feishu.card_shadow())
                        .px(px(12.))
                        .py(px(10.))
                        .flex()
                        .flex_col()
                        .justify_between()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(7.))
                                .child(widgets::feishu_tile(palette, tile_index, icon, 22.))
                                .child(
                                    div()
                                        .min_w(px(0.))
                                        .whitespace_nowrap()
                                        .text_size(theme::font(12.))
                                        .font_weight(FontWeight::MEDIUM)
                                        .line_height(relative(1.2))
                                        .text_color(palette.ink2)
                                        .child(label),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(1.))
                                .child(
                                    div()
                                        .flex()
                                        .items_baseline()
                                        .gap(px(4.))
                                        .child(
                                            div()
                                                .font_family(theme::display())
                                                .text_size(theme::font(24.))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .line_height(relative(1.))
                                                .text_color(value_color)
                                                .child(value.to_string()),
                                        )
                                        .child(
                                            div()
                                                .text_size(theme::font(12.))
                                                .text_color(palette.ink3)
                                                .child("个"),
                                        ),
                                )
                                .child(
                                    div()
                                        .whitespace_nowrap()
                                        .text_size(theme::font(12.))
                                        .line_height(relative(1.35))
                                        .text_color(palette.ink3)
                                        .child(note),
                                ),
                        )
                }),
        )
        .into_any_element()
}

/// Framework 装配图纸带：点阵图纸面板内先画出四个固定槽位 A–D，再放巨型「落后上游」
/// 数字与细轨。全屏唯一一处工业橙指向当前需要处理的那个槽（落后 > 0 指 B，否则指已选 C）。
fn framework_metrics(palette: &Palette, metrics: Metrics, has_selection: bool) -> AnyElement {
    let framework = palette.framework.expect("framework metrics");
    let has_repos = metrics.repos > 0;
    // 每屏唯一一处工业橙：选中仓库时归表格当前行，否则归装配带里当前要处理的槽位。
    let highlight = if has_selection {
        None
    } else if metrics.behind > 0 {
        Some(1usize)
    } else if metrics.selected > 0 {
        Some(2)
    } else {
        None
    };
    let slot =
        |index: usize, code: &str, label: &str, value: usize, installed: bool| -> AnyElement {
            if highlight == Some(index) {
                // 橙件：白字 ≥13 Medium，槽位代号反白成 sheet 底橙字小标签。
                return div()
                    .w(px(76.))
                    .h(px(66.))
                    .flex_shrink_0()
                    .rounded(px(palette.shape.segment_track_radius))
                    .border_1()
                    .border_color(framework.orange)
                    .bg(framework.orange)
                    .px(px(8.))
                    .py(px(6.))
                    .flex()
                    .flex_col()
                    .justify_between()
                    .child(
                        div()
                            .h(px(15.))
                            .px(px(4.))
                            .self_start()
                            .flex()
                            .items_center()
                            .rounded(px(3.))
                            .bg(palette.surface1)
                            .font_family(theme::mono())
                            .text_size(theme::font(9.5))
                            .line_height(relative(1.))
                            .text_color(framework.orange_ink)
                            .child(code.to_owned()),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .font_family(theme::display())
                                    .text_size(theme::font(18.))
                                    .font_weight(FontWeight::MEDIUM)
                                    .line_height(relative(1.05))
                                    .text_color(palette.on_accent)
                                    .child(value.to_string()),
                            )
                            .child(
                                div()
                                    .whitespace_nowrap()
                                    .text_size(theme::font(13.))
                                    .font_weight(FontWeight::MEDIUM)
                                    .line_height(relative(1.15))
                                    .text_color(palette.on_accent)
                                    .child(label.to_owned()),
                            ),
                    )
                    .into_any_element();
            }
            if installed {
                // 已装槽位：sheet 底 + ink 轮廓。
                return div()
                    .w(px(76.))
                    .h(px(66.))
                    .flex_shrink_0()
                    .rounded(px(palette.shape.segment_track_radius))
                    .border_1()
                    .border_color(palette.ink)
                    .bg(palette.surface1)
                    .px(px(8.))
                    .py(px(6.))
                    .flex()
                    .flex_col()
                    .justify_between()
                    .child(
                        div()
                            .font_family(theme::mono())
                            .text_size(theme::font(10.))
                            .line_height(relative(1.))
                            .text_color(palette.ink3)
                            .child(code.to_owned()),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .font_family(theme::display())
                                    .text_size(theme::font(18.))
                                    .font_weight(FontWeight::MEDIUM)
                                    .line_height(relative(1.05))
                                    .text_color(palette.ink)
                                    .child(value.to_string()),
                            )
                            .child(
                                div()
                                    .whitespace_nowrap()
                                    .text_size(theme::font(12.))
                                    .line_height(relative(1.15))
                                    .text_color(palette.ink2)
                                    .child(label.to_owned()),
                            ),
                    )
                    .into_any_element();
            }
            // 空槽：well 底 + 斜线阴影 + 「+」。
            div()
                .w(px(76.))
                .h(px(66.))
                .flex_shrink_0()
                .rounded(px(palette.shape.segment_track_radius))
                .border_1()
                .border_color(palette.hairline_strong)
                .bg(palette.surface2)
                .overflow_hidden()
                .px(px(8.))
                .py(px(6.))
                .flex()
                .flex_col()
                .justify_between()
                .child(widgets::framework_hatch(palette))
                .child(
                    div()
                        .relative()
                        .font_family(theme::mono())
                        .text_size(theme::font(10.))
                        .line_height(relative(1.))
                        .text_color(palette.ink3)
                        .child(code.to_owned()),
                )
                .child(
                    div()
                        .relative()
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_size(theme::font(15.))
                        .line_height(relative(1.))
                        .text_color(palette.ink3)
                        .child("+"),
                )
                .child(
                    div()
                        .relative()
                        .whitespace_nowrap()
                        .text_size(theme::font(12.))
                        .line_height(relative(1.15))
                        .text_color(palette.ink3)
                        .child(label.to_owned()),
                )
                .into_any_element()
        };
    let ratio = if has_repos {
        (metrics.behind as f32 / metrics.repos as f32).clamp(0., 1.)
    } else {
        0.
    };
    div()
        .relative()
        .h(px(palette.shape.metrics_height))
        .flex_shrink_0()
        .my(px(12.))
        .overflow_hidden()
        .rounded(px(palette.shape.panel_radius))
        .border_1()
        .border_color(palette.hairline)
        .bg(palette.surface1)
        .child(widgets::framework_dots(palette))
        .child(
            div()
                .relative()
                .size_full()
                .px(px(16.))
                .py(px(10.))
                .flex()
                .flex_col()
                .gap(px(8.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(6.))
                                .child(
                                    div()
                                        .font_family(theme::mono())
                                        .text_size(theme::font(10.))
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(palette.ink3)
                                        .child("ASSEMBLY SHEET"),
                                )
                                .child(
                                    div()
                                        .text_size(theme::font(11.5))
                                        .text_color(palette.ink2)
                                        .child("仓库概览"),
                                ),
                        )
                        .child(
                            div()
                                .font_family(theme::mono())
                                .text_size(theme::font(9.5))
                                .text_color(palette.ink3)
                                .child("DWG RS-01 · REV 1.0"),
                        ),
                )
                .child(
                    div()
                        .flex_1()
                        .min_h_0()
                        .flex()
                        .items_center()
                        .gap(px(20.))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(8.))
                                .child(slot(0, "A", "仓库总数", metrics.repos, has_repos))
                                .child(slot(
                                    1,
                                    "B",
                                    "落后上游",
                                    metrics.behind,
                                    has_repos || metrics.behind > 0,
                                ))
                                .child(slot(
                                    2,
                                    "C",
                                    "已选 Fork",
                                    metrics.selected,
                                    metrics.selected > 0,
                                ))
                                .child(slot(3, "D", "Fork 数", metrics.forks, metrics.forks > 0)),
                        )
                        .child(
                            div()
                                .w(px(1.))
                                .h(px(56.))
                                .flex_shrink_0()
                                .bg(palette.hairline),
                        )
                        .child(
                            div()
                                .flex_shrink_0()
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
                                                .text_size(theme::font(10.5))
                                                .font_weight(FontWeight::MEDIUM)
                                                .text_color(palette.ink3)
                                                .child("BEHIND"),
                                        )
                                        .child(
                                            div()
                                                .text_size(theme::font(12.))
                                                .text_color(palette.ink2)
                                                .child("落后上游"),
                                        ),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .items_baseline()
                                        .gap(px(6.))
                                        .child(
                                            div()
                                                .font_family(theme::display())
                                                .text_size(theme::font(40.))
                                                .font_weight(FontWeight::MEDIUM)
                                                .line_height(relative(1.))
                                                .text_color(palette.ink)
                                                .child(metrics.behind.to_string()),
                                        )
                                        .child(
                                            div()
                                                .font_family(theme::mono())
                                                .text_size(theme::font(11.))
                                                .text_color(palette.ink3)
                                                .child("repos"),
                                        ),
                                )
                                .child(
                                    div()
                                        .w(px(150.))
                                        .h(px(2.))
                                        .bg(palette.surface2)
                                        .child(div().h_full().w(relative(ratio)).bg(palette.ink)),
                                )
                                .child(
                                    div()
                                        .whitespace_nowrap()
                                        .text_size(theme::font(12.))
                                        .text_color(palette.ink2)
                                        .child("默认分支落后于上游"),
                                ),
                        )
                        .child(div().flex_1()),
                ),
        )
        .into_any_element()
}

/// Figma 画布带：通栏 `board` 点阵画布（高 174）+ 左上框名「仓库概览」+ 白色画框。
/// 画框内左侧是被蓝色选框贴住的巨型「落后上游」数字、尺寸标签 `behind / repos` 与
/// 紫色协作者光标「你」；右侧三枚 `board` 属性字段（18px 产品图标块 + 22px 数值）。
fn figma_metrics(palette: &Palette, metrics: Metrics) -> AnyElement {
    let figma = palette.figma.expect("figma metrics");
    let has_repos = metrics.repos > 0;
    div()
        .relative()
        .h(px(palette.shape.metrics_height))
        .flex_shrink_0()
        .mx(px(-theme::PAGE_PADDING))
        .px(px(theme::PAGE_PADDING))
        .pt(px(10.))
        .pb(px(14.))
        .flex()
        .flex_col()
        .overflow_hidden()
        .bg(palette.surface2)
        .child(widgets::figma_dots(palette))
        .child(
            div()
                .relative()
                .pb(px(6.))
                .pl(px(2.))
                .whitespace_nowrap()
                .text_size(theme::font(11.))
                .line_height(relative(1.25))
                .text_color(palette.ink3)
                .child("仓库概览"),
        )
        .child(
            div()
                .flex_1()
                .min_h_0()
                .rounded(px(figma.frame_radius))
                .bg(palette.canvas)
                .shadow(figma.frame_shadow())
                .px(px(18.))
                .py(px(10.))
                .flex()
                .flex_col()
                .justify_center()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(64.))
                        .child(figma_hero(palette, &metrics, has_repos))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .gap(px(8.))
                                .child(figma_field(
                                    palette,
                                    0,
                                    IconName::Book,
                                    "仓库总数",
                                    metrics.repos,
                                    "已加载到本地的仓库",
                                ))
                                .child(figma_field(
                                    palette,
                                    1,
                                    IconName::GitFork,
                                    "Fork 数",
                                    metrics.forks,
                                    "可检查与同步的 Fork",
                                ))
                                .child(figma_field(
                                    palette,
                                    5,
                                    IconName::Check,
                                    "已选 Fork",
                                    metrics.selected,
                                    "将参与批量同步",
                                )),
                        ),
                ),
        )
        .into_any_element()
}

/// 被选框贴住的巨型数字：1px 蓝色描边 + 四角 7px 白底蓝边方手柄 +
/// 下方居中蓝色尺寸标签（11px 等宽白字 `behind / repos`）；有仓库时右侧挂紫色光标「你」。
fn figma_hero(palette: &Palette, metrics: &Metrics, has_repos: bool) -> AnyElement {
    let figma = palette.figma.expect("figma hero");
    let framed = has_repos.then_some(palette.accent);
    let decoration = |color: Hsla, alpha: f32| match framed {
        Some(color) => color,
        None => color.opacity(alpha),
    };
    let selection_color = if has_repos {
        palette.accent
    } else {
        palette.accent.opacity(0.4)
    };
    let mut selection = div()
        .relative()
        .flex()
        .items_center()
        .justify_center()
        .self_start()
        .mb(px(14.))
        .px(px(8.))
        .py(px(5.))
        .rounded(px(2.))
        .border_1()
        .border_color(selection_color)
        .child(
            div()
                .font_family(theme::display())
                .text_size(theme::font(48.))
                .font_weight(FontWeight::NORMAL)
                .line_height(relative(1.))
                .text_color(palette.ink)
                .child(metrics.behind.to_string()),
        );
    let handle = |x: Option<f32>, y: Option<f32>| {
        let mut handle = div()
            .absolute()
            .size(px(7.))
            .rounded(px(1.))
            .border_1()
            .border_color(selection_color)
            .bg(palette.canvas);
        handle = match x {
            Some(x) if x < 0. => handle.left(px(x)),
            Some(x) => handle.right(px(-x)),
            None => handle,
        };
        match y {
            Some(y) if y < 0. => handle.top(px(y)),
            Some(y) => handle.bottom(px(-y)),
            None => handle,
        }
    };
    selection = selection
        .child(handle(Some(-4.), Some(-4.)))
        .child(handle(Some(4.), Some(-4.)))
        .child(handle(Some(-4.), Some(4.)))
        .child(handle(Some(4.), Some(4.)));
    selection = selection.child(
        div()
            .absolute()
            .left_0()
            .right_0()
            .top(relative(1.))
            .pt(px(5.))
            .flex()
            .justify_center()
            .child(
                div()
                    .h(px(17.))
                    .px(px(5.))
                    .flex()
                    .items_center()
                    .rounded(px(3.))
                    .bg(decoration(palette.accent, 0.4))
                    .font_family(theme::mono())
                    .text_size(theme::font(11.))
                    .line_height(relative(1.))
                    .text_color(hsla_white())
                    .when(!has_repos, |this| this.opacity(0.4))
                    .child(format!("{} / {}", metrics.behind, metrics.repos)),
            ),
    );
    if has_repos {
        selection = selection.child(peer_cursor(figma.cursor[2]));
    }
    div()
        .flex_shrink_0()
        .flex()
        .flex_col()
        .gap(px(2.))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .pl(px(7.))
                .text_size(theme::font(12.))
                .line_height(relative(1.3))
                .text_color(palette.ink2)
                .child(widgets::dot(palette.warn, 6.))
                .child("落后上游"),
        )
        .child(selection)
        .into_any_element()
}

fn hsla_white() -> Hsla {
    Hsla::from(gpui_kit::gpui::Rgba {
        r: 1.,
        g: 1.,
        b: 1.,
        a: 1.,
    })
}

/// 多人光标：18pt 彩色箭头（白描边 1.5pt）+ 尾部同色名牌。箭头尖贴在选框右侧。
fn peer_cursor(color: Hsla) -> AnyElement {
    div()
        .absolute()
        .left(relative(1.))
        .ml(px(8.))
        .top(px(3.))
        .flex()
        .items_start()
        .gap(px(1.))
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| {
                    let scale = 16.0 / 18.0;
                    let path_point = |x: f32, y: f32| {
                        point(bounds.left() + px(x * scale), bounds.top() + px(y * scale))
                    };
                    let mut fill = PathBuilder::fill();
                    fill.move_to(path_point(2.5, 1.5));
                    fill.line_to(path_point(2.5, 15.2));
                    fill.line_to(path_point(6.3, 11.6));
                    fill.line_to(path_point(8.9, 16.6));
                    fill.line_to(path_point(11.4, 15.4));
                    fill.line_to(path_point(8.8, 10.4));
                    fill.line_to(path_point(13.8, 10.4));
                    fill.close();
                    if let Ok(path) = fill.build() {
                        window.paint_path(path, color);
                    }
                    let mut stroke = PathBuilder::stroke(px(1.5));
                    stroke.move_to(path_point(2.5, 1.5));
                    stroke.line_to(path_point(2.5, 15.2));
                    stroke.line_to(path_point(6.3, 11.6));
                    stroke.line_to(path_point(8.9, 16.6));
                    stroke.line_to(path_point(11.4, 15.4));
                    stroke.line_to(path_point(8.8, 10.4));
                    stroke.line_to(path_point(13.8, 10.4));
                    stroke.close();
                    if let Ok(path) = stroke.build() {
                        window.paint_path(path, hsla_white());
                    }
                },
            )
            .w(px(16.))
            .h(px(16.))
            .flex_shrink_0(),
        )
        .child(
            div()
                .mt(px(10.))
                .h(px(18.))
                .px(px(6.))
                .flex()
                .items_center()
                .rounded(px(4.))
                .bg(color)
                .text_size(theme::font(12.))
                .font_weight(FontWeight::MEDIUM)
                .line_height(relative(1.))
                .text_color(hsla_white())
                .child("你"),
        )
        .into_any_element()
}

/// 画框内的属性字段：`board` 填充、5px 圆角、18px 产品图标块 + 11.5px 标签 + 22px 数值 + 11px 说明。
fn figma_field(
    palette: &Palette,
    tile: usize,
    icon: IconName,
    label: &'static str,
    value: usize,
    hint: &'static str,
) -> AnyElement {
    let figma = palette.figma.expect("figma field");
    div()
        .flex_1()
        .min_w(px(0.))
        .flex()
        .flex_col()
        .justify_center()
        .gap(px(1.))
        .px(px(10.))
        .py(px(7.))
        .rounded(px(figma.field_radius))
        .bg(palette.surface2)
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .min_w(px(0.))
                .child(widgets::tile_icon(palette, tile, icon, 18.))
                .child(
                    div()
                        .min_w(px(0.))
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .text_size(theme::font(11.5))
                        .text_color(palette.ink2)
                        .child(label),
                ),
        )
        .child(
            div()
                .font_family(theme::display())
                .text_size(theme::font(22.))
                .font_weight(FontWeight::NORMAL)
                .line_height(relative(1.12))
                .text_color(palette.ink)
                .child(value.to_string()),
        )
        .child(
            div()
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .text_size(theme::font(11.))
                .text_color(palette.ink3)
                .child(hint),
        )
        .into_any_element()
}

/// Apple 指标带：26pt 内容卡片内嵌四块 16pt 同心 tile，数字为 28 Semibold 等宽墨色。
fn apple_metrics(palette: &Palette, metrics: Metrics) -> AnyElement {
    let card = palette.card(
        div()
            .h(px(palette.shape.metrics_height))
            .flex_shrink_0()
            .my(px(14.))
            .flex()
            .p(px(10.))
            .gap(px(8.)),
    );
    card.child(apple_metric(
        palette,
        "仓库总数",
        metrics.repos.to_string(),
        "已加载到本地的仓库",
        palette.ink3,
    ))
    .child(apple_metric(
        palette,
        "Fork 数",
        metrics.forks.to_string(),
        "可检查与同步的 Fork",
        palette.ink2,
    ))
    .child(apple_metric(
        palette,
        "落后上游",
        metrics.behind.to_string(),
        "默认分支落后于上游",
        palette.warn,
    ))
    .child(apple_metric(
        palette,
        "已选 Fork",
        metrics.selected.to_string(),
        "将参与批量同步",
        palette.accent_ink,
    ))
    .into_any_element()
}

/// 指标卡片内的同心 tile：tile 底、label 前的语义点、28 Semibold 大数字与说明。
fn apple_metric(
    palette: &Palette,
    label: &str,
    value: String,
    hint: &str,
    color: Hsla,
) -> AnyElement {
    div()
        .flex_1()
        .min_w_0()
        .h_full()
        .flex()
        .flex_col()
        .justify_center()
        .gap(px(3.))
        .px(px(14.))
        .rounded(px(palette.tile_radius_lg()))
        .bg(palette.surface2)
        .child(
            div()
                .h(theme::font(12.) * 1.4)
                .flex()
                .items_center()
                .gap(px(6.))
                .text_size(theme::font(12.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(palette.ink2)
                .child(widgets::dot(color, 6.))
                .child(label.to_owned()),
        )
        .child(
            div()
                .min_w_0()
                .overflow_hidden()
                .whitespace_nowrap()
                .font_family(theme::display())
                .text_size(theme::font(28.))
                .font_weight(FontWeight::SEMIBOLD)
                .line_height(relative(1.1))
                .text_color(palette.ink)
                .child(value),
        )
        .child(
            div()
                .min_w(px(0.))
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .text_size(theme::font(12.))
                .text_color(palette.ink3)
                .child(hint.to_owned()),
        )
        .into_any_element()
}

/// 数据面板里的一列：状态点 + 指标名、表格数字大数字、下方说明。
fn metric(palette: &Palette, label: &str, value: String, hint: &str, color: Hsla) -> AnyElement {
    div()
        .flex_1()
        .min_w_0()
        .h_full()
        .flex()
        .flex_col()
        .justify_center()
        .gap(px(2.))
        .px(px(16.))
        .child(
            div()
                .h(theme::font(12.) * 1.4)
                .flex()
                .items_center()
                .gap(px(6.))
                .text_size(theme::font(12.))
                .text_color(palette.ink3)
                .child(widgets::dot(color, 6.))
                .child(label.to_owned()),
        )
        .child(
            div()
                .min_w_0()
                .overflow_hidden()
                .whitespace_nowrap()
                .font_family(theme::display())
                .text_size(theme::font(24.))
                .font_weight(theme::TITLE_WEIGHT)
                .line_height(relative(1.1))
                .text_color(palette.ink)
                .child(value),
        )
        .child(
            div()
                .min_w_0()
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .text_size(theme::font(11.5))
                .text_color(palette.ink3)
                .child(hint.to_owned()),
        )
        .into_any_element()
}

/// 单色皮肤的指标区：四块独立 26px widget，一块反白主读数，四个数字统一采用点阵字模。
///
/// 全屏只允许这一块反白；红色只给反白块的数据信号点，没有可见数据时由空态红点承担。
fn widget_tiles(app: &ForkSyncApp, palette: &Palette, metrics: Metrics) -> AnyElement {
    let behind = metrics.behind.to_string();
    let selected = metrics.selected.to_string();
    let repos = metrics.repos.to_string();
    let forks = metrics.forks.to_string();
    let matrix = palette.motif.number_style == NumberStyle::DotMatrix;
    let pitch = if matrix {
        matrix_pitch(&[
            behind.as_str(),
            selected.as_str(),
            repos.as_str(),
            forks.as_str(),
        ])
    } else {
        None
    };
    let live = metrics.repos > 0 && app.counts.get(app.filter) > 0;
    div()
        .h(px(palette.shape.metrics_height))
        .flex_shrink_0()
        .my(px(14.))
        .flex()
        .gap(px(10.))
        .child(metric_widget(
            palette,
            "落后上游",
            "BEHIND",
            &behind,
            "默认分支落后于上游",
            true,
            pitch,
            live,
        ))
        .child(metric_widget(
            palette,
            "已选 Fork",
            "SELECTED",
            &selected,
            "将参与批量同步",
            false,
            pitch,
            false,
        ))
        .child(metric_widget(
            palette,
            "仓库总数",
            "TOTAL",
            &repos,
            "已加载到本地的仓库",
            false,
            pitch,
            false,
        ))
        .child(metric_widget(
            palette,
            "Fork 数",
            "FORKS",
            &forks,
            "可检查与同步的 Fork",
            false,
            pitch,
            false,
        ))
        .into_any_element()
}

fn matrix_pitch(values: &[&str]) -> Option<(f32, f32)> {
    if !values.iter().all(|value| dot_matrix::supports(value)) {
        return None;
    }
    let longest = values
        .iter()
        .map(|value| value.chars().count())
        .max()
        .unwrap_or(0);
    if longest <= 5 {
        Some((4., 1.5))
    } else if longest == 6 {
        Some((3.5, 1.2))
    } else {
        None
    }
}

#[allow(clippy::too_many_arguments)]
fn metric_widget(
    palette: &Palette,
    label: &str,
    eyebrow: &str,
    value: &str,
    hint: &str,
    inverted: bool,
    pitch: Option<(f32, f32)>,
    live: bool,
) -> AnyElement {
    let bg = if inverted {
        palette.paper
    } else {
        palette.surface1
    };
    let fg = if inverted {
        palette.on_paper
    } else {
        palette.ink
    };
    let muted = if inverted {
        palette.on_paper.opacity(0.78)
    } else {
        palette.ink2
    };
    let faint = if inverted {
        palette.on_paper.opacity(0.55)
    } else {
        palette.ink3
    };
    let hint_color = if inverted {
        palette.on_paper.opacity(0.62)
    } else {
        palette.ink3
    };
    let dot_off = if inverted {
        palette.paper_dot_off
    } else {
        palette.dot_off
    };
    let number = pitch
        .and_then(|(dot, gap)| dot_matrix::dot_number(value, dot, gap, fg, dot_off))
        .unwrap_or_else(|| {
            div()
                .min_w_0()
                .overflow_hidden()
                .whitespace_nowrap()
                .font_family(theme::display())
                .text_size(theme::font(24.))
                .font_weight(FontWeight::NORMAL)
                .line_height(relative(1.1))
                .text_color(fg)
                .child(value.to_owned())
                .into_any_element()
        });
    let top = div()
        .flex()
        .items_center()
        .gap(px(6.))
        .child(
            div()
                .text_size(theme::font(12.))
                .text_color(muted)
                .whitespace_nowrap()
                .child(label.to_owned()),
        )
        .child(div().flex_1())
        .child(
            div()
                .font_family(theme::mono())
                .text_size(theme::font(9.))
                .text_color(faint)
                .whitespace_nowrap()
                .child(eyebrow.to_owned()),
        )
        .when(live, |this| this.child(widgets::dot(palette.red, 6.)));
    div()
        .flex_1()
        .min_w_0()
        .h_full()
        .flex()
        .flex_col()
        .justify_between()
        .p(px(16.))
        .rounded(px(palette.shape.panel_radius))
        .bg(bg)
        .child(top)
        .child(number)
        .child(
            div()
                .min_w_0()
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .text_size(theme::font(11.))
                .text_color(hint_color)
                .child(hint.to_owned()),
        )
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::matrix_pitch;

    #[test]
    fn dot_matrix_pitch_steps_down_for_long_counts() {
        assert_eq!(matrix_pitch(&["119", "3"]), Some((4., 1.5)));
        assert_eq!(matrix_pitch(&["123456", "3"]), Some((3.5, 1.2)));
        assert_eq!(matrix_pitch(&["1234567", "3"]), None);
        assert_eq!(matrix_pitch(&["1,200", "3"]), None);
    }
}
