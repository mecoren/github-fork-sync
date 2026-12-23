//! Shared Nothing-inspired controls: capsules, dot-matrix numerals, the
//! unlit-dot empty disc, checkboxes, segmented capsules and fields.

use std::rc::Rc;

use gfs_skin::StatusSymbolStyle;
use gfs_skin::dot::{DiscCell, disc_cell, glyph};
use nsh_base::{button as base_button, checkbox as base_checkbox, input as base_input, tab, tabs};
use nsh_core::element::{Input, StyleRefinement};
use nsh_core::prelude::*;

use crate::theme::{self, DISPLAY, MONO, Palette, SANS};
use crate::ui::icons::{IconName, icon};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PillVariant {
    Primary,
    Secondary,
    Danger,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IconButtonKind {
    Circle,
    Ghost,
    Paper,
}

/// Mono eyebrow label: uppercase Latin with tracking, never applied to CJK.
pub fn eyebrow(label: &'static str, p: Palette) -> impl IntoElement {
    text(label)
        .font_family(MONO)
        .font_weight(FontWeight::NORMAL)
        .text_size(p.font(9.5))
        .letter_spacing(px(1.4))
        .line_height(px(p.font(13.).0))
        .text_color(p.faint)
        .whitespace_nowrap()
}

/// Chinese page title: Light at >=24pt, normal below. Never bold.
pub fn title_text(
    content: impl IntoReactive<SharedString>,
    size: f32,
    p: Palette,
) -> impl IntoElement {
    let family = if p.header_is_labeled() { DISPLAY } else { SANS };
    let weight = if size >= 24. {
        p.weight(p.typography.page_title_weight)
    } else {
        p.weight(p.typography.detail_title_weight)
    };
    text(content)
        .font_family(family)
        .font_weight(weight)
        .text_size(p.font(size))
        .line_height(px(p.font(size).0 * 1.18))
        .text_color(p.ink)
        .whitespace_nowrap()
}

/// Chinese body/caption text: regular weight, no tracking.
pub fn body_text(
    content: impl IntoReactive<SharedString>,
    size: f32,
    color: Hsla,
    p: Palette,
) -> impl IntoElement {
    text(content)
        .font_family(SANS)
        .font_weight(FontWeight::NORMAL)
        .text_size(p.font(size))
        .line_height(px(p.font(size).0 * 1.45))
        .text_color(color)
}

/// Monospace Latin/number label or readout.
pub fn mono_text(
    content: impl IntoReactive<SharedString>,
    size: f32,
    color: Hsla,
    p: Palette,
) -> impl IntoElement {
    text(content)
        .font_family(MONO)
        .font_weight(FontWeight::NORMAL)
        .text_size(p.font(size))
        .line_height(px(p.font(size).0 * 1.35))
        .text_color(color)
        .whitespace_nowrap()
        .tabular_nums()
}

pub fn hairline(p: Palette) -> impl IntoElement {
    view().w_full().h(px(1.)).flex_shrink_0().bg(p.rule)
}

pub fn red_dot(p: Palette, size: f32) -> impl IntoElement {
    view()
        .w(px(size))
        .h(px(size))
        .rounded_full()
        .flex_shrink_0()
        .bg(p.red)
}

pub fn status_marker(kind: gfs_model::StatusKind, p: Palette) -> impl IntoElement {
    use gfs_model::StatusKind::*;
    if p.motif.status_symbol == StatusSymbolStyle::Semantic {
        let mark = match kind {
            Behind => view()
                .w(px(7.))
                .h(px(7.))
                .rounded_full()
                .flex_shrink_0()
                .bg(p.warning),
            Ahead => view()
                .w(px(7.))
                .h(px(7.))
                .rounded_full()
                .flex_shrink_0()
                .border(px(1.4))
                .border_color(p.muted),
            Latest | Synced => view()
                .w(px(6.))
                .h(px(6.))
                .rounded_full()
                .flex_shrink_0()
                .bg(p.success),
            Problem => view()
                .w(px(8.))
                .h(px(8.))
                .rounded(px(1.5))
                .flex_shrink_0()
                .border(px(1.4))
                .border_color(p.danger),
            Checking => view()
                .w(px(7.))
                .h(px(7.))
                .rounded_full()
                .flex_shrink_0()
                .border(px(1.4))
                .border_color(p.accent_ink),
            Unknown => view()
                .w(px(5.))
                .h(px(5.))
                .rounded_full()
                .flex_shrink_0()
                .bg(p.faint),
        };
        return mark.into_element();
    }
    match kind {
        Behind => view()
            .w(px(7.))
            .h(px(7.))
            .rounded_full()
            .flex_shrink_0()
            .bg(p.ink)
            .into_element(),
        Ahead => view()
            .w(px(7.))
            .h(px(7.))
            .rounded_full()
            .flex_shrink_0()
            .border(px(1.4))
            .border_color(p.ink)
            .into_element(),
        Latest | Synced => view()
            .w(px(6.))
            .h(px(6.))
            .rounded_full()
            .flex_shrink_0()
            .bg(p.muted)
            .into_element(),
        Problem => view()
            .w(px(8.))
            .h(px(8.))
            .rounded(px(1.5))
            .flex_shrink_0()
            .border(px(1.4))
            .border_color(p.ink)
            .into_element(),
        Checking => view()
            .w(px(7.))
            .h(px(7.))
            .rounded_full()
            .flex_shrink_0()
            .border(px(1.4))
            .border_color(p.muted)
            .opacity(0.75)
            .into_element(),
        Unknown => view()
            .w(px(5.))
            .h(px(5.))
            .rounded_full()
            .flex_shrink_0()
            .bg(p.faint)
            .into_element(),
    }
}

/// Pill-shaped primary/secondary/ghost/destructive button.
pub fn pill_button(
    label: impl IntoReactive<SharedString> + Clone + 'static,
    variant: PillVariant,
    mobile: bool,
    disabled: bool,
    loading: bool,
    p: Palette,
    on_press: impl Fn() + 'static,
) -> impl IntoElement {
    let height = if mobile { 42. } else { 34. };
    let pad = if mobile { 20. } else { 16. };
    let (bg, fg, hover) = match variant {
        PillVariant::Primary => (p.action, p.on_action, p.action_hover),
        PillVariant::Secondary => (p.control, p.ink, p.control_hover),
        PillVariant::Danger => (p.danger, p.on_danger, p.danger.opacity(0.85)),
    };
    let active = match variant {
        PillVariant::Primary => p.action_active,
        PillVariant::Secondary => p.press,
        PillVariant::Danger => p.danger.opacity(0.72),
    };
    let label_for_text = label.clone();
    let mut button = base_button()
        .disabled(disabled || loading)
        .on_press(on_press)
        .h(px(height))
        .px(px(pad))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(p.shape.control_radius))
        .bg(if disabled || loading {
            bg.opacity(0.4)
        } else {
            bg
        })
        .text_color(if disabled || loading {
            fg.opacity(0.7)
        } else {
            fg
        })
        .focus_visible(move |s| s.border(px(1.)).border_color(p.ink).outline(px(0.)))
        .child(
            text(label_for_text)
                .font_family(SANS)
                .font_weight(FontWeight::NORMAL)
                .text_size(p.font(if mobile { 13. } else { 12.5 }))
                .line_height(px(p.font(if mobile { 13. } else { 12.5 }).0 * 1.25))
                .text_color(if disabled || loading {
                    fg.opacity(0.7)
                } else {
                    fg
                })
                .whitespace_nowrap(),
        );
    if !disabled && !loading {
        button = button
            .hover(move |s| s.bg(hover))
            .active(move |s| s.bg(active));
    }
    button
}

