use std::time::{Duration, Instant};

use iced::advanced::Renderer as _;
use iced::advanced::{
    Clipboard, Layout, Shell, Widget, layout, mouse, renderer,
    widget::{Tree, tree},
};
use iced::{Border, Element, Event, Length, Rectangle, Shadow, Size};

use gfs_settings::Page;

use crate::{
    app::{App, Message, page_icon, page_label},
    icons::Icon,
    theme::{self, Palette},
    ui::widgets::{self, MotionIcon, hover_probe},
};

const PAGES: [Page; 3] = [Page::Repos, Page::Tokens, Page::Settings];

fn nav_button_style(
    palette: Palette,
    selected: bool,
) -> impl Fn(&iced::Theme, iced::widget::button::Status) -> iced::widget::button::Style {
    move |_, status| {
        let background = match status {
            iced::widget::button::Status::Hovered => Some(if selected {
                palette.hover_strong
            } else {
                palette.hover
            }),
            iced::widget::button::Status::Pressed => Some(palette.press),
            _ => selected.then_some(palette.hover_strong),
        };
        iced::widget::button::Style {
            background: background.map(Into::into),
            text_color: if selected || !matches!(status, iced::widget::button::Status::Active) {
                palette.ink
            } else {
                palette.muted
            },
            border: Border {
                radius: 4.0.into(),
                ..Default::default()
            },
            shadow: Shadow::default(),
            snap: true,
        }
    }
}

pub fn render<'a>(app: &'a App, palette: Palette) -> Element<'a, Message> {
    let width = if app.state.nav_expanded {
        theme::NAV_WIDTH
    } else {
        theme::NAV_RAIL
    };
    let items = iced::widget::column(
        PAGES
            .iter()
            .map(|&page| nav_item(app, palette, page))
            .collect::<Vec<_>>(),
    )
    .spacing(theme::ITEM_GAP)
    .width(Length::Fill);
    let indicator = NavIndicator::new(
        PAGES
            .iter()
            .position(|page| *page == app.state.page)
            .unwrap_or(0),
        palette,
        app.reduce_motion,
    );
    let nav = iced::widget::stack![items, Element::from(indicator)];
    iced::widget::container(
        iced::widget::column![
            nav_toggle(app, palette),
            nav,
            iced::widget::container(crate::ui::widgets::space(Length::Fill, Length::Fill))
                .width(Length::Fill)
                .height(Length::Fill),
            token_footer(app, palette),
        ]
        .spacing(theme::ITEM_GAP)
        .height(Length::Fill),
    )
    .width(Length::Fixed(width))
    .height(Length::Fill)
    .padding(Padding {
        top: 8.,
        right: 4.,
        bottom: 8.,
        left: 4.,
    })
    .into()
}

use iced::Padding;

fn nav_toggle<'a>(app: &'a App, palette: Palette) -> Element<'a, Message> {
    let expanded = app.state.nav_expanded;
    let content = iced::widget::row![MotionIcon::new(
        Icon::Menu,
        16.,
        palette.muted,
        app.hovered_control.as_deref() == Some("nav-toggle"),
        app.reduce_motion
    ),]
    .spacing(12.)
    .height(Length::Fill)
    .align_y(iced::alignment::Vertical::Center);
    let content: Element<'a, Message> = if expanded {
        content
            .padding(Padding {
                top: 0.,
                right: 12.,
                bottom: 0.,
                left: 12.,
            })
            .into()
    } else {
        // 收起时与 GPUI 的 justify_center 一致：图标在 40px 轨道内居中。
        iced::widget::container(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill)
            .center_y(Length::Fill)
            .into()
    };
    let button = iced::widget::button(content)
        .width(Length::Fill)
        .height(Length::Fixed(theme::ITEM_HEIGHT))
        .padding(0)
        .style(nav_button_style(palette, false))
        .on_press(Message::ToggleNav);
    let probe = hover_probe(button.into(), "nav-toggle");
    widgets::with_tooltip(
        probe,
        if expanded {
            "收起导航"
        } else {
            "展开导航"
        },
        palette,
    )
}

fn nav_item<'a>(app: &'a App, palette: Palette, page: Page) -> Element<'a, Message> {
    let selected = app.state.page == page;
    let expanded = app.state.nav_expanded;
    let control = match page {
        Page::Repos => "nav-仓库",
        Page::Tokens => "nav-令牌",
        Page::Settings => "nav-设置",
    };
    let color = if selected { palette.ink } else { palette.muted };
    let content = iced::widget::row![MotionIcon::new(
        page_icon(page),
        16.,
        color,
        app.hovered_control.as_deref() == Some(control),
        app.reduce_motion
    ),]
    .spacing(12.)
    .height(Length::Fill)
    .align_y(iced::alignment::Vertical::Center);
    let mut content = content;
    if expanded {
        content = content
            .push(widgets::text(page_label(page), 13., color))
            .padding(Padding {
                top: 0.,
                right: 12.,
                bottom: 0.,
                left: 12.,
            });
    }
    let content: Element<'a, Message> = if expanded {
        content.into()
    } else {
        iced::widget::container(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill)
            .center_y(Length::Fill)
            .into()
    };
    let button = iced::widget::button(content)
        .width(Length::Fill)
        .height(Length::Fixed(theme::ITEM_HEIGHT))
        .padding(0)
        .style(nav_button_style(palette, selected))
        .on_press(Message::SetPage(page));
    hover_probe(button.into(), control)
}

