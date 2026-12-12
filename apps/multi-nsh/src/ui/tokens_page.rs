//! The tokens page: add/edit card and the saved-token list, built from
//! miuix text fields, cards, badges and icon buttons.

use nsh_core::prelude::*;
use nsh_miuix::theme::semantic::{ON_SURFACE_VARIANT_SUMMARY, PRIMARY, SUCCESS};
use nsh_miuix::*;

use gfs_model::format;

use crate::store::Store;
use crate::theme;

pub fn render(store: Store, _palette: crate::theme::Palette) -> impl IntoElement {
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
    let _ = security;
    let count_store = store.clone();
    let empty_store = store.clone();
    let list_store = store.clone();
    view()
        .size_full()
        .min_h(px(0.))
        .p(px(theme::PAGE_PADDING))
        .child(
            scroll_area().mode(ScrollbarMode::Always).child(
                view()
                    .flex()
                    .flex_col()
                    .gap(px(12.))
                    .pb(px(12.))
                    .child(add_card(store.clone()))
                    .child(dynamic(move || {
                        count_store.revision.get();
                        small_title().text(SharedString::from(format!(
                            "已保存的 Token（{}）",
                            count_store.state.borrow().vault.tokens.len()
                        )))
                    }))
                    .child(dynamic(move || {
                        list_store.revision.get();
                        token_list(list_store.clone())
                    }))
                    .child(when(
                        move || {
                            empty_store.revision.get();
                            empty_store.state.borrow().vault.tokens.is_empty()
                        },
                        move || {
                            view().py(px(20.)).w_full().flex().justify_center().child(
                                miuix_text()
                                    .tone(MiuixTextTone::Muted)
                                    .child("还没有保存任何 Token。"),
                            )
                        },
                    ))
                    .child(
                        card().padded(true).child(
                            miuix_text()
                                .text_type(MiuixTextType::Footnote1)
                                .tone(MiuixTextTone::Secondary)
                                .child(note),
                        ),
                    ),
            ),
        )
}

fn add_card(store: Store) -> impl IntoElement {
    let title_store = store.clone();
    let name_value = store.clone();
    let name_change = store.clone();
    let name_submit = store.clone();
    let value_value = store.clone();
    let value_change = store.clone();
    let value_submit = store.clone();
    let mask_store = store.clone();
    let mask_toggle = store.clone();
    let save_store = store.clone();
    let cancel_store = store.clone();
    let cancel_visible = store.clone();
    let save_text = store.clone();
    let mobile = store.mobile;
    let name_field = text_field()
        .label("名称")
        .value(move || SharedString::from(name_value.token_name.get()))
        .on_change(move |text: &SharedString| {
            name_change.token_name.set(text.to_string());
        })
        .element_ref(&name_submit.token_name_ref);
    let value_field = text_field()
        .label("Token（ghp_…）")
        .masked(move || mask_store.token_masked.get())
        .value(move || SharedString::from(value_value.token_value.get()))
        .on_change(move |text: &SharedString| {
            value_change.token_value.set(text.to_string());
        })
        .element_ref(&value_submit.token_value_ref);
    let mask_button = icon_button()
        .icon(if store.token_masked.get() {
            IconName::new_static("Lock")
        } else {
            IconName::new_static("Key")
        })
        .on_press(move || {
            let masked = mask_toggle.token_masked.get();
            mask_toggle.token_masked.set(!masked);
        });
    let fields = if mobile {
        view()
            .flex()
            .flex_col()
            .gap(px(12.))
            .child(name_field)
            .child(
                view()
                    .flex()
                    .items_center()
                    .gap(px(4.))
                    .child(view().flex_1().min_w(px(0.)).child(value_field))
                    .child(mask_button),
            )
    } else {
        view()
            .flex()
            .items_center()
            .gap(px(12.))
            .child(view().w(px(260.)).flex_shrink_0().child(name_field))
            .child(
                view()
                    .flex_1()
                    .min_w(px(0.))
                    .flex()
                    .items_center()
                    .gap(px(4.))
                    .child(view().flex_1().min_w(px(0.)).child(value_field))
                    .child(mask_button),
            )
    };
    card().padded(true).child(
        view()
            .flex()
            .flex_col()
            .gap(px(12.))
            .child(
                view()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(
                        view()
                            .text_color(theme().color(PRIMARY))
                            .child(icon().name(IconName::new_static("Key"))),
                    )
                    .child(miuix_text().weight(MiuixTextWeight::Medium).child(text(move || {
                        if title_store.editing.get() {
                            "编辑 Token".to_owned()
                        } else {
                            "添加 Token".to_owned()
                        }
                    }))),
            )
            .child(fields)
            .child(
                view()
                    .flex()
                    .flex_col()
                    .gap(px(10.))
                    .child(
                        miuix_text()
                            .text_type(MiuixTextType::Footnote1)
                            .tone(MiuixTextTone::Secondary)
                            .child("建议使用仅授予 repo、workflow 权限的 fine-grained 或 classic token。"),
                    )
                    .child(
                        view()
                            .flex()
                            .items_center()
                            .justify_end()
                            .gap(px(8.))
                            .child(when(
                                move || cancel_visible.editing.get(),
                                move || {
                                    let cancel_store = cancel_store.clone();
                                    button()
                                        .variant(ButtonVariant::Default)
                                        .on_press(move || cancel_store.cancel_edit_token())
                                        .child("取消")
                                },
                            ))
                            .child(
                                button()
                                    .variant(ButtonVariant::Primary)
                                    .on_press(move || save_store.save_token())
                                    .child(text(move || {
                                        if save_text.editing.get() {
                                            "保存修改".to_owned()
                                        } else {
                                            "保存 Token".to_owned()
                                        }
                                    })),
                            ),
                    ),
            ),
    )
}

