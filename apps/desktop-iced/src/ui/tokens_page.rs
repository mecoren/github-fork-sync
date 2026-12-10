use iced::{Border, Element, Length, Padding, alignment};

use gfs_model::format;

use crate::{
    app::{App, InputPart, Message, TOKEN_NAME_INPUT, TOKEN_VALUE_INPUT},
    icons::Icon,
    theme::{self, Palette},
    ui::widgets::{self, Tone},
};

pub fn render<'a>(app: &'a App, palette: Palette) -> Element<'a, Message> {
    let list: Vec<Element<'a, Message>> = app
        .state
        .vault
        .tokens
        .iter()
        .map(|token| token_card(app, palette, token))
        .collect();

    let mut content = iced::widget::column![
        add_card(app, palette),
        iced::widget::container(widgets::text(
            format!("已保存的 Token（{}）", app.state.vault.tokens.len()),
            12.,
            palette.muted,
        ))
        .padding(Padding {
            top: 4.,
            right: 0.,
            bottom: 4.,
            left: 0.,
        }),
    ]
    .spacing(12.)
    .width(Length::Fill);
    for card in list {
        content = content.push(card);
    }
    if app.state.vault.tokens.is_empty() {
        content = content.push(
            iced::widget::container(
                widgets::text("还没有保存任何 Token。", 12.5, palette.faint)
                    .align_x(alignment::Horizontal::Center),
            )
            .width(Length::Fill)
            .padding(Padding {
                top: 28.,
                right: 0.,
                bottom: 28.,
                left: 0.,
            }),
        );
    }
    content = content.push(
        iced::widget::container(widgets::text(
            "Token 仅以密文保存在 %APPDATA%\\github-fork-sync\\tokens.dat，所有请求只发送给 api.github.com。",
            11.5,
            palette.muted,
        ))
        .width(Length::Fill)
        .padding(12.)
        .style(move |_| iced::widget::container::Style {
            background: Some(palette.layer.into()),
            border: Border {
                color: palette.stroke,
                width: 1.,
                radius: 6.0.into(),
            },
            ..Default::default()
        }),
    );

    iced::widget::container(
        iced::widget::column![
            widgets::page_header(
                palette,
                "令牌",
                "Token 使用当前 Windows 用户的 DPAPI 加密保存在本机",
                crate::ui::widgets::space(Length::Fixed(0.), Length::Fixed(0.)).into(),
            ),
            iced::widget::container(
                iced::widget::scrollable(content)
                    .direction(iced::widget::scrollable::Direction::Vertical(
                        theme::page_scrollbar()
                    ))
                    .style(theme::scrollable_style(palette))
            )
            .height(Length::Fill)
            .padding(Padding {
                top: 12.,
                right: 0.,
                bottom: 0.,
                left: 0.,
            }),
        ]
        .height(Length::Fill),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .padding(theme::PAGE_PADDING)
    .into()
}

fn add_card<'a>(app: &'a App, palette: Palette) -> Element<'a, Message> {
    let editing = app.state.editing_token.is_some();
    let name_focused = app.input_focus.token_name;
    let value_focused = app.input_focus.token_value;

    let name_field = widgets::input_face(
        palette,
        name_focused,
        !app.token_name.trim().is_empty(),
        field_input(
            "名称",
            &app.token_name,
            Message::TokenNameChanged,
            TOKEN_NAME_INPUT,
            false,
            palette,
            InputPart::TokenName,
        ),
        None,
    );

    let value_field = widgets::input_face(
        palette,
        value_focused,
        !app.token_value.trim().is_empty(),
        token_value_input(app, palette),
        None,
    );

    let actions = iced::widget::row![widgets::icon_text_button(
        "save-token",
        Icon::Check,
        if editing {
            "保存修改"
        } else {
            "保存 Token"
        },
        Tone::Accent,
        false,
        false,
        palette,
        app.hovered_control.as_deref() == Some("save-token"),
        Message::SaveToken,
    ),]
    .spacing(8.)
    .align_y(alignment::Vertical::Center);
    let actions = if editing {
        actions.push(widgets::icon_text_button(
            "cancel-token-edit",
            Icon::X,
            "取消",
            Tone::Plain,
            false,
            false,
            palette,
            app.hovered_control.as_deref() == Some("cancel-token-edit"),
            Message::CancelEditToken,
        ))
    } else {
        actions
    };

    iced::widget::container(
        iced::widget::column![
            iced::widget::row![
                widgets::icon(Icon::KeyRound, 20., palette.accent),
                widgets::text(
                    if editing {
                        "编辑 Token"
                    } else {
                        "添加 Token"
                    },
                    13.,
                    palette.ink
                )
                .line_height(iced::advanced::text::LineHeight::Relative(1.25)),
            ]
            .spacing(8.)
            .align_y(alignment::Vertical::Center),
            iced::widget::row![
                iced::widget::container(
                    iced::widget::column![
                        widgets::text("名称", 11.5, palette.muted),
                        name_field,
                    ]
                    .spacing(4.)
                )
                .width(Length::Fixed(240.)),
                iced::widget::container(
                    iced::widget::column![
                        widgets::text("Token", 11.5, palette.muted),
                        value_field,
                    ]
                    .spacing(4.)
                )
                .width(Length::Fill),
            ]
            .spacing(12.)
            .align_y(alignment::Vertical::Top),
            iced::widget::row![
                iced::widget::container(widgets::text(
                    "建议使用仅授予 repo、workflow 权限的 fine-grained 或 classic token。",
                    11.5,
                    palette.faint,
                ))
                .width(Length::Fill),
                actions,
            ]
            .spacing(12.)
            .align_y(alignment::Vertical::Center),
        ]
        .spacing(12.)
        .width(Length::Fill),
    )
    .width(Length::Fill)
    .padding(Padding {
        top: 12.,
        right: 16.,
        bottom: 12.,
        left: 16.,
    })
    .style(move |_| iced::widget::container::Style {
        background: Some(palette.layer.into()),
        border: Border {
            color: if editing {
                Color {
                    a: 0.6,
                    ..palette.accent
                }
            } else {
                palette.stroke
            },
            width: 1.,
            radius: 6.0.into(),
        },
        ..Default::default()
    })
    .into()
}

