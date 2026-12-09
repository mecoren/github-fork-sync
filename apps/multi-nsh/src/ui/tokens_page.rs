//! The tokens page: the add/edit card, the saved-token list and the
//! storage note. The two inputs live outside every reactive region so
//! focus and caret survive state changes.

use std::rc::Rc;

use nsh_core::element::input;
use nsh_core::prelude::*;

use gfs_model::format;

use crate::icons;
use crate::store::Store;
use crate::theme::{self, Palette};
use crate::ui::icon_motion::{self, Motion};
use crate::ui::widgets;

pub fn render(store: Store, palette: Palette) -> View {
    let count_store = store.clone();
    let empty_store = store.clone();
    let list_store = store.clone();
    let android = cfg!(target_os = "android");
    let security = if android {
        "Token 由 Android Keystore 派生的密钥加密，保存在应用沙盒"
    } else {
        "Token 使用当前 Windows 用户的 DPAPI 加密保存在本机"
    };
    let note = if android {
        "Token 仅以密文保存在应用沙盒的 tokens.dat，所有请求只发送给 api.github.com。"
    } else {
        "Token 仅以密文保存在 %APPDATA%\\github-fork-sync\\tokens.dat，所有请求只发送给 api.github.com。"
    };
    view()
        .size_full()
        .min_h(px(0.))
        .flex()
        .flex_col()
        .p(px(theme::PAGE_PADDING))
        .child(widgets::page_header(&palette, "令牌", security, view()))
        .child(
            scroll()
                .flex_1()
                .min_h(px(0.))
                .scrollbar(true)
                .mt(px(12.))
                .flex()
                .flex_col()
                .gap(px(12.))
                .child(add_card(store.clone(), palette))
                .child(
                    text(move || {
                        count_store.revision.get();
                        format!(
                            "已保存的 Token（{}）",
                            count_store.state.borrow().vault.tokens.len()
                        )
                    })
                    .text_size(palette.font(12.))
                    .font_weight(FontWeight::NORMAL)
                    .text_color(palette.muted)
                    .my(px(4.)),
                )
                .child(dynamic(move || {
                    list_store.revision.get();
                    token_list(list_store.clone(), palette)
                }))
                .child(when(
                    move || {
                        empty_store.revision.get();
                        empty_store.state.borrow().vault.tokens.is_empty()
                    },
                    move || {
                        text("还没有保存任何 Token。")
                            .py(px(28.))
                            .text_center()
                            .text_size(palette.font(12.5))
                            .text_color(palette.faint)
                    },
                ))
                .child(
                    view()
                        .mt(px(8.))
                        .p(px(12.))
                        .rounded(px(6.))
                        .bg(palette.layer)
                        .border_1()
                        .border_color(palette.stroke)
                        .text_size(palette.font(11.5))
                        .text_color(palette.muted)
                        .child(note),
                ),
        )
}

