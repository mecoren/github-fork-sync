//! PlayStation-inspired 皮肤的外壳：标题栏、侧栏、Token 菜单、状态栏与 Toast。
//!
//! 只借鉴色彩、字体、圆角与排版语言，不使用 PlayStation 的商标、Logo 或业务素材。
//! 签名：深海 Abyss 上透出顶部冷光束、玻璃面 20 圆角、控制中心式白色选中胶囊、
//! 四键菱形小标与全大写宽字距小标签。

use gpui_kit::assets::IconName;
use gpui_kit::component::{Icon, input::Input};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use gfs_settings::Page;

use crate::{
    app::{ForkSyncApp, page_icon, page_label},
    theme::{self, Palette},
    ui::{playstation, widgets},
};

const PAGES: [Page; 3] = [Page::Repos, Page::Tokens, Page::Settings];

fn drag_strip() -> Div {
    div()
        .flex_1()
        .min_w(px(0.))
        .h_full()
        .window_control_area(WindowControlArea::Drag)
}

/// 品牌小标：四键菱形（△ 上 / ○ 右 / × 下 / □ 左）——几何重绘，非任何第三方 Logo。
fn brand_mark(palette: &Palette) -> Div {
    div()
        .size(px(26.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .child(playstation::face_cluster(palette, 22.))
}

pub fn titlebar(
    app: &ForkSyncApp,
    palette: &Palette,
    window: &mut Window,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let Some(ps) = palette.playstation else {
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
    // 标题栏不铺实底：让顶部 Beam 冷光从深海 Abyss 透出来。
    div()
        .id("title-bar")
        .h(px(theme::TITLEBAR_HEIGHT))
        .flex_shrink_0()
        .flex()
        .items_center()
        .border_b_1()
        .border_color(ps.glass_rim.opacity(0.55))
        .font_family(playstation::sans())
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
                .child(brand_mark(palette))
                .child(
                    div()
                        .text_size(theme::font(10.5))
                        .font_weight(FontWeight::MEDIUM)
                        .line_height(relative(1.3))
                        .text_color(ps.mist)
                        .whitespace_nowrap()
                        .child(playstation::wide_label("FORK SYNC")),
                )
                .child(
                    div()
                        .text_size(theme::font(12.))
                        .text_color(ps.mist.opacity(0.6))
                        .child("/"),
                )
                .child(
                    div()
                        .whitespace_nowrap()
                        .font_family(playstation::display())
                        .text_size(theme::font(14.))
                        .font_weight(FontWeight::LIGHT)
                        .text_color(ps.white)
                        .child(page_label(app.page)),
                ),
        )
        .child(center)
        .child(
            div()
                .h_full()
                .flex_shrink_0()
                .flex()
                .items_center()
                .gap(px(8.))
                .pr(px(8.))
                .child(
                    div()
                        .id("playstation-titlebar-token")
                        .max_w(px(180.))
                        .h(px(30.))
                        .px(px(12.))
                        .flex()
                        .items_center()
                        .gap(px(7.))
                        .overflow_hidden()
                        .rounded(px(999.))
                        .border_1()
                        .border_color(ps.glass_rim)
                        .bg(ps.glass)
                        .whitespace_nowrap()
                        .cursor_pointer()
                        .font_family(playstation::sans())
                        .text_size(theme::font(12.))
                        .text_color(if has_token { ps.white } else { ps.mist })
                        .hover(move |style| style.bg(ps.glass_strong))
                        .tooltip(widgets::text_tooltip("查看与管理令牌"))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.set_page(Page::Tokens, cx);
                        }))
                        .child(
                            div()
                                .size(px(6.))
                                .flex_shrink_0()
                                .rounded_full()
                                .bg(if has_token {
                                    ps.symbol_triangle
                                } else {
                                    ps.mist
                                }),
                        )
                        .child(
                            div()
                                .min_w(px(0.))
                                .overflow_hidden()
                                .text_ellipsis()
                                .child(token.to_owned()),
                        ),
                ),
        )
        .child(crate::ui::titlebar::caption_cluster(palette, window, cx))
        .into_any_element()
}

fn search_box(
    app: &ForkSyncApp,
    palette: &Palette,
    window: &Window,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let Some(ps) = palette.playstation else {
        return div().into_any_element();
    };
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
            .pl(px(8.))
            .gap(px(8.))
            .text_size(theme::font(13.))
            .aria_label(placeholder)
            .prefix(
                Icon::new(IconName::Search)
                    .size(px(14.))
                    .text_color(if filled { ps.white } else { ps.mist }),
            ),
    )
    .w(width)
    .into_any_element()
}

