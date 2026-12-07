use iced::{Border, Element, Length, Padding, Shadow, alignment};

use crate::{
    app::{App, Message},
    icons::Icon,
    theme::{self, Palette},
    ui::{
        menu_model::{self, MENU_ICON, MENU_INSET, MENU_ROW, MENU_WIDTH, TableMenuItem},
        widgets,
    },
};

fn menu_style(
    palette: Palette,
    disabled: bool,
) -> impl Fn(&iced::Theme, iced::widget::button::Status) -> iced::widget::button::Style {
    move |_, status| {
        let background = if disabled {
            None
        } else {
            match status {
                iced::widget::button::Status::Hovered => Some(palette.hover.into()),
                iced::widget::button::Status::Pressed => Some(palette.press.into()),
                _ => None,
            }
        };
        iced::widget::button::Style {
            background,
            text_color: if disabled { palette.faint } else { palette.ink },
            border: Border {
                radius: 4.0.into(),
                ..Default::default()
            },
            shadow: Shadow::default(),
            snap: true,
        }
    }
}

pub fn render<'a>(app: &'a App, palette: Palette) -> Option<Element<'a, Message>> {
    let menu = app.state.table_menu.as_ref()?;
    let (x, y) = menu_model::menu_origin(menu, app.window_size);
    let scrim = iced::widget::mouse_area(
        iced::widget::container(iced::widget::space::horizontal())
            .width(Length::Fill)
            .height(Length::Fill),
    )
    .on_press(Message::CloseMenu)
    .on_right_press(Message::CloseMenu);

    let main_panel = panel(&menu.items, x, y, false, app, palette);
    let mut layers = iced::widget::stack![scrim, main_panel];
    if let Some(index) = menu.open_sub
        && let Some((sub_x, sub_y)) = menu_model::submenu_origin(menu, index, app.window_size)
        && let Some(parent) = menu.items.get(index)
        && !parent.children.is_empty()
    {
        layers = layers.push(panel(&parent.children, sub_x, sub_y, true, app, palette));
    }
    Some(layers.into())
}

fn panel<'a>(
    items: &[TableMenuItem],
    x: f32,
    y: f32,
    sub: bool,
    app: &'a App,
    palette: Palette,
) -> Element<'a, Message> {
    let mut column = iced::widget::column![]
        .width(Length::Fill)
        .padding(MENU_INSET);
    for (index, item) in items.iter().enumerate() {
        column = column.push(row(index, item, sub, app, palette));
    }
    let panel = iced::widget::container(
        iced::widget::mouse_area(column)
            .on_press(Message::None)
            .on_right_press(Message::None),
    )
    .width(Length::Fixed(MENU_WIDTH))
    .style(move |_| iced::widget::container::Style {
        background: Some(palette.flyout.into()),
        border: Border {
            color: palette.stroke_strong,
            width: 1.,
            radius: 8.0.into(),
        },
        text_color: Some(palette.ink),
        ..Default::default()
    });
    iced::widget::container(panel)
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(alignment::Horizontal::Left)
        .align_y(alignment::Vertical::Top)
        .padding(Padding {
            top: y,
            right: 0.,
            bottom: 0.,
            left: x,
        })
        .into()
}

fn row<'a>(
    index: usize,
    item: &TableMenuItem,
    sub: bool,
    app: &'a App,
    palette: Palette,
) -> Element<'a, Message> {
    if item.separator {
        return iced::widget::container(
            iced::widget::container(crate::ui::widgets::space(Length::Fill, Length::Fixed(1.)))
                .width(Length::Fill)
                .height(Length::Fixed(1.))
                .style(move |_| iced::widget::container::Style {
                    background: Some(palette.stroke.into()),
                    ..Default::default()
                }),
        )
        .width(Length::Fill)
        .padding(Padding {
            top: MENU_INSET,
            right: 0.,
            bottom: MENU_INSET,
            left: 0.,
        })
        .into();
    }
    let color = if item.disabled {
        palette.faint
    } else {
        palette.ink
    };
    let glyph = if item.checked {
        Some(Icon::Check)
    } else {
        item.icon.map(Icon::from)
    };
    let has_children = !item.children.is_empty();
    let mut content = iced::widget::row![
        iced::widget::container(match glyph {
            Some(glyph) => widgets::icon(glyph, MENU_ICON, color),
            None => crate::ui::widgets::space(Length::Fixed(MENU_ICON), Length::Fixed(0.)).into(),
        })
        .width(Length::Fixed(MENU_ICON))
        .height(Length::Fixed(MENU_ICON)),
        widgets::text(item.label.clone(), 13., color),
        iced::widget::space::horizontal(),
    ]
    .spacing(10.)
    .height(Length::Fill)
    .align_y(alignment::Vertical::Center);
    if let Some(hint) = &item.hint {
        content = content.push(widgets::text(hint.clone(), 12., palette.faint));
    }
    if has_children {
        content = content.push(widgets::icon(Icon::ChevronRight, 12., palette.faint));
    }
    let mut button = iced::widget::button(content)
        .width(Length::Fill)
        .height(Length::Fixed(MENU_ROW))
        .padding(Padding {
            top: 0.,
            right: 10.,
            bottom: 0.,
            left: 10.,
        })
        .style(menu_style(palette, item.disabled));
    if !item.disabled {
        button = button.on_press(Message::MenuClick { index, sub });
    }
    let probe = iced::widget::mouse_area(button).on_enter(Message::MenuHover { index, sub });
    let _ = app;
    probe.into()
}

