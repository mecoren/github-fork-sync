import fs from 'fs';
import path from 'path';
import { darkTokens, lightTokens, namedTokens } from '../src/theme/tokens';
import { iconMotion } from '../src/theme/motion';
import { metrics } from '../src/theme/mobileMetrics';
import { COMPACT_MAX_WIDTH, EXPANDED_MIN_WIDTH, layoutClass } from '../src/theme/layout';
import { BASE_FONT_SIZE, LINE_HEIGHT } from '../src/theme/typography';

const repoRoot = path.resolve(__dirname, '../../..');

function read(relative: string): string {
  return fs.readFileSync(path.join(repoRoot, relative), 'utf8');
}

function rgba(value: string): [number, number, number, number] {
  const trimmed = value.trim();
  if (trimmed.startsWith('#')) {
    const hex = trimmed.slice(1);
    // theme.json 使用 #RRGGBBAA（末字节为透明度）。
    const hasAlpha = hex.length === 8;
    return [
      parseInt(hex.slice(0, 2), 16),
      parseInt(hex.slice(2, 4), 16),
      parseInt(hex.slice(4, 6), 16),
      hasAlpha ? parseInt(hex.slice(6, 8), 16) / 255 : 1,
    ];
  }
  const match = trimmed.match(/rgba?\((.*)\)/);
  if (!match) {
    throw new Error(`unknown color: ${value}`);
  }
  const parts = (match[1] ?? '')
    .replace('/', ' ')
    .split(/[\s,]+/)
    .filter(Boolean)
    .map(Number);
  return [parts[0] ?? 0, parts[1] ?? 0, parts[2] ?? 0, parts[3] ?? 1];
}

function expectColor(actual: string, expected: string, label: string) {
  const left = rgba(actual);
  const right = rgba(expected);
  expect([label, ...left.slice(0, 3)]).toEqual([label, ...right.slice(0, 3)]);
  expect(left[3]).toBeCloseTo(right[3], 5);
}

function rustConst(source: string, name: string): number {
  const match = source.match(
    new RegExp(`(?:pub\\s+)?const\\s+${name}\\s*:\\s*f32\\s*=\\s*([0-9.]+)`),
  );
  if (!match) {
    throw new Error(`missing Rust constant ${name}`);
  }
  return Number(match[1]);
}

describe('GPUI design token parity', () => {
  const design = JSON.parse(
    read('apps/desktop-gpui/resources/theme.json'),
  ) as { light: Record<string, string>; dark: Record<string, string> };

  it.each([
    ['light', lightTokens, design.light],
    ['dark', darkTokens, design.dark],
  ])('matches every %s color token', (_name, tokens, source) => {
    const actual = namedTokens(tokens);
    for (const [key, value] of Object.entries(source)) {
      expect(actual[key]).toBeDefined();
      expectColor(actual[key] ?? '', value, key);
    }
    expect(Object.keys(actual).sort()).toEqual(Object.keys(source).sort());
  });

  it('matches GPUI layout constants used by the mobile shell', () => {
    // 布局常量已收敛到 gfs-state::layout（GPUI theme.rs 只是 re-export）。
    const layoutRs = read('crates/gfs-state/src/layout.rs');
    expect(metrics.topBarHeight).toBe(rustConst(layoutRs, 'TITLEBAR_HEIGHT'));
    expect(metrics.pagePadding).toBe(rustConst(layoutRs, 'PAGE_PADDING'));
    expect(metrics.cardRadius).toBe(rustConst(layoutRs, 'CARD_RADIUS'));
    expect(BASE_FONT_SIZE).toBe(rustConst(layoutRs, 'BASE_FONT'));
    expect(LINE_HEIGHT).toBe(rustConst(layoutRs, 'LINE_HEIGHT'));
    expect(metrics.menuRadius).toBe(8);
    expect(metrics.buttonRadius).toBe(4);
    expect(metrics.checkboxRadius).toBe(4);
  });

  it('matches the mobile shell geometry shared with Flutter/Compose', () => {
    expect(metrics.topBarHeight).toBe(48);
    expect(metrics.pagePadding).toBe(12);
    expect(metrics.metricsCellHeight).toBe(72);
    expect(metrics.listHeaderHeight).toBe(44);
    expect(metrics.rowWithDescription).toBe(84);
    expect(metrics.rowWithoutDescription).toBe(62);
    expect(metrics.bottomNavHeight).toBe(60);
    expect(metrics.navRailWidth).toBe(76);
    expect(metrics.navExpandedWidth).toBe(184);
    expect(metrics.detailPanelWidth).toBe(348);
    expect(metrics.detailPanelMinWidth).toBe(300);
    expect(metrics.detailPanelMaxWidth).toBe(560);
    expect(metrics.segmentTrackHeight).toBe(32);
    expect(metrics.segmentItemHeight).toBe(26);
    expect(metrics.buttonHeight).toBe(32);
    expect(metrics.buttonHitHeight).toBe(44);
    expect(metrics.checkboxSize).toBe(16);
    expect(metrics.checkboxHit).toBe(40);
  });

  it('maps the three responsive tiers at the documented breakpoints', () => {
    expect(COMPACT_MAX_WIDTH).toBe(600);
    expect(EXPANDED_MIN_WIDTH).toBe(980);
    expect(layoutClass(599)).toBe('compact');
    expect(layoutClass(600)).toBe('medium');
    expect(layoutClass(979)).toBe('medium');
    expect(layoutClass(980)).toBe('expanded');
  });

  it('keeps GPUI icon motion durations', () => {
    expect(iconMotion('refresh-cw')).toMatchObject({
      kind: 'spin',
      degrees: -360,
      duration: 620,
    });
    expect(iconMotion('rotate-ccw')).toMatchObject({
      kind: 'spin',
      degrees: -360,
      duration: 620,
    });
    expect(iconMotion('settings')).toMatchObject({
      kind: 'spin',
      degrees: -60,
      duration: 420,
    });
    expect(iconMotion('contrast')).toMatchObject({
      kind: 'swing',
      degrees: 180,
      duration: 460,
    });
    expect(iconMotion('eye')).toMatchObject({ kind: 'blink', duration: 240 });
    expect(iconMotion('arrow-down')).toMatchObject({
      kind: 'nudge',
      x: 0,
      y: 2,
      duration: 420,
    });
    expect(iconMotion('git-fork')).toMatchObject({
      kind: 'swing',
      degrees: -12,
      duration: 460,
    });
    expect(iconMotion('pencil')).toMatchObject({
      kind: 'swing',
      degrees: -10,
      duration: 460,
    });
    expect(iconMotion('book')).toMatchObject({ kind: 'pop', duration: 320 });
  });
});
