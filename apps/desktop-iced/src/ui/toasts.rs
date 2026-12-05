use iced::{Border, Color, Element, Length, Padding, Shadow, alignment};

use crate::{
    app::{App, Message},
    icons::Icon,
    theme,
    ui::widgets,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToastKind {
    Info,
    Success,
    Error,
}

pub fn render<'a>(app: &'a App, palette: theme::Palette) -> Option<Element<'a, Message>> {
    let toast = app.toast.as_ref()?;
    let (glyph, color) = match toast.kind {
        ToastKind::Info => (Icon::Info, palette.accent),
        ToastKind::Success => (Icon::CircleCheck, palette.success),
        ToastKind::Error => (Icon::CircleX, palette.danger),
    };
    let card = iced::widget::container(
        iced::widget::row![
            widgets::icon(glyph, 16., color),
            widgets::text(toast.text.clone(), 12., palette.ink)
                .line_height(iced::advanced::text::LineHeight::Relative(1.45))
                .wrapping(iced::advanced::text::Wrapping::Word),
        ]
        .spacing(8.)
        .align_y(alignment::Vertical::Top),
    )
    .width(Length::Fixed(360.))
    .padding(12.)
    .style(move |_| iced::widget::container::Style {
        background: Some(palette.tip.into()),
        border: Border {
            color: palette.stroke,
            width: 1.,
            radius: 8.0.into(),
        },
        shadow: Shadow {
            color: Color::BLACK.scale_alpha(0.18),
            offset: iced::Vector::new(0., 6.),
            blur_radius: 18.,
        },
        text_color: Some(palette.ink),
        ..Default::default()
    });
    Some(
        iced::widget::container(card)
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(alignment::Horizontal::Right)
            .align_y(alignment::Vertical::Bottom)
            .padding(Padding {
                top: 0.,
                right: 20.,
                bottom: 42.,
                left: 0.,
            })
            .into(),
    )
}
