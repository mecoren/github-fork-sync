use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use gfs_settings::Page;

use crate::{
    app::{ForkSyncApp, page_icon, page_label},
    theme::{self, Palette},
    ui::{icon_motion, widgets},
};

const PAGES: [Page; 3] = [Page::Repos, Page::Tokens, Page::Settings];
/// 侧栏条目：32px 行高、2px 间距、6px 圆角。
const ITEM_HEIGHT: f32 = 32.;
const ITEM_GAP: f32 = 2.;
/// 侧栏底部 Token 入口高度。
const FOOTER_HEIGHT: f32 = 34.;

pub fn render(
    app: &ForkSyncApp,
    _window: &mut Window,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let palette = Palette::current(cx);
    if palette.amie.is_some() {
        return crate::ui::amie_pages::nav(app, &palette, cx);
    }
    if palette.procreate.is_some() {
        return crate::ui::procreate_shell::nav(app, &palette, cx);
    }
    if palette.tailscale.is_some() {
        return crate::ui::tailscale_shell::nav(app, &palette, cx);
    }
    if palette.playstation.is_some() {
        return crate::ui::playstation_shell::nav(app, &palette, cx);
    }
    if palette.playdate.is_some() {
        return playdate_nav(app, &palette, cx);
    }
    if palette.ikea.is_some() {
        return ikea_nav(app, &palette, cx);
    }
    if palette.monzo.is_some() {
        return monzo_nav(app, &palette, cx);
    }
    if palette.remarkable.is_some() {
        return remarkable_nav(app, &palette, cx);
    }
    if palette.nomos.is_some() {
        return nomos_nav(app, &palette, cx);
    }
    if palette.glass_effect {
        return apple_nav(app, &palette, cx);
    }
    if palette.figma.is_some() {
        return figma_nav(app, &palette, cx);
    }
    if palette.framework.is_some() {
        return framework_nav(app, &palette, cx);
    }
    if palette.feishu.is_some() {
        return feishu_nav(app, &palette, cx);
    }
    if palette.teenage.is_some() {
        return teenage_nav(app, &palette, cx);
    }
    let width = if app.nav_expanded {
        theme::NAV_WIDTH
    } else {
        theme::NAV_RAIL
    };
    div()
        .w(px(width))
        .h_full()
        .flex_shrink_0()
        .flex()
        .flex_col()
        .gap(px(ITEM_GAP))
        .px(px(8.))
        .pt(px(4.))
        .pb(px(8.))
        .child(nav_header(app, &palette, cx))
        .children(PAGES.iter().map(|&page| nav_item(app, &palette, page, cx)))
        .child(div().flex_1())
        .child(token_footer(app, &palette, cx))
        .into_any_element()
}

/// 侧栏顶部：展开时是一行「工作区」小标题与折叠按钮；收起时只留折叠按钮。
fn nav_header(app: &ForkSyncApp, palette: &Palette, cx: &mut Context<ForkSyncApp>) -> AnyElement {
    let expanded = app.nav_expanded;
    let toggle = {
        div()
            .id("nav-toggle")
            .relative()
            .size(px(24.))
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(palette.shape.control_radius))
            .cursor_pointer()
            .text_color(palette.ink3)
            .hover(move |style| style.bg(palette.hover).text_color(palette.ink2))
            .active(move |style| style.bg(palette.press))
            .tooltip(widgets::text_tooltip(if expanded {
                "收起导航"
            } else {
                "展开导航"
            }))
            .on_click(cx.listener(|this, _, window, cx| this.toggle_nav(window, cx)))
            .child(
                div()
                    .relative()
                    .flex_shrink_0()
                    .child(icon_motion::moving_icon(
                        "nav-toggle",
                        IconName::Menu,
                        None,
                        Some(px(14.)),
                    )),
            )
            .child(icon_motion::icon_probe("nav-toggle"))
    };
    if expanded {
        div()
            .h(px(28.))
            .mb(px(2.))
            .w_full()
            .flex()
            .items_center()
            .justify_between()
            .pl(px(8.))
            .pr(px(4.))
            .child(
                div()
                    .text_size(theme::font(11.5))
                    .font_weight(theme::LABEL_WEIGHT)
                    .text_color(palette.ink3)
                    .child("工作区"),
            )
            .child(toggle)
            .into_any_element()
    } else {
        div()
            .h(px(28.))
            .mb(px(2.))
            .w_full()
            .flex()
            .items_center()
            .justify_center()
            .child(toggle)
            .into_any_element()
    }
}

fn nav_item(
    app: &ForkSyncApp,
    palette: &Palette,
    page: Page,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let selected = app.page == page;
    let expanded = app.nav_expanded;
    let flat = palette.shape.flat;
    let control = SharedString::from(format!("nav-{}", page_label(page)));
    let foreground = if selected {
        if flat { palette.on_action } else { palette.ink }
    } else {
        palette.ink2
    };
    let selected_bg = if flat {
        palette.action
    } else {
        palette.surface2
    };
    let selected_border = if flat {
        palette.action
    } else {
        palette.hairline
    };
    let clear = palette.canvas.opacity(0.);
    div()
        .id(control.clone())
        .relative()
        .h(px(ITEM_HEIGHT))
        .w_full()
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(9.))
        .rounded(px(palette.shape.control_radius))
        .border_1()
        .border_color(if selected { selected_border } else { clear })
        .cursor_pointer()
        .text_color(foreground)
        .when(expanded, |this| this.px(px(8.)))
        .when(!expanded, |this| this.justify_center().px(px(0.)))
        .when(selected, |this| this.bg(selected_bg))
        .when(!selected, |this| {
            this.hover(move |style| style.bg(palette.hover).text_color(palette.ink))
        })
        .active(move |style| style.bg(palette.press))
        .on_click(cx.listener(move |this, _, _, cx| this.set_page(page, cx)))
        .child(
            div()
                .relative()
                .flex_shrink_0()
                .child(icon_motion::moving_icon(
                    &control,
                    page_icon(page),
                    Some(foreground),
                    Some(px(15.)),
                )),
        )
        .when(expanded, |this| {
            this.child(
                div()
                    .whitespace_nowrap()
                    .text_size(theme::font(13.))
                    .font_weight(theme::LABEL_WEIGHT)
                    .child(page_label(page)),
            )
        })
        .child(icon_motion::icon_probe(&control))
        .into_any_element()
}

/// Figma 皮肤侧栏：白底 + 右缘发丝线；顶部 `PAGES` 等宽小字；导航项 36px 高、
/// 8px 圆角，选中为 `select-tint` 底 + 蓝色图标 + 左侧 3×16 蓝色指示条；
/// 底部 Token 入口为 20px 产品图标块 + 名称 + 下拉箭头。
fn figma_nav(app: &ForkSyncApp, palette: &Palette, cx: &mut Context<ForkSyncApp>) -> AnyElement {
    let width = if app.nav_expanded {
        theme::NAV_WIDTH
    } else {
        theme::NAV_RAIL
    };
    div()
        .w(px(width))
        .h_full()
        .flex_shrink_0()
        .flex()
        .flex_col()
        .gap(px(4.))
        .px(px(6.))
        .py(px(8.))
        .bg(palette.canvas)
        .border_r_1()
        .border_color(palette.hairline)
        .child(figma_nav_header(app, palette, cx))
        .children(
            PAGES
                .iter()
                .map(|&page| figma_nav_item(app, palette, page, cx)),
        )
        .child(div().flex_1())
        .child(figma_token_footer(app, palette, cx))
        .into_any_element()
}

fn figma_nav_header(
    app: &ForkSyncApp,
    palette: &Palette,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let expanded = app.nav_expanded;
    let toggle = div()
        .id("nav-toggle")
        .relative()
        .size(px(24.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(4.))
        .cursor_pointer()
        .text_color(palette.ink3)
        .hover(move |style| style.bg(palette.hover).text_color(palette.ink2))
        .active(move |style| style.bg(palette.press))
        .tooltip(widgets::text_tooltip(if expanded {
            "收起导航"
        } else {
            "展开导航"
        }))
        .on_click(cx.listener(|this, _, window, cx| this.toggle_nav(window, cx)))
        .child(
            div()
                .relative()
                .flex_shrink_0()
                .child(icon_motion::moving_icon(
                    "nav-toggle",
                    IconName::Menu,
                    None,
                    Some(px(14.)),
                )),
        )
        .child(icon_motion::icon_probe("nav-toggle"));
    if expanded {
        div()
            .h(px(28.))
            .w_full()
            .flex()
            .items_center()
            .justify_between()
            .pl(px(10.))
            .pr(px(2.))
            .child(
                div()
                    .font_family(theme::mono())
                    .text_size(theme::font(11.))
                    .line_height(relative(1.3))
                    .text_color(palette.ink3)
                    .child("PAGES"),
            )
            .child(toggle)
            .into_any_element()
    } else {
        div()
            .h(px(28.))
            .w_full()
            .flex()
            .items_center()
            .justify_center()
            .child(toggle)
            .into_any_element()
    }
}

fn figma_nav_item(
    app: &ForkSyncApp,
    palette: &Palette,
    page: Page,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let selected = app.page == page;
    let expanded = app.nav_expanded;
    let control = SharedString::from(format!("nav-{}", page_label(page)));
    let foreground = if selected { palette.ink } else { palette.ink2 };
    let icon_color = if selected {
        palette.accent
    } else {
        palette.ink2
    };
    div()
        .id(control.clone())
        .relative()
        .h(px(36.))
        .w_full()
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(10.))
        .rounded(px(palette.shape.segment_track_radius))
        .cursor_pointer()
        .text_color(foreground)
        .when(expanded, |this| this.px(px(10.)))
        .when(!expanded, |this| this.justify_center().px(px(0.)))
        .when(selected, |this| {
            this.bg(palette.components.nav_selected_bg).child(
                div()
                    .absolute()
                    .left_0()
                    .top(relative(0.5))
                    .mt(px(-8.))
                    .w(px(3.))
                    .h(px(16.))
                    .rounded(px(2.))
                    .bg(palette.accent),
            )
        })
        .when(!selected, |this| {
            this.hover(move |style| style.bg(palette.hover).text_color(palette.ink))
        })
        .active(move |style| style.bg(palette.press))
        .on_click(cx.listener(move |this, _, _, cx| this.set_page(page, cx)))
        .child(
            div()
                .relative()
                .flex_shrink_0()
                .child(icon_motion::moving_icon(
                    &control,
                    page_icon(page),
                    Some(icon_color),
                    Some(px(16.)),
                )),
        )
        .when(expanded, |this| {
            this.child(
                div()
                    .whitespace_nowrap()
                    .text_size(theme::font(13.))
                    .font_weight(if selected {
                        FontWeight::MEDIUM
                    } else {
                        theme::LABEL_WEIGHT
                    })
                    .child(page_label(page)),
            )
        })
        .child(icon_motion::icon_probe(&control))
        .into_any_element()
}

fn figma_token_footer(
    app: &ForkSyncApp,
    palette: &Palette,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let palette = *palette;
    let name = app.active_token_name().unwrap_or("未选择 Token");
    let expanded = app.nav_expanded;
    let empty = app.vault.tokens.is_empty();
    let has_token = app.active_token_name().is_some();
    div()
        .id("nav-token-footer")
        .h(px(36.))
        .w_full()
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(8.))
        .rounded(px(palette.shape.segment_track_radius))
        .cursor_pointer()
        .px(px(if expanded { 8. } else { 0. }))
        .when(!expanded, |this| this.justify_center())
        .text_color(palette.ink2)
        .hover(move |style| style.bg(palette.hover))
        .active(move |style| style.bg(palette.press))
        .on_click(cx.listener(|this, _, _, cx| {
            if this.vault.tokens.is_empty() {
                this.set_page(Page::Tokens, cx);
            } else {
                this.toggle_token_menu(cx);
            }
        }))
        .child(widgets::tile_icon(
            &palette,
            if has_token { 5 } else { 6 },
            IconName::KeyRound,
            20.,
        ))
        .when(expanded, |this| {
            this.child(
                div()
                    .min_w(px(0.))
                    .flex_1()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .text_size(theme::font(12.5))
                    .child(name.to_owned()),
            )
        })
        .when(expanded && !empty, |this| {
            this.child(
                div().flex_shrink_0().child(
                    Icon::new(IconName::ChevronDown)
                        .size(px(12.))
                        .text_color(palette.ink3),
                ),
            )
        })
        .into_any_element()
}