fn add_card(store: Store, palette: Palette) -> View {
    let editing_border = store.clone();
    let editing_title = store.clone();
    let editing_save = store.clone();
    let editing_cancel = store.clone();
    let name_focused: Rc<dyn Fn() -> bool> = Rc::new({
        let store = store.clone();
        move || store.token_name_focused.get()
    });
    let name_filled: Rc<dyn Fn() -> bool> = Rc::new({
        let store = store.clone();
        move || !store.token_name.get().trim().is_empty()
    });
    let value_focused: Rc<dyn Fn() -> bool> = Rc::new({
        let store = store.clone();
        move || store.token_value_focused.get()
    });
    let value_filled: Rc<dyn Fn() -> bool> = Rc::new({
        let store = store.clone();
        move || !store.token_value.get().trim().is_empty()
    });
    let clear_name_visible = name_filled.clone();
    let clear_value_visible = value_filled.clone();
    let eye_right = value_filled.clone();
    let name_value = store.clone();
    let name_change = store.clone();
    let name_focus = store.clone();
    let name_blur = store.clone();
    let value_value = store.clone();
    let value_change = store.clone();
    let value_focus = store.clone();
    let value_blur = store.clone();
    let mask_store = store.clone();
    let mask_icon_store = store.clone();
    let clear_name = store.clone();
    let save_store = store.clone();
    let cancel_store = store.clone();
    view()
        .px(px(16.))
        .py(px(12.))
        .rounded(px(6.))
        .border_1()
        .border_color(move || {
            if editing_border.editing.get() {
                palette.accent.opacity(0.6)
            } else {
                palette.stroke
            }
        })
        .bg(palette.layer)
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(
            view()
                .flex()
                .items_center()
                .gap(px(8.))
                .child(icons::icon(icons::key_round(), 20., palette.accent))
                .child(
                    text(move || {
                        if editing_title.editing.get() {
                            "编辑 Token".to_owned()
                        } else {
                            "添加 Token".to_owned()
                        }
                    })
                    .text_size(palette.font(13.))
                    .font_weight(FontWeight::NORMAL),
                ),
        )
        .child(
            view()
                .flex()
                .items_start()
                .gap(px(12.))
                .when(store.mobile, |this| this.flex_col())
                .child(
                    view()
                        .flex()
                        .flex_col()
                        .gap(px(4.))
                        .when(store.mobile, |this| this.w_full())
                        .when(!store.mobile, |this| this.w(px(240.)).flex_shrink_0())
                        .child(widgets::field_label(&palette, "名称"))
                        .child(
                            view()
                                .relative()
                                .h(px(32.))
                                .child(widgets::input_face(
                                    &palette,
                                    name_focused.clone(),
                                    name_filled.clone(),
                                    Some(("名称", 10., 10.)),
                                    view().flex().items_center().h_full().flex_1().child(
                                        input()
                                            .value(move || name_value.token_name.get())
                                            .on_change(move |text: &str| {
                                                name_change.token_name.set(text.to_owned())
                                            })
                                            .on_focus(move |_: &()| {
                                                name_focus.set_token_name_focused(true)
                                            })
                                            .on_blur(move |_: &()| {
                                                name_blur.set_token_name_focused(false)
                                            })
                                            .h_full()
                                            .flex_1()
                                            .pl(px(10.))
                                            .pr(px(30.))
                                            .text_size(palette.font(13.))
                                            .text_color(palette.ink)
                                            .caret_color(palette.accent)
                                            .placeholder_color(palette.faint),
                                    ),
                                ))
                                .child(when(
                                    move || clear_name_visible(),
                                    move || {
                                        view()
                                            .absolute()
                                            .right(px(4.))
                                            .top(px(4.))
                                            .w(px(24.))
                                            .h(px(24.))
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .rounded(px(4.))
                                            .cursor_pointer()
                                            .hover(move |s| s.bg(palette.hover))
                                            .on_press(move |_: &PressEvent| {
                                                clear_name.token_name.set(String::new())
                                            })
                                            .child(icons::icon(icons::x(), 12., palette.faint))
                                    },
                                )),
                        ),
                )
                .child(
                    view()
                        .flex()
                        .flex_col()
                        .gap(px(4.))
                        .when(store.mobile, |this| this.w_full())
                        .when(!store.mobile, |this| this.flex_1().min_w(px(0.)))
                        .child(widgets::field_label(&palette, "Token"))
                        .child(
                            view()
                                .relative()
                                .h(px(32.))
                                .child(widgets::input_face(
                                    &palette,
                                    value_focused.clone(),
                                    value_filled.clone(),
                                    Some(("Token（ghp_…）", 10., 34.)),
                                    view().flex().items_center().h_full().flex_1().child(
                                        input()
                                            .value(move || value_value.token_value.get())
                                            .masked(move || mask_store.token_masked.get())
                                            .on_change(move |text: &str| {
                                                value_change.token_value.set(text.to_owned())
                                            })
                                            .on_focus(move |_: &()| {
                                                value_focus.set_token_value_focused(true)
                                            })
                                            .on_blur(move |_: &()| {
                                                value_blur.set_token_value_focused(false)
                                            })
                                            .h_full()
                                            .flex_1()
                                            .pl(px(10.))
                                            .pr(px(62.))
                                            .text_size(palette.font(13.))
                                            .text_color(palette.ink)
                                            .caret_color(palette.accent)
                                            .placeholder_color(palette.faint),
                                    ),
                                ))
                                .child(
                                    view()
                                        .absolute()
                                        .right(move || {
                                            Length::from(px(if eye_right() { 28. } else { 4. }))
                                        })
                                        .top(px(4.))
                                        .w(px(24.))
                                        .h(px(24.))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .rounded(px(4.))
                                        .cursor_pointer()
                                        .hover(move |s| s.bg(palette.hover))
                                        .on_press(move |_: &PressEvent| {
                                            let masked = mask_icon_store.token_masked.get();
                                            mask_icon_store.token_masked.set(!masked);
                                        })
                                        .child(icons::icon(icons::eye(), 14., palette.faint)),
                                )
                                .child(when(
                                    move || clear_value_visible(),
                                    move || {
                                        let clear_store = store.clone();
                                        view()
                                            .absolute()
                                            .right(px(4.))
                                            .top(px(4.))
                                            .w(px(24.))
                                            .h(px(24.))
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .rounded(px(4.))
                                            .cursor_pointer()
                                            .hover(move |s| s.bg(palette.hover))
                                            .on_press(move |_: &PressEvent| {
                                                clear_store.token_value.set(String::new())
                                            })
                                            .child(icons::icon(icons::x(), 12., palette.faint))
                                    },
                                )),
                        ),
                ),
        )
        .child(
            view()
                .flex()
                .items_center()
                .gap(px(12.))
                .child(
                    text("建议使用仅授予 repo、workflow 权限的 fine-grained 或 classic token。")
                        .flex_1()
                        .min_w(px(0.))
                        .text_size(palette.font(11.5))
                        .text_color(palette.faint),
                )
                .child(
                    view()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .child(
                            widgets::button(&palette, widgets::Tone::Accent)
                                .on_mouse_enter(move |_: &MouseEvent| {
                                    icon_motion::play("save-token", Motion::Pop)
                                })
                                .child(icon_motion::moving_icon(
                                    "save-token",
                                    icons::check(),
                                    16.,
                                    Some(palette.on_accent),
                                    Motion::Pop,
                                ))
                                .child(text(move || {
                                    if editing_save.editing.get() {
                                        "保存修改".to_owned()
                                    } else {
                                        "保存 Token".to_owned()
                                    }
                                }))
                                .on_press(move |_: &PressEvent| save_store.save_token()),
                        )
                        .child(when(
                            move || editing_cancel.editing.get(),
                            move || {
                                let cancel_store = cancel_store.clone();
                                widgets::button(&palette, widgets::Tone::Plain)
                                    .child("取消")
                                    .on_press(move |_: &PressEvent| {
                                        cancel_store.cancel_edit_token()
                                    })
                            },
                        )),
                ),
        )
}

