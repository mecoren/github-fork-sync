//! Procreate-inspired 皮肤的外壳：标题栏、侧栏、Token 菜单、页脚与 Toast。
//!
//! 只借鉴色彩、字体、圆角与排版语言，不使用 Procreate 的商标、Logo 或业务素材。

use gpui_kit::assets::IconName;
use gpui_kit::component::{Icon, input::Input};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use gfs_settings::Page;

use crate::{
    app::{ForkSyncApp, page_icon, page_label},
    theme::{self, Palette},
    ui::{procreate, widgets},
};

const PAGES: [Page; 3] = [Page::Repos, Page::Tokens, Page::Settings];

fn drag_strip() -> Div {
    div()
        .flex_1()
        .min_w(px(0.))
        .h_full()
        .window_control_area(WindowControlArea::Drag)
}

pub fn titlebar(
    app: &ForkSyncApp,
    palette: &Palette,
    window: &mut Window,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let Some(p) = palette.procreate else {
        return div().into_any_element();
    };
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
    let token = app.active_token_name().unwrap_or("未选择 Token");
    let has_token = app.active_token_name().is_some();
    div()
        .id("title-bar")
        .h(px(theme::TITLEBAR_HEIGHT))
        .flex_shrink_0()
        .flex()
        .items_center()
        .bg(p.chrome)
        .border_b_1()
        .border_color(p.hair)
        .font_family(procreate::sans())
        .child(
            div()
                .h_full()
                .flex_shrink_0()
                .flex()
                .items_center()
                .gap(px(9.))
                .pl(px(14.))
                .pr(px(8.))
                .window_control_area(WindowControlArea::Drag)
                .child(procreate::app_tile(palette, IconName::GitFork, 26., false))
                .child(
                    div()
                        .whitespace_nowrap()
                        .text_size(theme::font(13.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(p.ink)
                        .child("图库"),
                )
                .child(
                    div()
                        .whitespace_nowrap()
                        .text_size(theme::font(12.))
                        .text_color(p.ink2)
                        .child("Fork 同步"),
                ),
        )
        .child(center)
        .child(
            div()
                .h_full()
                .flex_shrink_0()
                .flex()
                .items_center()
                .gap(px(10.))
                .pr(px(8.))
                .child(
                    div()
                        .id("procreate-titlebar-token")
                        .max_w(px(164.))
                        .h(px(28.))
                        .px(px(10.))
                        .flex()
                        .items_center()
                        .gap(px(7.))
                        .overflow_hidden()
                        .rounded(px(palette.shape.control_radius))
                        .border_1()
                        .border_color(p.hair)
                        .bg(p.panel)
                        .whitespace_nowrap()
                        .cursor_pointer()
                        .text_size(theme::font(12.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(if has_token { p.ink } else { p.ink2 })
                        .hover(move |style| style.bg(p.row_hover))
                        .tooltip(widgets::text_tooltip("查看与管理 Token"))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.set_page(Page::Tokens, cx);
                        }))
                        .child(
                            div()
                                .size(px(6.))
                                .flex_shrink_0()
                                .rounded_full()
                                .bg(if has_token { p.blue } else { p.ink3 }),
                        )
                        .child(
                            div()
                                .min_w(px(0.))
                                .overflow_hidden()
                                .text_ellipsis()
                                .child(token.to_owned()),
                        ),
                )
                .child(procreate::current_color_dot(palette, 22.)),
        )
        .child(crate::ui::titlebar::caption_cluster(palette, window, cx))
        .into_any_element()
}

fn search_box(
    app: &ForkSyncApp,
    palette: &Palette,
    window: &Window,
    cx: &mut Context<ForkSyncApp>,
) -> impl IntoElement {
    let width = (window.viewport_size().width * 0.3).clamp(px(200.), px(420.));
    let placeholder = "搜索仓库…";
    let filled = !app.query.trim().is_empty();
    let (empty, focused) = {
        let state = app.search_input.read(cx);
        (
            state.value().is_empty(),
            state.focus_handle(cx).is_focused(window),
        )
    };
    widgets::input_face(
        "toolbar-search",
        palette,
        focused,
        filled,
        empty.then_some((placeholder, px(34.), px(12.))),
        Input::new(&app.search_input)
            .cleanable(true)
            .appearance(false)
            .h_full()
            .pl(px(9.))
            .gap(px(8.))
            .text_size(theme::font(13.))
            .aria_label(placeholder)
            .prefix(
                Icon::new(IconName::Search)
                    .size(px(14.))
                    .text_color(if filled { palette.ink } else { palette.ink3 }),
            ),
    )
    .w(width)
}

pub fn nav(app: &ForkSyncApp, palette: &Palette, cx: &mut Context<ForkSyncApp>) -> AnyElement {
    let Some(p) = palette.procreate else {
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
        .rounded(px(6.))
        .cursor_pointer()
        .text_color(p.ink2)
        .hover(move |style| style.bg(p.row_hover).text_color(p.ink))
        .tooltip(widgets::text_tooltip(if expanded {
            "收起导航"
        } else {
            "展开导航"
        }))
        .on_click(cx.listener(|this, _, window, cx| this.toggle_nav(window, cx)))
        .child(Icon::new(IconName::Menu).size(px(15.)));
    let header = if expanded {
        div()
            .h(px(38.))
            .w_full()
            .flex()
            .items_center()
            .justify_between()
            .pl(px(10.))
            .pr(px(2.))
            .child(
                div()
                    .font_family(procreate::sans())
                    .text_size(theme::font(12.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(p.ink2)
                    .child("工具"),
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
        .gap(px(4.))
        .px(px(if expanded { 10. } else { 6. }))
        .pt(px(8.))
        .pb(px(10.))
        .bg(p.bg)
        .font_family(procreate::sans())
        .child(header)
        .children(
            PAGES
                .into_iter()
                .map(|page| nav_item(app, palette, page, cx)),
        )
        .child(div().flex_1())
        .child(token_footer(app, palette, cx))
        .into_any_element()
}

fn nav_item(
    app: &ForkSyncApp,
    palette: &Palette,
    page: Page,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let Some(p) = palette.procreate else {
        return div().into_any_element();
    };
    let selected = app.page == page;
    let expanded = app.nav_expanded;
    let control = SharedString::from(format!("nav-{}", page_label(page)));
    let fg = if selected { p.on_blue } else { p.ink2 };
    div()
        .id(control)
        .h(px(if expanded { 42. } else { 40. }))
        .w_full()
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(10.))
        .rounded(px(palette.shape.control_radius))
        .cursor_pointer()
        .text_color(fg)
        .when(selected, |this| this.bg(p.row_selected))
        .when(expanded, |this| this.pl(px(12.)).pr(px(10.)))
        .when(!expanded, |this| this.justify_center().px(px(0.)))
        .when(!selected, |this| {
            this.hover(move |style| style.bg(p.row_hover).text_color(p.ink))
        })
        .on_click(cx.listener(move |this, _, _, cx| this.set_page(page, cx)))
        .child(
            Icon::new(page_icon(page))
                .size(px(17.))
                .flex_shrink_0()
                .text_color(fg),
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
            .when(page == Page::Repos, |this| {
                this.child(
                    procreate::tabular(div())
                        .ml(px(-3.))
                        .text_size(theme::font(11.5))
                        .text_color(if selected {
                            p.on_blue.opacity(0.76)
                        } else {
                            p.ink3
                        })
                        .child(app.repos.len().to_string()),
                )
            })
        })
        .into_any_element()
}

fn token_footer(app: &ForkSyncApp, palette: &Palette, cx: &mut Context<ForkSyncApp>) -> AnyElement {
    let Some(p) = palette.procreate else {
        return div().into_any_element();
    };
    let name = app.active_token_name().unwrap_or("添加 Token");
    let expanded = app.nav_expanded;
    let has_token = app.active_token_name().is_some();
    div()
        .w_full()
        .flex()
        .justify_center()
        .child(
            div()
                .id("nav-token-footer")
                .h(px(if expanded { 44. } else { 40. }))
                .when(expanded, |this| this.w_full().px(px(12.)))
                .when(!expanded, |this| this.w(px(40.)))
                .flex()
                .flex_shrink_0()
                .items_center()
                .justify_center()
                .gap(px(8.))
                .cursor_pointer()
                .rounded(px(palette.shape.control_radius))
                .border_1()
                .border_color(p.hair)
                .bg(p.chrome)
                .hover(move |style| style.bg(p.panel))
                .on_click(cx.listener(|this, _, _, cx| {
                    if this.vault.tokens.is_empty() {
                        this.set_page(Page::Tokens, cx);
                    } else {
                        this.toggle_token_menu(cx);
                    }
                }))
                .when(!expanded, |this| {
                    this.child(
                        Icon::new(IconName::KeyRound)
                            .size(px(16.))
                            .text_color(if has_token { p.stroke } else { p.ink2 }),
                    )
                })
                .when(expanded, |this| {
                    this.child(
                        div()
                            .size(px(7.))
                            .flex_shrink_0()
                            .rounded_full()
                            .bg(if has_token { p.blue } else { p.ink3 }),
                    )
                    .child(
                        div()
                            .min_w(px(0.))
                            .flex_1()
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_ellipsis()
                            .text_size(theme::font(12.5))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(if has_token { p.ink } else { p.ink2 })
                            .child(name.to_owned()),
                    )
                    .when(!app.vault.tokens.is_empty(), |this| {
                        this.child(
                            Icon::new(IconName::ChevronDown)
                                .size(px(12.))
                                .text_color(p.ink2),
                        )
                    })
                }),
        )
        .into_any_element()
}

/// 浮出的 Token 下拉：面板灰、圆角 13、顶部居中小标题、行间发丝线；当前项整行蓝底白字。
pub fn token_menu(
    app: &ForkSyncApp,
    palette: &Palette,
    window: &mut Window,
    cx: &mut Context<ForkSyncApp>,
) -> Option<AnyElement> {
    const ROW: f32 = 36.;
    const INSET: f32 = 6.;
    const GAP: f32 = 8.;
    if !app.token_menu_open || app.vault.tokens.is_empty() {
        return None;
    }
    let p = palette.procreate?;
    let viewport = window.viewport_size();
    let footer_h = if app.nav_expanded { 44. } else { 40. };
    let height = app.vault.tokens.len() as f32 * ROW + 40. + ROW + 1. + INSET * 2.;
    let top = f32::from(viewport.height) - 10. - footer_h - GAP - height;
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
                .rounded(px(palette.shape.menu_item_radius))
                .whitespace_nowrap()
                .text_size(theme::font(13.))
                .font_weight(if selected {
                    FontWeight::MEDIUM
                } else {
                    FontWeight::NORMAL
                })
                .text_color(if selected { p.on_blue } else { p.ink2 })
                .when(selected, |this| this.bg(p.row_selected))
                .when(!selected, |this| {
                    this.hover(move |style| style.bg(p.row_hover).text_color(p.ink))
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
                            .text_color(p.on_blue),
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
        .rounded(px(palette.shape.menu_radius))
        .border_1()
        .border_color(p.hair)
        .bg(p.panel)
        .shadow(p.float_shadow())
        .font_family(procreate::sans())
        .text_size(theme::font(13.))
        .text_color(p.ink)
        .occlude()
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .child(procreate::panel_title(palette, "当前 Token"))
        .children(rows)
        .child(div().h(px(1.)).my(px(4.)).bg(p.hair))
        .child(
            div()
                .id("token-menu-manage")
                .h(px(ROW))
                .px(px(12.))
                .flex()
                .items_center()
                .gap(px(8.))
                .rounded(px(palette.shape.menu_item_radius))
                .cursor_pointer()
                .text_size(theme::font(12.5))
                .text_color(p.ink2)
                .hover(move |style| style.bg(p.row_hover).text_color(p.ink))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.close_token_menu(cx);
                    this.set_page(Page::Tokens, cx);
                }))
                .child(
                    Icon::new(IconName::Settings)
                        .size(px(13.))
                        .text_color(p.ink2),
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
    _cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let Some(p) = palette.procreate else {
        return div().into_any_element();
    };
    let status = app.statusbar();
    let progress_text = status.progress_text.clone();
    let progress_share = status.progress_share.clamp(0., 1.);
    div()
        .h(px(theme::STATUS_HEIGHT))
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(8.))
        .px(px(18.))
        .bg(p.bg)
        .border_t_1()
        .border_color(p.hair)
        .font_family(procreate::sans())
        .text_size(theme::font(11.5))
        .line_height(relative(1.))
        .text_color(p.ink2)
        .child(
            div()
                .size(px(5.))
                .rounded_full()
                .bg(if status.token.is_some() {
                    p.blue
                } else {
                    p.ink3
                }),
        )
        .child(
            div()
                .max_w(px(200.))
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .text_color(p.ink)
                .child(status.token.unwrap_or_else(|| "未选择 Token".into())),
        )
        .child(div().text_color(p.ink3).child("·"))
        .child(procreate::tabular(div()).child(format!(
            "{} 仓库 · {} Fork · 已选 {}",
            status.repos, status.forks, status.selected
        )))
        .when_some(progress_text, |this, text| {
            this.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(div().w(px(1.)).h(px(11.)).bg(p.hair))
                    .child(text)
                    .child(
                        div()
                            .w(px(84.))
                            .h(px(2.))
                            .rounded(px(1.))
                            .bg(p.scale_track)
                            .child(
                                div()
                                    .h_full()
                                    .w(relative(progress_share))
                                    .rounded(px(1.))
                                    .bg(p.blue),
                            ),
                    ),
            )
        })
        .child(div().flex_1())
        .child(kbd_hint(palette, "Ctrl F", "搜索"))
        .child(kbd_hint(palette, "Space", "勾选"))
        .child(kbd_hint(palette, "Ctrl B", "侧栏"))
        .into_any_element()
}

fn kbd_hint(palette: &Palette, key: &str, label: &str) -> Div {
    div()
        .ml(px(8.))
        .flex()
        .items_center()
        .gap(px(5.))
        .child(
            div()
                .h(px(18.))
                .px(px(5.))
                .flex()
                .items_center()
                .rounded(px(4.))
                .border_1()
                .border_color(palette.hairline)
                .bg(palette.components.input_bg)
                .font_family(procreate::sans())
                .text_size(theme::font(10.))
                .line_height(relative(1.))
                .text_color(palette.ink2)
                .child(key.to_owned()),
        )
        .child(
            div()
                .text_size(theme::font(11.))
                .text_color(palette.ink2)
                .child(label.to_owned()),
        )
}

pub fn toast(toast: &crate::ui::toasts::Toast, palette: &Palette) -> AnyElement {
    let Some(p) = palette.procreate else {
        return div().into_any_element();
    };
    let color = match toast.kind {
        crate::ui::toasts::ToastKind::Info => p.stroke,
        crate::ui::toasts::ToastKind::Success => p.blue,
        crate::ui::toasts::ToastKind::Error => palette.urgent,
    };
    div()
        .absolute()
        .right(px(16.))
        .bottom(px(44.))
        .w(px(340.))
        .rounded(px(palette.shape.toast_radius))
        .border_1()
        .border_color(p.hair)
        .bg(p.panel)
        .shadow(p.float_shadow())
        .px(px(14.))
        .py(px(12.))
        .flex()
        .items_center()
        .gap(px(9.))
        .font_family(procreate::sans())
        .child(widgets::dot(color, 6.))
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .text_size(theme::font(12.5))
                .line_height(relative(1.45))
                .text_color(p.ink)
                .child(toast.text.clone()),
        )
        .into_any_element()
}