/// Figma Token 下拉：12px 圆角浮层、32px 行高，当前项 `select-tint` + 蓝色文字 + 左侧蓝条。
fn figma_token_menu(
    app: &ForkSyncApp,
    palette: &Palette,
    window: &mut Window,
    cx: &mut Context<ForkSyncApp>,
) -> Option<AnyElement> {
    const ROW: f32 = 32.;
    const INSET: f32 = 4.;
    const GAP: f32 = 6.;
    let palette = *palette;
    let figma = palette.figma.expect("figma token menu");
    let viewport = window.viewport_size();
    let height = app.vault.tokens.len() as f32 * ROW + INSET * 2.;
    let top = f32::from(viewport.height) - 8. - 36. - GAP - height;
    let width = if app.nav_expanded {
        theme::NAV_WIDTH
    } else {
        theme::NAV_RAIL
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
                .rounded(px(palette.shape.menu_item_radius))
                .whitespace_nowrap()
                .text_size(theme::font(13.))
                .text_color(if selected {
                    palette.accent
                } else {
                    palette.ink2
                })
                .when(selected, |this| {
                    this.bg(figma.select_tint).child(
                        div()
                            .absolute()
                            .left_0()
                            .top(px(8.))
                            .w(px(3.))
                            .h(px(16.))
                            .rounded(px(2.))
                            .bg(palette.accent),
                    )
                })
                .hover(move |style| style.bg(palette.hover).text_color(palette.ink))
                .active(move |style| style.bg(palette.press))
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
                            .size(px(14.))
                            .text_color(palette.accent),
                    )
                })
        })
        .collect::<Vec<_>>();
    let list = div()
        .id("token-menu")
        .absolute()
        .left(px(8.))
        .top(px(top))
        .min_w(px(width - 16.))
        .max_w(px(280.))
        .p(px(INSET))
        .flex()
        .flex_col()
        .border_1()
        .border_color(palette.hairline)
        .rounded(px(palette.shape.menu_radius))
        .bg(palette.components.menu_bg)
        .shadow(figma.float_shadow())
        .text_size(theme::font(13.))
        .text_color(palette.ink)
        .occlude()
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .children(rows);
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

/// Framework 皮肤侧栏：工程纸底 + 右缘发丝线；顶部 `PAGES` 等宽标注；导航项 36px 高、
/// 6px 槽位圆角，选中为 sheet 底 + ink 轮廓（已装槽位）+ 右侧等宽序号；底部 Token 入口为
/// sheet 槽位 + ok/mute 状态点。
fn framework_nav(
    app: &ForkSyncApp,
    palette: &Palette,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let width = if app.nav_expanded {
        theme::NAV_WIDTH
    } else {
        theme::NAV_RAIL
    };
    div()
        .w(px(width))
        .h_full()
        .flex_shrink_0()
        .flex()
        .flex_col()
        .gap(px(4.))
        .px(px(8.))
        .py(px(10.))
        .bg(palette.canvas)
        .border_r_1()
        .border_color(palette.hairline)
        .child(framework_nav_header(app, palette, cx))
        .children(
            PAGES
                .iter()
                .enumerate()
                .map(|(index, &page)| framework_nav_item(app, palette, page, index, cx)),
        )
        .child(div().flex_1())
        .child(framework_token_footer(app, palette, cx))
        .into_any_element()
}

fn framework_nav_header(
    app: &ForkSyncApp,
    palette: &Palette,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let expanded = app.nav_expanded;
    let toggle = div()
        .id("nav-toggle")
        .relative()
        .size(px(26.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(palette.shape.chip_radius))
        .cursor_pointer()
        .text_color(palette.ink2)
        .hover(move |style| {
            style
                .bg(palette.surface2)
                .border_color(palette.hairline_strong)
                .text_color(palette.ink)
        })
        .active(move |style| style.bg(palette.press))
        .tooltip(widgets::text_tooltip(if expanded {
            "收起导航"
        } else {
            "展开导航"
        }))
        .on_click(cx.listener(|this, _, window, cx| this.toggle_nav(window, cx)))
        .child(
            div()
                .relative()
                .flex_shrink_0()
                .child(icon_motion::moving_icon(
                    "nav-toggle",
                    IconName::Menu,
                    None,
                    Some(px(14.)),
                )),
        )
        .child(icon_motion::icon_probe("nav-toggle"));
    if expanded {
        div()
            .h(px(32.))
            .w_full()
            .flex()
            .items_center()
            .justify_between()
            .pl(px(8.))
            .pr(px(2.))
            .child(
                div()
                    .font_family(theme::mono())
                    .font_weight(FontWeight::MEDIUM)
                    .text_size(theme::font(10.))
                    .line_height(relative(1.))
                    .text_color(palette.ink3)
                    .child("PAGES"),
            )
            .child(toggle)
            .into_any_element()
    } else {
        div()
            .h(px(32.))
            .w_full()
            .flex()
            .items_center()
            .justify_center()
            .child(toggle)
            .into_any_element()
    }
}

fn framework_nav_item(
    app: &ForkSyncApp,
    palette: &Palette,
    page: Page,
    index: usize,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let selected = app.page == page;
    let expanded = app.nav_expanded;
    let control = SharedString::from(format!("nav-{}", page_label(page)));
    let foreground = if selected { palette.ink } else { palette.ink2 };
    let clear = palette.canvas.opacity(0.);
    div()
        .id(control.clone())
        .relative()
        .h(px(36.))
        .w_full()
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(9.))
        .rounded(px(palette.shape.segment_track_radius))
        .border_1()
        .border_color(if selected { palette.ink } else { clear })
        .cursor_pointer()
        .text_color(foreground)
        .when(selected, |this| this.bg(palette.surface1))
        .when(expanded, |this| this.px(px(10.)))
        .when(!expanded, |this| this.justify_center().px(px(0.)))
        .when(!selected, |this| {
            this.hover(move |style| {
                style
                    .bg(palette.hover)
                    .border_color(palette.hairline)
                    .text_color(palette.ink)
            })
        })
        .active(move |style| style.bg(palette.press))
        .on_click(cx.listener(move |this, _, _, cx| this.set_page(page, cx)))
        .child(
            div()
                .relative()
                .flex_shrink_0()
                .child(icon_motion::moving_icon(
                    &control,
                    page_icon(page),
                    Some(foreground),
                    Some(px(15.)),
                )),
        )
        .when(expanded, |this| {
            this.child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .whitespace_nowrap()
                    .text_size(theme::font(13.))
                    .font_weight(if selected {
                        FontWeight::MEDIUM
                    } else {
                        theme::LABEL_WEIGHT
                    })
                    .child(page_label(page)),
            )
            .child(
                div()
                    .flex_shrink_0()
                    .font_family(theme::mono())
                    .text_size(theme::font(9.5))
                    .line_height(relative(1.))
                    .text_color(if selected { palette.ink2 } else { palette.ink3 })
                    .child(format!("{:02}", index + 1)),
            )
        })
        .child(icon_motion::icon_probe(&control))
        .into_any_element()
}

fn framework_token_footer(
    app: &ForkSyncApp,
    palette: &Palette,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let palette = *palette;
    let name = app.active_token_name().unwrap_or("未选择 Token");
    let expanded = app.nav_expanded;
    let empty = app.vault.tokens.is_empty();
    let has_token = app.active_token_name().is_some();
    let ok = palette.framework.map_or(palette.ok, |skin| skin.ok);
    div()
        .id("nav-token-footer")
        .h(px(36.))
        .w_full()
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(8.))
        .rounded(px(palette.shape.segment_track_radius))
        .border_1()
        .border_color(palette.hairline)
        .bg(palette.surface1)
        .cursor_pointer()
        .px(px(if expanded { 8. } else { 0. }))
        .when(!expanded, |this| this.justify_center())
        .text_color(palette.ink2)
        .hover(move |style| {
            style
                .bg(palette.hover)
                .border_color(palette.hairline_strong)
        })
        .active(move |style| style.bg(palette.press))
        .on_click(cx.listener(|this, _, _, cx| {
            if this.vault.tokens.is_empty() {
                this.set_page(Page::Tokens, cx);
            } else {
                this.toggle_token_menu(cx);
            }
        }))
        .child(widgets::dot(if has_token { ok } else { palette.ink3 }, 6.))
        .when(expanded, |this| {
            this.child(
                div()
                    .min_w(px(0.))
                    .flex_1()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .text_size(theme::font(12.))
                    .text_color(if has_token { palette.ink } else { palette.ink3 })
                    .child(name.to_owned()),
            )
        })
        .when(expanded && !empty, |this| {
            this.child(
                div().flex_shrink_0().child(
                    Icon::new(IconName::ChevronDown)
                        .size(px(12.))
                        .text_color(palette.ink3),
                ),
            )
        })
        .into_any_element()
}

/// Framework Token 下拉：sheet 浮层 + 发丝线 + 接触线阴影；当前项 well 底 + ink 勾选。
fn framework_token_menu(
    app: &ForkSyncApp,
    palette: &Palette,
    window: &mut Window,
    cx: &mut Context<ForkSyncApp>,
) -> Option<AnyElement> {
    const ROW: f32 = 32.;
    const INSET: f32 = 4.;
    const GAP: f32 = 6.;
    let palette = *palette;
    let framework = palette.framework.expect("framework token menu");
    let viewport = window.viewport_size();
    let height = app.vault.tokens.len() as f32 * ROW + INSET * 2.;
    // 侧栏底部 10px 内边距 + 36px Token 入口 + 6px 间距。
    let top = f32::from(viewport.height) - 10. - 36. - GAP - height;
    let width = if app.nav_expanded {
        theme::NAV_WIDTH
    } else {
        theme::NAV_RAIL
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
                .rounded(px(palette.shape.menu_item_radius))
                .whitespace_nowrap()
                .text_size(theme::font(13.))
                .text_color(if selected { palette.ink } else { palette.ink2 })
                .when(selected, |this| this.bg(palette.surface2))
                .hover(move |style| style.bg(palette.hover).text_color(palette.ink))
                .active(move |style| style.bg(palette.press))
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
                            .size(px(14.))
                            .text_color(palette.ink),
                    )
                })
        })
        .collect::<Vec<_>>();
    let list = div()
        .id("token-menu")
        .absolute()
        .left(px(8.))
        .top(px(top))
        .min_w(px(width - 16.))
        .max_w(px(280.))
        .p(px(INSET))
        .flex()
        .flex_col()
        .border_1()
        .border_color(palette.hairline_strong)
        .rounded(px(palette.shape.menu_radius))
        .bg(palette.components.menu_bg)
        .shadow(framework.contact_shadow())
        .text_size(theme::font(13.))
        .text_color(palette.ink)
        .occlude()
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .children(rows);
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

