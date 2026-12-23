//! 令牌页：添加/编辑 Token 卡片、26pt 分组的已保存 Token 列表与显隐/删除确认。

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
        .pt(4.)
        .gap(12.)
        .child(add_card(app, styles));
    if app.state.vault.tokens.is_empty() {
        body = body
            .child(
                row()
                    .px(4.)
                    .center_y()
                    .gap(8.)
                    .child(widgets::section_caption(styles, &p, "已保存的 Token"))
                    .child(widgets::badge(styles, &p, "0", widgets::BadgeTone::Neutral)),
            )
            .child(widgets::card(
                col().w_full().py(36.).items_center().child(
                    text("还没有保存任何 Token。")
                        .font(styles.body(13.))
                        .color(p.muted),
                ),
                &p,
            ));
    } else {
        body = body.child(
            row()
                .px(4.)
                .center_y()
                .gap(8.)
                .child(widgets::section_caption(styles, &p, "已保存的 Token"))
                .child(widgets::badge(
                    styles,
                    &p,
                    app.state.vault.tokens.len().to_string(),
                    widgets::BadgeTone::Neutral,
                )),
        );
        let mut rows = col().w_full();
        for (index, token) in app.state.vault.tokens.iter().enumerate() {
            if index > 0 {
                rows = rows.child(el().mx(16.).h(1.).fill(p.hair));
            }
            rows = rows.child(token_card(app, styles, token));
        }
        body = body.child(widgets::card(rows, &p));
    }
    body = body.child(
        row()
            .px(4.)
            .gap(8.)
            .items_start()
            .child(icon(&icons::INFO, 14.).color(p.faint))
            .child(
                text("Token 仅以密文保存在 %APPDATA%\\github-fork-sync\\tokens.dat，所有请求只发送给 api.github.com。")
                    .font(styles.plain(12.))
                    .color(p.faint)
                    .wrap()
                    .grow(1.)
                    .min_w(0.),
            ),
    );

    col()
        .w_full()
        .h_full()
        .min_h(0.)
        .padding(theme::PAGE_PADDING)
        .gap(12.)
        .child(widgets::page_header(
            &p,
            styles,
            "令牌",
            "Token 使用当前 Windows 用户的 DPAPI 加密保存在本机",
            el(),
        ))
        .child(body)
}

/// 文本输入框：与内容卡片同光的 40px 圆角面、tile 底、聚焦墨色描边。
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
        .caret(p.accent, p.accent.alpha(0.16));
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
    let mut inner = row()
        .grow(1.)
        .h_full()
        .min_w(0.)
        .px(12.)
        .center_y()
        .child(input);
    if focus_kind != 0 {
        inner = inner.child(
            el().key("token-reveal")
                .size(28., 28.)
                .center()
                .radius(14.)
                .continuous_corners()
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
                .size(28., 28.)
                .center()
                .radius(14.)
                .continuous_corners()
                .cursor(rune::Cursor::Pointer)
                .hover_fill(p.hover)
                .on_press(|app: &mut ForkSyncApp| {
                    app.token_value.replace_text("");
                })
                .child(icon(&icons::CIRCLE_X, 14.).color(p.muted)),
        );
    }
    widgets::input_face(
        format!("{control}-field"),
        &p,
        styles,
        focused,
        filled,
        (!filled).then_some((placeholder, 12., 12.)),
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
                .child(text("取消").font(styles.medium(13.)).color(p.ink)),
        );
    }

    let mut title = row()
        .center_y()
        .gap(10.)
        .child(widgets::icon_well(
            &p,
            &icons::KEY_ROUND,
            32.,
            9.,
            16.,
            p.ink,
        ))
        .child(
            text(if editing {
                "编辑 Token"
            } else {
                "添加 Token"
            })
            .font(styles.semibold(15.))
            .color(p.ink),
        );
    if editing {
        title = title.child(widgets::badge(
            styles,
            &p,
            "编辑中",
            widgets::BadgeTone::Ink,
        ));
    }

    widgets::card(
        col()
            .padding(20.)
            .gap(14.)
            .child(title)
            .child(
                row()
                    .items_start()
                    .gap(12.)
                    .child(
                        col()
                            .w(220.)
                            .gap(6.)
                            .child(text("名称").font(styles.medium(12.)).color(p.muted))
                            .child(text_field(app, styles, "token-name", "名称", 0)),
                    )
                    .child(
                        col()
                            .grow(1.)
                            .min_w(0.)
                            .gap(6.)
                            .child(text("Token").font(styles.medium(12.)).color(p.muted))
                            .child(text_field(app, styles, "token-value", "Token（ghp_…）", 1)),
                    ),
            )
            .child(
                row()
                    .center_y()
                    .gap(12.)
                    .child(
                        text(
                            "建议使用仅授予 repo、workflow 权限的 fine-grained 或 classic token。",
                        )
                        .font(styles.plain(12.))
                        .color(p.faint)
                        .truncate()
                        .grow(1.),
                    )
                    .child(actions),
            ),
        &p,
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
        .w_full()
        .px(16.)
        .py(11.)
        .gap(12.)
        .center_y()
        .child(widgets::icon_well(
            &p,
            &icons::KEY_ROUND,
            34.,
            10.,
            16.,
            p.ink,
        ))
        .child(
            text(token.name.clone())
                .font(styles.semibold(14.))
                .color(p.ink)
                .w(150.)
                .truncate(),
        )
        .child(
            el().grow(1.)
                .min_w(0.)
                .child(text(shown).font(styles.mono(12.)).color(p.muted).truncate()),
        );
    if active {
        // 与 GPUI 的当前 Token 徽章一致：中性胶囊 + 成功绿状态点 + 次级文字。
        card = card.child(
            row()
                .h(24.)
                .px(10.)
                .gap(6.)
                .center_y()
                .radius(12.)
                .continuous_corners()
                .fill(p.tile)
                .border(1., p.hair)
                .child(widgets::dot(p.jade, 5.))
                .child(text("当前").font(styles.medium(12.)).color(p.muted)),
        );
    } else {
        card = card.child(
            widgets::button(format!("use-{id_use}"), &p, widgets::Tone::Plain, true)
                .h(32.)
                .radius(16.)
                .px(12.)
                .on_press(move |app: &mut ForkSyncApp| app.state.activate_token(&id_use))
                .child(text("设为当前").font(styles.medium(12.)).color(p.ink)),
        );
    }
    card = card
        .child(
            widgets::icon_button_tinted(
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
                Some(p.muted),
            )
            .on_press(move |app: &mut ForkSyncApp| app.state.toggle_reveal_token(&id_reveal)),
        )
        .child(
            widgets::icon_button_tinted(
                app,
                format!("edit-{id_edit}"),
                &format!("edit-{id_edit}"),
                &icons::PENCIL,
                &p,
                widgets::Tone::Ghost,
                true,
                Some(p.muted),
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
            widgets::icon_button_tinted(
                app,
                format!("delete-{id_delete}"),
                &format!("delete-{id_delete}"),
                &icons::TRASH,
                &p,
                widgets::Tone::Ghost,
                true,
                Some(p.muted),
            )
            .help("删除")
            .on_press(move |app: &mut ForkSyncApp| app.state.open_delete_token(&id_delete)),
        );
    card
}
