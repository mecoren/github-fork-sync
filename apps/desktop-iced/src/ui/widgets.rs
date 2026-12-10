use std::{
    collections::HashMap,
    sync::{Mutex, OnceLock},
    time::{Duration, Instant},
};

use iced::advanced::Renderer as _;
use iced::advanced::{
    Clipboard, Layout, Shell, Widget, layout, mouse, renderer, svg,
    text::{self, Renderer as TextRenderer, Shaping, Wrapping},
    widget::{Tree, tree},
};
use iced::{
    Alignment, Border, Color, Element, Event, Length, Padding, Pixels, Point, Rectangle, Shadow,
    Size,
};

use crate::{app::Message, icons::Icon, theme as tokens, theme::Palette};

/// Argus 按钮的色调：默认、主色、危险、幽灵。
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Plain,
    Accent,
    Danger,
    Ghost,
}

impl Tone {
    fn colors(self, palette: Palette) -> (Color, Color, Color) {
        let clear = Color {
            a: 0.,
            ..palette.background
        };
        match self {
            Tone::Plain => (palette.control, palette.ink, palette.stroke),
            Tone::Accent => (palette.accent, palette.on_accent, clear),
            Tone::Danger => (palette.danger, palette.on_danger, clear),
            Tone::Ghost => (clear, palette.ink, clear),
        }
    }
}

pub fn text<'a>(
    content: impl iced::advanced::text::IntoFragment<'a>,
    size: f32,
    color: Color,
) -> iced::widget::Text<'a> {
    iced::widget::text(content)
        .size(tokens::font(size))
        .font(tokens::sans())
        .line_height(iced::advanced::text::LineHeight::Relative(1.4))
        .wrapping(Wrapping::None)
        .style(move |_| iced::widget::text::Style { color: Some(color) })
}

pub fn display_text<'a>(
    content: impl iced::advanced::text::IntoFragment<'a>,
    size: f32,
    color: Color,
) -> iced::widget::Text<'a> {
    iced::widget::text(content)
        .size(tokens::font(size))
        .font(tokens::display())
        .line_height(iced::advanced::text::LineHeight::Relative(1.25))
        .wrapping(Wrapping::None)
        .style(move |_| iced::widget::text::Style { color: Some(color) })
}

pub fn ellipsized_text<'a>(
    content: impl Into<String>,
    size: f32,
    color: Color,
    width: f32,
) -> iced::widget::Text<'a> {
    let content = content.into();
    let content =
        crate::table_model::ellipsize(&content, tokens::sans(), tokens::font(size), width);
    text(content, size, color)
}

pub fn icon<'a>(glyph: Icon, size: f32, color: Color) -> Element<'a, Message> {
    iced::widget::svg(glyph.handle())
        .width(Length::Fixed(size))
        .height(Length::Fixed(size))
        .style(move |_, _| iced::widget::svg::Style { color: Some(color) })
        .into()
}

/// 与 GPUI 端相同的提亮（`filter: brightness(1.08)`）。
fn brighter(color: Color) -> Color {
    tokens::brighter_accent(color)
}

fn button_style(
    palette: Palette,
    tone: Tone,
    disabled: bool,
) -> impl Fn(&iced::Theme, iced::widget::button::Status) -> iced::widget::button::Style {
    move |_, status| {
        let (bg, fg, border) = tone.colors(palette);
        // 与 GPUI 的 Button 一致：禁用只阻止交互，不改变外观，避免主色按钮
        // 变成浅色底 + 白色文字而“消失”。
        let (background, text_color, border_color) = if disabled {
            (bg, fg, border)
        } else {
            match status {
                iced::widget::button::Status::Hovered => (
                    match tone {
                        Tone::Plain => palette.control_hover,
                        Tone::Ghost => palette.hover,
                        Tone::Accent => brighter(palette.accent),
                        Tone::Danger => brighter(palette.danger),
                    },
                    fg,
                    border,
                ),
                iced::widget::button::Status::Pressed => (
                    match tone {
                        Tone::Plain | Tone::Ghost => palette.press,
                        Tone::Accent => Color {
                            a: 0.9,
                            ..palette.accent
                        },
                        Tone::Danger => Color {
                            a: 0.9,
                            ..palette.danger
                        },
                    },
                    if matches!(tone, Tone::Plain | Tone::Ghost) {
                        palette.muted
                    } else {
                        fg
                    },
                    border,
                ),
                _ => (bg, fg, border),
            }
        };
        iced::widget::button::Style {
            background: Some(background.into()),
            text_color,
            border: Border {
                color: border_color,
                width: 1.,
                radius: 4.0.into(),
            },
            shadow: Shadow::default(),
            snap: true,
        }
    }
}

/// 按钮内容底边：默认按钮底部的更强描边（`control_edge`）。
fn button_edge<'a>(palette: Palette, tone: Tone) -> Element<'a, Message> {
    let color = if tone == Tone::Plain {
        palette.control_edge
    } else {
        Color::TRANSPARENT
    };
    iced::widget::container(
        iced::widget::container(crate::ui::widgets::space(Length::Fill, Length::Fixed(1.)))
            .width(Length::Fill)
            .height(Length::Fixed(1.))
            .style(move |_| iced::widget::container::Style {
                background: Some(color.into()),
                ..Default::default()
            }),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .align_y(iced::alignment::Vertical::Bottom)
    .padding(Padding {
        top: 0.,
        right: 3.,
        bottom: 0.,
        left: 3.,
    })
    .into()
}

#[allow(clippy::too_many_arguments)]
pub fn icon_text_button<'a>(
    control: impl Into<String>,
    glyph: Icon,
    label: impl Into<String>,
    tone: Tone,
    busy: bool,
    disabled: bool,
    palette: Palette,
    hovered: bool,
    message: Message,
) -> Element<'a, Message> {
    let label: String = label.into();
    let foreground = tone.colors(palette).1;
    let leading: Element<'a, Message> = if busy {
        spinner("button-spinner", 16., foreground, false).into()
    } else {
        MotionIcon::new(glyph, 16., foreground, hovered, false).into()
    };
    let content = iced::widget::stack![
        iced::widget::row![
            leading,
            text(label.clone(), 13., foreground)
                .line_height(iced::advanced::text::LineHeight::Relative(1.25))
        ]
        .spacing(6.)
        .padding(Padding {
            top: 0.,
            right: 12.,
            bottom: 0.,
            left: 12.,
        })
        .height(Length::Fill)
        .align_y(iced::alignment::Vertical::Center),
        button_edge(palette, tone),
    ];
    let mut button = iced::widget::button(content)
        .height(Length::Fixed(32.))
        .padding(0)
        .style(button_style(palette, tone, disabled));
    if !disabled {
        button = button.on_press(message);
    }
    hover_probe(button.into(), control)
}

