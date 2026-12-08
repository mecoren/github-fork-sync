use std::{
    collections::HashMap,
    time::{Duration, Instant},
};

use egui::{Id, Rect, Response, Sense, Ui, Vec2};

use crate::{
    icon_name::Icon,
    icons::{IconCache, MotionRegistry},
    theme::{self, Color, Palette},
};

use super::paint;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Plain,
    Accent,
    Danger,
    Ghost,
}

fn tone_colors(tone: Tone, palette: &Palette) -> (Color, Color, Color) {
    let clear = palette.background.with_alpha(0.);
    match tone {
        Tone::Plain => (palette.control, palette.ink, palette.stroke),
        Tone::Accent => (palette.accent, palette.on_accent, clear),
        Tone::Danger => (palette.danger, palette.on_danger, clear),
        Tone::Ghost => (clear, palette.ink, clear),
    }
}

pub fn button_width(ui: &Ui, label: &str, font_size: f32, icon: Option<Icon>) -> f32 {
    let text = paint::measure_width(ui.painter(), label, theme::sans_font(font_size), 1.4);
    24. + text + if icon.is_some() { 14. + 6. } else { 0. }
}

#[allow(clippy::too_many_arguments)]
pub fn button(
    ui: &mut Ui,
    id: Id,
    rect: Rect,
    palette: &Palette,
    scale: f32,
    tone: Tone,
    icon: Option<Icon>,
    label: &str,
    busy: bool,
    toggled: bool,
    disabled: bool,
    icons: &mut IconCache,
    motion: &mut MotionRegistry,
) -> Response {
    let control = format!("{id:?}");
    let response = ui.interact(
        rect,
        id,
        if disabled {
            Sense::hover()
        } else {
            Sense::click()
        },
    );
    let hovered = response.hovered() && !disabled;
    let pressed = response.is_pointer_button_down_on() && !disabled;
    let (mut bg, mut fg, border) = tone_colors(tone, palette);
    if disabled {
        bg = bg.with_alpha(0.5);
        fg = palette.muted.with_alpha(0.5);
    } else if pressed {
        match tone {
            Tone::Plain | Tone::Ghost => {
                bg = palette.press;
                fg = palette.muted;
            }
            Tone::Accent => bg = palette.accent.with_alpha(0.9),
            Tone::Danger => bg = palette.danger.with_alpha(0.9),
        }
    } else if hovered {
        match tone {
            Tone::Plain => bg = palette.control_hover,
            Tone::Ghost => bg = palette.hover,
            Tone::Accent => bg = theme::brighter(palette.accent),
            Tone::Danger => bg = theme::brighter(palette.danger),
        }
    }
    paint::fill(ui.painter(), rect, bg, 4.);
    if border.a > 0. {
        paint::border(ui.painter(), rect, border, 4., 1.);
    }
    if tone == Tone::Plain {
        let edge = if disabled {
            palette.control_edge.with_alpha(0.5)
        } else {
            palette.control_edge
        };
        paint::fill(
            ui.painter(),
            Rect::from_min_max(
                egui::pos2(rect.left() + 3., rect.bottom() - 1.),
                egui::pos2(rect.right() - 3., rect.bottom()),
            ),
            edge,
            0.,
        );
    }
    let font = theme::sans_font(scale.max(1.) * 13.);
    let mut inner = rect;
    inner.min.x += 12.;
    inner.max.x -= 12.;
    if let Some(icon) = icon {
        let side = 14.;
        let icon_rect = if label.is_empty() && !busy {
            Rect::from_center_size(rect.center(), Vec2::splat(side))
        } else {
            Rect::from_min_size(
                egui::pos2(inner.left(), inner.center().y - side / 2.),
                Vec2::splat(side),
            )
        };
        if busy {
            spinner(
                ui,
                icon_rect.center(),
                if label.is_empty() { 16. } else { side },
                fg,
            );
        } else {
            motion.set_hovered(&control, icon, hovered);
            let pose = motion.pose(&control, icon);
            let color = if toggled { palette.accent } else { fg };
            icons.draw(ui.ctx(), ui.painter(), icon, icon_rect, color, pose);
        }
        if !label.is_empty() {
            inner.min.x += side + 6.;
        }
    }
    if !label.is_empty() {
        paint::text_left(ui.painter(), inner, label, font, fg, 1.4);
    }
    response
}

