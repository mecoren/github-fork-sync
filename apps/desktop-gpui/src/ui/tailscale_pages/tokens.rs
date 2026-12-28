//! Tailscale 令牌页（ask 的转译）：登录拓扑卡（这台电脑 ⋯ 虚线 / 活跃蓝线 ⋯ GitHub）→
//! 控制台式令牌输入（等宽 `›` 提示符 + 蓝色发送键）→ 已保存令牌列表（当前项浅蓝底 + active 胶囊）。

use gpui_kit::assets::IconName;
use gpui_kit::component::{Icon, input::Input, scroll::ScrollableElement as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use gfs_model::format;

use crate::{
    app::ForkSyncApp,
    theme::{self, Palette},
    ui::{tailscale, widgets},
};

use super::{icon_tile, panel_card};

pub fn render(
    app: &ForkSyncApp,
    palette: &Palette,
    window: &Window,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let Some(ts) = palette.tailscale else {
        return div().into_any_element();
    };
    let count = app.vault.tokens.len();
    let online = app.vault.active().is_some();
    let active_name = app
        .active_token_name()
        .map(|name| name.to_owned())
        .unwrap_or_else(|| "尚未选择".to_owned());
    let editing = app.editing_token.is_some();

    let header = tailscale::page_header(
        palette,
        "TOKENS",
        "令牌".into(),
        None,
        "Token 用当前 Windows 用户的 DPAPI 加密保存在本机；同一时间只有一枚生效。".into(),
        div()
            .flex()
            .items_center()
            .gap(px(6.))
            .child(tailscale::tag_capsule(palette, "dpapi", false))
            .child(tailscale::tag_capsule(
                palette,
                format!("{count} tokens"),
                false,
            )),
    );

    // 令牌流向拓扑（ask 的「回答怎么来」转译）：你的令牌 ⋯encrypt⋯ DPAPI 加密 ——online/offline—— GitHub。
    let flow = tailscale::TopologyData {
        trigger_label: "INPUT".into(),
        trigger_title: "你的令牌".into(),
        trigger_sub: "ghp_xxxx".into(),
        app_label: "LOCAL".into(),
        app_title: "DPAPI 加密".into(),
        app_sub: "windows / local".into(),
        result_label: "SERVICE".into(),
        result_value: "GitHub".into(),
        result_sub: "api.github.com".into(),
        left_link: "encrypt".into(),
        left_dashed: true,
        left_active: false,
        right_link: if online { "online" } else { "offline" }.into(),
        right_active: online,
    };
    let login_card = panel_card(palette)
        .w_full()
        .flex()
        .flex_col()
        .child(
            div()
                .px(px(14.))
                .pt(px(11.))
                .pb(px(4.))
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .font_family(tailscale::mono())
                        .text_size(theme::font(10.))
                        .text_color(palette.ink2)
                        .child("TOKEN FLOW"),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .child(div().size(px(6.)).rounded_full().bg(if online {
                            ts.green
                        } else {
                            palette.ink3
                        }))
                        .child(
                            div()
                                .font_family(tailscale::mono())
                                .text_size(theme::font(10.))
                                .text_color(palette.ink2)
                                .child(if online { "online" } else { "offline" }),
                        ),
                ),
        )
        .child(
            div()
                .px(px(14.))
                .child(tailscale::topology(palette, &flow, 200., 900.)),
        )
        .child(
            div()
                .px(px(14.))
                .pt(px(10.))
                .pb(px(12.))
                .font_family(tailscale::sans())
                .text_size(theme::font(13.))
                .line_height(relative(1.5))
                .text_color(palette.ink)
                .child(if online {
                    format!("当前使用 {active_name} · 请求只发送给 api.github.com。")
                } else {
                    "还没有连接 Token：把 GitHub Personal Access Token 交给这台电脑。".to_owned()
                }),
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

    let name_field = console_field(
        palette,
        "token-name-field",
        name_focused,
        name_empty.then_some(("名称", px(12.))),
        Input::new(&app.token_name_input)
            .appearance(false)
            .cleanable(true)
            .h_full()
            .pl(px(11.))
            .pr(px(8.))
            .text_size(theme::font(13.5))
            .text_color(ts.ink0)
            .aria_label("名称"),
    )
    .w(px(196.));
    let value_field = console_field(
        palette,
        "token-value-field",
        token_focused,
        token_empty.then_some(("Token（ghp_…）", px(28.))),
        Input::new(&app.token_value_input)
            .appearance(false)
            .mask_toggle()
            .cleanable(true)
            .h_full()
            .pl(px(9.))
            .gap(px(6.))
            .text_size(theme::font(13.5))
            .text_color(ts.ink0)
            .prefix(
                div()
                    .font_family(tailscale::mono())
                    .text_size(theme::font(14.))
                    .line_height(relative(1.))
                    .text_color(ts.blue_ink)
                    .child("›"),
            )
            .aria_label("Token"),
    )
    .flex_1()
    .min_w(px(0.));

    // 蓝色发送键：方形 8 圆角、白箭头；未就绪降到 40% 不透明度（仍可点击得到校验提示）。
    let send = div()
        .id("save-token")
        .size(px(38.))
        .flex_shrink_0()
        .rounded(px(palette.shape.control_radius))
        .bg(palette.action)
        .opacity(if ready { 1. } else { 0.4 })
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .text_color(palette.on_action)
        .hover(move |style| style.bg(palette.action_hover))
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
            .size(px(17.))
            .text_color(palette.on_action),
        );

    let cancel_edit = div()
        .id("cancel-token-edit")
        .h(px(28.))
        .px(px(10.))
        .flex()
        .items_center()
        .rounded(px(6.))
        .border_1()
        .border_color(ts.edge)
        .bg(palette.surface1)
        .cursor_pointer()
        .font_family(tailscale::sans())
        .text_size(theme::font(12.))
        .text_color(palette.ink)
        .hover(move |style| style.bg(palette.hover))
        .on_click(cx.listener(|this, _, window, cx| {
            this.cancel_edit_token(window, cx);
        }))
        .child("取消编辑");

    let composer = panel_card(palette)
        .w_full()
        .flex()
        .flex_col()
        .child(
            div()
                .px(px(14.))
                .pt(px(11.))
                .pb(px(8.))
                .flex()
                .items_center()
                .justify_between()
                .gap(px(10.))
                .font_family(tailscale::sans())
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .child(
                            div()
                                .font_family(tailscale::mono())
                                .text_size(theme::font(10.))
                                .text_color(palette.ink2)
                                .child("NEW TOKEN"),
                        )
                        .when(editing, |this| {
                            this.child(
                                div()
                                    .text_size(theme::font(11.5))
                                    .text_color(palette.ink2)
                                    .child("正在编辑 · 保存后将覆盖原值"),
                            )
                        }),
                )
                .child(
                    div()
                        .min_w(px(0.))
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .font_family(tailscale::sans())
                        .text_size(theme::font(11.5))
                        .text_color(palette.ink2)
                        .child(format!("当前：{active_name}")),
                ),
        )
        .when(editing, |this| {
            this.child(
                div()
                    .px(px(14.))
                    .pb(px(8.))
                    .flex()
                    .items_center()
                    .justify_end()
                    .child(cancel_edit),
            )
        })
        .child(
            div()
                .px(px(14.))
                .pb(px(12.))
                .flex()
                .items_center()
                .gap(px(8.))
                .child(name_field)
                .child(value_field)
                .child(send),
        );

    let rows: Vec<AnyElement> = app
        .vault
        .tokens
        .iter()
        .map(|token| token_row(app, palette, token, cx))
        .collect::<Vec<_>>();

    let empty_panel = tailscale::topology_canvas(
        palette,
        div()
            .h(px(132.))
            .w_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(6.))
            .font_family(tailscale::sans())
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .text_size(theme::font(14.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(ts.ink0)
                    .child(
                        Icon::new(IconName::KeyRound)
                            .size(px(15.))
                            .text_color(palette.ink2),
                    )
                    .child("还没有保存任何 Token"),
            )
            .child(
                div()
                    .max_w(px(320.))
                    .text_center()
                    .text_size(theme::font(12.))
                    .line_height(relative(1.5))
                    .text_color(palette.ink2)
                    .child("在上方写入名称与 Token，点击右侧蓝色发送键保存。"),
            ),
    );

    let list_card = panel_card(palette)
        .w_full()
        .flex()
        .flex_col()
        .overflow_hidden()
        .child(
            div()
                .px(px(14.))
                .py(px(10.))
                .flex()
                .items_center()
                .justify_between()
                .border_b_1()
                .border_color(palette.hairline)
                .font_family(tailscale::sans())
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(7.))
                        .child(
                            div()
                                .text_size(theme::font(14.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(ts.ink0)
                                .child("已保存的令牌"),
                        )
                        .child(
                            div()
                                .font_family(tailscale::mono())
                                .text_size(theme::font(11.))
                                .text_color(palette.ink2)
                                .child(count.to_string()),
                        ),
                )
                .child(
                    div()
                        .font_family(tailscale::mono())
                        .text_size(theme::font(10.))
                        .text_color(palette.ink3)
                        .child("TOKENS"),
                ),
        )
        .child(
            div()
                .w_full()
                .p(px(6.))
                .flex()
                .flex_col()
                .gap(px(2.))
                .when(rows.is_empty(), |this| this.p(px(8.)).child(empty_panel))
                .children(rows),
        )
        .child(
            div()
                .px(px(14.))
                .py(px(10.))
                .border_t_1()
                .border_color(palette.hairline)
                .font_family(tailscale::sans())
                .text_size(theme::font(11.5))
                .line_height(relative(1.45))
                .text_color(palette.ink2)
                .child("密文保存在本机 tokens.dat，请求只发送给 api.github.com。"),
        );

    div()
        .size_full()
        .min_h_0()
        .flex()
        .flex_col()
        .font_family(tailscale::sans())
        .child(
            div()
                .flex_1()
                .min_h_0()
                .overflow_y_scrollbar()
                .px(px(tailscale::MARGIN))
                .pt(px(12.))
                .pb(px(12.))
                .child(
                    div()
                        .w_full()
                        .max_w(px(tailscale::COLUMN))
                        .mx_auto()
                        .flex()
                        .flex_col()
                        .gap(px(14.))
                        .child(header)
                        .child(login_card)
                        .child(composer)
                        .child(list_card),
                ),
        )
        .into_any_element()
}