fn token_list(store: Store) -> impl IntoElement {
    let mobile = store.mobile;
    let tokens = store.state.borrow().vault.tokens.clone();
    let active_id = store.state.borrow().vault.active_id.clone();
    let revealed = store.state.borrow().revealed_token.clone();
    let mut list = view().flex().flex_col().gap(px(12.));
    for token in tokens {
        let active = active_id.as_deref() == Some(token.id.as_str());
        let shown = if revealed.as_deref() == Some(token.id.as_str()) {
            token.value.clone()
        } else {
            format::mask_token(&token.value)
        };
        let icon = if revealed.as_deref() == Some(token.id.as_str()) {
            IconName::new_static("Hide")
        } else {
            IconName::new_static("Show")
        };
        let id_reveal = token.id.clone();
        let id_edit = token.id.clone();
        let id_delete = token.id.clone();
        let id_use = token.id.clone();
        let reveal_store = store.clone();
        let edit_store = store.clone();
        let delete_store = store.clone();
        let use_store = store.clone();
        let reveal = icon_button().icon(icon).on_press(move || {
            reveal_store.toggle_revealed_token(&id_reveal);
        });
        let edit = icon_button().icon(IconName::Edit).on_press(move || {
            edit_store.edit_token(&id_edit);
        });
        let delete = icon_button().icon(IconName::Delete).on_press(move || {
            delete_store.open_delete_token(&id_delete);
        });
        let use_button = when(
            move || !active,
            move || {
                let store = use_store.clone();
                let id = id_use.clone();
                button()
                    .variant(ButtonVariant::Default)
                    .on_press(move || store.activate_token(&id))
                    .child("设为当前")
            },
        );
        let actions = view()
            .flex()
            .items_center()
            .gap(px(4.))
            .child(reveal)
            .child(edit)
            .child(delete);
        let head = view()
            .flex()
            .items_center()
            .gap(px(8.))
            .child(
                view()
                    .w(px(8.))
                    .h(px(8.))
                    .flex_shrink_0()
                    .rounded_full()
                    .bg(theme().color(if active {
                        SUCCESS
                    } else {
                        ON_SURFACE_VARIANT_SUMMARY
                    })),
            )
            .child(
                miuix_text()
                    .weight(MiuixTextWeight::Medium)
                    .child(token.name.clone()),
            )
            .child(when(
                move || active,
                move || badge().variant(BadgeVariant::Primary).text("当前"),
            ))
            .child(view().flex_1())
            .child(use_button)
            .child(actions);
        let body = if mobile {
            view().flex().flex_col().gap(px(8.)).child(head).child(
                text(shown)
                    .w_full()
                    .overflow_hidden()
                    .truncate()
                    .text_size(px(12.))
                    .text_color(theme().color(ON_SURFACE_VARIANT_SUMMARY)),
            )
        } else {
            view().flex().items_center().gap(px(12.)).child(head).child(
                text(shown)
                    .flex_1()
                    .min_w(px(0.))
                    .overflow_hidden()
                    .truncate()
                    .text_size(px(12.))
                    .text_color(theme().color(ON_SURFACE_VARIANT_SUMMARY)),
            )
        };
        list = list.child(card().padded(true).child(body));
    }
    list
}
