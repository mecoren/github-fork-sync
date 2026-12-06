import { invoke } from "@tauri-apps/api/core";
import { createRoot } from "react-dom/client";

import App from "./App";
import { start } from "./ipc";
import { store } from "./store";
import { applyTheme } from "./theme";

import "./styles/tokens.css";
import "./styles/app.css";

const root = document.getElementById("root");
if (!root) {
  throw new Error("missing #root");
}

start()
  .then(() => {
    // 首帧前应用主题/字号，避免显示窗口时闪一下默认配色。
    const state = store.get();
    applyTheme(state.settings, state.themeOverride);
    createRoot(root).render(<App />);
    requestAnimationFrame(() => {
      requestAnimationFrame(() => {
        void invoke("ready");
      });
    });
  })
  .catch((error) => {
    root.textContent = `启动失败：${String(error)}`;
    void invoke("ready");
  });
