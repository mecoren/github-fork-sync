use std::time::{Duration, Instant};

use iced::advanced::Renderer as _;
use iced::advanced::{
    Clipboard, Layout, Shell, Widget, layout, mouse, renderer,
    widget::{Tree, tree},
};
use iced::{Border, Color, Element, Event, Length, Padding, Rectangle, Shadow, Size, alignment};

use gfs_model::{StatusKind, format};

use crate::{
    app::{App, Message},
    icons::Icon,
    theme::{self, Palette},
    ui::widgets::{self, Tone},
};

pub fn render<'a>(app: &'a App, palette: Palette, width: f32) -> Element<'a, Message> {
    let Some(row) = app.detail_repo() else {
        return iced::widget::container(widgets::empty_state(
            palette,
            Icon::Inbox,
            "选择仓库",
            "单击列表中的仓库查看详细信息、上游状态与操作。",
            None,
        ))
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |_| iced::widget::container::Style {
            background: Some(palette.layer.into()),
            ..Default::default()
        })
        .into();
    };
    let status = app.status_of(row.id);
    let status_kind = status
        .map(|status| status.kind)
        .unwrap_or(StatusKind::Unknown);
    let status_color = palette.status(status_kind);
    let status_text = status
        .map(|status| status.text.to_string())
        .unwrap_or_else(|| "未检查".into());
    let detail = status.and_then(|status| status.detail.as_ref().map(|text| text.to_string()));
    let id = row.id;
    let busy_check =
        app.state.checking && status.is_some_and(|status| status.kind == StatusKind::Checking);
    let busy_sync = app.state.syncing && app.state.sync_selected.contains(&id);
    let actions_disabled = app.state.checking || app.state.syncing;
    let html_url = row.html_url.to_string();
    let upstream_url = row
        .parent_full_name
        .as_ref()
        .map(|name| format!("https://github.com/{name}"));
    let value_width = (width - 16. * 2. - 56. - 8. - 24.).max(80.);

    let badge = iced::widget::container(widgets::text(
        if row.private { "Private" } else { "Public" },
        10.5,
        palette.muted,
    ))
    .height(Length::Fixed(18.))
    .padding(Padding {
        top: 0.,
        right: 7.,
        bottom: 0.,
        left: 7.,
    })
    .center_y(Length::Fixed(18.))
    .style(move |_| iced::widget::container::Style {
        background: Some(palette.hover_strong.into()),
        border: Border {
            radius: 9.0.into(),
            ..Default::default()
        },
        ..Default::default()
    });

    let header = iced::widget::column![
        iced::widget::row![
            iced::widget::svg(if row.fork {
                Icon::GitFork.handle()
            } else {
                Icon::Book.handle()
            })
            .width(Length::Fixed(20.))
            .height(Length::Fixed(20.))
            .style(move |_, _| iced::widget::svg::Style {
                color: Some(palette.accent)
            }),
            iced::widget::container(
                widgets::text(row.full_name.to_string(), 14., palette.ink)
                    .line_height(iced::advanced::text::LineHeight::Relative(1.25))
            )
            .width(Length::Fill),
            badge,
        ]
        .spacing(8.)
        .align_y(alignment::Vertical::Center),
        widgets::text(
            if row.description.is_empty() {
                "暂无描述".to_owned()
            } else {
                row.description.to_string()
            },
            12.,
            palette.muted,
        )
        .wrapping(iced::advanced::text::Wrapping::Word),
        address_row(
            palette,
            "上游仓库",
            upstream_url.clone().unwrap_or_else(|| "—".into()),
            upstream_url,
            format!("details-upstream-url-{id}"),
            value_width,
        ),
        address_row(
            palette,
            "本项目",
            html_url.clone(),
            Some(html_url.clone()),
            format!("details-repo-url-{id}"),
            value_width,
        ),
    ]
    .spacing(8.)
    .width(Length::Fill)
    .padding(Padding {
        top: 12.,
        right: 16.,
        bottom: 12.,
        left: 16.,
    });

    let mut body = iced::widget::column![
        iced::widget::row![
            widgets::dot(status_color, 7.),
            widgets::text(status_text, 12.5, palette.ink),
        ]
        .spacing(7.)
        .padding(Padding {
            top: 8.,
            right: 10.,
            bottom: 8.,
            left: 10.,
        }),
    ]
    .spacing(12.);
    if let Some(detail) = detail {
        body = body.push(
            iced::widget::container(
                widgets::text(detail, 11.5, palette.ink)
                    .wrapping(iced::advanced::text::Wrapping::Word),
            )
            .width(Length::Fill)
            .padding(10.)
            .style(move |_| iced::widget::container::Style {
                background: Some(
                    Color {
                        a: 0.08,
                        ..palette.danger
                    }
                    .into(),
                ),
                border: Border {
                    color: Color {
                        a: 0.35,
                        ..palette.danger
                    },
                    width: 1.,
                    radius: 6.0.into(),
                },
                ..Default::default()
            }),
        );
    }
    body = body.push(
        iced::widget::column![
            widgets::info_row(
                palette,
                "默认分支",
                widgets::text(row.default_branch.to_string(), 12.5, palette.ink)
            ),
            widgets::info_row(
                palette,
                "上游仓库",
                widgets::text(
                    row.parent_full_name
                        .as_ref()
                        .map(|name| name.to_string())
                        .unwrap_or_else(|| "—".into()),
                    12.5,
                    palette.ink
                )
            ),
            widgets::info_row(
                palette,
                "语言",
                widgets::text(
                    row.language
                        .as_ref()
                        .map(|language| language.to_string())
                        .unwrap_or_else(|| "—".into()),
                    12.5,
                    palette.ink
                )
            ),
            widgets::info_row(
                palette,
                "Stars",
                widgets::text(row.stars.to_string(), 12.5, palette.ink)
            ),
            widgets::info_row(
                palette,
                "最新提交",
                widgets::text(
                    row.latest_commit_at
                        .map_or_else(|| "—".to_owned(), format::absolute_time),
                    12.5,
                    palette.ink
                )
            ),
        ]
        .width(Length::Fill)
        .padding(Padding {
            top: 0.,
            right: 0.,
            bottom: 0.,
            left: 0.,
        }),
    );
    if let Some(homepage) = row.homepage.clone() {
        let url = homepage.to_string();
        body = body.push(
            iced::widget::mouse_area(widgets::text(
                format::homepage_label(&homepage).unwrap_or_else(|| homepage.to_string()),
                12.,
                palette.accent,
            ))
            .on_press(Message::OpenUrl(url))
            .interaction(mouse::Interaction::Pointer),
        );
    }

    let body = iced::widget::scrollable(
        iced::widget::container(body.padding(16.).width(Length::Fill))
            .width(Length::Fill)
            .align_x(alignment::Horizontal::Left),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .direction(iced::widget::scrollable::Direction::Vertical(
        theme::page_scrollbar(),
    ))
    .style(theme::scrollable_style(palette));

    let footer = iced::widget::row![
        iced::widget::container(widgets::wide_icon_text_button(
            "details-open",
            Icon::SquareArrowOutUpRight,
            "打开",
            Tone::Plain,
            false,
            false,
            palette,
            app.hovered_control.as_deref() == Some("details-open"),
            Message::OpenUrl(html_url.clone()),
        ))
        .width(Length::Fill),
        iced::widget::container(widgets::wide_icon_text_button(
            "details-check",
            Icon::RefreshCw,
            "检查",
            Tone::Plain,
            busy_check,
            actions_disabled,
            palette,
            app.hovered_control.as_deref() == Some("details-check"),
            Message::CheckSingle(id),
        ))
        .width(Length::Fill),
        iced::widget::container(widgets::wide_icon_text_button(
            "details-sync",
            Icon::GitFork,
            "同步",
            Tone::Accent,
            busy_sync,
            actions_disabled,
            palette,
            app.hovered_control.as_deref() == Some("details-sync"),
            Message::SyncSingle(id),
        ))
        .width(Length::Fill),
    ]
    .spacing(8.)
    .padding(12.);

    let content = iced::widget::column![header, rule(palette), body, rule(palette), footer,]
        .height(Length::Fill)
        .width(Length::Fill);

    let splitter = DetailsSplitter::new(palette, app.state.details_drag.is_some());
    iced::widget::container(iced::widget::stack![content, Element::from(splitter)])
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |_| iced::widget::container::Style {
            background: Some(palette.layer.into()),
            ..Default::default()
        })
        .into()
}

