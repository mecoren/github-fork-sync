use gpui_kit::assets::IconName;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::{Icon, input::Input};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use gfs_model::format;

use crate::{
    app::ForkSyncApp,
    theme::{self, Palette},
    ui::{ikea, widgets},
};

pub fn render(app: &ForkSyncApp, window: &mut Window, cx: &mut Context<ForkSyncApp>) -> AnyElement {
    let palette = Palette::current(cx);
    if palette.amie.is_some() {
        return crate::ui::amie_pages::tokens_page(app, &palette, window, cx);
    }
    if palette.playdate.is_some() {
        return playdate_page(app, &palette, window, cx);
    }
    if palette.remarkable.is_some() {
        return remarkable_tokens_page(app, &palette, window, cx);
    }
    if palette.ikea.is_some() {
        return ikea_page(app, &palette, window, cx);
    }
    if palette.monzo.is_some() {
        return monzo_page(app, &palette, window, cx);
    }
    if palette.procreate.is_some() {
        return crate::ui::procreate_pages::tokens_page(app, &palette, window, cx);
    }
    if palette.tailscale.is_some() {
        return crate::ui::tailscale_pages::tokens_page(app, &palette, window, cx);
    }
    if palette.playstation.is_some() {
        return crate::ui::playstation_pages::tokens_page(app, &palette, window, cx);
    }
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
fn ikea_page(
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
                .px(px(ikea::MARGIN))
                .pt(px(14.))
                .child(widgets::page_header(
                    palette,
                    "TOKENS · 凭据",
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
                    .max_w(px(ikea::COLUMN))
                    .mx_auto()
                    .px(px(ikea::MARGIN))
                    .pt(px(4.))
                    .pb(px(28.))
                    .flex()
                    .flex_col()
                    .gap(px(20.))
                    .child(ikea_add_panel(app, palette, window, cx))
                    .child(ikea_list_panel(app, palette, cx))
                    .child(
                        div()
                            .text_size(theme::font(12.))
                            .line_height(relative(1.55))
                            .text_color(palette.ink2)
                            .child("Token 仅以密文保存在 %APPDATA%\\github-fork-sync\\tokens.dat，所有请求只发送给 api.github.com。"),
                    ),
            ),
        )
        .into_any_element()
}

/// IKEA 说明书式新增 / 编辑 Token 面板：1.5pt 墨框 + 共用 1px 墨线分隔的格子，
/// 左上角 Verdana Bold 大号步骤号「1」当无字插图旁注。
fn ikea_add_panel(
    app: &ForkSyncApp,
    palette: &Palette,
    window: &Window,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let Some(ikea) = palette.ikea else {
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
    let frame = ikea::frame(
        palette,
        div()
            .flex()
            .flex_col()
            .child(
                div()
                    .px(px(16.))
                    .py(px(10.))
                    .flex()
                    .items_center()
                    .gap(px(14.))
                    .child(
                        div()
                            .font_family(ikea::numeric())
                            .text_size(theme::font(40.))
                            .font_weight(FontWeight::BOLD)
                            .line_height(relative(0.9))
                            .text_color(palette.ink)
                            .child(if editing { "2" } else { "1" }),
                    )
                    .child(
                        div()
                            .min_w(px(0.))
                            .flex_1()
                            .flex()
                            .flex_col()
                            .gap(px(1.))
                            .child(
                                div()
                                    .text_size(theme::font(17.))
                                    .font_weight(FontWeight::BOLD)
                                    .line_height(relative(1.25))
                                    .text_color(palette.ink)
                                    .child(if editing {
                                        "编辑 Token"
                                    } else {
                                        "新增 Token"
                                    }),
                            )
                            .child(
                                div()
                                    .text_size(theme::font(12.))
                                    .text_color(palette.ink2)
                                    .child("粘贴 GitHub Personal Access Token，保存后只留在本机。"),
                            ),
                    )
                    .child(ikea::sku_text(palette, "DPAPI · 本机加密")),
            )
            .child(div().h(px(1.)).bg(ikea.ink))
            .child(
                div()
                    .px(px(16.))
                    .py(px(14.))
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
                            .child(ikea_field_label(palette, "名称"))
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
                            .child(ikea_field_label(palette, "Token"))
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
            .child(div().h(px(1.)).bg(ikea.ink))
            .child(
                div()
                    .px(px(16.))
                    .py(px(10.))
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .text_size(theme::font(12.))
                            .line_height(relative(1.5))
                            .text_color(palette.ink2)
                            .child("建议使用仅授予 repo、workflow 权限的 fine-grained 或 classic token。"),
                    )
                    .child(actions),
            ),
    );
    div()
        .flex()
        .flex_col()
        .gap(px(6.))
        .child(ikea::eyebrow(palette, "凭据 · CREDENTIAL"))
        .child(frame)
        .into_any_element()
}

fn ikea_field_label(palette: &Palette, text: &'static str) -> Div {
    div()
        .text_size(theme::font(11.5))
        .font_weight(FontWeight::BOLD)
        .line_height(relative(1.3))
        .text_color(palette.ink2)
        .child(text)
}

/// IKEA 购物清单便签：顶部「清单」+ 日期，条目写在浅蓝横线（背景绘制，56px 行距）上，
/// 前面是小圆点而不是勾选框；小铅笔斜放在纸的右下；清单撑满剩余高度。
fn ikea_list_panel(
    app: &ForkSyncApp,
    palette: &Palette,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let count = app.vault.tokens.len();
    let rows: AnyElement = if count == 0 {
        div()
            .h(px(150.))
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
                    .map(|(index, token)| ikea_token_row(app, palette, token, index + 1, cx)),
            )
            .into_any_element()
    };
    div()
        .flex()
        .flex_col()
        .gap(px(6.))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(ikea::eyebrow(palette, "已保存 · SAVED"))
                .child(
                    div()
                        .text_size(theme::font(12.))
                        .text_color(palette.ink2)
                        .child(format!("{count} 项")),
                ),
        )
        .child(ikea::frame(
            palette,
            div()
                .relative()
                .flex()
                .flex_col()
                .child(ikea::ruled_lines(palette))
                .child(
                    div()
                        .relative()
                        .h(px(56.))
                        .px(px(16.))
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .text_size(theme::font(18.))
                                .font_weight(FontWeight::BOLD)
                                .text_color(palette.ink)
                                .child("清单"),
                        )
                        .child(
                            div()
                                .text_size(theme::font(12.))
                                .text_color(palette.ink2)
                                .child(ikea::today()),
                        ),
                )
                .child(rows)
                .child(
                    div().relative().h(px(78.)).w_full().child(
                        div()
                            .absolute()
                            .right(px(18.))
                            .bottom(px(8.))
                            .child(ikea::pencil(palette, 150., 54.)),
                    ),
                ),
        ))
        .into_any_element()
}

