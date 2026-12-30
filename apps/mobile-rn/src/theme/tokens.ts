/**
 * 与 apps/desktop-gpui/resources/theme.json 逐值一致的设计令牌。
 * 修改任何一边都必须同步另一边；__tests__/parity.test.ts 会自动核对。
 */
export type GfsThemeName = 'light' | 'dark';

export interface GfsTokens {
  accent: string;
  accentInk: string;
  onAccent: string;
  ink: string;
  windowBg: string;
  ink2: string;
  ink3: string;
  surface1: string;
  surface2: string;
  layer: string;
  layerStrong: string;
  hover: string;
  hoverStrong: string;
  press: string;
  hairline: string;
  hairlineStrong: string;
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
  accentInk: '#2b62ef',
  onAccent: '#fafaff',
  ink: '#1b1b1f',
  windowBg: '#f6f6f7',
  ink2: '#5d5d67',
  ink3: '#8b8b94',
  surface1: '#ffffff',
  surface2: '#efeff2',
  layer: '#ffffff',
  layerStrong: '#f1f1f4',
  hover: 'rgba(0, 0, 0, 0.04)',
  hoverStrong: '#efeff2',
  press: '#e5e5ea',
  hairline: 'rgba(0, 0, 0, 0.07058823529411765)',
  hairlineStrong: 'rgba(0, 0, 0, 0.12156862745098039)',
  stroke: 'rgba(0, 0, 0, 0.07058823529411765)',
  strokeStrong: 'rgba(0, 0, 0, 0.12156862745098039)',
  control: 'rgba(0, 0, 0, 0.035)',
  controlHover: 'rgba(0, 0, 0, 0.06)',
  controlChecked: '#ffffff',
  flyout: 'rgba(255, 255, 255, 0.98)',
  scrim: 'rgba(15, 15, 20, 0.32)',
  success: '#2f9b6b',
  warning: '#b5851b',
  danger: '#d9603a',
  onDanger: '#ffffff',
  scrollThumb: 'rgba(0, 0, 0, 0.12)',
  scrollThumbHover: 'rgba(0, 0, 0, 0.20)',
  tip: 'rgba(255, 255, 255, 0.98)',
};

export const darkTokens: GfsTokens = {
  accent: '#497ef7',
  accentInk: '#497ef7',
  onAccent: '#f5f5fa',
  ink: '#ededef',
  windowBg: '#0e0e10',
  ink2: '#a0a0a8',
  ink3: '#75757d',
  surface1: '#161618',
  surface2: '#1d1d20',
  layer: '#161618',
  layerStrong: '#1d1d20',
  hover: 'rgba(255, 255, 255, 0.045)',
  hoverStrong: '#1d1d20',
  press: '#252529',
  hairline: 'rgba(255, 255, 255, 0.07058823529411765)',
  hairlineStrong: 'rgba(255, 255, 255, 0.12549019607843137)',
  stroke: 'rgba(255, 255, 255, 0.07058823529411765)',
  strokeStrong: 'rgba(255, 255, 255, 0.12549019607843137)',
  control: 'rgba(255, 255, 255, 0.05)',
  controlHover: 'rgba(255, 255, 255, 0.08)',
  controlChecked: '#242428',
  flyout: 'rgba(22, 22, 25, 0.98)',
  scrim: 'rgba(0, 0, 0, 0.55)',
  success: '#4cb782',
  warning: '#f0bf4c',
  danger: '#f2784b',
  onDanger: '#ffffff',
  scrollThumb: 'rgba(255, 255, 255, 0.10)',
  scrollThumbHover: 'rgba(255, 255, 255, 0.18)',
  tip: 'rgba(27, 27, 30, 0.98)',
};

export const tokensFor = (theme: GfsThemeName): GfsTokens =>
  theme === 'dark' ? darkTokens : lightTokens;

/** 令牌名 → 颜色，供 parity 测试使用。 */
export function namedTokens(tokens: GfsTokens): Record<string, string> {
  return {
    'accent': tokens.accent,
    'accent-ink': tokens.accentInk,
    'on-accent': tokens.onAccent,
    'ink': tokens.ink,
    'window-bg': tokens.windowBg,
    'ink-2': tokens.ink2,
    'ink-3': tokens.ink3,
    'surface-1': tokens.surface1,
    'surface-2': tokens.surface2,
    'layer': tokens.layer,
    'layer-strong': tokens.layerStrong,
    'hover': tokens.hover,
    'hover-strong': tokens.hoverStrong,
    'press': tokens.press,
    'hairline': tokens.hairline,
    'hairline-strong': tokens.hairlineStrong,
    'stroke': tokens.stroke,
    'stroke-strong': tokens.strokeStrong,
    'control': tokens.control,
    'control-hover': tokens.controlHover,
    'control-checked': tokens.controlChecked,
    'flyout': tokens.flyout,
    'scrim': tokens.scrim,
    'success': tokens.success,
    'warning': tokens.warning,
    'danger': tokens.danger,
    'on-danger': tokens.onDanger,
    'scroll-thumb': tokens.scrollThumb,
    'scroll-thumb-hover': tokens.scrollThumbHover,
    'tip': tokens.tip,
  };
}