#[allow(clippy::too_many_arguments)]
pub fn icon_button<'a>(
    control: impl Into<String>,
    glyph: Icon,
    tone: Tone,
    disabled: bool,
    palette: Palette,
    hovered: bool,
    message: Message,
) -> Element<'a, Message> {
    let foreground = if disabled {
        palette.faint
    } else {
        tone.colors(palette).1
    };
    let content = iced::widget::stack![
        iced::widget::container(MotionIcon::new(glyph, 16., foreground, hovered, false))
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill)
            .center_y(Length::Fill),
        button_edge(palette, tone),
    ];
    let mut button = iced::widget::button(content)
        .width(Length::Fixed(32.))
        .height(Length::Fixed(32.))
        .padding(0)
        .style(button_style(palette, tone, disabled));
    if !disabled {
        button = button.on_press(message);
    }
    hover_probe(button.into(), control)
}

/// Argus 的纯文字按钮（无图标），用于对话框与简单操作。
pub fn text_button<'a>(
    control: impl Into<String>,
    label: impl Into<String>,
    tone: Tone,
    disabled: bool,
    palette: &Palette,
    message: Message,
) -> Element<'a, Message> {
    let palette = *palette;
    let label: String = label.into();
    let foreground = tone.colors(palette).1;
    let content = iced::widget::stack![
        iced::widget::container(text(label.clone(), 13., foreground))
            .width(Length::Shrink)
            .height(Length::Fill)
            .align_x(iced::alignment::Horizontal::Center)
            .align_y(iced::alignment::Vertical::Center)
            .padding(Padding {
                top: 0.,
                right: 12.,
                bottom: 0.,
                left: 12.,
            }),
        button_edge(palette, tone),
    ];
    let mut button = iced::widget::button(content)
        .width(Length::Shrink)
        .height(Length::Fixed(32.))
        .padding(0)
        .style(button_style(palette, tone, disabled));
    if !disabled {
        button = button.on_press(message);
    }
    hover_probe(button.into(), control)
}

#[allow(clippy::too_many_arguments)]
pub fn tool_button<'a>(
    control: impl Into<String>,
    glyph: Icon,
    loading: bool,
    toggled: bool,
    disabled: bool,
    palette: Palette,
    hovered: bool,
    message: Message,
) -> Element<'a, Message> {
    let color = if toggled { palette.accent } else { palette.ink };
    let indicator: Element<'a, Message> = if loading {
        spinner("tool-spinner", 16., color, false).into()
    } else {
        MotionIcon::new(glyph, 16., color, hovered, false).into()
    };
    let content = iced::widget::stack![
        iced::widget::container(indicator)
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill)
            .center_y(Length::Fill),
        button_edge(palette, Tone::Plain),
    ];
    let mut button = iced::widget::button(content)
        .width(Length::Fixed(32.))
        .height(Length::Fixed(32.))
        .padding(0)
        .style(button_style(palette, Tone::Plain, disabled));
    if !disabled {
        button = button.on_press(message);
    }
    hover_probe(button.into(), control)
}

pub fn hover_probe<'a>(
    content: Element<'a, Message>,
    control: impl Into<String>,
) -> Element<'a, Message> {
    let control: String = control.into();
    let enter = control.clone();
    iced::widget::mouse_area(content)
        .on_enter(Message::HoverControl(enter, true))
        .on_exit(Message::HoverControl(control, false))
        .into()
}

pub fn with_tooltip<'a>(
    content: Element<'a, Message>,
    label: impl Into<String>,
    palette: Palette,
) -> Element<'a, Message> {
    iced::widget::tooltip(
        content,
        text(label.into(), 12., palette.ink),
        iced::widget::tooltip::Position::Top,
    )
    .gap(6.)
    .padding(6.)
    .delay(Duration::from_millis(400))
    .style(move |_| iced::widget::container::Style {
        background: Some(palette.flyout.into()),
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
        ..Default::default()
    })
    .into()
}

/// Argus 的输入框面：32px 高、4px 圆角；空闲为白色层面 + 更强底边，
/// 聚焦为 2px accent 底边，有内容时为 accent 描边 + 淡 accent 面。
pub fn input_face<'a>(
    palette: Palette,
    focused: bool,
    filled: bool,
    content: Element<'a, Message>,
    hint: Option<Element<'a, Message>>,
) -> Element<'a, Message> {
    let (border, background) = if filled {
        (
            Color {
                a: 0.55,
                ..palette.accent
            },
            tokens::mix(palette.control, palette.accent, 0.09),
        )
    } else {
        (palette.stroke, palette.layer_strong)
    };
    let edge = if focused {
        Some((palette.accent, 2.))
    } else if filled {
        Some((palette.accent, 1.))
    } else {
        None
    };
    let mut layers = iced::widget::stack![content];
    if let Some(hint) = hint {
        layers = layers.push(
            iced::widget::container(hint)
                .width(Length::Fill)
                .height(Length::Fill)
                .align_x(iced::alignment::Horizontal::Right)
                .align_y(iced::alignment::Vertical::Center)
                .padding(Padding {
                    top: 0.,
                    right: 7.,
                    bottom: 0.,
                    left: 0.,
                }),
        );
    }
    layers = layers.push(match edge {
        Some((color, width)) => accent_edge(color, width),
        None => control_edge(palette),
    });
    iced::widget::container(layers.clip(true))
        .width(Length::Fill)
        .height(Length::Fixed(32.))
        .style(move |_| iced::widget::container::Style {
            background: Some(background.into()),
            border: Border {
                color: border,
                width: 1.,
                radius: 4.0.into(),
            },
            ..Default::default()
        })
        .into()
}