#[allow(clippy::too_many_arguments)]
pub fn icon_button(
    ui: &mut Ui,
    id: Id,
    rect: Rect,
    palette: &Palette,
    tone: Tone,
    icon: Icon,
    disabled: bool,
    icons: &mut IconCache,
    motion: &mut MotionRegistry,
) -> Response {
    button(
        ui,
        id,
        rect,
        palette,
        1.,
        tone,
        Some(icon),
        "",
        false,
        false,
        disabled,
        icons,
        motion,
    )
}

/// 输入框面：空闲 `layer_strong` + `stroke`，聚焦 2px accent 底边，
/// 有内容 accent 55% 描边 + 9% accent 面 + 1px accent 底边。
pub fn input_face(ui: &Ui, rect: Rect, palette: &Palette, focused: bool, filled: bool) -> bool {
    let hovered = ui.rect_contains_pointer(rect);
    let (border, background) = if filled {
        (
            palette.accent.with_alpha(0.55),
            theme::mix(palette.control, palette.accent, 0.09),
        )
    } else if hovered && !focused {
        (
            palette.stroke,
            theme::mix(palette.layer_strong, palette.accent, 0.05),
        )
    } else {
        (palette.stroke, palette.layer_strong)
    };
    paint::fill(ui.painter(), rect, background, 4.);
    paint::border(ui.painter(), rect, border, 4., 1.);
    let edge = if focused {
        Some(2.)
    } else if filled {
        Some(1.)
    } else {
        None
    };
    if let Some(width) = edge {
        paint::fill(
            ui.painter(),
            Rect::from_min_max(
                egui::pos2(rect.left() + 3., rect.bottom() - width),
                egui::pos2(rect.right() - 3., rect.bottom()),
            ),
            palette.accent,
            0.,
        );
    } else {
        paint::fill(
            ui.painter(),
            Rect::from_min_max(
                egui::pos2(rect.left() + 3., rect.bottom() - 1.),
                egui::pos2(rect.right() - 3., rect.bottom()),
            ),
            palette.control_edge,
            0.,
        );
    }
    hovered
}

pub fn text_edit(
    ui: &mut Ui,
    rect: Rect,
    id: impl Into<Id>,
    value: &mut String,
    font_size: f32,
    color: Color,
    masked: bool,
) -> Response {
    let edit = egui::TextEdit::singleline(value)
        .id(id.into())
        .font(theme::sans_font(font_size))
        .text_color(color.to_color32())
        .frame(egui::Frame::NONE)
        .margin(egui::Margin::ZERO)
        .desired_width(rect.width())
        .align(egui::Align2::LEFT_CENTER)
        .password(masked);
    ui.put(rect, edit)
}

pub fn checkbox(
    ui: &Ui,
    id: impl Into<Id>,
    rect: Rect,
    checked: bool,
    indeterminate: bool,
    palette: &Palette,
) -> Response {
    let response = ui.interact(rect, id.into(), Sense::click());
    let active = checked || indeterminate;
    paint::fill(
        ui.painter(),
        rect,
        if active {
            palette.accent
        } else {
            palette.background
        },
        4.,
    );
    paint::border(
        ui.painter(),
        rect,
        if active {
            palette.accent
        } else {
            palette.stroke_strong
        },
        4.,
        1.,
    );
    if checked {
        let color = palette.on_accent.to_color32();
        let stroke = egui::Stroke::new(2., color);
        ui.painter().line_segment(
            [
                egui::pos2(rect.left() + 3.5, rect.center().y),
                egui::pos2(rect.center().x - 0.5, rect.bottom() - 4.),
            ],
            stroke,
        );
        ui.painter().line_segment(
            [
                egui::pos2(rect.center().x - 0.5, rect.bottom() - 4.),
                egui::pos2(rect.right() - 3., rect.top() + 4.),
            ],
            stroke,
        );
    } else if indeterminate {
        paint::fill(
            ui.painter(),
            Rect::from_min_size(
                egui::pos2(rect.left() + 4., rect.center().y - 0.75),
                Vec2::new(8., 1.5),
            ),
            palette.on_accent,
            0.,
        );
    }
    response
}

