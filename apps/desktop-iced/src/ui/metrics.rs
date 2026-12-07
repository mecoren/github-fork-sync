use iced::{Border, Element, Length, Padding, alignment};

use crate::{app::App, theme, ui::widgets};

pub fn render<'a>(app: &'a App, palette: theme::Palette) -> Element<'a, Message> {
    let forks = app.state.repos.iter().filter(|row| row.fork).count();
    let behind = app.state.counts.behind;
    let selected = app.state.sync_selected.len();
    let columns: Vec<Element<'a, Message>> = vec![
        metric(
            palette,
            "仓库总数",
            app.state.repos.len().to_string(),
            "已加载到本地的仓库",
            palette.ink,
            false,
        ),
        metric(
            palette,
            "Fork 数",
            forks.to_string(),
            "可检查与同步的 Fork",
            palette.accent,
            true,
        ),
        metric(
            palette,
            "落后上游",
            behind.to_string(),
            "默认分支落后于上游",
            palette.warning,
            true,
        ),
        metric(
            palette,
            "已选 Fork",
            selected.to_string(),
            "将参与批量同步",
            palette.accent,
            true,
        ),
    ];
    let mut row = iced::widget::row![]
        .width(Length::Fill)
        .height(Length::Fill);
    for (index, column) in columns.into_iter().enumerate() {
        if index > 0 {
            row = row.push(
                iced::widget::container(crate::ui::widgets::space(Length::Fixed(1.), Length::Fill))
                    .width(Length::Fixed(1.))
                    .height(Length::Fill)
                    .style(move |_| iced::widget::container::Style {
                        background: Some(palette.stroke.into()),
                        ..Default::default()
                    }),
            );
        }
        row = row.push(iced::widget::container(column).width(Length::Fill));
    }
    iced::widget::container(row)
        .width(Length::Fill)
        .height(Length::Fixed(theme::METRICS_HEIGHT))
        .style(move |_| iced::widget::container::Style {
            background: Some(palette.surface.into()),
            border: Border {
                color: palette.stroke,
                width: 1.,
                radius: theme::CARD_RADIUS.into(),
            },
            ..Default::default()
        })
        .into()
}

use crate::app::Message;

/// Argus 的 vitals 卡带里的一列：圆点标签、display 字体大数字、下方说明。
fn metric<'a>(
    palette: theme::Palette,
    label: &'static str,
    value: String,
    hint: &'static str,
    color: iced::Color,
    _divided: bool,
) -> Element<'a, Message> {
    iced::widget::container(
        iced::widget::column![
            iced::widget::row![
                widgets::dot(color, 6.),
                widgets::text(label, 12., palette.muted),
            ]
            .spacing(6.)
            .height(Length::Fixed(theme::font(12.) * 1.4))
            .align_y(alignment::Vertical::Center),
            iced::widget::text(value)
                .size(theme::font(22.))
                .font(theme::display_light())
                .line_height(iced::advanced::text::LineHeight::Relative(1.05))
                .wrapping(iced::advanced::text::Wrapping::None)
                .style(move |_| iced::widget::text::Style {
                    color: Some(palette.ink)
                }),
            widgets::text(hint, 12., palette.muted),
        ]
        .spacing(3.)
        .width(Length::Fill),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .padding(Padding {
        top: 0.,
        right: 12.,
        bottom: 0.,
        left: 12.,
    })
    .center_y(Length::Fill)
    .into()
}
