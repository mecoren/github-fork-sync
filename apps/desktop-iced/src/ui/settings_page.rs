use iced::{Border, Element, Length, Padding, alignment};

use gfs_settings::ThemePref;

use crate::{
    app::{App, Message},
    icons::Icon,
    theme::{self, Palette},
    ui::widgets::{self, SegmentOption, SegmentStyle, Segmented, Tone},
};

pub fn render<'a>(app: &'a App, palette: Palette) -> Element<'a, Message> {
    let content = iced::widget::column![
        setting_card(
            palette,
            "外观",
            "跟随系统或固定亮/暗主题",
            theme_choices(app, palette),
        ),
        setting_card(
            palette,
            "字号缩放",
            "调整整个界面的字号与布局比例",
            scale_choices(app, palette),
        ),
        setting_card(
            palette,
            "并发数",
            "检查与同步时同时请求的仓库数量",
            concurrency_choices(app, palette),
        ),
        about_card(app, palette),
    ]
    .spacing(12.)
    .width(Length::Fill);

    iced::widget::container(
        iced::widget::column![
            widgets::page_header(
                palette,
                "设置",
                "外观、字号、并发与关于信息",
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

fn setting_card<'a>(
    palette: Palette,
    title: &'static str,
    hint: &'static str,
    control: Element<'a, Message>,
) -> Element<'a, Message> {
    iced::widget::container(
        iced::widget::row![
            iced::widget::container(
                iced::widget::column![
                    widgets::text(title, 13., palette.ink),
                    widgets::text(hint, 12., palette.muted),
                ]
                .spacing(4.)
            )
            .width(Length::Fixed(220.)),
            iced::widget::container(control)
                .width(Length::Fill)
                .align_x(alignment::Horizontal::Right),
        ]
        .spacing(16.)
        .width(Length::Fill)
        .align_y(alignment::Vertical::Center),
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
            color: palette.stroke,
            width: 1.,
            radius: 6.0.into(),
        },
        ..Default::default()
    })
    .into()
}

fn theme_choices<'a>(app: &'a App, palette: Palette) -> Element<'a, Message> {
    let current = app.state.settings.value.theme;
    Segmented::new(
        "theme-choice",
        SegmentStyle::Full,
        vec![
            SegmentOption::new(
                "跟随系统",
                current == ThemePref::System,
                Message::SetTheme(ThemePref::System),
            )
            .icon(Icon::Monitor),
            SegmentOption::new(
                "亮",
                current == ThemePref::Light,
                Message::SetTheme(ThemePref::Light),
            )
            .icon(Icon::Sun),
            SegmentOption::new(
                "暗",
                current == ThemePref::Dark,
                Message::SetTheme(ThemePref::Dark),
            )
            .icon(Icon::Moon),
        ],
        palette,
        app.reduce_motion,
    )
    .into()
}

fn scale_choices<'a>(app: &'a App, palette: Palette) -> Element<'a, Message> {
    let current = app.state.settings.value.font_scale;
    let options = [1.0_f32, 1.1, 1.25]
        .into_iter()
        .map(|scale| {
            let label = format!("{}%", (scale * 100.).round() as i32);
            SegmentOption::new(
                label,
                (current - scale).abs() < 0.001,
                Message::SetFontScale(scale),
            )
        })
        .collect();
    Segmented::new(
        "font-scale",
        SegmentStyle::Full,
        options,
        palette,
        app.reduce_motion,
    )
    .into()
}

fn concurrency_choices<'a>(app: &'a App, palette: Palette) -> Element<'a, Message> {
    let current = app.state.settings.value.concurrency;
    let options = [2_usize, 4, 8]
        .into_iter()
        .map(|amount| {
            SegmentOption::new(
                amount.to_string(),
                current == amount,
                Message::SetConcurrency(amount),
            )
        })
        .collect();
    Segmented::new(
        "concurrency",
        SegmentStyle::Full,
        options,
        palette,
        app.reduce_motion,
    )
    .into()
}

fn about_card<'a>(app: &'a App, palette: Palette) -> Element<'a, Message> {
    iced::widget::container(
        iced::widget::row![
            widgets::icon(Icon::Info, 20., palette.accent),
            iced::widget::column![
                widgets::text(
                    format!("GitHub Fork 同步 {}", env!("CARGO_PKG_VERSION")),
                    13.,
                    palette.ink,
                ),
                widgets::text("Rust + Iced · Windows 原生单文件应用", 12., palette.muted),
            ]
            .spacing(4.),
            iced::widget::space::horizontal(),
            widgets::icon_text_button(
                "open-docs",
                Icon::SquareArrowOutUpRight,
                "GitHub API 文档",
                Tone::Plain,
                false,
                false,
                palette,
                app.hovered_control.as_deref() == Some("open-docs"),
                Message::OpenUrl(
                    "https://docs.github.com/en/rest/repos/repos#sync-a-fork-branch-with-the-upstream-repository".into()
                ),
            ),
        ]
        .spacing(12.)
        .width(Length::Fill)
        .align_y(alignment::Vertical::Center),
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
            color: palette.stroke,
            width: 1.,
            radius: 6.0.into(),
        },
        ..Default::default()
    })
    .into()
}
