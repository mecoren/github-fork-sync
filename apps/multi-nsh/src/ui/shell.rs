//! The miuix application shell: `ThemeScope` + `Scaffold`, the desktop
//! navigation rail / window strip, and the mobile bottom bar.

use nsh_core::prelude::*;
use nsh_miuix::theme::semantic::{
    DIVIDER_LINE, MIUIX_BACKGROUND, ON_SURFACE, ON_SURFACE_VARIANT_SUMMARY, PRIMARY,
    SURFACE_CONTAINER, SURFACE_VARIANT,
};
use nsh_miuix::*;

use gfs_settings::Page;

use crate::store::Store;
use crate::theme;

const CAPTION_WIDTH: f32 = 46.;

/// The whole app under one miuix theme scope and adaptive scaffold.
pub fn root(
    store: Store,
    page: Page,
    content: impl IntoElement,
    toasts: impl IntoElement,
    overlays: impl IntoElement,
) -> impl IntoElement {
    let appearance = if store.dark.get() {
        ThemeAppearance::Dark
    } else {
        ThemeAppearance::Light
    };
    let scale = store.scale.get();
    let body = if store.mobile {
        mobile_shell(store.clone(), page, content, toasts).into_element()
    } else {
        desktop_shell(store.clone(), page, content, toasts).into_element()
    };
    theme_scope()
        .appearance(Some(appearance))
        .global_scale(scale)
        .surface(true)
        .child(
            view()
                .size_full()
                .flex()
                .flex_col()
                .text_color(move || theme().color(ON_SURFACE))
                .child(body)
                .child(overlays),
        )
}

fn desktop_shell(
    store: Store,
    page: Page,
    content: impl IntoElement,
    toasts: impl IntoElement,
) -> impl IntoElement {
    let body_store = store.clone();
    // 侧边栏的折叠状态与 Token 列表都在状态机里；用 revision 包一层，
    // 否则窗口缩放自动折叠后外壳不会重建（页面内容有自己的 dynamic）。
    let rail_store = store.clone();
    let rail = dynamic(move || {
        rail_store.revision.get();
        nav_rail(rail_store.clone(), page)
    });
    let bar_store = store.clone();
    let bar = dynamic(move || {
        bar_store.revision.get();
        bottom_bar(bar_store.clone(), page)
    });
    // 桌面窗口窄到 1080 以下时切到底部导航（miuix 的窄屏形态）；
    // 侧边栏继续占用固定宽度的槽位会把内容挤到右侧，因此直接隐藏。
    let rail_visible_store = store.clone();
    let bar_visible_store = store.clone();
    view()
        .size_full()
        .flex()
        .flex_col()
        .child(titlebar(store.clone(), page))
        .child(
            view().flex_1().min_h(px(0.)).child(
                scaffold()
                    .top_bar(top_bar(store.clone(), page))
                    .show_navigation_rail(move || {
                        rail_visible_store.viewport.get().0 >= theme::RAIL_BREAKPOINT
                    })
                    .navigation_rail(rail)
                    .show_bottom_bar(move || {
                        bar_visible_store.viewport.get().0 < theme::RAIL_BREAKPOINT
                    })
                    .bottom_bar(bar)
                    .snackbar(toasts)
                    .child(
                        view()
                            .size_full()
                            .flex()
                            .flex_col()
                            .child(
                                view()
                                    .flex_1()
                                    .min_h(px(0.))
                                    .child(animated_content(store.clone(), content)),
                            )
                            .child(statusbar(body_store)),
                    ),
            ),
        )
}

fn mobile_shell(
    store: Store,
    page: Page,
    content: impl IntoElement,
    toasts: impl IntoElement,
) -> impl IntoElement {
    let bar_store = store.clone();
    let bar = dynamic(move || {
        bar_store.revision.get();
        bottom_bar(bar_store.clone(), page)
    });
    let top_store = store.clone();
    let top = dynamic(move || {
        top_store.mobile_detail.get();
        top_store.revision.get();
        top_bar(top_store.clone(), page)
    });
    scaffold()
        .top_bar(top)
        .bottom_bar(bar)
        .snackbar(toasts)
        .show_navigation_rail(false)
        .child(
            view()
                .size_full()
                .min_h(px(0.))
                .child(animated_content(store.clone(), content)),
        )
}

fn animated_content(store: Store, content: impl IntoElement) -> impl IntoElement {
    view()
        .size_full()
        .min_h(px(0.))
        .bind_opacity(&store.enter_opacity)
        .bind_translate_y(&store.enter_slide)
        .child(content)
}

