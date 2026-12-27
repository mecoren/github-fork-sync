//! Amie-inspired 皮肤的整页布局与表格行 / 单元格绘制。
//!
//! 只借鉴色彩、字体、圆角与排版语言，不使用 Amie 的商标、Logo 或业务素材。
//! 业务事件、元素 id、右键菜单、键盘行为均与原 GPUI 基准保持一致，只替换视觉结构。

use std::time::Duration;

use gpui_kit::assets::IconName;
use gpui_kit::component::{
    Icon, Sizable, input::Input, scroll::ScrollableElement as _, table::DataTable,
    table::TableState,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use gfs_model::{StatusFilter, StatusKind, format};
use gfs_settings::Page;

use crate::{
    app::{ForkSyncApp, page_icon, page_label},
    theme::{self, Palette},
    ui::{amie, details, repo_table, scroll_glide, settings_page, widgets},
};

const DOCS_URL: &str =
    "https://docs.github.com/en/rest/repos/repos#sync-a-fork-branch-with-the-upstream-repository";
const PAGES: [Page; 3] = [Page::Repos, Page::Tokens, Page::Settings];
type AmieTableState = TableState<repo_table::RepoDelegate>;

// ===========================================================================
// 外壳：标题栏、侧栏、Token 菜单、页脚、Toast
// ===========================================================================

pub fn titlebar(
    app: &ForkSyncApp,
    palette: &Palette,
    window: &mut Window,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let center = if app.page == Page::Repos {
        div()
            .flex_1()
            .min_w(px(0.))
            .h_full()
            .flex()
            .items_center()
            .child(drag_strip())
            .child(search_box(app, palette, window, cx))
            .child(drag_strip())
    } else {
        div()
            .flex_1()
            .min_w(px(0.))
            .h_full()
            .flex()
            .items_center()
            .child(drag_strip())
    };

    let today = amie::today_local();
    div()
        .id("title-bar")
        .h(px(theme::TITLEBAR_HEIGHT))
        .flex_shrink_0()
        .flex()
        .items_center()
        .bg(palette.canvas)
        .text_color(palette.ink)
        .child(
            div()
                .h_full()
                .flex_shrink_0()
                .flex()
                .items_center()
                .gap(px(10.))
                .pl(px(20.))
                .pr(px(10.))
                .window_control_area(WindowControlArea::Drag)
                .child(amie::calendar_mark(palette, 23.))
                .child(
                    div()
                        .whitespace_nowrap()
                        .text_size(theme::font(14.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .line_height(relative(1.1))
                        .text_color(palette.ink)
                        .child("Fork 同步"),
                )
                .child(
                    div()
                        .whitespace_nowrap()
                        .text_size(theme::font(12.5))
                        .text_color(palette.ink2)
                        .child(format!("· {}", page_label(app.page))),
                ),
        )
        .child(center)
        .child(
            div()
                .flex_shrink_0()
                .pr(px(6.))
                .text_size(theme::font(12.))
                .text_color(palette.ink2)
                .child(amie::tabular(div()).child(format!(
                    "{}月{}日",
                    u8::from(today.month()),
                    today.day()
                )))
                .into_any_element(),
        )
        .child(crate::ui::titlebar::caption_cluster(palette, window, cx))
        .into_any_element()
}

fn drag_strip() -> Div {
    div()
        .flex_1()
        .h_full()
        .window_control_area(WindowControlArea::Drag)
}

fn search_box(
    app: &ForkSyncApp,
    palette: &Palette,
    window: &Window,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let width = (window.viewport_size().width * 0.28).clamp(px(220.), px(380.));
    let (empty, focused) = {
        let state = app.search_input.read(cx);
        (
            state.value().is_empty(),
            state.focus_handle(cx).is_focused(window),
        )
    };
    div()
        .relative()
        .w(width)
        .h(px(34.))
        .flex()
        .items_center()
        .rounded(px(999.))
        .border_1()
        .border_color(if focused {
            palette.ink
        } else {
            palette.hairline
        })
        .bg(palette.surface1)
        .text_color(palette.ink)
        .when(empty, |this| {
            this.child(
                div()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .left(px(32.))
                    .right(px(64.))
                    .flex()
                    .items_center()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_size(theme::font(13.))
                    .line_height(relative(1.))
                    .text_color(palette.ink2)
                    .child("搜索仓库…"),
            )
        })
        .child(
            div()
                .absolute()
                .top_0()
                .bottom_0()
                .left(px(11.))
                .flex()
                .items_center()
                .child(
                    Icon::new(IconName::Search)
                        .size(px(14.))
                        .text_color(palette.ink2),
                ),
        )
        // 真实快捷键是 Ctrl F（见 app.rs handle_key），键帽不写不存在的 Ctrl K。
        .when(empty, |this| {
            this.child(
                div()
                    .absolute()
                    .right(px(7.))
                    .top(px(7.))
                    .child(amie::keycap(palette, "Ctrl F")),
            )
        })
        .child(
            Input::new(&app.search_input)
                .cleanable(true)
                .appearance(false)
                .h_full()
                .pl(px(32.))
                .pr(px(60.))
                .gap(px(8.))
                .text_size(theme::font(13.))
                .text_color(palette.ink)
                .aria_label("搜索仓库"),
        )
        .into_any_element()
}

pub fn nav(app: &ForkSyncApp, palette: &Palette, cx: &mut Context<ForkSyncApp>) -> AnyElement {
    let width = if app.nav_expanded {
        theme::NAV_WIDTH
    } else {
        theme::NAV_RAIL
    };
    let expanded = app.nav_expanded;
    let icon_bg = palette.amie.map_or(palette.surface2, |s| s.icon_bg);

    let toggle = div()
        .id("nav-toggle")
        .size(px(28.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .cursor_pointer()
        .text_color(palette.ink2)
        .hover(move |style| style.bg(icon_bg).text_color(palette.ink))
        .tooltip(widgets::text_tooltip(if expanded {
            "收起导航"
        } else {
            "展开导航"
        }))
        .on_click(cx.listener(|this, _, window, cx| this.toggle_nav(window, cx)))
        .child(Icon::new(IconName::Menu).size(px(15.)));

    div()
        .w(px(width))
        .h_full()
        .flex_shrink_0()
        .flex()
        .flex_col()
        .gap(px(6.))
        .px(px(10.))
        .pt(px(10.))
        .pb(px(12.))
        .bg(palette.canvas)
        .text_color(palette.ink)
        .child(if expanded {
            div()
                .h(px(36.))
                .w_full()
                .flex()
                .items_center()
                .justify_between()
                .pl(px(8.))
                .child(amie::eyebrow(palette, "日历本"))
                .child(toggle)
                .into_any_element()
        } else {
            div()
                .h(px(36.))
                .w_full()
                .flex()
                .items_center()
                .justify_center()
                .child(toggle)
                .into_any_element()
        })
        .children(
            PAGES
                .into_iter()
                .map(|page| nav_item(app, palette, page, cx)),
        )
        .child(div().flex_1())
        .when(expanded, |this| {
            // 今日小卡：真实日期与真实仓库指标，只用一颗小珊瑚点标记「今天」。
            let today = amie::today_local();
            let metrics = app.metrics();
            let coral = palette.amie.map_or(palette.accent, |s| s.coral);
            this.child(
                amie::paper_card(
                    palette,
                    div().px(px(12.)).py(px(10.)).flex().flex_col().gap(px(4.)),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .child(div().size(px(6.)).rounded_full().bg(coral))
                        .child(
                            amie::tabular(
                                div()
                                    .text_size(theme::font(12.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(palette.ink),
                            )
                            .child(format!(
                                "{}月{}日 · {}",
                                u8::from(today.month()),
                                today.day(),
                                amie::weekday_cn(today)
                            )),
                        ),
                )
                .child(
                    div()
                        .pl(px(12.))
                        .text_size(theme::font(11.))
                        .line_height(relative(1.35))
                        .text_color(palette.ink2)
                        .child(format!(
                            "{} 个仓库 · {} 个落后",
                            metrics.repos, metrics.behind
                        )),
                ),
            )
        })
        .child(token_footer(app, palette, cx))
        .into_any_element()
}

fn nav_item(
    app: &ForkSyncApp,
    palette: &Palette,
    page: Page,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let selected = app.page == page;
    let expanded = app.nav_expanded;
    let control = SharedString::from(format!("nav-{}", page_label(page)));
    let fg = if selected {
        palette.components.choice_pill_text
    } else {
        palette.ink2
    };
    let pill = palette.components.choice_pill;

    // 日历本切换规则：未选无彩点、无彩色底；只有选中项是墨色胶囊 + 白字 + 白点。
    div()
        .id(control)
        .relative()
        .h(px(40.))
        .w_full()
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(10.))
        .rounded(px(999.))
        .cursor_pointer()
        .text_color(fg)
        .when(expanded, |this| this.pl(px(13.)).pr(px(12.)))
        .when(!expanded, |this| this.justify_center().px(px(0.)))
        .when(selected, |this| this.bg(pill))
        .when(!selected, |this| {
            this.hover(move |style| style.bg(palette.hover).text_color(palette.ink))
        })
        .on_click(cx.listener(move |this, _, _, cx| this.set_page(page, cx)))
        .child(Icon::new(page_icon(page)).size(px(16.)).text_color(fg))
        .when(expanded, |this| {
            this.child(
                div()
                    .whitespace_nowrap()
                    .text_size(theme::font(13.5))
                    .font_weight(if selected {
                        FontWeight::SEMIBOLD
                    } else {
                        FontWeight::MEDIUM
                    })
                    .child(page_label(page)),
            )
            .when(page == Page::Repos, |this| {
                this.child(
                    amie::tabular(
                        div()
                            .ml(px(-4.))
                            .text_size(theme::font(11.))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(if selected {
                                fg.opacity(0.75)
                            } else {
                                palette.ink3
                            }),
                    )
                    .child(app.repos.len().to_string()),
                )
            })
            .child(div().flex_1())
            .when(selected, |this| {
                this.child(div().size(px(5.)).rounded_full().bg(fg))
            })
        })
        .into_any_element()
}

fn token_footer(app: &ForkSyncApp, palette: &Palette, cx: &mut Context<ForkSyncApp>) -> AnyElement {
    let name = app.active_token_name().unwrap_or("未选择 Token");
    let expanded = app.nav_expanded;
    let has_token = app.active_token_name().is_some();
    let bar_color = palette.amie.map_or(palette.ink2, |s| s.edge[4]);
    let card = amie::paper_card(
        palette,
        div()
            .id("nav-token-footer")
            .relative()
            .w_full()
            .h(px(46.))
            .overflow_hidden()
            .cursor_pointer()
            .when(expanded, |this| this.px(px(12.)))
            .when(!expanded, |this| {
                this.justify_center().flex().items_center().rounded_full()
            })
            .hover(move |style| style.bg(palette.amie.map_or(palette.hover, |s| s.icon_bg)))
            .on_click(cx.listener(|this, _, _, cx| {
                if this.vault.tokens.is_empty() {
                    this.set_page(Page::Tokens, cx);
                } else {
                    this.toggle_token_menu(cx);
                }
            })),
    );
    if !expanded {
        return card
            .child(
                Icon::new(IconName::KeyRound)
                    .size(px(16.))
                    .text_color(if has_token { palette.ink } else { palette.ink3 }),
            )
            .into_any_element();
    }
    card.child(
        div()
            .absolute()
            .left_0()
            .top(px(10.))
            .bottom(px(10.))
            .w(px(3.))
            .rounded_r(px(2.))
            .bg(bar_color),
    )
    .child(
        div()
            .flex()
            .items_center()
            .gap(px(8.))
            .size_full()
            .child(
                Icon::new(IconName::KeyRound)
                    .size(px(15.))
                    .flex_shrink_0()
                    .text_color(palette.ink2),
            )
            .child(
                div()
                    .min_w(px(0.))
                    .flex_1()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .min_w_0()
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_ellipsis()
                            .text_size(theme::font(12.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .line_height(relative(1.2))
                            .text_color(palette.ink)
                            .child(name.to_owned()),
                    )
                    .child(
                        div()
                            .text_size(theme::font(10.))
                            .line_height(relative(1.3))
                            .text_color(palette.ink2)
                            .whitespace_nowrap()
                            .child(if has_token {
                                "当前 Token"
                            } else {
                                "前往令牌页"
                            }),
                    ),
            )
            .when(!app.vault.tokens.is_empty(), |this| {
                this.child(
                    Icon::new(IconName::ChevronDown)
                        .size(px(13.))
                        .flex_shrink_0()
                        .text_color(palette.ink2),
                )
            }),
    )
    .into_any_element()
}

pub fn token_menu(
    app: &ForkSyncApp,
    palette: &Palette,
    window: &mut Window,
    cx: &mut Context<ForkSyncApp>,
) -> Option<AnyElement> {
    const ROW: f32 = 34.;
    const INSET: f32 = 5.;
    const GAP: f32 = 8.;
    if !app.token_menu_open || app.vault.tokens.is_empty() {
        return None;
    }
    let viewport = window.viewport_size();
    // 菜单高度含底部一条「管理令牌」入口与分隔线。
    let height = app.vault.tokens.len() as f32 * ROW + INSET * 2. + ROW + 11.;
    // 侧栏底部内边距 12 + Token 入口卡 46 + 间距 GAP。
    let top = f32::from(viewport.height) - 12. - 46. - GAP - height;
    let width = if app.nav_expanded {
        theme::NAV_WIDTH - 20.
    } else {
        210.
    };
    let active_id = app.vault.active().map(|token| token.id.clone());
    let rows = app
        .vault
        .tokens
        .iter()
        .enumerate()
        .map(|(index, token)| {
            let id = token.id.clone();
            let selected = active_id.as_deref() == Some(token.id.as_str());
            div()
                .id(("token-menu-row", index))
                .relative()
                .h(px(ROW))
                .px(px(10.))
                .flex()
                .flex_shrink_0()
                .items_center()
                .gap(px(8.))
                .rounded(px(10.))
                .whitespace_nowrap()
                .text_size(theme::font(13.))
                .font_weight(if selected {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::MEDIUM
                })
                .text_color(if selected { palette.ink } else { palette.ink2 })
                .when(selected, |this| {
                    this.bg(palette.amie.map_or(palette.hover, |s| s.icon_bg))
                })
                .hover(move |style| {
                    style
                        .bg(palette.components.menu_hover)
                        .text_color(palette.ink)
                })
                .on_click(cx.listener(move |this, _, _, cx| this.activate_token(&id, cx)))
                .child(
                    div()
                        .min_w(px(0.))
                        .flex_1()
                        .overflow_hidden()
                        .text_ellipsis()
                        .child(token.name.clone()),
                )
                .when(selected, |this| {
                    this.child(
                        Icon::new(IconName::Check)
                            .size(px(13.))
                            .text_color(palette.ink),
                    )
                })
        })
        .collect::<Vec<_>>();
    let list = amie::paper_card(
        palette,
        div()
            .id("token-menu")
            .absolute()
            .left(px(10.))
            .top(px(top))
            .w(px(width))
            .p(px(INSET))
            .bg(palette.flyout)
            .text_size(theme::font(13.))
            .text_color(palette.ink),
    )
    .rounded(px(16.))
    .occlude()
    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
    .children(rows)
    .child(div().h(px(1.)).mx(px(-2.)).my(px(5.)).bg(palette.hairline))
    .child(
        div()
            .id("token-menu-manage")
            .h(px(ROW))
            .px(px(10.))
            .flex()
            .items_center()
            .gap(px(8.))
            .rounded(px(10.))
            .cursor_pointer()
            .text_size(theme::font(12.5))
            .text_color(palette.ink2)
            .hover(move |style| {
                style
                    .bg(palette.components.menu_hover)
                    .text_color(palette.ink)
            })
            .on_click(cx.listener(|this, _, _, cx| {
                this.close_token_menu(cx);
                this.set_page(Page::Tokens, cx);
            }))
            .child(
                Icon::new(IconName::Settings)
                    .size(px(13.))
                    .text_color(palette.ink2),
            )
            .child("管理令牌"),
    );
    let layer = div()
        .id("token-menu-layer")
        .absolute()
        .left_0()
        .top_0()
        .w(viewport.width)
        .h(viewport.height)
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _, _, cx| {
                cx.stop_propagation();
                this.close_token_menu(cx);
            }),
        )
        .child(list);
    Some(
        deferred(anchored().position(point(px(0.), px(0.))).child(layer))
            .with_priority(gpui_kit::base::POPUP_PRIORITY + 200)
            .into_any_element(),
    )
}

pub fn statusbar(
    app: &ForkSyncApp,
    palette: &Palette,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let status = app.statusbar();
    let _ = cx;
    let progress_text = status.progress_text.clone();
    let progress_share = status.progress_share.clamp(0., 1.);
    let dot_color = if status.token.is_some() {
        palette.ink
    } else {
        palette.ink3
    };

    div()
        .h(px(theme::STATUS_HEIGHT))
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(8.))
        .px(px(20.))
        .bg(palette.canvas)
        .border_t_1()
        .border_color(palette.hairline)
        .text_size(theme::font(12.))
        .line_height(relative(1.))
        .text_color(palette.ink2)
        .child(div().size(px(5.)).rounded_full().bg(dot_color))
        .child(
            div()
                .max_w(px(220.))
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .text_color(palette.ink)
                .child(status.token.unwrap_or_else(|| "未选择 Token".into())),
        )
        .child(amie::tabular(div()).text_color(palette.ink2).child(format!(
            "{} 仓库 · {} Fork · 已选 {}",
            status.repos, status.forks, status.selected
        )))
        .when_some(progress_text, |this, text| {
            this.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(div().w(px(1.)).h(px(11.)).bg(palette.hairline))
                    .child(text)
                    .child(
                        div()
                            .w(px(64.))
                            .h(px(2.))
                            .rounded_full()
                            .bg(palette.hairline)
                            .child(
                                div()
                                    .h_full()
                                    .w(relative(progress_share))
                                    .rounded_full()
                                    .bg(palette.ink),
                            ),
                    ),
            )
        })
        .child(div().flex_1())
        .child(key_hint(palette, "Ctrl F", "搜索"))
        .child(key_hint(palette, "Space", "勾选"))
        .child(key_hint(palette, "Ctrl B", "侧栏"))
        .into_any_element()
}

fn key_hint(palette: &Palette, key: &str, label: &str) -> Div {
    div()
        .ml(px(8.))
        .flex()
        .items_center()
        .gap(px(5.))
        .child(amie::keycap(palette, key))
        .child(
            div()
                .text_size(theme::font(11.))
                .text_color(palette.ink2)
                .child(label.to_owned()),
        )
}

pub fn toast(toast: &crate::ui::toasts::Toast, palette: &Palette) -> AnyElement {
    // 分类标记用 3pt 粉彩竖条（事件语言），不用带描边小方块或大面积色块。
    let bar = palette.amie.map_or(palette.ink2, |s| match toast.kind {
        crate::ui::toasts::ToastKind::Info => s.edge[4],
        crate::ui::toasts::ToastKind::Success => s.edge[3],
        crate::ui::toasts::ToastKind::Error => s.edge[0],
    });
    div()
        .absolute()
        .right(px(20.))
        .bottom(px(44.))
        .w(px(336.))
        .child(
            amie::paper_card(
                palette,
                div()
                    .relative()
                    .overflow_hidden()
                    .px(px(16.))
                    .py(px(12.))
                    .flex()
                    .items_center()
                    .gap(px(10.)),
            )
            .child(
                div()
                    .absolute()
                    .left_0()
                    .top(px(9.))
                    .bottom(px(9.))
                    .w(px(3.))
                    .rounded_r(px(2.))
                    .bg(bar),
            )
            .child(
                div()
                    .pl(px(4.))
                    .text_size(theme::font(12.5))
                    .font_weight(FontWeight::MEDIUM)
                    .line_height(relative(1.45))
                    .text_color(palette.ink)
                    .child(toast.text.clone()),
            ),
        )
        .into_any_element()
}

// ===========================================================================
// 仓库页与周条横带
// ===========================================================================

pub fn repo_page(
    app: &ForkSyncApp,
    palette: &Palette,
    window: &mut Window,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let target = if app.settings.value.details_shown {
        crate::app::clamp_details_width(window, app, app.settings.value.details_width)
    } else {
        0.
    };
    let policy = if app.details_drag.is_some() {
        gpui_kit::base::motion::Transition::new(Duration::ZERO)
    } else {
        gpui_kit::base::motion::Transition::new(Duration::from_millis(200))
    };
    let pane_width = f32::from(gpui_kit::base::motion::transition(
        "details-width",
        px(target),
        policy,
        window,
        cx,
    ));

    let toolbar = div()
        .h(px(theme::toolbar_height(palette)))
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(10.))
        .child(widgets::segmented(
            "repo-scope",
            palette,
            widgets::SegmentStyle::Full,
            [
                (true, "Fork", IconName::GitFork),
                (false, "全部", IconName::List),
            ]
            .into_iter()
            .map(|(only_forks, label, icon)| {
                widgets::Segment::new(
                    SharedString::from(if only_forks {
                        "scope-forks"
                    } else {
                        "scope-all"
                    }),
                    label,
                    app.only_forks == only_forks,
                )
                .icon(icon)
                .on_click(cx.listener(move |this, _, _, cx| this.set_only_forks(only_forks, cx)))
            })
            .collect(),
        ))
        .child(widgets::segmented(
            "repo-filter",
            palette,
            widgets::SegmentStyle::Full,
            [
                (StatusFilter::All, "全部"),
                (StatusFilter::Behind, "落后"),
                (StatusFilter::Ahead, "领先"),
                (StatusFilter::Latest, "最新"),
                (StatusFilter::Problem, "异常"),
            ]
            .into_iter()
            .map(|(filter, label)| {
                widgets::Segment::new(
                    SharedString::from(format!("chip-{}", filter.label())),
                    label,
                    app.filter == filter,
                )
                .count(app.counts.get(filter))
                .on_click(cx.listener(move |this, _, _, cx| this.set_filter(filter, cx)))
            })
            .collect(),
        ))
        .child(div().flex_1())
        .child(
            widgets::tool_button(
                "toggle-details",
                palette,
                IconName::PanelRight,
                false,
                app.settings.value.details_shown,
            )
            .tooltip(widgets::text_tooltip("显示或隐藏详情栏"))
            .on_click(cx.listener(|this, _, window, cx| this.toggle_details(window, cx))),
        );

    let body = if app.vault.active().is_none() && !app.fixture {
        widgets::empty_state(
            palette,
            IconName::KeyRound,
            "还没有可用的 Token",
            "先添加一个 GitHub Personal Access Token，再加载仓库。",
            Some(
                widgets::button("go-tokens", palette, widgets::Tone::Primary)
                    .child("添加 Token")
                    .on_click(cx.listener(|this, _, _, cx| this.set_page(Page::Tokens, cx)))
                    .into_any_element(),
            ),
        )
    } else if app.loading {
        widgets::loading_state(
            palette,
            "正在加载仓库…",
            "正在从 api.github.com 读取仓库列表与默认分支最新提交。",
        )
    } else if let Some(table) = &app.table {
        let (vertical, horizontal) = {
            let state = table.read(cx);
            (
                state.vertical_scroll_handle.0.borrow().base_handle.clone(),
                state.horizontal_scroll_handle.base_handle().clone(),
            )
        };
        div()
            .relative()
            .size_full()
            .child(scroll_glide::wheel_glide(
                vertical,
                horizontal,
                table.entity_id(),
            ))
            .child(
                DataTable::new(table)
                    .with_size(px(theme::row_height(palette)))
                    .header_row_height(px(theme::header_height(palette)))
                    .bordered(false)
                    .fixed_cols_border(false)
                    .stripe(false)
                    .scrollbar_visible(true, true),
            )
            .into_any_element()
    } else {
        div().size_full().into_any_element()
    };

    let left = div()
        .flex_1()
        .min_w_0()
        .h_full()
        .flex()
        .flex_col()
        .child(toolbar)
        .child(div().flex_1().min_h_0().child(body));

    let content = div()
        .flex_1()
        .min_w_0()
        .min_h_0()
        .mt(px(2.))
        .flex()
        .overflow_hidden()
        .child(left)
        .when(pane_width > 0.5, |this| {
            this.child(
                div()
                    .relative()
                    .w(px(pane_width))
                    .h_full()
                    .ml(px(14.))
                    .flex_shrink_0()
                    .child(details::render(app, window, cx)),
            )
        });

    div()
        .relative()
        .size_full()
        .min_h_0()
        .flex()
        .flex_col()
        .px(px(20.))
        .pt(px(8.))
        .pb(px(8.))
        .child(amie::page_header(
            palette,
            &amie::today_eyebrow(),
            "仓库日程",
            Some(app.metrics().repos),
            "每一枚 Fork 都是今天的一件事：按时序排开，把落后的同步回上游。",
            page_actions(app, palette, cx),
        ))
        .child(week_band(app, palette, cx))
        .child(content)
        .when(app.details_drag.is_some(), |this| {
            this.child(drag_capture(cx))
        })
        .into_any_element()
}

fn page_actions(app: &ForkSyncApp, palette: &Palette, cx: &mut Context<ForkSyncApp>) -> Div {
    let check_disabled = app.loading || app.checking || app.syncing || app.repos.is_empty();
    let reload = widgets::with_icon_probe(
        widgets::icon_text_button(
            "reload-repos",
            "reload-repos",
            IconName::RefreshCw,
            "重新加载",
            palette,
            widgets::Tone::Secondary,
            app.loading,
        )
        .disabled(app.loading)
        .on_click(cx.listener(|this, _, _, cx| this.load_repos(cx))),
        "reload-repos",
    );
    let check = widgets::with_icon_probe(
        widgets::icon_text_button(
            "check-status",
            "check-status",
            IconName::ListCheck,
            "检查状态",
            palette,
            widgets::Tone::Secondary,
            app.checking,
        )
        .disabled(check_disabled)
        .on_click(cx.listener(|this, _, _, cx| this.check_status(cx))),
        "check-status",
    );
    // 一屏一团墨：全页唯一墨色实心大按钮留给「同步选中」。
    let sync = widgets::with_icon_probe(
        widgets::icon_text_button(
            "sync-selected",
            "sync-selected",
            IconName::GitFork,
            format!("同步选中 ({})", app.sync_selected.len()),
            palette,
            widgets::Tone::Primary,
            app.syncing,
        )
        .disabled(app.checking || app.syncing || app.sync_selected.is_empty())
        .on_click(cx.listener(|this, _, _, cx| this.request_sync(cx))),
        "sync-selected",
    );
    div()
        .flex()
        .items_center()
        .gap(px(8.))
        .child(reload)
        .child(check)
        .child(sync)
}

/// 周条 + 全天摘要横带（`MetricLayout::AgendaBand`）：白纸圆角 16 浮起卡，
/// 左周条（今天珊瑚圆白字、周末日期 faint）、右全天真实摘要与全选圆形勾选框。
pub fn week_band(
    app: &ForkSyncApp,
    palette: &Palette,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let today = amie::today_local();
    let days = amie::week_strip_days(today);
    let metrics = app.metrics();
    let coral = palette.amie.map_or(palette.accent, |s| s.coral);
    let muted = palette.amie.map_or(palette.ink2, |s| s.muted);
    let faint = palette.amie.map_or(palette.ink3, |s| s.faint);

    let all = app.all_visible_selected();
    let some = app.selected_visible_count() > 0;
    let select_all = div()
        .flex()
        .items_center()
        .gap(px(7.))
        .child(
            div()
                .text_size(theme::font(12.))
                .text_color(palette.ink2)
                .child("全选可见"),
        )
        .child(repo_table::select_all_checkbox(
            palette,
            all,
            some,
            cx.entity().downgrade(),
        ));

    amie::paper_card(
        palette,
        div()
            .h(px(palette.shape.metrics_height))
            .w_full()
            .px(px(18.))
            .flex()
            .items_center()
            .gap(px(16.)),
    )
    .child(
        div()
            .flex()
            .items_center()
            .gap(px(14.))
            .children(days.into_iter().map(|d| {
                let date_color = if d.is_today {
                    gpui_kit::gpui::white()
                } else if d.is_weekend {
                    faint
                } else {
                    palette.ink
                };
                div()
                    .w(px(32.))
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(2.))
                    .child(
                        div()
                            .text_size(theme::font(10.5))
                            .font_weight(FontWeight::MEDIUM)
                            .line_height(relative(1.1))
                            .text_color(muted)
                            .child(d.label),
                    )
                    .child(
                        amie::tabular(
                            div()
                                .w(px(26.))
                                .h(px(26.))
                                .rounded_full()
                                .flex()
                                .items_center()
                                .justify_center()
                                .text_size(theme::font(12.5))
                                .font_weight(if d.is_today {
                                    FontWeight::BOLD
                                } else {
                                    FontWeight::MEDIUM
                                })
                                .text_color(date_color)
                                .when(d.is_today, |this| this.bg(coral)),
                        )
                        .child(d.day.to_string()),
                    )
                    .into_any_element()
            })),
    )
    .child(
        div()
            .w(px(1.))
            .h(px(32.))
            .flex_shrink_0()
            .bg(palette.hairline),
    )
    .child(
        div()
            .flex_1()
            .min_w_0()
            .flex()
            .items_center()
            .gap(px(10.))
            .overflow_hidden()
            .child(
                Icon::new(IconName::Calendar)
                    .size(px(15.))
                    .flex_shrink_0()
                    .text_color(palette.ink2),
            )
            .child(
                div()
                    .whitespace_nowrap()
                    .flex_shrink_0()
                    .text_size(theme::font(12.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(palette.ink)
                    .child("全天日程"),
            )
            .child(
                div()
                    .min_w_0()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .text_size(theme::font(12.))
                    .text_color(palette.ink2)
                    .child(format!(
                        "共 {} 个仓库（{} Fork） · {} 个落后上游 · 今日 {} 月 {} 日",
                        metrics.repos,
                        metrics.forks,
                        metrics.behind,
                        u8::from(today.month()),
                        today.day()
                    )),
            ),
    )
    .child(select_all)
    .into_any_element()
}

fn drag_capture(cx: &mut Context<ForkSyncApp>) -> AnyElement {
    let owner = cx.entity().downgrade();
    canvas(
        |_, _, _| {},
        move |_, _, window, _| {
            let moving = owner.clone();
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                if phase != DispatchPhase::Capture {
                    return;
                }
                let _ = moving.update(cx, |this, cx| {
                    if event.pressed_button == Some(MouseButton::Left) {
                        this.drag_details(f32::from(event.position.x), window, cx);
                    } else {
                        this.end_details_drag(window, cx);
                    }
                });
            });
            let ending = owner.clone();
            window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
                if phase == DispatchPhase::Capture && event.button == MouseButton::Left {
                    let _ = ending.update(cx, |this, cx| this.end_details_drag(window, cx));
                }
            });
        },
    )
    .absolute()
    .size_0()
    .into_any_element()
}

