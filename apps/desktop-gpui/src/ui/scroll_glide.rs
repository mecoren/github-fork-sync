//! 列表滚轮滑行：与 Argus 相同的 Chromium 风格缓动滚动。
//!
//! 原生 GPUI 的滚轮处理在每个滚轮事件上直接瞬移内容，触摸板像素滚动之外的
//! 手感与 Argus 差距明显。Argus 在 `vendor/gpui-pre` 里把滚轮改成按帧推进的
//! 缓动滑行（每行 100/3 px、6–12 帧、可中途接力），并在滚动帧只重绘表格。
//!
//! 这里在不修改 gpui-kit 的前提下复刻同一套算法：绘制一层覆盖表格的画布，
//! 在捕获阶段接管滚轮线条事件，用与 Argus 完全相同的常量与曲线推进偏移，
//! 每帧只通知表格实体重绘。触摸板的像素级滚动仍交给组件自身的处理。
use std::{
    cell::{Cell, RefCell},
    time::Instant,
};

use gpui_kit::*;

/// Chromium 在 Windows 上每滚轮行的像素数（默认 3 行 = 100px）。
pub const PIXELS_PER_LINE: f32 = 100. / 3.;

/// 垂直与水平两个方向各保留一份滑行状态。
const AXES: usize = 2;

/// 不超过半个逻辑像素的偏移差异视为同一位置：列表在边界处会把超出
/// 最大偏移的亚像素残差夹回去，不能把它当成“被其他来源滚动过”。
const EPSILON: Pixels = px(0.5);

fn same_offset(a: Pixels, b: Pixels) -> bool {
    (a - b).abs() <= EPSILON
}

fn slot(axis: Axis) -> usize {
    match axis {
        Axis::Vertical => 0,
        Axis::Horizontal => 1,
    }
}

struct Glide {
    from: Pixels,
    to: Pixels,
    start: Instant,
    /// 秒；第一帧才按距离定时，并在此之后把目标收口到可滚动范围。
    duration: Option<f32>,
    /// 曲线起始斜率，用来承接中途接力的速度。
    slope: f32,
    /// 本段开始时的速度（px/s）。
    velocity: f32,
    /// 本滑行最后一次写入的偏移；相差超过容许误差说明被其他来源滚动过。
    written: Pixels,
}

thread_local! {
    static GLIDES: RefCell<[Option<Glide>; AXES]> = const { RefCell::new([None, None]) };
    /// 是否已有逐帧推进的任务在运行。
    static STEPPING: Cell<bool> = const { Cell::new(false) };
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

    fn value(&self, now: Instant) -> Pixels {
        let (y, _) = ease(self.slope, self.progress(now));
        self.from + (self.to - self.from) * y
    }

    /// 当前速度（px/s，带符号）。
    fn velocity(&self, now: Instant) -> f32 {
        match self.duration {
            Some(duration) if duration > 0. => {
                let x = self.progress(now);
                if x >= 1. {
                    return 0.;
                }
                ease(self.slope, x).1 * f32::from(self.to - self.from) / duration
            }
            _ => self.velocity,
        }
    }
}

/// 一段滑行的时长（秒），照抄 Chromium 的 kInverseDelta：距离越长帧数越少。
fn segment(distance: f32) -> f32 {
    const RAMP_START: f32 = 120.;
    const RAMP_END: f32 = 480.;
    const MIN_FRAMES: f32 = 6.;
    const MAX_FRAMES: f32 = 12.;
    let slope = (MIN_FRAMES - MAX_FRAMES) / (RAMP_END - RAMP_START);
    let frames = (MAX_FRAMES + (distance.abs() - RAMP_START) * slope).clamp(MIN_FRAMES, MAX_FRAMES);
    frames / 60.
}

/// cubic-bezier(0.42, 0.42 * slope, 0.58, 1)：`x` 处的进度与斜率。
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
            if curve_x(t) < x { low = t } else { high = t }
        }
    }
    let y = ((ay * t + by) * t + cy) * t;
    let dy = (3. * ay * t + 2. * by) * t + cy;
    let dx = speed_x(t);
    (y, if dx.abs() < 1e-6 { 0. } else { dy / dx })
}

fn along(point: Point<Pixels>, axis: Axis) -> Pixels {
    match axis {
        Axis::Vertical => point.y,
        Axis::Horizontal => point.x,
    }
}

