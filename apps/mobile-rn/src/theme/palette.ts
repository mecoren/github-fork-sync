import type { StatusKind } from '../bridge/dto';
import { type GfsThemeName, type GfsTokens, tokensFor } from './tokens';

export interface GfsPalette {
  theme: GfsThemeName;
  tokens: GfsTokens;
  surface: string;
  controlEdge: string;
  selectionTint: string;
  dangerTint: string;
  errorBorder: string;
  activeTokenBorder: string;
  editingBorder: string;
  overlayScrim: string;
  menuBackground: string;
  shadowLg: string;
  segmentShadow: string;
  ink: string;
  muted: string;
  faint: string;
  background: string;
  layer: string;
  layerStrong: string;
  stroke: string;
  strokeStrong: string;
  hover: string;
  hoverStrong: string;
  press: string;
  control: string;
  controlChecked: string;
  accent: string;
  onAccent: string;
  success: string;
  warning: string;
  danger: string;
  onDanger: string;
  flyout: string;
  tip: string;
  status(kind: StatusKind): string;
}

/** #rrggbb + alpha → rgba()，用于 GPUI 的 accent@15% / danger@8%。 */
export function withAlpha(color: string, alpha: number): string {
  if (color.startsWith('#')) {
    const value = color.slice(1);
    const red = parseInt(value.slice(0, 2), 16);
    const green = parseInt(value.slice(2, 4), 16);
    const blue = parseInt(value.slice(4, 6), 16);
    return `rgba(${red}, ${green}, ${blue}, ${alpha})`;
  }
  return color;
}

export function paletteFor(theme: GfsThemeName): GfsPalette {
  const tokens = tokensFor(theme);
  const dark = theme === 'dark';
  // GPUI 的 shadow_lg：两层 10% 黑；分段胶囊 0 1 2 8%。
  const shadowLg =
    '0px 10px 30px -3px rgba(0, 0, 0, 0.10), 0px 4px 12px -4px rgba(0, 0, 0, 0.10)';
  const segmentShadow = '0px 1px 2px 0px rgba(0, 0, 0, 0.08)';
  return {
    theme,
    tokens,
    surface: dark ? 'rgb(23, 25, 30)' : 'rgb(253, 254, 255)',
    controlEdge: dark ? 'rgba(255, 255, 255, 0.0556)' : '#d5d7db',
    selectionTint: withAlpha(tokens.accent, 0.15),
    dangerTint: withAlpha(tokens.danger, 0.08),
    errorBorder: withAlpha(tokens.danger, 0.35),
    activeTokenBorder: withAlpha(tokens.accent, 0.55),
    editingBorder: withAlpha(tokens.accent, 0.6),
    // GPUI 对话框固定 28% 黑，不使用 dark scrim token。
    overlayScrim: 'rgba(0, 0, 0, 0.28)',
    // GPUI 的菜单/token flyout 强制不透明；0.96 的 flyout 只用于对话框。
    menuBackground: dark ? '#16181d' : '#ffffff',
    shadowLg,
    segmentShadow,
    ink: tokens.ink,
    muted: tokens.ink2,
    faint: tokens.ink3,
    background: tokens.windowBg,
    layer: tokens.layer,
    layerStrong: tokens.layerStrong,
    stroke: tokens.stroke,
    strokeStrong: tokens.strokeStrong,
    hover: tokens.hover,
    hoverStrong: tokens.hoverStrong,
    press: tokens.press,
    control: tokens.control,
    controlChecked: tokens.controlChecked,
    accent: tokens.accent,
    onAccent: tokens.onAccent,
    success: tokens.success,
    warning: tokens.warning,
    danger: tokens.danger,
    onDanger: tokens.onDanger,
    flyout: tokens.flyout,
    tip: tokens.tip,
    status(kind: StatusKind): string {
      switch (kind) {
        case 'behind':
          return tokens.warning;
        case 'ahead':
        case 'checking':
          return tokens.accent;
        case 'latest':
        case 'synced':
          return tokens.success;
        case 'problem':
          return tokens.danger;
        default:
          return tokens.ink3;
      }
    },
  };
}