/// 纸墨侧栏（墨水 Tab 的桌面侧栏形态）：Paper 底 + 右缘发丝线；44px 条目为灰阶线性图标 + 小字，
/// 选中项墨色并在文字下方画一道手绘墨线，无胶囊底色、无全大写眉题。
fn remarkable_nav(
    app: &ForkSyncApp,
    palette: &Palette,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let Some(rm) = palette.remarkable else {
        return div().into_any_element();
    };
    let width = if app.nav_expanded {
        theme::NAV_WIDTH
    } else {
        theme::NAV_RAIL
    };
    let expanded = app.nav_expanded;
    let toggle = div()
        .id("nav-toggle")
        .relative()
        .size(px(24.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .text_color(palette.ink3)
        .hover(move |style| style.text_color(palette.ink))
        .tooltip(widgets::text_tooltip(if expanded {
            "收起导航"
        } else {
            "展开导航"
        }))
        .on_click(cx.listener(|this, _, window, cx| this.toggle_nav(window, cx)))
        .child(
            div()
                .relative()
                .flex_shrink_0()
                .child(icon_motion::moving_icon(
                    "nav-toggle",
                    IconName::Menu,
                    None,
                    Some(px(14.)),
                )),
        )
        .child(icon_motion::icon_probe("nav-toggle"));
    let header = if expanded {
        div()
            .h(px(38.))
            .w_full()
            .flex()
            .items_center()
            .justify_between()
            .pl(px(20.))
            .pr(px(12.))
            .child(
                div()
                    .text_size(theme::font(12.5))
                    .text_color(palette.ink2)
                    .child("目录"),
            )
            .child(toggle)
            .into_any_element()
    } else {
        div()
            .h(px(38.))
            .w_full()
            .flex()
            .items_center()
            .justify_center()
            .child(toggle)
            .into_any_element()
    };
    div()
        .w(px(width))
        .h_full()
        .flex_shrink_0()
        .flex()
        .flex_col()
        .pt(px(8.))
        .pb(px(10.))
        .border_r_1()
        .border_color(rm.hairline)
        .bg(palette.canvas)
        .child(header)
        .children(
            PAGES
                .iter()
                .map(|&page| remarkable_nav_item(app, palette, page, cx)),
        )
        .child(div().flex_1())
        .child(
            div()
                .w_full()
                .px(px(if expanded { 14. } else { 6. }))
                .pt(px(8.))
                .border_t_1()
                .border_color(rm.hairline)
                .child(remarkable_token_footer(app, palette, cx)),
        )
        .into_any_element()
}

fn remarkable_nav_item(
    app: &ForkSyncApp,
    palette: &Palette,
    page: Page,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let Some(rm) = palette.remarkable else {
        return div().into_any_element();
    };
    let selected = app.page == page;
    let expanded = app.nav_expanded;
    let control = SharedString::from(format!("nav-{}", page_label(page)));
    let foreground = if selected { rm.ink } else { rm.graphite };
    let label_block = div()
        .flex()
        .flex_col()
        .items_start()
        .child(
            div()
                .whitespace_nowrap()
                .text_size(theme::font(13.5))
                .font_weight(FontWeight::NORMAL)
                .child(page_label(page)),
        )
        .when(selected, |this| {
            this.child(
                div()
                    .w(px(22.))
                    .mt(px(-1.))
                    .h(px(4.))
                    .child(crate::ui::remarkable::ink_underline(palette)),
            )
        });
    div()
        .id(control.clone())
        .relative()
        .h(px(44.))
        .w_full()
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(10.))
        .cursor_pointer()
        .text_color(foreground)
        .when(expanded, |this| this.pl(px(24.)).pr(px(12.)))
        .when(!expanded, |this| this.justify_center().px(px(0.)))
        .when(!selected, |this| {
            this.hover(move |style| style.text_color(palette.ink))
        })
        .on_click(cx.listener(move |this, _, _, cx| this.set_page(page, cx)))
        .child(
            div()
                .relative()
                .flex_shrink_0()
                .child(icon_motion::moving_icon(
                    &control,
                    page_icon(page),
                    Some(foreground),
                    Some(px(15.)),
                )),
        )
        .when(expanded, |this| this.child(label_block))
        .when(!expanded && selected, |this| {
            this.child(
                div()
                    .absolute()
                    .bottom(px(4.))
                    .left_0()
                    .right_0()
                    .flex()
                    .justify_center()
                    .child(
                        div()
                            .w(px(16.))
                            .h(px(4.))
                            .child(crate::ui::remarkable::ink_underline(palette)),
                    ),
            )
        })
        .child(icon_motion::icon_probe(&control))
        .into_any_element()
}

fn remarkable_token_footer(
    app: &ForkSyncApp,
    palette: &Palette,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let name = app.active_token_name().unwrap_or("未选择 Token");
    let expanded = app.nav_expanded;
    let empty = app.vault.tokens.is_empty();
    let has_token = app.active_token_name().is_some();
    let footer = div()
        .id("nav-token-footer")
        .h(px(44.))
        .w_full()
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(8.))
        .cursor_pointer()
        .when(!expanded, |this| this.justify_center())
        .hover(move |style| style.bg(palette.hover))
        .on_click(cx.listener(|this, _, _, cx| {
            if this.vault.tokens.is_empty() {
                this.set_page(Page::Tokens, cx);
            } else {
                this.toggle_token_menu(cx);
            }
        }));
    if expanded {
        footer
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .flex()
                    .flex_col()
                    .gap(px(1.))
                    .child(
                        div()
                            .text_size(theme::font(11.))
                            .text_color(palette.ink3)
                            .child("当前凭据"),
                    )
                    .child(
                        div()
                            .w_full()
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_ellipsis()
                            .text_size(theme::font(12.5))
                            .text_color(if has_token { palette.ink } else { palette.ink3 })
                            .child(name.to_owned()),
                    ),
            )
            .when(!empty, |this| {
                this.child(
                    Icon::new(IconName::ChevronDown)
                        .size(px(12.))
                        .text_color(palette.ink3),
                )
            })
            .into_any_element()
    } else {
        footer
            .child(
                Icon::new(IconName::KeyRound)
                    .size(px(15.))
                    .text_color(if has_token { palette.ink } else { palette.ink3 }),
            )
            .into_any_element()
    }
}

/// 纸墨 Token 下拉：Sheet 纸底、发丝细框、2px 圆角、纸接触影；当前项左侧一颗墨点，无投影堆叠。
fn remarkable_token_menu(
    app: &ForkSyncApp,
    palette: &Palette,
    window: &mut Window,
    cx: &mut Context<ForkSyncApp>,
) -> Option<AnyElement> {
    const ROW: f32 = 34.;
    const INSET: f32 = 4.;
    let rm = palette.remarkable?;
    let viewport = window.viewport_size();
    let height = app.vault.tokens.len() as f32 * ROW + INSET * 2.;
    // 侧栏底部内边距 10 + 底部入口容器上内距 8 与边框 1 + 入口高 44 + 间距 6。
    let top = f32::from(viewport.height) - 10. - 9. - 44. - 6. - height;
    let width = if app.nav_expanded {
        theme::NAV_WIDTH
    } else {
        theme::NAV_RAIL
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
                .h(px(ROW))
                .px(px(8.))
                .flex()
                .flex_shrink_0()
                .items_center()
                .gap(px(8.))
                .rounded(px(palette.shape.menu_item_radius))
                .whitespace_nowrap()
                .text_size(theme::font(13.))
                .font_weight(FontWeight::NORMAL)
                .text_color(if selected { rm.ink } else { palette.ink2 })
                .hover(move |style| style.bg(palette.hover).text_color(rm.ink))
                .on_click(cx.listener(move |this, _, _, cx| this.activate_token(&id, cx)))
                .child(
                    div()
                        .size(px(12.))
                        .flex_shrink_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .when(selected, |d| {
                            d.child(div().size(px(5.)).rounded_full().bg(rm.ink))
                        }),
                )
                .child(
                    div()
                        .min_w(px(0.))
                        .flex_1()
                        .overflow_hidden()
                        .text_ellipsis()
                        .child(token.name.clone()),
                )
        })
        .collect::<Vec<_>>();
    let list = div()
        .id("token-menu")
        .absolute()
        .left(px(8.))
        .top(px(top))
        .min_w(px(width - 16.))
        .max_w(px(280.))
        .p(px(INSET))
        .border_1()
        .border_color(palette.hairline)
        .rounded(px(palette.shape.menu_radius))
        .bg(rm.sheet)
        .shadow(rm.paper_shadow())
        .text_size(theme::font(13.))
        .text_color(rm.ink)
        .occlude()
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .children(rows);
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

/// Nomos 侧栏：镀银表盘底 + 右缘发丝线；条目 40px 高、无底色，选中项仅由左侧 2pt
/// 蓝钢短针与墨色文字指出；底部 Token 入口是一条带发丝上沿的铭文栏。
fn nomos_nav(app: &ForkSyncApp, palette: &Palette, cx: &mut Context<ForkSyncApp>) -> AnyElement {
    let Some(nomos) = palette.nomos else {
        return div().into_any_element();
    };
    let width = if app.nav_expanded {
        theme::NAV_WIDTH
    } else {
        theme::NAV_RAIL
    };
    div()
        .w(px(width))
        .h_full()
        .flex_shrink_0()
        .flex()
        .flex_col()
        .py(px(12.))
        .border_r_1()
        .border_color(nomos.rule)
        .bg(palette.canvas)
        .child(nomos_nav_header(app, palette, cx))
        .children(
            PAGES
                .iter()
                .map(|&page| nomos_nav_item(app, palette, page, cx)),
        )
        .child(div().flex_1())
        .child(
            div()
                .w_full()
                .px(px(if app.nav_expanded { 14. } else { 6. }))
                .pt(px(10.))
                .border_t_1()
                .border_color(nomos.rule)
                .child(nomos_token_footer(app, palette, cx)),
        )
        .into_any_element()
}

fn nomos_nav_header(
    app: &ForkSyncApp,
    palette: &Palette,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let expanded = app.nav_expanded;
    let toggle = div()
        .id("nav-toggle")
        .relative()
        .size(px(24.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .text_color(palette.ink3)
        .hover(move |style| style.text_color(palette.ink))
        .tooltip(widgets::text_tooltip(if expanded {
            "收起导航"
        } else {
            "展开导航"
        }))
        .on_click(cx.listener(|this, _, window, cx| this.toggle_nav(window, cx)))
        .child(
            div()
                .relative()
                .flex_shrink_0()
                .child(icon_motion::moving_icon(
                    "nav-toggle",
                    IconName::Menu,
                    None,
                    Some(px(14.)),
                )),
        )
        .child(icon_motion::icon_probe("nav-toggle"));
    if expanded {
        div()
            .h(px(36.))
            .w_full()
            .flex()
            .items_center()
            .justify_between()
            .pl(px(20.))
            .pr(px(12.))
            .child(crate::ui::nomos::eyebrow(palette, "工作区"))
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
    }
}

fn nomos_nav_item(
    app: &ForkSyncApp,
    palette: &Palette,
    page: Page,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let Some(nomos) = palette.nomos else {
        return div().into_any_element();
    };
    let selected = app.page == page;
    let expanded = app.nav_expanded;
    let control = SharedString::from(format!("nav-{}", page_label(page)));
    let foreground = if selected { palette.ink } else { palette.ink2 };
    div()
        .id(control.clone())
        .relative()
        .h(px(40.))
        .w_full()
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(10.))
        .cursor_pointer()
        .text_color(foreground)
        .when(selected, |this| {
            this.child(
                div()
                    .absolute()
                    .left(px(if expanded { 8. } else { 4. }))
                    .top(px(12.))
                    .bottom(px(12.))
                    .w(px(2.))
                    .bg(nomos.blue),
            )
        })
        .when(expanded, |this| this.pl(px(24.)).pr(px(12.)))
        .when(!expanded, |this| this.justify_center().px(px(0.)))
        .when(!selected, |this| {
            this.hover(move |style| style.text_color(palette.ink))
        })
        .on_click(cx.listener(move |this, _, _, cx| this.set_page(page, cx)))
        .child(
            div()
                .relative()
                .flex_shrink_0()
                .child(icon_motion::moving_icon(
                    &control,
                    page_icon(page),
                    Some(foreground),
                    Some(px(15.)),
                )),
        )
        .when(expanded, |this| {
            this.child(
                div()
                    .whitespace_nowrap()
                    .text_size(theme::font(13.5))
                    .font_weight(if selected {
                        FontWeight::MEDIUM
                    } else {
                        FontWeight::NORMAL
                    })
                    .child(page_label(page)),
            )
        })
        .child(icon_motion::icon_probe(&control))
        .into_any_element()
}

fn nomos_token_footer(
    app: &ForkSyncApp,
    palette: &Palette,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let Some(nomos) = palette.nomos else {
        return div().into_any_element();
    };
    let name = app.active_token_name().unwrap_or("未选择 Token");
    let expanded = app.nav_expanded;
    let empty = app.vault.tokens.is_empty();
    let has_token = app.active_token_name().is_some();
    let footer = div()
        .id("nav-token-footer")
        .h(px(40.))
        .w_full()
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(7.))
        .cursor_pointer()
        .when(!expanded, |this| this.justify_center())
        .hover(move |style| style.text_color(palette.ink))
        .on_click(cx.listener(|this, _, _, cx| {
            if this.vault.tokens.is_empty() {
                this.set_page(Page::Tokens, cx);
            } else {
                this.toggle_token_menu(cx);
            }
        }));
    if expanded {
        footer
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .child(
                        div()
                            .text_size(theme::font(9.5))
                            .font_weight(FontWeight::MEDIUM)
                            .line_height(relative(1.3))
                            .text_color(palette.ink3)
                            .child(crate::ui::nomos::tracked("TOKEN")),
                    )
                    .when(has_token, |this| {
                        this.child(div().w(px(2.)).h(px(10.)).bg(nomos.blue))
                    }),
            )
            .child(
                div()
                    .min_w(px(0.))
                    .flex_1()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .text_size(theme::font(12.5))
                    .text_color(if has_token { palette.ink } else { palette.ink3 })
                    .child(name.to_owned()),
            )
            .when(!empty, |this| {
                this.child(
                    div().flex_shrink_0().child(
                        Icon::new(IconName::ChevronDown)
                            .size(px(12.))
                            .text_color(palette.ink3),
                    ),
                )
            })
            .into_any_element()
    } else {
        footer
            .child(
                Icon::new(IconName::KeyRound)
                    .size(px(15.))
                    .text_color(if has_token { nomos.blue } else { palette.ink3 }),
            )
            .into_any_element()
    }
}

