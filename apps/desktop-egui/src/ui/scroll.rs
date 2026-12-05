use std::time::Instant;

use egui::{Rect, Sense, Ui, Vec2};

use crate::theme::Palette;

pub const PIXELS_PER_LINE: f32 = 100. / 3.;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axis {
    Vertical,
    Horizontal,
}

fn slot(axis: Axis) -> usize {
    match axis {
        Axis::Vertical => 0,
        Axis::Horizontal => 1,
    }
}

struct Glide {
    from: f32,
    to: f32,
    start: Instant,
    duration: Option<f32>,
    slope: f32,
    velocity: f32,
    written: f32,
}

impl Glide {
    fn progress(&self, now: Instant) -> f32 {
        match self.duration {
            Some(duration) if duration > 0. => {
                (now.saturating_duration_since(self.start).as_secs_f32() / duration).min(1.)
            }
            _ => 0.,
        }
    }

    fn value(&self, now: Instant) -> f32 {
        let (y, _) = ease(self.slope, self.progress(now));
        self.from + (self.to - self.from) * y
    }

    fn velocity(&self, now: Instant) -> f32 {
        match self.duration {
            Some(duration) if duration > 0. => {
                let x = self.progress(now);
                if x >= 1. {
                    return 0.;
                }
                ease(self.slope, x).1 * (self.to - self.from) / duration
            }
            _ => self.velocity,
        }
    }
}

fn segment(distance: f32) -> f32 {
    const RAMP_START: f32 = 120.;
    const RAMP_END: f32 = 480.;
    const MIN_FRAMES: f32 = 6.;
    const MAX_FRAMES: f32 = 12.;
    let slope = (MIN_FRAMES - MAX_FRAMES) / (RAMP_END - RAMP_START);
    let frames = (MAX_FRAMES + (distance.abs() - RAMP_START) * slope).clamp(MIN_FRAMES, MAX_FRAMES);
    frames / 60.
}

fn ease(slope: f32, x: f32) -> (f32, f32) {
    let (x1, y1, x2, y2) = (0.42f32, 0.42 * slope, 0.58f32, 1f32);
    let (cx, cy) = (3. * x1, 3. * y1);
    let (bx, by) = (3. * (x2 - x1) - cx, 3. * (y2 - y1) - cy);
    let (ax, ay) = (1. - cx - bx, 1. - cy - by);
    let curve_x = |t: f32| ((ax * t + bx) * t + cx) * t;
    let speed_x = |t: f32| (3. * ax * t + 2. * bx) * t + cx;
    let mut t = x;
    for _ in 0..8 {
        let error = curve_x(t) - x;
        let speed = speed_x(t);
        if error.abs() < 1e-6 || speed.abs() < 1e-6 {
            break;
        }
        t = (t - error / speed).clamp(0., 1.);
    }
    if (curve_x(t) - x).abs() > 1e-4 {
        let (mut low, mut high) = (0f32, 1f32);
        for _ in 0..32 {
            t = (low + high) / 2.;
            if curve_x(t) < x {
                low = t;
            } else {
                high = t;
            }
        }
    }
    let y = ((ay * t + by) * t + cy) * t;
    let dy = (3. * ay * t + 2. * by) * t + cy;
    let dx = speed_x(t);
    (y, if dx.abs() < 1e-6 { 0. } else { dy / dx })
}

/// 自绘滚动条 + Chromium 风格滚轮滑行。偏移以「从内容顶部/左侧开始的
/// 可见距离」为正方向，最大值为 content - viewport。
pub struct ScrollState {
    pub offset: Vec2,
    glides: [Option<Glide>; 2],
    pub v_drag: bool,
    pub h_drag: bool,
    pub v_hover: bool,
    pub h_hover: bool,
}

impl Default for ScrollState {
    fn default() -> Self {
        Self {
            offset: Vec2::ZERO,
            glides: [None, None],
            v_drag: false,
            h_drag: false,
            v_hover: false,
            h_hover: false,
        }
    }
}

impl ScrollState {
    pub fn axis(&self, axis: Axis) -> f32 {
        match axis {
            Axis::Vertical => self.offset.y,
            Axis::Horizontal => self.offset.x,
        }
    }

    fn set_axis(&mut self, axis: Axis, value: f32) {
        match axis {
            Axis::Vertical => self.offset.y = value,
            Axis::Horizontal => self.offset.x = value,
        }
    }

    fn glide(&self, axis: Axis) -> Option<&Glide> {
        self.glides[slot(axis)].as_ref()
    }