// ===========================================================================
// 时间网格表格：行与单元格
// ===========================================================================

pub fn repo_th_label(
    palette: &Palette,
    key: &str,
    label: SharedString,
    right: bool,
    active: bool,
    descending: bool,
) -> Div {
    // 与 `name` 单元格一致：border-box 左内边距把内容推到左槽与圆形勾选框之后。
    let mut row = div()
        .w_full()
        .h_full()
        .flex()
        .items_center()
        .whitespace_nowrap()
        .text_size(theme::font(11.))
        .font_weight(FontWeight::SEMIBOLD)
        .line_height(relative(1.2))
        .text_color(if active { palette.ink } else { palette.ink2 });
    if key == "name" {
        row = row.pl(px(10.));
    }
    if right {
        row = row.justify_end();
    }
    row = row.child(label);
    if active {
        row = row.child(
            Icon::new(if descending {
                IconName::ChevronDown
            } else {
                IconName::ChevronUp
            })
            .size(px(11.))
            .text_color(palette.ink),
        );
    }
    row
}

pub fn repo_row(
    owner: &WeakEntity<ForkSyncApp>,
    palette: &Palette,
    row_ix: usize,
    cells: &gfs_session::table::RowCells,
    detail_selected: bool,
    has_detail: bool,
    cx: &mut Context<AmieTableState>,
) -> Stateful<Div> {
    let p = amie::pastel(palette, row_ix);
    let id = cells.id;
    let left = if lifted_for(has_detail, detail_selected, row_ix) {
        40.
    } else {
        amie::GUTTER_WIDTH
    };
    let bottom_in = if lifted_for(has_detail, detail_selected, row_ix) {
        5.
    } else {
        6.
    };
    let lifted = lifted_for(has_detail, detail_selected, row_ix);
    let hairline = palette.amie.map_or(palette.hairline, |s| s.hairline);
    let coral = palette.amie.map_or(palette.accent, |s| s.coral);

    let mut row = div()
        .id(SharedString::from(cells.row_id.clone()))
        .relative()
        .text_color(p.ink);

    // 关键机制：render_tr 里 add 的子节点在 state.rs 追加 TableRowCells 之前绘制，
    // 因此这里的绝对定位层全部垫在单元格下方，露出纸白间隙与左槽序号。

    // 1. 每行顶端贯穿全宽的发丝线（含左槽与右侧溢出槽）。
    row = row.child(
        div()
            .absolute()
            .left_0()
            .right_0()
            .top_0()
            .h(px(1.))
            .bg(hairline),
    );
    // 2. 左槽边线（x=44）：现在线圆点坐在这条线上。
    row = row.child(
        div()
            .absolute()
            .left(px(43.5))
            .top_0()
            .bottom_0()
            .w(px(1.))
            .bg(hairline.opacity(0.7)),
    );

    // 3. 粉彩事件块本体；每屏至多一块「拎起」（有详情选中则选中行，否则 N°1）。
    let block_bg = div()
        .absolute()
        .rounded(px(amie::EVENT_RADIUS))
        .bg(p.fill)
        .hover(move |style| style.bg(p.hover_fill))
        .left(px(left))
        .right(px(if lifted { 12. } else { amie::OVERFLOW_SLOT }))
        .top(px(8.))
        .bottom(px(bottom_in));
    let block_bg = if lifted {
        block_bg
            .border_1()
            .border_color(p.edge.opacity(0.4))
            .shadow(amie::lift_shadow(palette))
    } else {
        block_bg
    };
    row = row.child(block_bg);

    // 4. 3pt 饱和左竖边（圆角跟随块，不画白色内描边）。
    row = row.child(
        div()
            .absolute()
            .left(px(left))
            .top(px(8.))
            .bottom(px(bottom_in))
            .w(px(amie::EDGE_BAR_WIDTH))
            .rounded_l(px(amie::EVENT_RADIUS))
            .bg(p.edge),
    );

    // 5. 拎起块的底部 22×4 拖拽把手（压在块下沿附近，远离行内文字）。
    if lifted {
        row = row.child(
            div()
                .absolute()
                .left(px(40.))
                .right(px(12.))
                .bottom(px(4.))
                .flex()
                .justify_center()
                .child(
                    div()
                        .w(px(22.))
                        .h(px(4.))
                        .rounded_full()
                        .bg(p.ink.opacity(0.28)),
                ),
        );
    }

    // 6. 现在线（第一行上沿的纸白间隙内）：圆点中心 (44, 4)，线止于块右缘（right:16），不贴块。
    if row_ix == 0 {
        row = row
            .child(
                div()
                    .absolute()
                    .left(px(amie::GUTTER_WIDTH))
                    .right(px(amie::OVERFLOW_SLOT))
                    .top(px(3.25))
                    .h(px(1.5))
                    .bg(coral),
            )
            .child(
                div()
                    .absolute()
                    .left(px(40.5))
                    .top(px(0.5))
                    .size(px(7.))
                    .rounded_full()
                    .bg(coral),
            );
    }

    let app_owner: WeakEntity<ForkSyncApp> = (*owner).clone();
    let menu_owner = app_owner.clone();
    row.on_mouse_down(
        MouseButton::Right,
        cx.listener(move |state, event: &MouseDownEvent, window, cx| {
            cx.stop_propagation();
            let owner = menu_owner.clone();
            let column = state
                .delegate_mut()
                .context_column
                .take()
                .map(|key| key.to_string());
            let position = event.position;
            window.defer(cx, move |window, cx| {
                let _ = owner.update(cx, |app, cx| {
                    app.open_repo_row_menu(row_ix, column, position, window, cx)
                });
            });
        }),
    )
    .on_click(move |event, window, cx| {
        if !event.standard_click() {
            return;
        }
        let owner = app_owner.clone();
        window.defer(cx, move |window, cx| {
            let _ = owner.update(cx, |app, cx| app.select_detail(id, window, cx));
        })
    })
}

