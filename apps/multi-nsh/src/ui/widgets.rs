//! The console's shared pieces: buttons, segmented filters, inputs, cards,
//! empty/loading states and page headers.

use std::rc::Rc;

use nsh_core::element::ImageSrc;
use nsh_core::prelude::*;

use crate::icons;
use crate::theme::{self, Palette};
use crate::ui::icon_motion::{self, Motion};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Plain,
    Accent,
    Danger,
    Ghost,
}

fn tone_colors(tone: Tone, palette: &Palette) -> (Hsla, Hsla, Hsla) {
    let clear = Hsla::from(nsh_core::color::rgba(0x00000000));
    match tone {
        Tone::Plain => (palette.control, palette.ink, palette.stroke),
        Tone::Accent => (palette.accent, palette.on_accent, clear),
        Tone::Danger => (palette.danger, palette.on_danger, clear),
        Tone::Ghost => (clear, palette.ink, clear),
    }
}

/// Argus' 32px button: 1px edge, 4px radius, 13px label.
pub fn button(palette: &Palette, tone: Tone) -> View {
    let (bg, fg, border) = tone_colors(tone, palette);
    let palette = *palette;
    let hover = match tone {
        Tone::Plain => palette.control_hover,
        Tone::Ghost => palette.hover,
        Tone::Accent => theme::brighter(palette.accent),
        Tone::Danger => theme::brighter(palette.danger),
    };
    let pressed = match tone {
        Tone::Plain | Tone::Ghost => palette.press,
        Tone::Accent => palette.accent.opacity(0.9),
        Tone::Danger => palette.danger.opacity(0.9),
    };
    let mut button = view()
        .relative()
        .h(px(32.))
        .px(px(12.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .gap(px(6.))
        .rounded(px(4.))
        .border_1()
        .border_color(border)
        .bg(bg)
        .text_color(fg)
        .text_size(palette.font(13.))
        .font_weight(FontWeight::NORMAL)
        .whitespace_nowrap()
        .cursor_pointer()
        .hover(move |style| style.bg(hover))
        .active(move |style| style.bg(pressed));
    if tone == Tone::Plain {
        button = button.child(control_edge(&palette));
    }
    button
}

/// The 1px stronger bottom edge of plain controls.
pub fn control_edge(palette: &Palette) -> View {
    view()
        .absolute()
        .left(px(3.))
        .right(px(3.))
        .bottom(px(-1.))
        .h(px(1.))
        .bg(palette.control_edge)
}

/// A button with a leading icon and a label.
pub fn icon_text_button(
    palette: &Palette,
    tone: Tone,
    target: (impl Into<String>, Motion),
    icon_src: ImageSrc,
    label: impl Into<SharedString>,
    busy: bool,
    enabled: bool,
) -> View {
    let (_, foreground, _) = tone_colors(tone, palette);
    let (control, motion) = target;
    let control: String = control.into();
    let label: SharedString = label.into();
    let play_control = control.clone();
    let mut face = button(palette, tone)
        .opacity(if enabled { 1. } else { 0.5 })
        .when(!enabled, |face| face.cursor(Cursor::NotAllowed))
        .on_mouse_enter(move |_: &MouseEvent| icon_motion::play(&play_control, motion));
    if busy {
        face = face.child(spinner(16., foreground));
    } else {
        face = face.child(icon_motion::moving_icon(
            &control, icon_src, 16., None, motion,
        ));
    }
    face.child(text(label))
}

/// A square 32px icon button.
pub fn icon_button(
    palette: &Palette,
    tone: Tone,
    control: impl Into<String>,
    motion: Motion,
    icon_src: ImageSrc,
    color: Option<Hsla>,
) -> View {
    let control: String = control.into();
    let play_control = control.clone();
    button(palette, tone)
        .w(px(32.))
        .px(px(0.))
        .on_mouse_enter(move |_: &MouseEvent| icon_motion::play(&play_control, motion))
        .child(icon_motion::moving_icon(
            &control, icon_src, 16., color, motion,
        ))
}

/// A 32px tool button; `toggled` paints the icon with the accent color.
pub fn tool_button(
    palette: &Palette,
    control: impl Into<String>,
    motion: Motion,
    icon_src: ImageSrc,
    busy: bool,
    toggled: bool,
) -> View {
    let control: String = control.into();
    let play_control = control.clone();
    let face = button(palette, Tone::Plain)
        .w(px(32.))
        .px(px(0.))
        .on_mouse_enter(move |_: &MouseEvent| icon_motion::play(&play_control, motion));
    if busy {
        face.child(spinner(16., palette.ink))
    } else {
        face.child(icon_motion::moving_icon(
            &control,
            icon_src,
            16.,
            toggled.then_some(palette.accent),
            motion,
        ))
    }
}

pub fn dot(color: Hsla, size: f32) -> View {
    view()
        .w(px(size))
        .h(px(size))
        .rounded(px(size / 2.))
        .bg(color)
        .flex_shrink_0()
}

/// The page's single-line header: 20px display title, 12px subtitle and
/// the page's actions on the right.
pub fn page_header(
    palette: &Palette,
    title: impl Into<SharedString>,
    subtitle: impl Into<SharedString>,
    actions: impl IntoElement,
) -> View {
    let title: SharedString = title.into();
    let subtitle: SharedString = subtitle.into();
    view()
        .h(px(32.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(16.))
        .child(
            view()
                .min_w(px(0.))
                .flex()
                .items_baseline()
                .gap(px(8.))
                .child(
                    text(title)
                        .flex_shrink_0()
                        .whitespace_nowrap()
                        .font_family(theme::DISPLAY)
                        .text_size(palette.font(20.))
                        .font_weight(FontWeight::NORMAL),
                )
                .child(
                    text(subtitle)
                        .min_w(px(0.))
                        .overflow_hidden()
                        .truncate()
                        .text_size(palette.font(12.))
                        .text_color(palette.muted),
                ),
        )
        .child(view().flex_1())
        .child(actions)
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SegmentStyle {
    Full,
    WithoutCounts,
    Icons,
}

impl SegmentStyle {
    pub fn for_width(width: f32, scale: f32) -> Self {
        if width >= theme::SEGMENT_FULL_WIDTH * scale {
            Self::Full
        } else if width >= theme::SEGMENT_WITHOUT_COUNTS_WIDTH * scale {
            Self::WithoutCounts
        } else {
            Self::Icons
        }
    }

    pub fn shows_label(self) -> bool {
        self != Self::Icons
    }

    pub fn shows_count(self) -> bool {
        self == Self::Full
    }
}

pub struct Segment {
    pub label: SharedString,
    pub icon: Option<ImageSrc>,
    pub count: Option<usize>,
    pub selected: bool,
    pub on_click: Option<Box<dyn Fn()>>,
}

impl Segment {
    pub fn new(label: impl Into<SharedString>, selected: bool) -> Self {
        Self {
            label: label.into(),
            icon: None,
            count: None,
            selected,
            on_click: None,
        }
    }

    pub fn icon(mut self, icon: ImageSrc) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn count(mut self, count: usize) -> Self {
        self.count = Some(count);
        self
    }

    pub fn on_click(mut self, f: impl Fn() + 'static) -> Self {
        self.on_click = Some(Box::new(f));
        self
    }
}

/// Argus' segmented control: a 6px track, a 4px selected pill and 26px
/// options. The pill carries the panel color and a 1px edge.
pub fn segmented(palette: &Palette, style: SegmentStyle, segments: Vec<Segment>) -> View {
    let palette = *palette;
    let mut track = view()
        .relative()
        .flex()
        .items_center()
        .gap(px(2.))
        .p(px(2.))
        .flex_shrink_0()
        .rounded(px(6.))
        .border_1()
        .border_color(palette.stroke)
        .bg(palette.layer);
    for (index, segment) in segments.into_iter().enumerate() {
        let Segment {
            label,
            icon,
            count,
            selected,
            on_click,
        } = segment;
        let control = format!("segment:{index}:{label}");
        let motion = segment_motion(&label);
        let icon_only = !style.shows_label();
        let mut option = view()
            .relative()
            .h(px(26.))
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .gap(px(6.))
            .px(px(if icon_only { 8. } else { 10. }))
            .rounded(px(4.))
            .border_1()
            .border_color(if selected {
                palette.stroke
            } else {
                Hsla::from(nsh_core::color::rgba(0x00000000))
            })
            .bg(if selected {
                palette.control_checked
            } else {
                Hsla::from(nsh_core::color::rgba(0x00000000))
            })
            .cursor_pointer()
            .whitespace_nowrap()
            .text_size(palette.font(13.))
            .text_color(if selected { palette.ink } else { palette.muted })
            .when(!selected, |option| {
                option
                    .hover(move |s| s.bg(palette.hover).text_color(palette.ink))
                    .active(move |s| s.bg(palette.press))
            })
            .when(!selected && icon.is_some(), |option| {
                let control = control.clone();
                option
                    .on_mouse_enter(move |_: &MouseEvent| icon_motion::play(&control, motion))
                    .child(view().absolute().inset(px(0.)))
            });
        if let Some(icon_src) = icon {
            option = option.child(icon_motion::moving_icon(
                &control,
                icon_src,
                16.,
                Some(if selected { palette.ink } else { palette.muted }),
                motion,
            ));
        }
        if style.shows_label() {
            option = option.child(text(label.clone()));
        }
        if let Some(count) = count
            && style.shows_count()
        {
            option = option.child(
                text(count.to_string())
                    .text_color(palette.faint)
                    .text_size(palette.font(12.)),
            );
        }
        if let Some(on_click) = on_click {
            option = option.on_press(move |_: &PressEvent| on_click());
        }
        track = track.child(option);
    }
    track
}

/// Hover motions mirror GPUI's icon semantics for the labels in this UI.
fn segment_motion(label: &str) -> Motion {
    match label {
        "Fork" => Motion::Swing(-12.),
        "落后" => Motion::Nudge(0., 2.),
        "领先" => Motion::Nudge(0., -2.),
        _ => Motion::Pop,
    }
}

/// A field label above an input.
pub fn field_label(palette: &Palette, label: &str) -> impl IntoElement {
    text(label.to_owned())
        .text_size(palette.font(11.5))
        .text_color(palette.muted)
}

/// The control face used by the titlebar search and both token fields.
/// `filled` and `focused` drive the same idle / filled / focused colors as
/// the GPUI console.
pub fn input_face(
    palette: &Palette,
    focused: Rc<dyn Fn() -> bool>,
    filled: Rc<dyn Fn() -> bool>,
    placeholder: Option<(&'static str, f32, f32)>,
    input: impl IntoElement,
) -> View {
    let palette = *palette;
    let border_filled = filled.clone();
    let bg_filled = filled.clone();
    let placeholder_filled = filled.clone();
    let edge_control = (focused.clone(), filled.clone());
    let edge_focus = focused.clone();
    let edge_filled = filled.clone();
    let mut face = view()
        .relative()
        .size_full()
        .flex()
        .items_center()
        .gap(px(9.))
        .rounded(px(4.))
        .border_1()
        .border_color(move || {
            if border_filled() {
                palette.accent.opacity(0.55)
            } else {
                palette.stroke
            }
        })
        .bg(move || {
            if bg_filled() {
                theme::mix(palette.control, palette.accent, 0.09)
            } else {
                palette.layer_strong
            }
        })
        .hover(move |s| s.bg(theme::mix(palette.layer_strong, palette.accent, 0.05)));
    if let Some((label, left, right)) = placeholder {
        // The text goes in a box of its own: `items_center` centers a flex
        // container's children, not the element itself, so a bare text node
        // would sit at the top of the face.
        face = face.child(
            view()
                .absolute()
                .top(px(0.))
                .bottom(px(0.))
                .left(px(left))
                .right(px(right))
                .flex()
                .items_center()
                .overflow_hidden()
                .pointer_events(PointerEvents::None)
                .opacity(move || {
                    if placeholder_filled() {
                        0.0_f32
                    } else {
                        1.0_f32
                    }
                })
                .child(
                    text(label.to_owned())
                        .whitespace_nowrap()
                        .text_size(palette.font(13.))
                        .line_height(px(palette.font(13.).0 * 1.25))
                        .text_color(palette.faint),
                ),
        );
    }
    face = face.child(input);
    face = face.child(control_edge(&palette).opacity(move || {
        if edge_control.0() || edge_control.1() {
            0.0_f32
        } else {
            1.0_f32
        }
    }));
    face = face.child(
        view()
            .absolute()
            .left(px(3.))
            .right(px(3.))
            .bottom(px(0.))
            .h(px(2.))
            .bg(palette.accent)
            .opacity(move || if edge_focus() { 1.0_f32 } else { 0.0_f32 }),
    );
    face = face.child(
        view()
            .absolute()
            .left(px(3.))
            .right(px(3.))
            .bottom(px(0.))
            .h(px(1.))
            .bg(palette.accent)
            .opacity(move || if edge_filled() { 1.0_f32 } else { 0.0_f32 }),
    );
    face
}

/// The small clear "x" inside a filled input.
pub fn clean_button(palette: &Palette, on_click: impl Fn() + 'static) -> View {
    let palette = *palette;
    view()
        .absolute()
        .right(px(4.))
        .top(px(4.))
        .w(px(24.))
        .h(px(24.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(4.))
        .cursor_pointer()
        .hover(move |s| s.bg(palette.hover))
        .on_press(move |_: &PressEvent| on_click())
        .child(icons::icon(icons::x(), 12., palette.faint))
}

/// The Orbit loading indicator: a thin ring with a dot inside it, turning once
/// around the ring every 1.2 s, as the GPUI baseline draws it. The shared angle
/// only turns while something is busy (`icon_motion::set_spinning`), so an idle
/// window keeps its frames.
pub fn spinner(side: f32, color: Hsla) -> View {
    let stroke = (side * 0.08).round().max(1.);
    let radius = (side - stroke) / 2.;
    let dot = radius * 0.34;
    let orbit = radius * 0.42;
    let ring = view()
        .w(px(side))
        .h(px(side))
        .flex_shrink_0()
        .relative()
        .rounded(px(side / 2.))
        .border(px(stroke))
        .border_color(color.opacity(0.28))
        .child(
            view()
                .absolute()
                .left(px(side / 2. - dot))
                .top(px(side / 2. - orbit - dot))
                .w(px(dot * 2.))
                .h(px(dot * 2.))
                .rounded(px(dot))
                .bg(color),
        );
    let Some(angle) = icon_motion::spin_angle() else {
        return ring;
    };
    ring.bind_rotate(&angle)
}

pub fn empty_state(
    palette: &Palette,
    icon_src: ImageSrc,
    title: impl Into<SharedString>,
    hint: impl Into<SharedString>,
    action: Option<View>,
) -> View {
    state_layout(
        palette,
        icons::icon(icon_src, 40., palette.faint),
        title.into(),
        hint.into(),
        action,
    )
}

pub fn loading_state(
    palette: &Palette,
    title: impl Into<SharedString>,
    hint: impl Into<SharedString>,
) -> View {
    state_layout(
        palette,
        spinner(40., palette.faint),
        title.into(),
        hint.into(),
        None,
    )
}

fn state_layout(
    palette: &Palette,
    leading: impl IntoElement,
    title: SharedString,
    hint: SharedString,
    action: Option<View>,
) -> View {
    view()
        .size_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(10.))
        .child(leading)
        .child(
            text(title)
                .text_size(palette.font(13.5))
                .font_weight(FontWeight::NORMAL),
        )
        .child(
            text(hint)
                .max_w(px(360.))
                .text_center()
                .text_size(palette.font(12.5))
                .text_color(palette.muted),
        )
        .when_some(action, |this, action| this.child(action))
}

pub fn info_row(palette: &Palette, label: &str, value: impl IntoElement) -> View {
    view()
        .flex()
        .items_start()
        .gap(px(12.))
        .py(px(5.))
        .child(
            text(label.to_owned())
                .w(px(76.))
                .flex_shrink_0()
                .text_size(palette.font(12.))
                .text_color(palette.muted),
        )
        .child(
            view()
                .flex_1()
                .min_w(px(0.))
                .text_size(palette.font(12.5))
                .child(value),
        )
}
