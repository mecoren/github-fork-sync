//! The tokens page: capsule add/edit form, saved-token list with a single red
//! active dot (or the dot-disc empty state) and the local-storage note.

use nsh_core::prelude::*;

use gfs_model::format;

use crate::store::Store;
use crate::theme::{self, GUTTER, Palette};
use crate::ui::icons::{IconName, icon};
use crate::ui::widgets::{
    IconButtonKind, PillVariant, body_text, empty_visual, eyebrow, field_input, hairline,
    icon_button, page_header, pill_button, red_dot, tag,
};

pub fn render(store: Store, palette: Palette) -> impl IntoElement {
    let p = palette;
    let header_store = store.clone();
    let header = dynamic(move || {
        header_store.revision.get();
        let count = header_store.state.borrow().vault.tokens.len();
        page_header(
            "ACCESS TOKENS",
            "令牌",
            Some(count),
            "管理 GitHub Personal Access Token",
            p,
            header_store.mobile,
        )
    });
    let list_header_store = store.clone();
    let list_header = dynamic(move || {
        list_header_store.revision.get();
        let count = list_header_store.state.borrow().vault.tokens.len();
        view()
            .flex()
            .items_end()
            .gap(px(8.))
            .pt(px(2.))
            .child(
                text("已保存的令牌")
                    .font_family(theme::DISPLAY)
                    .font_weight(FontWeight::NORMAL)
                    .text_size(p.font(16.))
                    .text_color(p.ink),
            )
            .child(
                text(format!("( {count:02} )"))
                    .font_family(theme::MONO)
                    .text_size(p.font(11.))
                    .text_color(p.faint),
            )
    });
    let list_store = store.clone();
    let list = dynamic(move || {
        list_store.revision.get();
        token_list(list_store.clone(), p)
    });
    let note_store = store.clone();
    let note = dynamic(move || {
        let _ = note_store.revision.get();
        let text_body = if cfg!(target_os = "android") {
            "Token 由 Android Keystore 派生的密钥加密，保存在应用沙盒的 tokens.dat；所有请求只发送给 api.github.com。"
        } else {
            "Token 使用当前 Windows 用户的 DPAPI 加密保存在 %APPDATA%\\github-fork-sync\\tokens.dat；所有请求只发送给 api.github.com。"
        };
        view()
            .flex()
            .items_start()
            .gap(px(9.))
            .p(px(14.))
            .rounded(px(16.))
            .border(px(1.))
            .border_color(p.rule)
            .child(icon(IconName::Lock, 14., p.faint))
            .child(
                text(text_body)
                    .flex_1()
                    .font_family(theme::SANS)
                    .text_size(p.font(11.))
                    .line_height(px(p.font(11.).0 * 1.55))
                    .text_color(p.faint),
            )
    });
    view().size_full().min_h(px(0.)).bg(p.background).child(
        scroll().flex_1().scrollbar(true).child(
            view()
                .flex()
                .flex_col()
                .gap(px(14.))
                .px(px(GUTTER))
                .pt_safe_area_plus(px(14.))
                .pb(px(18.))
                .child(header)
                .child(add_card(store.clone(), p))
                .child(list_header)
                .child(list)
                .child(note),
        ),
    )
}