use iced::Color;

fn field_input<'a>(
    placeholder: &'static str,
    value: &'a str,
    on_input: fn(String) -> Message,
    id: &'static str,
    secure: bool,
    palette: Palette,
    part: InputPart,
) -> Element<'a, Message> {
    let mut row = iced::widget::row![
        iced::widget::text_input(placeholder, value)
            .id(iced::advanced::widget::Id::new(id))
            .on_input(on_input)
            .secure(secure)
            .padding(Padding {
                top: 6.,
                right: 0.,
                bottom: 6.,
                left: 0.,
            })
            .size(theme::font(13.))
            .line_height(iced::advanced::text::LineHeight::Relative(1.25))
            .font(theme::sans())
            .style(widgets::text_input_style(palette))
            .width(Length::Fill),
    ]
    .spacing(4.)
    .height(Length::Fill)
    .align_y(alignment::Vertical::Center);
    if !value.is_empty() {
        row = row.push(small_ghost_icon(
            palette,
            Icon::X,
            part,
            "clear-token-field",
        ));
    }
    iced::widget::container(row)
        .width(Length::Fill)
        .padding(Padding {
            top: 0.,
            right: 10.,
            bottom: 0.,
            left: 10.,
        })
        .into()
}

fn token_value_input<'a>(app: &'a App, palette: Palette) -> Element<'a, Message> {
    let mut row = iced::widget::row![
        iced::widget::text_input("Token（ghp_…）", &app.token_value)
            .id(iced::advanced::widget::Id::new(TOKEN_VALUE_INPUT))
            .on_input(Message::TokenValueChanged)
            .secure(!app.token_value_visible)
            .padding(Padding {
                top: 6.,
                right: 0.,
                bottom: 6.,
                left: 0.,
            })
            .size(theme::font(13.))
            .line_height(iced::advanced::text::LineHeight::Relative(1.25))
            .font(theme::sans())
            .style(widgets::text_input_style(palette))
            .width(Length::Fill),
    ]
    .spacing(4.)
    .height(Length::Fill)
    .align_y(alignment::Vertical::Center);
    if !app.token_value.is_empty() {
        row = row
            .push(small_ghost_icon(
                palette,
                Icon::X,
                InputPart::TokenValue,
                "clear-token-value",
            ))
            .push(small_ghost_icon(
                palette,
                if app.token_value_visible {
                    Icon::EyeOff
                } else {
                    Icon::Eye
                },
                InputPart::TokenValue,
                "toggle-token-mask",
            ));
    }
    iced::widget::container(row)
        .width(Length::Fill)
        .padding(Padding {
            top: 0.,
            right: 10.,
            bottom: 0.,
            left: 10.,
        })
        .into()
}

