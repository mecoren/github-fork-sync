pub mod details;
pub mod dialogs;
pub mod menu;
pub mod menu_model;
pub mod metrics;
pub mod nav;
pub mod repo_page;
pub mod settings_page;
pub mod statusbar;
pub mod table;
pub mod titlebar;
pub mod toasts;
pub mod tokens_page;
pub mod widgets;

use iced::{Border, Color, Element, Length, Padding, Rectangle, Shadow, alignment};

use crate::{
    app::{App, Message, WindowAction},
    theme::{self, Palette},
};

/// 与 GPUI 的 `Bounds::intersection` 等价：没有交集时返回零尺寸矩形。
pub fn clip_rect(a: Rectangle, b: Rectangle) -> Rectangle {
    a.intersection(&b).unwrap_or(Rectangle {
        x: a.x,
        y: a.y,
        width: 0.,
        height: 0.,
    })
}

pub fn view(app: &App) -> Element<'_, Message> {
    let palette = app.palette();
    let enter = app.page_enter();
    // 与 GPUI 的 0.4 → 1 不透明度一致：faded 的入参是保留比例，
    // 因此 1 - 0.6 * (1 - enter) 才是颜色混合量。
    let page_palette = if enter < 1. {
        palette.faded(0.6 * (1. - enter))
    } else {
        palette
    };
    let page: Element<'_, Message> = match app.state.page {
        gfs_settings::Page::Repos => repo_page::render(app, page_palette),
        gfs_settings::Page::Tokens => tokens_page::render(app, page_palette),
        gfs_settings::Page::Settings => settings_page::render(app, page_palette),
    };
    let page = iced::widget::container(page)
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(Padding {
            top: (1. - enter) * 6.,
            right: 0.,
            bottom: 0.,
            left: 0.,
        });

    let body = iced::widget::row![
        nav::render(app, palette),
        iced::widget::column![
            iced::widget::container(page).height(Length::Fill),
            statusbar::render(app, palette),
        ]
        .height(Length::Fill),
    ]
    .height(Length::Fill)
    .width(Length::Fill);

    let base = iced::widget::container(
        iced::widget::column![titlebar::render(app, palette), body].height(Length::Fill),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .style(move |_| iced::widget::container::Style {
        background: Some(palette.background.into()),
        text_color: Some(palette.ink),
        ..Default::default()
    });

    let mut layers = iced::widget::stack![base];
    if !app.window_maximized {
        layers = layers.push(resize_handles());
    }
    if let Some(dialog) = dialogs::render(app, palette) {
        layers = layers.push(dialog);
    }
    if let Some(toast) = toasts::render(app, palette) {
        layers = layers.push(toast);
    }
    if let Some(menu) = menu::render_token_menu(app, palette) {
        layers = layers.push(menu);
    }
    if let Some(menu) = menu::render(app, palette) {
        layers = layers.push(menu);
    }
    if app.state.table_menu.is_none()
        && let Some(tooltip) = tooltip_layer(app, palette)
    {
        layers = layers.push(tooltip);
    }
    layers.into()
}