pub fn spinner(ui: &Ui, center: egui::Pos2, side: f32, color: Color) {
    let stroke = (side * 0.08).round().max(1.);
    let radius = (side - stroke) / 2.;
    let dot_radius = radius * 0.34;
    let time = ui.ctx().input(|input| input.time) as f32;
    let angle = time * std::f32::consts::TAU / 1.2;
    paint::stroke_circle(ui.painter(), center, radius, color.with_alpha(0.28), stroke);
    let orbit = radius * 0.42;
    let dot = egui::pos2(
        center.x + orbit * angle.sin(),
        center.y - orbit * angle.cos(),
    );
    paint::circle(ui.painter(), dot, dot_radius, color);
    ui.ctx().request_repaint();
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SegmentStyle {
    Full,
    WithoutCounts,
    Icons,
}

impl SegmentStyle {
    fn shows_label(self) -> bool {
        !matches!(self, Self::Icons)
    }

    fn shows_count(self) -> bool {
        matches!(self, Self::Full)
    }
}

pub fn segment_style(table_width: f32, scale: f32) -> SegmentStyle {
    if table_width >= gfs_state::layout::SEGMENT_FULL_WIDTH * scale {
        SegmentStyle::Full
    } else if table_width >= gfs_state::layout::SEGMENT_WITHOUT_COUNTS_WIDTH * scale {
        SegmentStyle::WithoutCounts
    } else {
        SegmentStyle::Icons
    }
}

pub struct SegmentItem {
    pub id: String,
    pub label: String,
    pub icon: Option<Icon>,
    pub count: Option<usize>,
    pub selected: bool,
}

impl SegmentItem {
    pub fn new(id: impl Into<String>, label: impl Into<String>, selected: bool) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            count: None,
            selected,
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

pub struct SegmentAnim {
    selected: usize,
    from: Option<(f32, f32)>,
    to: Option<(f32, f32)>,
    started: Instant,
    generation: u64,
}

impl Default for SegmentAnim {
    fn default() -> Self {
        Self {
            selected: 0,
            from: None,
            to: None,
            started: Instant::now(),
            generation: 0,
        }
    }
}

pub type SegmentStore = HashMap<String, SegmentAnim>;

fn item_width(ui: &Ui, item: &SegmentItem, style: SegmentStyle, scale: f32) -> f32 {
    let icon = if item.icon.is_some() { 14. } else { 0. };
    let label = if style.shows_label() {
        paint::measure_width(
            ui.painter(),
            &item.label,
            theme::sans_font(scale * 13.),
            1.4,
        )
    } else {
        0.
    };
    let count = if style.shows_count() {
        item.count
            .map(|count| {
                paint::measure_width(
                    ui.painter(),
                    &count.to_string(),
                    theme::sans_font(scale * 13.),
                    1.4,
                )
            })
            .unwrap_or(0.)
    } else {
        0.
    };
    let parts = [icon > 0., label > 0., count > 0.]
        .into_iter()
        .filter(|present| *present)
        .count();
    let padding = if style.shows_label() { 10. } else { 8. };
    2. * padding + icon + label + count + 6. * parts.saturating_sub(1) as f32
}

pub fn segmented_width(ui: &Ui, items: &[SegmentItem], style: SegmentStyle, scale: f32) -> f32 {
    let inner: f32 = items
        .iter()
        .map(|item| item_width(ui, item, style, scale))
        .sum::<f32>()
        + 2. * items.len().saturating_sub(1) as f32;
    inner + 4. + 2.
}

#[allow(clippy::too_many_arguments)]
pub fn segmented(
    ui: &mut Ui,
    rect: Rect,
    control: &str,
    palette: &Palette,
    scale: f32,
    style: SegmentStyle,
    items: &[SegmentItem],
    store: &mut SegmentStore,
    icons: &mut IconCache,
    motion: &mut MotionRegistry,
) -> Option<usize> {
    let selected = items.iter().position(|item| item.selected).unwrap_or(0);
    paint::fill(ui.painter(), rect, palette.layer, 6.);
    paint::border(ui.painter(), rect, palette.stroke, 6., 1.);
    let inner_left = rect.left() + 3.;
    let item_rects: Vec<Rect> = {
        let mut x = inner_left;
        items
            .iter()
            .map(|item| {
                let width = item_width(ui, item, style, scale);
                let item_rect =
                    Rect::from_min_size(egui::pos2(x, rect.top() + 3.), Vec2::new(width, 26.));
                x += width + 2.;
                item_rect
            })
            .collect()
    };
    let to = item_rects
        .get(selected)
        .map(|item| (item.left() - rect.left() - 1., item.width() + 2.));
    let anim = store.entry(control.to_owned()).or_default();
    if anim.selected != selected {
        anim.from = anim.to;
        anim.selected = selected;
        anim.generation = anim.generation.wrapping_add(1);
        anim.started = Instant::now();
    }
    if let Some(to) = to {
        anim.to = Some(to);
    }
    if let Some((to_left, to_width)) = anim.to {
        let (left, width) = match (anim.from, anim.to) {
            (Some((from_left, from_width)), Some((to_left2, to_width2)))
                if anim.generation > 0 && (from_left - to_left2).abs() > 0.01 =>
            {
                let t = anim.started.elapsed().as_secs_f32() / 0.25;
                let t = theme::ease_move(t.min(1.));
                (
                    from_left + (to_left2 - from_left) * t,
                    from_width + (to_width2 - from_width) * t,
                )
            }
            _ => (to_left, to_width),
        };
        if anim.started.elapsed() < Duration::from_millis(250) {
            ui.ctx().request_repaint();
        }
        let pill = Rect::from_min_size(
            egui::pos2(rect.left() + left, rect.top() + 1.),
            Vec2::new(width, rect.height() - 2.),
        );
        paint::shadow(
            ui.painter(),
            pill,
            5.,
            Vec2::new(0., 1.),
            2.,
            0.,
            Color::rgb(0., 0., 0.).with_alpha(0.08),
        );
        paint::fill(ui.painter(), pill, palette.control_checked, 5.);
        paint::border(ui.painter(), pill, palette.stroke, 5., 1.);
    }
    let mut clicked = None;
    for (index, (item, item_rect)) in items.iter().zip(item_rects.iter()).enumerate() {
        let id = Id::new((control, "item", index));
        let response = ui.interact(*item_rect, id, Sense::click());
        let hovered = response.hovered();
        let chosen = index == selected;
        if hovered && !chosen {
            paint::fill(ui.painter(), *item_rect, palette.hover, 4.);
        }
        if response.clicked() {
            clicked = Some(index);
        }
        let mut row = *item_rect;
        row.min.x += if style.shows_label() { 10. } else { 8. };
        row.max.x -= if style.shows_label() { 10. } else { 8. };
        let fg = if chosen { palette.ink } else { palette.muted };
        if let Some(icon) = item.icon {
            let icon_rect = Rect::from_min_size(
                egui::pos2(row.left(), row.center().y - 7.),
                Vec2::splat(14.),
            );
            let option_control = format!("{control}:{index}");
            motion.set_hovered(&option_control, icon, hovered && !chosen);
            let pose = motion.pose(&option_control, icon);
            icons.draw(ui.ctx(), ui.painter(), icon, icon_rect, fg, pose);
            row.min.x += 20.;
        }
        if style.shows_label() {
            let label_width = paint::measure_width(
                ui.painter(),
                &item.label,
                theme::sans_font(scale * 13.),
                1.4,
            );
            let text_rect = Rect::from_min_size(
                egui::pos2(row.left(), row.top()),
                Vec2::new(label_width, row.height()),
            );
            paint::text_left(
                ui.painter(),
                text_rect,
                &item.label,
                theme::sans_font(scale * 13.),
                fg,
                1.4,
            );
            row.min.x += label_width + 6.;
        }
        if style.shows_count()
            && let Some(count) = item.count
        {
            paint::text_left(
                ui.painter(),
                row,
                &count.to_string(),
                theme::sans_font(scale * 13.),
                palette.faint,
                1.4,
            );
        }
        if style != SegmentStyle::Full {
            let tip = match item.count {
                Some(count) => format!("{} {}", item.label, count),
                None => item.label.clone(),
            };
            response.on_hover_text(tip);
        }
    }
    clicked
}