pub fn render_token_menu<'a>(app: &'a App, palette: Palette) -> Option<Element<'a, Message>> {
    if !app.state.token_menu_open || app.state.vault.tokens.is_empty() {
        return None;
    }
    const ROW: f32 = 32.;
    const INSET: f32 = 4.;
    const GAP: f32 = 4.;
    let height = app.state.vault.tokens.len() as f32 * ROW + INSET * 2. + 2.;
    let top = app.window_size.height - 8. - theme::ITEM_HEIGHT - GAP - height;
    let active_id = app.state.vault.active().map(|token| token.id.clone());
    let mut list = iced::widget::column![].padding(INSET).width(Length::Fill);
    for (index, token) in app.state.vault.tokens.iter().enumerate() {
        let selected = active_id.as_deref() == Some(token.id.as_str());
        let color = if selected {
            palette.accent
        } else {
            palette.ink
        };
        let mut content = iced::widget::row![widgets::text(token.name.clone(), 13., color),]
            .padding(Padding {
                top: 0.,
                right: 12.,
                bottom: 0.,
                left: 12.,
            })
            .height(Length::Fill)
            .align_y(alignment::Vertical::Center);
        if selected {
            content = content.push(crate::ui::widgets::space(Length::Fill, Length::Fixed(0.)));
        }
        let mut button_content: Element<'a, Message> = content.into();
        if selected {
            button_content = iced::widget::stack![
                button_content,
                iced::widget::container(
                    iced::widget::container(crate::ui::widgets::space(
                        Length::Fixed(3.),
                        Length::Fixed(16.)
                    ))
                    .width(Length::Fixed(3.))
                    .height(Length::Fixed(16.))
                    .style(move |_| iced::widget::container::Style {
                        background: Some(palette.accent.into()),
                        border: Border {
                            radius: 2.0.into(),
                            ..Default::default()
                        },
                        ..Default::default()
                    }),
                )
                .width(Length::Fill)
                .height(Length::Fill)
                .align_x(alignment::Horizontal::Left)
                .align_y(alignment::Vertical::Center),
            ]
            .into();
        }
        let button = iced::widget::button(button_content)
            .width(Length::Fill)
            .height(Length::Fixed(ROW))
            .padding(0)
            .style(move |_, status| {
                let background = match status {
                    iced::widget::button::Status::Hovered => Some(palette.hover.into()),
                    iced::widget::button::Status::Pressed => Some(palette.press.into()),
                    _ => None,
                };
                iced::widget::button::Style {
                    background,
                    text_color: color,
                    border: Border {
                        radius: 4.0.into(),
                        ..Default::default()
                    },
                    shadow: Shadow::default(),
                    snap: true,
                }
            })
            .on_press(Message::ActivateToken(token.id.clone()));
        list = list.push(
            iced::widget::container(button)
                .width(Length::Fill)
                .padding(Padding {
                    top: 0.,
                    right: 0.,
                    bottom: 0.,
                    left: 0.,
                }),
        );
        let _ = index;
    }
    let width = token_menu_width(app);
    let panel = iced::widget::container(
        iced::widget::mouse_area(list)
            .on_press(Message::None)
            .on_right_press(Message::None),
    )
    .width(Length::Fixed(width))
    .style(move |_| iced::widget::container::Style {
        background: Some(palette.flyout.into()),
        border: Border {
            color: palette.stroke_strong,
            width: 1.,
            radius: 8.0.into(),
        },
        text_color: Some(palette.ink),
        ..Default::default()
    });
    let scrim = iced::widget::mouse_area(
        iced::widget::container(iced::widget::space::horizontal())
            .width(Length::Fill)
            .height(Length::Fill),
    )
    .on_press(Message::CloseTokenMenu)
    .on_right_press(Message::CloseTokenMenu);
    Some(
        iced::widget::stack![
            scrim,
            iced::widget::container(panel)
                .width(Length::Fill)
                .height(Length::Fill)
                .align_x(alignment::Horizontal::Left)
                .align_y(alignment::Vertical::Top)
                .padding(Padding {
                    top: top.max(4.),
                    right: 0.,
                    bottom: 0.,
                    left: 4.,
                }),
        ]
        .into(),
    )
}

fn token_menu_width(app: &App) -> f32 {
    let nav = if app.state.nav_expanded {
        theme::NAV_WIDTH
    } else {
        theme::NAV_RAIL
    };
    let widest = app
        .state
        .vault
        .tokens
        .iter()
        .map(|token| crate::table_model::measure_text(&token.name, theme::sans(), theme::font(13.)))
        .fold(0., f32::max);
    (widest + 32.).clamp((nav - 8.).max(0.), 280.)
}
