//! Procreate 令牌页（ask）：一块黑色画布上的标题文字层 + 画布底部文字层输入，
//! 下方是「令牌图层」面板：当前 Token 整行蓝底，保留使用 / 显示 / 编辑 / 删除全部能力。

use gpui_kit::assets::IconName;
use gpui_kit::component::{Icon, input::Input, scroll::ScrollableElement as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use gfs_model::format;

use crate::{
    app::ForkSyncApp,
    theme::{self, Palette},
    ui::{procreate, widgets},
};

use super::panel_card;

pub fn render(
    app: &ForkSyncApp,
    palette: &Palette,
    window: &Window,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let Some(p) = palette.procreate else {
        return div().into_any_element();
    };
    let count = app.vault.tokens.len();
    let active_name = app
        .active_token_name()
        .map(|name| name.to_owned())
        .unwrap_or_else(|| "尚未选择".to_owned());
    let editing = app.editing_token.is_some();

    let header = procreate::page_header(
        palette,
        "画布 · 令牌",
        "令牌",
        Some(count),
        "DPAPI 加密保存在本机；同一时间只有一枚 Token 生效。",
        div()
            .h(px(28.))
            .px(px(10.))
            .flex()
            .items_center()
            .gap(px(6.))
            .rounded(px(palette.shape.control_radius))
            .border_1()
            .border_color(p.hair)
            .bg(p.chrome)
            .font_family(procreate::sans())
            .text_size(theme::font(12.))
            .font_weight(FontWeight::MEDIUM)
            .text_color(p.ink2)
            .child(
                Icon::new(IconName::ShieldCheck)
                    .size(px(14.))
                    .text_color(p.ink2),
            )
            .child("本机加密"),
    );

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
    let ready = !name_empty && !token_empty;

    // 文字层输入：不是漂浮的输入框，而是画布底部的文字层（蓝色 2pt 光标 + 灰色占位）。
    let name_field = text_layer_field(
        palette,
        "token-name-field",
        name_focused,
        "名称",
        Input::new(&app.token_name_input)
            .appearance(false)
            .cleanable(true)
            .h_full()
            .pl(px(14.))
            .pr(px(8.))
            .text_size(theme::font(14.))
            .text_color(p.stroke)
            .aria_label("名称"),
    )
    .w(px(190.));
    let value_field = text_layer_field(
        palette,
        "token-value-field",
        token_focused,
        "Token（ghp_…）",
        Input::new(&app.token_value_input)
            .appearance(false)
            .mask_toggle()
            .cleanable(true)
            .h_full()
            .pl(px(14.))
            .pr(px(8.))
            .text_size(theme::font(14.))
            .text_color(p.stroke)
            .aria_label("Token"),
    )
    .flex_1()
    .min_w(px(0.));

    let send = div()
        .id("save-token")
        .size(px(40.))
        .flex_shrink_0()
        .rounded_full()
        .bg(if ready { p.blue } else { p.ink3 })
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .text_color(if ready { p.on_blue } else { p.void })
        .hover(move |style| {
            if ready {
                style.bg(theme::mix(p.blue, p.ink, 0.08))
            } else {
                style.bg(p.ink2)
            }
        })
        .tooltip(widgets::text_tooltip(if editing {
            "保存修改"
        } else {
            "保存 Token"
        }))
        .on_click(cx.listener(|this, _, window, cx| {
            this.save_token(window, cx);
        }))
        .child(
            Icon::new(if editing {
                IconName::Check
            } else {
                IconName::ArrowRight
            })
            .size(px(18.))
            .text_color(if ready { p.on_blue } else { p.void }),
        );

    let composer = div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(4.))
        .when(editing, |this| {
            this.child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .pb(px(4.))
                    .font_family(procreate::sans())
                    .child(
                        div()
                            .text_size(theme::font(11.5))
                            .text_color(p.canvas_ink2)
                            .child("正在编辑 Token · 保存后将覆盖原值"),
                    )
                    .child(
                        div()
                            .id("cancel-token-edit")
                            .h(px(26.))
                            .px(px(10.))
                            .flex()
                            .items_center()
                            .rounded(px(6.))
                            .border_1()
                            .border_color(p.canvas_line)
                            .cursor_pointer()
                            .font_family(procreate::sans())
                            .text_size(theme::font(11.5))
                            .text_color(p.stroke)
                            .hover(move |style| style.bg(p.panel))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.cancel_edit_token(window, cx);
                            }))
                            .child("取消编辑"),
                    ),
            )
        })
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(10.))
                .child(name_field)
                .child(value_field)
                .child(send),
        );

    let canvas_height = if editing { 356. } else { 320. };
    let canvas = procreate::canvas_surface(palette, canvas_height)
        .child(
            div()
                .absolute()
                .top(px(13.))
                .left(px(18.))
                .flex()
                .items_center()
                .gap(px(8.))
                .font_family(procreate::sans())
                .text_size(theme::font(11.))
                .text_color(p.canvas_ink2)
                .child("新画布 · TOKEN")
                .child(
                    div()
                        .text_color(p.canvas_ink2.opacity(0.65))
                        .child(format!("当前：{active_name}")),
                ),
        )
        .child(
            div()
                .absolute()
                .top(px(32.))
                .left(px(18.))
                .right(px(18.))
                .child(procreate::transform_box(
                    palette,
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(4.))
                        .font_family(procreate::sans())
                        .child(
                            div()
                                .font_family(procreate::display())
                                .text_size(theme::font(28.))
                                .font_weight(FontWeight::BOLD)
                                .line_height(relative(1.16))
                                .text_color(p.stroke)
                                .child("安全保存你的令牌"),
                        )
                        .child(
                            div()
                                .text_size(theme::font(12.5))
                                .line_height(relative(1.4))
                                .text_color(p.canvas_ink2)
                                .child("只以密文保存在这台电脑；请求只发送给 api.github.com。"),
                        ),
                )),
        )
        .child(
            div()
                .absolute()
                .left(px(16.))
                .right(px(16.))
                .bottom(px(12.))
                .flex()
                .flex_col()
                .child(div().h(px(1.)).w_full().bg(p.canvas_line).mb(px(4.)))
                .child(composer),
        );

    let rows: Vec<AnyElement> = app
        .vault
        .tokens
        .iter()
        .map(|token| token_row(app, palette, token, cx))
        .collect::<Vec<_>>();
    let empty_panel = procreate::canvas_surface(palette, 150.)
        .child(procreate::drawing_grid(palette))
        .child(
            div()
                .size_full()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(5.))
                .font_family(procreate::sans())
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .text_size(theme::font(15.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(p.stroke)
                        .child(Icon::new(IconName::Plus).size(px(16.)).text_color(p.stroke))
                        .child("还没有保存任何 Token"),
                )
                .child(
                    div()
                        .max_w(px(320.))
                        .text_center()
                        .text_size(theme::font(12.))
                        .line_height(relative(1.5))
                        .text_color(p.canvas_ink2)
                        .child("在上方画布写入名称与 Token，点击右侧发送键保存。"),
                ),
        );
    let list_panel = panel_card(palette)
        .w_full()
        .flex()
        .flex_col()
        .child(procreate::panel_title(
            palette,
            format!("已保存的令牌 · {count}"),
        ))
        .child(
            div()
                .w_full()
                .p(px(6.))
                .flex()
                .flex_col()
                .when(rows.is_empty(), |this| this.p(px(8.)).child(empty_panel))
                .children(rows),
        )
        .child(
            div()
                .px(px(14.))
                .py(px(10.))
                .border_t_1()
                .border_color(p.hair)
                .font_family(procreate::sans())
                .text_size(theme::font(11.5))
                .line_height(relative(1.45))
                .text_color(p.ink2)
                .child("密文保存在本机 tokens.dat，请求只发送给 api.github.com。"),
        );

    div()
        .size_full()
        .min_h_0()
        .flex()
        .flex_col()
        .font_family(procreate::sans())
        .child(
            div()
                .flex_1()
                .min_h_0()
                .overflow_y_scrollbar()
                .px(px(procreate::MARGIN))
                .pt(px(10.))
                .pb(px(12.))
                .child(
                    div()
                        .w_full()
                        .max_w(px(procreate::COLUMN))
                        .mx_auto()
                        .flex()
                        .flex_col()
                        .gap(px(14.))
                        .child(header)
                        .child(canvas)
                        .child(list_panel),
                ),
        )
        .into_any_element()
}