fn token_footer<'a>(app: &'a App, palette: Palette) -> Element<'a, Message> {
    let name = app.active_token_name().unwrap_or("未选择 Token");
    let expanded = app.state.nav_expanded;
    let empty = app.state.vault.tokens.is_empty();
    let content = iced::widget::row![widgets::dot(
        if app.active_token_name().is_some() {
            palette.success
        } else {
            palette.faint
        },
        7.
    ),]
    .spacing(12.)
    .height(Length::Fill)
    .align_y(iced::alignment::Vertical::Center);
    let mut content = content;
    if expanded {
        content = content
            .push(
                iced::widget::container(widgets::ellipsized_text(
                    name,
                    12.5,
                    palette.muted,
                    (theme::NAV_WIDTH - 60.).max(40.),
                ))
                .width(Length::Fill),
            )
            .padding(Padding {
                top: 0.,
                right: 12.,
                bottom: 0.,
                left: 12.,
            });
        if !empty {
            content = content.push(widgets::icon(Icon::ChevronDown, 12., palette.faint));
        }
    }
    let content: Element<'a, Message> = if expanded {
        content.into()
    } else {
        iced::widget::container(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill)
            .center_y(Length::Fill)
            .into()
    };
    let button = iced::widget::button(content)
        .width(Length::Fill)
        .height(Length::Fixed(theme::ITEM_HEIGHT))
        .padding(0)
        .style(nav_button_style(palette, false))
        .on_press(if empty {
            Message::SetPage(Page::Tokens)
        } else {
            Message::ToggleTokenMenu
        });
    hover_probe(button.into(), "nav-token-footer")
}

// ---- 导航选中指示条（220ms 滑动） -------------------------------------

struct NavIndicator {
    selected: usize,
    palette: Palette,
    still: bool,
}

impl NavIndicator {
    fn new(selected: usize, palette: Palette, still: bool) -> Self {
        Self {
            selected,
            palette,
            still,
        }
    }
}

struct IndicatorState {
    from: f32,
    to: f32,
    started: Instant,
}

fn indicator_top(index: usize) -> f32 {
    index as f32 * (theme::ITEM_HEIGHT + theme::ITEM_GAP) + 10.
}

impl Widget<Message, iced::Theme, iced::Renderer> for NavIndicator {
    fn size(&self) -> Size<Length> {
        Size::new(
            Length::Fill,
            Length::Fixed(3. * theme::ITEM_HEIGHT + 2. * theme::ITEM_GAP),
        )
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<IndicatorState>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(IndicatorState {
            from: indicator_top(self.selected),
            to: indicator_top(self.selected),
            started: Instant::now(),
        })
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &iced::Renderer,
        _limits: &layout::Limits,
    ) -> layout::Node {
        layout::Node::new(Size::new(
            3.,
            3. * theme::ITEM_HEIGHT + 2. * theme::ITEM_GAP,
        ))
    }

    fn diff(&self, tree: &mut Tree) {
        let state = tree.state.downcast_mut::<IndicatorState>();
        let target = indicator_top(self.selected);
        if (state.to - target).abs() > 0.01 {
            state.from = current_indicator(state, self.still);
            state.to = target;
            state.started = Instant::now();
        }
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        _layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _renderer: &iced::Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        _viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_ref::<IndicatorState>();
        if let Event::Window(iced::window::Event::RedrawRequested(now)) = event
            && now.saturating_duration_since(state.started) < Duration::from_millis(220)
            && !self.still
        {
            shell.request_redraw();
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
        let state = tree.state.downcast_ref::<IndicatorState>();
        let bounds = layout.bounds();
        let y = current_indicator(state, self.still);
        renderer.fill_quad(
            renderer::Quad {
                bounds: Rectangle {
                    x: bounds.x,
                    y: bounds.y + y,
                    width: 3.,
                    height: 16.,
                },
                border: Border {
                    radius: 2.0.into(),
                    ..Default::default()
                },
                shadow: Shadow::default(),
                snap: true,
            },
            self.palette.accent,
        );
        let _ = viewport;
    }
}

fn current_indicator(state: &IndicatorState, still: bool) -> f32 {
    if still {
        return state.to;
    }
    let t = (Instant::now()
        .saturating_duration_since(state.started)
        .as_secs_f32()
        / 0.22)
        .min(1.);
    let t = theme::ease_out_cubic(t);
    state.from + (state.to - state.from) * t
}

impl From<NavIndicator> for Element<'_, Message> {
    fn from(widget: NavIndicator) -> Self {
        Element::new(widget)
    }
}

#[cfg(test)]
mod tests {
    use super::indicator_top;

    #[test]
    fn indicator_tracks_item_height_and_gap() {
        assert_eq!(indicator_top(0), 10.);
        assert_eq!(indicator_top(1), 50.);
        assert_eq!(indicator_top(2), 90.);
    }
}
