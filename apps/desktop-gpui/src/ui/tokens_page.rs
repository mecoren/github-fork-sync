use gpui_kit::assets::IconName;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::{Icon, input::Input};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use gfs_model::format;

use crate::{
    app::ForkSyncApp,
    theme::{self, Palette},
    ui::widgets,
};

pub fn render(app: &ForkSyncApp, window: &mut Window, cx: &mut Context<ForkSyncApp>) -> AnyElement {
    let palette = Palette::current(cx);
    let list = app
        .vault
        .tokens
        .iter()
        .map(|token| token_card(app, &palette, token, cx))
        .collect::<Vec<_>>();

    div()
        .size_full()
        .min_h_0()
        .flex()
        .flex_col()
        .p(px(theme::PAGE_PADDING))
        .child(widgets::page_header(
            &palette,
            "令牌",
            "Token 使用当前 Windows 用户的 DPAPI 加密保存在本机",
            div(),
        ))
        .child(
            div()
                .flex_1()
                .min_h_0()
                .overflow_y_scrollbar()
                .mt(px(12.))
                .flex()
                .flex_col()
                .gap_3()
                .child(add_card(app, &palette, window, cx))
                .child(
                    div()
                        .text_size(theme::font(12.))
                        .font_weight(theme::LABEL_WEIGHT)
                        .text_color(palette.muted)
                        .my(px(4.))
                        .child(format!("已保存的 Token（{}）", app.vault.tokens.len())),
                )
                .children(list)
                .when(app.vault.tokens.is_empty(), |this| {
                    this.child(
                        div()
                            .py(px(28.))
                            .text_center()
                            .text_size(theme::font(12.5))
                            .text_color(palette.faint)
                            .child("还没有保存任何 Token。"),
                    )
                })
                .child(
                    div()
                        .mt(px(8.))
                        .p(px(12.))
                        .rounded(px(6.))
                        .bg(palette.layer)
                        .border_1()
                        .border_color(palette.stroke)
                        .text_size(theme::font(11.5))
                        .text_color(palette.muted)
                        .child(
                            "Token 仅以密文保存在 %APPDATA%\\github-fork-sync\\tokens.dat，所有请求只发送给 api.github.com。",
                        ),
                ),
        )
        .into_any_element()
}

fn add_card(
    app: &ForkSyncApp,
    palette: &Palette,
    window: &Window,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let editing = app.editing_token.is_some();
    let (name_empty, name_focused, token_empty, token_focused) = {
        let name = app.token_name_input.read(cx);
        let token = app.token_value_input.read(cx);
        (
            name.value().trim().is_empty(),
            name.focus_handle(cx).is_focused(window),
            token.value().trim().is_empty(),
            token.focus_handle(cx).is_focused(window),
        )
    };
    let actions = div()
        .flex()
        .items_center()
        .gap_2()
        .child(widgets::with_icon_probe(
            widgets::icon_text_button(
                "save-token",
                "save-token",
                IconName::Check,
                if editing {
                    "保存修改"
                } else {
                    "保存 Token"
                },
                palette,
                widgets::Tone::Accent,
                false,
            )
            .on_click(cx.listener(|this, _, window, cx| this.save_token(window, cx))),
            "save-token",
        ))
        .when(editing, |this| {
            this.child(
                widgets::button("cancel-token-edit", palette, widgets::Tone::Plain)
                    .child("取消")
                    .on_click(
                        cx.listener(|this, _, window, cx| this.cancel_edit_token(window, cx)),
                    ),
            )
        });

    div()
        .px(px(16.))
        .py(px(12.))
        .rounded(px(6.))
        .border_1()
        .border_color(if editing {
            palette.accent.opacity(0.6)
        } else {
            palette.stroke
        })
        .bg(palette.layer)
        .flex()
        .flex_col()
        .gap_3()
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(
                    Icon::new(IconName::KeyRound)
                        .size(px(20.))
                        .text_color(palette.accent),
                )
                .child(
                    div()
                        .text_size(theme::font(13.))
                        .font_weight(theme::LABEL_WEIGHT)
                        .child(if editing {
                            "编辑 Token"
                        } else {
                            "添加 Token"
                        }),
                ),
        )
        .child(
            div()
                .flex()
                .items_start()
                .gap_3()
                .child(
                    div()
                        .w(px(240.))
                        .flex_shrink_0()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(field_label(palette, "名称"))
                        .child(
                            // 与标题栏搜索框同一套输入框面：空闲底态、聚焦 accent 底边、
                            // 有内容时 accent 描边，占位文字也由这里按 13px 绘制。
                            widgets::input_face(
                                "token-name-field",
                                palette,
                                name_focused,
                                !name_empty,
                                name_empty.then_some(("名称", px(10.), px(10.))),
                                Input::new(&app.token_name_input)
                                    .appearance(false)
                                    .cleanable(true)
                                    .h_full()
                                    .pl(px(10.))
                                    .text_size(theme::font(13.))
                                    .aria_label("名称"),
                            )
                            .w_full(),
                        ),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(field_label(palette, "Token"))
                        .child(
                            // 同搜索框：右侧图标（掩码开关/清除）留出占位文字的空间。
                            widgets::input_face(
                                "token-value-field",
                                palette,
                                token_focused,
                                !token_empty,
                                token_empty.then_some(("Token（ghp_…）", px(10.), px(34.))),
                                Input::new(&app.token_value_input)
                                    .appearance(false)
                                    .mask_toggle()
                                    .cleanable(true)
                                    .h_full()
                                    .pl(px(10.))
                                    .text_size(theme::font(13.))
                                    .aria_label("Token"),
                            )
                            .w_full(),
                        ),
                ),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap_3()
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .text_size(theme::font(11.5))
                        .text_color(palette.faint)
                        .child(
                            "建议使用仅授予 repo、workflow 权限的 fine-grained 或 classic token。",
                        ),
                )
                .child(actions),
        )
        .into_any_element()
}