pub fn nav(app: &ForkSyncApp, palette: &Palette, cx: &mut Context<ForkSyncApp>) -> AnyElement {
    let Some(ps) = palette.playstation else {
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
        .text_color(ps.mist)
        .hover(move |style| style.bg(ps.row_selected).text_color(ps.white))
        .tooltip(widgets::text_tooltip(if expanded {
            "收起导航"
        } else {
            "展开导航"
        }))
        .on_click(cx.listener(|this, _, window, cx| this.toggle_nav(window, cx)))
        .child(Icon::new(IconName::Menu).size(px(15.)));
    let header = if expanded {
        div()
            .h(px(34.))
            .w_full()
            .flex()
            .items_center()
            .justify_between()
            .pl(px(10.))
            .pr(px(2.))
            .child(
                div()
                    .font_family(playstation::sans())
                    .text_size(theme::font(10.))
                    .font_weight(FontWeight::MEDIUM)
                    .line_height(relative(1.3))
                    .text_color(ps.mist)
                    .child(playstation::wide_label("PAGES")),
            )
            .child(toggle)
            .into_any_element()
    } else {
        div()
            .h(px(34.))
            .w_full()
            .flex()
            .items_center()
            .justify_center()
            .child(toggle)
            .into_any_element()
    };
    // 悬浮玻璃侧栏：像主机控制中心的长条，选中项为白色胶囊。
    div()
        .w(px(width))
        .h_full()
        .flex_shrink_0()
        .p(px(if expanded { 10. } else { 6. }))
        .pt(px(8.))
        .pb(px(8.))
        .font_family(playstation::sans())
        .child(
            div()
                .size_full()
                .flex()
                .flex_col()
                .gap(px(2.))
                .px(px(if expanded { 8. } else { 4. }))
                .py(px(8.))
                .rounded(px(palette.shape.panel_radius))
                .border_1()
                .border_color(ps.glass_rim)
                .bg(ps.glass)
                .child(header)
                .children(
                    PAGES
                        .into_iter()
                        .map(|page| nav_item(app, palette, page, cx)),
                )
                .child(div().flex_1())
                .child(token_footer(app, palette, cx)),
        )
        .into_any_element()
}

fn nav_item(
    app: &ForkSyncApp,
    palette: &Palette,
    page: Page,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let Some(ps) = palette.playstation else {
        return div().into_any_element();
    };
    let selected = app.page == page;
    let expanded = app.nav_expanded;
    let control = SharedString::from(format!("nav-{}", page_label(page)));
    // 控制中心口径：选中 = 白色胶囊 + Abyss 深字；未选 = Mist，悬停只亮一层玻璃。
    let fg = if selected {
        palette.components.nav_selected_fg
    } else {
        ps.mist
    };
    div()
        .id(control)
        .h(px(40.))
        .w_full()
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(10.))
        .rounded_full()
        .cursor_pointer()
        .text_color(fg)
        .when(selected, |this| this.bg(palette.components.nav_selected_bg))
        .when(expanded, |this| this.pl(px(12.)).pr(px(10.)))
        .when(!expanded, |this| this.justify_center().px(px(0.)))
        .when(!selected, |this| {
            this.hover(move |style| style.bg(ps.row_selected).text_color(ps.white))
        })
        .tooltip(widgets::text_tooltip(page_label(page)))
        .on_click(cx.listener(move |this, _, _, cx| this.set_page(page, cx)))
        .child(
            Icon::new(page_icon(page))
                .size(px(16.))
                .flex_shrink_0()
                .text_color(fg),
        )
        .when(expanded, |this| {
            this.child(
                div()
                    .flex_1()
                    .min_w(px(0.))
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
                    div()
                        .font_family(playstation::display())
                        .text_size(theme::font(12.))
                        .font_weight(FontWeight::LIGHT)
                        .text_color(if selected {
                            palette.components.nav_selected_fg.opacity(0.72)
                        } else {
                            ps.mist
                        })
                        .child(app.repos.len().to_string()),
                )
            })
        })
        .into_any_element()
}