/// Circular/ghost icon button.
pub fn icon_button(
    name: IconName,
    accessibility: &'static str,
    size: f32,
    kind: IconButtonKind,
    disabled: bool,
    p: Palette,
    on_press: impl Fn() + 'static,
) -> impl IntoElement {
    let (bg, hover, fg) = match kind {
        IconButtonKind::Circle => (p.tile2, p.press, p.ink),
        IconButtonKind::Ghost => (theme::clear(), p.tile2, p.muted),
        IconButtonKind::Paper => (p.action, p.action_hover, p.on_action),
    };
    let mut button = base_button()
        .disabled(disabled)
        .accessibility_label(Some(SharedString::from(accessibility)))
        .on_press(on_press)
        .w(px(size))
        .h(px(size))
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .rounded(px(p.shape.control_radius))
        .bg(if disabled { bg.opacity(0.4) } else { bg })
        .focus_visible(move |s| s.border(px(1.)).border_color(p.ink).outline(px(0.)))
        .child(icon(
            name,
            if size >= 40. { 18. } else { 16. },
            if disabled { fg.opacity(0.35) } else { fg },
        ));
    if !disabled {
        button = button
            .hover(move |s| s.bg(hover))
            .active(move |s| s.opacity(0.72));
    }
    button
}

/// 5x7 dot-matrix numeral. Only digits, `×`, `:`, `-` and `.` are rendered;
/// unlit LEDs stay visible in `off`, like the transparent back of a device.
pub fn dot_number(value: &str, dot: f32, gap: f32, on: Hsla, off: Hsla) -> impl IntoElement {
    let glyphs: Vec<[u8; 7]> = value.chars().filter_map(glyph).collect();
    let mut rows = view().flex().flex_col().gap(px(gap)).flex_shrink_0();
    for row in 0..7 {
        let mut line = view().flex().items_center().flex_shrink_0();
        for (index, bits) in glyphs.iter().enumerate() {
            if index > 0 {
                line = line.child(view().w(px(gap * 2.)).h(px(dot)));
            }
            let mut glyph_row = view().flex().items_center().gap(px(gap)).flex_shrink_0();
            for col in 0..5 {
                let lit = bits[row] & (1 << (4 - col)) != 0;
                glyph_row = glyph_row.child(
                    view()
                        .w(px(dot))
                        .h(px(dot))
                        .rounded_full()
                        .flex_shrink_0()
                        .bg(if lit { on } else { off }),
                );
            }
            line = line.child(glyph_row);
        }
        rows = rows.child(line);
    }
    rows
}