fn resize_handles<'a>() -> Element<'a, Message> {
    let edges = 5.;
    let corner = 10.;
    let mut strips = iced::widget::stack![];
    // 上下左右四边。
    strips = strips.push(h_strip(
        edges,
        alignment::Vertical::Top,
        WindowAction::Resize(iced::window::Direction::North),
        iced::mouse::Interaction::ResizingVertically,
    ));
    strips = strips.push(h_strip(
        edges,
        alignment::Vertical::Bottom,
        WindowAction::Resize(iced::window::Direction::South),
        iced::mouse::Interaction::ResizingVertically,
    ));
    strips = strips.push(v_strip(
        edges,
        alignment::Horizontal::Left,
        WindowAction::Resize(iced::window::Direction::West),
        iced::mouse::Interaction::ResizingHorizontally,
    ));
    strips = strips.push(v_strip(
        edges,
        alignment::Horizontal::Right,
        WindowAction::Resize(iced::window::Direction::East),
        iced::mouse::Interaction::ResizingHorizontally,
    ));
    // 四个角。
    strips = strips.push(corner_strip(
        corner,
        alignment::Horizontal::Left,
        alignment::Vertical::Top,
        WindowAction::Resize(iced::window::Direction::NorthWest),
        iced::mouse::Interaction::ResizingDiagonallyUp,
    ));
    strips = strips.push(corner_strip(
        corner,
        alignment::Horizontal::Right,
        alignment::Vertical::Top,
        WindowAction::Resize(iced::window::Direction::NorthEast),
        iced::mouse::Interaction::ResizingDiagonallyDown,
    ));
    strips = strips.push(corner_strip(
        corner,
        alignment::Horizontal::Left,
        alignment::Vertical::Bottom,
        WindowAction::Resize(iced::window::Direction::SouthWest),
        iced::mouse::Interaction::ResizingDiagonallyUp,
    ));
    strips = strips.push(corner_strip(
        corner,
        alignment::Horizontal::Right,
        alignment::Vertical::Bottom,
        WindowAction::Resize(iced::window::Direction::SouthEast),
        iced::mouse::Interaction::ResizingDiagonallyDown,
    ));
    strips.into()
}

fn h_strip<'a>(
    height: f32,
    align: alignment::Vertical,
    action: WindowAction,
    interaction: iced::mouse::Interaction,
) -> Element<'a, Message> {
    iced::widget::container(
        iced::widget::mouse_area(crate::ui::widgets::space(
            Length::Fill,
            Length::Fixed(height),
        ))
        .on_press(Message::WindowAction(action))
        .interaction(interaction),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .align_y(align)
    .into()
}

fn v_strip<'a>(
    width: f32,
    align: alignment::Horizontal,
    action: WindowAction,
    interaction: iced::mouse::Interaction,
) -> Element<'a, Message> {
    iced::widget::container(
        iced::widget::mouse_area(crate::ui::widgets::space(
            Length::Fixed(width),
            Length::Fill,
        ))
        .on_press(Message::WindowAction(action))
        .interaction(interaction),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .align_x(align)
    .into()
}

fn corner_strip<'a>(
    side: f32,
    align_x: alignment::Horizontal,
    align_y: alignment::Vertical,
    action: WindowAction,
    interaction: iced::mouse::Interaction,
) -> Element<'a, Message> {
    iced::widget::container(
        iced::widget::mouse_area(crate::ui::widgets::space(
            Length::Fixed(side),
            Length::Fixed(side),
        ))
        .on_press(Message::WindowAction(action))
        .interaction(interaction),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .align_x(align_x)
    .align_y(align_y)
    .into()
}

fn tooltip_layer<'a>(app: &'a App, palette: Palette) -> Option<Element<'a, Message>> {
    let tooltip = app.tooltip.as_ref()?;
    if !tooltip.shown {
        return None;
    }
    let width =
        crate::table_model::measure_text(&tooltip.text, theme::sans(), theme::font(12.)) + 18.;
    let height = 26.;
    let x = (tooltip.anchor.x - width / 2.).clamp(4., (app.window_size.width - width - 4.).max(4.));
    let mut y = tooltip.anchor.y - height - 6.;
    if y < 4. {
        y = tooltip.anchor.y + 6.;
    }
    let y = y.clamp(4., (app.window_size.height - height - 4.).max(4.));
    let panel = iced::widget::container(widgets::text(tooltip.text.clone(), 12., palette.ink))
        .width(Length::Fixed(width))
        .height(Length::Fixed(height))
        .padding(Padding {
            top: 0.,
            right: 9.,
            bottom: 0.,
            left: 9.,
        })
        .center_y(Length::Fixed(height))
        .style(move |_| iced::widget::container::Style {
            background: Some(palette.tip.into()),
            border: Border {
                color: palette.stroke_strong,
                width: 1.,
                radius: 6.0.into(),
            },
            shadow: Shadow {
                color: Color::BLACK.scale_alpha(0.15),
                offset: iced::Vector::new(0., 2.),
                blur_radius: 8.,
            },
            text_color: Some(palette.ink),
            ..Default::default()
        });
    Some(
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
            .into(),
    )
}