fn page_title(page: Page) -> &'static str {
    match page {
        Page::Repos => "仓库",
        Page::Tokens => "令牌",
        Page::Settings => "设置",
    }
}

fn page_subtitle(page: Page) -> &'static str {
    match page {
        Page::Repos => "批量同步 Fork 到上游默认分支",
        Page::Tokens => "管理 GitHub Personal Access Token",
        Page::Settings => "外观、字号、并发与关于信息",
    }
}

fn top_bar(store: Store, page: Page) -> impl IntoElement {
    // 移动端全屏详情复用 Scaffold 的顶栏：返回按钮 + 详情标题，
    // 不再在页面里画第二条自绘页头。
    if store.mobile && store.mobile_detail.get() {
        let back_store = store.clone();
        return top_app_bar()
            .title("仓库详情")
            .navigation(
                icon_button()
                    .icon(IconName::Back)
                    .on_press(move || back_store.close_mobile_detail()),
            )
            .into_element();
    }
    let mut actions = view().flex().items_center().gap(px(4.));
    if page == Page::Repos {
        let reload_store = store;
        actions = actions.child(
            icon_button()
                .icon(IconName::Refresh)
                .on_press(move || reload_store.mutate(|state| state.load_repos())),
        );
    }
    top_app_bar()
        .title(page_title(page))
        .subtitle(page_subtitle(page))
        .actions(actions)
        .into_element()
}

fn nav_rail(store: Store, page: Page) -> impl IntoElement {
    let expanded = store.state.borrow().nav_expanded;
    let toggle_store = store.clone();
    let toggle = icon_button()
        .icon(if expanded {
            IconName::SidebarCollapse
        } else {
            IconName::SidebarExpand
        })
        .on_press(move || toggle_store.toggle_nav());
    let mut rail = navigation_rail()
        .glass(true)
        .width(theme::RAIL_WIDTH)
        .collapsed_width(theme::NAV_RAIL)
        .collapsed(!expanded)
        .header(view().p(px(6.)).w_full().child(toggle))
        .footer(token_footer(store.clone(), expanded));
    for (destination, label, icon) in [
        (Page::Repos, "仓库", IconName::Book),
        (Page::Tokens, "令牌", IconName::new_static("Key")),
        (Page::Settings, "设置", IconName::Settings),
    ] {
        let item_store = store.clone();
        rail = rail.child(
            navigation_rail_item()
                .label(label)
                .icon(Some(icon))
                .selected(page == destination)
                .on_press(move || item_store.set_page(destination)),
        );
    }
    rail
}

fn token_footer(store: Store, expanded: bool) -> impl IntoElement {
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
    let label = if expanded { name } else { String::new() };
    let row = view()
        .h(px(36.))
        .w_full()
        .flex()
        .items_center()
        .gap(px(10.))
        .px(px(10.))
        .rounded(px(10.))
        .cursor_pointer()
        .hover(|s| s.bg(theme().color(SURFACE_VARIANT)))
        .child(
            view()
                .w(px(8.))
                .h(px(8.))
                .flex_shrink_0()
                .rounded_full()
                .bg(theme().color(if tokens.is_empty() {
                    ON_SURFACE_VARIANT_SUMMARY
                } else {
                    PRIMARY
                })),
        )
        .child(
            text(label)
                .whitespace_nowrap()
                .overflow_hidden()
                .truncate()
                .text_size(px(13.))
                .text_color(theme().color(ON_SURFACE)),
        );
    if tokens.is_empty() {
        let page_store = store.clone();
        return view()
            .p(px(6.))
            .child(row.on_press(move |_: &PressEvent| page_store.set_page(Page::Tokens)))
            .into_element();
    }
    let close_store = store.clone();
    let manage_store = store.clone();
    let mut menu = dropdown_menu()
        .trigger(row)
        .placement(Placement::Top)
        .align(Align::Start)
        .on_open_change(move |event: &DropdownMenuEvent| {
            if let DropdownMenuEvent::OpenChange(false, _) = event {
                close_store.close_token_menu();
            }
        });
    for token in tokens {
        let id = token.id.clone();
        let active = active_id.as_deref() == Some(token.id.as_str());
        let activate_store = store.clone();
        menu = menu.child(
            dropdown_menu_item()
                .checked(active)
                .on_select(move || activate_store.activate_token(&id))
                .child(token.name.clone()),
        );
    }
    menu.child(dropdown_menu_separator())
        .child(
            dropdown_menu_item()
                .on_select(move || manage_store.set_page(Page::Tokens))
                .child("管理令牌"),
        )
        .into_element()
}