    fn glide_mut(&mut self, axis: Axis) -> &mut Option<Glide> {
        &mut self.glides[slot(axis)]
    }

    pub fn active(&self) -> bool {
        self.glides.iter().any(Option::is_some)
    }

    pub fn tick(&mut self, now: Instant, max: Vec2) -> bool {
        let mut changed = false;
        for (axis, max) in [(Axis::Vertical, max.y), (Axis::Horizontal, max.x)] {
            let current = self.axis(axis);
            let Some(mut glide) = self.glide_mut(axis).take() else {
                continue;
            };
            if (glide.written - current).abs() > 0.01 {
                continue;
            }
            let to = glide.to.clamp(0., max);
            if glide.duration.is_none() || (to - glide.to).abs() > 0.01 {
                if glide.duration.is_some() {
                    let now = Instant::now();
                    glide.velocity = glide.velocity(now);
                    glide.from = glide.value(now);
                    glide.start = now;
                }
                glide.to = to;
                let distance = glide.to - glide.from;
                if distance.abs() < 0.01 {
                    if (to - current).abs() > 0.001 {
                        self.set_axis(axis, to);
                        changed = true;
                    }
                    continue;
                }
                let duration = segment(distance);
                glide.duration = Some(duration);
                glide.slope = (glide.velocity * duration / distance).clamp(-1000., 1000.);
            }
            let progress = glide.progress(now);
            let next = if progress >= 1. {
                glide.to
            } else {
                glide.value(now).clamp(0., max)
            };
            if (next - current).abs() > 0.001 {
                self.set_axis(axis, next);
                changed = true;
            }
            glide.written = next;
            if progress < 1. {
                *self.glide_mut(axis) = Some(glide);
            }
        }
        changed
    }

    pub fn scroll_to(&mut self, axis: Axis, value: f32, max: f32) {
        let value = value.clamp(0., max);
        *self.glide_mut(axis) = None;
        self.set_axis(axis, value);
    }

    fn scroll_by_pixels(&mut self, axis: Axis, delta: f32, max: f32) {
        let now = Instant::now();
        let current = self.axis(axis);
        let current_target = match self.glide(axis) {
            Some(glide) if (glide.written - current).abs() <= 0.01 => glide.to,
            _ => current,
        };
        let target = (current_target + delta).clamp(0., max);
        if (target - current_target).abs() < 0.01 {
            return;
        }
        let (from, velocity) = match self.glide(axis) {
            Some(glide) if (glide.written - current).abs() <= 0.01 => {
                (glide.value(now), glide.velocity(now))
            }
            _ => (current, 0.),
        };
        *self.glide_mut(axis) = Some(Glide {
            from,
            to: target,
            start: now,
            duration: None,
            slope: 0.,
            velocity,
            written: current,
        });
    }

    /// 处理指针位于 `rect` 内的滚轮事件；返回是否需要重绘。
    pub fn wheel(&mut self, ui: &Ui, rect: Rect, max: Vec2) -> bool {
        let pointer = ui.input(|input| input.pointer.hover_pos());
        if !pointer.is_some_and(|pos| rect.contains(pos)) {
            return false;
        }
        let events = ui.input(|input| input.events.clone());
        let mut changed = false;
        for event in events {
            let egui::Event::MouseWheel {
                unit,
                delta,
                modifiers,
                ..
            } = event
            else {
                continue;
            };
            let shift = modifiers.shift;
            let (axis, amount) = wheel_axis(delta, shift);
            if amount == 0. {
                continue;
            }
            let max = match axis {
                Axis::Vertical => max.y,
                Axis::Horizontal => max.x,
            };
            let pixels = match unit {
                egui::MouseWheelUnit::Line => amount * PIXELS_PER_LINE,
                egui::MouseWheelUnit::Point => amount,
                egui::MouseWheelUnit::Page => amount * rect.height(),
            };
            // 正向滚轮向「上/左」滚动内容，即减小从顶部算起的偏移。
            self.scroll_by_pixels(axis, -pixels, max);
            changed = true;
        }
        changed
    }