fn token_footer(app: &ForkSyncApp, palette: &Palette, cx: &mut Context<ForkSyncApp>) -> AnyElement {
    let Some(ps) = palette.playstation else {
        return div().into_any_element();
    };
    let name = app.active_token_name().unwrap_or("添加令牌");
    let expanded = app.nav_expanded;
    let has_token = app.active_token_name().is_some();
    let footer = div()
        .id("nav-token-footer")
        .h(px(if expanded { 42. } else { 38. }))
        .when(expanded, |this| this.w_full().px(px(11.)))
        .when(!expanded, |this| this.w(px(38.)))
        .flex()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .gap(px(8.))
        .cursor_pointer()
        .rounded_full()
        .border_1()
        .border_color(ps.glass_rim)
        .bg(ps.glass_strong)
        .hover(move |style| style.bg(ps.tile))
        .tooltip(widgets::text_tooltip("切换或管理令牌"))
        .on_click(cx.listener(|this, _, _, cx| {
            if this.vault.tokens.is_empty() {
                this.set_page(Page::Tokens, cx);
            } else {
                this.toggle_token_menu(cx);
            }
        }))
        .when(!expanded, |this| {
            this.child(
                div()
                    .relative()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        Icon::new(IconName::KeyRound)
                            .size(px(16.))
                            .text_color(if has_token { ps.white } else { ps.mist }),
                    )
                    .when(has_token, |this| {
                        this.child(
                            div()
                                .absolute()
                                .top(px(-7.))
                                .right(px(-8.))
                                .size(px(6.))
                                .rounded_full()
                                .bg(ps.symbol_triangle),
                        )
                    }),
            )
        })
        .when(expanded, |this| {
            this.child(
                div()
                    .size(px(6.))
                    .flex_shrink_0()
                    .rounded_full()
                    .bg(if has_token {
                        ps.symbol_triangle
                    } else {
                        ps.mist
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
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(if has_token { ps.white } else { ps.mist })
                    .child(name.to_owned()),
            )
            .when(!app.vault.tokens.is_empty(), |this| {
                this.child(
                    Icon::new(IconName::ChevronDown)
                        .size(px(12.))
                        .text_color(ps.mist),
                )
            })
        });
    div()
        .w_full()
        .flex()
        .justify_center()
        .child(footer)
        .into_any_element()
}

/// 浮出的令牌下拉：玻璃面 + 受光细边 + 18 圆角；当前项白色胶囊深字（控制中心选中项）。
pub fn token_menu(
    app: &ForkSyncApp,
    palette: &Palette,
    window: &mut Window,
    cx: &mut Context<ForkSyncApp>,
) -> Option<AnyElement> {
    const ROW: f32 = 34.;
    const HEADER: f32 = 30.;
    const INSET: f32 = 6.;
    const GAP: f32 = 8.;
    if !app.token_menu_open || app.vault.tokens.is_empty() {
        return None;
    }
    let ps = palette.playstation?;
    let viewport = window.viewport_size();
    let footer_h = if app.nav_expanded { 42. } else { 38. };
    let height = app.vault.tokens.len() as f32 * ROW + HEADER + 9. + ROW + INSET * 2.;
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
                .rounded_full()
                .whitespace_nowrap()
                .font_family(playstation::sans())
                .text_size(theme::font(13.))
                .font_weight(if selected {
                    FontWeight::MEDIUM
                } else {
                    FontWeight::NORMAL
                })
                .text_color(if selected {
                    palette.components.nav_selected_fg
                } else {
                    ps.mist
                })
                .when(selected, |this| this.bg(palette.components.nav_selected_bg))
                .when(!selected, |this| {
                    this.hover(move |style| style.bg(ps.row_selected).text_color(ps.white))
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
                            .text_color(palette.components.nav_selected_fg),
                    )
                })
        })
        .collect::<Vec<_>>();
    let list = div()
        .id("token-menu")
        .absolute()
        .left(px(if app.nav_expanded { 10. } else { 6. }))
        .top(px(top))
        .w(px(if app.nav_expanded {
            theme::NAV_WIDTH - 20.
        } else {
            220.
        }))
        .p(px(INSET))
        .rounded(px(palette.shape.menu_radius))
        .border_1()
        .border_color(ps.glass_rim)
        .bg(ps.glass_strong)
        .shadow(ps.float_shadow())
        .font_family(playstation::sans())
        .text_size(theme::font(13.))
        .text_color(ps.white)
        .occlude()
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .child(
            div()
                .h(px(HEADER))
                .px(px(10.))
                .flex()
                .items_center()
                .justify_between()
                .font_family(playstation::sans())
                .text_size(theme::font(10.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(ps.mist)
                .child(playstation::wide_label("TOKENS"))
                .child(app.vault.tokens.len().to_string()),
        )
        .children(rows)
        .child(div().h(px(1.)).my(px(4.)).bg(ps.glass_rim))
        .child(
            div()
                .id("token-menu-manage")
                .h(px(ROW))
                .px(px(12.))
                .flex()
                .items_center()
                .gap(px(8.))
                .rounded_full()
                .cursor_pointer()
                .font_family(playstation::sans())
                .text_size(theme::font(12.5))
                .text_color(ps.mist)
                .hover(move |style| style.bg(ps.row_selected).text_color(ps.white))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.close_token_menu(cx);
                    this.set_page(Page::Tokens, cx);
                }))
                .child(
                    Icon::new(IconName::Settings)
                        .size(px(13.))
                        .text_color(ps.mist),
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
    let Some(ps) = palette.playstation else {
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
        .px(px(16.))
        .border_t_1()
        .border_color(ps.glass_rim.opacity(0.55))
        .font_family(playstation::sans())
        .text_size(theme::font(11.))
        .line_height(relative(1.))
        .text_color(ps.mist)
        .child(
            div()
                .size(px(5.))
                .rounded_full()
                .bg(if status.token.is_some() {
                    ps.symbol_triangle
                } else {
                    ps.mist
                }),
        )
        .child(
            div()
                .max_w(px(180.))
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .text_size(theme::font(11.5))
                .text_color(ps.white)
                .child(status.token.unwrap_or_else(|| "未选择令牌".into())),
        )
        .child(div().text_color(ps.mist.opacity(0.6)).child("·"))
        .child(format!(
            "仓库 {} · Fork {} · 已选 {}",
            status.repos, status.forks, status.selected
        ))
        .when_some(progress_text, |this, text| {
            this.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(div().w(px(1.)).h(px(11.)).bg(ps.glass_rim))
                    .child(div().text_size(theme::font(11.5)).child(text))
                    .child(
                        div()
                            .w(px(84.))
                            .h(px(3.))
                            .rounded_full()
                            .bg(ps.bar_track)
                            .child(
                                div()
                                    .h_full()
                                    .w(relative(progress_share))
                                    .rounded_full()
                                    .bg(ps.ps_blue),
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
    let Some(ps) = palette.playstation else {
        return div();
    };
    div()
        .ml(px(8.))
        .flex()
        .items_center()
        .gap(px(5.))
        .child(
            div()
                .h(px(18.))
                .px(px(6.))
                .flex()
                .items_center()
                .rounded(px(999.))
                .border_1()
                .border_color(ps.glass_rim)
                .bg(ps.glass)
                .text_size(theme::font(10.))
                .font_weight(FontWeight::MEDIUM)
                .line_height(relative(1.))
                .text_color(ps.white)
                .child(key.to_owned()),
        )
        .child(
            div()
                .text_size(theme::font(11.))
                .text_color(ps.mist)
                .child(label.to_owned()),
        )
}

pub fn toast(toast: &crate::ui::toasts::Toast, palette: &Palette) -> AnyElement {
    let Some(ps) = palette.playstation else {
        return div().into_any_element();
    };
    // 符号只出现在有含义的位置：△ 成功 / ○ 异常 / × 信息。
    let symbol = match toast.kind {
        crate::ui::toasts::ToastKind::Info => playstation::FaceSymbol::Cross,
        crate::ui::toasts::ToastKind::Success => playstation::FaceSymbol::Triangle,
        crate::ui::toasts::ToastKind::Error => playstation::FaceSymbol::Circle,
    };
    div()
        .absolute()
        .right(px(16.))
        .bottom(px(44.))
        .w(px(340.))
        .rounded(px(palette.shape.menu_radius))
        .border_1()
        .border_color(ps.glass_rim)
        .bg(ps.glass_strong)
        .shadow(ps.float_shadow())
        .px(px(14.))
        .py(px(12.))
        .flex()
        .items_center()
        .gap(px(10.))
        .font_family(playstation::sans())
        .child(playstation::face_symbol(palette, symbol, 15.))
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .text_size(theme::font(12.5))
                .line_height(relative(1.45))
                .text_color(ps.white)
                .child(toast.text.clone()),
        )
        .into_any_element()
}
