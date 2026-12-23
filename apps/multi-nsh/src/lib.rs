//! `multi-nsh`: the Native Shell (nsh) port of the GPUI baseline, built on
//! nsh 0.10 with an app-owned Nothing-inspired design system.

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
        if back_store.settings_picker.get_untracked().is_some() {
            back_store.close_settings_picker();
            true
        } else if back_store.state.borrow().dialog.is_some() {
            back_store.close_dialog();
            true
        } else if back_store.state.borrow().table_menu.is_some() {
            back_store.close_table_menu();
            true
        } else if back_store.mobile_detail.get_untracked() {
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
        let page = store.page.get();
        let ready = store.ui_ready.get();
        let palette = store.palette();
        let page_view = if !ready {
            loading_view(store.clone(), palette).into_element()
        } else {
            match page {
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
            }
        };
        let dialog_store = store.clone();
        let dialog_cond = store.clone();
        let toast_store = store.clone();
        let toast_cond = store.clone();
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
        let picker_store = store.clone();
        let picker_cond = store.clone();
        let settings_picker = when(
            move || picker_cond.settings_picker.get().is_some(),
            move || {
                let store = picker_store.clone();
                dynamic(move || {
                    ui::settings_page::render_picker(
                        store.clone(),
                        palette,
                        store.settings_picker.get(),
                    )
                })
            },
        );
        // 覆盖层宿主必须让空白区域点击穿透：铺满全窗的 view 默认会命中整窗，
        // 会把下面外壳的按钮全部挡掉；BoxNone 只命中实际子节点（对话框/菜单）。
        let overlays = view()
            .absolute()
            .inset(px(0.))
            .pointer_events(PointerEvents::BoxNone)
            .child(settings_picker)
            .child(dialogs)
            .child(table_menu);
        let layout_store = store.clone();
        let key_store = store.clone();
        let shell = ui::shell::root(store, page, palette, page_view, toasts, overlays);
        view()
            .size_full()
            .on_key_down(move |event: &KeyEvent| {
                key_store.handle_key(event);
            })
            .on_layout(move |bounds: &Bounds<Points>| {
                layout_store.set_viewport(bounds.size.width.0, bounds.size.height.0);
            })
            .child(shell)
    })
}

fn loading_view(store: Store, palette: crate::theme::Palette) -> impl IntoElement {
    let _ = store;
    view()
        .size_full()
        .bg(palette.background)
        .child(crate::ui::widgets::loading_state(
            palette,
            "正在加载界面…",
            "GITHUB FORK SYNC",
        ))
}
