import { Platform, type TextStyle } from 'react-native';

export const SANS_FAMILY = 'Inter';
export const MONO_FAMILY =
  Platform.OS === 'ios' ? 'JetBrains Mono' : 'JetBrainsMono';

export const BASE_FONT_SIZE = 13;
export const LINE_HEIGHT = 1.4;
export const LABEL_WEIGHT = 400;

export function clampFontScale(value: number): number {
  return Math.min(1.5, Math.max(0.8, value));
}

function weightName(weight: number): TextStyle['fontWeight'] {
  if (weight <= 350) {
    return '300';
  }
  if (weight <= 450) {
    return '400';
  }
  if (weight <= 550) {
    return '500';
  }
  if (weight <= 650) {
    return '600';
  }
  return '700';
}

export interface FontOptions {
  color?: string;
  weight?: number;
  height?: number;
  mono?: boolean;
  display?: boolean;
}

/**
 * GPUI 的 theme::font(size) / line_height()：只缩放字号，行高跟随 1.4。
 * 变量字体用 fontVariationSettings 精确下发 wght，避免 Android 取最近静态实例。
 */
export function font(
  size: number,
  scale: number,
  options: FontOptions = {},
): TextStyle {
  const scaled = size * scale;
  const style: TextStyle = {
    fontFamily: options.mono ? MONO_FAMILY : SANS_FAMILY,
    fontSize: scaled,
    lineHeight: scaled * (options.height ?? LINE_HEIGHT),
    fontWeight: weightName(options.weight ?? LABEL_WEIGHT),
    fontVariant: ['tabular-nums'],
    includeFontPadding: false,
    color: options.color,
  };
  if (options.display || (options.weight ?? LABEL_WEIGHT) < 350) {
    return {
      ...style,
      fontVariationSettings: `'wght' ${
        options.display ? 330 : options.weight ?? 330
      }`,
    };
  }
  return style;
}

/** 指标数字：22px Display/330，行高 1.05。 */
export function displayFont(
  size: number,
  scale: number,
  color: string,
): TextStyle {
  return font(size, scale, {
    color,
    weight: 330,
    height: 1.05,
    display: true,
  });
}

export function monoFont(
  size: number,
  scale: number,
  color: string,
): TextStyle {
  return font(size, scale, { color, mono: true });
}
