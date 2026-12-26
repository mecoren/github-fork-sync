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
    if palette.nomos.is_some() {
        return nomos_page(app, &palette, window, cx);
    }
    if palette.teenage.is_some() {
        return teenage_page(app, &palette, window, cx);
    }
    if palette.feishu.is_some() {
        return feishu_page(app, &palette, window, cx);
    }
    if palette.framework.is_some() {
        return framework_page(app, &palette, window, cx);
    }
    if palette.figma.is_some() {
        return figma_page(app, &palette, window, cx);
    }
    let glass = palette.glass_effect;
    let dot_style = palette.motif.empty_state == crate::skin::EmptyStateStyle::DotDisc;
    let list = app
        .vault
        .tokens
        .iter()
        .map(|token| token_row(app, &palette, token, cx))
        .collect::<Vec<_>>();

    div()
        .size_full()
        .min_h_0()
        .flex()
        .flex_col()
        .p(px(theme::PAGE_PADDING))
        .child(widgets::page_header(
            &palette,
            "TOKENS",
            "令牌",
            Some(app.vault.tokens.len()),
            "Token 使用当前 Windows 用户的 DPAPI 加密保存在本机",
            div(),
        ))
        .child(
            div()
                .flex_1()
                .min_h_0()
                .overflow_y_scrollbar()
                .mt(px(14.))
                .flex()
                .flex_col()
                .gap(px(20.))
                .child(add_panel(app, &palette, window, cx))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(10.))
                        .child(
                            div()
                                .flex()
                                .items_baseline()
                                .gap(px(6.))
                                .child(widgets::section_label(
                                    &palette,
                                    "已保存的 Token",
                                ))
                                .child(
                                    div()
                                        .text_size(theme::font(12.))
                                        .text_color(palette.ink3)
                                        .child(app.vault.tokens.len().to_string()),
                                ),
                        )
                        .child(
                            palette
                                .card(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .p(px(if glass { 6. } else { 4. })),
                                )
                                .when(app.vault.tokens.is_empty(), |this| {
                                    if dot_style {
                                        this.child(
                                            div()
                                                .h(px(190.))
                                                .w_full()
                                                .child(widgets::empty_state(
                                                    &palette,
                                                    IconName::KeyRound,
                                                    "还没有保存任何 Token",
                                                    "在上方添加一个 Token，开始加载与同步仓库。",
                                                    None,
                                                )),
                                        )
                                    } else {
                                        this.child(
                                            div()
                                                .py(px(26.))
                                                .text_center()
                                                .text_size(theme::font(13.))
                                                .text_color(palette.ink3)
                                                .child("还没有保存任何 Token。"),
                                        )
                                    }
                                })
                                .children(list),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .items_start()
                        .gap(px(7.))
                        .text_size(theme::font(12.))
                        .line_height(relative(1.5))
                        .text_color(palette.ink3)
                        .child(
                            Icon::new(IconName::Info)
                                .size(px(14.))
                                .flex_shrink_0()
                                .text_color(palette.ink3),
                        )
                        .child(
                            "Token 仅以密文保存在 %APPDATA%\\github-fork-sync\\tokens.dat，所有请求只发送给 api.github.com。",
                        ),
                ),
        )
        .into_any_element()
}

