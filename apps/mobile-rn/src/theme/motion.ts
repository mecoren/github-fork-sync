import { useEffect, useState } from 'react';
import { AccessibilityInfo, Easing } from 'react-native';

/** GPUI 的 1-(1-t)^3 页面入场曲线。 */
export const easeOutCubic = Easing.out(Easing.cubic);
export const easeEnter = Easing.bezier(0.33, 1, 0.68, 1);
export const easeMove = Easing.bezier(0.33, 0, 0.1, 1);

export const PAGE_ENTER_DURATION = 160;
export const PAGE_ENTER_OFFSET = 6;
export const NAV_INDICATOR_DURATION = 220;
export const DETAILS_DURATION = 200;
export const SHEET_DURATION = 220;
export const SEGMENT_DURATION = 250;
export const SPINNER_DURATION = 1200;
export const TOAST_LIFETIME = 5000;
export const EVENT_PUMP_INTERVAL = 16;

export function bezier(
  x1: number,
  y1: number,
  x2: number,
  y2: number,
  t: number,
): number {
  const clamped = Math.min(1, Math.max(0, t));
  const curve = (a: number, b: number, s: number): number => {
    const u = 1 - s;
    return 3 * u * u * s * a + 3 * u * s * s * b + s * s * s;
  };
  let low = 0;
  let high = 1;
  for (let index = 0; index < 24; index += 1) {
    const mid = (low + high) / 2;
    if (curve(x1, x2, mid) < clamped) {
      low = mid;
    } else {
      high = mid;
    }
  }
  return curve(y1, y2, (low + high) / 2);
}

export function easeOut(t: number): number {
  return bezier(0.1, 0.9, 0.2, 1, t);
}

export function easeEnterValue(t: number): number {
  return bezier(0.33, 1, 0.68, 1, t);
}

export function easeMoveValue(t: number): number {
  return bezier(0.33, 0, 0.1, 1, t);
}

export function thereAndBack(t: number): number {
  return Math.sin(Math.PI * easeEnterValue(t));
}

export type IconMotion =
  | { kind: 'spin'; degrees: number; duration: number }
  | { kind: 'swing'; degrees: number; duration: number }
  | { kind: 'nudge'; x: number; y: number; duration: number }
  | { kind: 'pop'; duration: number }
  | { kind: 'blink'; duration: number };

const motion = (
  kind: IconMotion['kind'],
  duration: number,
  values: Partial<IconMotion> = {},
): IconMotion => ({ kind, duration, ...values } as IconMotion);

/** 与 crates/gfs-state/src/icon_name.rs 的 Icon::motion() 完全一致。 */
export function iconMotion(name: string): IconMotion {
  const key = name.replace(/\.svg$/, '');
  switch (key) {
    case 'refresh-cw':
    case 'rotate-ccw':
      return motion('spin', 620, { degrees: -360 });
    case 'settings':
      return motion('spin', 420, { degrees: -60 });
    case 'contrast':
      return motion('swing', 460, { degrees: 180 });
    case 'eye':
    case 'eye-off':
      return motion('blink', 240);
    case 'square-arrow-out-up-right':
      return motion('nudge', 420, { x: 1.5, y: -1.5 });
    case 'arrow-down':
    case 'chevron-down':
      return motion('nudge', 420, { x: 0, y: 2 });
    case 'arrow-up':
    case 'chevron-up':
      return motion('nudge', 420, { x: 0, y: -2 });
    case 'chevron-right':
    case 'menu':
    case 'panel-right':
      return motion('nudge', 420, { x: 2, y: 0 });
    case 'git-fork':
      return motion('swing', 460, { degrees: -12 });
    case 'pencil':
    case 'trash':
      return motion('swing', 460, { degrees: -10 });
    default:
      return motion('pop', 320);
  }
}

export interface MotionPose {
  rotate: number;
  translateX: number;
  translateY: number;
  scaleX: number;
  scaleY: number;
  opacity: number;
}

export function poseAt(spec: IconMotion, t: number): MotionPose {
  if (t >= 1) {
    return {
      rotate: 0,
      translateX: 0,
      translateY: 0,
      scaleX: 1,
      scaleY: 1,
      opacity: 1,
    };
  }
  const clamped = Math.max(0, t);
  switch (spec.kind) {
    case 'spin': {
      const radians = (spec.degrees * Math.PI) / 180;
      return {
        rotate: radians * (1 - easeMoveValue(clamped)),
        translateX: 0,
        translateY: 0,
        scaleX: 1,
        scaleY: 1,
        opacity: 1,
      };
    }
    case 'swing': {
      const far = thereAndBack(clamped);
      return {
        rotate: (spec.degrees * Math.PI * far) / 180,
        translateX: 0,
        translateY: 0,
        scaleX: 1,
        scaleY: 1,
        opacity: 1,
      };
    }
    case 'nudge': {
      const far = thereAndBack(clamped);
      return {
        rotate: 0,
        translateX: spec.x * far,
        translateY: spec.y * far,
        scaleX: 1,
        scaleY: 1,
        opacity: 1,
      };
    }
    case 'pop': {
      const scale = 1 + 0.14 * thereAndBack(clamped);
      return {
        rotate: 0,
        translateX: 0,
        translateY: 0,
        scaleX: scale,
        scaleY: scale,
        opacity: 1,
      };
    }
    case 'blink': {
      return {
        rotate: 0,
        translateX: 0,
        translateY: 0,
        scaleX: 1,
        scaleY: 1 - 0.82 * Math.sin(Math.PI * clamped),
        opacity: 1,
      };
    }
  }
}

export interface MotionOutput {
  rotate: string[];
  translateX: number[];
  translateY: number[];
  scaleX: number[];
  scaleY: number[];
}

/** 给 Animated.Value.interpolate 用的采样表（24 段足够平滑）。 */
export function motionOutput(spec: IconMotion): MotionOutput {
  const steps = 24;
  const poses = Array.from({ length: steps + 1 }, (_, index) =>
    poseAt(spec, index / steps),
  );
  return {
    rotate: poses.map(pose => `${(pose.rotate * 180) / Math.PI}deg`),
    translateX: poses.map(pose => pose.translateX),
    translateY: poses.map(pose => pose.translateY),
    scaleX: poses.map(pose => pose.scaleX),
    scaleY: poses.map(pose => pose.scaleY),
  };
}

export function useReduceMotion(): boolean {
  const [reduce, setReduce] = useState(false);
  useEffect(() => {
    let mounted = true;
    AccessibilityInfo.isReduceMotionEnabled()
      .then(value => {
        if (mounted) {
          setReduce(value);
        }
      })
      .catch(() => {});
    const subscription = AccessibilityInfo.addEventListener(
      'reduceMotionChanged',
      value => setReduce(value),
    );
    return () => {
      mounted = false;
      subscription.remove();
    };
  }, []);
  return reduce;
}