pub fn text_input_style(
    palette: Palette,
) -> impl Fn(&iced::Theme, iced::widget::text_input::Status) -> iced::widget::text_input::Style {
    move |_, _| iced::widget::text_input::Style {
        background: Color::TRANSPARENT.into(),
        border: Border::default(),
        icon: palette.muted,
        placeholder: palette.faint,
        value: palette.ink,
        selection: Color {
            a: 0.3,
            ..palette.accent
        },
    }
}

#[allow(clippy::too_many_arguments)]
pub fn wide_icon_text_button<'a>(
    control: impl Into<String>,
    glyph: Icon,
    label: impl Into<String>,
    tone: Tone,
    busy: bool,
    disabled: bool,
    palette: Palette,
    hovered: bool,
    message: Message,
) -> Element<'a, Message> {
    let label: String = label.into();
    let foreground = tone.colors(palette).1;
    let leading: Element<'a, Message> = if busy {
        spinner("wide-button-spinner", 16., foreground, false).into()
    } else {
        MotionIcon::new(glyph, 16., foreground, hovered, false).into()
    };
    let inner = iced::widget::row![
        leading,
        text(label.clone(), 13., foreground)
            .line_height(iced::advanced::text::LineHeight::Relative(1.25))
    ]
    .spacing(6.)
    .height(Length::Shrink)
    .align_y(iced::alignment::Vertical::Center);
    let content = iced::widget::stack![
        iced::widget::container(inner)
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill)
            .center_y(Length::Fill)
            .padding(Padding {
                top: 0.,
                right: 12.,
                bottom: 0.,
                left: 12.,
            }),
        button_edge(palette, tone),
    ];
    let mut button = iced::widget::button(content)
        .width(Length::Fill)
        .height(Length::Fixed(32.))
        .padding(0)
        .style(button_style(palette, tone, disabled));
    if !disabled {
        button = button.on_press(message);
    }
    hover_probe(button.into(), control)
}

pub fn space(width: impl Into<Length>, height: impl Into<Length>) -> iced::widget::Space {
    iced::widget::Space::new().width(width).height(height)
}

pub fn dot<'a>(color: Color, size: f32) -> Element<'a, Message> {
    iced::widget::container(crate::ui::widgets::space(
        Length::Fixed(size),
        Length::Fixed(size),
    ))
    .width(Length::Fixed(size))
    .height(Length::Fixed(size))
    .style(move |_| iced::widget::container::Style {
        background: Some(color.into()),
        border: Border {
            radius: (size / 2.).into(),
            ..Default::default()
        },
        ..Default::default()
    })
    .into()
}

pub fn card<'a>(
    content: impl Into<Element<'a, Message>>,
    palette: Palette,
) -> Element<'a, Message> {
    iced::widget::container(content)
        .width(Length::Fill)
        .style(move |_| iced::widget::container::Style {
            background: Some(palette.layer.into()),
            border: Border {
                color: palette.stroke,
                width: 1.,
                radius: tokens::CARD_RADIUS.into(),
            },
            ..Default::default()
        })
        .into()
}

/// Argus 的页面栏：单行 32px，20px display 标题与副标题同行，右侧放工具按钮。
pub fn page_header<'a>(
    palette: Palette,
    title: impl Into<String>,
    subtitle: impl Into<String>,
    actions: Element<'a, Message>,
) -> Element<'a, Message> {
    let title = title.into();
    let subtitle = subtitle.into();
    iced::widget::row![
        iced::widget::row![
            display_text(title, 20., palette.ink),
            text(subtitle, 12., palette.muted),
        ]
        .spacing(8.)
        .align_y(iced::alignment::Vertical::Center),
        iced::widget::space::horizontal(),
        actions,
    ]
    .spacing(16.)
    .height(Length::Fixed(32.))
    .align_y(iced::alignment::Vertical::Center)
    .into()
}

pub fn loading_state<'a>(
    palette: Palette,
    title: impl Into<String>,
    hint: impl Into<String>,
    still: bool,
) -> Element<'a, Message> {
    state_layout(
        palette,
        spinner("page-loading", 40., palette.faint, still).into(),
        title.into(),
        hint.into(),
        None,
    )
}

pub fn empty_state<'a>(
    palette: Palette,
    glyph: Icon,
    title: impl Into<String>,
    hint: impl Into<String>,
    action: Option<Element<'a, Message>>,
) -> Element<'a, Message> {
    state_layout(
        palette,
        icon(glyph, 40., palette.faint),
        title.into(),
        hint.into(),
        action,
    )
}

fn state_layout<'a>(
    palette: Palette,
    leading: Element<'a, Message>,
    title: String,
    hint: String,
    action: Option<Element<'a, Message>>,
) -> Element<'a, Message> {
    let mut column = iced::widget::column![
        leading,
        text(title, 13.5, palette.ink),
        text(hint, 12.5, palette.muted).align_x(Alignment::Center),
    ]
    .spacing(10.)
    .width(Length::Fill)
    .align_x(Alignment::Center);
    if let Some(action) = action {
        column = column.push(action);
    }
    iced::widget::container(column)
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x(Length::Fill)
        .center_y(Length::Fill)
        .into()
}

