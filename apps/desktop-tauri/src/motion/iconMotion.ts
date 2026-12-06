// 图标悬浮动效：几何曲线与 GPUI 端 `ui/icon_motion.rs` 完全一致。
// 用 Web Animations 以 4ms 采样同一姿态函数，避免 CSS keyframes 的近似误差。

export interface Pose {
  scaleX: number;
  scaleY: number;
  turn: number;
  shiftX: number;
  shiftY: number;
  alpha: number;
}

export const REST: Pose = {
  scaleX: 1,
  scaleY: 1,
  turn: 0,
  shiftX: 0,
  shiftY: 0,
  alpha: 1,
};

type Motion =
  | { kind: "spin"; degrees: number }
  | { kind: "swing"; degrees: number }
  | { kind: "nudge"; x: number; y: number }
  | { kind: "pop" }
  | { kind: "blink" }
  | { kind: "enter" };

function bezier(x1: number, y1: number, x2: number, y2: number, t: number): number {
  const x = Math.min(1, Math.max(0, t));
  const curve = (a: number, b: number, s: number) => {
    const u = 1 - s;
    return 3 * u * u * s * a + 3 * u * s * s * b + s * s * s;
  };
  let low = 0;
  let high = 1;
  for (let i = 0; i < 24; i += 1) {
    const mid = (low + high) / 2;
    if (curve(x1, x2, mid) < x) low = mid;
    else high = mid;
  }
  return curve(y1, y2, (low + high) / 2);
}

function easeEnter(t: number): number {
  return bezier(0.33, 1, 0.68, 1, t);
}

function easeMove(t: number): number {
  return bezier(0.33, 0, 0.1, 1, t);
}

function easeOut(t: number): number {
  return bezier(0.1, 0.9, 0.2, 1, t);
}

/** 先快速出去、再缓缓回来：两端为 0，约 1/5 处达到 1。 */
function thereAndBack(t: number): number {
  return Math.sin(Math.PI * easeEnter(t));
}

function motionOf(icon: string): Motion {
  switch (icon) {
    case "refresh-cw":
    case "rotate-cw":
    case "rotate-ccw":
      return { kind: "spin", degrees: -360 };
    case "settings":
      return { kind: "spin", degrees: -60 };
    case "contrast":
      return { kind: "swing", degrees: 180 };
    case "eye":
    case "eye-off":
    case "eye-closed":
      return { kind: "blink" };
    case "square-arrow-out-up-right":
      return { kind: "nudge", x: 1.5, y: -1.5 };
    case "arrow-down":
    case "chevron-down":
      return { kind: "nudge", x: 0, y: 2 };
    case "arrow-up":
    case "chevron-up":
      return { kind: "nudge", x: 0, y: -2 };
    case "chevron-right":
    case "menu":
    case "panel-right":
      return { kind: "nudge", x: 2, y: 0 };
    case "git-fork":
      return { kind: "swing", degrees: -12 };
    case "pencil":
    case "trash":
      return { kind: "swing", degrees: -10 };
    default:
      return { kind: "pop" };
  }
}

function duration(motion: Motion): number {
  switch (motion.kind) {
    case "spin":
      return Math.abs(motion.degrees) >= 180 ? 620 : 420;
    case "swing":
      return 460;
    case "nudge":
      return 420;
    case "pop":
      return 320;
    case "blink":
      return 240;
    case "enter":
      return 260;
  }
}

function poseAt(motion: Motion, t: number): Pose {
  if (t >= 1) return REST;
  const time = Math.max(0, t);
  switch (motion.kind) {
    case "spin":
      return {
        ...REST,
        turn: ((motion.degrees * Math.PI) / 180) * (1 - easeMove(time)),
      };
    case "swing":
      return {
        ...REST,
        turn: ((motion.degrees * Math.PI) / 180) * thereAndBack(time),
      };
    case "nudge": {
      const far = thereAndBack(time);
      return { ...REST, shiftX: motion.x * far, shiftY: motion.y * far };
    }
    case "pop": {
      const scale = 1 + 0.14 * thereAndBack(time);
      return { ...REST, scaleX: scale, scaleY: scale };
    }
    case "blink":
      return { ...REST, scaleY: 1 - 0.82 * Math.sin(Math.PI * time) };
    case "enter": {
      const scale = 0.6 + 0.4 * bezier(0.34, 1.56, 0.64, 1, time);
      return {
        ...REST,
        scaleX: scale,
        scaleY: scale,
        alpha: easeOut(Math.min(1, time / 0.5)),
      };
    }
  }
}

const icons = new Map<string, { element: WeakRef<HTMLElement> | null; icon: string }>();
const animations = new Map<string, Animation>();

export function prefersReducedMotion(): boolean {
  return window.matchMedia("(prefers-reduced-motion: reduce)").matches;
}

/** 注册图标元素；图标被替换时返回 true（调用方据此播放 Enter 入场）。 */
export function registerIcon(control: string, element: HTMLElement, icon: string): boolean {
  const previous = icons.get(control);
  icons.set(control, { element: new WeakRef(element), icon });
  return previous !== undefined && previous.icon !== icon;
}

export function playIcon(control: string): void {
  if (prefersReducedMotion()) return;
  const record = icons.get(control);
  const element = record?.element?.deref();
  if (!record || !element) return;
  animations.get(control)?.cancel();
  const motion = motionOf(record.icon);
  const total = duration(motion);
  const step = 4;
  const frames: Keyframe[] = [];
  for (let elapsed = 0; elapsed <= total; elapsed += step) {
    const pose = poseAt(motion, elapsed / total);
    frames.push({
      offset: elapsed / total,
      transform: `translate(${pose.shiftX}px, ${pose.shiftY}px) rotate(${pose.turn}rad) scale(${pose.scaleX}, ${pose.scaleY})`,
      opacity: String(pose.alpha),
    });
  }
  const animation = element.animate(frames, {
    duration: total,
    easing: "linear",
    fill: "none",
  });
  animations.set(control, animation);
}

export function playEnter(control: string): void {
  if (prefersReducedMotion()) return;
  const record = icons.get(control);
  const element = record?.element?.deref();
  if (!record || !element) return;
  animations.get(control)?.cancel();
  const motion: Motion = { kind: "enter" };
  const total = duration(motion);
  const frames: Keyframe[] = [];
  for (let elapsed = 0; elapsed <= total; elapsed += 4) {
    const pose = poseAt(motion, elapsed / total);
    frames.push({
      offset: elapsed / total,
      transform: `scale(${pose.scaleX}, ${pose.scaleY})`,
      opacity: String(pose.alpha),
    });
  }
  animations.set(
    control,
    element.animate(frames, { duration: total, easing: "linear", fill: "none" }),
  );
}