fn console_field(
    palette: &Palette,
    id: &'static str,
    focused: bool,
    placeholder: Option<(&'static str, Pixels)>,
    input: impl IntoElement,
) -> Stateful<Div> {
    let Some(ts) = palette.tailscale else {
        return div().id(id);
    };
    div()
        .id(id)
        .relative()
        .h(px(38.))
        .flex()
        .items_center()
        .rounded(px(palette.shape.control_radius))
        .border_1()
        .border_color(if focused { palette.accent } else { ts.edge })
        .bg(palette.surface1)
        .when(!focused, |this| {
            this.hover(move |style| style.border_color(palette.ink3))
        })
        .when_some(placeholder, |this, (text, left)| {
            this.child(
                div()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .left(left)
                    .right(px(10.))
                    .flex()
                    .items_center()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .font_family(tailscale::sans())
                    .text_size(theme::font(13.5))
                    .line_height(relative(1.2))
                    .text_color(palette.ink3)
                    .child(text),
            )
        })
        .child(input)
}

fn token_row(
    app: &ForkSyncApp,
    palette: &Palette,
    token: &gfs_vault::TokenEntry,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let Some(ts) = palette.tailscale else {
        return div().into_any_element();
    };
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
        .relative()
        .min_h(px(56.))
        .w_full()
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(10.))
        .px(px(10.))
        .py(px(6.))
        .rounded(px(8.))
        .font_family(tailscale::sans())
        .when(active, |this| this.bg(ts.blue_wash))
        .when(!active, |this| {
            this.hover(move |style| style.bg(palette.hover))
        })
        .child(icon_tile(palette, IconName::KeyRound, 34., active))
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
                        .font_weight(FontWeight::SEMIBOLD)
                        .line_height(relative(1.2))
                        .text_color(ts.ink0)
                        .child(token.name.clone()),
                )
                .child(
                    div()
                        .min_w(px(0.))
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .font_family(tailscale::mono())
                        .text_size(theme::font(11.))
                        .line_height(relative(1.25))
                        .text_color(palette.ink2)
                        .child(shown),
                ),
        )
        .when(active, |this| {
            this.child(tailscale::tag_capsule(palette, "active", true))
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
                    .border_color(ts.edge)
                    .bg(palette.surface1)
                    .cursor_pointer()
                    .font_family(tailscale::sans())
                    .text_size(theme::font(12.))
                    .text_color(ts.ink0)
                    .hover(move |style| style.bg(palette.hover))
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
            cx.listener(move |this, _, _, cx| {
                this.toggle_revealed_token(&id_reveal, cx);
            }),
        ))
        .child(row_action(
            palette,
            SharedString::from(format!("edit-{id_edit}")),
            IconName::Pencil,
            "编辑",
            cx.listener(move |this, _, window, cx| {
                this.edit_token(&id_edit, window, cx);
            }),
        ))
        .child(row_action(
            palette,
            SharedString::from(format!("delete-{id_delete}")),
            IconName::Trash,
            "删除",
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
    handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let Some(ts) = palette.tailscale else {
        return div().into_any_element();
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
        .text_color(palette.ink2)
        .hover(move |style| style.bg(palette.hover).text_color(ts.ink0))
        .tooltip(widgets::text_tooltip(tip))
        .on_click(handler)
        .child(Icon::new(icon).size(px(15.)).text_color(palette.ink2))
        .into_any_element()
}
