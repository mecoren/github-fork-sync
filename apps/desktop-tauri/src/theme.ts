import { invoke } from "@tauri-apps/api/core";

import type { SettingsView, ThemePref } from "./types";

export function prefersDark(): boolean {
  return window.matchMedia("(prefers-color-scheme: dark)").matches;
}

export function effectiveTheme(
  settings: SettingsView,
  override: ThemePref | null,
): "light" | "dark" {
  const preference = override ?? settings.theme;
  if (preference === "system") {
    return prefersDark() ? "dark" : "light";
  }
  return preference;
}

/** 把主题与字号缩放写到根元素；system 模式跟随系统媒体查询。 */
export function applyTheme(
  settings: SettingsView,
  override: ThemePref | null,
): "light" | "dark" {
  const theme = effectiveTheme(settings, override);
  document.documentElement.dataset.theme = theme;
  document.documentElement.style.setProperty("--font-scale", String(settings.fontScale));
  // 同步 DWM 窗口主题，让 Mica 背景与界面亮暗一致（否则深色界面会透出浅色 Mica）。
  void invoke("set_native_theme", { theme }).catch(() => {});
  return theme;
}
