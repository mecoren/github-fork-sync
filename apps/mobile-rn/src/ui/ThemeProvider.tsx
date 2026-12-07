import { createContext, useContext, type ReactNode } from 'react';
import type { GfsThemeName } from '../theme/tokens';
import { paletteFor, type GfsPalette } from '../theme/palette';
import { clampFontScale, font, displayFont, monoFont } from '../theme/typography';

export interface GfsTheme {
  theme: GfsThemeName;
  palette: GfsPalette;
  fontScale: number;
  reduceMotion: boolean;
  font: typeof font;
  display: typeof displayFont;
  mono: typeof monoFont;
}

const ThemeContext = createContext<GfsTheme | null>(null);

export function GfsThemeProvider({
  theme,
  fontScale,
  reduceMotion,
  children,
}: {
  theme: GfsThemeName;
  fontScale: number;
  reduceMotion: boolean;
  children: ReactNode;
}) {
  const value: GfsTheme = {
    theme,
    palette: paletteFor(theme),
    fontScale: clampFontScale(fontScale),
    reduceMotion,
    font,
    display: displayFont,
    mono: monoFont,
  };
  return (
    <ThemeContext.Provider value={value}>{children}</ThemeContext.Provider>
  );
}

export function useGfsTheme(): GfsTheme {
  const value = useContext(ThemeContext);
  if (!value) {
    throw new Error('GfsThemeProvider 缺失');
  }
  return value;
}