/// Nomos Token 下拉：磨砂镀层面、发丝细框、直角（2px），无投影；当前项仅以蓝钢短针标出。
fn nomos_token_menu(
    app: &ForkSyncApp,
    palette: &Palette,
    window: &mut Window,
    cx: &mut Context<ForkSyncApp>,
) -> Option<AnyElement> {
    const ROW: f32 = 32.;
    const INSET: f32 = 4.;
    const GAP: f32 = 6.;
    let nomos = palette.nomos?;
    let viewport = window.viewport_size();
    let height = app.vault.tokens.len() as f32 * ROW + INSET * 2.;
    // 侧栏底部 12px 内边距 + 10px 上沿内距 + 40px Token 入口 + 6px 间距。
    let top = f32::from(viewport.height) - 12. - 10. - 40. - GAP - height;
    let width = if app.nav_expanded {
        theme::NAV_WIDTH
    } else {
        theme::NAV_RAIL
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
                .gap(px(7.))
                .rounded(px(palette.shape.menu_item_radius))
                .whitespace_nowrap()
                .text_size(theme::font(13.))
                .font_weight(if selected {
                    FontWeight::MEDIUM
                } else {
                    FontWeight::NORMAL
                })
                .text_color(if selected { palette.ink } else { palette.ink2 })
                .when(selected, |this| {
                    this.child(
                        div()
                            .absolute()
                            .left(px(0.))
                            .top(px(10.))
                            .bottom(px(10.))
                            .w(px(2.))
                            .bg(nomos.blue),
                    )
                })
                .hover(move |style| style.bg(palette.hover).text_color(palette.ink))
                .on_click(cx.listener(move |this, _, _, cx| this.activate_token(&id, cx)))
                .child(
                    div()
                        .min_w(px(0.))
                        .flex_1()
                        .overflow_hidden()
                        .text_ellipsis()
                        .child(token.name.clone()),
                )
        })
        .collect::<Vec<_>>();
    let list = div()
        .id("token-menu")
        .absolute()
        .left(px(8.))
        .top(px(top))
        .min_w(px(width - 16.))
        .max_w(px(280.))
        .p(px(INSET))
        .border_1()
        .border_color(nomos.rule)
        .rounded(px(palette.shape.menu_radius))
        .bg(nomos.frosted)
        .text_size(theme::font(13.))
        .text_color(palette.ink)
        .occlude()
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .children(rows);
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

/// IKEA 皮肤侧栏：白纸底 + 右缘浅灰线；导航项 40px 高，选中项为货架浅灰底 + 左侧 3pt 蓝针 +
/// 粗体墨字；底部 Token 入口为 1px 细框小牌。
fn ikea_nav(app: &ForkSyncApp, palette: &Palette, cx: &mut Context<ForkSyncApp>) -> AnyElement {
    let Some(ikea) = palette.ikea else {
        return div().into_any_element();
    };
    let width = if app.nav_expanded {
        theme::NAV_WIDTH
    } else {
        theme::NAV_RAIL
    };
    div()
        .w(px(width))
        .h_full()
        .flex_shrink_0()
        .flex()
        .flex_col()
        .gap(px(2.))
        .px(px(8.))
        .py(px(12.))
        .border_r_1()
        .border_color(ikea.line)
        .bg(palette.canvas)
        .child(ikea_nav_header(app, palette, cx))
        .children(
            PAGES
                .iter()
                .map(|&page| ikea_nav_item(app, palette, page, cx)),
        )
        .child(div().flex_1())
        .child(ikea_token_footer(app, palette, cx))
        .into_any_element()
}

fn ikea_nav_header(
    app: &ForkSyncApp,
    palette: &Palette,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let expanded = app.nav_expanded;
    let toggle = div()
        .id("nav-toggle")
        .relative()
        .size(px(26.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .text_color(palette.ink2)
        .hover(move |style| style.text_color(palette.ink))
        .tooltip(widgets::text_tooltip(if expanded {
            "收起导航"
        } else {
            "展开导航"
        }))
        .on_click(cx.listener(|this, _, window, cx| this.toggle_nav(window, cx)))
        .child(
            div()
                .relative()
                .flex_shrink_0()
                .child(icon_motion::moving_icon(
                    "nav-toggle",
                    IconName::Menu,
                    None,
                    Some(px(15.)),
                )),
        )
        .child(icon_motion::icon_probe("nav-toggle"));
    if expanded {
        div()
            .h(px(36.))
            .w_full()
            .flex()
            .items_center()
            .justify_between()
            .pl(px(8.))
            .pr(px(2.))
            .child(
                div()
                    .text_size(theme::font(11.5))
                    .font_weight(FontWeight::BOLD)
                    .line_height(relative(1.3))
                    .text_color(palette.ink3)
                    .child("工作区"),
            )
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
    }
}

fn ikea_nav_item(
    app: &ForkSyncApp,
    palette: &Palette,
    page: Page,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let Some(ikea) = palette.ikea else {
        return div().into_any_element();
    };
    let selected = app.page == page;
    let expanded = app.nav_expanded;
    let control = SharedString::from(format!("nav-{}", page_label(page)));
    let foreground = if selected { palette.ink } else { palette.ink2 };
    div()
        .id(control.clone())
        .relative()
        .h(px(40.))
        .w_full()
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(10.))
        .cursor_pointer()
        .text_color(foreground)
        .when(selected, |this| {
            this.bg(ikea.shelf).child(
                div()
                    .absolute()
                    .left(px(0.))
                    .top(px(8.))
                    .bottom(px(8.))
                    .w(px(3.))
                    .bg(ikea.blue),
            )
        })
        .when(expanded, |this| this.pl(px(16.)).pr(px(12.)))
        .when(!expanded, |this| this.justify_center().px(px(0.)))
        .when(!selected, |this| {
            this.hover(move |style| style.bg(palette.hover).text_color(palette.ink))
        })
        .on_click(cx.listener(move |this, _, _, cx| this.set_page(page, cx)))
        .child(
            div()
                .relative()
                .flex_shrink_0()
                .child(icon_motion::moving_icon(
                    &control,
                    page_icon(page),
                    Some(foreground),
                    Some(px(16.)),
                )),
        )
        .when(expanded, |this| {
            this.child(
                div()
                    .whitespace_nowrap()
                    .text_size(theme::font(13.5))
                    .font_weight(if selected {
                        FontWeight::BOLD
                    } else {
                        FontWeight::NORMAL
                    })
                    .child(page_label(page)),
            )
        })
        .child(icon_motion::icon_probe(&control))
        .into_any_element()
}

fn ikea_token_footer(
    app: &ForkSyncApp,
    palette: &Palette,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let Some(ikea) = palette.ikea else {
        return div().into_any_element();
    };
    let name = app.active_token_name().unwrap_or("未选择 Token");
    let expanded = app.nav_expanded;
    let empty = app.vault.tokens.is_empty();
    let has_token = app.active_token_name().is_some();
    let footer = div()
        .id("nav-token-footer")
        .h(px(38.))
        .w_full()
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(7.))
        .cursor_pointer()
        .rounded(px(0.))
        .border_1()
        .border_color(ikea.line)
        .bg(palette.surface1)
        .when(expanded, |this| this.px(px(10.)))
        .when(!expanded, |this| this.justify_center())
        .hover(move |style| style.bg(ikea.shelf))
        .on_click(cx.listener(|this, _, _, cx| {
            if this.vault.tokens.is_empty() {
                this.set_page(Page::Tokens, cx);
            } else {
                this.toggle_token_menu(cx);
            }
        }));
    if expanded {
        footer
            .child(
                div()
                    .size(px(7.))
                    .flex_shrink_0()
                    .rounded_full()
                    .bg(if has_token { ikea.blue } else { palette.ink3 }),
            )
            .child(
                div()
                    .flex_shrink_0()
                    .font_family(crate::ui::ikea::numeric())
                    .text_size(theme::font(10.))
                    .font_weight(FontWeight::BOLD)
                    .line_height(relative(1.))
                    .text_color(palette.ink2)
                    .child("TOKEN"),
            )
            .child(
                div()
                    .min_w(px(0.))
                    .flex_1()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .text_size(theme::font(12.))
                    .text_color(if has_token { palette.ink } else { palette.ink3 })
                    .child(name.to_owned()),
            )
            .when(!empty, |this| {
                this.child(
                    div().flex_shrink_0().child(
                        Icon::new(IconName::ChevronDown)
                            .size(px(12.))
                            .text_color(palette.ink3),
                    ),
                )
            })
            .into_any_element()
    } else {
        footer
            .child(
                Icon::new(IconName::KeyRound)
                    .size(px(16.))
                    .text_color(if has_token { ikea.blue } else { palette.ink3 }),
            )
            .into_any_element()
    }
}

/// IKEA Token 下拉：白纸 + 1.5pt 墨框直角牌、无投影；当前项浅灰底 + 蓝针。
fn ikea_token_menu(
    app: &ForkSyncApp,
    palette: &Palette,
    window: &mut Window,
    cx: &mut Context<ForkSyncApp>,
) -> Option<AnyElement> {
    const ROW: f32 = 32.;
    const INSET: f32 = 4.;
    const GAP: f32 = 6.;
    let ikea = palette.ikea?;
    let viewport = window.viewport_size();
    let height = app.vault.tokens.len() as f32 * ROW + INSET * 2. + 4.;
    // 侧栏底部 12px 内边距 + 38px Token 入口 + 6px 间距。
    let top = f32::from(viewport.height) - 12. - 38. - GAP - height;
    let width = if app.nav_expanded {
        theme::NAV_WIDTH
    } else {
        theme::NAV_RAIL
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
                .gap(px(7.))
                .rounded(px(0.))
                .whitespace_nowrap()
                .text_size(theme::font(13.))
                .font_weight(if selected {
                    FontWeight::BOLD
                } else {
                    FontWeight::NORMAL
                })
                .text_color(if selected { palette.ink } else { palette.ink2 })
                .when(selected, |this| {
                    this.bg(ikea.shelf).child(
                        div()
                            .absolute()
                            .left(px(0.))
                            .top(px(8.))
                            .bottom(px(8.))
                            .w(px(3.))
                            .bg(ikea.blue),
                    )
                })
                .hover(move |style| style.bg(ikea.shelf).text_color(palette.ink))
                .on_click(cx.listener(move |this, _, _, cx| this.activate_token(&id, cx)))
                .child(
                    div()
                        .min_w(px(0.))
                        .flex_1()
                        .overflow_hidden()
                        .text_ellipsis()
                        .child(token.name.clone()),
                )
        })
        .collect::<Vec<_>>();
    let list = div()
        .id("token-menu")
        .absolute()
        .left(px(8.))
        .top(px(top))
        .min_w(px(width - 16.))
        .max_w(px(280.))
        .p(px(INSET))
        .border_2()
        .border_color(ikea.ink)
        .rounded(px(0.))
        .bg(palette.surface1)
        .text_size(theme::font(13.))
        .text_color(palette.ink)
        .occlude()
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .children(rows);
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

