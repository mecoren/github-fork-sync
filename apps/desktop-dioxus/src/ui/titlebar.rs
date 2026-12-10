use dioxus_native::prelude::*;
use gfs_settings::{Page, ThemePref};
use gfs_state::icon_name::Icon;

use crate::{app::AppModel, icons::IconView, theme};

#[component]
pub fn TitleBar() -> Element {
    let model = use_context::<AppModel>();
    let _ = (model.revision)();
    let theme_state = model.theme();
    let palette = theme_state.palette;
    let state = model.state.borrow();
    let page = state.page;
    let query = state.query.clone();
    let token_name = state
        .active_token_name()
        .map(str::to_owned)
        .unwrap_or_else(|| "未选择 Token".to_owned());
    drop(state);

    let platform = model.platform;
    let drag = move |_event: MouseEvent| platform.drag();
    let double_click = move |_event: MouseEvent| platform.double_click_titlebar();
    let stop = move |event: MouseEvent| event.stop_propagation();

    let title_font = theme_state.font(14.0);
    let token_font = theme_state.font(12.0);
    let ink = palette.ink.css();
    let muted = palette.muted.css();
    let accent = palette.accent.css();
    let theme_icon = Icon::Contrast;
    let maximize_icon = if model.is_maximized() {
        Icon::WindowRestore
    } else {
        Icon::WindowMaximize
    };
    let mut model_theme = model.clone();
    let mut model_minimize = model.clone();
    let mut model_maximize = model.clone();
    let mut model_close = model.clone();
    let mut theme_hover = use_signal(|| 0u64);

    rsx! {
        div {
            style: "height:48px;flex:0 0 48px;display:flex;align-items:center;padding:0 4px 0 12px;gap:10px;",
            onmousedown: drag,
            ondoubleclick: double_click,
            div {
                style: "display:flex;align-items:center;gap:10px;min-width:0;flex:0 0 auto;",
                IconView { icon: Icon::GitFork, size: 24.0, color: accent.clone() }
                div {
                    style: "font-size:{title_font}px;color:{ink};white-space:nowrap;",
                    "GitHub Fork 同步"
                }
                div {
                    style: "font-size:{token_font}px;color:{muted};max-width:160px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;",
                    "{token_name}"
                }
            }
            div { style: "flex:1;height:100%;" }
            if page == Page::Repos {
                SearchBox { query, focused_hint: model.typing() }
            } else {
                div { style: "width:1px;" }
            }
            div { style: "flex:1;height:100%;" }
            div {
                style: "display:flex;align-items:center;height:32px;flex:0 0 auto;",
                button {
                    class: "g-caption",
                    style: "width:46px;height:32px;display:flex;align-items:center;justify-content:center;border-radius:4px;color:{ink};",
                    onmousedown: stop,
                    onmouseenter: move |_| theme_hover.set(theme_hover() + 1),
                    onclick: move |_| {
                        model_theme.update(|app| {
                            let current = theme::resolve_dark(app.settings.value.theme, model_theme.system_dark);
                            app.set_theme(if current { ThemePref::Light } else { ThemePref::Dark });
                        });
                    },
                    IconView { icon: theme_icon, size: 16.0, color: ink.clone(), motion: true, trigger: Some(theme_hover()) }
                }
                button {
                    class: "g-caption",
                    style: "width:46px;height:32px;display:flex;align-items:center;justify-content:center;border-radius:4px;color:{ink};",
                    onmousedown: stop,
                    onclick: move |_| model_minimize.platform.minimize(),
                    IconView { icon: Icon::WindowMinimize, size: 16.0, color: ink.clone() }
                }
                button {
                    class: "g-caption",
                    style: "width:46px;height:32px;display:flex;align-items:center;justify-content:center;border-radius:4px;color:{ink};",
                    onmousedown: stop,
                    onclick: move |_| {
                        model_maximize.platform.toggle_maximize();
                        model_maximize.maximized.set(model_maximize.platform.is_maximized());
                    },
                    IconView { icon: maximize_icon, size: 16.0, color: ink.clone() }
                }
                button {
                    class: "g-caption-close",
                    style: "width:46px;height:32px;display:flex;align-items:center;justify-content:center;border-radius:4px;color:{ink};",
                    onmousedown: stop,
                    onclick: move |_| model_close.platform.close(),
                    IconView { icon: Icon::WindowClose, size: 16.0, color: ink.clone() }
                }
            }
        }
    }
}

#[component]
fn SearchBox(query: String, focused_hint: bool) -> Element {
    let model = use_context::<AppModel>();
    let _ = (model.revision)();
    let theme_state = model.theme();
    let palette = theme_state.palette;
    let width = ((model.viewport_width)() * 0.3).clamp(180.0, 480.0);
    let font = theme_state.font(13.0);
    let hint_font = theme_state.font(11.0);
    let ink = palette.ink.css();
    let faint = palette.faint.css();
    let muted = palette.muted.css();
    let accent = palette.accent.css();
    let stroke_strong = palette.stroke_strong.css();
    let filled = !query.is_empty();
    let (face, face_class) = crate::ui::widgets::input_face(&palette, focused_hint, filled);
    let edge = crate::ui::widgets::input_edge_style(&palette, focused_hint, filled);
    let icon_color = if query.is_empty() {
        muted.clone()
    } else {
        accent.clone()
    };
    let hint_visible = query.is_empty() && !focused_hint;
    let stop = move |event: MouseEvent| event.stop_propagation();
    let mut model_focus = model.clone();
    let mut model_blur = model.clone();
    let mut model_input = model.clone();
    let mounted =
        use_hook(|| std::rc::Rc::new(std::cell::RefCell::new(None::<std::rc::Rc<MountedData>>)));
    let mounted_mount = mounted.clone();
    let mounted_effect = mounted.clone();
    let model_effect = model.clone();
    use_effect(move || {
        let _ = (model_effect.search_focus)();
        if let Some(data) = mounted_effect.borrow().as_ref() {
            let focus = data.set_focus(true);
            dioxus_native::prelude::spawn(async move {
                let _ = focus.await;
            });
        }
    });

    rsx! {
        div {
            style: "position:relative;width:{width}px;height:32px;flex:0 1 auto;min-width:0;",
            onmousedown: stop,
            div {
                style: "position:absolute;left:9px;top:8px;pointer-events:none;",
                IconView { icon: Icon::Search, size: 16.0, color: icon_color.clone() }
            }
            input {
                r#type: "text",
                value: "{query}",
                class: "{face_class}",
                aria_label: "搜索仓库",
                style: "width:100%;height:32px;{face}border-radius:4px;padding:0 62px 0 31px;font-size:{font}px;color:{ink};",
                onmousedown: stop,
                onmounted: move |event| {
                    *mounted_mount.borrow_mut() = Some(event.data());
                },
                onfocus: move |_| model_focus.typing.set(true),
                onblur: move |_| model_blur.typing.set(false),
                oninput: move |event| {
                    let value = event.value();
                    model_input.update(|app| {
                        app.query = value;
                        app.query_changed();
                    });
                },
            }
            div { style: "{edge}" }
            if query.is_empty() {
                div {
                    style: "position:absolute;left:31px;top:8px;font-size:{font}px;color:{faint};line-height:16px;pointer-events:none;",
                    "搜索仓库…"
                }
            }
            if hint_visible {
                div {
                    style: "position:absolute;right:7px;top:8px;height:18px;padding:0 5px;display:flex;align-items:center;border:1px solid {stroke_strong};border-radius:3px;font-size:{hint_font}px;color:{faint};pointer-events:none;",
                    "Ctrl+F"
                }
            }
        }
    }
}
