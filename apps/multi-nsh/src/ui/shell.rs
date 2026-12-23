//! Nothing-inspired application shell: desktop title strip + sidebar,
//! narrow/mobile bottom capsule bar, and the mobile detail header.

use nsh_base::{button as base_button, input as base_input, menu, menu_item, menu_separator};
use nsh_core::prelude::*;

use gfs_settings::Page;

use crate::store::Store;
use crate::theme::{self, DISPLAY, GUTTER, MONO, Palette, SANS};
use crate::ui::icons::{IconName, icon};
use crate::ui::widgets::{IconButtonKind, eyebrow, hairline, icon_button};

const CAPTION_WIDTH: f32 = 46.;

/// The whole app under the app's own palette (no framework look).
pub fn root(
    store: Store,
    page: Page,
    palette: Palette,
    content: impl IntoElement,
    toasts: impl IntoElement,
    overlays: impl IntoElement,
) -> impl IntoElement {
    let body = if store.mobile {
        mobile_shell(store.clone(), page, palette, content, toasts).into_element()
    } else {
        desktop_shell(store.clone(), page, palette, content, toasts).into_element()
    };
    view()
        .size_full()
        .bg(palette.background)
        .text_color(palette.ink)
        .child(
            view()
                .size_full()
                .flex()
                .flex_col()
                .child(body)
                .child(overlays),
        )
}

fn desktop_shell(
    store: Store,
    page: Page,
    palette: Palette,
    content: impl IntoElement,
    toasts: impl IntoElement,
) -> impl IntoElement {
    let rail_store = store.clone();
    let rail_visible = {
        let store = store.clone();
        move || store.viewport.get().0 >= theme::RAIL_BREAKPOINT
    };
    let rail = when(rail_visible, move || {
        let store = rail_store.clone();
        dynamic(move || {
            store.revision.get();
            nav_rail(store.clone(), page, palette)
        })
    });
    let bar_store = store.clone();
    let bar = when(
        move || !rail_visible(),
        move || {
            let store = bar_store.clone();
            dynamic(move || {
                store.revision.get();
                bottom_bar(store.clone(), page, palette, false)
            })
        },
    );
    view()
        .size_full()
        .flex()
        .flex_col()
        .child(titlebar(store.clone(), page, palette))
        .child(
            view()
                .flex_1()
                .min_h(px(0.))
                .flex()
                .flex_row()
                .child(rail)
                .child(
                    view()
                        .flex_1()
                        .min_w(px(0.))
                        .min_h(px(0.))
                        .flex()
                        .flex_col()
                        .child(
                            view()
                                .relative()
                                .flex_1()
                                .min_h(px(0.))
                                .child(animated_content(store.clone(), content, toasts)),
                        )
                        .child(statusbar(store, palette)),
                ),
        )
        .child(bar)
}

fn mobile_shell(
    store: Store,
    page: Page,
    palette: Palette,
    content: impl IntoElement,
    toasts: impl IntoElement,
) -> impl IntoElement {
    let back_store = store.clone();
    let top = when(
        move || store.mobile_detail.get(),
        move || {
            let store = back_store.clone();
            view()
                .flex_shrink_0()
                .w_full()
                .bg(palette.background)
                .pt_safe_area()
                .child(
                    view()
                        .h(px(52.))
                        .px(px(GUTTER))
                        .flex()
                        .items_center()
                        .gap(px(12.))
                        .child(icon_button(
                            IconName::ChevronLeft,
                            "返回仓库列表",
                            40.,
                            IconButtonKind::Circle,
                            false,
                            palette,
                            move || store.close_mobile_detail(),
                        ))
                        .child(
                            text("仓库详情")
                                .font_family(DISPLAY)
                                .font_weight(FontWeight::NORMAL)
                                .text_size(palette.font(16.))
                                .text_color(palette.ink),
                        )
                        .child(view().flex_1())
                        .child(
                            text("DETAIL")
                                .font_family(MONO)
                                .text_size(palette.font(9.5))
                                .letter_spacing(px(1.4))
                                .text_color(palette.faint),
                        ),
                )
        },
    );
    let bar_store = store.clone();
    let bar = dynamic(move || {
        bar_store.revision.get();
        bottom_bar(bar_store.clone(), page, palette, true)
    });
    view()
        .size_full()
        .flex()
        .flex_col()
        .bg(palette.background)
        .child(top)
        .child(
            view()
                .relative()
                .flex_1()
                .min_h(px(0.))
                .child(animated_content(store.clone(), content, toasts)),
        )
        .child(bar)
}

