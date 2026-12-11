//! 令牌页：添加/编辑 Token、当前 Token 列表与显隐、删除确认。

use rune::{El, ScrollSpec, col, el, icon, row, text};

use gfs_model::format;

use crate::{
    app::ForkSyncApp,
    icons,
    theme::{self, TextStyles},
    ui::widgets,
};

pub fn render(app: &ForkSyncApp, styles: &TextStyles) -> El {
    let p = styles.state.palette;
    let mut body = col()
        .grow(1.)
        .min_h(0.)
        .scroll(ScrollSpec::default())
        .mt(12.)
        .gap(12.)
        .child(add_card(app, styles));
    if app.state.vault.tokens.is_empty() {
        body = body
            .child(
                text("已保存的 Token（0）")
                    .font(styles.label(12.))
                    .color(p.muted)
                    .my(4.),
            )
            .child(
                text("还没有保存任何 Token。")
                    .font(styles.plain(12.5))
                    .color(p.faint)
                    .py(28.)
                    .w_full()
                    .align(rune::Align::Center),
            );
    } else {
        body = body.child(
            text(format!(
                "已保存的 Token（{}）",
                app.state.vault.tokens.len()
            ))
            .font(styles.label(12.))
            .color(p.muted)
            .my(4.),
        );
        for token in &app.state.vault.tokens {
            body = body.child(token_card(app, styles, token));
        }
    }
    body = body.child(
        col()
            .mt(8.)
            .padding(12.)
            .radius(6.)
            .fill(p.layer)
            .border(1., p.stroke)
            .child(
                text("Token 仅以密文保存在 %APPDATA%\\github-fork-sync\\tokens.dat，所有请求只发送给 api.github.com。")
                    .font(styles.plain(11.5))
                    .color(p.muted)
                    .wrap(),
            ),
    );

    col()
        .w_full()
        .h_full()
        .min_h(0.)
        .padding(theme::PAGE_PADDING)
        .child(widgets::page_header(
            &p,
            styles,
            "令牌",
            "Token 使用当前 Windows 用户的 DPAPI 加密保存在本机",
            el(),
        ))
        .child(body)
}

/// 文本输入框：与标题栏搜索框同一套 32px 面。
fn text_field(
    app: &ForkSyncApp,
    styles: &TextStyles,
    control: &'static str,
    placeholder: &str,
    focus_kind: u8,
) -> El {
    let p = styles.state.palette;
    let (edit, focused, filled) = match focus_kind {
        0 => (
            &app.token_name,
            app.token_name_focused,
            !app.token_name.text.trim().is_empty(),
        ),
        _ => (
            &app.token_value,
            app.token_value_focused,
            !app.token_value.text.trim().is_empty(),
        ),
    };
    let mut input = rune::text_input(edit, styles.plain(13.))
        .key(control)
        .single_line()
        .grow(1.)
        .min_w(0.)
        // 不设 h_full：拉伸高度会让文字贴顶；由外层 row 的 center_y 垂直居中。
        .color(p.ink)
        .caret(p.ink, p.accent.alpha(0.25));
    input = match focus_kind {
        0 => input
            .on_edit(|app: &mut ForkSyncApp| &mut app.token_name)
            .on_focus_change(|app: &mut ForkSyncApp, focused, _tx| {
                app.token_name_focused = focused;
            }),
        _ => input
            .secure()
            .revealed(app.token_value_revealed)
            .on_edit(|app: &mut ForkSyncApp| &mut app.token_value)
            .on_focus_change(|app: &mut ForkSyncApp, focused, _tx| {
                app.token_value_focused = focused;
            }),
    };
    let mut inner = row().grow(1.).h_full().min_w(0.).center_y().child(input);
    if focus_kind != 0 {
        inner = inner.child(
            el().key("token-reveal")
                .size(22., 22.)
                .center()
                .radius(3.)
                .cursor(rune::Cursor::Pointer)
                .hover_fill(p.hover)
                .on_press(|app: &mut ForkSyncApp| {
                    app.token_value_revealed = !app.token_value_revealed;
                })
                .child(
                    icon(
                        if app.token_value_revealed {
                            &icons::EYE_OFF
                        } else {
                            &icons::EYE
                        },
                        14.,
                    )
                    .color(p.muted),
                ),
        );
        inner = inner.child(
            el().key("token-clear")
                .size(22., 22.)
                .center()
                .radius(3.)
                .cursor(rune::Cursor::Pointer)
                .hover_fill(p.hover)
                .on_press(|app: &mut ForkSyncApp| {
                    app.token_value.replace_text("");
                })
                .child(icon(&icons::CIRCLE_X, 14.).color(p.faint)),
        );
    }
    widgets::input_face(
        format!("{control}-field"),
        &p,
        styles,
        focused,
        filled,
        (!filled).then_some((placeholder, 10., 10.)),
        inner,
    )
}