/// 添加 / 编辑 Token 的数据面板：surface-1 底、14px 圆角、hairline 描边。
fn add_panel(
    app: &ForkSyncApp,
    palette: &Palette,
    window: &Window,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let glass = palette.glass_effect;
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
        .gap(px(8.))
        .when(editing, |this| {
            this.child(
                widgets::button("cancel-token-edit", palette, widgets::Tone::Secondary)
                    .child("取消")
                    .on_click(
                        cx.listener(|this, _, window, cx| this.cancel_edit_token(window, cx)),
                    ),
            )
        })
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
                widgets::Tone::Primary,
                false,
            )
            .on_click(cx.listener(|this, _, window, cx| this.save_token(window, cx))),
            "save-token",
        ));

    let panel = palette.card(
        div()
            .px(px(if palette.glass_effect { 18. } else { 16. }))
            .py(px(if palette.glass_effect { 16. } else { 14. }))
            .flex()
            .flex_col()
            .gap(px(12.)),
    );
    panel
        .when(editing, |this| {
            this.border_color(palette.accent_ink.opacity(0.45))
        })
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(10.))
                .child(widgets::row_icon(
                    palette,
                    IconName::KeyRound,
                    if palette.glass_effect { 34. } else { 28. },
                    if palette.glass_effect {
                        palette.ink
                    } else {
                        palette.ink2
                    },
                ))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .child(
                            div()
                                .text_size(theme::font(if palette.glass_effect {
                                    16.
                                } else {
                                    15.
                                }))
                                .when(palette.glass_effect, |this| {
                                    this.font_weight(FontWeight::MEDIUM)
                                })
                                .font_family(if palette.glass_effect {
                                    theme::display()
                                } else {
                                    theme::sans()
                                })
                                .text_color(palette.ink)
                                .child(if editing {
                                    "编辑 Token"
                                } else {
                                    "添加 Token"
                                }),
                        )
                        .when(editing, |this| {
                            this.child(
                                div()
                                    .h(px(if glass { 24. } else { 20. }))
                                    .px(px(if glass { 10. } else { 6. }))
                                    .flex()
                                    .items_center()
                                    .rounded(px(palette.shape.chip_radius))
                                    .border_1()
                                    .border_color(if glass {
                                        palette.canvas.opacity(0.)
                                    } else {
                                        palette.hairline
                                    })
                                    .when(glass, |this| this.bg(palette.surface2))
                                    .text_size(theme::font(if glass { 11.5 } else { 11. }))
                                    .when(glass, |this| this.font_weight(FontWeight::MEDIUM))
                                    .text_color(palette.ink2)
                                    .child("编辑中"),
                            )
                        }),
                ),
        )
        .child(
            div()
                .flex()
                .items_start()
                .gap(px(12.))
                .child(
                    div()
                        .w(px(240.))
                        .flex_shrink_0()
                        .flex()
                        .flex_col()
                        .gap(px(6.))
                        .child(field_label(palette, "名称"))
                        .child(
                            // 与标题栏搜索框同一套输入框面：surface-1 底、hairline 描边、
                            // 聚焦 accent-ink 描边与细焦点环；占位文字由这里按 13px 绘制。
                            widgets::input_face(
                                "token-name-field",
                                palette,
                                name_focused,
                                !name_empty,
                                name_empty.then_some((
                                    "名称",
                                    px(if glass { 14. } else { 10. }),
                                    px(if glass { 14. } else { 10. }),
                                )),
                                Input::new(&app.token_name_input)
                                    .appearance(false)
                                    .cleanable(true)
                                    .h_full()
                                    .pl(px(if glass { 14. } else { 10. }))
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
                        .gap(px(6.))
                        .child(field_label(palette, "Token"))
                        .child(
                            // 同搜索框：右侧图标（掩码开关/清除）留出占位文字的空间。
                            widgets::input_face(
                                "token-value-field",
                                palette,
                                token_focused,
                                !token_empty,
                                token_empty.then_some((
                                    "Token（ghp_…）",
                                    px(if glass { 14. } else { 10. }),
                                    px(34.),
                                )),
                                Input::new(&app.token_value_input)
                                    .appearance(false)
                                    .mask_toggle()
                                    .cleanable(true)
                                    .h_full()
                                    .pl(px(if glass { 14. } else { 10. }))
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
                .gap(px(12.))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .text_size(theme::font(12.))
                        .line_height(relative(1.45))
                        .text_color(palette.ink3)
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
        .text_size(theme::font(if palette.glass_effect { 12.5 } else { 12. }))
        .when(palette.glass_effect, |this| {
            this.font_weight(FontWeight::MEDIUM)
        })
        .text_color(palette.ink2)
        .child(text.to_owned())
}

/// 已保存 Token 的一行：面板内无分割线，仅悬停着色。
fn token_row(
    app: &ForkSyncApp,
    palette: &Palette,
    token: &gfs_vault::TokenEntry,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let glass = palette.glass_effect;
    let active = app.vault.active_id.as_deref() == Some(token.id.as_str());
    let dot_style = palette.motif.number_style == crate::skin::NumberStyle::DotMatrix;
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
        .px(px(if glass { 12. } else { 10. }))
        .h(px(48.))
        .flex_shrink_0()
        .rounded(px(palette.shape.control_radius))
        .flex()
        .items_center()
        .gap(px(10.))
        .hover(move |style| style.bg(palette.hover))
        .child(widgets::dot(
            if dot_style {
                if active { palette.red } else { palette.dot_off }
            } else if active {
                palette.ok
            } else {
                palette.ink3
            },
            6.,
        ))
        .child(widgets::row_icon(
            palette,
            IconName::KeyRound,
            if glass { 28. } else { 26. },
            if glass { palette.ink2 } else { palette.ink3 },
        ))
        .child(
            div()
                .w(px(160.))
                .flex_shrink_0()
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .text_size(theme::font(if glass { 14. } else { 13.5 }))
                .font_weight(if glass {
                    FontWeight::MEDIUM
                } else {
                    theme::LABEL_WEIGHT
                })
                .text_color(palette.ink)
                .child(token.name.clone()),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .font_family(theme::mono())
                .text_size(theme::font(11.5))
                .text_color(if revealed { palette.ink2 } else { palette.ink3 })
                .child(shown),
        )
        .when(active, |this| {
            if dot_style {
                this.child(
                    div()
                        .h(px(22.))
                        .px(px(8.))
                        .flex()
                        .items_center()
                        .flex_shrink_0()
                        .rounded(px(palette.shape.chip_radius))
                        .bg(palette.paper)
                        .text_size(theme::font(11.))
                        .text_color(palette.on_paper)
                        .child("当前"),
                )
            } else {
                this.child(
                    div()
                        .h(px(if glass { 24. } else { 22. }))
                        .px(px(if glass { 10. } else { 7. }))
                        .flex()
                        .items_center()
                        .flex_shrink_0()
                        .gap(px(5.))
                        .rounded(px(palette.shape.chip_radius))
                        .border_1()
                        .border_color(if glass {
                            palette.canvas.opacity(0.)
                        } else {
                            palette.hairline
                        })
                        .when(glass, |this| this.bg(palette.surface2))
                        .text_size(theme::font(11.5))
                        .when(glass, |this| this.font_weight(FontWeight::MEDIUM))
                        .text_color(palette.ink2)
                        .child(widgets::dot(palette.ok, 5.))
                        .child("当前"),
                )
            }
        })
        .when(!active, |this| {
            this.child(
                widgets::button(
                    SharedString::from(format!("use-{id}")),
                    palette,
                    widgets::Tone::Secondary,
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
                .tooltip(widgets::text_tooltip(if revealed {
                    "隐藏 Token"
                } else {
                    "显示 Token"
                }))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.toggle_revealed_token(&id_reveal, cx);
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

/// Feishu 令牌页：晨雾光晕上的文档头 + 880px 居中列：消息卡片式「新增 Token」面板
/// （wathet 浅蓝卡片头）、白纸 Token 列表（当前行为浅蓝底 + 主蓝竖线 + 青色「当前」标签）
/// 与底部 B50 高亮块说明。
/// Nomos 令牌页：24px 页边距、880px 居中列；薄框登记卡式新增面板（磨砂胶囊输入框 +
/// 蓝钢细框主按钮）、带窄衬线编号的发丝线列表、当前项左侧蓝钢短针，底部 60 格刻度尺与说明。
fn nomos_page(
    app: &ForkSyncApp,
    palette: &Palette,
    window: &Window,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let count = app.vault.tokens.len();
    div()
        .size_full()
        .min_h_0()
        .flex()
        .flex_col()
        .child(
            div()
                .flex_shrink_0()
                .px(px(24.))
                .pt(px(16.))
                .child(widgets::page_header(
                    palette,
                    "TOKENS",
                    "令牌",
                    Some(count),
                    "Token 使用当前 Windows 用户的 DPAPI 加密保存在本机",
                    div(),
                )),
        )
        .child(
            div().flex_1().min_h_0().overflow_y_scrollbar().child(
                div()
                    .w_full()
                    .max_w(px(crate::ui::nomos::COLUMN))
                    .mx_auto()
                    .px(px(24.))
                    .pt(px(6.))
                    .pb(px(28.))
                    .flex()
                    .flex_col()
                    .gap(px(26.))
                    .child(nomos_add_panel(app, palette, window, cx))
                    .child(nomos_list_panel(app, palette, cx))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(14.))
                            .pt(px(6.))
                            .child(crate::ui::nomos::minute_ruler(palette, 12.))
                            .child(
                                div()
                                    .text_size(theme::font(12.))
                                    .line_height(relative(1.55))
                                    .text_color(palette.ink2)
                                    .child("Token 仅以密文保存在 %APPDATA%\\github-fork-sync\\tokens.dat，所有请求只发送给 api.github.com。"),
                            ),
                    ),
            ),
        )
        .into_any_element()
}

fn nomos_field_label(palette: &Palette, text: &'static str) -> Div {
    div()
        .text_size(theme::font(11.5))
        .line_height(relative(1.3))
        .text_color(palette.ink2)
        .child(text)
}

/// 薄框登记卡式新增 / 编辑 Token 面板：1px 发丝线直角细框 + 磨砂胶囊输入框。
fn nomos_add_panel(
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
        .gap(px(8.))
        .when(editing, |this| {
            this.child(
                widgets::button("cancel-token-edit", palette, widgets::Tone::Secondary)
                    .child("取消")
                    .on_click(
                        cx.listener(|this, _, window, cx| this.cancel_edit_token(window, cx)),
                    ),
            )
        })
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
                widgets::Tone::Primary,
                false,
            )
            .on_click(cx.listener(|this, _, window, cx| this.save_token(window, cx))),
            "save-token",
        ));
    div()
        .flex()
        .flex_col()
        .gap(px(10.))
        .child(crate::ui::nomos::eyebrow(palette, "凭据 · CREDENTIAL"))
        .child(crate::ui::nomos::thin_frame(
            palette,
            div()
                .px(px(18.))
                .py(px(16.))
                .flex()
                .flex_col()
                .gap(px(14.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .text_size(theme::font(16.))
                                .line_height(relative(1.3))
                                .text_color(palette.ink)
                                .child(if editing {
                                    "编辑 Token"
                                } else {
                                    "新增 Token"
                                }),
                        )
                        .child(crate::ui::nomos::eyebrow(palette, "DPAPI 本机加密")),
                )
                .child(
                    div()
                        .flex()
                        .items_start()
                        .gap(px(16.))
                        .child(
                            div()
                                .w(px(220.))
                                .flex_shrink_0()
                                .flex()
                                .flex_col()
                                .gap(px(5.))
                                .child(nomos_field_label(palette, "名称"))
                                .child(
                                    widgets::input_face(
                                        "token-name-field",
                                        palette,
                                        name_focused,
                                        !name_empty,
                                        name_empty.then_some(("名称", px(14.), px(14.))),
                                        Input::new(&app.token_name_input)
                                            .appearance(false)
                                            .cleanable(true)
                                            .h_full()
                                            .pl(px(12.))
                                            .text_size(theme::font(13.))
                                            .aria_label("名称"),
                                    )
                                    .w_full(),
                                ),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(0.))
                                .flex()
                                .flex_col()
                                .gap(px(5.))
                                .child(nomos_field_label(palette, "Token"))
                                .child(
                                    widgets::input_face(
                                        "token-value-field",
                                        palette,
                                        token_focused,
                                        !token_empty,
                                        token_empty.then_some(("Token（ghp_…）", px(14.), px(34.))),
                                        Input::new(&app.token_value_input)
                                            .appearance(false)
                                            .mask_toggle()
                                            .cleanable(true)
                                            .h_full()
                                            .pl(px(12.))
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
                        .gap(px(12.))
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(0.))
                                .text_size(theme::font(12.))
                                .line_height(relative(1.55))
                                .text_color(palette.ink2)
                                .child(
                                    "建议使用仅授予 repo、workflow 权限的 fine-grained 或 classic token。",
                                ),
                        )
                        .child(actions),
                ),
        ))
        .into_any_element()
}

/// 已保存 Token 列表：无卡片、发丝线分行；窄衬线编号 + 名称 + 等宽掩码；当前项只由
/// 左侧 2pt 蓝钢短针与蓝钢「当前」标出。
fn nomos_list_panel(
    app: &ForkSyncApp,
    palette: &Palette,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let count = app.vault.tokens.len();
    let body: AnyElement = if count == 0 {
        div()
            .h(px(190.))
            .w_full()
            .child(widgets::empty_state(
                palette,
                IconName::KeyRound,
                "还没有保存任何 Token",
                "在上方添加一个 Token，开始加载与同步仓库。",
                None,
            ))
            .into_any_element()
    } else {
        div()
            .flex()
            .flex_col()
            .children(
                app.vault
                    .tokens
                    .iter()
                    .enumerate()
                    .map(|(index, token)| nomos_token_row(app, palette, token, index + 1, cx)),
            )
            .into_any_element()
    };
    div()
        .flex()
        .flex_col()
        .gap(px(10.))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(crate::ui::nomos::eyebrow(palette, "已保存 · SAVED"))
                .child(
                    div()
                        .font_family(theme::display())
                        .text_size(theme::font(12.5))
                        .font_weight(FontWeight::LIGHT)
                        .text_color(palette.ink2)
                        .child(format!("{count} 项")),
                ),
        )
        .child(crate::ui::nomos::hairline(palette))
        .child(body)
        .into_any_element()
}

fn nomos_token_row(
    app: &ForkSyncApp,
    palette: &Palette,
    token: &gfs_vault::TokenEntry,
    number: usize,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let Some(nomos) = palette.nomos else {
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
        .px(px(12.))
        .pr(px(4.))
        .h(px(56.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(12.))
        .border_b_1()
        .border_color(nomos.rule_soft)
        .when(active, |this| {
            this.child(
                div()
                    .absolute()
                    .left(px(0.))
                    .top(px(17.))
                    .bottom(px(17.))
                    .w(px(2.))
                    .bg(nomos.blue),
            )
        })
        .child(
            div()
                .w(px(22.))
                .flex_shrink_0()
                .font_family(crate::ui::nomos::serif())
                .text_size(theme::font(13.))
                .line_height(relative(1.))
                .text_color(palette.ink3)
                .child(format!("{number:02}")),
        )
        .child(
            div()
                .w(px(150.))
                .flex_shrink_0()
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .text_size(theme::font(14.))
                .font_weight(if active {
                    FontWeight::MEDIUM
                } else {
                    FontWeight::NORMAL
                })
                .text_color(palette.ink)
                .child(token.name.clone()),
        )
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .font_family(theme::display())
                .font_weight(FontWeight::LIGHT)
                .text_size(theme::font(12.))
                .text_color(if revealed { palette.ink2 } else { palette.ink3 })
                .child(shown),
        )
        .when(active, |this| {
            this.child(
                div()
                    .flex_shrink_0()
                    .text_size(theme::font(10.5))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(nomos.blue)
                    .child(crate::ui::nomos::tracked("当前")),
            )
        })
        .when(!active, |this| {
            this.child(
                widgets::button(
                    SharedString::from(format!("use-{id}")),
                    palette,
                    widgets::Tone::Ghost,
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
                .tooltip(widgets::text_tooltip(if revealed {
                    "隐藏 Token"
                } else {
                    "显示 Token"
                }))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.toggle_revealed_token(&id_reveal, cx);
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

fn feishu_page(
    app: &ForkSyncApp,
    palette: &Palette,
    window: &Window,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    div()
        .size_full()
        .min_h_0()
        .flex()
        .flex_col()
        .child(
            div()
                .flex_shrink_0()
                .px(px(18.))
                .pt(px(14.))
                .child(widgets::page_header(
                    palette,
                    "TOKENS",
                    "令牌",
                    Some(app.vault.tokens.len()),
                    "Token 使用当前 Windows 用户的 DPAPI 加密保存在本机",
                    div(),
                )),
        )
        .child(
            div().flex_1().min_h_0().overflow_y_scrollbar().child(
                div()
                    .w_full()
                    .max_w(px(880.))
                    .mx_auto()
                    .px(px(18.))
                    .pt(px(4.))
                    .pb(px(24.))
                    .flex()
                    .flex_col()
                    .gap(px(18.))
                    .child(feishu_add_panel(app, palette, window, cx))
                    .child(feishu_list_panel(app, palette, cx))
                    .child(widgets::feishu_callout(
                        palette,
                        IconName::Info,
                        "Token 仅以密文保存在 %APPDATA%\\github-fork-sync\\tokens.dat，所有请求只发送给 api.github.com。",
                    )),
            ),
        )
        .into_any_element()
}

fn feishu_field_label(palette: &Palette, text: &'static str) -> Div {
    div()
        .text_size(theme::font(12.))
        .text_color(palette.ink2)
        .child(text)
}

/// Feishu 消息卡片式 Token 面板：40px wathet 浅蓝卡片头 + 白底内容 + 蓝色描边/实心按钮。
fn feishu_add_panel(
    app: &ForkSyncApp,
    palette: &Palette,
    window: &Window,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let Some(feishu) = palette.feishu else {
        return div().into_any_element();
    };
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
        .gap(px(8.))
        .when(editing, |this| {
            this.child(
                widgets::button("cancel-token-edit", palette, widgets::Tone::Secondary)
                    .child("取消")
                    .on_click(
                        cx.listener(|this, _, window, cx| this.cancel_edit_token(window, cx)),
                    ),
            )
        })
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
                widgets::Tone::Primary,
                false,
            )
            .on_click(cx.listener(|this, _, window, cx| this.save_token(window, cx))),
            "save-token",
        ));
    palette
        .card(
            div()
                .flex()
                .flex_col()
                .overflow_hidden()
                .when(editing, |this| this.border_color(feishu.primary)),
        )
        .child(
            div()
                .h(px(40.))
                .px(px(14.))
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_between()
                .bg(feishu.wathet)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(7.))
                        .child(
                            Icon::new(IconName::KeyRound)
                                .size(px(14.))
                                .text_color(feishu.primary),
                        )
                        .child(
                            div()
                                .text_size(theme::font(12.))
                                .font_weight(FontWeight::MEDIUM)
                                .line_height(relative(1.2))
                                .text_color(feishu.primary)
                                .child(if editing {
                                    "TOKEN · 编辑凭据"
                                } else {
                                    "TOKEN · 新增凭据"
                                }),
                        ),
                )
                .child(
                    div()
                        .text_size(theme::font(11.5))
                        .text_color(palette.ink3)
                        .child("DPAPI 本机加密"),
                ),
        )
        .child(
            div()
                .px(px(14.))
                .py(px(14.))
                .flex()
                .flex_col()
                .gap(px(12.))
                .child(
                    div()
                        .flex()
                        .items_start()
                        .gap(px(12.))
                        .child(
                            div()
                                .w(px(240.))
                                .flex_shrink_0()
                                .flex()
                                .flex_col()
                                .gap(px(5.))
                                .child(feishu_field_label(palette, "名称"))
                                .child(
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
                                .min_w(px(0.))
                                .flex()
                                .flex_col()
                                .gap(px(5.))
                                .child(feishu_field_label(palette, "Token"))
                                .child(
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
                        .gap(px(12.))
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(0.))
                                .text_size(theme::font(12.))
                                .line_height(relative(1.45))
                                .text_color(palette.ink3)
                                .child(
                                    "建议使用仅授予 repo、workflow 权限的 fine-grained 或 classic token。",
                                ),
                        )
                        .child(actions),
                ),
        )
        .into_any_element()
}

/// Feishu 已保存 Token 列表：分组标题 + 白纸卡片，行间用 line-soft 横线分隔。
fn feishu_list_panel(
    app: &ForkSyncApp,
    palette: &Palette,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let count = app.vault.tokens.len();
    let body = if count == 0 {
        div()
            .h(px(190.))
            .w_full()
            .child(widgets::empty_state(
                palette,
                IconName::KeyRound,
                "还没有保存任何 Token",
                "在上方添加一个 Token，开始加载与同步仓库。",
                None,
            ))
            .into_any_element()
    } else {
        div()
            .flex()
            .flex_col()
            .children(app.vault.tokens.iter().enumerate().map(|(index, token)| {
                feishu_token_row(app, palette, token, index + 1 == count, cx)
            }))
            .into_any_element()
    };
    div()
        .flex()
        .flex_col()
        .gap(px(8.))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .px(px(2.))
                .child(widgets::section_label(palette, "已保存的 Token"))
                .child(widgets::feishu_tag(
                    palette,
                    widgets::FeishuTag::Blue,
                    format!("{count} 项"),
                )),
        )
        .child(
            palette
                .card(div().flex().flex_col().overflow_hidden())
                .child(body),
        )
        .into_any_element()
}

fn feishu_token_row(
    app: &ForkSyncApp,
    palette: &Palette,
    token: &gfs_vault::TokenEntry,
    last: bool,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let Some(feishu) = palette.feishu else {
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
        .px(px(12.))
        .h(px(52.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(10.))
        .when(!last, |this| {
            this.border_b_1().border_color(feishu.line_soft)
        })
        .when(active, |this| {
            this.bg(feishu.blue_wash).child(
                div()
                    .absolute()
                    .left(px(0.))
                    .top(px(10.))
                    .bottom(px(10.))
                    .w(px(2.))
                    .rounded(px(1.))
                    .bg(feishu.primary),
            )
        })
        .when(!active, |this| {
            this.hover(move |style| style.bg(palette.hover))
        })
        .child(if active {
            div()
                .size(px(28.))
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(8.))
                .bg(palette.accent)
                .child(
                    Icon::new(IconName::KeyRound)
                        .size(px(14.))
                        .text_color(palette.on_accent),
                )
                .into_any_element()
        } else {
            widgets::feishu_tile(palette, 0, IconName::KeyRound, 28.)
        })
        .child(
            div()
                .w(px(150.))
                .flex_shrink_0()
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .text_size(theme::font(14.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(palette.ink)
                .child(token.name.clone()),
        )
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .font_family(theme::mono())
                .text_size(theme::font(11.5))
                .text_color(if revealed { palette.ink2 } else { palette.ink3 })
                .child(shown),
        )
        .when(active, |this| {
            this.child(widgets::feishu_tag(
                palette,
                widgets::FeishuTag::Teal,
                "当前",
            ))
        })
        .when(!active, |this| {
            this.child(
                widgets::button(
                    SharedString::from(format!("use-{id}")),
                    palette,
                    widgets::Tone::Secondary,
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
                .tooltip(widgets::text_tooltip(if revealed {
                    "隐藏 Token"
                } else {
                    "显示 Token"
                }))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.toggle_revealed_token(&id_reveal, cx);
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

/// TE 令牌页：白页 + 20px 边距、880px 居中列；`((01))` 输入面板（机身灰输入框、
/// 灰键取消、橙色保存键）、`((02))` 已保存规格表（当前项机身灰行 + 6pt 橙色 LED）。
fn teenage_page(
    app: &ForkSyncApp,
    palette: &Palette,
    window: &Window,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    div()
        .size_full()
        .min_h_0()
        .flex()
        .flex_col()
        .px(px(20.))
        .pt(px(14.))
        .child(widgets::page_header(
            palette,
            "TOKENS",
            "令牌",
            Some(app.vault.tokens.len()),
            "Token 使用当前 Windows 用户的 DPAPI 加密保存在本机",
            div(),
        ))
        .child(
            div().flex_1().min_h_0().overflow_y_scrollbar().child(
                div()
                    .w_full()
                    .max_w(px(880.))
                    .mx_auto()
                    .pt(px(16.))
                    .pb(px(24.))
                    .flex()
                    .flex_col()
                    .gap(px(22.))
                    .child(teenage_add_panel(app, palette, window, cx))
                    .child(teenage_list_panel(app, palette, cx))
                    .child(
                        div()
                            .flex()
                            .items_start()
                            .gap(px(6.))
                            .text_size(theme::font(12.))
                            .font_weight(FontWeight::LIGHT)
                            .line_height(relative(1.55))
                            .text_color(palette.ink3)
                            .child("((03))")
                            .child(
                                div().min_w(px(0.)).flex_1().child(
                                    "token 仅以密文保存在 %APPDATA%\\github-fork-sync\\tokens.dat，所有请求只发送给 api.github.com。",
                                ),
                            ),
                    ),
            ),
        )
        .into_any_element()
}

fn teenage_field_label(palette: &Palette, text: &'static str) -> Div {
    div()
        .text_size(theme::font(11.))
        .font_weight(FontWeight::LIGHT)
        .line_height(relative(1.2))
        .text_color(palette.ink3)
        .child(text)
}

fn teenage_add_panel(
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
        .gap(px(8.))
        .when(editing, |this| {
            this.child(
                widgets::button("cancel-token-edit", palette, widgets::Tone::Secondary)
                    .child("取消")
                    .on_click(
                        cx.listener(|this, _, window, cx| this.cancel_edit_token(window, cx)),
                    ),
            )
        })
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
                widgets::Tone::Primary,
                false,
            )
            .on_click(cx.listener(|this, _, window, cx| this.save_token(window, cx))),
            "save-token",
        ));
    palette
        .card(
            div()
                .flex()
                .flex_col()
                .overflow_hidden()
                .when(editing, |this| this.border_color(palette.ink)),
        )
        .child(
            div()
                .px(px(14.))
                .py(px(10.))
                .border_b_1()
                .border_color(palette.hairline)
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .flex()
                        .items_baseline()
                        .gap(px(6.))
                        .child(
                            div()
                                .text_size(theme::font(10.5))
                                .font_weight(FontWeight::LIGHT)
                                .text_color(palette.ink3)
                                .child("((01))"),
                        )
                        .child(
                            div()
                                .font_family(theme::display())
                                .text_size(theme::font(16.))
                                .font_weight(FontWeight::LIGHT)
                                .text_color(palette.ink)
                                .child(if editing { "edit token" } else { "add token" }),
                        ),
                )
                .child(
                    div()
                        .text_size(theme::font(11.))
                        .font_weight(FontWeight::LIGHT)
                        .text_color(palette.ink3)
                        .child("DPAPI 本机加密"),
                ),
        )
        .child(
            div()
                .px(px(14.))
                .py(px(14.))
                .flex()
                .flex_col()
                .gap(px(12.))
                .child(
                    div()
                        .flex()
                        .items_start()
                        .gap(px(12.))
                        .child(
                            div()
                                .w(px(240.))
                                .flex_shrink_0()
                                .flex()
                                .flex_col()
                                .gap(px(5.))
                                .child(teenage_field_label(palette, "名称"))
                                .child(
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
                                .min_w(px(0.))
                                .flex()
                                .flex_col()
                                .gap(px(5.))
                                .child(teenage_field_label(palette, "token"))
                                .child(
                                    widgets::input_face(
                                        "token-value-field",
                                        palette,
                                        token_focused,
                                        !token_empty,
                                        token_empty.then_some(("token（ghp_…）", px(10.), px(34.))),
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
                        .gap(px(12.))
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(0.))
                                .text_size(theme::font(12.))
                                .font_weight(FontWeight::LIGHT)
                                .line_height(relative(1.45))
                                .text_color(palette.ink3)
                                .child(
                                    "建议使用仅授予 repo、workflow 权限的 fine-grained 或 classic token。",
                                ),
                        )
                        .child(actions),
                ),
        )
        .into_any_element()
}

fn teenage_list_panel(
    app: &ForkSyncApp,
    palette: &Palette,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let count = app.vault.tokens.len();
    let body = if count == 0 {
        div()
            .h(px(210.))
            .w_full()
            .child(widgets::empty_state(
                palette,
                IconName::KeyRound,
                "还没有保存任何 Token",
                "在上方添加一个 Token，开始加载与同步仓库。",
                None,
            ))
            .into_any_element()
    } else {
        div()
            .flex()
            .flex_col()
            .children(app.vault.tokens.iter().enumerate().map(|(index, token)| {
                teenage_token_row(app, palette, token, index + 1 == count, cx)
            }))
            .into_any_element()
    };
    div()
        .flex()
        .flex_col()
        .gap(px(8.))
        .child(
            div()
                .flex()
                .items_baseline()
                .gap(px(6.))
                .child(
                    div()
                        .text_size(theme::font(10.5))
                        .font_weight(FontWeight::LIGHT)
                        .text_color(palette.ink3)
                        .child("((02))"),
                )
                .child(
                    div()
                        .text_size(theme::font(12.5))
                        .font_weight(FontWeight::LIGHT)
                        .text_color(palette.ink2)
                        .child("saved tokens"),
                )
                .child(div().flex_1())
                .child(
                    div()
                        .text_size(theme::font(11.))
                        .font_weight(FontWeight::LIGHT)
                        .text_color(palette.ink3)
                        .child(count.to_string()),
                ),
        )
        .child(
            palette
                .card(div().flex().flex_col().overflow_hidden())
                .child(body),
        )
        .into_any_element()
}

fn teenage_token_row(
    app: &ForkSyncApp,
    palette: &Palette,
    token: &gfs_vault::TokenEntry,
    last: bool,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let Some(teenage) = palette.teenage else {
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
        .px(px(12.))
        .h(px(54.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(10.))
        .when(!last, |this| {
            this.border_b_1().border_color(palette.hairline)
        })
        .when(active, |this| {
            this.bg(teenage.body).child(
                div()
                    .absolute()
                    .left(px(8.))
                    .top(px(24.))
                    .size(px(6.))
                    .rounded_full()
                    .bg(teenage.orange),
            )
        })
        .when(!active, |this| {
            this.hover(move |style| style.bg(palette.hover))
        })
        .child(widgets::row_icon(
            palette,
            IconName::KeyRound,
            28.,
            palette.ink2,
        ))
        .child(
            div()
                .w(px(150.))
                .flex_shrink_0()
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .text_size(theme::font(14.))
                .font_weight(FontWeight::LIGHT)
                .text_color(palette.ink)
                .child(token.name.clone()),
        )
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .text_size(theme::font(12.5))
                .font_weight(FontWeight::LIGHT)
                .text_color(if revealed { palette.ink2 } else { palette.ink3 })
                .child(shown),
        )
        .when(active, |this| {
            this.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(5.))
                    .text_size(theme::font(11.5))
                    .font_weight(FontWeight::LIGHT)
                    .text_color(palette.ink2)
                    .child(widgets::dot(teenage.orange, 5.))
                    .child("current"),
            )
        })
        .when(!active, |this| {
            this.child(
                widgets::button(
                    SharedString::from(format!("use-{id}")),
                    palette,
                    widgets::Tone::Secondary,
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
                .tooltip(widgets::text_tooltip(if revealed {
                    "隐藏 Token"
                } else {
                    "显示 Token"
                }))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.toggle_revealed_token(&id_reveal, cx);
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

/// Framework 令牌页：工程纸底 + 20px 页边距，880px 居中列：01 输入槽面板、已保存列表
/// （当前令牌为全屏唯一橙色陈述：orange-wash 行 + 2pt 橙线 + 橙模块 + 橙字「当前」）、底部说明。
fn framework_page(
    app: &ForkSyncApp,
    palette: &Palette,
    window: &Window,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    div()
        .size_full()
        .min_h_0()
        .flex()
        .flex_col()
        .child(
            div()
                .flex_shrink_0()
                .px(px(20.))
                .pt(px(14.))
                .child(widgets::page_header(
                    palette,
                    "TOKENS",
                    "令牌",
                    Some(app.vault.tokens.len()),
                    "Token 使用当前 Windows 用户的 DPAPI 加密保存在本机",
                    div(),
                )),
        )
        .child(
            div()
                .flex_1()
                .min_h_0()
                .overflow_y_scrollbar()
                .child(
                    div()
                        .w_full()
                        .max_w(px(880.))
                        .mx_auto()
                        .px(px(20.))
                        .pt(px(12.))
                        .pb(px(24.))
                        .flex()
                        .flex_col()
                        .gap(px(24.))
                        .child(framework_add_panel(app, palette, window, cx))
                        .child(framework_list_panel(app, palette, cx))
                        .child(
                            div()
                                .flex()
                                .items_start()
                                .gap(px(8.))
                                .px(px(2.))
                                .text_size(theme::font(12.))
                                .line_height(relative(1.55))
                                .text_color(palette.ink3)
                                .child(
                                    Icon::new(IconName::Info)
                                        .size(px(14.))
                                        .flex_shrink_0()
                                        .text_color(palette.ink3),
                                )
                                .child(
                                    "Token 仅以密文保存在 %APPDATA%\\github-fork-sync\\tokens.dat，所有请求只发送给 api.github.com。",
                                ),
                        ),
                ),
        )
        .into_any_element()
}

fn framework_field_label(palette: &Palette, text: &'static str) -> Div {
    div()
        .text_size(theme::font(11.5))
        .text_color(palette.ink2)
        .child(text)
}

/// 「新增 / 编辑 Token」输入槽面板：顶栏 01 槽位代号 + 标题 + 等宽 `INPUT SLOT`，
/// 下方名称 240px + Token 自适应输入槽（well 底、line 描边、聚焦 ink 描边）与胶囊操作。
fn framework_add_panel(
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
        .gap(px(8.))
        .when(editing, |this| {
            this.child(
                widgets::button("cancel-token-edit", palette, widgets::Tone::Secondary)
                    .child("取消")
                    .on_click(
                        cx.listener(|this, _, window, cx| this.cancel_edit_token(window, cx)),
                    ),
            )
        })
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
                widgets::Tone::Primary,
                false,
            )
            .on_click(cx.listener(|this, _, window, cx| this.save_token(window, cx))),
            "save-token",
        ));
    palette
        .card(
            div()
                .flex()
                .flex_col()
                .overflow_hidden()
                .when(editing, |this| this.border_color(palette.ink)),
        )
        .child(
            div()
                .px(px(16.))
                .py(px(10.))
                .border_b_1()
                .border_color(palette.hairline)
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .child(
                            div()
                                .h(px(20.))
                                .px(px(6.))
                                .flex()
                                .items_center()
                                .rounded(px(palette.shape.chip_radius))
                                .border_1()
                                .border_color(palette.hairline_strong)
                                .bg(palette.surface2)
                                .font_family(theme::mono())
                                .text_size(theme::font(9.5))
                                .line_height(relative(1.))
                                .text_color(palette.ink2)
                                .child("01"),
                        )
                        .child(
                            div()
                                .font_family(theme::display())
                                .text_size(theme::font(15.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(palette.ink)
                                .child(if editing { "编辑 Token" } else { "添加 Token" }),
                        ),
                )
                .child(
                    div()
                        .font_family(theme::mono())
                        .text_size(theme::font(9.5))
                        .text_color(palette.ink3)
                        .child(if editing { "EDIT SLOT" } else { "INPUT SLOT" }),
                ),
        )
        .child(
            div()
                .px(px(16.))
                .py(px(14.))
                .flex()
                .flex_col()
                .gap(px(12.))
                .child(
                    div()
                        .flex()
                        .items_start()
                        .gap(px(12.))
                        .child(
                            div()
                                .w(px(240.))
                                .flex_shrink_0()
                                .flex()
                                .flex_col()
                                .gap(px(5.))
                                .child(framework_field_label(palette, "名称"))
                                .child(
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
                                .min_w(px(0.))
                                .flex()
                                .flex_col()
                                .gap(px(5.))
                                .child(framework_field_label(palette, "Token"))
                                .child(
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
                        .gap(px(12.))
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(0.))
                                .text_size(theme::font(12.))
                                .line_height(relative(1.45))
                                .text_color(palette.ink3)
                                .child(
                                    "建议使用仅授予 repo、workflow 权限的 fine-grained 或 classic token。",
                                ),
                        )
                        .child(actions),
                ),
        )
        .into_any_element()
}

/// 「已保存的 Token」列表：分组标注 + 序号，sheet 面板内 48px 行、0.5pt 横线分隔。
fn framework_list_panel(
    app: &ForkSyncApp,
    palette: &Palette,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let count = app.vault.tokens.len();
    let body = if count == 0 {
        div()
            .h(px(190.))
            .w_full()
            .child(widgets::empty_state(
                palette,
                IconName::KeyRound,
                "还没有保存任何 Token",
                "在上方添加一个 Token，开始加载与同步仓库。",
                None,
            ))
            .into_any_element()
    } else {
        div()
            .flex()
            .flex_col()
            .children(app.vault.tokens.iter().enumerate().map(|(index, token)| {
                framework_token_row(app, palette, token, index + 1 == count, cx)
            }))
            .into_any_element()
    };
    div()
        .flex()
        .flex_col()
        .gap(px(8.))
        .child(
            div()
                .flex()
                .items_baseline()
                .justify_between()
                .px(px(2.))
                .child(
                    div()
                        .text_size(theme::font(11.5))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(palette.ink3)
                        .child("已保存的 Token"),
                )
                .child(
                    div()
                        .font_family(theme::mono())
                        .text_size(theme::font(10.))
                        .text_color(palette.ink3)
                        .child(format!("{count:02}")),
                ),
        )
        .child(
            palette
                .card(div().flex().flex_col().overflow_hidden())
                .child(body),
        )
        .into_any_element()
}

fn framework_token_row(
    app: &ForkSyncApp,
    palette: &Palette,
    token: &gfs_vault::TokenEntry,
    last: bool,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let framework = palette.framework.expect("framework token row");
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
        .px(px(12.))
        .h(px(48.))
        .flex_shrink_0()
        .when(!last, |this| {
            this.border_b_1().border_color(palette.hairline)
        })
        .flex()
        .items_center()
        .gap(px(10.))
        .when(active, |this| {
            this.bg(framework.orange_wash).child(
                div()
                    .absolute()
                    .left(px(0.))
                    .top(px(0.))
                    .bottom(px(0.))
                    .w(px(2.))
                    .bg(framework.orange),
            )
        })
        .when(!active, |this| {
            this.hover(move |style| style.bg(palette.hover))
        })
        .child(
            div()
                .size(px(26.))
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(palette.shape.row_icon_radius))
                .border_1()
                .border_color(if active {
                    framework.orange
                } else {
                    palette.hairline_strong
                })
                .bg(if active {
                    framework.orange
                } else {
                    palette.surface1
                })
                .child(
                    Icon::new(IconName::KeyRound)
                        .size(px(13.))
                        .text_color(if active {
                            palette.on_accent
                        } else {
                            palette.ink2
                        }),
                ),
        )
        .child(
            div()
                .w(px(150.))
                .flex_shrink_0()
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .text_size(theme::font(14.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(palette.ink)
                .child(token.name.clone()),
        )
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .font_family(theme::mono())
                .text_size(theme::font(11.))
                .text_color(if revealed { palette.ink2 } else { palette.ink3 })
                .child(shown),
        )
        .when(active, |this| {
            this.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(5.))
                    .flex_shrink_0()
                    .child(widgets::dot(framework.orange, 6.))
                    .child(
                        div()
                            .text_size(theme::font(11.))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(framework.orange_ink)
                            .child("当前"),
                    ),
            )
        })
        .when(!active, |this| {
            this.child(
                widgets::button(
                    SharedString::from(format!("use-{id}")),
                    palette,
                    widgets::Tone::Secondary,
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
                .tooltip(widgets::text_tooltip(if revealed {
                    "隐藏 Token"
                } else {
                    "显示 Token"
                }))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.toggle_revealed_token(&id_reveal, cx);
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

/// Figma 令牌页：白页头（TOKENS 眉题 + 34px Light 标题）→ 铺满点阵画布，
/// 居中 844px 堆栈：「新增/编辑 Token」画框、「已保存的 Token（n）」画框与本地加密评论卡。
fn figma_page(
    app: &ForkSyncApp,
    palette: &Palette,
    window: &Window,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    div()
        .size_full()
        .min_h_0()
        .flex()
        .flex_col()
        .child(
            div()
                .flex_shrink_0()
                .px(px(theme::PAGE_PADDING))
                .pt(px(14.))
                .child(widgets::page_header(
                    palette,
                    "TOKENS",
                    "令牌",
                    None,
                    "Token 使用当前 Windows 用户的 DPAPI 加密保存在本机",
                    div(),
                )),
        )
        .child(
            div()
                .relative()
                .flex_1()
                .min_h_0()
                .mt(px(14.))
                .bg(palette.surface2)
                .child(widgets::figma_dots(palette))
                .child(
                    div().relative().size_full().overflow_y_scrollbar().child(
                        div()
                            .w_full()
                            .max_w(px(844.))
                            .mx_auto()
                            .px(px(theme::PAGE_PADDING))
                            .pt(px(16.))
                            .pb(px(24.))
                            .flex()
                            .flex_col()
                            .gap(px(24.))
                            .child(figma_add_frame(app, palette, window, cx))
                            .child(figma_list_frame(app, palette, cx))
                            .child(figma_comment_card(palette)),
                    ),
                ),
        )
        .into_any_element()
}

fn figma_field_label(palette: &Palette, text: &'static str) -> Div {
    div()
        .text_size(theme::font(11.5))
        .text_color(palette.ink2)
        .child(text)
}

/// 「新增/编辑 Token」画框：名称 240px + Token 自适应输入框（`board` 底、圆角 5、
/// 聚焦蓝色描边）+ 字段式「保存 Token」。
fn figma_add_frame(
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
        .gap(px(8.))
        .when(editing, |this| {
            this.child(
                widgets::button("cancel-token-edit", palette, widgets::Tone::Secondary)
                    .child("取消")
                    .on_click(
                        cx.listener(|this, _, window, cx| this.cancel_edit_token(window, cx)),
                    ),
            )
        })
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
                widgets::Tone::Primary,
                false,
            )
            .on_click(cx.listener(|this, _, window, cx| this.save_token(window, cx))),
            "save-token",
        ));
    let body = div()
        .px(px(20.))
        .py(px(16.))
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(
            div()
                .flex()
                .items_start()
                .gap(px(12.))
                .child(
                    div()
                        .w(px(240.))
                        .flex_shrink_0()
                        .flex()
                        .flex_col()
                        .gap(px(5.))
                        .child(figma_field_label(palette, "名称"))
                        .child(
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
                        .gap(px(5.))
                        .child(figma_field_label(palette, "Token"))
                        .child(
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
                .gap(px(12.))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .text_size(theme::font(11.5))
                        .line_height(relative(1.45))
                        .text_color(palette.ink3)
                        .child(
                            "建议使用仅授予 repo、workflow 权限的 fine-grained 或 classic token。",
                        ),
                )
                .child(actions),
        );
    widgets::figma_frame(
        palette,
        if editing {
            "编辑 Token"
        } else {
            "新增 Token"
        },
        body,
    )
}

/// 「已保存的 Token（n）」画框：48px 行、当前行 `select-tint` 底 + 蓝底黑字「当前」徽章。
fn figma_list_frame(
    app: &ForkSyncApp,
    palette: &Palette,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let label = format!("已保存的 Token（{}）", app.vault.tokens.len());
    let body = if app.vault.tokens.is_empty() {
        div()
            .py(px(24.))
            .w_full()
            .text_center()
            .text_size(theme::font(12.5))
            .text_color(palette.ink3)
            .child("还没有保存任何 Token。")
            .into_any_element()
    } else {
        div()
            .flex()
            .flex_col()
            .children(
                app.vault
                    .tokens
                    .iter()
                    .map(|token| figma_token_row(app, palette, token, cx)),
            )
            .into_any_element()
    };
    widgets::figma_frame(palette, &label, div().p(px(8.)).child(body))
}

fn figma_token_row(
    app: &ForkSyncApp,
    palette: &Palette,
    token: &gfs_vault::TokenEntry,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let figma = palette.figma.expect("figma token row");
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
        .px(px(8.))
        .h(px(48.))
        .flex_shrink_0()
        .rounded(px(6.))
        .flex()
        .items_center()
        .gap(px(10.))
        .when(active, |this| this.bg(figma.select_tint))
        .when(!active, |this| {
            this.hover(move |style| style.bg(palette.hover))
        })
        .child(widgets::tile_icon(palette, 0, IconName::KeyRound, 28.))
        .child(
            div()
                .w(px(150.))
                .flex_shrink_0()
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .text_size(theme::font(13.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(palette.ink)
                .child(token.name.clone()),
        )
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .font_family(theme::mono())
                .text_size(theme::font(11.))
                .text_color(if revealed { palette.ink2 } else { palette.ink3 })
                .child(shown),
        )
        .when(active, |this| {
            this.child(
                div()
                    .h(px(18.))
                    .px(px(6.))
                    .flex()
                    .items_center()
                    .flex_shrink_0()
                    .rounded(px(3.))
                    .bg(palette.accent)
                    .text_size(theme::font(11.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(palette.on_accent)
                    .child("当前"),
            )
        })
        .when(!active, |this| {
            this.child(
                widgets::button(
                    SharedString::from(format!("use-{id}")),
                    palette,
                    widgets::Tone::Secondary,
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
                .tooltip(widgets::text_tooltip(if revealed {
                    "隐藏 Token"
                } else {
                    "显示 Token"
                }))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.toggle_revealed_token(&id_reveal, cx);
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

/// 评论卡：白色画框 + 左下直角的评论图钉（靛蓝头像）+ 作者名 + 等宽副标 + 正文。
fn figma_comment_card(palette: &Palette) -> AnyElement {
    let figma = palette.figma.expect("figma comment card");
    let indigo = figma.tile(5);
    div()
        .flex()
        .items_start()
        .gap(px(12.))
        .px(px(14.))
        .py(px(12.))
        .rounded(px(figma.frame_radius))
        .bg(palette.canvas)
        .shadow(figma.frame_shadow())
        .child(
            div()
                .size(px(28.))
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(9.))
                .border_1()
                .border_color(palette.hairline)
                .bg(palette.canvas)
                .child(
                    div()
                        .size(px(18.))
                        .rounded_full()
                        .flex()
                        .items_center()
                        .justify_center()
                        .bg(indigo.1)
                        .child(
                            Icon::new(IconName::KeyRound)
                                .size(px(11.))
                                .text_color(palette.on_accent),
                        ),
                ),
        )
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .child(
                    div()
                        .flex()
                        .items_baseline()
                        .gap(px(6.))
                        .child(
                            div()
                                .text_size(theme::font(13.))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(palette.ink)
                                .child("本地加密"),
                        )
                        .child(
                            div()
                                .font_family(theme::mono())
                                .text_size(theme::font(11.))
                                .text_color(palette.ink3)
                                .child("DPAPI · tokens.dat"),
                        ),
                )
                .child(
                    div()
                        .mt(px(2.))
                        .text_size(theme::font(12.))
                        .line_height(relative(1.5))
                        .text_color(palette.ink2)
                        .child(
                            "Token 仅以密文保存在 %APPDATA%\\github-fork-sync\\tokens.dat，所有请求只发送给 api.github.com。",
                        ),
                ),
        )
        .into_any_element()
}