/// Monzo 桌面侧栏（Liquid Glass 导航的桌面适配）：画布色无硬框、选中项海军蓝 8% 淡胶囊、
/// 未选 slate；底部 Token 入口是浮起的白色胶囊（带柔影）。
fn monzo_nav(app: &ForkSyncApp, palette: &Palette, cx: &mut Context<ForkSyncApp>) -> AnyElement {
    let Some(monzo) = palette.monzo else {
        return div().into_any_element();
    };
    let width = if app.nav_expanded {
        theme::NAV_WIDTH
    } else {
        theme::NAV_RAIL
    };
    let expanded = app.nav_expanded;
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
        .hover(move |style| style.bg(palette.surface1).text_color(palette.ink))
        .tooltip(widgets::text_tooltip(if expanded {
            "收起导航"
        } else {
            "展开导航"
        }))
        .on_click(cx.listener(|this, _, window, cx| this.toggle_nav(window, cx)))
        .child(Icon::new(IconName::Menu).size(px(15.)))
        .child(icon_motion::icon_probe("nav-toggle"));
    let header = if expanded {
        div()
            .h(px(40.))
            .w_full()
            .flex()
            .items_center()
            .justify_between()
            .pl(px(10.))
            .pr(px(2.))
            .child(
                div()
                    .text_size(theme::font(12.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(palette.ink2)
                    .child("账本导航"),
            )
            .child(toggle)
            .into_any_element()
    } else {
        div()
            .h(px(40.))
            .w_full()
            .flex()
            .items_center()
            .justify_center()
            .child(toggle)
            .into_any_element()
    };
    let footer_h = if expanded { 44. } else { 38. };
    let token_name = app.active_token_name().unwrap_or("添加 Token");
    let has_token = app.active_token_name().is_some();
    let footer = div().w_full().flex().justify_center().child(
        div()
            .id("nav-token-footer")
            .h(px(footer_h))
            .when(expanded, |this| this.w_full())
            .when(!expanded, |this| this.w(px(38.)))
            .flex()
            .flex_shrink_0()
            .items_center()
            .gap(px(8.))
            .cursor_pointer()
            .rounded(px(999.))
            .bg(palette.surface1)
            .shadow(monzo.float_shadow())
            .when(expanded, |this| this.px(px(12.)))
            .when(!expanded, |this| this.justify_center().px(px(0.)))
            .hover(move |style| style.bg(palette.hover))
            .on_click(cx.listener(|this, _, _, cx| {
                if this.vault.tokens.is_empty() {
                    this.set_page(Page::Tokens, cx);
                } else {
                    this.toggle_token_menu(cx);
                }
            }))
            .child(
                div()
                    .size(px(7.))
                    .flex_shrink_0()
                    .rounded_full()
                    .bg(if has_token { palette.ok } else { palette.ink3 }),
            )
            .when(expanded, |this| {
                this.child(
                    div()
                        .min_w_0()
                        .flex_1()
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .text_size(theme::font(12.5))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(palette.ink)
                        .child(token_name.to_owned()),
                )
                .child(
                    Icon::new(IconName::ChevronDown)
                        .size(px(12.))
                        .text_color(palette.ink3),
                )
            }),
    );
    div()
        .w(px(width))
        .h_full()
        .flex_shrink_0()
        .flex()
        .flex_col()
        .gap(px(5.))
        .px(px(if expanded { 10. } else { 5. }))
        .pt(px(8.))
        .pb(px(12.))
        .bg(palette.canvas)
        .child(header)
        .children(
            PAGES
                .iter()
                .map(|&page| monzo_nav_item(app, palette, page, cx)),
        )
        .child(div().flex_1())
        .child(footer)
        .into_any_element()
}

fn monzo_nav_item(
    app: &ForkSyncApp,
    palette: &Palette,
    page: Page,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let Some(monzo) = palette.monzo else {
        return div().into_any_element();
    };
    let selected = app.page == page;
    let expanded = app.nav_expanded;
    let control = SharedString::from(format!("nav-{}", page_label(page)));
    let foreground = if selected {
        palette.components.nav_selected_fg
    } else {
        palette.ink2
    };
    div()
        .id(control.clone())
        .h(px(if expanded { 44. } else { 38. }))
        .w_full()
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(11.))
        .cursor_pointer()
        .rounded(px(999.))
        .text_color(foreground)
        .when(selected, |this| this.bg(monzo.glass_pill))
        .when(expanded, |this| this.pl(px(15.)).pr(px(12.)))
        .when(!expanded, |this| this.justify_center().px(px(0.)))
        .when(!selected, |this| {
            this.hover(move |style| style.bg(palette.surface1).text_color(palette.ink))
        })
        .on_click(cx.listener(move |this, _, _, cx| this.set_page(page, cx)))
        .child(div().flex_shrink_0().child(icon_motion::moving_icon(
            &control,
            page_icon(page),
            Some(foreground),
            Some(px(17.)),
        )))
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
        })
        .child(icon_motion::icon_probe(&control))
        .into_any_element()
}

/// Monzo Token 下拉：浮起白圆角卡无硬框；当前项垫海军蓝 8% 淡胶囊（GlassTabBar 选中口径）。
fn monzo_token_menu(
    app: &ForkSyncApp,
    palette: &Palette,
    window: &mut Window,
    cx: &mut Context<ForkSyncApp>,
) -> Option<AnyElement> {
    const ROW: f32 = 36.;
    const INSET: f32 = 6.;
    const GAP: f32 = 8.;
    let monzo = palette.monzo?;
    let viewport = window.viewport_size();
    let footer_h = if app.nav_expanded { 44. } else { 38. };
    let height = app.vault.tokens.len() as f32 * ROW + INSET * 2.;
    let top = f32::from(viewport.height) - 12. - footer_h - GAP - height;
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
                .h(px(ROW))
                .px(px(12.))
                .flex()
                .flex_shrink_0()
                .items_center()
                .gap(px(8.))
                .rounded(px(999.))
                .whitespace_nowrap()
                .text_size(theme::font(13.))
                .font_weight(if selected {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::MEDIUM
                })
                .text_color(if selected {
                    palette.components.nav_selected_fg
                } else {
                    palette.ink2
                })
                .when(selected, |this| this.bg(monzo.glass_pill))
                .hover(move |style| style.bg(palette.hover).text_color(palette.ink))
                .on_click(cx.listener(move |this, _, _, cx| this.activate_token(&id, cx)))
                .child(
                    div()
                        .min_w_0()
                        .flex_1()
                        .overflow_hidden()
                        .text_ellipsis()
                        .child(token.name.clone()),
                )
                .when(selected, |this| {
                    this.child(
                        Icon::new(IconName::Check)
                            .size(px(13.))
                            .text_color(palette.components.nav_selected_fg),
                    )
                })
        })
        .collect::<Vec<_>>();
    let list = div()
        .id("token-menu")
        .absolute()
        .left(px(10.))
        .top(px(top))
        .w(px(if app.nav_expanded {
            theme::NAV_WIDTH - 20.
        } else {
            220.
        }))
        .p(px(INSET))
        .rounded(px(palette.shape.panel_radius))
        .bg(palette.surface1)
        .shadow(monzo.float_shadow())
        .text_size(theme::font(13.))
        .text_color(palette.ink)
        .occlude()
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .children(rows);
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

/// Feishu 皮肤侧栏：透出根视图的晨雾光晕 + 右缘发丝线；顶部「工作区」；导航项 38px 高、
/// 10px 圆角，选中为白纸卡片 + 主蓝图标 / 文字；底部 Token 入口为白纸卡片 + 彩色图标块。
fn feishu_nav(app: &ForkSyncApp, palette: &Palette, cx: &mut Context<ForkSyncApp>) -> AnyElement {
    let width = if app.nav_expanded {
        theme::NAV_WIDTH
    } else {
        theme::NAV_RAIL
    };
    div()
        .w(px(width))
        .h_full()
        .flex_shrink_0()
        .flex()
        .flex_col()
        .gap(px(4.))
        .px(px(8.))
        .py(px(10.))
        .border_r_1()
        .border_color(palette.hairline)
        .child(feishu_nav_header(app, palette, cx))
        .children(
            PAGES
                .iter()
                .map(|&page| feishu_nav_item(app, palette, page, cx)),
        )
        .child(div().flex_1())
        .child(feishu_token_footer(app, palette, cx))
        .into_any_element()
}

fn feishu_nav_header(
    app: &ForkSyncApp,
    palette: &Palette,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let expanded = app.nav_expanded;
    let toggle = div()
        .id("nav-toggle")
        .relative()
        .size(px(26.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(palette.shape.control_radius))
        .cursor_pointer()
        .text_color(palette.ink3)
        .hover(move |style| {
            style
                .bg(palette.feishu.map_or(palette.hover, |skin| skin.blue_wash))
                .text_color(palette.accent_ink)
        })
        .active(move |style| style.bg(palette.press))
        .tooltip(widgets::text_tooltip(if expanded {
            "收起导航"
        } else {
            "展开导航"
        }))
        .on_click(cx.listener(|this, _, window, cx| this.toggle_nav(window, cx)))
        .child(
            div()
                .relative()
                .flex_shrink_0()
                .child(icon_motion::moving_icon(
                    "nav-toggle",
                    IconName::Menu,
                    None,
                    Some(px(14.)),
                )),
        )
        .child(icon_motion::icon_probe("nav-toggle"));
    if expanded {
        div()
            .h(px(32.))
            .w_full()
            .flex()
            .items_center()
            .justify_between()
            .pl(px(8.))
            .pr(px(2.))
            .child(
                div()
                    .text_size(theme::font(12.))
                    .font_weight(FontWeight::MEDIUM)
                    .line_height(relative(1.2))
                    .text_color(palette.ink3)
                    .child("工作区"),
            )
            .child(toggle)
            .into_any_element()
    } else {
        div()
            .h(px(32.))
            .w_full()
            .flex()
            .items_center()
            .justify_center()
            .child(toggle)
            .into_any_element()
    }
}

fn feishu_nav_item(
    app: &ForkSyncApp,
    palette: &Palette,
    page: Page,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let selected = app.page == page;
    let expanded = app.nav_expanded;
    let control = SharedString::from(format!("nav-{}", page_label(page)));
    let foreground = if selected {
        palette.accent_ink
    } else {
        palette.ink2
    };
    let clear = palette.canvas.opacity(0.);
    div()
        .id(control.clone())
        .relative()
        .h(px(38.))
        .w_full()
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(9.))
        .rounded(px(10.))
        .border_1()
        .border_color(if selected {
            palette
                .feishu
                .map_or(palette.hairline, |skin| skin.card_border)
        } else {
            clear
        })
        .cursor_pointer()
        .text_color(foreground)
        .when(selected, |this| {
            this.bg(palette.surface1)
                .shadow(
                    palette
                        .feishu
                        .map_or(Vec::<BoxShadow>::new(), |skin| skin.card_shadow()),
                )
                .font_weight(FontWeight::MEDIUM)
        })
        .when(!selected, |this| {
            this.hover(move |style| {
                style
                    .bg(palette.feishu.map_or(palette.hover, |skin| skin.blue_wash))
                    .text_color(palette.ink)
            })
        })
        .active(move |style| style.bg(palette.press))
        .when(expanded, |this| this.px(px(10.)))
        .when(!expanded, |this| this.justify_center().px(px(0.)))
        .on_click(cx.listener(move |this, _, _, cx| this.set_page(page, cx)))
        .child(
            div()
                .relative()
                .flex_shrink_0()
                .child(icon_motion::moving_icon(
                    &control,
                    page_icon(page),
                    Some(foreground),
                    Some(px(16.)),
                )),
        )
        .when(expanded, |this| {
            this.child(
                div()
                    .whitespace_nowrap()
                    .text_size(theme::font(13.5))
                    .font_weight(if selected {
                        FontWeight::MEDIUM
                    } else {
                        theme::LABEL_WEIGHT
                    })
                    .child(page_label(page)),
            )
        })
        .child(icon_motion::icon_probe(&control))
        .into_any_element()
}