pub fn info_row<'a>(
    palette: Palette,
    label: impl Into<String>,
    value: impl Into<Element<'a, Message>>,
) -> Element<'a, Message> {
    let label = label.into();
    iced::widget::row![
        iced::widget::container(text(label, 12., palette.muted)).width(Length::Fixed(76.)),
        iced::widget::container(value.into()).width(Length::Fill),
    ]
    .spacing(12.)
    .align_y(iced::alignment::Vertical::Top)
    .padding(Padding {
        top: 5.,
        right: 0.,
        bottom: 5.,
        left: 0.,
    })
    .into()
}

pub fn accent_edge<'a>(color: Color, width: f32) -> Element<'a, Message> {
    iced::widget::container(
        iced::widget::container(crate::ui::widgets::space(
            Length::Fill,
            Length::Fixed(width),
        ))
        .width(Length::Fill)
        .height(Length::Fixed(width))
        .style(move |_| iced::widget::container::Style {
            background: Some(color.into()),
            ..Default::default()
        }),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .align_y(iced::alignment::Vertical::Bottom)
    .padding(Padding {
        top: 0.,
        right: 3.,
        bottom: 0.,
        left: 3.,
    })
    .into()
}

pub fn control_edge<'a>(palette: Palette) -> Element<'a, Message> {
    accent_edge(palette.control_edge, 1.)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pill {
    pub left: f32,
    pub width: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SegmentStyle {
    Full,
    WithoutCounts,
    Icons,
}

impl SegmentStyle {
    pub fn shows_label(self) -> bool {
        !matches!(self, Self::Icons)
    }

    pub fn shows_count(self) -> bool {
        matches!(self, Self::Full)
    }
}

pub fn segment_style(table_width: f32) -> SegmentStyle {
    let scale = tokens::font(13.) / 13.;
    if table_width >= gfs_state::layout::SEGMENT_FULL_WIDTH * scale {
        SegmentStyle::Full
    } else if table_width >= gfs_state::layout::SEGMENT_WITHOUT_COUNTS_WIDTH * scale {
        SegmentStyle::WithoutCounts
    } else {
        SegmentStyle::Icons
    }
}

#[derive(Clone)]
pub struct SegmentOption {
    pub label: String,
    pub icon: Option<Icon>,
    pub count: Option<usize>,
    pub selected: bool,
    pub message: Message,
}

impl SegmentOption {
    pub fn new(label: impl Into<String>, selected: bool, message: Message) -> Self {
        Self {
            label: label.into(),
            icon: None,
            count: None,
            selected,
            message,
        }
    }

    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn count(mut self, count: usize) -> Self {
        self.count = Some(count);
        self
    }
}

struct SegmentedState {
    slide: Slide,
    hover: Option<usize>,
    /// 每个选项各自播放一次悬浮动效；离开或移到相邻项不会打断未完成的播放。
    plays: Vec<Option<Instant>>,
    tooltip: Option<usize>,
}

struct Slide {
    selected: usize,
    generation: u64,
    from: Option<Pill>,
    to: Option<Pill>,
    started: Option<Instant>,
}

impl Default for SegmentedState {
    fn default() -> Self {
        Self {
            slide: Slide {
                selected: 0,
                generation: 0,
                from: None,
                to: None,
                started: None,
            },
            hover: None,
            plays: Vec::new(),
            tooltip: None,
        }
    }
}

pub struct Segmented<'a> {
    pub control: &'static str,
    pub style: SegmentStyle,
    pub options: Vec<SegmentOption>,
    pub palette: Palette,
    pub still: bool,
    _marker: std::marker::PhantomData<&'a ()>,
}

impl<'a> Segmented<'a> {
    pub fn new(
        control: &'static str,
        style: SegmentStyle,
        options: Vec<SegmentOption>,
        palette: Palette,
        still: bool,
    ) -> Self {
        Self {
            control,
            style,
            options,
            palette,
            still,
            _marker: std::marker::PhantomData,
        }
    }

    fn metrics(&self) -> (Vec<(f32, f32)>, f32, f32) {
        let pad = if self.style.shows_label() { 10. } else { 8. };
        let gap = 2.;
        let mut x = 2.;
        let mut items = Vec::with_capacity(self.options.len());
        for option in &self.options {
            let mut width = pad * 2.;
            if let Some(icon) = option.icon {
                let _ = icon;
                width += 16.;
                if self.style.shows_label() {
                    width += 6.;
                }
            }
            if self.style.shows_label() {
                width += crate::table_model::measure_text(
                    &option.label,
                    tokens::sans(),
                    tokens::font(13.),
                );
            }
            if let Some(count) = option.count
                && self.style.shows_count()
            {
                width += 6.
                    + crate::table_model::measure_text(
                        &count.to_string(),
                        tokens::sans(),
                        tokens::font(13.),
                    );
            }
            items.push((x, width));
            x += width + gap;
        }
        let width = x + 2. - if items.is_empty() { 0. } else { gap };
        // 与 GPUI 一致：轨道 = 2px 内边距 + 26px 选项 + 2px 内边距。
        (items, width, 30.)
    }

    fn geometry(&self) -> Option<Pill> {
        let selected = self.options.iter().position(|option| option.selected)?;
        let (items, _, _) = self.metrics();
        let (left, width) = *items.get(selected)?;
        Some(Pill { left, width })
    }

    fn option_at(&self, x: f32) -> Option<usize> {
        let (items, _, _) = self.metrics();
        items.iter().enumerate().find_map(|(index, (left, width))| {
            (x >= *left - 2. && x <= left + width + 2.).then_some(index)
        })
    }
}

impl<'a> Widget<Message, iced::Theme, iced::Renderer> for Segmented<'a> {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Shrink, Length::Shrink)
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<SegmentedState>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(SegmentedState::default())
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &iced::Renderer,
        _limits: &layout::Limits,
    ) -> layout::Node {
        let (_, width, height) = self.metrics();
        layout::Node::new(Size::new(width, height))
    }

    fn diff(&self, tree: &mut Tree) {
        let state = tree.state.downcast_mut::<SegmentedState>();
        state.plays.resize(self.options.len(), None);
        if self.still {
            state.plays.fill(None);
        }
        let selected = self
            .options
            .iter()
            .position(|option| option.selected)
            .unwrap_or(0);
        let geometry = self.geometry();
        if state.slide.selected != selected {
            state.slide.from = state.slide.to;
            state.slide.selected = selected;
            state.slide.generation += 1;
            state.slide.started = Some(Instant::now());
        }
        if geometry.is_some() {
            state.slide.to = geometry;
        }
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
        let state = tree.state.downcast_mut::<SegmentedState>();
        match event {
            Event::Mouse(mouse::Event::CursorMoved { position }) => {
                let hover = if bounds.contains(*position) {
                    self.option_at(position.x - bounds.x)
                } else {
                    None
                };
                if hover != state.hover {
                    state.hover = hover;
                    // 只记录新进入选项的播放起点；未完成的旧播放继续走完。
                    if let Some(index) = hover
                        && !self.still
                        && self
                            .options
                            .get(index)
                            .is_some_and(|option| !option.selected && option.icon.is_some())
                    {
                        state.plays.resize(self.options.len(), None);
                        state.plays[index] = Some(Instant::now());
                    }
                    shell.request_redraw();
                    if self.style != SegmentStyle::Full {
                        let tooltip = hover.and_then(|index| {
                            let option = self.options.get(index)?;
                            let tip = match option.count {
                                Some(count) => format!("{} {count}", option.label),
                                None => option.label.clone(),
                            };
                            let (items, _, _) = self.metrics();
                            let (left, width) = *items.get(index)?;
                            Some((
                                tip,
                                Point::new(bounds.x + left + width / 2., bounds.y + bounds.height),
                            ))
                        });
                        if let Some((tip, anchor)) = tooltip {
                            shell.publish(Message::TooltipRequest(Some(
                                crate::ui::table::TableTooltip { text: tip, anchor },
                            )));
                        } else if state.tooltip.is_some() {
                            shell.publish(Message::TooltipRequest(None));
                        }
                        state.tooltip = hover;
                    }
                }
            }
            Event::Mouse(mouse::Event::CursorLeft) => {
                state.hover = None;
                if state.tooltip.take().is_some() {
                    shell.publish(Message::TooltipRequest(None));
                }
                shell.request_redraw();
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                if let Some(position) = cursor.position()
                    && bounds.contains(position)
                    && let Some(index) = self.option_at(position.x - bounds.x)
                    && let Some(option) = self.options.get(index)
                {
                    shell.publish(option.message.clone());
                    shell.capture_event();
                }
            }
            Event::Window(iced::window::Event::RedrawRequested(now)) => {
                let mut animating = false;
                if let Some(started) = state.slide.started {
                    if now.saturating_duration_since(started) < Duration::from_millis(250) {
                        animating = true;
                    } else {
                        state.slide.started = None;
                        state.slide.from = None;
                    }
                }
                for (index, play) in state.plays.iter_mut().enumerate() {
                    let Some(started) = *play else {
                        continue;
                    };
                    let duration = self
                        .options
                        .get(index)
                        .and_then(|option| option.icon)
                        .map_or(Duration::ZERO, |glyph| Motion::of(glyph).duration());
                    if now.saturating_duration_since(started) < duration {
                        animating = true;
                    } else {
                        *play = None;
                    }
                }
                if animating {
                    shell.request_redraw();
                }
            }
            _ => {}
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        let state = tree.state.downcast_ref::<SegmentedState>();
        let _ = state;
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
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let clip = crate::ui::clip_rect(bounds, *viewport);
        let palette = self.palette;
        let state = tree.state.downcast_ref::<SegmentedState>();
        let (items, _, _) = self.metrics();
        let now = Instant::now();
        renderer.with_layer(clip, |renderer| {
            // 轨道。
            renderer.fill_quad(
                renderer::Quad {
                    bounds,
                    border: Border {
                        color: palette.stroke,
                        width: 1.,
                        radius: 6.0.into(),
                    },
                    shadow: Shadow::default(),
                    snap: true,
                },
                palette.layer,
            );
            // 胶囊。
            if let Some(to) = state.slide.to {
                let pill = if let (Some(from), Some(started)) =
                    (state.slide.from, state.slide.started)
                    && !self.still
                {
                    let t = (now.saturating_duration_since(started).as_secs_f32() / 0.25).min(1.);
                    let t = tokens::ease_move(t);
                    Pill {
                        left: from.left + (to.left - from.left) * t,
                        width: from.width + (to.width - from.width) * t,
                    }
                } else {
                    to
                };
                let rect = Rectangle {
                    x: bounds.x + pill.left - 1.,
                    y: bounds.y + 1.,
                    width: pill.width + 2.,
                    height: bounds.height - 2.,
                };
                renderer.fill_quad(
                    renderer::Quad {
                        bounds: rect,
                        border: Border {
                            color: palette.stroke,
                            width: 1.,
                            radius: 5.0.into(),
                        },
                        shadow: Shadow {
                            color: Color {
                                a: 0.08,
                                ..Color::BLACK
                            },
                            offset: iced::Vector::new(0., 1.),
                            blur_radius: 2.,
                        },
                        snap: true,
                    },
                    palette.control_checked,
                );
                renderer.fill_quad(
                    renderer::Quad {
                        bounds: Rectangle {
                            x: rect.x + 1.,
                            y: rect.y + 1.,
                            width: rect.width - 2.,
                            height: rect.height - 2.,
                        },
                        border: Border {
                            radius: 4.0.into(),
                            ..Default::default()
                        },
                        shadow: Shadow::default(),
                        snap: true,
                    },
                    palette.control_checked,
                );
            }
            // 选项。
            for (index, option) in self.options.iter().enumerate() {
                let (left, width) = items[index];
                let rect = Rectangle {
                    x: bounds.x + left,
                    y: bounds.y + 2.,
                    width,
                    height: 26.,
                };
                let selected = option.selected;
                let hovered = state.hover == Some(index);
                if hovered && !selected {
                    renderer.fill_quad(
                        renderer::Quad {
                            bounds: rect,
                            border: Border {
                                radius: 4.0.into(),
                                ..Default::default()
                            },
                            shadow: Shadow::default(),
                            snap: true,
                        },
                        palette.hover,
                    );
                }
                // 与 GPUI 一致：悬浮只把文字提亮，图标保持未选中项的颜色。
                let label_color = if selected || hovered {
                    palette.ink
                } else {
                    palette.muted
                };
                let icon_color = if selected { palette.ink } else { palette.muted };
                let mut x = rect.x + if self.style.shows_label() { 10. } else { 8. };
                if let Some(glyph) = option.icon {
                    let icon_rect = Rectangle {
                        x,
                        y: rect.center_y() - 8.,
                        width: 16.,
                        height: 16.,
                    };
                    // 播放一旦开始就完整走完，选中状态变化不打断（与 GPUI 的播放注册表一致）。
                    let pose = state
                        .plays
                        .get(index)
                        .copied()
                        .flatten()
                        .filter(|_| !self.still)
                        .map_or(Pose::REST, |started| {
                            let motion = Motion::of(glyph);
                            let t = now.saturating_duration_since(started).as_secs_f32()
                                / motion.duration().as_secs_f32().max(0.001);
                            motion.pose(t)
                        });
                    draw_icon_pose(renderer, glyph, icon_rect, icon_color, pose, clip);
                    x += 16.;
                    if self.style.shows_label() {
                        x += 6.;
                    }
                }
                if self.style.shows_label() {
                    draw_text(
                        renderer,
                        &option.label,
                        Rectangle {
                            x,
                            y: rect.y,
                            width: crate::table_model::measure_text(
                                &option.label,
                                tokens::sans(),
                                tokens::font(13.),
                            ),
                            height: rect.height,
                        },
                        tokens::font(13.),
                        label_color,
                        clip,
                    );
                    x += crate::table_model::measure_text(
                        &option.label,
                        tokens::sans(),
                        tokens::font(13.),
                    );
                    if let Some(count) = option.count
                        && self.style.shows_count()
                    {
                        x += 6.;
                        draw_text(
                            renderer,
                            &count.to_string(),
                            Rectangle {
                                x,
                                y: rect.y,
                                width: crate::table_model::measure_text(
                                    &count.to_string(),
                                    tokens::sans(),
                                    tokens::font(13.),
                                ),
                                height: rect.height,
                            },
                            tokens::font(13.),
                            palette.faint,
                            clip,
                        );
                    }
                }
            }
        });
        let _ = cursor;
    }
}

impl<'a> From<Segmented<'a>> for Element<'a, Message> {
    fn from(widget: Segmented<'a>) -> Self {
        Element::new(widget)
    }
}