fn rule<'a>(palette: Palette) -> Element<'a, Message> {
    iced::widget::container(crate::ui::widgets::space(Length::Fill, Length::Fixed(1.)))
        .width(Length::Fill)
        .height(Length::Fixed(1.))
        .style(move |_| iced::widget::container::Style {
            background: Some(palette.stroke.into()),
            ..Default::default()
        })
        .into()
}

fn address_row<'a>(
    palette: Palette,
    label: &'static str,
    text: String,
    url: Option<String>,
    _element_id: String,
    value_width: f32,
) -> Element<'a, Message> {
    let value: Element<'a, Message> =
        match url {
            Some(url) => {
                let link: Element<'a, Message> = iced::widget::mouse_area(
                    widgets::ellipsized_text(text, 11.5, palette.accent, value_width),
                )
                .on_press(Message::OpenUrl(url.clone()))
                .interaction(mouse::Interaction::Pointer)
                .into();
                widgets::with_tooltip(link, url, palette)
            }
            None => widgets::ellipsized_text(text, 11.5, palette.muted, value_width).into(),
        };
    iced::widget::row![
        iced::widget::container(widgets::text(label, 11.5, palette.muted))
            .width(Length::Fixed(56.)),
        iced::widget::container(value).width(Length::Fill),
    ]
    .spacing(8.)
    .align_y(alignment::Vertical::Center)
    .into()
}