fn lifted_for(has_detail: bool, detail_selected: bool, row_ix: usize) -> bool {
    if has_detail {
        detail_selected
    } else {
        row_ix == 0
    }
}

pub fn repo_cell(
    palette: &Palette,
    row_ix: usize,
    key: &str,
    cells: &gfs_session::table::RowCells,
    owner: &WeakEntity<ForkSyncApp>,
    cx: &mut Context<AmieTableState>,
) -> AnyElement {
    let p = amie::pastel(palette, row_ix);
    let content: AnyElement = match key {
        "select" => {
            // select 列（36px，默认左右内边距 8 对称）在纸白左槽内写序号 `01`…，像时刻标签。
            amie::tabular(
                div()
                    .size_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(theme::font(12.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(palette.ink2),
            )
            .child(format!("{:02}", row_ix + 1))
            .into_any_element()
        }
        "name" => {
            let app = owner.upgrade();
            let checked = app
                .as_ref()
                .is_some_and(|app| app.read(cx).is_sync_selected(cells.id));
            let icon = if cells.fork {
                IconName::GitFork
            } else {
                IconName::Book
            };
            // 内容起点：name 列 wrapper pl(10)（x=46）+ 此处 border-box pl(10) → x=56，
            // 位于块 3pt 竖边（44..47）右侧 9px 处；w_full 外框不溢出，右边不会裁切。
            div()
                .w_full()
                .size_full()
                .pl(px(10.))
                .pr(px(4.))
                .flex()
                .items_center()
                .gap(px(10.))
                .child(amie_row_checkbox(palette, cells, checked, owner.clone()))
                .child(
                    div()
                        .size(px(30.))
                        .flex_shrink_0()
                        .rounded(px(8.))
                        .bg(p.tile_bg)
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(Icon::new(icon).size(px(15.)).text_color(p.ink)),
                )
                .child(
                    div()
                        .min_w_0()
                        .flex_1()
                        .h_full()
                        .py(px(8.))
                        .flex()
                        .flex_col()
                        .justify_between()
                        .child(
                            div()
                                .w_full()
                                .min_w_0()
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .text_ellipsis()
                                .text_size(theme::font(13.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .line_height(relative(1.3))
                                .text_color(p.ink)
                                .child(SharedString::from(cells.name.clone())),
                        )
                        .child(
                            div()
                                .w_full()
                                .min_w_0()
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .text_ellipsis()
                                .text_size(theme::font(11.5))
                                .line_height(relative(1.3))
                                .text_color(p.soft_ink)
                                .child(format!("{} · {}", cells.owner, cells.status_text)),
                        ),
                )
                .into_any_element()
        }
        "status" => {
            let (behind, ahead) = owner
                .upgrade()
                .and_then(|app| {
                    let app = app.read(cx);
                    app.status_of(cells.id)
                        .map(|status| (status.behind, status.ahead))
                })
                .unwrap_or((0, 0));
            let count_text = if behind > 0 {
                format!("×{behind}")
            } else if ahead > 0 {
                format!("+{ahead}")
            } else {
                "—".to_owned()
            };
            div()
                .w_full()
                .h_full()
                .pr(px(10.))
                .flex()
                .items_center()
                .justify_end()
                .gap(px(8.))
                .child(
                    div()
                        .whitespace_nowrap()
                        .text_size(theme::font(12.))
                        .line_height(relative(1.2))
                        .text_color(p.soft_ink)
                        .child(SharedString::from(cells.status_text.clone())),
                )
                .child(
                    amie::tabular(
                        div()
                            .whitespace_nowrap()
                            .text_size(theme::font(14.))
                            .font_weight(FontWeight::BOLD)
                            .line_height(relative(1.1))
                            .text_color(p.ink),
                    )
                    .child(count_text),
                )
                .into_any_element()
        }
        "updated" => amie::tabular(
            div()
                .w_full()
                .h_full()
                .pr(px(10.))
                .flex()
                .items_center()
                .justify_end()
                .text_size(theme::font(12.))
                .line_height(relative(1.2))
                .text_color(p.soft_ink),
        )
        .child(SharedString::from(cells.updated.clone()))
        .into_any_element(),
        "description" => div()
            .w_full()
            .min_w_0()
            .overflow_hidden()
            .whitespace_nowrap()
            .text_ellipsis()
            .text_size(theme::font(12.5))
            .line_height(relative(1.2))
            .text_color(p.soft_ink)
            .child(match &cells.description {
                Some(text) => SharedString::from(text.clone()),
                None => SharedString::from("—"),
            })
            .into_any_element(),
        "homepage" => {
            let link_color = p.ink;
            match &cells.homepage {
                Some((label, url)) => {
                    let open = url.clone();
                    let menu = url.clone();
                    let click_owner = owner.clone();
                    let menu_owner = owner.clone();
                    div()
                        .id(SharedString::from(
                            cells.homepage_id.clone().unwrap_or_default(),
                        ))
                        .min_w_0()
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .text_size(theme::font(12.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(link_color)
                        .cursor_pointer()
                        .hover(move |style| style.underline())
                        .child(SharedString::from(label.clone()))
                        .on_click(move |event, window, cx| {
                            if !event.standard_click() {
                                return;
                            }
                            let owner = click_owner.clone();
                            let url = open.clone();
                            window.defer(cx, move |_, cx| {
                                let _ = owner.update(cx, |app, cx| app.open_url(&url, cx));
                            });
                        })
                        .on_mouse_down(MouseButton::Right, move |event, window, cx| {
                            cx.stop_propagation();
                            let owner = menu_owner.clone();
                            let url = menu.clone();
                            let position = event.position;
                            window.defer(cx, move |_, cx| {
                                let _ = owner.update(cx, |app, cx| {
                                    app.open_link_menu(Some(url.to_string()), position, cx)
                                });
                            });
                        })
                        .into_any_element()
                }
                None => div()
                    .text_size(theme::font(12.))
                    .text_color(p.soft_ink)
                    .child("—")
                    .into_any_element(),
            }
        }
        _ => div().into_any_element(),
    };

    // 保留原 render_td 的右键列记录（供行菜单「复制当前列」）。
    div()
        .size_full()
        .min_w_0()
        .flex()
        .items_center()
        .when(key != "select", |this| {
            let key = SharedString::from(key.to_owned());
            this.on_mouse_down(
                MouseButton::Right,
                cx.listener(move |state, _, _, _| {
                    state.delegate_mut().context_column = Some(key.clone());
                }),
            )
        })
        .child(content)
        .into_any_element()
}

fn amie_row_checkbox(
    palette: &Palette,
    cells: &gfs_session::table::RowCells,
    checked: bool,
    owner: WeakEntity<ForkSyncApp>,
) -> AnyElement {
    let id = cells.id;
    div()
        .id(SharedString::from(cells.checkbox_id.clone()))
        .flex_shrink_0()
        .cursor_pointer()
        .on_click(move |event, window, cx| {
            if !event.standard_click() {
                return;
            }
            cx.stop_propagation();
            let owner = owner.clone();
            window.defer(cx, move |_, cx| {
                let _ = owner.update(cx, |app, cx| app.set_sync_selected(id, !checked, cx));
            });
        })
        .child(repo_table::checkbox_face(palette, checked, false))
        .into_any_element()
}

// ===========================================================================
// 检查器（detail）：粉彩头卡 → 只写值详情行 → 迷你月历 → 备注 → 渐隐胶囊按钮
// ===========================================================================

pub fn details(app: &ForkSyncApp, palette: &Palette, cx: &mut Context<ForkSyncApp>) -> AnyElement {
    let Some(row) = app.detail_repo() else {
        return div()
            .relative()
            .size_full()
            .child(details_splitter(palette, app.details_drag.is_some(), cx))
            .child(amie::paper_card(
                palette,
                div().size_full().child(widgets::empty_state(
                    palette,
                    IconName::Inbox,
                    "选择一件事",
                    "单击时间块中的仓库，查看它的粉彩卡片与同步详情。",
                    None,
                )),
            ))
            .into_any_element();
    };

    let data = app.table_data();
    let list_pos = data.cells.iter().position(|cell| cell.id == row.id);
    let rank = list_pos.map_or(1, |pos| pos + 1);
    let p = amie::pastel(palette, list_pos.unwrap_or(0));

    let status = app.status_of(row.id);
    let status_kind = status
        .map(|status| status.kind)
        .unwrap_or(StatusKind::Unknown);
    let behind = status.map(|status| status.behind).unwrap_or(0);
    let ahead = status.map(|status| status.ahead).unwrap_or(0);
    let status_detail = status.and_then(|status| status.detail.clone());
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
    let icon = if row.fork {
        IconName::GitFork
    } else {
        IconName::Book
    };

    // 顶栏：「榜单 · 第 N 位」眉标 + 关闭详情圆钮。
    let top_bar = div()
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_between()
        .pb(px(6.))
        .child(amie::eyebrow(palette, format!("榜单 · 第 {rank} 位")))
        .child(
            div()
                .id("amie-details-close")
                .size(px(28.))
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .cursor_pointer()
                .bg(palette.surface1)
                .border_1()
                .border_color(palette.hairline)
                .hover(move |style| style.bg(palette.hover))
                .tooltip(widgets::text_tooltip("收起详情栏"))
                .on_click(cx.listener(|this, _, window, cx| this.toggle_details(window, cx)))
                .child(
                    Icon::new(IconName::X)
                        .size(px(13.))
                        .text_color(palette.ink2),
                ),
        );

    // 粉彩头卡：颜色跟随榜单序号，图标 48 与名称横排、tagline 在下、大号倍数右下。
    // 紧凑单行主带把卡高控制在 ~80px（规范 ≤150），给下方备注留足首屏空间。
    let head_card = div()
        .relative()
        .w_full()
        .rounded(px(amie::CARD_RADIUS))
        .bg(p.fill)
        .pl(px(17.))
        .pr(px(14.))
        .pt(px(13.))
        .pb(px(13.))
        .overflow_hidden()
        .child(
            div()
                .absolute()
                .left_0()
                .top_0()
                .bottom_0()
                .w(px(3.))
                .bg(p.edge),
        )
        .child(
            div()
                .flex()
                .items_end()
                .gap(px(10.))
                .child(
                    div()
                        .size(px(48.))
                        .flex_shrink_0()
                        .rounded(px(10.5))
                        .bg(p.tile_bg)
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(Icon::new(icon).size(px(22.)).text_color(p.ink)),
                )
                .child(
                    div()
                        .min_w_0()
                        .flex_1()
                        .flex()
                        .flex_col()
                        .gap(px(4.))
                        .child(
                            div()
                                .min_w_0()
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .text_ellipsis()
                                .text_size(theme::font(17.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .line_height(relative(1.2))
                                .text_color(p.ink)
                                .child(row.name.to_string()),
                        )
                        .child(
                            div()
                                .min_w_0()
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .text_ellipsis()
                                .text_size(theme::font(12.))
                                .line_height(relative(1.25))
                                .text_color(p.soft_ink)
                                .child(if row.description.is_empty() {
                                    format!("{}", row.owner)
                                } else {
                                    row.description.to_string()
                                }),
                        ),
                )
                .child(
                    amie::tabular(
                        div()
                            .flex_shrink_0()
                            .text_size(theme::font(32.))
                            .font_weight(FontWeight::BOLD)
                            .line_height(relative(1.))
                            .text_color(p.ink),
                    )
                    .child(if behind > 0 {
                        format!("×{behind}")
                    } else if ahead > 0 {
                        format!("+{ahead}")
                    } else {
                        "×0".to_owned()
                    }),
                ),
        );

    // 事件详情行 ×3：只写值不写重复字段名，值后跟灰色小注释。
    let mut detail_lines = div().flex().flex_col();
    let detail_values = [
        (IconName::Clock, updated, "最近提交".to_owned()),
        (
            IconName::GitBranch,
            row.default_branch.to_string(),
            "默认分支".to_owned(),
        ),
        (
            IconName::Star,
            row.stars.to_string(),
            format!("Stars · {language}"),
        ),
    ];
    for (index, (icon, value, note)) in detail_values.into_iter().enumerate() {
        if index > 0 {
            detail_lines = detail_lines.child(div().h(px(1.)).ml(px(44.)).bg(palette.hairline));
        }
        let compact_row = amie::detail_value_row(palette, icon, value, Some(note));
        detail_lines = detail_lines.child(div().min_h(px(28.)).py(px(1.)).child(compact_row));
    }
    let info_card = amie::paper_card(palette, div().px(px(12.)).py(px(5.)).child(detail_lines));

    // 迷你月历：14 天真实日期序列，今天珊瑚描边写今日真实落后读数。
    let mini_card = amie::paper_card(
        palette,
        div()
            .px(px(12.))
            .pt(px(9.))
            .pb(px(9.))
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_size(theme::font(12.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(palette.ink)
                            .child("14 天日期锚点"),
                    )
                    .child(
                        div()
                            .text_size(theme::font(10.5))
                            .text_color(palette.ink2)
                            .child("珊瑚格写今日读数"),
                    ),
            )
            .child(amie::mini_calendar_strip(palette, behind))
            .child(
                div()
                    .text_size(theme::font(10.5))
                    .line_height(relative(1.3))
                    .text_color(palette.ink2)
                    .child(format!(
                        "今天 {} 月 {} 日（{}）· 珊瑚格写今日落后 {behind}",
                        u8::from(amie::today_local().month()),
                        amie::today_local().day(),
                        amie::weekday_cn(amie::today_local())
                    )),
            ),
    );

    // 备注：为什么与这是什么，简洁完整可读（Why 不进时间块本身，只进检查器备注）。
    let why_text = if let Some(detail) = status_detail {
        detail.to_string()
    } else {
        match status_kind {
            StatusKind::Behind => format!("落后上游 {behind} 个提交，可同步到上游默认分支。"),
            StatusKind::Ahead => format!("领先上游 {ahead} 个提交，本地有新改动。"),
            StatusKind::Latest | StatusKind::Synced => "已与上游默认分支保持同步。".to_owned(),
            StatusKind::Problem => "上游状态异常，检查仓库权限或分支设置。".to_owned(),
            _ => "尚未检查与上游的差异。".to_owned(),
        }
    };
    let notes_card = amie::paper_card(
        palette,
        div()
            .px(px(12.))
            .py(px(10.))
            .flex()
            .flex_col()
            .gap(px(5.))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(
                        div()
                            .text_size(theme::font(11.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(palette.ink)
                            .child("为什么"),
                    )
                    .child(
                        div()
                            .text_size(theme::font(12.))
                            .line_height(relative(1.45))
                            .text_color(palette.ink2)
                            .child(why_text),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(
                        div()
                            .text_size(theme::font(11.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(palette.ink)
                            .child("这是什么"),
                    )
                    .child(
                        div()
                            .text_size(theme::font(12.))
                            .line_height(relative(1.45))
                            .text_color(palette.ink2)
                            .child(if row.description.is_empty() {
                                format!(
                                    "{}/{} · 默认分支 {}",
                                    row.owner, row.name, row.default_branch
                                )
                            } else {
                                row.description.to_string()
                            }),
                    ),
            ),
    );

    let body = div()
        .flex_1()
        .min_h_0()
        .overflow_y_scrollbar()
        .flex()
        .flex_col()
        .gap(px(8.))
        .child(head_card)
        .child(info_card)
        .child(mini_card)
        .child(notes_card);

    // 底部胶囊按钮：页头已有唯一墨实心主按钮，这里统一白底胶囊保持「一屏一团墨」。
    let upstream_button = upstream_url.map(|url| {
        div()
            .id(SharedString::from(format!("amie-upstream-open-{id}")))
            .size(px(34.))
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .rounded_full()
            .border_1()
            .border_color(palette.hairline)
            .bg(palette.surface1)
            .cursor_pointer()
            .hover(move |style| style.bg(palette.hover))
            .tooltip(widgets::text_tooltip("在浏览器中打开上游仓库"))
            .on_click(cx.listener(move |this, _, _, cx| this.open_url(&url, cx)))
            .child(
                Icon::new(IconName::ArrowUpRight)
                    .size(px(14.))
                    .text_color(palette.ink),
            )
    });
    let buttons = div()
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(8.))
        .pt(px(6.))
        .child(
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
        )
        .child(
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
            .on_click(cx.listener(move |this, _, _, cx| this.check_single(id, cx))),
        )
        .child(
            widgets::icon_text_button(
                "details-sync",
                "details-sync",
                IconName::GitFork,
                "同步",
                palette,
                widgets::Tone::Secondary,
                busy_sync,
            )
            .disabled(actions_disabled)
            .on_click(cx.listener(move |this, _, _, cx| this.sync_single(id, cx))),
        );
    let buttons = buttons.children(upstream_button);

    div()
        .relative()
        .size_full()
        .flex()
        .flex_col()
        .child(details_splitter(palette, app.details_drag.is_some(), cx))
        .child(top_bar)
        .child(body)
        // 固定底栏上方 28pt 纸白渐隐，不把正文硬切一半。
        .child(
            div()
                .flex_shrink_0()
                .h(px(28.))
                .w_full()
                .bg(linear_gradient(
                    180.,
                    linear_color_stop(palette.canvas.opacity(0.0), 0.0),
                    linear_color_stop(palette.canvas.opacity(1.0), 1.0),
                )),
        )
        .child(buttons)
        .into_any_element()
}

fn details_splitter(
    palette: &Palette,
    dragging: bool,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let grip = div()
        .absolute()
        .top(relative(0.5))
        .mt(px(-16.))
        .left(px(6.))
        .w(px(3.))
        .h(px(32.))
        .rounded_full()
        .bg(if dragging { palette.ink } else { palette.ink2 })
        .when(!dragging, |grip| {
            grip.opacity(0.)
                .group_hover("details-splitter", |style| style.opacity(0.6))
        });
    div()
        .id("details-splitter")
        .group("details-splitter")
        .absolute()
        .top_0()
        .bottom_0()
        .left(px(-12.))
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

// ===========================================================================
// 令牌页（ask）：眉标/大问句/副标题 + 表单卡 + 撕页日历纸（唯一一次）+ 议程列表 + 建议
// ===========================================================================

pub fn tokens_page(
    app: &ForkSyncApp,
    palette: &Palette,
    window: &mut Window,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let editing = app.editing_token.is_some();
    let count = app.vault.tokens.len();
    let (name_empty, name_focused, token_empty, token_focused) = {
        let name = app.token_name_input.read(cx);
        let token = app.token_value_input.read(cx);
        (
            name.value().trim().is_empty(),
            name.focus_handle(cx).is_focused(window),
            token.value().trim().is_empty(),
            token.focus_handle(cx).is_focused(window),
        )
    };
    let field_label = |text: &'static str| {
        div()
            .text_size(theme::font(12.))
            .font_weight(FontWeight::MEDIUM)
            .line_height(relative(1.2))
            .text_color(palette.ink2)
            .child(text)
    };
    let save_label = if editing {
        "保存修改"
    } else {
        "保存令牌"
    };

    // 建议行：3pt 彩色竖条（不用描边小方块），首条高亮带自绘 return 键帽。
    let suggestions = [
        (
            "先填名称，再粘贴 Token",
            "点击此行聚焦名称输入框；填好后点右侧主按钮保存",
            0usize,
        ),
        (
            "最小权限",
            "只授予 repo、workflow 权限的 fine-grained 或 classic token",
            3usize,
        ),
        (
            "只留本机",
            "DPAPI 密文保存在本机 tokens.dat，不上传第三方",
            4usize,
        ),
    ];
    let mut suggestion_col = div().flex().flex_col().gap(px(6.));
    for (index, (title, desc, slot)) in suggestions.into_iter().enumerate() {
        let p = amie::pastel(palette, slot);
        let highlighted = index == 0;
        let mut item = div()
            .id(SharedString::from(format!("amie-suggestion-{index}")))
            .relative()
            .rounded(px(10.))
            .px(px(12.))
            .py(px(7.))
            .pl(px(16.))
            .flex()
            .items_center()
            .gap(px(10.))
            .child(
                div()
                    .absolute()
                    .left(px(7.))
                    .top(px(9.))
                    .bottom(px(9.))
                    .w(px(3.))
                    .rounded_full()
                    .bg(p.edge),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(1.))
                    .child(
                        div()
                            .text_size(theme::font(12.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(if highlighted { p.ink } else { palette.ink })
                            .child(title),
                    )
                    .child(
                        div()
                            .text_size(theme::font(11.))
                            .line_height(relative(1.3))
                            .text_color(if highlighted {
                                p.soft_ink
                            } else {
                                palette.ink2
                            })
                            .child(desc),
                    ),
            );
        if highlighted {
            item = item
                .bg(p.fill)
                .cursor_pointer()
                .on_click(cx.listener(|this, _, window, cx| {
                    this.token_name_input
                        .update(cx, |state, cx| state.focus(window, cx));
                }));
            item = item.child(amie::return_keycap(palette));
        }
        suggestion_col = suggestion_col.child(item);
    }

    // 底部指令面板卡：输入与保存在上，三条建议在下（与 ask 规范同构）。
    let command_card = amie::paper_card(
        palette,
        div()
            .p(px(16.))
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_size(theme::font(17.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(palette.ink)
                            .child(if editing {
                                "编辑这枚令牌"
                            } else {
                                "添一枚新令牌"
                            }),
                    )
                    .child(amie::keycap(palette, "DPAPI")),
            )
            .child(
                div()
                    .flex()
                    .items_end()
                    .gap(px(12.))
                    .child(
                        div()
                            .w(px(190.))
                            .flex_shrink_0()
                            .flex()
                            .flex_col()
                            .gap(px(5.))
                            .child(field_label("名称"))
                            .child(
                                widgets::input_face(
                                    "token-name-field",
                                    palette,
                                    name_focused,
                                    !name_empty,
                                    name_empty.then_some(("名称", px(14.), px(14.))),
                                    Input::new(&app.token_name_input)
                                        .appearance(false)
                                        .cleanable(true)
                                        .h_full()
                                        .pl(px(14.))
                                        .text_size(theme::font(13.))
                                        .aria_label("名称"),
                                )
                                .w_full(),
                            ),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .flex()
                            .flex_col()
                            .gap(px(5.))
                            .child(field_label("Token"))
                            .child(
                                widgets::input_face(
                                    "token-value-field",
                                    palette,
                                    token_focused,
                                    !token_empty,
                                    token_empty.then_some(("ghp_…", px(14.), px(34.))),
                                    Input::new(&app.token_value_input)
                                        .appearance(false)
                                        .mask_toggle()
                                        .cleanable(true)
                                        .h_full()
                                        .pl(px(14.))
                                        .text_size(theme::font(13.))
                                        .aria_label("Token"),
                                )
                                .w_full(),
                            ),
                    )
                    .when(editing, |this| {
                        this.child(
                            widgets::button("cancel-token-edit", palette, widgets::Tone::Secondary)
                                .child("取消")
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.cancel_edit_token(window, cx)
                                })),
                        )
                    })
                    // 令牌页唯一一团墨实心主按钮。
                    .child(
                        widgets::button("save-token", palette, widgets::Tone::Primary)
                            .child(save_label)
                            .on_click(
                                cx.listener(|this, _, window, cx| this.save_token(window, cx)),
                            ),
                    ),
            )
            .child(div().h(px(1.)).my(px(2.)).bg(palette.hairline))
            .child(suggestion_col),
    );

    let list_card = amie::paper_card(
        palette,
        div()
            .overflow_hidden()
            .flex()
            .flex_col()
            .child(
                div()
                    .px(px(16.))
                    .pt(px(12.))
                    .pb(px(8.))
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_size(theme::font(14.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(palette.ink)
                            .child("已保存的令牌"),
                    )
                    .child(
                        amie::tabular(div())
                            .text_size(theme::font(12.))
                            .text_color(palette.ink2)
                            .child(format!("共 {count} 枚")),
                    ),
            )
            .when(count == 0, |this| {
                this.child(div().h(px(150.)).child(widgets::empty_state(
                    palette,
                    IconName::KeyRound,
                    "还没有保存任何令牌",
                    "在上方表单添加一个 Token，开始加载仓库日程。",
                    None,
                )))
            })
            .children(
                app.vault
                    .tokens
                    .iter()
                    .enumerate()
                    .map(|(index, token)| token_agenda_row(app, palette, index, token, cx)),
            )
            .child(div().h(px(4.))),
    );

    let shortcut_strip = div()
        .px(px(14.))
        .py(px(8.))
        .flex()
        .items_center()
        .gap(px(14.))
        .text_size(theme::font(11.))
        .text_color(palette.ink2)
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(5.))
                .child(amie::keycap(palette, "Ctrl 2"))
                .child("回到令牌页"),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(5.))
                .child(amie::keycap(palette, "Ctrl F"))
                .child("搜索仓库"),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(5.))
                .child(amie::keycap(palette, "Ctrl B"))
                .child("收起 / 展开侧栏"),
        )
        .child(div().flex_1())
        .child(
            div()
                .text_size(theme::font(11.))
                .text_color(palette.ink2)
                .child("所有令牌请求仅发往 api.github.com"),
        );

    let left_col = div()
        .flex_1()
        .min_w(px(0.))
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(command_card)
        .child(list_card)
        .child(shortcut_strip);

    let today = amie::today_local();
    let toy_card = amie::paper_card(
        palette,
        div()
            .p(px(12.))
            .flex()
            .flex_col()
            .items_center()
            .gap(px(2.))
            .child(
                div()
                    .w_full()
                    .flex()
                    .items_center()
                    .justify_between()
                    .pb(px(2.))
                    .child(amie::eyebrow(palette, "今天 · 撕一页"))
                    .child(
                        Icon::new(IconName::Calendar)
                            .size(px(14.))
                            .text_color(palette.ink2),
                    ),
            )
            .child(amie::tear_off_calendar(palette, count))
            .child(
                div()
                    .pb(px(2.))
                    .flex()
                    .flex_col()
                    .items_center()
                    .text_size(theme::font(12.))
                    .line_height(relative(1.4))
                    .text_color(palette.ink2)
                    .child(format!(
                        "{} 月 {} 日（{}）",
                        u8::from(today.month()),
                        today.day(),
                        amie::weekday_cn(today)
                    ))
                    .child(format!(
                        "{} 枚令牌照看 {} 个仓库日程",
                        count,
                        app.metrics().repos
                    )),
            ),
    );

    // 真实存储信息卡：直接读取 gfs_settings::config_dir()，不写假路径。
    let vault_dir = gfs_settings::config_dir();
    let vault_path = vault_dir.join("tokens.dat").display().to_string();
    let active_label = app.active_token_name().unwrap_or("未选择").to_owned();
    let storage_card = amie::paper_card(
        palette,
        div()
            .p(px(14.))
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(amie::eyebrow(palette, "本机存放"))
            .child(storage_kv(
                palette,
                IconName::LockKeyhole,
                "加密方式",
                "Windows DPAPI".to_owned(),
            ))
            .child(storage_kv(
                palette,
                IconName::KeyRound,
                "当前启用",
                active_label,
            ))
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap(px(10.))
                    .child(
                        div()
                            .w(px(44.))
                            .flex_shrink_0()
                            .flex()
                            .justify_center()
                            .child(
                                Icon::new(IconName::FileCode)
                                    .size(px(15.))
                                    .text_color(palette.ink2),
                            ),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap(px(2.))
                            .child(
                                div()
                                    .text_size(theme::font(11.5))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(palette.ink)
                                    .child("密文文件"),
                            )
                            .child(
                                div()
                                    .text_size(theme::font(10.5))
                                    .line_height(relative(1.35))
                                    .text_color(palette.ink2)
                                    .child(vault_path),
                            ),
                    ),
            ),
    );

    let right_col = div()
        .w(px(276.))
        .flex_shrink_0()
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(toy_card)
        .child(storage_card);

    div()
        .size_full()
        .min_h_0()
        .flex()
        .flex_col()
        .px(px(24.))
        .pt(px(10.))
        .pb(px(12.))
        .child(amie::page_header(
            palette,
            &amie::today_eyebrow(),
            "哪把钥匙今天开门？",
            Some(count),
            "令牌像日历本一样切换；保存一枚，就能读取并同步你的 Fork 日程。",
            div(),
        ))
        .child(
            div()
                .flex_1()
                .min_h_0()
                .overflow_y_scrollbar()
                .pr(px(2.))
                .child(
                    div()
                        .flex()
                        .items_start()
                        .gap(px(18.))
                        .child(left_col)
                        .child(right_col),
                ),
        )
        .into_any_element()
}

fn storage_kv(palette: &Palette, icon: IconName, key: &str, value: String) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(10.))
        .child(
            div()
                .w(px(44.))
                .flex_shrink_0()
                .flex()
                .justify_center()
                .child(Icon::new(icon).size(px(15.)).text_color(palette.ink2)),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .items_baseline()
                .justify_between()
                .gap(px(8.))
                .child(
                    div()
                        .flex_shrink_0()
                        .text_size(theme::font(11.5))
                        .text_color(palette.ink2)
                        .child(key.to_owned()),
                )
                .child(
                    div()
                        .min_w_0()
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .text_size(theme::font(11.5))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(palette.ink)
                        .child(value),
                ),
        )
}

fn token_agenda_row(
    app: &ForkSyncApp,
    palette: &Palette,
    index: usize,
    token: &gfs_vault::TokenEntry,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let p = amie::pastel(palette, index);
    let active = app.vault.active_id.as_deref() == Some(token.id.as_str());
    let revealed = app.revealed_token.as_deref() == Some(token.id.as_str());
    let shown = if revealed {
        token.value.clone()
    } else {
        format::mask_token(&token.value)
    };
    let id = token.id.clone();
    let id_edit = token.id.clone();
    let id_delete = token.id.clone();
    let id_reveal = token.id.clone();

    let row = div()
        .relative()
        .min_h(px(50.))
        .mx(px(8.))
        .mb(px(2.))
        .pl(px(14.))
        .pr(px(10.))
        .py(px(7.))
        .rounded(px(10.))
        .flex()
        .items_center()
        .gap(px(10.))
        .when(active, |this| this.bg(p.fill))
        .when(!active, |this| {
            this.hover(move |style| style.bg(palette.amie.map_or(palette.hover, |s| s.icon_bg)))
        })
        // 3pt 彩竖边（事件标记语言，不用描边小方块）。
        .when(active, |this| {
            this.child(
                div()
                    .absolute()
                    .left_0()
                    .top(px(11.))
                    .bottom(px(11.))
                    .w(px(3.))
                    .rounded_r(px(2.))
                    .bg(p.edge),
            )
        })
        .when(!active, |this| {
            this.child(
                div()
                    .absolute()
                    .left_0()
                    .top(px(14.))
                    .bottom(px(14.))
                    .w(px(3.))
                    .rounded_r(px(2.))
                    .bg(p.edge.opacity(0.7)),
            )
        })
        .child(
            Icon::new(IconName::KeyRound)
                .size(px(18.))
                .text_color(if active { p.ink } else { palette.ink2 }),
        )
        .child(
            div()
                .w(px(128.))
                .flex_shrink_0()
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .text_size(theme::font(13.5))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(if active { p.ink } else { palette.ink })
                .child(token.name.clone()),
        )
        .child(
            div()
                .min_w_0()
                .flex_1()
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .text_size(theme::font(12.))
                .text_color(if active { p.soft_ink } else { palette.ink2 })
                .child(shown),
        )
        .when(active, |this| {
            this.child(
                div()
                    .h(px(22.))
                    .px(px(9.))
                    .flex()
                    .items_center()
                    .rounded_full()
                    .bg(p.tile_bg)
                    .text_size(theme::font(11.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.ink)
                    .child("当前"),
            )
        })
        .when(!active, |this| {
            this.child(
                widgets::button(
                    SharedString::from(format!("use-{id}")),
                    palette,
                    widgets::Tone::Secondary,
                )
                .child("设为当前")
                .on_click(cx.listener(move |this, _, _, cx| this.activate_token(&id, cx))),
            )
        })
        .child(
            widgets::button(
                SharedString::from(format!("reveal-{id_reveal}")),
                palette,
                widgets::Tone::Ghost,
            )
            .child(if revealed { "隐藏" } else { "显示" })
            .on_click(cx.listener(move |this, _, _, cx| {
                this.toggle_revealed_token(&id_reveal, cx);
            })),
        )
        .child(
            widgets::button(
                SharedString::from(format!("edit-{id_edit}")),
                palette,
                widgets::Tone::Ghost,
            )
            .child("编辑")
            .on_click(
                cx.listener(move |this, _, window, cx| this.edit_token(&id_edit, window, cx)),
            ),
        )
        .child(
            widgets::button(
                SharedString::from(format!("delete-{id_delete}")),
                palette,
                widgets::Tone::Ghost,
            )
            .child("删除")
            .on_click(cx.listener(move |this, _, _, cx| this.open_delete_token(&id_delete, cx))),
        );

    row.into_any_element()
}

// ===========================================================================
// 设置页（me）：色环头像 + 本机凭据唯一墨胶囊 + 分组设置卡 + 关于卡 + 刻度页脚
// ===========================================================================

pub fn settings_page(
    app: &ForkSyncApp,
    palette: &Palette,
    window: &mut Window,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let version = env!("CARGO_PKG_VERSION");
    let token_name = app.active_token_name().unwrap_or("未选择 Token");
    let icon_bg = palette.amie.map_or(palette.surface2, |s| s.icon_bg);

    let setting_row =
        |icon: IconName, title: &'static str, hint: &'static str, control: AnyElement| {
            div()
                .h(px(60.))
                .w_full()
                .px(px(16.))
                .flex()
                .items_center()
                .gap(px(12.))
                .child(
                    div()
                        .size(px(28.))
                        .flex_shrink_0()
                        .rounded(px(8.))
                        .bg(icon_bg)
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(Icon::new(icon).size(px(14.)).text_color(palette.ink2)),
                )
                .child(
                    div()
                        .min_w_0()
                        .flex_1()
                        .flex()
                        .flex_col()
                        .gap(px(2.))
                        .child(
                            div()
                                .text_size(theme::font(13.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .line_height(relative(1.2))
                                .text_color(palette.ink)
                                .child(title),
                        )
                        .child(
                            div()
                                .text_size(theme::font(11.5))
                                .line_height(relative(1.3))
                                .text_color(palette.ink2)
                                .child(hint),
                        ),
                )
                .child(div().flex_shrink_0().child(control))
        };

    let row_sep = || div().h(px(1.)).ml(px(56.)).bg(palette.hairline);

    let preferences = amie::paper_card(
        palette,
        div()
            .overflow_hidden()
            .flex()
            .flex_col()
            .child(setting_row(
                IconName::Contrast,
                "皮肤",
                "切换整套色彩、圆角与图形语言",
                settings_page::skin_choices(app, palette, window, cx),
            ))
            .child(row_sep())
            .child(setting_row(
                IconName::Monitor,
                "外观",
                "跟随系统或固定亮 / 暗主题",
                settings_page::theme_choices(app, palette, window, cx),
            ))
            .child(row_sep())
            .child(setting_row(
                IconName::ALargeSmall,
                "字号缩放",
                "调整整个界面的字号与布局比例",
                settings_page::scale_choices(app, palette, window, cx),
            ))
            .child(row_sep())
            .child(setting_row(
                IconName::RefreshCw,
                "并发数",
                "检查与同步时同时请求的仓库数量",
                settings_page::concurrency_choices(app, palette, cx),
            ))
            .child(row_sep())
            .child(setting_row(
                IconName::Globe,
                "外部链接",
                "仓库地址、主页与文档用哪个浏览器打开",
                settings_page::browser_choice(app, palette, cx),
            )),
    );

    let credential = amie::paper_card(
        palette,
        div()
            .px(px(16.))
            .py(px(14.))
            .flex()
            .items_center()
            .gap(px(12.))
            .child(
                div()
                    .size(px(40.))
                    .flex_shrink_0()
                    .rounded(px(11.))
                    .bg(icon_bg)
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        Icon::new(IconName::ShieldCheck)
                            .size(px(19.))
                            .text_color(palette.ink),
                    ),
            )
            .child(
                div()
                    .min_w_0()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(
                        div()
                            .text_size(theme::font(14.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(palette.ink)
                            .child("本机凭据"),
                    )
                    .child(
                        div()
                            .min_w_0()
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_ellipsis()
                            .text_size(theme::font(12.5))
                            .text_color(palette.ink2)
                            .child(token_name.to_owned()),
                    )
                    .child(
                        div()
                            .text_size(theme::font(11.))
                            .text_color(palette.ink2)
                            .child("Windows DPAPI 加密 · 只保存在这台电脑"),
                    ),
            )
            // me 屏：登录 / 凭据胶囊是本屏唯一一团墨。
            .child(
                widgets::button("settings-go-tokens", palette, widgets::Tone::Primary)
                    .child("管理令牌")
                    .on_click(cx.listener(|this, _, _, cx| this.set_page(Page::Tokens, cx))),
            ),
    );

    let about = amie::paper_card(
        palette,
        div()
            .px(px(16.))
            .py(px(13.))
            .flex()
            .items_center()
            .gap(px(12.))
            .child(
                div()
                    .size(px(36.))
                    .flex_shrink_0()
                    .rounded(px(10.))
                    .bg(icon_bg)
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        Icon::new(IconName::GitFork)
                            .size(px(17.))
                            .text_color(palette.ink),
                    ),
            )
            .child(
                div()
                    .min_w_0()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(
                        div()
                            .text_size(theme::font(13.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(palette.ink)
                            .child(format!("GitHub Fork 同步 {version}")),
                    )
                    .child(
                        div()
                            .text_size(theme::font(11.5))
                            .text_color(palette.ink2)
                            .child("Rust + GPUI Kit · Windows 原生单文件应用"),
                    ),
            )
            .child(
                widgets::button("open-docs", palette, widgets::Tone::Secondary)
                    .child("GitHub API 文档")
                    .on_click(cx.listener(|this, _, _, cx| this.open_url(DOCS_URL, cx))),
            ),
    );

    let footer = div()
        .pt(px(4.))
        .flex()
        .flex_col()
        .gap(px(8.))
        .child(ruler_ticks(palette))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .text_size(theme::font(11.))
                .text_color(palette.ink2)
                .child("4pt 网格 · 纸白 99% / 事件粉彩 ≤30% · 数字使用 tabular 等宽数字")
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(5.))
                        .child(amie::keycap(palette, "Ctrl"))
                        .child(amie::keycap(palette, "1 / 2 / 3"))
                        .child(
                            div()
                                .ml(px(3.))
                                .text_size(theme::font(11.))
                                .child("切换页面"),
                        ),
                ),
        );

    div()
        .size_full()
        .min_h_0()
        .flex()
        .flex_col()
        .items_center()
        .px(px(24.))
        .pt(px(14.))
        .pb(px(12.))
        .child(
            div()
                .w_full()
                .max_w(px(820.))
                .flex_1()
                .min_h_0()
                .flex()
                .flex_col()
                .child(
                    div()
                        .w_full()
                        .flex_1()
                        .min_h_0()
                        .overflow_y_scrollbar()
                        .child(
                            div()
                                .w_full()
                                .min_h_full()
                                .flex()
                                .flex_col()
                                .gap(px(14.))
                                // 顶部色环头像 + 标题区（像 me 屏的个人头）。
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap(px(14.))
                                        .pb(px(2.))
                                        .child(amie::color_ring_avatar(palette, "仓", 62.))
                                        .child(
                                            div()
                                                .flex_1()
                                                .flex()
                                                .flex_col()
                                                .gap(px(3.))
                                                .child(amie::eyebrow(palette, amie::today_eyebrow()))
                                                .child(
                                                    div()
                                                        .font_family(theme::display())
                                                        .text_size(theme::font(28.))
                                                        .font_weight(FontWeight::BOLD)
                                                        .line_height(relative(1.12))
                                                        .text_color(palette.ink)
                                                        .child("你的同步日程设置"),
                                                )
                                                .child(
                                                    div()
                                                        .text_size(theme::font(13.))
                                                        .text_color(palette.ink2)
                                                        .child("偏好即时生效并保存在本机；色彩只长在日程事件上。"),
                                                ),
                                        ),
                                )
                                .child(credential)
                                .child(preferences)
                                .child(about)
                                .child(div().flex_1().min_h(px(8.)))
                                .child(footer),
                        ),
                ),
        )
        .into_any_element()
}

fn ruler_ticks(palette: &Palette) -> AnyElement {
    let minor = palette.hairline_strong.opacity(0.7);
    let major = palette.ink2.opacity(0.65);
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let left = f32::from(bounds.left());
            let width = f32::from(bounds.size.width);
            let top = f32::from(bounds.top());
            let height = f32::from(bounds.size.height);
            // 60 格精细刻度尺：呼应日历时间轴精度，全用中性墨灰。
            for index in 0..60 {
                let x = left + width * index as f32 / 59.;
                let long = index % 10 == 0;
                let h = if long { height } else { height * 0.5 };
                let mut b = PathBuilder::stroke(px(1.));
                b.move_to(point(px(x), px(top + height - h)));
                b.line_to(point(px(x), px(top + height)));
                if let Ok(path) = b.build() {
                    window.paint_path(path, if long { major } else { minor });
                }
            }
        },
    )
    .w_full()
    .h(px(12.))
    .into_any_element()
}
