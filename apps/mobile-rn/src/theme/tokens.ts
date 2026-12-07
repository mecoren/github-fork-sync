/**
 * 与 apps/desktop-gpui/resources/theme.json 逐值一致的设计令牌。
 * 修改任何一边都必须同步另一边；__tests__/parity.test.ts 会自动核对。
 */
export type GfsThemeName = 'light' | 'dark';

export interface GfsTokens {
  accent: string;
  onAccent: string;
  ink: string;
  windowBg: string;
  ink2: string;
  ink3: string;
  layer: string;
  layerStrong: string;
  hover: string;
  hoverStrong: string;
  press: string;
  stroke: string;
  strokeStrong: string;
  control: string;
  controlHover: string;
  controlChecked: string;
  flyout: string;
  scrim: string;
  success: string;
  warning: string;
  danger: string;
  onDanger: string;
  scrollThumb: string;
  scrollThumbHover: string;
  tip: string;
}

export const lightTokens: GfsTokens = {
  accent: '#2b62ef',
  onAccent: '#fcfcfc',
  ink: '#0f1216',
  windowBg: '#fafcff',
  ink2: '#66696f',
  ink3: '#92959c',
  layer: 'rgba(255, 255, 255, 0.5)',
  layerStrong: 'rgba(255, 255, 255, 0.78)',
  hover: '#eef2f9',
  hoverStrong: '#ebeff5',
  press: '#e4e8ef',
  stroke: '#e3e4e8',
  strokeStrong: '#d5d7db',
  control: 'rgba(255, 255, 255, 0.72)',
  controlHover: 'rgba(250, 250, 250, 0.55)',
  controlChecked: '#ffffff',
  flyout: 'rgba(255, 255, 255, 0.96)',
  scrim: 'rgba(0, 0, 0, 0.28)',
  success: '#009966',
  warning: '#e17100',
  danger: '#e7000b',
  onDanger: '#ffffff',
  scrollThumb: 'rgba(0, 0, 0, 0.12)',
  scrollThumbHover: 'rgba(0, 0, 0, 0.20)',
  tip: 'rgba(255, 255, 255, 0.96)',
};

export const darkTokens: GfsTokens = {
  accent: '#497ef7',
  onAccent: '#fcfcfc',
  ink: '#eef2f9',
  windowBg: '#0b0d12',
  ink2: '#9298a5',
  ink3: '#6d727b',
  layer: 'rgba(255, 255, 255, 0.05)',
  layerStrong: 'rgba(255, 255, 255, 0.08)',
  hover: '#212630',
  hoverStrong: '#1a1f29',
  press: '#1d1f24',
  stroke: 'rgba(255, 255, 255, 0.10)',
  strokeStrong: 'rgba(255, 255, 255, 0.15)',
  control: 'rgba(255, 255, 255, 0.06)',
  controlHover: 'rgba(255, 255, 255, 0.085)',
  controlChecked: '#33353b',
  flyout: 'rgba(22, 24, 29, 0.96)',
  scrim: 'rgba(0, 0, 0, 0.45)',
  success: '#00bc7d',
  warning: '#fe9a00',
  danger: '#ff6467',
  onDanger: '#fcfcfc',
  scrollThumb: 'rgba(255, 255, 255, 0.12)',
  scrollThumbHover: 'rgba(255, 255, 255, 0.20)',
  tip: 'rgba(22, 24, 29, 0.96)',
};

export const tokensFor = (theme: GfsThemeName): GfsTokens =>
  theme === 'dark' ? darkTokens : lightTokens;

/** 令牌名 → 颜色，供 parity 测试使用。 */
export function namedTokens(tokens: GfsTokens): Record<string, string> {
  return {
    accent: tokens.accent,
    'on-accent': tokens.onAccent,
    ink: tokens.ink,
    'window-bg': tokens.windowBg,
    'ink-2': tokens.ink2,
    'ink-3': tokens.ink3,
    layer: tokens.layer,
    'layer-strong': tokens.layerStrong,
    hover: tokens.hover,
    'hover-strong': tokens.hoverStrong,
    press: tokens.press,
    stroke: tokens.stroke,
    'stroke-strong': tokens.strokeStrong,
    control: tokens.control,
    'control-hover': tokens.controlHover,
    'control-checked': tokens.controlChecked,
    flyout: tokens.flyout,
    scrim: tokens.scrim,
    success: tokens.success,
    warning: tokens.warning,
    danger: tokens.danger,
    'on-danger': tokens.onDanger,
    'scroll-thumb': tokens.scrollThumb,
    'scroll-thumb-hover': tokens.scrollThumbHover,
    tip: tokens.tip,
  };
}
