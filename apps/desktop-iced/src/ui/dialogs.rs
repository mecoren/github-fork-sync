use iced::{Border, Color, Element, Length, Padding, Shadow, alignment};

use crate::{
    app::{App, Message},
    icons::Icon,
    theme,
    ui::widgets::{self, Tone},
};

pub struct Dialog {
    pub kind: DialogKind,
    pub count: usize,
}

pub enum DialogKind {
    SyncConfirm,
    DeleteToken { id: String, name: String },
}

pub fn render<'a>(app: &'a App, palette: theme::Palette) -> Option<Element<'a, Message>> {
    let dialog = app.dialog.as_ref()?;
    let (title, body, confirm_label, danger) = match &dialog.kind {
        DialogKind::SyncConfirm => (
            "同步选中的 Fork".to_owned(),
            format!(
                "确定同步 {} 个 Fork？\n\n将把它们的默认分支更新到上游最新；如果 Fork 有本地改动，可能产生合并提交或冲突。",
                dialog.count
            ),
            "开始同步",
            false,
        ),
        DialogKind::DeleteToken { name, .. } => (
            "删除 Token".to_owned(),
            format!("确定删除「{name}」？此操作无法撤销。"),
            "删除",
            true,
        ),
    };

    let card = iced::widget::column![
        iced::widget::row![
            widgets::icon(
                if danger {
                    Icon::TriangleAlert
                } else {
                    Icon::GitFork
                },
                20.,
                if danger {
                    palette.danger
                } else {
                    palette.accent
                }
            ),
            widgets::text(title, 15., palette.ink)
                .line_height(iced::advanced::text::LineHeight::Relative(1.25)),
        ]
        .spacing(8.)
        .align_y(alignment::Vertical::Center),
        widgets::text(body, 12.5, palette.muted)
            .line_height(iced::advanced::text::LineHeight::Relative(1.6))
            .wrapping(iced::advanced::text::Wrapping::Word),
        iced::widget::row![
            iced::widget::space::horizontal(),
            widgets::text_button(
                "dialog-cancel",
                "取消",
                Tone::Plain,
                false,
                &palette,
                Message::CloseDialog,
            ),
            widgets::text_button(
                "dialog-confirm",
                confirm_label,
                if danger { Tone::Danger } else { Tone::Accent },
                false,
                &palette,
                Message::ConfirmDialog,
            ),
        ]
        .spacing(8.)
        .align_y(alignment::Vertical::Center),
    ]
    .spacing(16.)
    .width(Length::Fixed(440.))
    .padding(20.);

    let scrim = iced::widget::container(
        iced::widget::mouse_area(
            iced::widget::container(card)
                .width(Length::Fixed(440.))
                .style(move |_| iced::widget::container::Style {
                    background: Some(palette.flyout.into()),
                    border: Border {
                        color: palette.stroke,
                        width: 1.,
                        radius: 8.0.into(),
                    },
                    shadow: Shadow {
                        color: Color::BLACK.scale_alpha(0.25),
                        offset: iced::Vector::new(0., 8.),
                        blur_radius: 24.,
                    },
                    ..Default::default()
                }),
        )
        .on_press(Message::None),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .center_x(Length::Fill)
    .center_y(Length::Fill)
    .style(move |_| iced::widget::container::Style {
        background: Some(Color::BLACK.scale_alpha(0.28).into()),
        ..Default::default()
    });

    Some(
        iced::widget::mouse_area(
            iced::widget::container(scrim)
                .width(Length::Fill)
                .height(Length::Fill),
        )
        .on_press(Message::None)
        .into(),
    )
}

#[allow(dead_code)]
fn unused(_: &Padding) {}
