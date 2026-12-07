import { useEffect, useRef } from "react";

import { Nav } from "./components/Nav";
import { DialogOverlay, ToastOverlay } from "./components/Overlays";
import { TableMenu, TokenMenu } from "./components/Menu";
import { RepoPage } from "./components/RepoPage";
import { StatusBar } from "./components/StatusBar";
import { TitleBar } from "./components/TitleBar";
import { TooltipLayer } from "./components/primitives";
import { dispatch } from "./ipc";
import { useGlobalKeyboard } from "./keyboard";
import { SettingsPage } from "./pages/SettingsPage";
import { TokensPage } from "./pages/TokensPage";
import { useApp } from "./store";
import { applyTheme } from "./theme";

export default function App() {
  const state = useApp();
  useGlobalKeyboard();
  // --theme 只决定启动时的初始主题（与 GPUI/iced 一致）；消费一次后清空，
  // 否则它会永久压过设置页与标题栏的主题切换。
  const themeOverride = useRef(state.themeOverride);

  useEffect(() => {
    applyTheme(state.settings, themeOverride.current);
    themeOverride.current = null;
  }, [state.settings]);

  useEffect(() => {
    const query = window.matchMedia("(prefers-color-scheme: dark)");
    const onChange = () => applyTheme(state.settings, themeOverride.current);
    query.addEventListener("change", onChange);
    return () => query.removeEventListener("change", onChange);
  }, [state.settings]);

  const pageHost = useRef<HTMLDivElement>(null);
  useEffect(() => {
    const host = pageHost.current;
    const element = host?.firstElementChild as HTMLElement | null;
    if (!element || window.matchMedia("(prefers-reduced-motion: reduce)").matches) {
      return;
    }
    const total = 160;
    const frames: Keyframe[] = [];
    for (let elapsed = 0; elapsed <= total; elapsed += 4) {
      const progress = 1 - Math.pow(1 - elapsed / total, 3);
      frames.push({
        offset: elapsed / total,
        opacity: String(0.4 + 0.6 * progress),
        transform: `translateY(${(1 - progress) * 6}px)`,
      });
    }
    element.animate(frames, { duration: total, easing: "linear", fill: "none" });
  }, [state.page]);

  useEffect(() => {
    let frame = 0;
    let last = window.innerWidth;
    void dispatch({ type: "viewportChanged", width: last });
    const update = () => {
      frame = 0;
      const width = window.innerWidth;
      if (Math.abs(width - last) > 0.5) {
        last = width;
        void dispatch({ type: "viewportChanged", width });
      }
    };
    const onResize = () => {
      if (!frame) frame = requestAnimationFrame(update);
    };
    window.addEventListener("resize", onResize);
    return () => {
      window.removeEventListener("resize", onResize);
      if (frame) cancelAnimationFrame(frame);
    };
  }, []);

  const page =
    state.page === "repos" ? (
      <RepoPage state={state} />
    ) : state.page === "tokens" ? (
      <TokensPage state={state} />
    ) : (
      <SettingsPage state={state} />
    );

  return (
    <div className="app">
      <TitleBar state={state} />
      <div className="main">
        <Nav state={state} />
        <div className="workspace">
          <div className="page-host" ref={pageHost}>
            <div key={state.page} style={{ height: "100%" }}>
              {page}
            </div>
          </div>
          <StatusBar state={state} />
        </div>
      </div>
      <DialogOverlay state={state} />
      <ToastOverlay state={state} />
      <TokenMenu state={state} />
      <TableMenu state={state} />
      <TooltipLayer />
    </div>
  );
}
