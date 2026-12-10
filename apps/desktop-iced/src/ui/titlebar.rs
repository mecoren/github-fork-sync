use iced::advanced::Renderer as _;
use iced::advanced::{
    Clipboard, Layout, Shell, Widget, layout, mouse, renderer,
    widget::{Tree, tree},
};
use iced::{Border, Color, Element, Length, Padding, Rectangle, Shadow, Size, alignment};

use gfs_settings::Page;

use crate::{
    app::{App, Message, SEARCH_INPUT, WindowAction},
    icons::Icon,
    theme::{self, Palette},
    ui::widgets::{self, MotionIcon, Tone},
};

const CAPTION_WIDTH: f32 = 46.;
const CAPTION_HEIGHT: f32 = 32.;

pub fn render<'a>(app: &'a App, palette: Palette) -> Element<'a, Message> {
    let mut center = iced::widget::row![]
        .width(Length::Fill)
        .height(Length::Fill)
        .align_y(alignment::Vertical::Center);
    if app.state.page == Page::Repos {
        center = center
            .push(drag_region())
            .push(search_box(app, palette))
            .push(drag_region());
    } else {
        center = center.push(drag_region());
    }

    let brand = iced::widget::row![
        iced::widget::svg(Icon::GitFork.handle())
            .width(Length::Fixed(24.))
            .height(Length::Fixed(24.))
            .style(move |_, _| iced::widget::svg::Style {
                color: Some(palette.accent)
            }),
        widgets::text("GitHub Fork 同步", 14., palette.ink)
            .line_height(iced::advanced::text::LineHeight::Relative(1.25)),
        widgets::text(
            app.active_token_name().unwrap_or("未选择 Token"),
            12.,
            palette.muted
        )
        .line_height(iced::advanced::text::LineHeight::Relative(1.25)),
    ]
    .spacing(10.)
    .padding(Padding {
        top: 0.,
        right: 4.,
        bottom: 0.,
        left: 12.,
    })
    .height(Length::Fill)
    .align_y(alignment::Vertical::Center);

    iced::widget::row![
        drag_wrap(brand.into()),
        center,
        caption_cluster(app, palette),
    ]
    .height(Length::Fixed(theme::TITLEBAR_HEIGHT))
    .width(Length::Fill)
    .into()
}

fn drag_region<'a>() -> Element<'a, Message> {
    drag_wrap(
        iced::widget::container(crate::ui::widgets::space(Length::Fill, Length::Fill))
            .width(Length::Fill)
            .height(Length::Fill)
            .into(),
    )
}

fn drag_wrap<'a>(content: Element<'a, Message>) -> Element<'a, Message> {
    iced::widget::mouse_area(content)
        .on_press(Message::WindowAction(WindowAction::Drag))
        .on_double_click(Message::WindowAction(WindowAction::ToggleMaximize))
        .into()
}

fn search_box<'a>(app: &'a App, palette: Palette) -> Element<'a, Message> {
    let width = (app.window_size.width * 0.3).clamp(180., 480.);
    let filled = !app.state.query.trim().is_empty();
    let focused = app.input_focus.search;
    let empty = app.state.query.is_empty();
    let placeholder = "搜索仓库…";
    let fit = crate::table_model::measure_text(placeholder, theme::sans(), theme::font(13.))
        + 34.
        + 12.
        + 2.;
    let hint_width =
        crate::table_model::measure_text("Ctrl+F", theme::sans(), theme::font(11.)) + 10. + 2. + 8.;
    let hint = empty && !focused && width >= fit + hint_width;

    let input = iced::widget::text_input(placeholder, &app.state.query)
        .id(iced::advanced::widget::Id::new(SEARCH_INPUT))
        .on_input(Message::SearchChanged)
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
        .width(Length::Fill);

    let mut content = iced::widget::row![
        iced::widget::svg(Icon::Search.handle())
            .width(Length::Fixed(16.))
            .height(Length::Fixed(16.))
            .style(move |_, _| iced::widget::svg::Style {
                color: Some(if filled {
                    palette.accent
                } else {
                    palette.muted
                })
            }),
        input,
    ]
    .spacing(9.)
    .padding(Padding {
        top: 0.,
        right: 9.,
        bottom: 0.,
        left: 9.,
    })
    .height(Length::Fill)
    .align_y(alignment::Vertical::Center);
    if !empty {
        content = content.push(clear_button(palette));
    }

    let hint_element: Option<Element<'a, Message>> = hint.then(|| {
        let element: Element<'a, Message> = iced::widget::container(
            iced::widget::container(
                widgets::text("Ctrl+F", 11., palette.faint)
                    .line_height(iced::advanced::text::LineHeight::Relative(1.2)),
            )
            .padding(Padding {
                top: 1.,
                right: 5.,
                bottom: 1.,
                left: 5.,
            })
            .style(move |_| iced::widget::container::Style {
                border: Border {
                    color: palette.stroke_strong,
                    width: 1.,
                    radius: 3.0.into(),
                },
                ..Default::default()
            }),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(alignment::Horizontal::Right)
        .align_y(alignment::Vertical::Center)
        .padding(Padding {
            top: 0.,
            right: 7.,
            bottom: 0.,
            left: 0.,
        })
        .into();
        element
    });

    iced::widget::container(widgets::input_face(
        palette,
        focused,
        filled,
        content.into(),
        hint_element,
    ))
    .width(Length::Fixed(width))
    .into()
}

fn clear_button<'a>(palette: Palette) -> Element<'a, Message> {
    iced::widget::button(
        iced::widget::svg(Icon::X.handle())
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
            shadow: Shadow::default(),
            snap: true,
        }
    })
    .on_press(Message::ClearInput(crate::app::InputPart::Search))
    .into()
}