/// 输入框内的小图标按钮：清除/显隐共用；只有 mask 按钮走显隐切换。
fn small_ghost_icon<'a>(
    palette: Palette,
    glyph: Icon,
    part: InputPart,
    control: &'static str,
) -> Element<'a, Message> {
    let message = if control == "toggle-token-mask" {
        Message::ToggleTokenMask
    } else {
        Message::ClearInput(part)
    };
    let button = iced::widget::button(
        iced::widget::svg(glyph.handle())
            .width(Length::Fixed(14.))
            .height(Length::Fixed(14.))
            .style(move |_, _| iced::widget::svg::Style {
                color: Some(palette.faint),
            }),
    )
    .width(Length::Fixed(18.))
    .height(Length::Fixed(18.))
    .padding(0)
    .style(move |_, status| {
        let background = match status {
            iced::widget::button::Status::Hovered => Some(palette.hover.into()),
            iced::widget::button::Status::Pressed => Some(palette.press.into()),
            _ => None,
        };
        iced::widget::button::Style {
            background,
            text_color: palette.ink,
            border: Border {
                radius: 4.0.into(),
                ..Default::default()
            },
            shadow: iced::Shadow::default(),
            snap: true,
        }
    })
    .on_press(message);
    widgets::hover_probe(button.into(), control)
}

fn token_card<'a>(
    app: &'a App,
    palette: Palette,
    token: &'a gfs_vault::TokenEntry,
) -> Element<'a, Message> {
    let active = app.state.vault.active_id.as_deref() == Some(token.id.as_str());
    let revealed = app.state.revealed_token.as_deref() == Some(token.id.as_str());
    let shown = if revealed {
        token.value.clone()
    } else {
        format::mask_token(&token.value)
    };
    let mut row = iced::widget::row![
        widgets::dot(
            if active {
                palette.success
            } else {
                palette.faint
            },
            8.
        ),
        iced::widget::container(widgets::ellipsized_text(
            token.name.clone(),
            12.5,
            palette.ink,
            160.
        ))
        .width(Length::Fixed(160.)),
        iced::widget::container(
            iced::widget::text(shown)
                .font(theme::mono())
                .size(theme::font(11.5))
                .line_height(iced::advanced::text::LineHeight::Relative(1.4))
                .wrapping(iced::advanced::text::Wrapping::None)
                .style(move |_| iced::widget::text::Style {
                    color: Some(palette.muted)
                })
        )
        .width(Length::Fill)
        .clip(true),
    ]
    .spacing(12.)
    .align_y(alignment::Vertical::Center);
    if active {
        row = row.push(
            iced::widget::container(widgets::text("当前", 10.5, palette.accent))
                .height(Length::Fixed(18.))
                .padding(Padding {
                    top: 0.,
                    right: 7.,
                    bottom: 0.,
                    left: 7.,
                })
                .center_y(Length::Fixed(18.))
                .style(move |_| iced::widget::container::Style {
                    background: Some(
                        Color {
                            a: 0.14,
                            ..palette.accent
                        }
                        .into(),
                    ),
                    border: Border {
                        radius: 9.0.into(),
                        ..Default::default()
                    },
                    ..Default::default()
                }),
        );
    } else {
        row = row.push(widgets::text_button(
            "use-token",
            "设为当前",
            Tone::Plain,
            false,
            &palette,
            Message::ActivateToken(token.id.clone()),
        ));
    }
    // 每行 Token 的图标控件名必须唯一，否则同一图标的悬浮动效会在所有行一起播放。
    let reveal_control = format!("reveal-token-{}", token.id);
    let edit_control = format!("edit-token-{}", token.id);
    let delete_control = format!("delete-token-{}", token.id);
    let reveal_hovered = app.hovered_control.as_deref() == Some(reveal_control.as_str());
    let edit_hovered = app.hovered_control.as_deref() == Some(edit_control.as_str());
    let delete_hovered = app.hovered_control.as_deref() == Some(delete_control.as_str());
    row = row
        .push(widgets::icon_button(
            reveal_control,
            if revealed { Icon::EyeOff } else { Icon::Eye },
            Tone::Ghost,
            false,
            palette,
            reveal_hovered,
            Message::RevealToken(token.id.clone()),
        ))
        .push(widgets::icon_button(
            edit_control,
            Icon::Pencil,
            Tone::Ghost,
            false,
            palette,
            edit_hovered,
            Message::EditToken(token.id.clone()),
        ))
        .push(widgets::icon_button(
            delete_control,
            Icon::Trash,
            Tone::Ghost,
            false,
            palette,
            delete_hovered,
            Message::DeleteTokenDialog(token.id.clone()),
        ));

    iced::widget::container(row)
        .width(Length::Fill)
        .padding(Padding {
            top: 12.,
            right: 16.,
            bottom: 12.,
            left: 16.,
        })
        .style(move |_| iced::widget::container::Style {
            background: Some(palette.layer.into()),
            border: Border {
                color: if active {
                    Color {
                        a: 0.55,
                        ..palette.accent
                    }
                } else {
                    palette.stroke
                },
                width: 1.,
                radius: 6.0.into(),
            },
            ..Default::default()
        })
        .into()
}
