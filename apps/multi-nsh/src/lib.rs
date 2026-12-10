//! `multi-nsh`: the Native Shell (nsh) port of the GPUI baseline.

mod icons;
mod secure;
mod store;
mod theme;
mod ui;

use nsh_core::element::desktop::{current_window, window as app_window};
use nsh_core::keymap::{OverFocused, When};
use nsh_core::prelude::*;
use store::Store;

/// The app's UI set, registered so nsh's Rust and TSX sides share one registry.
#[native_module("multi-nsh/native")]
fn native(registry: &mut Registry) {
    registry.register::<App>();
}

/// The app root: one window on the desktops, the app's screen elsewhere.
#[component]
pub fn App() -> impl IntoElement {
    let store = Store::new();
    provide_context(store.clone());
    // Android's back gesture leaves a repository's details before the
    // system handles it (and closes the app on the list page).
    let back_store = store.clone();
    on_back_press(move || {
        if back_store.mobile_detail.get_untracked() {
            back_store.close_mobile_detail();
            true
        } else {
            false
        }
    });
    let setup = store.window_setup();
    let content_store = store.clone();
    app_window()
        .id("main")
        .title("GitHub Fork 同步")
        .default_size(setup.size)
        .default_position(setup.position)
        .default_mode(setup.mode)
        .attributes(setup.attributes)
        .content(move || root(content_store.clone()))
}