fn add_card(store: Store, p: Palette) -> impl IntoElement {
    let mobile = store.mobile;
    let title_store = store.clone();
    let name_value = store.clone();
    let name_change = store.clone();
    let value_value = store.clone();
    let value_change = store.clone();
    let mask_value = store.clone();
    let mask_store = store.clone();
    let mask_button_store = store.clone();
    let save_store = store.clone();
    let cancel_store = store.clone();
    let cancel_cond = store.clone();
    let edit_label_store = store.clone();
    let name_input = field_input(p, "例如：work", mobile)
        .value(move || name_value.token_name.get())
        .on_change(move |text: &str| name_change.token_name.set(text.to_owned()))
        .element_ref(&store.token_name_ref);
    let value_input = field_input(p, "ghp_…", mobile)
        .masked(move || mask_value.token_masked.get())
        .value(move || value_value.token_value.get())
        .on_change(move |text: &str| value_change.token_value.set(text.to_owned()))
        .element_ref(&store.token_value_ref);
    let mask_button = dynamic(move || {
        let store = mask_button_store.clone();
        let visible = mask_store.token_masked.get();
        icon_button(
            if visible {
                IconName::EyeOff
            } else {
                IconName::Eye
            },
            if visible {
                "显示 Token"
            } else {
                "隐藏 Token"
            },
            38.,
            IconButtonKind::Circle,
            false,
            p,
            move || {
                let next = !store.token_masked.get_untracked();
                store.token_masked.set(next);
            },
        )
    });
    let label = |text_body: &'static str| {
        text(text_body)
            .font_family(theme::SANS)
            .text_size(p.font(11.))
            .text_color(p.faint)
    };
    let fields = if mobile {
        view()
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(
                view()
                    .flex()
                    .flex_col()
                    .gap(px(6.))
                    .child(label("名称"))
                    .child(name_input),
            )
            .child(
                view()
                    .flex()
                    .flex_col()
                    .gap(px(6.))
                    .child(label("TOKEN（ghp_…）"))
                    .child(
                        view()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .child(view().flex_1().min_w(px(0.)).child(value_input))
                            .child(mask_button),
                    ),
            )
    } else {
        view()
            .flex()
            .items_end()
            .gap(px(12.))
            .child(
                view()
                    .w(px(240.))
                    .flex_shrink_0()
                    .flex()
                    .flex_col()
                    .gap(px(6.))
                    .child(label("名称"))
                    .child(name_input),
            )
            .child(
                view()
                    .flex_1()
                    .min_w(px(0.))
                    .flex()
                    .flex_col()
                    .gap(px(6.))
                    .child(label("TOKEN（ghp_…）"))
                    .child(
                        view()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .child(view().flex_1().min_w(px(0.)).child(value_input))
                            .child(mask_button),
                    ),
            )
    };
    let heading = view()
        .flex()
        .items_center()
        .gap(px(10.))
        .child(
            view()
                .w(px(32.))
                .h(px(32.))
                .rounded_full()
                .bg(p.tile2)
                .flex()
                .items_center()
                .justify_center()
                .child(icon(IconName::Key, 15., p.ink)),
        )
        .child(
            view()
                .flex()
                .flex_col()
                .gap(px(1.))
                .child(eyebrow("ADD / EDIT", p))
                .child(
                    text(move || {
                        if title_store.editing.get() {
                            "编辑 Token".to_owned()
                        } else {
                            "添加 Token".to_owned()
                        }
                    })
                    .font_family(theme::DISPLAY)
                    .font_weight(FontWeight::NORMAL)
                    .text_size(p.font(17.))
                    .text_color(p.ink),
                ),
        );
    let actions = view()
        .flex()
        .items_center()
        .justify_end()
        .gap(px(8.))
        .child(when(
            move || cancel_cond.editing.get(),
            move || {
                let store = cancel_store.clone();
                pill_button(
                    "取消",
                    PillVariant::Secondary,
                    mobile,
                    false,
                    false,
                    p,
                    move || store.cancel_edit_token(),
                )
            },
        ))
        .child(pill_button(
            move || {
                if edit_label_store.editing.get() {
                    SharedString::from("保存修改")
                } else {
                    SharedString::from("保存 Token")
                }
            },
            PillVariant::Primary,
            mobile,
            false,
            false,
            p,
            move || save_store.save_token(),
        ));
    view()
        .flex_shrink_0()
        .rounded(px(p.shape.panel_radius))
        .bg(p.tile)
        .border(px(1.))
        .border_color(p.rule)
        .p(px(if mobile { 16. } else { 18. }))
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(heading)
        .child(fields)
        .child(
            text("建议使用仅授予 repo、workflow 权限的 fine-grained 或 classic token。")
                .font_family(theme::SANS)
                .text_size(p.font(11.))
                .text_color(p.muted),
        )
        .child(actions)
}