fn text_layer_field(
    palette: &Palette,
    id: &'static str,
    focused: bool,
    placeholder: &'static str,
    input: impl IntoElement,
) -> Stateful<Div> {
    let Some(p) = palette.procreate else {
        return div().id(id);
    };
    div()
        .id(id)
        .relative()
        .h(px(40.))
        .flex()
        .items_center()
        .border_b_1()
        .border_color(if focused { p.blue } else { p.canvas_line })
        .child(
            div()
                .absolute()
                .left(px(3.))
                .top(px(10.))
                .w(px(2.))
                .h(px(20.))
                .rounded(px(1.))
                .when(focused, |this| this.bg(p.blue)),
        )
        .child(
            div()
                .absolute()
                .left(px(14.))
                .right(px(12.))
                .top_0()
                .bottom_0()
                .flex()
                .items_center()
                .overflow_hidden()
                .whitespace_nowrap()
                .font_family(procreate::sans())
                .text_size(theme::font(14.))
                .line_height(relative(1.2))
                .text_color(p.canvas_ink2)
                .child(placeholder),
        )
        .child(input)
}

fn token_row(
    app: &ForkSyncApp,
    palette: &Palette,
    token: &gfs_vault::TokenEntry,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let Some(p) = palette.procreate else {
        return div().into_any_element();
    };
    let active = app.vault.active_id.as_deref() == Some(token.id.as_str());
    let revealed = app.revealed_token.as_deref() == Some(token.id.as_str());
    let shown = if revealed {
        token.value.clone()
    } else {
        format::mask_token(&token.value)
    };
    let fg = if active { p.on_blue } else { p.ink };
    let fg2 = if active {
        p.on_blue.opacity(0.78)
    } else {
        p.ink2
    };
    let id = token.id.clone();
    let id_edit = token.id.clone();
    let id_delete = token.id.clone();
    let id_reveal = token.id.clone();

    div()
        .relative()
        .min_h(px(60.))
        .w_full()
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(10.))
        .px(px(10.))
        .py(px(6.))
        .rounded(px(8.))
        .font_family(procreate::sans())
        .when(active, |this| this.bg(p.row_selected))
        .child(procreate::layer_thumb(
            palette,
            if active {
                procreate::ThumbKind::Solid
            } else {
                procreate::ThumbKind::Icon(IconName::KeyRound)
            },
            31,
            active,
        ))
        .child(
            div()
                .min_w(px(0.))
                .flex_1()
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(
                    div()
                        .min_w(px(0.))
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .text_size(theme::font(15.))
                        .font_weight(FontWeight::MEDIUM)
                        .line_height(relative(1.2))
                        .text_color(fg)
                        .child(token.name.clone()),
                )
                .child(
                    div()
                        .min_w(px(0.))
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .text_size(theme::font(12.))
                        .line_height(relative(1.25))
                        .text_color(fg2)
                        .child(shown),
                ),
        )
        .when(active, |this| {
            this.child(
                div()
                    .h(px(22.))
                    .px(px(8.))
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .rounded(px(palette.shape.chip_radius))
                    .bg(p.on_blue.opacity(0.2))
                    .font_family(procreate::sans())
                    .text_size(theme::font(11.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(p.on_blue)
                    .child("当前"),
            )
        })
        .when(!active, |this| {
            this.child(
                div()
                    .id(SharedString::from(format!("use-{id}")))
                    .h(px(28.))
                    .px(px(10.))
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .rounded(px(6.))
                    .border_1()
                    .border_color(p.hair)
                    .cursor_pointer()
                    .font_family(procreate::sans())
                    .text_size(theme::font(12.))
                    .text_color(p.ink)
                    .hover(move |style| style.bg(p.row_hover))
                    .on_click(cx.listener(move |this, _, _, cx| this.activate_token(&id, cx)))
                    .child("使用"),
            )
        })
        .child(row_action(
            palette,
            SharedString::from(format!("reveal-{id_reveal}")),
            if revealed {
                IconName::EyeOff
            } else {
                IconName::Eye
            },
            if revealed {
                "隐藏 Token"
            } else {
                "显示 Token"
            },
            active,
            cx.listener(move |this, _, _, cx| {
                this.toggle_revealed_token(&id_reveal, cx);
            }),
        ))
        .child(row_action(
            palette,
            SharedString::from(format!("edit-{id_edit}")),
            IconName::Pencil,
            "编辑",
            active,
            cx.listener(move |this, _, window, cx| {
                this.edit_token(&id_edit, window, cx);
            }),
        ))
        .child(row_action(
            palette,
            SharedString::from(format!("delete-{id_delete}")),
            IconName::Trash,
            "删除",
            active,
            cx.listener(move |this, _, _, cx| {
                this.open_delete_token(&id_delete, cx);
            }),
        ))
        .into_any_element()
}

fn row_action(
    palette: &Palette,
    id: SharedString,
    icon: IconName,
    tip: &'static str,
    selected: bool,
    handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let Some(p) = palette.procreate else {
        return div().into_any_element();
    };
    let fg = if selected {
        p.on_blue.opacity(0.85)
    } else {
        p.ink2
    };
    div()
        .id(id)
        .size(px(30.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(6.))
        .cursor_pointer()
        .text_color(fg)
        .hover(move |style| {
            style
                .bg(if selected {
                    p.on_blue.opacity(0.16)
                } else {
                    p.row_hover
                })
                .text_color(if selected { p.on_blue } else { p.ink })
        })
        .tooltip(widgets::text_tooltip(tip))
        .on_click(handler)
        .child(Icon::new(icon).size(px(15.)).text_color(fg))
        .into_any_element()
}
