use iced::{Element, Length, Padding, alignment};

use gfs_runtime::Phase;

use crate::{app::App, theme, ui::widgets};

pub fn render<'a>(app: &'a App, palette: theme::Palette) -> Element<'a, Message> {
    let selected = app.state.sync_selected.len();
    let progress_text = app
        .state
        .progress
        .map(|(phase, done, total)| match phase {
            Phase::Check => format!("检查 {done}/{total}"),
            Phase::Sync => format!("同步 {done}/{total}"),
        })
        .unwrap_or_default();
    let progress_share = app
        .state
        .progress
        .map(|(_, done, total)| {
            if total == 0 {
                0.
            } else {
                done as f32 / total as f32
            }
        })
        .unwrap_or(0.);
    let mut row = iced::widget::row![
        widgets::dot(
            if app.active_token_name().is_some() {
                palette.success
            } else {
                palette.faint
            },
            6.
        ),
        widgets::text(
            app.active_token_name().unwrap_or("未选择 Token"),
            12.,
            palette.faint
        ),
        widgets::text("·", 12., palette.faint),
        widgets::text(
            format!(
                "{} 个仓库 / {} 个 Fork",
                app.state.repos.len(),
                app.state.repos.iter().filter(|row| row.fork).count()
            ),
            12.,
            palette.faint
        ),
        iced::widget::space::horizontal(),
    ]
    .spacing(12.)
    .height(Length::Fill)
    .align_y(alignment::Vertical::Center);

    if let Some((phase, _, _)) = app.state.progress {
        row = row
            .push(widgets::spinner(
                "statusbar-progress",
                12.,
                palette.accent,
                app.reduce_motion,
            ))
            .push(widgets::text(
                format!(
                    "{} {}",
                    progress_text,
                    match phase {
                        Phase::Check => "检查中",
                        Phase::Sync => "同步中",
                    }
                ),
                12.,
                palette.faint,
            ))
            .push(progress_bar(palette, progress_share));
    }
    row = row.push(widgets::text(
        format!(
            "已选 {} · {} 并发",
            selected, app.state.settings.value.concurrency
        ),
        12.,
        palette.faint,
    ));

    iced::widget::container(row)
        .width(Length::Fill)
        .height(Length::Fixed(gfs_state::layout::status_bar_height(
            theme::font_scale(),
        )))
        .padding(Padding {
            top: 6.,
            right: 16.,
            bottom: 8.,
            left: 16.,
        })
        .into()
}

fn progress_bar<'a>(palette: theme::Palette, share: f32) -> Element<'a, Message> {
    let share = share.clamp(0., 1.);
    iced::widget::row![
        iced::widget::container(crate::ui::widgets::space(
            Length::Fixed(120. * share),
            Length::Fixed(3.)
        ))
        .width(Length::Fixed(120. * share))
        .height(Length::Fixed(3.))
        .style(move |_| iced::widget::container::Style {
            background: Some(palette.accent.into()),
            border: iced::Border {
                radius: 1.5.into(),
                ..Default::default()
            },
            ..Default::default()
        }),
        iced::widget::container(crate::ui::widgets::space(
            Length::Fixed(120. * (1. - share)),
            Length::Fixed(3.)
        ))
        .width(Length::Fixed(120. * (1. - share)))
        .height(Length::Fixed(3.))
        .style(move |_| iced::widget::container::Style {
            background: Some(palette.stroke.into()),
            border: iced::Border {
                radius: 1.5.into(),
                ..Default::default()
            },
            ..Default::default()
        }),
    ]
    .width(Length::Fixed(120.))
    .height(Length::Fixed(3.))
    .into()
}

use crate::app::Message;