fn field_label(palette: &Palette, text: &str) -> Div {
    div()
        .text_size(theme::font(11.5))
        .text_color(palette.muted)
        .child(text.to_owned())
}

fn token_card(
    app: &ForkSyncApp,
    palette: &Palette,
    token: &gfs_vault::TokenEntry,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let active = app.vault.active_id.as_deref() == Some(token.id.as_str());
    let revealed = app.revealed_token.as_deref() == Some(token.id.as_str());
    let shown = if revealed {
        token.value.clone()
    } else {
        format::mask_token(&token.value)
    };
    let id = token.id.clone();
    let id_edit = token.id.clone();
    let id_delete = token.id.clone();
    let id_reveal = token.id.clone();
    div()
        .px(px(16.))
        .py(px(12.))
        .rounded(px(6.))
        .border_1()
        .border_color(if active {
            palette.accent.opacity(0.55)
        } else {
            palette.stroke
        })
        .bg(palette.layer)
        .flex()
        .items_center()
        .gap_3()
        .child(widgets::dot(
            if active {
                palette.success
            } else {
                palette.faint
            },
            8.,
        ))
        .child(
            div()
                .w(px(160.))
                .flex_shrink_0()
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .text_size(theme::font(12.5))
                .font_weight(theme::LABEL_WEIGHT)
                .child(token.name.clone()),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .font_family(theme::mono())
                .text_size(theme::font(11.5))
                .text_color(palette.muted)
                .child(shown),
        )
        .when(active, |this| {
            this.child(
                div()
                    .px(px(7.))
                    .h(px(18.))
                    .flex()
                    .items_center()
                    .rounded(px(9.))
                    .bg(palette.accent.opacity(0.14))
                    .text_size(theme::font(10.5))
                    .text_color(palette.accent)
                    .child("当前"),
            )
        })
        .when(!active, |this| {
            this.child(
                widgets::button(
                    SharedString::from(format!("use-{id}")),
                    palette,
                    widgets::Tone::Plain,
                )
                .child("设为当前")
                .on_click(cx.listener(move |this, _, _, cx| this.activate_token(&id, cx))),
            )
        })
        .child({
            let control = SharedString::from(format!("reveal-{id_reveal}"));
            widgets::with_icon_probe(
                widgets::icon_button(
                    control.clone(),
                    if revealed {
                        IconName::EyeOff
                    } else {
                        IconName::Eye
                    },
                    palette,
                    widgets::Tone::Ghost,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.revealed_token =
                        if this.revealed_token.as_deref() == Some(id_reveal.as_str()) {
                            None
                        } else {
                            Some(id_reveal.clone())
                        };
                    cx.notify();
                })),
                control,
            )
        })
        .child({
            let control = SharedString::from(format!("edit-{id_edit}"));
            widgets::with_icon_probe(
                widgets::icon_button(
                    control.clone(),
                    IconName::Pencil,
                    palette,
                    widgets::Tone::Ghost,
                )
                .tooltip(widgets::text_tooltip("编辑"))
                .on_click(
                    cx.listener(move |this, _, window, cx| this.edit_token(&id_edit, window, cx)),
                ),
                control,
            )
        })
        .child({
            let control = SharedString::from(format!("delete-{id_delete}"));
            widgets::with_icon_probe(
                widgets::icon_button(
                    control.clone(),
                    IconName::Trash,
                    palette,
                    widgets::Tone::Ghost,
                )
                .tooltip(widgets::text_tooltip("删除"))
                .on_click(
                    cx.listener(move |this, _, _, cx| this.open_delete_token(&id_delete, cx)),
                ),
                control,
            )
        })
        .into_any_element()
}