fn ikea_token_row(
    app: &ForkSyncApp,
    palette: &Palette,
    token: &gfs_vault::TokenEntry,
    number: usize,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let Some(ikea) = palette.ikea else {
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
        .h(px(56.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(10.))
        .px(px(16.))
        .pr(px(8.))
        .when(active, |this| {
            this.child(
                div()
                    .absolute()
                    .left(px(0.))
                    .top(px(10.))
                    .bottom(px(10.))
                    .w(px(3.))
                    .bg(ikea.blue),
            )
        })
        .child(
            div()
                .size(px(6.))
                .flex_shrink_0()
                .rounded_full()
                .bg(if active { ikea.blue } else { palette.ink }),
        )
        .child(
            div()
                .w(px(20.))
                .flex_shrink_0()
                .font_family(ikea::numeric())
                .text_size(theme::font(11.))
                .font_weight(FontWeight::BOLD)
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
                    FontWeight::BOLD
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
                .text_size(theme::font(12.))
                .text_color(palette.ink3)
                .child(shown),
        )
        .when(active, |this| {
            this.child(
                div()
                    .flex_shrink_0()
                    .px(px(8.))
                    .h(px(22.))
                    .flex()
                    .items_center()
                    .rounded(px(999.))
                    .bg(ikea.blue)
                    .text_size(theme::font(10.5))
                    .font_weight(FontWeight::BOLD)
                    .text_color(palette.on_action)
                    .child("当前"),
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

/// Monzo 令牌页（§5 ask + §7.7 / §8.2 / §8.3 / §9）：
/// 顶部两行大标题（末行珊瑚色）+ slate 副标；上方两枚定高 136 淡彩罐 + 下方定高 96 通栏罐；
/// 中段白色 LedgerGroup 令牌账本（正圆头像 + 非等宽掩码 + 海军蓝 8%「当前」胶囊）；
/// 底部钉在状态栏上方的输入胶囊组 + 珊瑚圆形发送键，背后是 canvas 渐隐托底。
fn monzo_page(
    app: &ForkSyncApp,
    palette: &Palette,
    window: &Window,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    use crate::ui::monzo;

    let monzo = palette.monzo.expect("monzo palette");
    let count = app.vault.tokens.len();
    let active_name = app
        .active_token_name()
        .map(|name| name.to_owned())
        .unwrap_or_else(|| "尚未选择".to_owned());

    let header = div()
        .w_full()
        .max_w(px(monzo::COLUMN))
        .mx_auto()
        .flex()
        .items_end()
        .justify_between()
        .pb(px(14.))
        .font_family(monzo::sans())
        .child(
            div()
                .flex()
                .flex_col()
                .child(
                    div()
                        .text_size(theme::font(12.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(palette.ink2)
                        .child(format!("{} · 凭据账本", monzo::today())),
                )
                .child(
                    div()
                        .mt(px(4.))
                        .flex()
                        .flex_col()
                        .font_family(monzo::display())
                        .text_size(theme::font(30.))
                        .font_weight(FontWeight::BOLD)
                        .line_height(relative(1.15))
                        .child(div().text_color(palette.ink).child("Token 与凭据"))
                        .child(
                            div()
                                .text_color(monzo.coral_ink)
                                .child(format!("{count} 个已保管")),
                        ),
                )
                .child(
                    div()
                        .mt(px(6.))
                        .text_size(theme::font(13.))
                        .text_color(palette.ink2)
                        .child("DPAPI 加密保存在本机，同一时间只有一枚 Token 生效。"),
                ),
        )
        .child(
            div()
                .mb(px(4.))
                .h(px(28.))
                .px(px(12.))
                .flex()
                .items_center()
                .gap(px(6.))
                .rounded(px(999.))
                .bg(monzo.glass_pill)
                .text_size(theme::font(12.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(palette.components.nav_selected_fg)
                .child(
                    Icon::new(IconName::ShieldCheck)
                        .size(px(14.))
                        .text_color(palette.components.nav_selected_fg),
                )
                .child("本机加密"),
        );

    // 三枚 Pots 建议卡：上两方块 136、下通栏 96，点击聚焦对应输入框（真实可用）。
    let pot_current = div()
        .id("monzo-pot-current")
        .flex_1()
        .min_w_0()
        .cursor_pointer()
        .on_click(cx.listener(|this, _, window, cx| {
            this.token_name_input
                .update(cx, |state, cx| state.focus(window, cx));
        }))
        .child(monzo::pot(
            palette,
            monzo.pot_peach,
            IconName::KeyRound,
            "当前凭据",
            format!("生效中：{active_name}"),
            136.,
            false,
        ));
    let pot_count = div().flex_1().min_w_0().child(monzo::pot(
        palette,
        monzo.pot_mint,
        IconName::ShieldCheck,
        format!("{count} 枚已保存"),
        "点击可查看或切换生效凭据",
        136.,
        false,
    ));
    let pot_new = div()
        .id("monzo-pot-new")
        .w_full()
        .cursor_pointer()
        .on_click(cx.listener(|this, _, window, cx| {
            this.token_value_input
                .update(cx, |state, cx| state.focus(window, cx));
        }))
        .child(monzo::pot(
            palette,
            monzo.pot_lilac,
            IconName::Plus,
            "新增一枚 Token",
            "在下方填入名称与 Token 值，点右侧珊瑚圆键保存",
            96.,
            true,
        ));

    let token_rows = app
        .vault
        .tokens
        .iter()
        .map(|token| monzo_token_row(app, palette, token, cx))
        .collect::<Vec<_>>();
    let group_header = div()
        .flex()
        .items_center()
        .justify_between()
        .px(px(4.))
        .pb(px(8.))
        .font_family(monzo::sans())
        .text_size(theme::font(13.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(palette.ink2)
        .child(format!("已保存 · {count} 枚 Token"))
        .child(format!("当前：{active_name}"));
    let token_card = palette
        .card(div().w_full().px(px(8.)).py(px(6.)).flex().flex_col())
        .when(count == 0, |this| {
            this.child(div().h(px(176.)).w_full().child(widgets::empty_state(
                palette,
                IconName::KeyRound,
                "还没有保存任何 Token",
                "在下方输入名称与 Token，点击右侧珊瑚圆键保存。",
                None,
            )))
        })
        .children(token_rows);
    let ledger_group = div()
        .w_full()
        .flex()
        .flex_col()
        .child(group_header)
        .child(token_card)
        .child(
            div()
                .mt(px(10.))
                .px(px(4.))
                .font_family(monzo::sans())
                .text_size(theme::font(12.))
                .line_height(relative(1.5))
                .text_color(palette.ink3)
                .child("密文保存在本机 tokens.dat，请求只发送给 api.github.com。"),
        );

    let scroll_area = div()
        .flex_1()
        .min_h_0()
        .overflow_y_scrollbar()
        .px(px(monzo::MARGIN))
        .child(
            div()
                .w_full()
                .max_w(px(monzo::COLUMN))
                .mx_auto()
                .flex()
                .flex_col()
                .gap(px(16.))
                .pb(px(4.))
                .child(
                    div()
                        .flex()
                        .w_full()
                        .gap(px(14.))
                        .child(pot_current)
                        .child(pot_count),
                )
                .child(pot_new)
                .child(ledger_group),
        );

    // 底部主行动：输入胶囊 + 珊瑚圆形发送键（§7.8 渐隐托底、§8.3 钉在底部）。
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
    let composer = div()
        .flex()
        .flex_col()
        .gap(px(8.))
        .when(editing, |this| {
            this.child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .font_family(monzo::sans())
                    .child(
                        div()
                            .text_size(theme::font(12.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(palette.ink2)
                            .child("正在编辑 Token（保存后覆盖原值）"),
                    )
                    .child(
                        widgets::button("cancel-token-edit", palette, widgets::Tone::Secondary)
                            .child("取消编辑")
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.cancel_edit_token(window, cx);
                            })),
                    ),
            )
        })
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(10.))
                .child(
                    div().w(px(196.)).flex_shrink_0().child(widgets::input_face(
                        "token-name-field",
                        palette,
                        name_focused,
                        !name_empty,
                        name_empty.then_some(("名称", px(16.), px(12.))),
                        Input::new(&app.token_name_input)
                            .appearance(false)
                            .cleanable(true)
                            .h_full()
                            .pl(px(8.))
                            .text_size(theme::font(13.))
                            .aria_label("名称"),
                    )),
                )
                .child(
                    div().flex_1().min_w_0().child(widgets::input_face(
                        "token-value-field",
                        palette,
                        token_focused,
                        !token_empty,
                        token_empty.then_some(("Token（ghp_…）", px(16.), px(66.))),
                        Input::new(&app.token_value_input)
                            .appearance(false)
                            .mask_toggle()
                            .cleanable(true)
                            .h_full()
                            .pl(px(8.))
                            .text_size(theme::font(13.))
                            .aria_label("Token"),
                    )),
                )
                .child(
                    div()
                        .id("save-token")
                        .size(px(44.))
                        .flex_shrink_0()
                        .rounded_full()
                        .bg(monzo.coral)
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .text_color(monzo.on_coral)
                        .hover(move |style| style.bg(theme::mix(monzo.coral, monzo.navy, 0.08)))
                        .active(move |style| style.bg(theme::mix(monzo.coral, monzo.navy, 0.16)))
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
                            .size(px(19.))
                            .text_color(monzo.on_coral),
                        ),
                ),
        );

    div()
        .size_full()
        .min_h_0()
        .flex()
        .flex_col()
        .font_family(monzo::sans())
        .child(
            div()
                .px(px(monzo::MARGIN))
                .pt(px(10.))
                .flex_shrink_0()
                .child(header),
        )
        .child(scroll_area)
        .child(monzo::bottom_fade(
            palette,
            div()
                .w_full()
                .max_w(px(monzo::COLUMN))
                .mx_auto()
                .child(composer),
        ))
        .into_any_element()
}

/// Monzo LedgerRow 令牌行：40 正圆图标头像（带 1pt hair 圈）+ 名称与掩码（非等宽）+
/// 右侧海军蓝 8%「当前」胶囊或「使用」胶囊 + 显示 / 编辑 / 删除图标按钮。
fn monzo_token_row(
    app: &ForkSyncApp,
    palette: &Palette,
    token: &gfs_vault::TokenEntry,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    use crate::ui::monzo;

    let monzo = palette.monzo.expect("monzo palette");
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
        .h(px(68.))
        .w_full()
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(12.))
        .px(px(10.))
        .font_family(monzo::sans())
        .child(monzo::avatar(palette, &token.name, IconName::KeyRound, 40.))
        .child(
            div()
                .relative()
                .h_full()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .justify_center()
                .gap(px(3.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .min_w_0()
                        .child(
                            div()
                                .min_w_0()
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .text_ellipsis()
                                .text_size(theme::font(15.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(palette.ink)
                                .child(token.name.clone()),
                        )
                        .when(active, |this| {
                            this.child(
                                div()
                                    .h(px(20.))
                                    .px(px(8.))
                                    .flex_shrink_0()
                                    .flex()
                                    .items_center()
                                    .rounded(px(999.))
                                    .bg(monzo.glass_pill)
                                    .text_size(theme::font(11.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(palette.components.nav_selected_fg)
                                    .child("当前"),
                            )
                        }),
                )
                .child(
                    div()
                        .min_w_0()
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .font_family(monzo::sans())
                        .text_size(theme::font(13.))
                        .text_color(palette.ink2)
                        .child(shown),
                )
                .child(
                    div()
                        .absolute()
                        .left_0()
                        .right_0()
                        .bottom_0()
                        .h(px(1.))
                        .bg(palette.hairline),
                ),
        )
        .when(!active, |this| {
            this.child(
                widgets::button(
                    SharedString::from(format!("use-{id}")),
                    palette,
                    widgets::Tone::Select,
                )
                .child("使用")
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

fn remarkable_tokens_page(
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
                .pt(px(14.))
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
                    .max_w(px(crate::ui::remarkable::COLUMN))
                    .mx_auto()
                    .px(px(24.))
                    .pt(px(6.))
                    .pb(px(28.))
                    .flex()
                    .flex_col()
                    .gap(px(26.))
                    .child(remarkable_writing_page(app, palette, window, cx))
                    .child(remarkable_token_list(app, palette, cx))
                    .child(
                        // 页脚紧跟列表，剩余空白留给页面底部 Paper（规范 §6 me / 版式）。
                        div()
                            .pt(px(2.))
                            .text_size(theme::font(12.))
                            .line_height(relative(1.6))
                            .text_color(palette.ink2)
                            .child("Token 仅以密文保存在 %APPDATA%\\github-fork-sync\\tokens.dat，所有请求只发送给 api.github.com。"),
                    ),
            ),
        )
        .into_any_element()
}

/// 书写页 Writing Page：一页横线纸，标题坐在第一条横线上，输入行无外框直接写在后续横线上
/// （聚焦时该行横线被墨笔描重）；页右下角放一枚墨色小圆发送键。
fn remarkable_writing_page(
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
    let gap = crate::ui::remarkable::RULE_GAP;
    // 每行高严格等于横线间距 30px：标题行底在 40px，其后每行底部依次在 70/100/130/160px。
    let row_h = gap;
    let line_top: f32 = 10.;

    let focus_ink = |focused: bool| {
        div()
            .absolute()
            .left(px(52.))
            .right(px(0.))
            .bottom(px(1.))
            .h(px(5.))
            .when(focused, |this| {
                this.child(crate::ui::remarkable::ink_underline(palette))
            })
            .into_any_element()
    };
    let name_line = div()
        .relative()
        .h(px(row_h))
        .flex()
        .items_center()
        .child(
            div()
                .w(px(48.))
                .flex_shrink_0()
                .text_size(theme::font(12.5))
                .text_color(palette.ink2)
                .child("名称"),
        )
        .child(
            div()
                .min_w(px(0.))
                .flex_1()
                .h_full()
                .flex()
                .items_center()
                .child(
                    Input::new(&app.token_name_input)
                        .appearance(false)
                        .cleanable(true)
                        .h_full()
                        .text_size(theme::font(13.))
                        .aria_label("名称"),
                ),
        )
        .when(name_empty, |this| {
            this.child(
                div()
                    .absolute()
                    .left(px(54.))
                    .top_0()
                    .bottom_0()
                    .flex()
                    .items_center()
                    .text_size(theme::font(12.5))
                    .text_color(palette.ink3)
                    .child("写下一个便于辨认的名称"),
            )
        })
        .child(focus_ink(name_focused));

    let token_line = div()
        .relative()
        .h(px(row_h))
        .flex()
        .items_center()
        .child(
            div()
                .w(px(48.))
                .flex_shrink_0()
                .text_size(theme::font(12.5))
                .text_color(palette.ink2)
                .child("Token"),
        )
        .child(
            div()
                .min_w(px(0.))
                .flex_1()
                .h_full()
                .flex()
                .items_center()
                .child(
                    Input::new(&app.token_value_input)
                        .appearance(false)
                        .mask_toggle()
                        .cleanable(true)
                        .h_full()
                        .text_size(theme::font(13.))
                        .aria_label("Token"),
                ),
        )
        .when(token_empty, |this| {
            this.child(
                div()
                    .absolute()
                    .left(px(54.))
                    .top_0()
                    .bottom_0()
                    .flex()
                    .items_center()
                    .text_size(theme::font(12.5))
                    .text_color(palette.ink3)
                    .child("粘贴 Token（ghp_…）"),
            )
        })
        .child(focus_ink(token_focused));

    let save_circle = crate::ui::remarkable::ink_circle_button("save-token", palette)
        .tooltip(widgets::text_tooltip(if editing {
            "保存修改"
        } else {
            "保存 Token"
        }))
        .on_click(cx.listener(|this, _, window, cx| this.save_token(window, cx)))
        .child(
            Icon::new(IconName::Check)
                .size(px(15.))
                .text_color(palette.on_action),
        );

    let inner = div()
        .px(px(20.))
        .pt(px(line_top))
        .pb(px(12.))
        .flex()
        .flex_col()
        .child(
            div()
                .h(px(row_h))
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .font_family(crate::ui::remarkable::serif_cjk())
                        .text_size(theme::font(16.))
                        .font_weight(FontWeight::NORMAL)
                        .line_height(relative(1.2))
                        .text_color(palette.ink)
                        .child(if editing {
                            "编辑 Token"
                        } else {
                            "新增 Token"
                        }),
                )
                .child(
                    div()
                        .text_size(theme::font(11.5))
                        .text_color(palette.ink3)
                        .child("DPAPI 本机加密"),
                ),
        )
        .child(name_line)
        .child(token_line)
        .child(
            div()
                .h(px(row_h))
                .flex()
                .items_center()
                .text_size(theme::font(11.5))
                .text_color(palette.ink3)
                .child("建议使用仅授予 repo、workflow 权限的 fine-grained 或 classic token。"),
        )
        .child(
            div()
                .h(px(row_h))
                .flex()
                .items_center()
                .justify_end()
                .gap(px(8.))
                .when(editing, |this| {
                    this.child(
                        widgets::button("cancel-token-edit", palette, widgets::Tone::Secondary)
                            .h(px(28.))
                            .child("取消")
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.cancel_edit_token(window, cx)
                            })),
                    )
                })
                .child(save_circle),
        );

    crate::ui::remarkable::paper_sheet(
        palette,
        crate::ui::remarkable::Template::Ruled {
            gap: row_h,
            // 30px 行内垂直居中的 13px 字基线约在行顶下 20.5px，横线画在行顶下 23px 使字坐在线上。
            start_y: line_top + 23.,
        },
        inner,
    )
    .into_any_element()
}

/// 已保存 Token 的编号纸签列表：Garamond Italic 斜体编号 + 名称 + 非等宽掩码；
/// 当前项用「当前」墨字与手绘小墨线标出，不使用彩色或胶囊。
fn remarkable_token_list(
    app: &ForkSyncApp,
    palette: &Palette,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let count = app.vault.tokens.len();
    let body: AnyElement =
        if count == 0 {
            div()
                .h(px(180.))
                .w_full()
                .child(widgets::empty_state(
                    palette,
                    IconName::KeyRound,
                    "还没有保存任何 Token",
                    "在上方横线纸上写一个名称与 Token，保存后开始加载仓库。",
                    None,
                ))
                .into_any_element()
        } else {
            div()
                .flex()
                .flex_col()
                .children(
                    app.vault.tokens.iter().enumerate().map(|(index, token)| {
                        remarkable_token_row(app, palette, token, index + 1, cx)
                    }),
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
                .items_baseline()
                .justify_between()
                .child(
                    div()
                        .text_size(theme::font(14.))
                        .text_color(palette.ink)
                        .child("已保存的 Token"),
                )
                .child(
                    div()
                        .font_family(crate::ui::remarkable::serif())
                        .text_size(theme::font(14.))
                        .text_color(palette.ink2)
                        .child(format!("{count} 项")),
                ),
        )
        .child(crate::ui::remarkable::hairline(palette))
        .child(body)
        .into_any_element()
}

fn remarkable_token_row(
    app: &ForkSyncApp,
    palette: &Palette,
    token: &gfs_vault::TokenEntry,
    number: usize,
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
        .relative()
        .px(px(4.))
        .h(px(56.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(12.))
        .border_b_1()
        .border_color(palette.hairline)
        .child(
            div()
                .w(px(26.))
                .flex_shrink_0()
                .child(crate::ui::remarkable::serif_italic(
                    16.,
                    palette.ink2,
                    format!("{number:02}"),
                )),
        )
        .child(
            div()
                .w(px(150.))
                .flex_shrink_0()
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .text_size(theme::font(14.))
                .font_weight(FontWeight::NORMAL)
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
                .font_family(theme::sans())
                .text_size(theme::font(12.5))
                .text_color(if revealed { palette.ink2 } else { palette.ink3 })
                .child(shown),
        )
        .when(active, |this| {
            this.child(
                div()
                    .w(px(32.))
                    .flex_shrink_0()
                    .flex()
                    .flex_col()
                    .items_center()
                    .child(
                        div()
                            .text_size(theme::font(12.))
                            .text_color(palette.ink)
                            .child("当前"),
                    )
                    .child(
                        div()
                            .w(px(22.))
                            .mt(px(-1.))
                            .h(px(4.))
                            .child(crate::ui::remarkable::ink_underline(palette)),
                    ),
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
/// Playdate 令牌页：机身上大号中文页名 → 一块反射屏（反白状态条 → 添加 / 编辑令牌的
/// 屏内输入行与 Ⓐ 保存键 → 抖动分隔 → 已保存令牌系统菜单列表与密文说明）→ 屏下 Ⓐ / Ⓑ 键位提示。
fn playdate_page(
    app: &ForkSyncApp,
    palette: &Palette,
    window: &Window,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let Some(pd) = palette.playdate else {
        return div().into_any_element();
    };
    let editing = app.editing_token.is_some();
    let count = app.vault.tokens.len();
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
    let field_label = |text: &'static str| {
        div()
            .text_size(theme::font(11.5))
            .font_weight(FontWeight::SEMIBOLD)
            .line_height(relative(1.2))
            .text_color(pd.pixel)
            .child(text)
    };
    let save_label = if editing {
        "保存修改"
    } else {
        "保存令牌"
    };

    let rows: Vec<AnyElement> = app
        .vault
        .tokens
        .iter()
        .enumerate()
        .map(|(index, token)| {
            let active = app.vault.active_id.as_deref() == Some(token.id.as_str());
            let revealed = app.revealed_token.as_deref() == Some(token.id.as_str());
            let shown = if revealed {
                token.value.clone()
            } else {
                format::mask_token(&token.value)
            };
            let fg = if active { pd.screen } else { pd.pixel };
            let id = token.id.clone();
            let id_edit = token.id.clone();
            let id_delete = token.id.clone();
            let id_reveal = token.id.clone();
            let mut row = div()
                .min_h(px(46.))
                .rounded(px(4.))
                .px(px(10.))
                .py(px(4.))
                .flex()
                .items_center()
                .gap(px(8.))
                .when(active, |this| this.bg(pd.pixel))
                .child(
                    div()
                        .w(px(20.))
                        .flex_shrink_0()
                        .text_size(theme::font(10.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(fg)
                        .child(format!("{:02}", index + 1)),
                )
                .child(
                    div()
                        .size(px(24.))
                        .flex_shrink_0()
                        .rounded(px(3.))
                        .border_2()
                        .border_color(fg)
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(Icon::new(IconName::KeyRound).size(px(13.)).text_color(fg)),
                )
                .child(
                    div()
                        .w(px(130.))
                        .flex_shrink_0()
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .text_size(theme::font(13.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(fg)
                        .child(token.name.clone()),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .text_size(theme::font(12.))
                        .font_weight(FontWeight::NORMAL)
                        .text_color(fg)
                        .child(shown),
                );
            if active {
                row = row.child(
                    div()
                        .flex_shrink_0()
                        .text_size(theme::font(11.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(fg)
                        .child("当前"),
                );
            } else {
                row = row.child(
                    crate::ui::playdate::screen_button(
                        SharedString::from(format!("use-{id}")),
                        pd,
                        "设为当前",
                    )
                    .on_click(cx.listener(move |this, _, _, cx| this.activate_token(&id, cx))),
                );
            }
            let button = |id: SharedString, label: &'static str| {
                if active {
                    crate::ui::playdate::screen_button_alt(id, pd, label)
                } else {
                    crate::ui::playdate::screen_button(id, pd, label)
                }
            };
            row.child(
                button(
                    SharedString::from(format!("reveal-{id_reveal}")),
                    if revealed { "隐藏" } else { "显示" },
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.toggle_revealed_token(&id_reveal, cx);
                })),
            )
            .child(
                button(SharedString::from(format!("edit-{id_edit}")), "编辑").on_click(
                    cx.listener(move |this, _, window, cx| this.edit_token(&id_edit, window, cx)),
                ),
            )
            .child(
                button(SharedString::from(format!("delete-{id_delete}")), "删除").on_click(
                    cx.listener(move |this, _, _, cx| this.open_delete_token(&id_delete, cx)),
                ),
            )
            .into_any_element()
        })
        .collect();

    let list_body: AnyElement = if count == 0 {
        div()
            .h(px(168.))
            .w_full()
            .child(widgets::empty_state(
                palette,
                IconName::KeyRound,
                "还没有保存任何令牌",
                "在上方添加一个 Token，开始加载与同步仓库。",
                None,
            ))
            .into_any_element()
    } else {
        div()
            .flex()
            .flex_col()
            .gap(px(2.))
            .children(rows)
            .into_any_element()
    };

    let screen_content = div()
        .flex()
        .flex_col()
        .child(crate::ui::playdate::inverted_bar(
            pd,
            if editing {
                "01 · 编辑令牌"
            } else {
                "01 · 添加令牌"
            },
            crate::ui::playdate::pixel_text("DPAPI", 2., pd.screen),
        ))
        .child(
            div()
                .px(px(14.))
                .pt(px(12.))
                .pb(px(12.))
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
                                .w(px(220.))
                                .flex_shrink_0()
                                .flex()
                                .flex_col()
                                .gap(px(5.))
                                .child(field_label("名称"))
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
                                .child(field_label("TOKEN"))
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
                        .gap(px(8.))
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(0.))
                                .text_size(theme::font(11.5))
                                .line_height(relative(1.45))
                                .text_color(pd.pixel)
                                .child(
                                    "建议使用仅授予 repo、workflow 权限的 fine-grained 或 classic token。",
                                ),
                        )
                        .when(editing, |this| {
                            this.child(
                                crate::ui::playdate::screen_button_outline(
                                    "cancel-token-edit",
                                    pd,
                                    "取消",
                                )
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.cancel_edit_token(window, cx)
                                })),
                            )
                        })
                        .child(
                            crate::ui::playdate::screen_button("save-token", pd, save_label)
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.save_token(window, cx)
                                })),
                        ),
                ),
        )
        .child(crate::ui::playdate::dither_rule(pd))
        .child(
            div()
                .px(px(14.))
                .pt(px(12.))
                .pb(px(12.))
                .flex()
                .flex_col()
                .gap(px(6.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .child(
                            div()
                                .text_size(theme::font(11.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(pd.pixel)
                                .child("02 · 已保存令牌"),
                        )
                        .child(div().flex_1())
                        .child(crate::ui::playdate::pixel_text(
                            count.to_string(),
                            2.,
                            pd.pixel,
                        )),
                )
                .child(list_body),
        )
        .child(crate::ui::playdate::dither_rule(pd))
        .child(
            div()
                .px(px(14.))
                .pt(px(10.))
                .pb(px(12.))
                .flex()
                .flex_col()
                .gap(px(4.))
                .child(
                    div()
                        .text_size(theme::font(11.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(pd.pixel)
                        .child("03 · 建议"),
                )
                .children(
                    [
                        "使用仅授予 repo、workflow 权限的 fine-grained 或 classic token",
                        "仅以 DPAPI 密文保存在本机 %APPDATA%\\github-fork-sync\\tokens.dat",
                        "所有请求只发送给 api.github.com",
                    ]
                    .into_iter()
                    .enumerate()
                    .map(|(index, text)| {
                        div()
                            .min_h(px(28.))
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .child(
                                div()
                                    .flex_shrink_0()
                                    .text_size(theme::font(11.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(pd.pixel)
                                    .child(format!("{:02}", index + 1)),
                            )
                            .child(
                                div()
                                    .min_w(px(0.))
                                    .text_size(theme::font(11.5))
                                    .line_height(relative(1.4))
                                    .text_color(pd.pixel)
                                    .child(text),
                            )
                    }),
                ),
        );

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
            Some(count),
            "Token 使用当前 Windows 用户的 DPAPI 加密保存在本机",
            div(),
        ))
        .child(
            div().flex_1().min_h_0().overflow_y_scrollbar().child(
                div()
                    .w_full()
                    .max_w(px(880.))
                    .mx_auto()
                    .pt(px(12.))
                    .pb(px(24.))
                    .pr(px(6.))
                    .flex()
                    .flex_col()
                    .gap(px(14.))
                    .child(crate::ui::playdate::screen(palette, screen_content))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(18.))
                            .pt(px(2.))
                            .child(crate::ui::playdate::ab_hint(palette, 'A', save_label))
                            .when(editing, |this| {
                                this.child(crate::ui::playdate::ab_hint(palette, 'B', "取消编辑"))
                            })
                            .child(div().flex_1())
                            .child(crate::ui::playdate::pixel_text("TOKEN", 2., pd.ink)),
                    ),
            ),
        )
        .into_any_element()
}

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