fn set_along(position: Point<Pixels>, axis: Axis, value: Pixels) -> Point<Pixels> {
    match axis {
        Axis::Vertical => point(position.x, value),
        Axis::Horizontal => point(value, position.y),
    }
}

/// 正在运行的滑行目标；没有滑行时返回当前偏移。
fn target(axis: Axis, current: Pixels) -> Pixels {
    GLIDES.with_borrow(|glides| match &glides[slot(axis)] {
        Some(glide) if same_offset(glide.written, current) => glide.to,
        _ => current,
    })
}

/// 按滚轮行数滚动：在滑行目标上累加（滚轮突然变向也能接力），返回目标是否变化。
fn scroll_by_lines(axis: Axis, handle: &ScrollHandle, lines: f32) -> bool {
    let current = along(handle.offset(), axis);
    let max = along(handle.max_offset(), axis);
    let clamp = |value: Pixels| value.clamp(-max, px(0.));
    let current_target = clamp(target(axis, current));
    let to = clamp(current_target + px(lines * PIXELS_PER_LINE));
    if to == current_target {
        return false;
    }
    let now = Instant::now();
    GLIDES.with_borrow_mut(|glides| {
        let (from, velocity) = match &glides[slot(axis)] {
            Some(glide) if same_offset(glide.written, current) => {
                (glide.value(now), glide.velocity(now))
            }
            _ => (current, 0.),
        };
        glides[slot(axis)] = Some(Glide {
            from,
            to,
            start: now,
            duration: None,
            slope: 0.,
            velocity,
            written: current,
        });
    });
    true
}

/// 滑行是否仍在进行（与 Argus 一样，超出最长时长即视为结束）。
fn gliding(axis: Axis) -> bool {
    let now = Instant::now();
    GLIDES.with_borrow(|glides| {
        glides[slot(axis)].as_ref().is_some_and(|glide| {
            let length = glide.duration.unwrap_or_else(|| segment(0.));
            now.saturating_duration_since(glide.start).as_secs_f32() <= length + 0.1
        })
    })
}

/// 把偏移向滑行目标推进一步；对一些设备像素对齐，避免文字在滑动中发虚。
fn advance(axis: Axis, handle: &ScrollHandle, window: &Window) {
    let mut offset = handle.offset();
    let current = along(offset, axis);
    let max = along(handle.max_offset(), axis);
    let clamp = |value: Pixels| value.clamp(-max, px(0.));
    let mut next = None;
    GLIDES.with_borrow_mut(|glides| {
        let Some(glide) = glides[slot(axis)].as_mut() else {
            return;
        };
        // 偏移被其他来源改过（点击滚动、数据重建等）：结束本次滑行。
        if !same_offset(glide.written, current) {
            glides[slot(axis)] = None;
            return;
        }
        let to = clamp(glide.to);
        if glide.duration.is_none() || to != glide.to {
            // 第一帧按可达目标定时；目标在滑行中被收口时，从当前落点重新计时，
            // 并把此刻的速度带进新一段，避免中途停顿。
            if glide.duration.is_some() {
                let now = Instant::now();
                glide.velocity = glide.velocity(now);
                glide.from = glide.value(now);
                glide.start = now;
            }
            glide.to = to;
            let distance = f32::from(to - glide.from);
            if distance.abs() < 0.01 {
                glide.written = to;
                next = Some(to);
                glides[slot(axis)] = None;
                return;
            }
            let duration = segment(distance);
            glide.duration = Some(duration);
            glide.slope = (glide.velocity * duration / distance).clamp(-1000., 1000.);
        }
        let now = Instant::now();
        if glide.progress(now) >= 1. {
            // 精确停在目标上；除最远边界外都对齐设备像素。
            let value = if glide.to == -max {
                glide.to
            } else {
                window.pixel_snap(glide.to)
            };
            glide.written = value;
            next = Some(value);
            glides[slot(axis)] = None;
        } else {
            let value = window.pixel_snap(clamp(glide.value(now)));
            glide.written = value;
            next = Some(value);
        }
    });
    if let Some(value) = next {
        offset = set_along(offset, axis, value);
        handle.set_offset(offset);
    }
}

fn schedule_next_frame(
    window: &Window,
    vertical: ScrollHandle,
    horizontal: ScrollHandle,
    view: EntityId,
) {
    window.on_next_frame(move |window, cx| {
        advance(Axis::Vertical, &vertical, window);
        advance(Axis::Horizontal, &horizontal, window);
        cx.notify(view);
        if gliding(Axis::Vertical) || gliding(Axis::Horizontal) {
            schedule_next_frame(window, vertical, horizontal, view);
        } else {
            STEPPING.set(false);
        }
    });
}