fn bottom_bar(store: Store, page: Page) -> impl IntoElement {
    let mut bar = navigation_bar().display_mode(NavigationBarDisplayMode::IconAndText);
    for (destination, label, icon) in [
        (Page::Repos, "仓库", IconName::Book),
        (Page::Tokens, "令牌", IconName::new_static("Key")),
        (Page::Settings, "设置", IconName::Settings),
    ] {
        let item_store = store.clone();
        bar = bar.child(
            navigation_bar_item()
                .label(label)
                .icon(Some(icon))
                .selected(page == destination)
                .on_press(move || item_store.set_page(destination)),
        );
    }
    bar
}

/// The titlebar search field, the same miuix search bar as the phone shell.
fn search_box(store: Store) -> impl IntoElement {
    let value_store = store.clone();
    let change_store = store.clone();
    let width_store = store.clone();
    let bar = search_bar()
        .value(move || SharedString::from(value_store.state.borrow().query.clone()))
        .placeholder("搜索仓库…")
        .cancel_text("清除")
        .on_change(move |value: &SharedString| {
            change_store.set_query(value.to_string());
        })
        .element_ref(&store.search_ref);
    view()
        .w(move || {
            let width = width_store.viewport.get().0;
            px((width * 0.3).clamp(180., 480.))
        })
        .child(bar)
}

/// The desktop window strip: the brand, the active token, the search field
/// and the theme toggle. The native caption buttons occupy the top-right
/// 138x32.
fn titlebar(store: Store, page: Page) -> impl IntoElement {
    let token_store = store.clone();
    let toggle_store = store.clone();
    view()
        .h(px(theme::TITLEBAR_HEIGHT))
        .flex_shrink_0()
        .flex()
        .items_center()
        .bg(theme().color(MIUIX_BACKGROUND))
        .border_b_1()
        .border_color(theme().color(DIVIDER_LINE))
        .child(
            view()
                .h_full()
                .flex()
                .items_center()
                .gap(px(10.))
                .pl(px(14.))
                .pr(px(4.))
                .window_drag(true)
                .child(
                    view()
                        .flex()
                        .items_center()
                        .text_color(theme().color(PRIMARY))
                        .child(icon().name(IconName::Book)),
                )
                .child(
                    miuix_text()
                        .text_type(MiuixTextType::Body2)
                        .weight(MiuixTextWeight::Medium)
                        .child("GitHub Fork 同步"),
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
                    .text_size(px(12.))
                    .text_color(theme().color(ON_SURFACE_VARIANT_SUMMARY)),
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
                    this.child(search_box(store.clone()))
                })
                .when(page != Page::Repos, |this| this.window_drag(true)),
        )
        .child(
            icon_button()
                .icon(IconName::Theme)
                .on_press(move || toggle_store.toggle_theme()),
        )
        .child(
            view()
                .w(px(CAPTION_WIDTH * 3.))
                .h_full()
                .flex_shrink_0()
                .window_drag(true),
        )
}

fn statusbar(store: Store) -> impl IntoElement {
    let counts_store = store.clone();
    let state_store = store.clone();
    view()
        .flex_shrink_0()
        .w_full()
        .flex()
        .flex_col()
        .bg(theme().color(SURFACE_CONTAINER))
        .child(horizontal_divider().inset(0.))
        .child(
            view()
                .h(px(theme::STATUS_HEIGHT))
                .w_full()
                .flex()
                .items_center()
                .gap(px(6.))
                .px(px(14.))
                .child(dynamic(move || {
                    counts_store.revision.get();
                    let state = counts_store.state.borrow();
                    miuix_text()
                        .text_type(MiuixTextType::Footnote2)
                        .tone(MiuixTextTone::Muted)
                        .child(format!(
                            "{} 个仓库 · 已选 {} · 并发 {}",
                            state.repos.len(),
                            state.sync_selected.len(),
                            state.settings.value.concurrency
                        ))
                }))
                .child(view().flex_1())
                .child(dynamic(move || {
                    state_store.revision.get();
                    let state = state_store.state.borrow();
                    miuix_text()
                        .text_type(MiuixTextType::Footnote2)
                        .tone(MiuixTextTone::Muted)
                        .child(if state.syncing {
                            "同步中".to_owned()
                        } else if state.checking {
                            "检查中".to_owned()
                        } else {
                            "就绪".to_owned()
                        })
                })),
        )
}