fn feishu_token_footer(
    app: &ForkSyncApp,
    palette: &Palette,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let palette = *palette;
    let name = app.active_token_name().unwrap_or("未选择 Token");
    let expanded = app.nav_expanded;
    let empty = app.vault.tokens.is_empty();
    let has_token = app.active_token_name().is_some();
    div()
        .id("nav-token-footer")
        .h(px(40.))
        .w_full()
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(8.))
        .rounded(px(10.))
        .border_1()
        .border_color(
            palette
                .feishu
                .map_or(palette.hairline, |skin| skin.card_border),
        )
        .bg(palette.surface1)
        .shadow(
            palette
                .feishu
                .map_or(Vec::<BoxShadow>::new(), |skin| skin.card_shadow()),
        )
        .cursor_pointer()
        .px(px(if expanded { 8. } else { 0. }))
        .when(!expanded, |this| this.justify_center())
        .hover(move |style| style.bg(palette.feishu.map_or(palette.hover, |skin| skin.blue_wash)))
        .active(move |style| style.bg(palette.press))
        .on_click(cx.listener(|this, _, _, cx| {
            if this.vault.tokens.is_empty() {
                this.set_page(Page::Tokens, cx);
            } else {
                this.toggle_token_menu(cx);
            }
        }))
        .child(widgets::feishu_tile(
            &palette,
            if has_token { 0 } else { 4 },
            IconName::KeyRound,
            24.,
        ))
        .when(expanded, |this| {
            this.child(
                div()
                    .min_w(px(0.))
                    .flex_1()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .text_size(theme::font(12.5))
                    .font_weight(if has_token {
                        FontWeight::MEDIUM
                    } else {
                        theme::LABEL_WEIGHT
                    })
                    .text_color(if has_token { palette.ink } else { palette.ink3 })
                    .child(name.to_owned()),
            )
        })
        .when(expanded && !empty, |this| {
            this.child(
                div().flex_shrink_0().child(
                    Icon::new(IconName::ChevronDown)
                        .size(px(12.))
                        .text_color(palette.ink3),
                ),
            )
        })
        .into_any_element()
}

/// Feishu Token 下拉：白纸浮层 + 发丝线 + 轻投影；当前项浅蓝底 + 主蓝文字与勾选。
fn feishu_token_menu(
    app: &ForkSyncApp,
    palette: &Palette,
    window: &mut Window,
    cx: &mut Context<ForkSyncApp>,
) -> Option<AnyElement> {
    const ROW: f32 = 34.;
    const INSET: f32 = 4.;
    const GAP: f32 = 6.;
    let palette = *palette;
    let feishu = palette.feishu.expect("feishu token menu");
    let viewport = window.viewport_size();
    let height = app.vault.tokens.len() as f32 * ROW + INSET * 2.;
    // 侧栏底部 10px 内边距 + 40px Token 入口 + 6px 间距。
    let top = f32::from(viewport.height) - 10. - 40. - GAP - height;
    let width = if app.nav_expanded {
        theme::NAV_WIDTH
    } else {
        theme::NAV_RAIL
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
                .rounded(px(palette.shape.menu_item_radius))
                .whitespace_nowrap()
                .text_size(theme::font(13.))
                .font_weight(if selected {
                    FontWeight::MEDIUM
                } else {
                    FontWeight::NORMAL
                })
                .text_color(if selected {
                    feishu.primary
                } else {
                    palette.ink2
                })
                .when(selected, |this| this.bg(feishu.blue_wash))
                .hover(move |style| style.bg(palette.hover).text_color(palette.ink))
                .active(move |style| style.bg(palette.press))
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
                            .size(px(14.))
                            .text_color(feishu.primary),
                    )
                })
        })
        .collect::<Vec<_>>();
    let list = div()
        .id("token-menu")
        .absolute()
        .left(px(8.))
        .top(px(top))
        .min_w(px(width - 16.))
        .max_w(px(280.))
        .p(px(INSET))
        .flex()
        .flex_col()
        .gap(px(2.))
        .border_1()
        .border_color(feishu.card_border)
        .rounded(px(palette.shape.menu_radius))
        .bg(palette.components.menu_bg)
        .shadow(feishu.float_shadow())
        .text_size(theme::font(13.))
        .text_color(palette.ink)
        .occlude()
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .children(rows);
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

/// TE 侧栏：机身灰条 + 三颗白面方键（当前键左上角 6pt 橙色 LED）+ 底部 Token 黑色小屏。
fn teenage_nav(app: &ForkSyncApp, palette: &Palette, cx: &mut Context<ForkSyncApp>) -> AnyElement {
    let Some(teenage) = palette.teenage else {
        return div().into_any_element();
    };
    let width = if app.nav_expanded {
        theme::NAV_WIDTH
    } else {
        theme::NAV_RAIL
    };
    div()
        .w(px(width))
        .h_full()
        .flex_shrink_0()
        .flex()
        .flex_col()
        .gap(px(6.))
        .px(px(8.))
        .py(px(10.))
        .border_r_1()
        .border_color(teenage.rule)
        .bg(teenage.body)
        .child(teenage_nav_header(app, palette, cx))
        .children(
            PAGES
                .iter()
                .map(|&page| teenage_nav_item(app, palette, page, cx)),
        )
        .child(div().flex_1())
        .child(teenage_token_footer(app, palette, cx))
        .into_any_element()
}

fn teenage_page_word(page: Page) -> &'static str {
    match page {
        Page::Repos => "repos",
        Page::Tokens => "tokens",
        Page::Settings => "settings",
    }
}

fn teenage_nav_header(
    app: &ForkSyncApp,
    palette: &Palette,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let expanded = app.nav_expanded;
    let toggle = div()
        .id("nav-toggle")
        .relative()
        .size(px(26.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(6.))
        .cursor_pointer()
        .text_color(palette.ink3)
        .hover(move |style| style.bg(palette.control_hover).text_color(palette.ink))
        .active(move |style| style.bg(palette.press))
        .tooltip(widgets::text_tooltip(if expanded {
            "收起导航"
        } else {
            "展开导航"
        }))
        .on_click(cx.listener(|this, _, window, cx| this.toggle_nav(window, cx)))
        .child(
            div()
                .relative()
                .flex_shrink_0()
                .child(icon_motion::moving_icon(
                    "nav-toggle",
                    IconName::Menu,
                    None,
                    Some(px(14.)),
                )),
        )
        .child(icon_motion::icon_probe("nav-toggle"));
    if expanded {
        div()
            .h(px(32.))
            .w_full()
            .flex()
            .items_center()
            .justify_between()
            .pl(px(4.))
            .pr(px(0.))
            .child(
                div()
                    .flex()
                    .items_baseline()
                    .gap(px(5.))
                    .child(
                        div()
                            .whitespace_nowrap()
                            .text_size(theme::font(12.))
                            .font_weight(FontWeight::NORMAL)
                            .line_height(relative(1.1))
                            .text_color(palette.ink)
                            .child("ST–1"),
                    )
                    .child(
                        div()
                            .whitespace_nowrap()
                            .text_size(theme::font(10.5))
                            .font_weight(FontWeight::LIGHT)
                            .line_height(relative(1.1))
                            .text_color(palette.ink2)
                            .child("sync"),
                    ),
            )
            .child(toggle)
            .into_any_element()
    } else {
        div()
            .h(px(32.))
            .w_full()
            .flex()
            .items_center()
            .justify_center()
            .child(toggle)
            .into_any_element()
    }
}

fn teenage_nav_item(
    app: &ForkSyncApp,
    palette: &Palette,
    page: Page,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let Some(teenage) = palette.teenage else {
        return div().into_any_element();
    };
    let selected = app.page == page;
    let expanded = app.nav_expanded;
    let control = SharedString::from(format!("nav-{}", page_label(page)));
    let foreground = if selected { palette.ink } else { palette.ink2 };
    let hover_bg = theme::mix(teenage.key_white, palette.ink, 0.05);
    div()
        .id(control.clone())
        .relative()
        .h(px(44.))
        .w_full()
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(8.))
        .rounded(px(palette.shape.control_radius))
        .bg(teenage.key_white)
        .shadow(vec![widgets::teenage_key_edge(teenage.key_edge, 1.5)])
        .cursor_pointer()
        .text_color(foreground)
        .when(selected, |this| {
            this.child(
                div()
                    .absolute()
                    .left(px(6.))
                    .top(px(6.))
                    .size(px(6.))
                    .rounded_full()
                    .bg(teenage.orange),
            )
        })
        .when(!selected, |this| {
            this.hover(move |style| style.bg(hover_bg).text_color(palette.ink))
        })
        .active(move |style| style.bg(teenage.body))
        .when(expanded, |this| this.px(px(10.)))
        .when(!expanded, |this| this.justify_center().px(px(0.)))
        .on_click(cx.listener(move |this, _, _, cx| this.set_page(page, cx)))
        .child(
            div()
                .relative()
                .flex_shrink_0()
                .child(icon_motion::moving_icon(
                    &control,
                    page_icon(page),
                    Some(foreground),
                    Some(px(16.)),
                )),
        )
        .when(expanded, |this| {
            this.child(
                div()
                    .min_w(px(0.))
                    .flex()
                    .flex_col()
                    .gap(px(1.))
                    .child(
                        div()
                            .whitespace_nowrap()
                            .text_size(theme::font(13.))
                            .font_weight(FontWeight::LIGHT)
                            .line_height(relative(1.1))
                            .child(page_label(page)),
                    )
                    .child(
                        div()
                            .whitespace_nowrap()
                            .text_size(theme::font(10.))
                            .font_weight(FontWeight::LIGHT)
                            .line_height(relative(1.1))
                            .text_color(if selected { palette.ink2 } else { palette.ink3 })
                            .child(teenage_page_word(page)),
                    ),
            )
        })
        .child(icon_motion::icon_probe(&control))
        .into_any_element()
}

/// 侧栏底部 Token 入口：一块黑色小屏，屏幕内等宽字显示当前 Token；当前有 Token 时亮橙点。
fn teenage_token_footer(
    app: &ForkSyncApp,
    palette: &Palette,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let Some(teenage) = palette.teenage else {
        return div().into_any_element();
    };
    let palette = *palette;
    let name = app.active_token_name().unwrap_or("未选择 Token");
    let expanded = app.nav_expanded;
    let empty = app.vault.tokens.is_empty();
    let has_token = app.active_token_name().is_some();
    let screen = div()
        .id("nav-token-footer")
        .h(px(if expanded { 44. } else { 34. }))
        .w_full()
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(6.))
        .rounded(px(10.))
        .bg(teenage.screen)
        .cursor_pointer()
        .px(px(if expanded { 8. } else { 0. }))
        .when(!expanded, |this| this.justify_center())
        .on_click(cx.listener(|this, _, _, cx| {
            if this.vault.tokens.is_empty() {
                this.set_page(Page::Tokens, cx);
            } else {
                this.toggle_token_menu(cx);
            }
        }));
    let screen = if expanded {
        screen
            .child(
                div()
                    .min_w(px(0.))
                    .flex_1()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(4.))
                            .font_family(theme::mono())
                            .text_size(theme::font(8.5))
                            .line_height(relative(1.))
                            .text_color(teenage.screen_dim)
                            .child("token")
                            .when(has_token, |this| {
                                this.child(div().size(px(4.)).rounded_full().bg(teenage.orange))
                            }),
                    )
                    .child(
                        div()
                            .min_w(px(0.))
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_ellipsis()
                            .font_family(theme::mono())
                            .text_size(theme::font(10.5))
                            .line_height(relative(1.1))
                            .text_color(if has_token {
                                teenage.screen_ink
                            } else {
                                teenage.screen_dim
                            })
                            .child(name.to_owned()),
                    ),
            )
            .when(!empty, |this| {
                this.child(
                    div().flex_shrink_0().child(
                        Icon::new(IconName::ChevronDown)
                            .size(px(12.))
                            .text_color(teenage.screen_dim),
                    ),
                )
            })
    } else {
        screen.child(
            Icon::new(IconName::KeyRound)
                .size(px(14.))
                .text_color(if has_token {
                    teenage.screen_ink
                } else {
                    teenage.screen_dim
                }),
        )
    };
    let _ = palette;
    screen.into_any_element()
}