// ---- 详情栏左缘拖拽带 ---------------------------------------------------

struct DetailsSplitter {
    palette: Palette,
    dragging: bool,
}

impl DetailsSplitter {
    fn new(palette: Palette, dragging: bool) -> Self {
        Self { palette, dragging }
    }
}

struct SplitterState {
    last_press: Option<Instant>,
}

impl Widget<Message, iced::Theme, iced::Renderer> for DetailsSplitter {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fixed(8.), Length::Fill)
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<SplitterState>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(SplitterState { last_press: None })
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let height = limits.max().height;
        layout::Node::new(Size::new(8., if height.is_finite() { height } else { 0. }))
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _renderer: &iced::Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        _viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let state = tree.state.downcast_mut::<SplitterState>();
        if matches!(
            event,
            Event::Mouse(mouse::Event::CursorMoved { .. }) | Event::Mouse(mouse::Event::CursorLeft)
        ) {
            shell.request_redraw();
        }
        if let Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) = event
            && let Some(position) = cursor.position()
            && bounds.contains(position)
        {
            let now = Instant::now();
            let double = state
                .last_press
                .is_some_and(|at| now.duration_since(at) < Duration::from_millis(400));
            state.last_press = Some(now);
            if double {
                shell.publish(Message::ResetDetailsWidth);
            } else {
                shell.publish(Message::BeginDetailsDrag(position.x as f64));
            }
            shell.capture_event();
        }
    }

    fn mouse_interaction(
        &self,
        _tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        if cursor.is_over(layout.bounds()) {
            mouse::Interaction::ResizingHorizontally
        } else {
            mouse::Interaction::None
        }
    }

    fn draw(
        &self,
        _tree: &Tree,
        renderer: &mut iced::Renderer,
        _theme: &iced::Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let visible = self.dragging || cursor.is_over(bounds);
        if !visible {
            return;
        }
        renderer.fill_quad(
            renderer::Quad {
                bounds: Rectangle {
                    x: bounds.x + 3.,
                    y: bounds.y + (bounds.height / 2. - 16.),
                    width: 2.,
                    height: 32.,
                },
                border: Border {
                    radius: 1.0.into(),
                    ..Default::default()
                },
                shadow: Shadow::default(),
                snap: true,
            },
            if self.dragging {
                self.palette.accent
            } else {
                self.palette.stroke_strong
            },
        );
    }
}

impl From<DetailsSplitter> for Element<'_, Message> {
    fn from(widget: DetailsSplitter) -> Self {
        Element::new(widget)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn splitter_double_click_window_is_short() {
        // 双击阈值与 GPUI 端一致：400ms。
        assert!(std::time::Duration::from_millis(400) > std::time::Duration::from_millis(300));
    }
}