fn draw_text(
    renderer: &mut iced::Renderer,
    content: &str,
    bounds: Rectangle,
    size: f32,
    color: Color,
    clip: Rectangle,
) {
    renderer.fill_text(
        iced::advanced::text::Text {
            content: content.to_owned(),
            bounds: Size::new(bounds.width.max(0.), bounds.height.max(0.)),
            size: Pixels(size),
            line_height: iced::advanced::text::LineHeight::Relative(1.4),
            font: tokens::sans(),
            align_x: text::Alignment::Left,
            align_y: iced::alignment::Vertical::Center,
            shaping: Shaping::Advanced,
            wrapping: Wrapping::None,
        },
        Point::new(bounds.x, bounds.center_y()),
        color,
        clip,
    );
}

// ---- 图标悬浮动效 -------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq)]
enum Motion {
    Spin(f32),
    Swing(f32),
    Nudge(f32, f32),
    Pop,
    Blink,
    Enter,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub scale: (f32, f32),
    pub turn: f32,
    pub shift: (f32, f32),
    pub alpha: f32,
}

impl Pose {
    pub const REST: Pose = Pose {
        scale: (1., 1.),
        turn: 0.,
        shift: (0., 0.),
        alpha: 1.,
    };
}

impl Motion {
    pub fn of(icon: Icon) -> Self {
        match icon {
            Icon::RefreshCw | Icon::RotateCcw => Self::Spin(-360.),
            Icon::Settings => Self::Spin(-60.),
            Icon::Contrast => Self::Swing(180.),
            Icon::Eye | Icon::EyeOff => Self::Blink,
            Icon::SquareArrowOutUpRight => Self::Nudge(1.5, -1.5),
            Icon::ArrowDown | Icon::ChevronDown => Self::Nudge(0., 2.),
            Icon::ArrowUp | Icon::ChevronUp => Self::Nudge(0., -2.),
            Icon::ChevronRight | Icon::Menu | Icon::PanelRight => Self::Nudge(2., 0.),
            Icon::GitFork => Self::Swing(-12.),
            Icon::Pencil | Icon::Trash => Self::Swing(-10.),
            _ => Self::Pop,
        }
    }

