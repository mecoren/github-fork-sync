//! 表格滚动：自绘滚动条 + Chromium 风格的滚轮滑行。
//!
//! 偏移以「从内容顶部/左侧开始的可见距离」为正方向，最大值为
//! content − viewport；滑行曲线与时长与 GPUI 的 `scroll_glide` 一致：
//! 缓入缓出、按位移长度在 6–12 帧之间伸缩，并与上一次滑行速度连续。

use std::time::Instant;

/// 一行滚轮的像素距离（96 DPI 下 Chromium 的默认值）。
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

/// 三次贝塞尔 `(0.42, 0.42·slope)` → `(0.58, 1)` 在 x 处的值与该点导数。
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

#[derive(Clone, Copy, Default)]
pub struct Offset {
    pub x: f32,
    pub y: f32,
}

#[derive(Default)]
pub struct ScrollState {
    pub offset: Offset,
    glides: [Option<Glide>; 2],
    pub v_drag: bool,
    pub h_drag: bool,
    /// 上一次指针位置，用于拖动滚动条时计算增量。
    last_pointer: (f32, f32),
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

    /// 推进滑行；返回偏移是否变化。
    pub fn tick(&mut self, now: Instant, max: Offset) -> bool {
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

    /// 以像素为单位滚动（滚轮）；与上一次滑行速度连续。
    pub fn scroll_by_pixels(&mut self, axis: Axis, delta: f32, max: f32) {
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

    /// 处理一次滚轮：`(dx, dy)` 为行数，`shift` 时纵向滚动改为横向。
    pub fn wheel(&mut self, dx: f32, dy: f32, shift: bool, max: Offset) {
        let (axis, amount) = wheel_axis(dx, dy, shift);
        if amount == 0. {
            return;
        }
        let max = match axis {
            Axis::Vertical => max.y,
            Axis::Horizontal => max.x,
        };
        // 正向滚轮向「上/左」滚动内容，即减小从顶部算起的偏移。
        self.scroll_by_pixels(axis, -amount * PIXELS_PER_LINE, max);
    }

    /// 指针在滚动条轨道上的移动（拖动或悬停）。
    pub fn bar_pointer(
        &mut self,
        pointer: (f32, f32),
        vertical_max: f32,
        horizontal_max: f32,
        travel: (f32, f32),
    ) {
        let delta = (
            pointer.0 - self.last_pointer.0,
            pointer.1 - self.last_pointer.1,
        );
        self.last_pointer = pointer;
        if self.v_drag && travel.1 > 0. {
            let next = (self.offset.y + delta.1 / travel.1 * vertical_max).clamp(0., vertical_max);
            self.scroll_to(Axis::Vertical, next, vertical_max);
        }
        if self.h_drag && travel.0 > 0. {
            let next =
                (self.offset.x + delta.0 / travel.0 * horizontal_max).clamp(0., horizontal_max);
            self.scroll_to(Axis::Horizontal, next, horizontal_max);
        }
    }

    pub fn set_pointer(&mut self, pointer: (f32, f32)) {
        self.last_pointer = pointer;
    }

    /// 点击滚动条轨道时按页滚动；`thumb_top/left` 是拇指当前位置。
    pub fn bar_click(
        &mut self,
        axis: Axis,
        pointer: (f32, f32),
        thumb: f32,
        viewport: f32,
        max: f32,
    ) {
        let value = self.axis(axis);
        let target = if match axis {
            Axis::Vertical => pointer.1,
            Axis::Horizontal => pointer.0,
        } < thumb
        {
            value - viewport * 0.9
        } else {
            value + viewport * 0.9
        };
        self.scroll_to(axis, target, max);
    }
}

fn wheel_axis(dx: f32, dy: f32, shift: bool) -> (Axis, f32) {
    if shift && dx == 0. {
        (Axis::Horizontal, dy)
    } else if dx.abs() > dy.abs() {
        (Axis::Horizontal, dx)
    } else {
        (Axis::Vertical, dy)
    }
}

/// 滚动条拇指的几何：在轨道内的位置与长度。
pub fn thumb(offset: f32, max: f32, track: f32, viewport: f32, content: f32) -> Option<(f32, f32)> {
    if max <= 0. || track <= 0. {
        return None;
    }
    let length = (viewport / content * track).max(17.).min(track);
    let travel = (track - length).max(0.);
    Some(((offset / max) * travel, length))
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    #[test]
    fn wheel_moves_the_offset_and_clamps() {
        let mut state = ScrollState::default();
        let max = Offset { x: 0., y: 500. };
        // 滑行需要按帧推进：首帧位移为 0，所以这里用递增的时间戳模拟 16ms 帧。
        let mut now = Instant::now();
        state.wheel(0., -3., false, max);
        let mut moved = false;
        for _ in 0..12 {
            now += Duration::from_millis(16);
            moved |= state.tick(now, max);
        }
        assert!(moved);
        assert!(state.offset.y > 0.);
        state.wheel(0., -1000., false, max);
        for _ in 0..80 {
            now += Duration::from_millis(16);
            state.tick(now, max);
        }
        assert!(state.offset.y <= 500.);
        state.wheel(0., 1000., false, max);
        for _ in 0..80 {
            now += Duration::from_millis(16);
            state.tick(now, max);
        }
        assert_eq!(state.offset.y, 0.);
    }

    #[test]
    fn shift_wheel_scrolls_horizontally() {
        let mut state = ScrollState::default();
        let max = Offset { x: 300., y: 500. };
        let mut now = Instant::now();
        state.wheel(0., -2., true, max);
        for _ in 0..20 {
            now += Duration::from_millis(16);
            state.tick(now, max);
        }
        assert!(state.offset.x > 0.);
        assert_eq!(state.offset.y, 0.);
    }

    #[test]
    fn thumb_is_at_least_17px_and_moves_with_offset() {
        let (thumb_start, length) = thumb(0., 100., 200., 100., 200.).unwrap();
        assert_eq!(thumb_start, 0.);
        assert_eq!(length, 100.);
        let (thumb_start, _) = thumb(100., 100., 200., 100., 200.).unwrap();
        assert_eq!(thumb_start, 100.);
        let (_, length) = thumb(0., 4000., 200., 100., 4100.).unwrap();
        assert_eq!(length, 17.);
    }
}
