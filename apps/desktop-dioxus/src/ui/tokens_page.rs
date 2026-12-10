use dioxus_native::prelude::*;
use gfs_model::format;
use gfs_state::icon_name::Icon;

use crate::{
    app::AppModel,
    icons::IconView,
    ui::widgets::{Button, PageHeader, Tone, input_edge_style, input_face},
};

#[component]
pub fn TokensPage() -> Element {
    let model = use_context::<AppModel>();
    let _ = (model.revision)();
    let theme = model.theme();
    let palette = theme.palette;
    let state = model.state.borrow();
    let tokens = state.vault.tokens.clone();
    let active_id = state.vault.active_id.clone();
    let editing = state.editing_token.clone();
    let revealed = state.revealed_token.clone();
    drop(state);

    let mut name = use_signal(String::new);
    let mut value = use_signal(String::new);
    let mut name_focused = use_signal(|| false);
    let mut token_focused = use_signal(|| false);
    let name_value = name();
    let value_value = value();
    let (name_face, name_class) = input_face(&palette, name_focused(), !name_value.is_empty());
    let name_edge = input_edge_style(&palette, name_focused(), !name_value.is_empty());
    let (token_face, token_class) = input_face(&palette, token_focused(), !value_value.is_empty());
    let token_edge = input_edge_style(&palette, token_focused(), !value_value.is_empty());

    let ink = palette.ink.css();
    let muted = palette.muted.css();
    let faint = palette.faint.css();
    let accent = palette.accent.css();
    let stroke = palette.stroke.css();
    let layer = palette.layer.css();
    let hover = palette.hover.css();
    let success = palette.success.css();
    let accent_bg = palette.accent.with_alpha(0.14).css();
    let mono = crate::theme::MONO;
    let on_accent = palette.on_accent.css();
    let font = theme.font(12.5);
    let label_font = theme.font(11.5);
    let mono_font = theme.font(11.5);
    let body_font = theme.font(13.0);
    let form_title = if editing.is_some() {
        "编辑 Token"
    } else {
        "添加 Token"
    };

    let mut model_save = model.clone();
    let mut model_cancel = model.clone();
    let mut model_name_focus = model.clone();
    let mut model_name_blur = model.clone();
    let mut model_value_focus = model.clone();
    let mut model_value_blur = model.clone();

    rsx! {
        div {
            style: "flex:1;min-width:0;min-height:0;display:flex;flex-direction:column;padding:12px;",
            PageHeader { title: "令牌".to_owned(), subtitle: "Token 使用当前 Windows 用户的 DPAPI 加密保存在本机".to_owned(), div {} }
            div {
                style: "flex:1;min-height:0;display:flex;flex-direction:column;gap:12px;margin-top:12px;overflow-y:auto;overflow-x:hidden;",
                div {
                    style: "padding:12px 16px;border-radius:6px;background:{layer};border:1px solid {stroke};display:flex;flex-direction:column;gap:10px;",
                    div {
                        style: "display:flex;align-items:center;gap:8px;",
                        IconView { icon: Icon::KeyRound, size: 20.0, color: accent.clone() }
                        div { style: "font-size:{body_font}px;color:{ink};", "{form_title}" }
                    }
                    div {
                        style: "display:flex;align-items:flex-end;gap:12px;",
                        div {
                            style: "width:240px;flex:0 0 240px;display:flex;flex-direction:column;gap:4px;",
                            span { style: "font-size:{label_font}px;color:{muted};", "名称" }
                            div {
                                style: "position:relative;height:32px;",
                                input {
                                    r#type: "text",
                                    value: "{name_value}",
                                    class: "{name_class}",
                                    aria_label: "名称",
                                    style: "width:100%;height:32px;{name_face}border-radius:4px;padding:0 8px;font-size:{body_font}px;color:{ink};",
                                    oninput: move |event| name.set(event.value()),
                                    onfocus: move |_| {
                                        name_focused.set(true);
                                        model_name_focus.typing.set(true);
                                    },
                                    onblur: move |_| {
                                        name_focused.set(false);
                                        model_name_blur.typing.set(false);
                                    },
                                }
                                div { style: "{name_edge}" }
                                if name_value.is_empty() {
                                    div { style: "position:absolute;left:8px;top:8px;font-size:{body_font}px;color:{faint};pointer-events:none;", "名称" }
                                }
                            }
                        }
                        div {
                            style: "flex:1;min-width:0;display:flex;flex-direction:column;gap:4px;",
                            span { style: "font-size:{label_font}px;color:{muted};", "Token" }
                            div {
                                style: "position:relative;height:32px;",
                                input {
                                    r#type: "text",
                                    value: "{value_value}",
                                    class: "{token_class}",
                                    aria_label: "Token",
                                    style: "width:100%;height:32px;{token_face}border-radius:4px;padding:0 8px;font-size:{body_font}px;color:{ink};font-family:{mono};",
                                    oninput: move |event| value.set(event.value()),
                                    onfocus: move |_| {
                                        token_focused.set(true);
                                        model_value_focus.typing.set(true);
                                    },
                                    onblur: move |_| {
                                        token_focused.set(false);
                                        model_value_blur.typing.set(false);
                                    },
                                }
                                div { style: "{token_edge}" }
                                if value_value.is_empty() {
                                    div { style: "position:absolute;left:8px;top:8px;font-size:{body_font}px;color:{faint};pointer-events:none;font-family:{mono};", "Token（ghp_…）" }
                                }
                            }
                        }
                    }
                    div { style: "font-size:{label_font}px;color:{faint};", "建议使用仅授予 repo、workflow 权限的 fine-grained 或 classic token。" }
                    div {
                        style: "display:flex;align-items:center;gap:8px;",
                        Button {
                            label: if editing.is_some() { "保存修改".to_owned() } else { "保存 Token".to_owned() },
                            icon: Some(Icon::Check),
                            tone: Tone::Accent,
                            onclick: move |_| {
                                let name_value = name();
                                let token_value = value();
                                let mut saved = false;
                                model_save.update(|app| {
                                    saved = app.save_token(name_value.clone(), token_value.clone());
                                });
                                if saved {
                                    name.set(String::new());
                                    value.set(String::new());
                                }
                            },
                        }
                        if editing.is_some() {
                            Button {
                                label: "取消".to_owned(),
                                onclick: move |_| {
                                    model_cancel.update(|app| app.cancel_edit_token());
                                    name.set(String::new());
                                    value.set(String::new());
                                },
                            }
                        }
                    }
                }
                div {
                    style: "font-size:{font}px;color:{muted};font-weight:400;padding:4px 0;",
                    "已保存的 Token（{tokens.len()}）"
                }
                div {
                    style: "flex:1;min-height:0;display:flex;flex-direction:column;gap:8px;overflow:hidden;",
                    if tokens.is_empty() {
                        div { style: "padding:24px;text-align:center;color:{faint};font-size:{font}px;", "还没有保存任何 Token。" }
                    }
                    for token in tokens.iter() {
                        {
                            let token = token.clone();
                            let id = token.id.clone();
                            let is_active = active_id.as_deref() == Some(id.as_str());
                            let is_revealed = revealed.as_deref() == Some(id.as_str());
                            let shown = if is_revealed {
                                token.value.clone()
                            } else {
                                format::mask_token(&token.value)
                            };
                            let model_activate = model.clone();
                            let model_reveal = model.clone();
                            let model_edit = model.clone();
                            let model_delete = model.clone();
                            let dot = if is_active { success.clone() } else { faint.clone() };
                            let id_activate = id.clone();
                            let id_reveal = id.clone();
                            let id_edit = id.clone();
                            let id_delete = id.clone();
                            rsx! {
                                div {
                                    key: "{id}",
                                    style: "padding:12px 16px;border-radius:6px;background:{layer};border:1px solid {stroke};display:flex;align-items:center;gap:10px;",
                                    div { style: "width:8px;height:8px;border-radius:50%;background:{dot};flex:0 0 auto;" }
                                    span { style: "width:160px;flex:0 0 160px;font-size:{font}px;color:{ink};white-space:nowrap;overflow:hidden;text-overflow:ellipsis;", "{token.name}" }
                                    span { style: "flex:1;min-width:0;font-size:{mono_font}px;color:{muted};font-family:{mono};white-space:nowrap;overflow:hidden;text-overflow:ellipsis;", "{shown}" }
                                    if is_active {
                                        span { style: "height:18px;padding:0 7px;display:flex;align-items:center;border-radius:9px;background:{accent_bg};color:{accent};font-size:{label_font}px;", "当前" }
                                    } else {
                                        button {
                                            class: "g-hover",
                                            style: "height:24px;padding:0 8px;border-radius:4px;font-size:{label_font}px;color:{muted};",
                                            onclick: move |_| model_activate.update(|app| app.activate_token(&id_activate)),
                                            "设为当前"
                                        }
                                    }
                                    button {
                                        class: "g-icon-btn",
                                        style: "width:28px;height:28px;display:flex;align-items:center;justify-content:center;border-radius:4px;",
                                        onclick: move |_| {
                                            model_reveal.update(|app| {
                                                if app.revealed_token.as_deref() == Some(id_reveal.as_str()) {
                                                    app.revealed_token = None;
                                                } else {
                                                    app.revealed_token = Some(id_reveal.clone());
                                                }
                                            });
                                        },
                                        IconView { icon: if is_revealed { Icon::EyeOff } else { Icon::Eye }, size: 15.0, color: muted.clone() }
                                    }
                                    button {
                                        class: "g-icon-btn",
                                        style: "width:28px;height:28px;display:flex;align-items:center;justify-content:center;border-radius:4px;",
                                        onclick: move |_| {
                                            model_edit.update(|app| {
                                                if let Some((next_name, next_value)) = app.edit_token(&id_edit) {
                                                    name.set(next_name);
                                                    value.set(next_value);
                                                }
                                            });
                                        },
                                        IconView { icon: Icon::Pencil, size: 15.0, color: muted.clone() }
                                    }
                                    button {
                                        class: "g-icon-btn",
                                        style: "width:28px;height:28px;display:flex;align-items:center;justify-content:center;border-radius:4px;",
                                        onclick: move |_| model_delete.update(|app| app.open_delete_token(&id_delete)),
                                        IconView { icon: Icon::Trash, size: 15.0, color: muted.clone() }
                                    }
                                }
                            }
                        }
                    }
                }
                div { style: "font-size:{label_font}px;color:{faint};line-height:1.5;", "Token 仅以密文保存在 %APPDATA%\\github-fork-sync\\tokens.dat，所有请求只发送给 api.github.com。" }
            }
        }
    }
}