    fn duration(self) -> Duration {
        Duration::from_millis(match self {
            Self::Spin(degrees) if degrees.abs() >= 180. => 620,
            Self::Spin(_) => 420,
            Self::Swing(_) => 460,
            Self::Nudge(..) => 420,
            Self::Pop => 320,
            Self::Blink => 240,
            Self::Enter => 260,
        })
    }

    pub fn pose(self, t: f32) -> Pose {
        if t >= 1. {
            return Pose::REST;
        }
        let t = t.max(0.);
        match self {
            Self::Spin(degrees) => Pose {
                turn: degrees.to_radians() * (1. - tokens::ease_move(t)),
                ..Pose::REST
            },
            Self::Swing(degrees) => Pose {
                turn: degrees.to_radians() * there_and_back(t),
                ..Pose::REST
            },
            Self::Nudge(x, y) => {
                let far = there_and_back(t);
                Pose {
                    shift: (x * far, y * far),
                    ..Pose::REST
                }
            }
            Self::Pop => {
                let scale = 1. + 0.14 * there_and_back(t);
                Pose {
                    scale: (scale, scale),
                    ..Pose::REST
                }
            }
            Self::Blink => {
                let scale = 1. - 0.82 * (std::f32::consts::PI * t).sin();
                Pose {
                    scale: (1., scale),
                    ..Pose::REST
                }
            }
            Self::Enter => {
                let scale = 0.6 + 0.4 * tokens::bezier(0.34, 1.56, 0.64, 1., t);
                Pose {
                    scale: (scale, scale),
                    alpha: tokens::ease_out((t / 0.5).min(1.)),
                    ..Pose::REST
                }
            }
        }
    }
}

