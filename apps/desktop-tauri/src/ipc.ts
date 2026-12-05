// Tauri IPC：首帧快照 + 增量 patch 事件；命令同步返回 patch，保证点击后
// 状态顺序与 GPUI 端一致。
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

import { store } from "./store";
import type { Command, EffectEvent, Patch, Snapshot } from "./types";

export async function dispatch(command: Command): Promise<void> {
  const patches = await invoke<Patch[]>("dispatch", { cmd: command });
  store.apply(patches);
}

/** 拖拽等高频路径使用：不等返回值，避免事件队列堆积。 */
export function dispatchQuiet(command: Command): void {
  void dispatch(command);
}

/** 启动：先订阅事件再取快照，确保不丢 patch。窗口由 main.tsx 在首帧后显示。 */
export async function start(): Promise<void> {
  await listen<Patch[]>("state://patch", (event) => {
    store.apply(event.payload);
  });
  await listen<EffectEvent>("state://effect", (event) => {
    const payload = event.payload;
    if (payload.type === "focusSearch") {
      window.dispatchEvent(new CustomEvent("gfs:focus-search"));
    } else if (payload.type === "fitColumn" && payload.key) {
      window.dispatchEvent(new CustomEvent("gfs:fit-column", { detail: payload.key }));
    }
  });
  const snapshot = await invoke<Snapshot>("get_snapshot");
  store.init(snapshot);
}