/// Empty state: a disc of unlit LEDs with a single red dot at its centre.
pub fn empty_disc(p: Palette, scale: f32) -> impl IntoElement {
    let dot = 4.0 * scale;
    let gap = 2.0 * scale;
    let mut grid = view().flex().flex_col().gap(px(gap)).flex_shrink_0();
    for y in 0..9_i32 {
        let mut row = view().flex().gap(px(gap)).flex_shrink_0();
        for x in 0..9_i32 {
            let color = match disc_cell(x, y) {
                DiscCell::Red => p.red,
                DiscCell::Off => p.dot_off,
                DiscCell::Empty => theme::clear(),
            };
            row = row.child(
                view()
                    .w(px(dot))
                    .h(px(dot))
                    .rounded_full()
                    .flex_shrink_0()
                    .bg(color),
            );
        }
        grid = grid.child(row);
    }
    grid
}

/// Empty/placeholder art: dot disc for Nothing, a quiet line icon otherwise.
pub fn empty_visual(p: Palette, scale: f32) -> impl IntoElement {
    if p.empty_is_dot_disc() {
        empty_disc(p, scale).into_element()
    } else {
        view()
            .w(px(52.))
            .h(px(52.))
            .flex_shrink_0()
            .rounded_full()
            .border(px(1.))
            .border_color(p.rule)
            .bg(p.tile)
            .flex()
            .items_center()
            .justify_center()
            .child(icon(IconName::Repos, 22., p.faint))
            .into_element()
    }
}

/// Custom-drawn checkbox built on nsh/base's accessible Checkbox.
pub fn checkbox<C, I>(
    p: Palette,
    checked: C,
    indeterminate: I,
    on_change: impl Fn(bool) + 'static,
) -> impl IntoElement
where
    C: Fn() -> bool + Clone + 'static,
    I: Fn() -> bool + Clone + 'static,
{
    let checked_prop = checked.clone();
    let indeterminate_prop = indeterminate.clone();
    let checked_mark = checked.clone();
    let indeterminate_mark = indeterminate.clone();
    let indeterminate_dash = indeterminate.clone();
    let checked_bg = checked.clone();
    let indeterminate_bg = indeterminate;
    let show_check = move || checked_mark() && !indeterminate_mark();
    let show_dash = move || indeterminate_dash();
    let checked_style = move || {
        if checked_bg() || indeterminate_bg() {
            p.action
        } else {
            theme::clear()
        }
    };
    base_checkbox()
        .checked(checked_prop)
        .indeterminate(indeterminate_prop)
        .hit_slop(EdgeInsets::all(px(6.)))
        .on_change(move |next: &bool| on_change(*next))
        .flex()
        .items_center()
        .justify_center()
        .indicator_style(move |s: StyleRefinement| {
            let mut s = s
                .w(px(16.))
                .h(px(16.))
                .rounded(px(p.shape.checkbox_radius))
                .border(px(1.25))
                .border_color(p.muted)
                .bg(checked_style());
            s = s.checked(move |s| s.bg(p.action).border_color(p.action));
            s
        })
        .indicator(
            view()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .child(
                    view()
                        .opacity(move || if show_check() { 1.0_f32 } else { 0.0_f32 })
                        .child(icon(IconName::Check, 11., p.on_action)),
                )
                .child(
                    view()
                        .absolute()
                        .w(px(8.))
                        .h(px(1.6))
                        .rounded_full()
                        .bg(p.on_action)
                        .opacity(move || if show_dash() { 1.0_f32 } else { 0.0_f32 }),
                ),
        )
}