    pub fn vertical_bar(
        &mut self,
        ui: &Ui,
        track: Rect,
        viewport: f32,
        content: f32,
        palette: &Palette,
        id: egui::Id,
    ) {
        let max = (content - viewport).max(0.);
        if max <= 0. || track.height() <= 0. {
            self.v_drag = false;
            self.v_hover = false;
            return;
        }
        let response = ui.interact(track, id, Sense::click_and_drag());
        self.v_hover = response.hovered() || self.v_drag;
        if response.drag_started() {
            self.v_drag = true;
        }
        if response.drag_stopped() {
            self.v_drag = false;
        }
        let length = (viewport / content * track.height())
            .max(17.)
            .min(track.height());
        let travel = (track.height() - length).max(0.);
        if self.v_drag && travel > 0. {
            let delta = ui.input(|input| input.pointer.delta().y);
            let next = (self.offset.y + delta / travel * max).clamp(0., max);
            self.scroll_to(Axis::Vertical, next, max);
        } else if response.clicked()
            && let Some(pos) = response.interact_pointer_pos()
        {
            let thumb_top = track.top() + (self.offset.y / max) * travel;
            let target = if pos.y < thumb_top {
                self.offset.y - viewport * 0.9
            } else {
                self.offset.y + viewport * 0.9
            };
            self.scroll_to(Axis::Vertical, target, max);
        }
        let (width, inset, radius) = if self.v_hover {
            (6., 2., 3.)
        } else {
            (4., 3., 2.)
        };
        let thumb_top = track.top() + (self.offset.y / max) * travel;
        let thumb = Rect::from_min_size(
            egui::pos2(track.right() - inset - width, thumb_top),
            Vec2::new(width, length),
        );
        let color = if self.v_hover {
            palette.scroll_thumb_hover
        } else {
            palette.scroll_thumb
        };
        super::paint::fill(ui.painter(), thumb, color, radius);
    }

    pub fn horizontal_bar(
        &mut self,
        ui: &Ui,
        track: Rect,
        viewport: f32,
        content: f32,
        palette: &Palette,
        id: egui::Id,
    ) {
        let max = (content - viewport).max(0.);
        if max <= 0. || track.width() <= 0. {
            self.h_drag = false;
            self.h_hover = false;
            return;
        }
        let response = ui.interact(track, id, Sense::click_and_drag());
        self.h_hover = response.hovered() || self.h_drag;
        if response.drag_started() {
            self.h_drag = true;
        }
        if response.drag_stopped() {
            self.h_drag = false;
        }
        let length = (viewport / content * track.width())
            .max(17.)
            .min(track.width());
        let travel = (track.width() - length).max(0.);
        if self.h_drag && travel > 0. {
            let delta = ui.input(|input| input.pointer.delta().x);
            let next = (self.offset.x + delta / travel * max).clamp(0., max);
            self.scroll_to(Axis::Horizontal, next, max);
        } else if response.clicked()
            && let Some(pos) = response.interact_pointer_pos()
        {
            let thumb_left = track.left() + (self.offset.x / max) * travel;
            let target = if pos.x < thumb_left {
                self.offset.x - viewport * 0.9
            } else {
                self.offset.x + viewport * 0.9
            };
            self.scroll_to(Axis::Horizontal, target, max);
        }
        let (height, inset, radius) = if self.h_hover {
            (6., 2., 3.)
        } else {
            (4., 3., 2.)
        };
        let thumb_left = track.left() + (self.offset.x / max) * travel;
        let thumb = Rect::from_min_size(
            egui::pos2(thumb_left, track.bottom() - inset - height),
            Vec2::new(length, height),
        );
        let color = if self.h_hover {
            palette.scroll_thumb_hover
        } else {
            palette.scroll_thumb
        };
        super::paint::fill(ui.painter(), thumb, color, radius);
    }
}

fn wheel_axis(lines: Vec2, shift: bool) -> (Axis, f32) {
    if shift && lines.x == 0. {
        (Axis::Horizontal, lines.y)
    } else if lines.x.abs() > lines.y.abs() {
        (Axis::Horizontal, lines.x)
    } else {
        (Axis::Vertical, lines.y)
    }
}

pub fn page_scroll(
    ui: &Ui,
    state: &mut ScrollState,
    rect: Rect,
    content: f32,
    palette: &Palette,
    id_prefix: &str,
) -> f32 {
    let max = (content - rect.height()).max(0.);
    state.offset.y = state.offset.y.clamp(0., max);
    state.wheel(ui, rect, Vec2::new(0., max));
    state.tick(Instant::now(), Vec2::new(0., max));
    let track = Rect::from_min_max(egui::pos2(rect.right() - 10., rect.top()), rect.max);
    state.vertical_bar(
        ui,
        track,
        rect.height(),
        content,
        palette,
        egui::Id::new((id_prefix, "scrollbar")),
    );
    state.offset.y
}

pub fn clip(scroll: f32, rect: Rect) -> Rect {
    Rect::from_min_max(
        egui::pos2(rect.left(), rect.top() - scroll),
        egui::pos2(rect.right(), rect.bottom() - scroll),
    )
}