fn there_and_back(t: f32) -> f32 {
    (std::f32::consts::PI * tokens::ease_enter(t)).sin()
}

fn draw_icon_pose(
    renderer: &mut iced::Renderer,
    glyph: Icon,
    bounds: Rectangle,
    color: Color,
    pose: Pose,
    clip: Rectangle,
) {
    let width = bounds.width * pose.scale.0;
    let height = bounds.height * pose.scale.1;
    let rect = Rectangle {
        x: bounds.center_x() - width / 2. + pose.shift.0,
        y: bounds.center_y() - height / 2. + pose.shift.1,
        width,
        height,
    };
    use iced::advanced::svg::Renderer as _;
    renderer.draw_svg(
        svg::Svg {
            handle: glyph.handle(),
            color: Some(color),
            rotation: iced::Radians(pose.turn),
            // 透明度只走 instance opacity：颜色 alpha 会改变光栅缓存键，
            // 每帧生成一张新纹理，也会与 opacity 相乘造成双重淡出。
            opacity: pose.alpha,
        },
        rect,
        clip,
    );
}

struct MotionState {
    icon: Icon,
    active: bool,
    started: Option<Instant>,
    duration: Duration,
    entered: bool,
}

pub struct MotionIcon {
    pub icon: Icon,
    pub size: f32,
    pub color: Color,
    pub active: bool,
    pub still: bool,
}

impl MotionIcon {
    pub fn new(icon: Icon, size: f32, color: Color, active: bool, still: bool) -> Self {
        Self {
            icon,
            size,
            color,
            active,
            still,
        }
    }
}

impl Widget<Message, iced::Theme, iced::Renderer> for MotionIcon {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fixed(self.size), Length::Fixed(self.size))
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<MotionState>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(MotionState {
            icon: self.icon,
            active: self.active,
            started: None,
            duration: Duration::ZERO,
            entered: false,
        })
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &iced::Renderer,
        _limits: &layout::Limits,
    ) -> layout::Node {
        layout::Node::new(Size::new(self.size, self.size))
    }

    fn diff(&self, tree: &mut Tree) {
        let state = tree.state.downcast_mut::<MotionState>();
        if self.still {
            state.started = None;
        }
        if state.icon != self.icon {
            state.icon = self.icon;
            if !self.still {
                let motion = Motion::Enter;
                state.started = Some(Instant::now());
                state.duration = motion.duration();
                state.entered = true;
            }
        } else if self.active && !state.active && !self.still {
            let motion = Motion::of(self.icon);
            state.started = Some(Instant::now());
            state.duration = motion.duration();
            state.entered = false;
        }
        // 指针离开不打断已开始的播放：与 GPUI 一样每次悬浮完整播放一次。
        state.active = self.active;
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
        let state = tree.state.downcast_mut::<MotionState>();
        if let Event::Window(iced::window::Event::RedrawRequested(now)) = event
            && let Some(started) = state.started
        {
            if now.saturating_duration_since(started) >= state.duration {
                state.started = None;
            } else {
                shell.request_redraw();
            }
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
        let state = tree.state.downcast_ref::<MotionState>();
        let pose = state
            .started
            .map(|started| {
                let motion = if state.entered {
                    Motion::Enter
                } else {
                    Motion::of(self.icon)
                };
                let t = Instant::now()
                    .saturating_duration_since(started)
                    .as_secs_f32()
                    / state.duration.as_secs_f32().max(0.001);
                motion.pose(t)
            })
            .unwrap_or(Pose::REST);
        draw_icon_pose(
            renderer,
            self.icon,
            layout.bounds(),
            self.color,
            pose,
            // 缩放/旋转会超出图标自身的 16×16 区域；只按窗口裁剪，父级裁剪交给层。
            *viewport,
        );
    }
}

impl From<MotionIcon> for Element<'_, Message> {
    fn from(icon: MotionIcon) -> Self {
        Element::new(icon)
    }
}

// ---- Orbit 加载指示器 ---------------------------------------------------

struct SpinnerState {
    started: Instant,
}

pub struct Spinner {
    pub control: &'static str,
    pub side: f32,
    pub color: Color,
    pub still: bool,
}

pub fn spinner(control: &'static str, side: f32, color: Color, still: bool) -> Spinner {
    Spinner {
        control,
        side,
        color,
        still,
    }
}