/// Segmented two-or-more choice: white capsule indicator over a tile track.
pub fn segmented(
    p: Palette,
    items: Vec<(String, String)>,
    selected: String,
    on_change: impl Fn(String) + 'static,
    expand: bool,
    mobile: bool,
) -> impl IntoElement {
    let on_change: Rc<dyn Fn(String)> = Rc::new(on_change);
    let height = if mobile { 34. } else { 30. };
    let mut list = tabs()
        .orientation(nsh_core::geometry::Axis::Horizontal)
        .flex()
        .flex_row()
        .items_center()
        .p(px(3.))
        .rounded(px(p.shape.segment_track_radius))
        .bg(p.components.choice_track)
        .indicator_style(move |s: StyleRefinement| {
            s.top(px(3.))
                .bottom(px(3.))
                .rounded(px(p.shape.segment_pill_radius))
                .bg(p.components.choice_pill)
                .border(px(1.))
                .border_color(p.components.choice_pill_border)
        });
    for (value, label) in items {
        let active = value == selected;
        let cb = on_change.clone();
        let next = value.clone();
        let mut item = tab()
            .selected(active)
            .on_press(move |_: &()| cb(next.clone()))
            .h(px(height))
            .px(px(if mobile { 15. } else { 13. }))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(p.shape.segment_pill_radius))
            .child(
                text(label)
                    .font_family(SANS)
                    .font_weight(FontWeight::NORMAL)
                    .text_size(p.font(if mobile { 12.5 } else { 12. }))
                    .line_height(px(p.font(if mobile { 12.5 } else { 12. }).0 * 1.25))
                    .text_color(if active {
                        p.components.choice_pill_text
                    } else {
                        p.components.choice_text
                    })
                    .whitespace_nowrap(),
            );
        item = if expand {
            item.flex_1()
        } else {
            item.flex_shrink_0()
        };
        list = list.child(item);
    }
    list
}

/// Filter capsules: selected = white pill/black text, unselected = tile pill.
pub fn filter_chips(
    p: Palette,
    items: Vec<(String, String)>,
    selected: String,
    on_change: impl Fn(String) + 'static,
    mobile: bool,
) -> impl IntoElement {
    let on_change: Rc<dyn Fn(String)> = Rc::new(on_change);
    let height = if mobile { 36. } else { 32. };
    let mut list = tabs()
        .orientation(nsh_core::geometry::Axis::Horizontal)
        .flex()
        .flex_row()
        .items_center()
        .gap(px(6.))
        .indicator_style(move |s: StyleRefinement| {
            s.top(px(0.))
                .bottom(px(0.))
                .rounded(px(p.shape.segment_pill_radius))
                .bg(p.components.choice_pill)
        });
    for (value, label) in items {
        let active = value == selected;
        let cb = on_change.clone();
        let next = value.clone();
        let item = tab()
            .selected(active)
            .on_press(move |_: &()| cb(next.clone()))
            .h(px(height))
            .px(px(14.))
            .flex()
            .items_center()
            .justify_center()
            .flex_shrink_0()
            .rounded(px(p.shape.segment_pill_radius))
            .bg(if active {
                theme::clear()
            } else {
                p.components.choice_track
            })
            .child(
                text(label)
                    .font_family(SANS)
                    .font_weight(FontWeight::NORMAL)
                    .text_size(p.font(if mobile { 12.5 } else { 12. }))
                    .line_height(px(p.font(if mobile { 12.5 } else { 12. }).0 * 1.25))
                    .text_color(if active {
                        p.components.choice_pill_text
                    } else {
                        p.components.choice_text
                    })
                    .whitespace_nowrap(),
            );
        list = list.child(item);
    }
    list
}