/// TE Token 下拉：白纸浮层 + 发丝线 + 10pt 圆角，无投影；当前项以机身灰行 + 橙点标出。
fn teenage_token_menu(
    app: &ForkSyncApp,
    palette: &Palette,
    window: &mut Window,
    cx: &mut Context<ForkSyncApp>,
) -> Option<AnyElement> {
    const ROW: f32 = 30.;
    const INSET: f32 = 4.;
    const GAP: f32 = 6.;
    let palette = *palette;
    let teenage = palette.teenage?;
    let viewport = window.viewport_size();
    let height = app.vault.tokens.len() as f32 * ROW + INSET * 2.;
    // 侧栏底部 10px 内边距 + 44px Token 小屏 + 6px 间距。
    let top = f32::from(viewport.height) - 10. - 44. - GAP - height;
    let width = if app.nav_expanded {
        theme::NAV_WIDTH
    } else {
        theme::NAV_RAIL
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
                .h(px(ROW))
                .px(px(8.))
                .flex()
                .flex_shrink_0()
                .items_center()
                .gap(px(7.))
                .rounded(px(palette.shape.menu_item_radius))
                .whitespace_nowrap()
                .text_size(theme::font(12.5))
                .font_weight(FontWeight::LIGHT)
                .text_color(if selected { palette.ink } else { palette.ink2 })
                .when(selected, |this| this.bg(teenage.body))
                .hover(move |style| style.bg(palette.hover).text_color(palette.ink))
                .active(move |style| style.bg(palette.press))
                .on_click(cx.listener(move |this, _, _, cx| this.activate_token(&id, cx)))
                .child(
                    div()
                        .size(px(6.))
                        .flex_shrink_0()
                        .rounded_full()
                        .bg(if selected {
                            teenage.orange
                        } else {
                            palette.canvas.opacity(0.)
                        }),
                )
                .child(
                    div()
                        .min_w(px(0.))
                        .flex_1()
                        .overflow_hidden()
                        .text_ellipsis()
                        .child(token.name.clone()),
                )
        })
        .collect::<Vec<_>>();
    let list = div()
        .id("token-menu")
        .absolute()
        .left(px(8.))
        .top(px(top))
        .min_w(px(width - 16.))
        .max_w(px(280.))
        .p(px(INSET))
        .flex()
        .flex_col()
        .gap(px(2.))
        .border_1()
        .border_color(teenage.rule)
        .rounded(px(palette.shape.menu_radius))
        .bg(palette.flyout)
        .text_size(theme::font(12.5))
        .text_color(palette.ink)
        .occlude()
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .children(rows);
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

/// Apple 皮肤侧栏：26pt 悬浮玻璃面板（展开 inset 10 / 收起 inset 3），
/// 选中项用组件令牌的墨色胶囊，底部 Token 入口为玻璃胶囊。
fn apple_nav(app: &ForkSyncApp, palette: &Palette, cx: &mut Context<ForkSyncApp>) -> AnyElement {
    let expanded = app.nav_expanded;
    let width = if expanded {
        theme::NAV_WIDTH
    } else {
        theme::NAV_RAIL
    };
    let inset = if expanded { 10. } else { 3. };
    let pad = if expanded { 8. } else { 3. };
    let content = div()
        .w_full()
        .h_full()
        .flex()
        .flex_col()
        .gap(px(4.))
        .p(px(pad))
        .child(apple_nav_header(app, palette, cx))
        .children(
            PAGES
                .iter()
                .map(|&page| apple_nav_item(app, palette, page, cx)),
        )
        .child(div().flex_1())
        .child(apple_token_footer(app, palette, cx));
    let panel = palette.glass_bar(content, palette.card_radius());
    div()
        .w(px(width))
        .h_full()
        .flex_shrink_0()
        .pl(px(inset))
        .pr(px(inset))
        .pt(px(2.))
        .pb(px(8.))
        .child(panel)
        .into_any_element()
}

fn apple_nav_header(
    app: &ForkSyncApp,
    palette: &Palette,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let expanded = app.nav_expanded;
    let palette = *palette;
    let toggle = div()
        .id("nav-toggle")
        .relative()
        .size(px(32.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(999.))
        .cursor_pointer()
        .text_color(palette.ink2)
        .hover(move |style| style.bg(palette.hover).text_color(palette.ink))
        .active(move |style| style.bg(palette.press))
        .tooltip(widgets::text_tooltip(if expanded {
            "收起导航"
        } else {
            "展开导航"
        }))
        .on_click(cx.listener(|this, _, window, cx| this.toggle_nav(window, cx)))
        .child(
            div()
                .relative()
                .flex_shrink_0()
                .child(icon_motion::moving_icon(
                    "nav-toggle",
                    IconName::Menu,
                    None,
                    Some(px(16.)),
                )),
        )
        .child(icon_motion::icon_probe("nav-toggle"));
    if expanded {
        div()
            .h(px(36.))
            .w_full()
            .flex()
            .items_center()
            .justify_between()
            .pl(px(12.))
            .pr(px(2.))
            .child(
                div()
                    .text_size(theme::font(12.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(palette.ink3)
                    .child("工作区"),
            )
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
    }
}

fn apple_nav_item(
    app: &ForkSyncApp,
    palette: &Palette,
    page: Page,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let selected = app.page == page;
    let expanded = app.nav_expanded;
    let palette = *palette;
    let cp = palette.components;
    let control = SharedString::from(format!("nav-{}", page_label(page)));
    let foreground = if selected {
        cp.nav_selected_fg
    } else {
        palette.ink2
    };
    let clear = palette.canvas.opacity(0.);
    div()
        .id(control.clone())
        .relative()
        .h(px(36.))
        .w_full()
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(10.))
        .rounded(px(palette.shape.control_radius))
        .border_1()
        .border_color(if selected {
            cp.nav_selected_border
        } else {
            clear
        })
        .when(selected, |this| this.bg(cp.nav_selected_bg))
        .when(!selected, |this| {
            this.hover(move |style| style.bg(palette.hover).text_color(palette.ink))
        })
        .active(move |style| {
            style.bg(if selected {
                cp.nav_selected_bg
            } else {
                palette.press
            })
        })
        .cursor_pointer()
        .text_color(foreground)
        .when(expanded, |this| this.px(px(12.)))
        .when(!expanded, |this| this.justify_center().px(px(0.)))
        .on_click(cx.listener(move |this, _, _, cx| this.set_page(page, cx)))
        .child(
            div()
                .relative()
                .flex_shrink_0()
                .child(icon_motion::moving_icon(
                    &control,
                    page_icon(page),
                    Some(foreground),
                    Some(px(16.)),
                )),
        )
        .when(expanded, |this| {
            this.child(
                div()
                    .whitespace_nowrap()
                    .text_size(theme::font(13.))
                    .font_weight(if selected {
                        FontWeight::MEDIUM
                    } else {
                        theme::LABEL_WEIGHT
                    })
                    .child(page_label(page)),
            )
        })
        .child(icon_motion::icon_probe(&control))
        .into_any_element()
}

fn apple_token_footer(
    app: &ForkSyncApp,
    palette: &Palette,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let palette = *palette;
    let name = app.active_token_name().unwrap_or("未选择 Token");
    let expanded = app.nav_expanded;
    let empty = app.vault.tokens.is_empty();
    let has_token = app.active_token_name().is_some();
    div()
        .id("nav-token-footer")
        .h(px(36.))
        .w_full()
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(10.))
        .rounded(px(palette.shape.control_radius))
        .border_1()
        .border_color(palette.glass_rim_bottom)
        .bg(palette.glass)
        .shadow(vec![BoxShadow {
            color: palette.glass_rim_top,
            offset: point(px(0.), px(1.)),
            blur_radius: px(0.),
            spread_radius: px(0.),
            inset: true,
        }])
        .cursor_pointer()
        .px(px(if expanded { 12. } else { 0. }))
        .when(!expanded, |this| this.justify_center())
        .hover(move |style| style.bg(palette.glass_hover))
        .active(move |style| style.bg(palette.glass_press))
        .on_click(cx.listener(|this, _, _, cx| {
            if this.vault.tokens.is_empty() {
                this.set_page(Page::Tokens, cx);
            } else {
                this.toggle_token_menu(cx);
            }
        }))
        .child(widgets::dot(
            if has_token {
                palette.jade
            } else {
                palette.ink3
            },
            7.,
        ))
        .when(expanded, |this| {
            this.child(
                div()
                    .min_w(px(0.))
                    .flex_1()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .text_size(theme::font(12.5))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(palette.ink)
                    .child(name.to_owned()),
            )
        })
        .when(expanded && !empty, |this| {
            this.child(
                div().flex_shrink_0().child(
                    Icon::new(IconName::ChevronDown)
                        .size(px(12.))
                        .text_color(palette.ink3),
                ),
            )
        })
        .into_any_element()
}

/// Apple 皮肤的 Token 下拉：20pt 圆角浮层、34px 行高、当前项 tile 胶囊与勾选。
fn apple_token_menu(
    app: &ForkSyncApp,
    palette: &Palette,
    window: &mut Window,
    cx: &mut Context<ForkSyncApp>,
) -> Option<AnyElement> {
    const ROW: f32 = 34.;
    const INSET: f32 = 6.;
    const GAP: f32 = 6.;
    let palette = *palette;
    let expanded = app.nav_expanded;
    let width = if expanded {
        theme::NAV_WIDTH
    } else {
        theme::NAV_RAIL
    };
    let inset = if expanded { 10. } else { 3. };
    let panel_pad = if expanded { 8. } else { 3. };
    let viewport = window.viewport_size();
    let height = app.vault.tokens.len() as f32 * (ROW + 2.) + INSET * 2.;
    // 外层 pb 8 + 面板内 padding + 36px Token 入口 + 6px 间距。
    let top = (f32::from(viewport.height) - 8. - panel_pad - 36. - GAP - height).max(8.);
    let menu_w = (width - inset * 2.).clamp(160., 280.);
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
                .rounded(px(12.))
                .border_1()
                .border_color(if selected {
                    palette.hairline
                } else {
                    palette.canvas.opacity(0.)
                })
                .when(selected, |this| this.bg(palette.surface2))
                .whitespace_nowrap()
                .text_size(theme::font(13.))
                .font_weight(if selected {
                    FontWeight::MEDIUM
                } else {
                    theme::LABEL_WEIGHT
                })
                .text_color(if selected { palette.ink } else { palette.ink2 })
                .hover(move |style| style.bg(palette.surface2).text_color(palette.ink))
                .active(move |style| style.bg(palette.press))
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
                            .size(px(14.))
                            .text_color(palette.ink),
                    )
                })
        })
        .collect::<Vec<_>>();
    let list = div()
        .id("token-menu")
        .absolute()
        .left(px(inset))
        .top(px(top))
        .w(px(menu_w))
        .p(px(INSET))
        .flex()
        .flex_col()
        .gap(px(2.))
        .border_1()
        .border_color(palette.hairline_strong)
        .rounded(px(palette.shape.menu_radius))
        .bg(theme::blend_over(palette.canvas, palette.flyout))
        .shadow(vec![
            BoxShadow::new(px(0.), px(8.), palette.shadow_strong).blur_radius(px(24.)),
            BoxShadow {
                color: palette.rim_top,
                offset: point(px(0.), px(1.)),
                blur_radius: px(0.),
                spread_radius: px(0.),
                inset: true,
            },
        ])
        .text_size(theme::font(13.))
        .text_color(palette.ink)
        .occlude()
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .children(rows);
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

/// 侧栏底部的当前 Token 入口：surface-1 小面板，点击展开/收起 Token 列表。
fn token_footer(app: &ForkSyncApp, palette: &Palette, cx: &mut Context<ForkSyncApp>) -> AnyElement {
    let name = app.active_token_name().unwrap_or("未选择 Token");
    let expanded = app.nav_expanded;
    let empty = app.vault.tokens.is_empty();
    let has_token = app.active_token_name().is_some();
    div()
        .id("nav-token-footer")
        .h(px(FOOTER_HEIGHT))
        .w_full()
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(7.))
        .rounded(px(palette.shape.control_radius))
        .border_1()
        .border_color(palette.hairline)
        .bg(palette.surface1)
        .cursor_pointer()
        .px(px(if expanded { 9. } else { 0. }))
        .when(!expanded, |this| this.justify_center())
        .hover(move |style| style.bg(palette.surface2))
        .on_click(cx.listener(|this, _, _, cx| {
            if this.vault.tokens.is_empty() {
                this.set_page(Page::Tokens, cx);
            } else {
                this.toggle_token_menu(cx);
            }
        }))
        .child(widgets::dot(
            if has_token { palette.ok } else { palette.ink3 },
            6.,
        ))
        .when(expanded, |this| {
            this.child(
                div()
                    .min_w_0()
                    .flex_1()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .text_size(theme::font(12.))
                    .text_color(if has_token {
                        palette.ink2
                    } else {
                        palette.ink3
                    })
                    .child(name.to_owned()),
            )
        })
        .when(expanded && !empty, |this| {
            this.child(
                div().flex_shrink_0().child(
                    Icon::new(IconName::ChevronDown)
                        .size(px(12.))
                        .text_color(palette.ink3),
                ),
            )
        })
        .into_any_element()
}