fn start_stepping(
    window: &Window,
    cx: &mut App,
    vertical: &ScrollHandle,
    horizontal: &ScrollHandle,
    view: EntityId,
) {
    if STEPPING.replace(true) {
        return;
    }
    cx.notify(view);
    schedule_next_frame(window, vertical.clone(), horizontal.clone(), view);
}

/// 覆盖表格的滚轮接管层：绘制在表格之前，在捕获阶段把滚轮线条事件变成滑行。
pub fn wheel_glide(
    vertical: ScrollHandle,
    horizontal: ScrollHandle,
    view: EntityId,
) -> impl IntoElement {
    canvas(
        |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
        move |_, hitbox, window, _cx| {
            window.on_mouse_event(move |event: &ScrollEvent, phase, window, cx| {
                if phase != DispatchPhase::Capture
                    || event.touch_phase != TouchPhase::Moved
                    || !hitbox.should_handle_scroll(window)
                {
                    return;
                }
                // 只有鼠标滚轮的“行”事件需要滑行；触摸板的像素事件已经足够平滑。
                let ScrollDelta::Lines(lines) = event.delta else {
                    return;
                };
                let (axis, amount) = wheel_axis(lines, event.modifiers.shift);
                if amount == 0. || !amount.is_finite() {
                    return;
                }
                // 与 Argus 一致：垂直滚动只在列表正文上接管；水平滚动在正文或表头上接管。
                let body = vertical.bounds();
                let header = horizontal.bounds();
                if !body.contains(&event.position)
                    && (axis == Axis::Vertical || !header.contains(&event.position))
                {
                    return;
                }
                let handle = match axis {
                    Axis::Vertical => &vertical,
                    Axis::Horizontal => &horizontal,
                };
                if scroll_by_lines(axis, handle, amount) {
                    start_stepping(window, cx, &vertical, &horizontal, view);
                    cx.stop_propagation();
                } else if target(axis, along(handle.offset(), axis)) != along(handle.offset(), axis)
                {
                    // 已经滑到边缘但滑行尚未结束时，仍接管本次滚轮，
                    // 避免组件自己的瞬移把滑行打断在半路。
                    cx.stop_propagation();
                }
            });
        },
    )
    .absolute()
    .size_full()
}

fn wheel_axis(lines: Point<f32>, shift: bool) -> (Axis, f32) {
    // Windows 会把 Shift+滚轮映射成 x；其他平台的事件可能仍保留 y。
    if shift && lines.x == 0. {
        (Axis::Horizontal, lines.y)
    } else if lines.x.abs() > lines.y.abs() {
        (Axis::Horizontal, lines.x)
    } else {
        (Axis::Vertical, lines.y)
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::px;

    use super::{ease, same_offset, segment};

    #[test]
    fn boundary_residue_is_not_an_external_scroll() {
        // uniform_list 在底边把共享偏移夹到它自己的 max，而 ScrollHandle 的
        // max_offset 由另一条浮点路径算出，两者可能差一个亚像素。这个差值
        // 不能被当成「被其他来源滚动过」，否则向上滑行的第一帧就会被取消，
        // 表现为列表到底后滚轮再也滚不上去。
        assert!(same_offset(px(-12042.286), px(-12042.285)));
        assert!(!same_offset(px(-100.), px(-100.6)));
    }

    #[test]
    fn durations_follow_chromium_inverse_delta() {
        assert!((segment(100.) - 0.2).abs() < 1e-6);
        assert!((segment(-120.) - 0.2).abs() < 1e-6);
        assert!((segment(300.) - 0.15).abs() < 1e-6);
        assert!((segment(900.) - 0.1).abs() < 1e-6);
    }

    #[test]
    fn ease_in_out_matches_css_and_carries_slope() {
        let (half, slope) = ease(0., 0.5);
        assert!((half - 0.5).abs() < 1e-4);
        assert!(slope > 1.5);
        assert!(ease(0., 0.).1.abs() < 1e-4);
        assert!((ease(2., 0.).1 - 2.).abs() < 1e-3);
        assert!((ease(0., 1.).0 - 1.).abs() < 1e-5);
    }
}
