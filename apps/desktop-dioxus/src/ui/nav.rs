use std::time::Instant;

use dioxus_native::prelude::*;
use gfs_settings::Page;
use gfs_state::{icon_name::Icon, page_icon, page_label};

use crate::{app::AppModel, icons::IconView};

const PAGES: [Page; 3] = [Page::Repos, Page::Tokens, Page::Settings];

#[component]
pub fn Nav() -> Element {
    let model = use_context::<AppModel>();
    let _ = (model.revision)();
    let theme = model.theme();
    let palette = theme.palette;
    let state = model.state.borrow();
    let expanded = state.nav_expanded;
    let width: f32 = if expanded { 184.0 } else { 48.0 };
    let page = state.page;
    let token_name = state
        .active_token_name()
        .map(str::to_owned)
        .unwrap_or_else(|| "未选择 Token".to_owned());
    let has_token = state.active_token().is_some();
    let token_menu_open = state.token_menu_open;
    let tokens = state.vault.tokens.clone();
    let active_id = state.vault.active_id.clone();
    drop(state);

    let ink = palette.ink.css();
    let muted = palette.muted.css();
    let accent = palette.accent.css();
    let hover_strong = palette.hover_strong.css();
    let stroke_strong = palette.stroke_strong.css();
    let flyout = palette.flyout_opaque().css();
    let success = palette.success.css();
    let faint = palette.faint.css();
    let font = theme.font(13.0);
    let footer_font = theme.font(12.5);
    let selected_index = PAGES.iter().position(|item| *item == page).unwrap_or(0);
    let mut nav_from = use_signal(|| selected_index);
    let mut nav_to = use_signal(|| selected_index);
    let mut nav_start = use_signal(Instant::now);
    let mut item_hover = use_signal(|| (usize::MAX, 0u64));
    let nav_model_effect = model.clone();
    use_effect(move || {
        let _ = (nav_model_effect.revision)();
        let current = nav_model_effect.state.borrow().page;
        let index = PAGES.iter().position(|item| *item == current).unwrap_or(0);
        let mut to = nav_to;
        if to() != index {
            let mut from = nav_from;
            from.set(to());
            to.set(index);
            let mut start = nav_start;
            start.set(Instant::now());
            nav_model_effect.start_animation(220);
        }
    });
    let nav_t = ((nav_start)().elapsed().as_secs_f32() / 0.220).min(1.0);
    if !model.reduce_motion && nav_t < 1.0 {
        // 仅在指示器位移的 220ms 内订阅帧时钟。
        let _ = (model.frame)();
    }
    let nav_eased = if model.reduce_motion {
        1.0
    } else {
        crate::theme::ease_move(nav_t)
    };
    let from_index = (nav_from)() as f32;
    let to_index = (nav_to)() as f32;
    let indicator_top = (from_index + (to_index - from_index) * nav_eased) * 40.0 + 10.0;
    let menu_width: f32 = (width - 8.0).max(40.0);
    let dot = if has_token {
        success.clone()
    } else {
        faint.clone()
    };
    let model_footer = model.clone();

    let nav_model = model.clone();
    let model_close_menu = model.clone();
    rsx! {
        div {
            style: "position:relative;width:{width}px;flex:0 0 {width}px;height:100%;display:flex;flex-direction:column;padding:8px 4px;gap:4px;min-width:0;",
            button {
                class: "g-hover",
                style: "height:36px;flex:0 0 36px;display:flex;align-items:center;padding:0 12px;border-radius:4px;color:{muted};",
                onclick: move |_| nav_model.update(|app| app.toggle_nav()),
                IconView { icon: Icon::Menu, size: 16.0, color: muted.clone(), motion: true }
            }
            div {
                style: "position:relative;display:flex;flex-direction:column;gap:4px;",
                div {
                    style: "position:absolute;left:0;top:{indicator_top}px;width:3px;height:16px;border-radius:2px;background:{accent};",
                }
                for (index, item) in PAGES.iter().enumerate() {
                    {
                        let item = *item;
                        let selected = item == page;
                        let model_item = model.clone();
                        let p = if selected { palette.hover_strong } else { palette.hover };
                        let _ = p;
                        let item_color = if selected { ink.clone() } else { muted.clone() };
                        let background = if selected { hover_strong.clone() } else { "transparent".to_owned() };
                        let class = if selected { "g-nav-item selected" } else { "g-nav-item" };
                        let hover_tick = if (item_hover)().0 == index {
                            Some((item_hover)().1)
                        } else {
                            None
                        };
                        rsx! {
                            button {
                                key: "{index}",
                                class: "{class}",
                                style: "height:36px;flex:0 0 36px;display:flex;align-items:center;gap:12px;padding:0 12px;border-radius:4px;background:{background};color:{item_color};font-size:{font}px;text-align:left;",
                                onclick: move |_| model_item.update(|app| app.set_page(item)),
                                onmouseenter: move |_| {
                                    let (_, tick) = item_hover();
                                    item_hover.set((index, tick + 1));
                                },
                                IconView { icon: page_icon(item), size: 16.0, color: item_color.clone(), motion: true, trigger: hover_tick }
                                if expanded {
                                    span { style: "white-space:nowrap;", "{page_label(item)}" }
                                }
                            }
                        }
                    }
                }
            }
            div { style: "flex:1;" }
            button {
                class: "g-hover",
                style: "height:36px;flex:0 0 36px;display:flex;align-items:center;gap:8px;padding:0 10px;border-radius:4px;color:{muted};min-width:0;",
                onclick: move |_| {
                    model_footer.update(|app| {
                        if app.vault.tokens.is_empty() {
                            app.set_page(Page::Tokens);
                        } else {
                            app.toggle_token_menu();
                        }
                    });
                },
                div { style: "width:7px;height:7px;border-radius:50%;background:{dot};flex:0 0 auto;" }
                if expanded {
                    div { style: "font-size:{footer_font}px;color:{muted};white-space:nowrap;overflow:hidden;text-overflow:ellipsis;flex:1;text-align:left;", "{token_name}" }
                    if !tokens.is_empty() {
                        IconView { icon: Icon::ChevronDown, size: 12.0, color: faint.clone() }
                    }
                }
            }
            if token_menu_open {
                div {
                    style: "position:fixed;left:0;top:0;right:0;bottom:0;",
                    onclick: move |_| model_close_menu.update(|app| app.close_token_menu()),
                }
            }
            if token_menu_open {
                div {
                    style: "position:absolute;left:4px;bottom:52px;min-width:{menu_width}px;max-width:280px;padding:4px;border:1px solid {stroke_strong};border-radius:8px;background:{flyout};",
                    for token in tokens.iter() {
                        {
                            let id = token.id.clone();
                            let id_for_click = id.clone();
                            let is_active = active_id.as_deref() == Some(id.as_str());
                            let color = if is_active { accent.clone() } else { ink.clone() };
                            let model_token = model.clone();
                            rsx! {
                                button {
                                    key: "{id}",
                                    class: "g-menu-row",
                                    style: "width:100%;height:32px;display:flex;align-items:center;gap:8px;padding:0 12px;border-radius:4px;color:{color};font-size:{font}px;text-align:left;",
                                    onclick: move |_| model_token.update(|app| app.activate_token(&id_for_click)),
                                    if is_active {
                                        div { style: "width:3px;height:16px;border-radius:2px;background:{accent};flex:0 0 auto;" }
                                    }
                                    span { style: "white-space:nowrap;overflow:hidden;text-overflow:ellipsis;", "{token.name}" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