impl Widget<Message, iced::Theme, iced::Renderer> for Spinner {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fixed(self.side), Length::Fixed(self.side))
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<SpinnerState>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(SpinnerState {
            started: Instant::now(),
        })
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &iced::Renderer,
        _limits: &layout::Limits,
    ) -> layout::Node {
        layout::Node::new(Size::new(self.side, self.side))
    }

    fn update(
        &mut self,
        _tree: &mut Tree,
        event: &Event,
        _layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _renderer: &iced::Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        _viewport: &Rectangle,
    ) {
        if matches!(
            event,
            Event::Window(iced::window::Event::RedrawRequested(_))
        ) && !self.still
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
        let bounds = layout.bounds();
        let clip = crate::ui::clip_rect(bounds, *viewport);
        let state = tree.state.downcast_ref::<SpinnerState>();
        let angle = if self.still {
            0.
        } else {
            state.started.elapsed().as_secs_f32() / 1.2 * std::f32::consts::TAU
        };
        let (ring, dot) = spinner_handles(self.side.round() as u32);
        use iced::advanced::svg::Renderer as _;
        renderer.draw_svg(
            svg::Svg {
                handle: ring,
                color: Some(Color {
                    a: 0.28,
                    ..self.color
                }),
                rotation: iced::Radians(0.0),
                opacity: 1.,
            },
            bounds,
            clip,
        );
        renderer.draw_svg(
            svg::Svg {
                handle: dot,
                color: Some(self.color),
                rotation: iced::Radians(angle),
                opacity: 1.,
            },
            bounds,
            clip,
        );
    }
}

impl From<Spinner> for Element<'_, Message> {
    fn from(spinner: Spinner) -> Self {
        Element::new(spinner)
    }
}

fn spinner_handles(side: u32) -> (svg::Handle, svg::Handle) {
    static HANDLES: OnceLock<Mutex<HashMap<u32, (svg::Handle, svg::Handle)>>> = OnceLock::new();
    let cache = HANDLES.get_or_init(|| Mutex::new(HashMap::new()));
    let mut cache = cache.lock().expect("spinner cache");
    cache
        .entry(side)
        .or_insert_with(|| {
            let side = side.max(8) as f32;
            let stroke = (side * 0.08).round().max(1.);
            let radius = (side - stroke) / 2.;
            let dot_radius = radius * 0.34;
            let orbit = radius * 0.42;
            let center = side / 2.;
            let ring = format!(
                r#"<svg xmlns="http://www.w3.org/2000/svg" width="{side}" height="{side}" viewBox="0 0 {side} {side}"><circle cx="{center}" cy="{center}" r="{radius}" fill="none" stroke="currentColor" stroke-width="{stroke}"/></svg>"#
            );
            let dot = format!(
                r#"<svg xmlns="http://www.w3.org/2000/svg" width="{side}" height="{side}" viewBox="0 0 {side} {side}"><circle cx="{center}" cy="{}" r="{dot_radius}" fill="currentColor"/></svg>"#,
                center - orbit
            );
            (
                svg::Handle::from_memory(ring.into_bytes()),
                svg::Handle::from_memory(dot.into_bytes()),
            )
        })
        .clone()
}

#[cfg(test)]
mod tests {
    use super::{Motion, Pose, SegmentStyle, segment_style, there_and_back};

    fn rest(pose: Pose) -> bool {
        (pose.scale.0 - 1.).abs() < 1e-4
            && (pose.scale.1 - 1.).abs() < 1e-4
            && pose.turn.abs() < 1e-4
            && pose.shift.0.abs() < 1e-4
            && pose.shift.1.abs() < 1e-4
            && pose.alpha > 0.9999
    }

    #[test]
    fn every_motion_ends_on_the_icon_at_rest() {
        let all = [
            Motion::Spin(-60.),
            Motion::Spin(-360.),
            Motion::Swing(180.),
            Motion::Nudge(2., 0.),
            Motion::Pop,
            Motion::Blink,
            Motion::Enter,
        ];
        for motion in all {
            assert_eq!(motion.pose(1.), Pose::REST, "{motion:?}");
            assert_eq!(motion.pose(1.5), Pose::REST, "{motion:?}");
        }
    }

    #[test]
    fn motions_that_go_and_return_start_at_rest() {
        assert!(there_and_back(0.).abs() < 1e-5);
        assert!(there_and_back(0.2) > 0.9);
        for motion in [
            Motion::Swing(-18.),
            Motion::Nudge(2., 0.),
            Motion::Pop,
            Motion::Blink,
        ] {
            assert!(rest(motion.pose(0.)), "{motion:?}");
            assert!(!rest(motion.pose(0.1)), "{motion:?}");
        }
    }

    #[test]
    fn segmented_style_steps_down_as_the_table_narrows() {
        assert_eq!(segment_style(1000.), SegmentStyle::Full);
        assert_eq!(segment_style(800.), SegmentStyle::WithoutCounts);
        assert_eq!(segment_style(520.), SegmentStyle::Icons);
    }

    #[test]
    fn segmented_track_height_matches_the_gpui_baseline() {
        use super::{SegmentOption, Segmented};
        let segmented = Segmented::new(
            "test",
            SegmentStyle::Full,
            vec![SegmentOption::new("全部", true, crate::app::Message::None)],
            crate::theme::Palette::build(false),
            false,
        );
        let (items, _, height) = segmented.metrics();
        // 26px 选项 + 上下各 2px：文字与悬浮底的中心都落在轨道中心。
        assert_eq!(height, 30.);
        assert_eq!(items[0].0, 2.);
    }

    #[test]
    fn blink_compresses_as_much_as_the_gpui_baseline() {
        let pose = Motion::Blink.pose(0.5);
        assert!((pose.scale.1 - 0.18).abs() < 1e-5);
    }
}