fn add_card(app: &ForkSyncApp, styles: &TextStyles) -> El {
    let p = styles.state.palette;
    let editing = app.state.editing_token.is_some();
    let save_label = if editing {
        "保存修改"
    } else {
        "保存 Token"
    };
    let save = widgets::icon_text_button(
        app,
        "save-token",
        "save-token",
        &icons::CHECK,
        save_label,
        &p,
        styles,
        widgets::Tone::Accent,
        false,
        true,
    )
    .on_press(|app: &mut ForkSyncApp| {
        let name = app.token_name.text.clone();
        let value = app.token_value.text.clone();
        if app.state.save_token(name, value) {
            app.token_name.replace_text("");
            app.token_value.replace_text("");
            app.token_value_revealed = false;
        }
    });
    let mut actions = row().center_y().gap(8.).child(save);
    if editing {
        actions = actions.child(
            widgets::button("cancel-token-edit", &p, widgets::Tone::Plain, true)
                .on_press(|app: &mut ForkSyncApp| {
                    app.state.cancel_edit_token();
                    app.token_name.replace_text("");
                    app.token_value.replace_text("");
                    app.token_value_revealed = false;
                })
                .child(text("取消").font(styles.label(13.)).color(p.ink)),
        );
    }

    col()
        .padding(16.)
        .radius(6.)
        .border(
            1.,
            if editing {
                p.accent.alpha(0.6)
            } else {
                p.stroke
            },
        )
        .fill(p.layer)
        .gap(12.)
        .child(
            row()
                .center_y()
                .gap(8.)
                .child(icon(&icons::KEY_ROUND, 20.).color(p.accent))
                .child(
                    text(if editing {
                        "编辑 Token"
                    } else {
                        "添加 Token"
                    })
                    .font(styles.label(13.))
                    .color(p.ink),
                ),
        )
        .child(
            row()
                .items_start()
                .gap(12.)
                .child(
                    col()
                        .w(240.)
                        .gap(4.)
                        .child(text("名称").font(styles.plain(11.5)).color(p.muted))
                        .child(text_field(app, styles, "token-name", "名称", 0)),
                )
                .child(
                    col()
                        .grow(1.)
                        .min_w(0.)
                        .gap(4.)
                        .child(text("Token").font(styles.plain(11.5)).color(p.muted))
                        .child(text_field(app, styles, "token-value", "Token（ghp_…）", 1)),
                ),
        )
        .child(
            row()
                .center_y()
                .gap(12.)
                .child(
                    text("建议使用仅授予 repo、workflow 权限的 fine-grained 或 classic token。")
                        .font(styles.plain(11.5))
                        .color(p.faint)
                        .truncate()
                        .grow(1.),
                )
                .child(actions),
        )
}

fn token_card(app: &ForkSyncApp, styles: &TextStyles, token: &gfs_vault::TokenEntry) -> El {
    let p = styles.state.palette;
    let active = app.state.vault.active_id.as_deref() == Some(token.id.as_str());
    let revealed = app.state.revealed_token.as_deref() == Some(token.id.as_str());
    let shown = if revealed {
        token.value.clone()
    } else {
        format::mask_token(&token.value)
    };
    let id_edit = token.id.clone();
    let id_delete = token.id.clone();
    let id_reveal = token.id.clone();
    let id_use = token.id.clone();

    let mut card = row()
        .padding(16.)
        .gap(12.)
        .center_y()
        .radius(6.)
        .border(
            1.,
            if active {
                p.accent.alpha(0.55)
            } else {
                p.stroke
            },
        )
        .fill(p.layer)
        .child(widgets::dot(if active { p.success } else { p.faint }, 8.))
        .child(
            text(token.name.clone())
                .font(styles.label(12.5))
                .color(p.ink)
                .w(160.)
                .truncate(),
        )
        .child(
            el().grow(1.).min_w(0.).child(
                text(shown)
                    .font(styles.mono(11.5))
                    .color(p.muted)
                    .truncate(),
            ),
        );
    if active {
        card = card.child(
            el().px(7.)
                .h(18.)
                .center_y()
                .radius(9.)
                .fill(p.accent.alpha(0.14))
                .child(text("当前").font(styles.plain(10.5)).color(p.accent)),
        );
    } else {
        card = card.child(
            widgets::button(format!("use-{id_use}"), &p, widgets::Tone::Plain, true)
                .on_press(move |app: &mut ForkSyncApp| app.state.activate_token(&id_use))
                .child(text("设为当前").font(styles.label(12.)).color(p.ink)),
        );
    }
    card = card
        .child(
            widgets::icon_button(
                app,
                format!("reveal-{id_reveal}"),
                &format!("reveal-{id_reveal}"),
                if revealed {
                    &icons::EYE_OFF
                } else {
                    &icons::EYE
                },
                &p,
                widgets::Tone::Ghost,
                true,
            )
            .on_press(move |app: &mut ForkSyncApp| app.state.toggle_reveal_token(&id_reveal)),
        )
        .child(
            widgets::icon_button(
                app,
                format!("edit-{id_edit}"),
                &format!("edit-{id_edit}"),
                &icons::PENCIL,
                &p,
                widgets::Tone::Ghost,
                true,
            )
            .help("编辑")
            .on_press(move |app: &mut ForkSyncApp| {
                if let Some((name, value)) = app.state.edit_token(&id_edit) {
                    app.token_name = rune::TextEdit::new(name);
                    app.token_value = rune::TextEdit::new(value);
                }
            }),
        )
        .child(
            widgets::icon_button(
                app,
                format!("delete-{id_delete}"),
                &format!("delete-{id_delete}"),
                &icons::TRASH,
                &p,
                widgets::Tone::Ghost,
                true,
            )
            .help("删除")
            .on_press(move |app: &mut ForkSyncApp| app.state.open_delete_token(&id_delete)),
        );
    card
}
