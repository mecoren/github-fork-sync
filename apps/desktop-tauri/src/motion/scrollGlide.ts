// 绑定到 DOM 的滚动滑行：1:1 移植 GPUI 端 `ui/scroll_glide.rs` 的算法。
// 浏览器把滚轮事件归一化为像素，这里按 `PIXELS_PER_LINE` 换算回行数，
// 再用 Chromium 的 kInverseDelta 缓动逐帧推进，保证与 GPUI 端手感一致。
//
// 垂直滚动直接驱动 scrollTop；水平滚动驱动自定义的 scrollLeft 状态，
// 因此目标用回调抽象，算法本身与轴无关。

/** Chromium 在 Windows 上每滚轮行的像素数（默认 3 行 = 100px）。 */
export const PIXELS_PER_LINE = 100 / 3;

export type Axis = "y" | "x";

export interface GlideTarget {
  offset(axis: Axis): number;
  max(axis: Axis): number;
  setOffset(axis: Axis, value: number): void;
  /** 滑行推进一帧后通知渲染。 */
  paint(): void;
}

interface Glide {
  from: number;
  to: number;
  start: number;
  duration: number | null;
  slope: number;
  velocity: number;
  written: number;
}

/** 一段滑行的时长（秒），照抄 Chromium 的 kInverseDelta：距离越长帧数越少。 */
function segment(distance: number): number {
  const RAMP_START = 120;
  const RAMP_END = 480;
  const MIN_FRAMES = 6;
  const MAX_FRAMES = 12;
  const slope = (MIN_FRAMES - MAX_FRAMES) / (RAMP_END - RAMP_START);
  const frames = Math.min(
    MAX_FRAMES,
    Math.max(MIN_FRAMES, MAX_FRAMES + (Math.abs(distance) - RAMP_START) * slope),
  );
  return frames / 60;
}

/** cubic-bezier(0.42, 0.42 * slope, 0.58, 1)：x 处的进度与斜率。 */
function ease(slope: number, x: number): [number, number] {
  const x1 = 0.42;
  const y1 = 0.42 * slope;
  const x2 = 0.58;
  const y2 = 1;
  const cx = 3 * x1;
  const cy = 3 * y1;
  const bx = 3 * (x2 - x1) - cx;
  const by = 3 * (y2 - y1) - cy;
  const ax = 1 - cx - bx;
  const ay = 1 - cy - by;
  const curveX = (t: number) => ((ax * t + bx) * t + cx) * t;
  const speedX = (t: number) => (3 * ax * t + 2 * bx) * t + cx;
  let t = x;
  for (let i = 0; i < 8; i += 1) {
    const error = curveX(t) - x;
    const speed = speedX(t);
    if (Math.abs(error) < 1e-6 || Math.abs(speed) < 1e-6) break;
    t = Math.min(1, Math.max(0, t - error / speed));
  }
  if (Math.abs(curveX(t) - x) > 1e-4) {
    let low = 0;
    let high = 1;
    for (let i = 0; i < 32; i += 1) {
      t = (low + high) / 2;
      if (curveX(t) < x) low = t;
      else high = t;
    }
  }
  const y = ((ay * t + by) * t + cy) * t;
  const dy = (3 * ay * t + 2 * by) * t + cy;
  const dx = speedX(t);
  return [y, Math.abs(dx) < 1e-6 ? 0 : dy / dx];
}

function snap(value: number): number {
  const dpr = window.devicePixelRatio || 1;
  return Math.round(value * dpr) / dpr;
}

export class ScrollGlide {
  private glides: Record<Axis, Glide | null> = { y: null, x: null };
  private stepping = false;
  private frame = 0;

  constructor(private readonly target: GlideTarget) {}

  /** 按滚轮行数滚动：在滑行目标上累加（滚轮突然变向也能接力）。 */
  scrollByLines(axis: Axis, lines: number): boolean {
    const current = this.target.offset(axis);
    const max = this.target.max(axis);
    const clamp = (value: number) => Math.min(max, Math.max(0, value));
    const active = this.glides[axis];
    const base = active && active.written === current ? active.to : current;
    const currentTarget = clamp(base);
    const to = clamp(currentTarget + lines * PIXELS_PER_LINE);
    if (to === currentTarget) {
      return false;
    }
    const now = performance.now() / 1000;
    let from = current;
    let velocity = 0;
    if (active && active.written === current) {
      from = this.value(active, now);
      velocity = this.velocity(active, now);
    }
    this.glides[axis] = {
      from,
      to,
      start: now,
      duration: null,
      slope: 0,
      velocity,
      written: current,
    };
    this.startStepping();
    return true;
  }

  cancel(): void {
    this.glides = { y: null, x: null };
  }

  private progress(glide: Glide, now: number): number {
    if (glide.duration && glide.duration > 0) {
      return Math.min(1, (now - glide.start) / glide.duration);
    }
    return 0;
  }

  private value(glide: Glide, now: number): number {
    const [y] = ease(glide.slope, this.progress(glide, now));
    return glide.from + (glide.to - glide.from) * y;
  }

  private velocity(glide: Glide, now: number): number {
    if (glide.duration && glide.duration > 0) {
      const x = this.progress(glide, now);
      if (x >= 1) return 0;
      return (ease(glide.slope, x)[1] * (glide.to - glide.from)) / glide.duration;
    }
    return glide.velocity;
  }

  private startStepping(): void {
    if (this.stepping) return;
    this.stepping = true;
    const step = () => {
      const now = performance.now() / 1000;
      this.advance("y", now);
      this.advance("x", now);
      this.target.paint();
      if (this.gliding("y", now) || this.gliding("x", now)) {
        this.frame = requestAnimationFrame(step);
      } else {
        this.stepping = false;
      }
    };
    this.frame = requestAnimationFrame(step);
  }

  private gliding(axis: Axis, now: number): boolean {
    const glide = this.glides[axis];
    if (!glide) return false;
    const length = glide.duration ?? segment(0);
    return now - glide.start <= length + 0.1;
  }

  private advance(axis: Axis, now: number): void {
    const glide = this.glides[axis];
    if (!glide) return;
    const current = this.target.offset(axis);
    const max = this.target.max(axis);
    const clamp = (value: number) => Math.min(max, Math.max(0, value));
    // 偏移被其他来源改过（点击滚动、数据重建等）：结束本次滑行。
    if (glide.written !== current) {
      this.glides[axis] = null;
      return;
    }
    const to = clamp(glide.to);
    if (glide.duration === null || to !== glide.to) {
      if (glide.duration !== null) {
        glide.velocity = this.velocity(glide, now);
        glide.from = this.value(glide, now);
        glide.start = now;
      }
      glide.to = to;
      const distance = to - glide.from;
      if (Math.abs(distance) < 0.01) {
        glide.written = to;
        this.target.setOffset(axis, to);
        this.glides[axis] = null;
        return;
      }
      const duration = segment(distance);
      glide.duration = duration;
      glide.slope = Math.min(1000, Math.max(-1000, (glide.velocity * duration) / distance));
    }
    let value: number;
    if (this.progress(glide, now) >= 1) {
      value = glide.to === max ? glide.to : snap(glide.to);
      this.glides[axis] = null;
    } else {
      value = snap(clamp(this.value(glide, now)));
    }
    glide.written = value;
    this.target.setOffset(axis, value);
  }

  dispose(): void {
    cancelAnimationFrame(this.frame);
    this.stepping = false;
  }
}