fn token_list(store: Store, palette: Palette) -> View {
    if store.mobile {
        return mobile_token_list(store, palette);
    }
    let tokens = store.state.borrow().vault.tokens.clone();
    let active_id = store.state.borrow().vault.active_id.clone();
    let revealed = store.state.borrow().revealed_token.clone();
    let mut list = view().flex().flex_col().gap(px(12.));
    for token in tokens {
        let active = active_id.as_deref() == Some(token.id.as_str());
        let revealed = revealed.as_deref() == Some(token.id.as_str());
        let shown = if revealed {
            token.value.clone()
        } else {
            format::mask_token(&token.value)
        };
        let eye = if revealed {
            icons::eye_off()
        } else {
            icons::eye()
        };
        let id_use = token.id.clone();
        let id_reveal = token.id.clone();
        let id_edit = token.id.clone();
        let id_delete = token.id.clone();
        let use_store = store.clone();
        let reveal_store = store.clone();
        let edit_store = store.clone();
        let delete_store = store.clone();
        let use_button = when(move || !active, {
            let store = use_store.clone();
            let id = id_use.clone();
            move || {
                let store = store.clone();
                let id = id.clone();
                widgets::button(&palette, widgets::Tone::Plain)
                    .child("设为当前")
                    .on_press(move |_: &PressEvent| store.activate_token(&id))
            }
        });
        let pal = palette;
        list = list.child(
            view()
                .px(px(16.))
                .py(px(12.))
                .rounded(px(6.))
                .border_1()
                .border_color(if active {
                    pal.accent.opacity(0.55)
                } else {
                    pal.stroke
                })
                .bg(pal.layer)
                .flex()
                .items_center()
                .gap(px(12.))
                .child(widgets::dot(
                    if active { pal.success } else { pal.faint },
                    8.,
                ))
                .child(
                    text(token.name.clone())
                        .w(px(160.))
                        .flex_shrink_0()
                        .overflow_hidden()
                        .truncate()
                        .text_size(pal.font(12.5))
                        .font_weight(FontWeight::NORMAL),
                )
                .child(
                    text(shown)
                        .flex_1()
                        .min_w(px(0.))
                        .font_family(theme::MONO)
                        .text_size(pal.font(11.5))
                        .text_color(pal.muted),
                )
                .child(when(
                    move || active,
                    move || {
                        text("当前")
                            .px(px(7.))
                            .h(px(18.))
                            .flex()
                            .items_center()
                            .rounded(px(9.))
                            .bg(pal.accent.opacity(0.14))
                            .text_size(pal.font(10.5))
                            .text_color(pal.accent)
                    },
                ))
                .child(use_button)
                .child(
                    widgets::icon_button(
                        &pal,
                        widgets::Tone::Ghost,
                        format!("token-eye-{id_reveal}"),
                        Motion::Blink,
                        eye,
                        None,
                    )
                    .on_press(move |_: &PressEvent| reveal_store.toggle_revealed_token(&id_reveal)),
                )
                .child(
                    widgets::icon_button(
                        &pal,
                        widgets::Tone::Ghost,
                        format!("token-edit-{id_edit}"),
                        Motion::Swing(-10.),
                        icons::pencil(),
                        None,
                    )
                    .on_press(move |_: &PressEvent| edit_store.edit_token(&id_edit)),
                )
                .child(
                    widgets::icon_button(
                        &pal,
                        widgets::Tone::Ghost,
                        format!("token-delete-{id_delete}"),
                        Motion::Swing(-10.),
                        icons::trash(),
                        None,
                    )
                    .on_press(move |_: &PressEvent| delete_store.open_delete_token(&id_delete)),
                ),
        );
    }
    list
}

