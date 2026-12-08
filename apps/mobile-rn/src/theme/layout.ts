/** 与 Compose/Flutter/README 一致的三档断点。 */
export type LayoutClass = 'compact' | 'medium' | 'expanded';

export const COMPACT_MAX_WIDTH = 600;
export const EXPANDED_MIN_WIDTH = 980;

export function layoutClass(width: number): LayoutClass {
  if (width >= EXPANDED_MIN_WIDTH) {
    return 'expanded';
  }
  if (width >= COMPACT_MAX_WIDTH) {
    return 'medium';
  }
  return 'compact';
}