/// Capsule single-line input styled for the app.
pub fn field_input(p: Palette, placeholder: &'static str, mobile: bool) -> Input {
    base_input()
        .placeholder(placeholder)
        .placeholder_color(p.faint)
        .caret_color(p.ink)
        .selection_color(p.ink.opacity(0.25))
        .font_family(SANS)
        .text_size(p.font(if mobile { 14. } else { 13. }))
        .text_color(p.ink)
        .h(px(if mobile { 44. } else { 38. }))
        .w_full()
        .px(px(16.))
        .rounded(px(p.shape.control_radius))
        .bg(p.components.input_bg)
        .border(px(1.))
        .border_color(p.components.input_border)
        .focus(move |s| s.border_color(p.components.input_focus_border))
}

/// Small pill tag (e.g. PUBLIC / PRIVATE / 当前).
pub fn tag(label: &'static str, p: Palette, filled: bool) -> impl IntoElement {
    view()
        .h(px(21.))
        .px(px(9.))
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .rounded(px(p.shape.chip_radius))
        .bg(if filled {
            p.action
        } else {
            p.components.choice_track
        })
        .child(
            text(label)
                .font_family(MONO)
                .font_weight(FontWeight::NORMAL)
                .text_size(p.font(9.5))
                .letter_spacing(px(1.1))
                .text_color(if filled {
                    p.on_action
                } else {
                    p.components.choice_text
                })
                .whitespace_nowrap(),
        )
}

/// Compact loading state with a small row of LEDs.
pub fn loading_state(p: Palette, title: &'static str, detail: &'static str) -> impl IntoElement {
    view()
        .flex_1()
        .min_h(px(0.))
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(10.))
        .p(px(24.))
        .child(
            view()
                .flex()
                .items_center()
                .gap(px(5.))
                .child(view().w(px(5.)).h(px(5.)).rounded_full().bg(p.ink))
                .child(
                    view()
                        .w(px(5.))
                        .h(px(5.))
                        .rounded_full()
                        .bg(p.ink)
                        .opacity(0.55),
                )
                .child(
                    view()
                        .w(px(5.))
                        .h(px(5.))
                        .rounded_full()
                        .bg(p.ink)
                        .opacity(0.25),
                ),
        )
        .child(
            text(title)
                .font_family(SANS)
                .font_weight(FontWeight::NORMAL)
                .text_size(p.font(16.))
                .text_color(p.ink),
        )
        .child(
            text(detail)
                .font_family(SANS)
                .text_size(p.font(11.5))
                .text_color(p.faint),
        )
}

/// Shared page header inside the content area: mono eyebrow, Light title
/// with a bracket count `( N )`, and a quiet subtitle.
pub fn page_header(
    eyebrow_label: &'static str,
    title: &'static str,
    count: Option<usize>,
    subtitle: &'static str,
    p: Palette,
    mobile: bool,
) -> impl IntoElement {
    let title_size = p.typography.page_title_size + if mobile { 2. } else { 0. };
    let mut title_row = view().flex().items_end().gap(px(8.)).child(title_text(
        SharedString::from(title),
        title_size,
        p,
    ));
    if p.header_is_labeled()
        && let Some(count) = count
    {
        title_row = title_row.child(
            text(format!("( {count:02} )"))
                .font_family(MONO)
                .font_weight(FontWeight::NORMAL)
                .text_size(p.font(if mobile { 13. } else { 12. }))
                .line_height(px(p.font(if mobile { 13. } else { 12. }).0 * 1.1))
                .text_color(p.faint)
                .whitespace_nowrap(),
        );
    }
    let subtitle = text(subtitle)
        .font_family(SANS)
        .font_weight(FontWeight::NORMAL)
        .text_size(p.font(if mobile { 12. } else { 12.5 }))
        .line_height(px(p.font(12.).0 * 1.4))
        .text_color(p.muted);
    if p.header_is_labeled() {
        view()
            .flex_shrink_0()
            .flex()
            .flex_col()
            .gap(px(4.))
            .child(eyebrow(eyebrow_label, p))
            .child(title_row)
            .child(subtitle)
            .into_element()
    } else {
        view()
            .flex_shrink_0()
            .flex()
            .flex_col()
            .gap(px(2.))
            .child(title_row)
            .child(subtitle)
            .into_element()
    }
}