fn animated_content(
    store: Store,
    content: impl IntoElement,
    toasts: impl IntoElement,
) -> impl IntoElement {
    view()
        .relative()
        .size_full()
        .min_h(px(0.))
        .bind_opacity(&store.enter_opacity)
        .bind_translate_y(&store.enter_slide)
        .child(content)
        .child(toasts)
}

fn nav_toggle(
    icon_name: IconName,
    label: &'static str,
    p: Palette,
    on_press: impl Fn() + 'static,
) -> impl IntoElement {
    base_button()
        .test_id("nav-toggle")
        .accessibility_label(Some(SharedString::from(label)))
        .on_press(on_press)
        .w(px(32.))
        .h(px(32.))
        .flex_shrink_0()
        .rounded(px(p.shape.control_radius))
        .flex()
        .items_center()
        .justify_center()
        .hover(move |s| s.bg(p.tile2))
        .active(move |s| s.opacity(0.72))
        .child(icon(icon_name, 16., p.muted))
}

fn page_eyebrow(page: Page) -> &'static str {
    match page {
        Page::Repos => "REPOSITORIES",
        Page::Tokens => "ACCESS TOKENS",
        Page::Settings => "SYSTEM",
    }
}

fn nav_rail(store: Store, page: Page, p: Palette) -> impl IntoElement {
    let expanded = {
        let store = store.clone();
        move || {
            store.revision.get();
            store.state.borrow().nav_expanded
        }
    };
    let width = {
        let store = store.clone();
        move || {
            store.revision.get();
            px(if store.state.borrow().nav_expanded {
                theme::RAIL_WIDTH
            } else {
                theme::NAV_RAIL
            })
        }
    };
    let is_expanded = expanded();
    let toggle_store = store.clone();
    let brand = if is_expanded {
        view()
            .flex()
            .items_center()
            .gap(px(10.))
            .child(
                view()
                    .w(px(30.))
                    .h(px(30.))
                    .flex_shrink_0()
                    .rounded(px(10.))
                    .bg(p.tile)
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(icon(IconName::Repos, 16., p.ink)),
            )
            .child(
                view()
                    .flex_1()
                    .min_w(px(0.))
                    .flex()
                    .flex_col()
                    .child(
                        text("FORK SYNC")
                            .font_family(MONO)
                            .text_size(p.font(10.))
                            .letter_spacing(px(1.4))
                            .text_color(p.ink),
                    )
                    .child(
                        text("( 01 )")
                            .font_family(MONO)
                            .text_size(p.font(9.))
                            .letter_spacing(px(1.0))
                            .text_color(p.faint),
                    ),
            )
            .child(nav_toggle(
                if is_expanded {
                    IconName::ChevronLeft
                } else {
                    IconName::ChevronRight
                },
                if is_expanded {
                    "收起侧边栏"
                } else {
                    "展开侧边栏"
                },
                p,
                move || toggle_store.toggle_nav(),
            ))
            .into_element()
    } else {
        view()
            .flex()
            .items_center()
            .justify_center()
            .w_full()
            .child(nav_toggle(
                if is_expanded {
                    IconName::ChevronLeft
                } else {
                    IconName::ChevronRight
                },
                if is_expanded {
                    "收起侧边栏"
                } else {
                    "展开侧边栏"
                },
                p,
                move || toggle_store.toggle_nav(),
            ))
            .into_element()
    };
    let header = view().flex_shrink_0().pb(px(14.)).child(brand);

    let mut items = view().flex().flex_col().gap(px(4.)).child(header);
    for (destination, label, icon_name, test_id) in [
        (Page::Repos, "仓库", IconName::Repos, "nav-repos"),
        (Page::Tokens, "令牌", IconName::Key, "nav-tokens"),
        (Page::Settings, "设置", IconName::Settings, "nav-settings"),
    ] {
        let item_store = store.clone();
        let active = page == destination;
        let mut item = base_button()
            .test_id(test_id)
            .on_press(move || item_store.set_page(destination))
            .w_full()
            .h(px(40.))
            .flex()
            .items_center()
            .gap(px(10.))
            .rounded(px(p.shape.control_radius))
            .border(px(1.))
            .border_color(if active {
                p.components.nav_selected_border
            } else {
                theme::clear()
            })
            .bg(if active {
                p.components.nav_selected_bg
            } else {
                theme::clear()
            })
            .text_color(if active {
                p.components.nav_selected_fg
            } else {
                p.muted
            })
            .child(icon(
                icon_name,
                17.,
                if active {
                    p.components.nav_selected_fg
                } else {
                    p.muted
                },
            ));
        if is_expanded {
            item = item.justify_start().px(px(12.)).child(
                text(label)
                    .font_family(SANS)
                    .font_weight(FontWeight::NORMAL)
                    .text_size(p.font(13.))
                    .text_color(if active {
                        p.components.nav_selected_fg
                    } else {
                        p.muted
                    }),
            );
        } else {
            item = item.justify_center();
        }
        if !active {
            item = item
                .hover(move |s| s.bg(p.tile).text_color(p.ink))
                .active(move |s| s.opacity(0.72));
        }
        items = items.child(item);
    }

    let footer = {
        let store = store.clone();
        dynamic(move || {
            store.revision.get();
            token_footer(store.clone(), p, is_expanded)
        })
    };

    view()
        .test_id("nav")
        .h_full()
        .w(width)
        .flex_shrink_0()
        .bg(p.background)
        .flex()
        .flex_col()
        .px(px(8.))
        .pt(px(12.))
        .pb(px(12.))
        .child(items)
        .child(view().flex_1())
        .child(footer)
}