fn token_list(store: Store, p: Palette) -> impl IntoElement {
    let mobile = store.mobile;
    let tokens = store.state.borrow().vault.tokens.clone();
    let active_id = store.state.borrow().vault.active_id.clone();
    let revealed = store.state.borrow().revealed_token.clone();
    if tokens.is_empty() {
        return view()
            .w_full()
            .rounded(px(p.shape.panel_radius))
            .bg(p.tile)
            .border(px(1.))
            .border_color(p.rule)
            .p(px(28.))
            .flex()
            .flex_col()
            .items_center()
            .gap(px(10.))
            .child(empty_visual(p, 1.05))
            .child(
                text("还没有保存任何 Token")
                    .font_family(theme::DISPLAY)
                    .font_weight(FontWeight::NORMAL)
                    .text_size(p.font(18.))
                    .text_color(p.ink),
            )
            .child(body_text(
                "在上方填写名称与 Token 后保存，即可开始同步仓库。",
                12.,
                p.muted,
                p,
            ));
    }
    let mut container = view()
        .w_full()
        .rounded(px(p.shape.panel_radius))
        .bg(p.tile)
        .border(px(1.))
        .border_color(p.rule)
        .overflow_hidden()
        .flex()
        .flex_col();
    for (index, token) in tokens.into_iter().enumerate() {
        let active = active_id.as_deref() == Some(token.id.as_str());
        let shown = if revealed.as_deref() == Some(token.id.as_str()) {
            token.value.clone()
        } else {
            format::mask_token(&token.value)
        };
        let reveal_icon = if revealed.as_deref() == Some(token.id.as_str()) {
            IconName::EyeOff
        } else {
            IconName::Eye
        };
        let id_reveal = token.id.clone();
        let id_edit = token.id.clone();
        let id_delete = token.id.clone();
        let id_use = token.id.clone();
        let reveal_store = store.clone();
        let edit_store = store.clone();
        let delete_store = store.clone();
        let use_store = store.clone();

        let dot = if active {
            if p.is_nothing() {
                red_dot(p, 6.).into_element()
            } else {
                view()
                    .w(px(6.))
                    .h(px(6.))
                    .rounded_full()
                    .bg(p.success)
                    .flex_shrink_0()
                    .into_element()
            }
        } else {
            view()
                .w(px(6.))
                .h(px(6.))
                .rounded_full()
                .bg(p.dot_off)
                .flex_shrink_0()
                .into_element()
        };
        let name_row = view()
            .flex()
            .items_center()
            .gap(px(8.))
            .child(
                text(token.name.clone())
                    .font_family(theme::SANS)
                    .font_weight(FontWeight::NORMAL)
                    .text_size(p.font(14.))
                    .text_color(p.ink)
                    .whitespace_nowrap(),
            )
            .child(when(move || active, move || tag("CURRENT", p, true)));
        let reveal = icon_button(
            reveal_icon,
            if revealed.as_deref() == Some(token.id.as_str()) {
                "隐藏 Token"
            } else {
                "显示 Token"
            },
            34.,
            IconButtonKind::Circle,
            false,
            p,
            move || reveal_store.toggle_revealed_token(&id_reveal),
        );
        let edit = icon_button(
            IconName::Edit,
            "编辑 Token",
            34.,
            IconButtonKind::Circle,
            false,
            p,
            move || edit_store.edit_token(&id_edit),
        );
        let delete = icon_button(
            IconName::Trash,
            "删除 Token",
            34.,
            IconButtonKind::Circle,
            false,
            p,
            move || delete_store.open_delete_token(&id_delete),
        );
        let use_button = when(
            move || !active,
            move || {
                let store = use_store.clone();
                let id = id_use.clone();
                pill_button(
                    "设为当前",
                    PillVariant::Secondary,
                    mobile,
                    false,
                    false,
                    p,
                    move || store.activate_token(&id),
                )
            },
        );
        let row = if mobile {
            view()
                .px(px(16.))
                .py(px(14.))
                .flex()
                .flex_col()
                .gap(px(8.))
                .child(
                    view()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .child(dot)
                        .child(view().flex_1().min_w(px(0.)).child(name_row))
                        .child(use_button),
                )
                .child(
                    view()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .child(
                            text(shown)
                                .flex_1()
                                .min_w(px(0.))
                                .overflow_hidden()
                                .truncate()
                                .font_family(theme::MONO)
                                .text_size(p.font(11.))
                                .text_color(p.faint),
                        )
                        .child(reveal)
                        .child(edit)
                        .child(delete),
                )
        } else {
            view()
                .h(px(64.))
                .px(px(18.))
                .flex()
                .items_center()
                .gap(px(12.))
                .child(dot)
                .child(
                    view()
                        .w(px(32.))
                        .h(px(32.))
                        .rounded_full()
                        .bg(p.tile2)
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(icon(IconName::Key, 15., p.muted)),
                )
                .child(
                    view()
                        .flex_1()
                        .min_w(px(0.))
                        .flex()
                        .flex_col()
                        .gap(px(2.))
                        .child(name_row)
                        .child(
                            text(shown)
                                .w_full()
                                .overflow_hidden()
                                .truncate()
                                .font_family(theme::MONO)
                                .text_size(p.font(11.))
                                .text_color(p.faint),
                        ),
                )
                .child(use_button)
                .child(reveal)
                .child(edit)
                .child(delete)
        };
        if index > 0 {
            container = container.child(hairline(p));
        }
        container = container.child(row);
    }
    container
}