fn mobile_token_list(store: Store, palette: Palette) -> View {
    let tokens = store.state.borrow().vault.tokens.clone();
    let active_id = store.state.borrow().vault.active_id.clone();
    let revealed = store.state.borrow().revealed_token.clone();
    let mut list = view().flex().flex_col().gap(px(12.));
    for token in tokens {
        let active = active_id.as_deref() == Some(token.id.as_str());
        let revealed = revealed.as_deref() == Some(token.id.as_str());
        let shown = if revealed {
            token.value.clone()
        } else {
            format::mask_token(&token.value)
        };
        let eye = if revealed {
            icons::eye_off()
        } else {
            icons::eye()
        };
        let id_use = token.id.clone();
        let id_reveal = token.id.clone();
        let id_edit = token.id.clone();
        let id_delete = token.id.clone();
        let use_store = store.clone();
        let reveal_store = store.clone();
        let edit_store = store.clone();
        let delete_store = store.clone();
        let pal = palette;
        let mut card = view()
            .px(px(12.))
            .py(px(10.))
            .rounded(px(6.))
            .border_1()
            .border_color(if active {
                pal.accent.opacity(0.55)
            } else {
                pal.stroke
            })
            .bg(pal.layer)
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(
                view()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(widgets::dot(
                        if active { pal.success } else { pal.faint },
                        8.,
                    ))
                    .child(
                        text(token.name.clone())
                            .flex_1()
                            .min_w(px(0.))
                            .overflow_hidden()
                            .truncate()
                            .text_size(pal.font(13.))
                            .font_weight(FontWeight::NORMAL),
                    )
                    .child(when(
                        move || active,
                        move || {
                            text("当前")
                                .px(px(7.))
                                .h(px(18.))
                                .flex()
                                .items_center()
                                .rounded(px(9.))
                                .bg(pal.accent.opacity(0.14))
                                .text_size(pal.font(10.5))
                                .text_color(pal.accent)
                        },
                    ))
                    .child(
                        widgets::icon_button(
                            &pal,
                            widgets::Tone::Ghost,
                            format!("token-eye-{id_reveal}"),
                            Motion::Blink,
                            eye,
                            None,
                        )
                        .on_press(move |_: &PressEvent| {
                            reveal_store.toggle_revealed_token(&id_reveal)
                        }),
                    )
                    .child(
                        widgets::icon_button(
                            &pal,
                            widgets::Tone::Ghost,
                            format!("token-edit-{id_edit}"),
                            Motion::Swing(-10.),
                            icons::pencil(),
                            None,
                        )
                        .on_press(move |_: &PressEvent| edit_store.edit_token(&id_edit)),
                    )
                    .child(
                        widgets::icon_button(
                            &pal,
                            widgets::Tone::Ghost,
                            format!("token-delete-{id_delete}"),
                            Motion::Swing(-10.),
                            icons::trash(),
                            None,
                        )
                        .on_press(move |_: &PressEvent| delete_store.open_delete_token(&id_delete)),
                    ),
            )
            .child(
                text(shown)
                    .w_full()
                    .overflow_hidden()
                    .truncate()
                    .font_family(theme::MONO)
                    .text_size(pal.font(11.5))
                    .text_color(pal.muted),
            );
        if !active {
            let use_button = widgets::button(&pal, widgets::Tone::Plain)
                .child(text("设为当前"))
                .on_press(move |_: &PressEvent| use_store.activate_token(&id_use));
            card = card.child(use_button);
        }
        list = list.child(card);
    }
    list
}