fn token_footer(store: Store, p: Palette, expanded: bool) -> impl IntoElement {
    let (tokens, active_id) = {
        let state = store.state.borrow();
        (state.vault.tokens.clone(), state.vault.active_id.clone())
    };
    let name = store
        .state
        .borrow()
        .active_token_name()
        .map(ToOwned::to_owned)
        .unwrap_or_else(|| "未选择 Token".to_owned());
    let has_active = active_id.is_some();

    let trigger = if expanded {
        view()
            .h(px(40.))
            .w_full()
            .flex()
            .items_center()
            .gap(px(10.))
            .px(px(12.))
            .rounded(px(p.shape.control_radius))
            .bg(p.tile)
            .hover(move |s| s.bg(p.tile2))
            .child(
                view()
                    .w(px(7.))
                    .h(px(7.))
                    .rounded_full()
                    .flex_shrink_0()
                    .bg(if has_active { p.ink } else { p.faint }),
            )
            .child(
                text(name.clone())
                    .flex_1()
                    .min_w(px(0.))
                    .overflow_hidden()
                    .truncate()
                    .font_family(SANS)
                    .text_size(p.font(12.))
                    .text_color(p.ink),
            )
            .child(icon(IconName::ChevronUp, 14., p.faint))
            .into_element()
    } else {
        view()
            .w_full()
            .h(px(40.))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(p.shape.control_radius))
            .bg(p.tile)
            .hover(move |s| s.bg(p.tile2))
            .child(icon(IconName::Key, 16., p.ink))
            .into_element()
    };

    if tokens.is_empty() {
        let page_store = store.clone();
        return view()
            .w_full()
            .on_press(move |_: &PressEvent| page_store.set_page(Page::Tokens))
            .child(trigger)
            .into_element();
    }

    let token_count = tokens.len();
    let mut menu = menu()
        .placement(Placement::Top)
        .align(Align::Start)
        .popup_style(move |s| {
            s.w(px(236.))
                .p(px(6.))
                .rounded(px(p.shape.menu_radius))
                .bg(p.components.menu_bg)
                .border(px(1.))
                .border_color(p.rule)
        })
        .trigger(trigger);
    menu = menu
        .child(
            view()
                .w_full()
                .h(px(28.))
                .px(px(10.))
                .flex()
                .items_center()
                .gap(px(6.))
                .child(eyebrow("TOKENS", p))
                .child(
                    text(format!("( {token_count:02} )"))
                        .font_family(theme::MONO)
                        .text_size(p.font(9.))
                        .letter_spacing(px(0.8))
                        .text_color(p.faint),
                ),
        )
        .child(menu_separator().w_full().h(px(1.)).mb(px(4.)).bg(p.rule));
    for token in tokens {
        let id = token.id.clone();
        let active = active_id.as_deref() == Some(token.id.as_str());
        let activate_store = store.clone();
        let mark = if active {
            view()
                .child(icon(IconName::Check, 12., p.ink))
                .into_element()
        } else {
            view().into_element()
        };
        menu = menu.child(
            menu_item()
                .checked(move || Some(active))
                .on_select(move || activate_store.activate_token(&id))
                .w_full()
                .h(px(38.))
                .px(px(10.))
                .rounded(px(p.shape.menu_item_radius))
                .flex()
                .items_center()
                .hover(move |s| s.bg(p.components.menu_hover))
                .child(
                    view()
                        .w_full()
                        .flex()
                        .items_center()
                        .gap(px(10.))
                        .child(
                            view()
                                .w(px(16.))
                                .h(px(16.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .flex_shrink_0()
                                .child(mark),
                        )
                        .child(
                            text(token.name.clone())
                                .flex_1()
                                .min_w(px(0.))
                                .overflow_hidden()
                                .truncate()
                                .font_family(SANS)
                                .font_weight(FontWeight::NORMAL)
                                .text_size(p.font(13.))
                                .text_color(p.ink)
                                .whitespace_nowrap(),
                        ),
                ),
        );
    }
    let manage_store = store.clone();
    menu.child(menu_separator().w_full().h(px(1.)).my(px(4.)).bg(p.rule))
        .child(
            menu_item()
                .on_select(move || manage_store.set_page(Page::Tokens))
                .w_full()
                .h(px(38.))
                .px(px(10.))
                .rounded(px(p.shape.menu_item_radius))
                .flex()
                .items_center()
                .hover(move |s| s.bg(p.components.menu_hover))
                .child(
                    view()
                        .w_full()
                        .flex()
                        .items_center()
                        .gap(px(10.))
                        .child(
                            view()
                                .w(px(16.))
                                .h(px(16.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .flex_shrink_0()
                                .child(icon(IconName::Key, 14., p.muted)),
                        )
                        .child(
                            text("管理令牌")
                                .font_family(SANS)
                                .font_weight(FontWeight::NORMAL)
                                .text_size(p.font(13.))
                                .text_color(p.ink),
                        ),
                ),
        )
        .into_element()
}

fn bottom_bar(store: Store, page: Page, p: Palette, mobile: bool) -> impl IntoElement {
    let mut bar = view().flex_shrink_0().w_full().bg(p.background).child(
        view()
            .h(px(56.))
            .mx(px(GUTTER))
            .mb(px(8.))
            .px(px(6.))
            .rounded(px(p.shape.control_radius))
            .bg(p.tile)
            .flex()
            .items_center()
            .child(bottom_item(
                store.clone(),
                Page::Repos,
                "仓库",
                IconName::Repos,
                page,
                p,
            ))
            .child(bottom_item(
                store.clone(),
                Page::Tokens,
                "令牌",
                IconName::Key,
                page,
                p,
            ))
            .child(bottom_item(
                store,
                Page::Settings,
                "设置",
                IconName::Settings,
                page,
                p,
            )),
    );
    if mobile {
        bar = bar.pb_safe_area();
    }
    bar
}

fn bottom_item(
    store: Store,
    destination: Page,
    label: &'static str,
    icon_name: IconName,
    current: Page,
    p: Palette,
) -> impl IntoElement {
    let selected = current == destination;
    let color = if selected { p.ink } else { p.faint };
    let mut item = base_button()
        .on_press(move || store.set_page(destination))
        .flex_1()
        .h(px(46.))
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(2.))
        .rounded(px(p.shape.control_radius))
        .text_color(color)
        .child(icon(icon_name, 17., color))
        .child(
            text(label)
                .font_family(SANS)
                .text_size(p.font(10.))
                .line_height(px(p.font(10.).0 * 1.1))
                .text_color(color),
        )
        .child(view().w(px(4.)).h(px(4.)).rounded_full().bg(if selected {
            p.ink
        } else {
            theme::clear()
        }));
    if !selected {
        item = item.hover(move |s| s.text_color(p.muted));
    }
    item
}

/// Desktop title strip: brand, active token, search, theme toggle and the
/// native caption button reserve.
fn titlebar(store: Store, page: Page, p: Palette) -> impl IntoElement {
    let token_store = store.clone();
    let toggle_store = store.clone();
    let reload_store = store.clone();
    view()
        .h(px(theme::TITLEBAR_HEIGHT))
        .flex_shrink_0()
        .flex()
        .items_center()
        .bg(p.background)
        .border_b_1()
        .border_color(p.rule)
        .window_drag(true)
        .child(
            view()
                .h_full()
                .flex()
                .items_center()
                .gap(px(10.))
                .pl(px(GUTTER))
                .pr(px(4.))
                .window_drag(true)
                .child(view().flex().items_center().text_color(p.ink).child(icon(
                    IconName::Repos,
                    17.,
                    p.ink,
                )))
                .child(
                    text("GitHub Fork 同步")
                        .font_family(SANS)
                        .font_weight(FontWeight::NORMAL)
                        .text_size(p.font(13.5))
                        .text_color(p.ink)
                        .whitespace_nowrap(),
                )
                .child(
                    text(move || {
                        token_store.revision.get();
                        token_store
                            .state
                            .borrow()
                            .active_token_name()
                            .unwrap_or("未选择 Token")
                            .to_owned()
                    })
                    .whitespace_nowrap()
                    .font_family(SANS)
                    .text_size(p.font(11.))
                    .text_color(p.faint),
                )
                .child(
                    text(page_eyebrow(page))
                        .font_family(MONO)
                        .text_size(p.font(9.))
                        .letter_spacing(px(1.2))
                        .text_color(p.faint)
                        .whitespace_nowrap(),
                ),
        )
        .child(
            view()
                .flex_1()
                .min_w(px(0.))
                .h_full()
                .flex()
                .items_center()
                .justify_center()
                .when(page == Page::Repos, |this| {
                    this.child(search_box(store.clone(), p, false))
                })
                .when(page != Page::Repos, |this| this.window_drag(true)),
        )
        .child(view().pr(px(6.)).window_drag(false).child(icon_button(
            IconName::Refresh,
            "刷新仓库",
            34.,
            IconButtonKind::Ghost,
            page != Page::Repos,
            p,
            move || reload_store.mutate(|state| state.load_repos()),
        )))
        .child(view().pr(px(4.)).window_drag(false).child(icon_button(
            if p.dark {
                IconName::Sun
            } else {
                IconName::Moon
            },
            "切换主题",
            34.,
            IconButtonKind::Ghost,
            false,
            p,
            move || toggle_store.toggle_theme(),
        )))
        .child(
            view()
                .w(px(CAPTION_WIDTH * 3.))
                .h_full()
                .flex_shrink_0()
                .window_drag(true),
        )
}

/// Capsule search field shared by the desktop title strip and mobile page.
pub fn search_box(store: Store, p: Palette, mobile: bool) -> impl IntoElement {
    let value_store = store.clone();
    let change_store = store.clone();
    let clear_store = store.clone();
    let clear_visible = store.clone();
    let width_store = store.clone();
    let input = base_input()
        .value(move || value_store.state.borrow().query.clone())
        .on_change(move |text: &str| change_store.set_query(text.to_owned()))
        .placeholder("搜索仓库…")
        .placeholder_color(p.faint)
        .caret_color(p.ink)
        .selection_color(p.ink.opacity(0.25))
        .font_family(SANS)
        .text_size(p.font(if mobile { 14. } else { 13. }))
        .text_color(p.ink)
        .flex_1()
        .min_w(px(0.))
        .h(px(if mobile { 40. } else { 32. }))
        .px(px(0.))
        .bg(theme::clear())
        .element_ref(&store.search_ref);
    let pill = view()
        .h(px(if mobile { 44. } else { 34. }))
        .flex()
        .items_center()
        .gap(px(9.))
        .px(px(14.))
        .rounded(px(p.shape.control_radius))
        .bg(p.components.input_bg)
        .border(px(1.))
        .border_color(p.components.input_border)
        .focus_within(move |s| s.border_color(p.components.input_focus_border))
        .child(icon(IconName::Search, 15., p.faint))
        .child(input)
        .child(when(
            move || {
                clear_visible.revision.get();
                !clear_visible.state.borrow().query.is_empty()
            },
            move || {
                let store = clear_store.clone();
                icon_button(
                    IconName::Close,
                    "清除搜索",
                    22.,
                    IconButtonKind::Ghost,
                    false,
                    p,
                    move || store.set_query(String::new()),
                )
            },
        ));
    if mobile {
        pill.w_full().into_element()
    } else {
        view()
            .w(move || {
                let width = width_store.viewport.get().0;
                px((width * 0.3).clamp(200., 460.))
            })
            .window_drag(false)
            .child(pill)
            .into_element()
    }
}

fn statusbar(store: Store, p: Palette) -> impl IntoElement {
    let counts_store = store.clone();
    let state_store = store.clone();
    view()
        .flex_shrink_0()
        .w_full()
        .flex()
        .flex_col()
        .bg(p.background)
        .child(hairline(p))
        .child(
            view()
                .h(px(theme::status_bar_height(p.scale)))
                .w_full()
                .flex()
                .items_center()
                .gap(px(8.))
                .px(px(GUTTER))
                .child(dynamic(move || {
                    counts_store.revision.get();
                    let state = counts_store.state.borrow();
                    text(format!(
                        "{} 个仓库 · 已选 {} · 并发 {}",
                        state.repos.len(),
                        state.sync_selected.len(),
                        state.settings.value.concurrency
                    ))
                    .font_family(SANS)
                    .text_size(p.font(11.))
                    .text_color(p.faint)
                }))
                .child(view().flex_1())
                .child(dynamic(move || {
                    state_store.revision.get();
                    let state = state_store.state.borrow();
                    let (label, color) = if state.syncing {
                        ("同步中", p.ink)
                    } else if state.checking {
                        ("检查中", p.muted)
                    } else {
                        ("就绪", p.faint)
                    };
                    view()
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .child(view().w(px(5.)).h(px(5.)).rounded_full().bg(color))
                        .child(
                            text(label)
                                .font_family(SANS)
                                .text_size(p.font(11.))
                                .text_color(color),
                        )
                })),
        )
}