fn caption_cluster<'a>(app: &'a App, palette: Palette) -> Element<'a, Message> {
    let theme_toggle = {
        let content = iced::widget::container(MotionIcon::new(
            Icon::Contrast,
            16.,
            palette.ink,
            app.hovered_control.as_deref() == Some("theme-toggle"),
            app.reduce_motion,
        ))
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x(Length::Fill)
        .center_y(Length::Fill);
        let button = iced::widget::button(content)
            .width(Length::Fixed(CAPTION_WIDTH))
            .height(Length::Fixed(CAPTION_HEIGHT))
            .padding(0)
            .style(caption_style(palette, false))
            .on_press(Message::ToggleTheme);
        widgets::with_tooltip(
            widgets::hover_probe(button.into(), "theme-toggle"),
            "切换主题",
            palette,
        )
    };
    let maximized = app.window_maximized;
    let buttons = iced::widget::row![
        theme_toggle,
        caption_button(
            Icon::WindowMinimize,
            Message::WindowAction(WindowAction::Minimize),
            palette,
            false,
        ),
        caption_button(
            if maximized {
                Icon::WindowRestore
            } else {
                Icon::WindowMaximize
            },
            Message::WindowAction(WindowAction::ToggleMaximize),
            palette,
            false,
        ),
        caption_button(
            Icon::WindowClose,
            Message::WindowAction(WindowAction::Close),
            palette,
            true,
        ),
    ];
    iced::widget::column![
        buttons,
        drag_wrap(
            iced::widget::container(crate::ui::widgets::space(Length::Fill, Length::Fill))
                .width(Length::Fill)
                .height(Length::Fill)
                .into(),
        ),
    ]
    .height(Length::Fill)
    .width(Length::Fixed(CAPTION_WIDTH * 4.))
    .into()
}

fn caption_style(
    palette: Palette,
    close: bool,
) -> impl Fn(&iced::Theme, iced::widget::button::Status) -> iced::widget::button::Style {
    move |_, status| {
        let (background, text_color) = match status {
            iced::widget::button::Status::Hovered => (Some(palette.control_hover), palette.ink),
            iced::widget::button::Status::Pressed => (Some(palette.press), palette.ink),
            _ => (None, palette.ink),
        };
        let _ = close;
        iced::widget::button::Style {
            background: background.map(Into::into),
            text_color,
            border: Border::default(),
            shadow: Shadow::default(),
            snap: true,
        }
    }
}

struct CaptionButton {
    glyph: Icon,
    palette: Palette,
    close: bool,
    message: Message,
}

impl CaptionButton {
    fn new(glyph: Icon, palette: Palette, close: bool, message: Message) -> Self {
        Self {
            glyph,
            palette,
            close,
            message,
        }
    }
}

#[derive(Default)]
struct CaptionState {
    hovered: bool,
    pressed: bool,
}

impl Widget<Message, iced::Theme, iced::Renderer> for CaptionButton {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fixed(CAPTION_WIDTH), Length::Fixed(CAPTION_HEIGHT))
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<CaptionState>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(CaptionState::default())
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &iced::Renderer,
        _limits: &layout::Limits,
    ) -> layout::Node {
        layout::Node::new(Size::new(CAPTION_WIDTH, CAPTION_HEIGHT))
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &iced::Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _renderer: &iced::Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        _viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let state = tree.state.downcast_mut::<CaptionState>();
        match event {
            iced::Event::Mouse(mouse::Event::CursorMoved { .. }) => {
                let hovered = cursor.is_over(bounds);
                if hovered != state.hovered {
                    state.hovered = hovered;
                    shell.request_redraw();
                }
            }
            iced::Event::Mouse(mouse::Event::CursorLeft) => {
                if state.hovered {
                    state.hovered = false;
                    shell.request_redraw();
                }
            }
            iced::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                if cursor.is_over(bounds) {
                    state.pressed = true;
                    shell.capture_event();
                }
            }
            iced::Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                if state.pressed && cursor.is_over(bounds) {
                    state.pressed = false;
                    shell.publish(self.message.clone());
                    shell.capture_event();
                } else if state.pressed {
                    state.pressed = false;
                    shell.capture_event();
                }
            }
            _ => {}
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
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::None
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        _theme: &iced::Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_ref::<CaptionState>();
        let bounds = layout.bounds();
        let hovered = state.hovered;
        let background = if self.close && hovered {
            Some(self.palette.danger)
        } else if state.pressed {
            Some(self.palette.press)
        } else if hovered {
            Some(self.palette.control_hover)
        } else {
            None
        };
        if let Some(background) = background {
            renderer.fill_quad(
                renderer::Quad {
                    bounds,
                    border: Border::default(),
                    shadow: Shadow::default(),
                    snap: true,
                },
                background,
            );
        }
        let color = if self.close && hovered {
            self.palette.on_danger
        } else {
            self.palette.ink
        };
        crate::icons::draw(
            renderer,
            self.glyph,
            Rectangle {
                x: bounds.center_x() - 8.,
                y: bounds.center_y() - 8.,
                width: 16.,
                height: 16.,
            },
            color,
            bounds.intersection(viewport).unwrap_or(bounds),
        );
    }
}

impl From<CaptionButton> for Element<'_, Message> {
    fn from(widget: CaptionButton) -> Self {
        Element::new(widget)
    }
}

fn caption_button<'a>(
    glyph: Icon,
    message: Message,
    palette: Palette,
    close: bool,
) -> Element<'a, Message> {
    CaptionButton::new(glyph, palette, close, message).into()
}

#[allow(dead_code)]
fn unused(_: Color, _: Tone) {}