/// 侧栏底部 Token 下拉列表：surface-1 面板、12px 圆角、30px 行高、
/// 6px 行圆角，当前项以 surface-2 胶囊与勾选标记标出。
/// Playdate 侧栏：明黄机身底 + 右缘 2pt 丝印墨线；三颗键帽导航（选中 = 按下去的墨黑键 + 黄字，
/// 未选 = 黄面键帽 + 底部 4pt 墨黑厚度）；底部一小块反射屏显示当前 Token。
fn playdate_nav(app: &ForkSyncApp, palette: &Palette, cx: &mut Context<ForkSyncApp>) -> AnyElement {
    let Some(pd) = palette.playdate else {
        return div().into_any_element();
    };
    let width = if app.nav_expanded {
        theme::NAV_WIDTH
    } else {
        theme::NAV_RAIL
    };
    div()
        .w(px(width))
        .h_full()
        .flex_shrink_0()
        .flex()
        .flex_col()
        .gap(px(10.))
        .px(px(8.))
        .py(px(10.))
        .border_r_2()
        .border_color(pd.ink)
        .bg(pd.body)
        .child(playdate_nav_header(app, palette, cx))
        .children(
            PAGES
                .iter()
                .map(|&page| playdate_nav_item(app, palette, page, cx)),
        )
        .child(div().flex_1())
        .child(playdate_token_footer(app, palette, cx))
        .into_any_element()
}

fn playdate_nav_header(
    app: &ForkSyncApp,
    palette: &Palette,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let Some(pd) = palette.playdate else {
        return div().into_any_element();
    };
    let expanded = app.nav_expanded;
    let toggle = div()
        .id("nav-toggle")
        .size(px(28.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(6.))
        .border_2()
        .border_color(pd.ink)
        .bg(pd.body)
        .cursor_pointer()
        .text_color(pd.ink)
        .tooltip(widgets::text_tooltip(if expanded {
            "收起导航"
        } else {
            "展开导航"
        }))
        .on_click(cx.listener(|this, _, window, cx| this.toggle_nav(window, cx)))
        .child(
            div()
                .relative()
                .flex_shrink_0()
                .child(icon_motion::moving_icon(
                    "nav-toggle",
                    IconName::Menu,
                    Some(pd.ink),
                    Some(px(14.)),
                )),
        )
        .child(icon_motion::icon_probe("nav-toggle"));
    if expanded {
        div()
            .h(px(30.))
            .w_full()
            .flex()
            .items_center()
            .justify_between()
            .pl(px(4.))
            .child(
                div()
                    .text_size(theme::font(12.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(pd.ink)
                    .child("导航"),
            )
            .child(toggle)
            .into_any_element()
    } else {
        div()
            .h(px(30.))
            .w_full()
            .flex()
            .items_center()
            .justify_center()
            .child(toggle)
            .into_any_element()
    }
}

fn playdate_nav_item(
    app: &ForkSyncApp,
    palette: &Palette,
    page: Page,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let Some(pd) = palette.playdate else {
        return div().into_any_element();
    };
    let selected = app.page == page;
    let expanded = app.nav_expanded;
    let control = SharedString::from(format!("nav-{}", page_label(page)));
    let icon = page_icon(page);
    let face = if expanded {
        crate::ui::playdate::keycap_face(palette, page_label(page), Some(icon), selected).w_full()
    } else {
        crate::ui::playdate::keycap_face(palette, "", Some(icon), selected)
            .w(px(36.))
            .px(px(0.))
    };
    let item = div()
        .id(control.clone())
        .w_full()
        .relative()
        .flex()
        .items_center()
        .cursor_pointer()
        .when(expanded, |this| this.justify_start())
        .when(!expanded, |this| this.justify_center())
        .hover(move |style| style.opacity(0.88))
        .on_click(cx.listener(move |this, _, _, cx| this.set_page(page, cx)))
        .child(face)
        .child(icon_motion::icon_probe(&control));
    let _ = pd;
    item.into_any_element()
}

/// 侧栏底部 Token 入口：一小块反射屏，显示像素黑标签与当前 Token 名。
fn playdate_token_footer(
    app: &ForkSyncApp,
    palette: &Palette,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let Some(pd) = palette.playdate else {
        return div().into_any_element();
    };
    let name = app.active_token_name().unwrap_or("未选择 Token");
    let expanded = app.nav_expanded;
    let empty = app.vault.tokens.is_empty();
    let mut screen = div()
        .id("nav-token-footer")
        .h(px(if expanded { 46. } else { 36. }))
        .w_full()
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(6.))
        .rounded(px(8.))
        .border_2()
        .border_color(pd.ink)
        .bg(pd.screen)
        .cursor_pointer()
        .px(px(if expanded { 8. } else { 0. }))
        .when(!expanded, |this| this.justify_center())
        .on_click(cx.listener(|this, _, _, cx| {
            if this.vault.tokens.is_empty() {
                this.set_page(Page::Tokens, cx);
            } else {
                this.toggle_token_menu(cx);
            }
        }));
    screen = if expanded {
        screen
            .child(
                div()
                    .min_w(px(0.))
                    .flex_1()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(
                        div()
                            .text_size(theme::font(10.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .line_height(relative(1.))
                            .text_color(pd.pixel)
                            .child("TOKEN"),
                    )
                    .child(
                        div()
                            .min_w(px(0.))
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_ellipsis()
                            .text_size(theme::font(12.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .line_height(relative(1.15))
                            .text_color(pd.pixel)
                            .child(name.to_owned()),
                    ),
            )
            .when(!empty, |this| {
                this.child(
                    Icon::new(IconName::ChevronDown)
                        .size(px(12.))
                        .text_color(pd.pixel),
                )
            })
    } else {
        screen.child(
            Icon::new(IconName::KeyRound)
                .size(px(15.))
                .text_color(pd.pixel),
        )
    };
    screen.into_any_element()
}

/// Playdate Token 下拉：明黄线稿浮层 + 2pt 描边 + 抖动硬投影；当前项为墨黑反白条 + 黄字。
fn playdate_token_menu(
    app: &ForkSyncApp,
    palette: &Palette,
    window: &mut Window,
    cx: &mut Context<ForkSyncApp>,
) -> Option<AnyElement> {
    const ROW: f32 = 32.;
    const INSET: f32 = 4.;
    const GAP: f32 = 8.;
    let palette = *palette;
    let pd = palette.playdate?;
    let viewport = window.viewport_size();
    let height = app.vault.tokens.len() as f32 * ROW + INSET * 2.;
    // 侧栏底部 10px 内边距 + 46px Token 小屏 + 8px 间距。
    let top = f32::from(viewport.height) - 10. - 46. - GAP - height;
    let width = if app.nav_expanded {
        theme::NAV_WIDTH
    } else {
        theme::NAV_RAIL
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
                .h(px(ROW))
                .px(px(9.))
                .flex()
                .flex_shrink_0()
                .items_center()
                .gap(px(7.))
                .rounded(px(4.))
                .whitespace_nowrap()
                .text_size(theme::font(13.))
                .font_weight(if selected {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::NORMAL
                })
                .text_color(if selected { pd.body } else { pd.ink })
                .when(selected, |this| this.bg(pd.ink))
                .when(!selected, |this| {
                    this.hover(move |style| style.opacity(0.72))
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
        })
        .collect::<Vec<_>>();
    let panel = div()
        .id("token-menu")
        .min_w(px(width - 16.))
        .max_w(px(280.))
        .p(px(INSET))
        .flex()
        .flex_col()
        .gap(px(2.))
        .child(crate::ui::playdate::sheet(
            &palette,
            div().flex().flex_col().gap(px(2.)).children(rows),
        ));
    let list = div()
        .absolute()
        .left(px(8.))
        .top(px(top))
        .text_size(theme::font(13.))
        .text_color(pd.ink)
        .occlude()
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .child(panel);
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

pub fn render_token_menu(
    app: &ForkSyncApp,
    window: &mut Window,
    cx: &mut Context<ForkSyncApp>,
) -> Option<AnyElement> {
    if !app.token_menu_open || app.vault.tokens.is_empty() {
        return None;
    }
    const ROW: f32 = 30.;
    const INSET: f32 = 4.;
    const GAP: f32 = 6.;
    let palette = Palette::current(cx);
    if palette.amie.is_some() {
        return crate::ui::amie_pages::token_menu(app, &palette, window, cx);
    }
    if palette.procreate.is_some() {
        return crate::ui::procreate_shell::token_menu(app, &palette, window, cx);
    }
    if palette.tailscale.is_some() {
        return crate::ui::tailscale_shell::token_menu(app, &palette, window, cx);
    }
    if palette.playstation.is_some() {
        return crate::ui::playstation_shell::token_menu(app, &palette, window, cx);
    }
    if palette.playdate.is_some() {
        return playdate_token_menu(app, &palette, window, cx);
    }
    if palette.ikea.is_some() {
        return ikea_token_menu(app, &palette, window, cx);
    }
    if palette.monzo.is_some() {
        return monzo_token_menu(app, &palette, window, cx);
    }
    if palette.remarkable.is_some() {
        return remarkable_token_menu(app, &palette, window, cx);
    }
    if palette.nomos.is_some() {
        return nomos_token_menu(app, &palette, window, cx);
    }
    if palette.glass_effect {
        return apple_token_menu(app, &palette, window, cx);
    }
    if palette.figma.is_some() {
        return figma_token_menu(app, &palette, window, cx);
    }
    if palette.framework.is_some() {
        return framework_token_menu(app, &palette, window, cx);
    }
    if palette.feishu.is_some() {
        return feishu_token_menu(app, &palette, window, cx);
    }
    if palette.teenage.is_some() {
        return teenage_token_menu(app, &palette, window, cx);
    }
    let flat = palette.shape.flat;
    let selected_bg = if flat {
        palette.action
    } else {
        palette.surface2
    };
    let selected_fg = if flat { palette.on_action } else { palette.ink };
    let row_hover = if flat {
        palette.surface1
    } else {
        palette.hover
    };
    let viewport = window.viewport_size();
    // 与 nav 布局一致：底部 8px 内边距 + 34px 入口，菜单贴在其上方 6px。
    let height = app.vault.tokens.len() as f32 * ROW + INSET * 2.;
    let top = f32::from(viewport.height) - 8. - FOOTER_HEIGHT - GAP - height;
    let width = if app.nav_expanded {
        theme::NAV_WIDTH
    } else {
        theme::NAV_RAIL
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
                .px(px(8.))
                .flex()
                .flex_shrink_0()
                .items_center()
                .gap(px(7.))
                .rounded(px(palette.shape.menu_item_radius))
                .whitespace_nowrap()
                .text_size(theme::font(13.))
                .text_color(if selected { selected_fg } else { palette.ink2 })
                .when(selected, |this| this.bg(selected_bg))
                .hover(move |style| style.bg(row_hover).text_color(palette.ink))
                .active(move |style| style.bg(palette.press))
                .on_click(cx.listener(move |this, _, _, cx| this.activate_token(&id, cx)))
                .child(
                    div()
                        .min_w_0()
                        .flex_1()
                        .overflow_hidden()
                        .text_ellipsis()
                        .child(token.name.clone()),
                )
                .when(selected, |this| {
                    this.child(
                        Icon::new(IconName::Check)
                            .size(px(13.))
                            .text_color(selected_fg),
                    )
                })
        })
        .collect::<Vec<_>>();
    let list = div()
        .id("token-menu")
        .absolute()
        .left(px(8.))
        .top(px(top))
        .min_w(px(width - 16.))
        .max_w(px(280.))
        .p(px(INSET))
        .border_1()
        .border_color(palette.hairline_strong)
        .rounded(px(palette.shape.menu_radius))
        // 与菜单一致：不透明面板 + 阴影，避免盖在内容上时透底。
        .bg(if flat {
            palette.flyout
        } else {
            palette.surface1
        })
        .when(!flat, |this| this.shadow_lg())
        .text_size(theme::font(13.))
        .text_color(palette.ink)
        .occlude()
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .children(rows);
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