fn root(store: Store) -> impl IntoElement {
    let window = current_window();
    // 快捷键必须绑在窗口内容里：绑在 App 根上时它属于平台宿主窗口，
    // 而界面在 `app_window()` 创建的窗口里，按键不会到达。`App` 作用域
    // 让同一个绑定在所有窗口生效；`Always` 让输入框聚焦时也优先于编辑器
    // 自己的 Ctrl+F（向右移光标）。
    let search_key_store = store.clone();
    on_key_with(
        "ctrl+f",
        KeyOptions {
            scope: KeyScope::App,
            when: When::Always,
            over_focused: OverFocused::Always,
            ..KeyOptions::default()
        },
        move |_| search_key_store.focus_search(),
    );
    let save_store = store.clone();
    effect(move || {
        if let Some(state) = window.state() {
            save_store.window_state_changed(&state);
        }
    });
    let outer = store.clone();
    dynamic(move || {
        let store = outer.clone();
        let palette = store.palette();
        let page = store.page.get();
        let ready = store.ui_ready.get();
        let bg = palette.background;
        let key_store = store.clone();
        let layout_store = store.clone();
        let nav_store = store.clone();
        let nav = dynamic(move || {
            nav_store.revision.get();
            ui::nav::render(nav_store.clone(), palette)
        });
        let status_store = store.clone();
        let statusbar = dynamic(move || {
            status_store.revision.get();
            ui::statusbar::render(status_store.clone(), palette)
        });
        if !ready {
            let loading = view()
                .flex_1()
                .min_h(px(0.))
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(13. * palette.scale))
                .text_color(palette.muted)
                .child(text("正在加载界面…"));
            if store.mobile {
                return view()
                    .size_full()
                    .flex()
                    .flex_col()
                    .font_family(theme::SANS)
                    .text_size(px(theme::BASE_FONT * palette.scale))
                    .line_height(px(theme::BASE_FONT * palette.scale * theme::LINE_HEIGHT))
                    .text_color(palette.ink)
                    .bg(bg)
                    .child(ui::mobile::shell(
                        store.clone(),
                        palette,
                        page,
                        view()
                            .size_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_size(px(13. * palette.scale))
                            .text_color(palette.muted)
                            .child(text("正在加载界面…")),
                    ));
            }
            return view()
                .size_full()
                .flex()
                .flex_col()
                .font_family(theme::SANS)
                .text_size(px(theme::BASE_FONT * palette.scale))
                .line_height(px(theme::BASE_FONT * palette.scale * theme::LINE_HEIGHT))
                .text_color(palette.ink)
                .bg(bg)
                .child(ui::titlebar::render(store.clone(), palette))
                .child(
                    view()
                        .flex_1()
                        .min_h(px(0.))
                        .flex()
                        .child(nav)
                        .child(loading),
                );
        }
        let page_view = match page {
            gfs_settings::Page::Repos => {
                if store.mobile {
                    ui::repo_mobile::render(store.clone(), palette).into_element()
                } else {
                    ui::repo_page::render(store.clone(), palette).into_element()
                }
            }
            gfs_settings::Page::Tokens => {
                ui::tokens_page::render(store.clone(), palette).into_element()
            }
            gfs_settings::Page::Settings => {
                ui::settings_page::render(store.clone(), palette).into_element()
            }
        };
        let enter_opacity = store.enter_opacity;
        let enter_slide = store.enter_slide;
        let dialog_store = store.clone();
        let dialog_cond = store.clone();
        let toast_store = store.clone();
        let toast_cond = store.clone();
        let token_menu_store = store.clone();
        let token_menu_cond = store.clone();
        let table_menu_store = store.clone();
        let table_menu_cond = store.clone();
        let dialogs = when(
            move || {
                dialog_cond.revision.get();
                dialog_cond.state.borrow().dialog.is_some()
            },
            move || {
                let store = dialog_store.clone();
                dynamic(move || {
                    store.revision.get();
                    ui::dialogs::render(store.clone(), palette)
                })
            },
        );
        let toasts = when(
            move || {
                toast_cond.revision.get();
                toast_cond.state.borrow().toast.is_some()
            },
            move || {
                let store = toast_store.clone();
                dynamic(move || {
                    store.revision.get();
                    ui::toasts::render(store.clone(), palette)
                })
            },
        );
        let token_menu = when(
            move || {
                token_menu_cond.revision.get();
                let state = token_menu_cond.state.borrow();
                state.token_menu_open && !state.vault.tokens.is_empty()
            },
            move || {
                let store = token_menu_store.clone();
                dynamic(move || {
                    store.revision.get();
                    ui::nav::token_menu(store.clone(), palette)
                })
            },
        );
        let table_menu = when(
            move || {
                table_menu_cond.revision.get();
                table_menu_cond.state.borrow().table_menu.is_some()
            },
            move || {
                let store = table_menu_store.clone();
                dynamic(move || {
                    store.revision.get();
                    ui::table_menu::render(store.clone(), palette)
                })
            },
        );
        let content = view()
            .flex_1()
            .min_w(px(0.))
            .min_h(px(0.))
            .relative()
            .overflow_hidden()
            .child(
                view()
                    .size_full()
                    .bind_opacity(&enter_opacity)
                    .bind_translate_y(&enter_slide)
                    .child(page_view),
            );
        let body = if store.mobile {
            ui::mobile::shell(store.clone(), palette, page, content)
        } else {
            view()
                .flex_1()
                .min_h(px(0.))
                .flex()
                .flex_col()
                .child(ui::titlebar::render(store.clone(), palette))
                .child(
                    view().flex_1().min_h(px(0.)).flex().child(nav).child(
                        view()
                            .flex_1()
                            .min_w(px(0.))
                            .min_h(px(0.))
                            .flex()
                            .flex_col()
                            .child(content)
                            .child(statusbar),
                    ),
                )
        };
        view()
            .size_full()
            .flex()
            .flex_col()
            .font_family(theme::SANS)
            .text_size(px(theme::BASE_FONT * palette.scale))
            .line_height(px(theme::BASE_FONT * palette.scale * theme::LINE_HEIGHT))
            .text_color(palette.ink)
            .bg(bg)
            .on_key_down(move |event: &KeyEvent| {
                key_store.handle_key(event);
            })
            .on_layout(move |bounds: &Bounds<Points>| {
                layout_store.set_viewport(bounds.size.width.0, bounds.size.height.0);
            })
            .child(body)
            .child(dialogs)
            .child(toasts)
            .child(token_menu)
            .child(table_menu)
    })
}
