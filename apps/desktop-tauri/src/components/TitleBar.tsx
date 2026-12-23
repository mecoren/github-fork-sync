import { getCurrentWindow } from "@tauri-apps/api/window";
import { useEffect, useRef, useState } from "react";

import { Icon } from "../icons";
import { dispatch } from "../ipc";
import { playIcon } from "../motion/iconMotion";
import type { AppState } from "../store";
import { MovingIcon, useTooltip } from "./primitives";

const measureContext = document.createElement("canvas").getContext("2d");

function measureText(text: string, size: number, display = false): number {
  if (!measureContext) return text.length * size;
  const family = display ? "Segoe UI Variable Display" : "Segoe UI Variable Text";
  measureContext.font = `400 ${size}px "${family}", "Segoe UI", "Microsoft YaHei UI", "Yu Gothic UI", "Meiryo", "Segoe UI Symbol"`;
  return Math.ceil(measureContext.measureText(text).width);
}

export function TitleBar({ state }: { state: AppState }) {
  const [maximized, setMaximized] = useState(false);
  useEffect(() => {
    const windowHandle = getCurrentWindow();
    let alive = true;
    const sync = () => {
      windowHandle
        .isMaximized()
        .then((value) => {
          if (alive) setMaximized(value);
        })
        .catch(() => {});
    };
    sync();
    const unlisten = windowHandle.onResized(sync);
    return () => {
      alive = false;
      unlisten.then((fn) => fn());
    };
  }, []);

  const windowHandle = getCurrentWindow();
  const themeTip = useTooltip("切换主题");
  const toggleTheme = () => {
    void dispatch({
      type: "setTheme",
      theme: state.settings.theme === "dark" ? "light" : "dark",
    });
  };

  return (
    <div className="titlebar">
      <div className="titlebar-left" data-tauri-drag-region>
        <span className="brand-tile">
          <Icon name="git-fork" size={14} color="var(--cta-ink)" />
        </span>
        <span className="brand-title">GitHub Fork 同步</span>
        <span className="brand-token">{state.activeTokenName ?? "未选择 Token"}</span>
      </div>
      <div className="titlebar-center">
        <div className="drag-area" data-tauri-drag-region />
        {state.page === "repos" ? <SearchBox state={state} /> : null}
        <div className="drag-area" data-tauri-drag-region />
      </div>
      <div className="titlebar-right">
        <div className="caption-row">
          <button
            className="caption-btn"
            onClick={toggleTheme}
            aria-label="切换主题"
            {...themeTip}
            onMouseEnter={(event) => {
              themeTip.onMouseEnter(event);
              playIcon("theme-toggle");
            }}
          >
            <MovingIcon control="theme-toggle" icon="contrast" size={14} />
          </button>
          <button
            className="caption-btn"
            aria-label="最小化"
            onClick={() => {
              void windowHandle.minimize();
            }}
          >
            <Icon name="window-minimize" size={14} />
          </button>
          <button
            className="caption-btn"
            aria-label={maximized ? "还原" : "最大化"}
            onClick={() => {
              void windowHandle.toggleMaximize();
            }}
          >
            <Icon name={maximized ? "window-restore" : "window-maximize"} size={14} />
          </button>
          <button
            className="caption-btn close"
            aria-label="关闭"
            onClick={() => {
              void windowHandle.close();
            }}
          >
            <Icon name="window-close" size={14} />
          </button>
        </div>
        <div className="caption-fill" data-tauri-drag-region />
      </div>
    </div>
  );
}

function SearchBox({ state }: { state: AppState }) {
  const [focused, setFocused] = useState(false);
  const [wideEnough, setWideEnough] = useState(false);
  const wrapRef = useRef<HTMLDivElement>(null);
  const inputRef = useRef<HTMLInputElement>(null);
  const query = state.query;
  const filled = query.trim().length > 0;
  const hint = query.length === 0 && !focused && wideEnough;
  const scale = state.settings.fontScale;

  useEffect(() => {
    const element = wrapRef.current;
    if (!element) return;
    const update = () => {
      const placeholder = measureText("搜索仓库…", 13 * scale) + 34 + 12 + 2;
      const hintWidth = measureText("Ctrl+F", 11 * scale) + 10 + 2 + 8;
      setWideEnough(element.clientWidth >= placeholder + hintWidth);
    };
    update();
    const observer = new ResizeObserver(update);
    observer.observe(element);
    return () => observer.disconnect();
  }, [scale]);

  useEffect(() => {
    const focus = () => inputRef.current?.focus();
    window.addEventListener("gfs:focus-search", focus);
    return () => window.removeEventListener("gfs:focus-search", focus);
  }, []);

  const hintWidth =
    measureText("Ctrl+F", 11 * scale) + 10 + 2 + 8;

  return (
    <div className="search-box" ref={wrapRef}>
      <div
        className={`input-face${filled ? " filled" : ""}${focused ? " focused" : ""}`}
        style={{ width: "100%" }}
      >
        <span className="input-prefix">
          <Icon name="search" size={16} color={filled ? "var(--accent)" : "var(--ink-2)"} />
        </span>
        <input
          ref={inputRef}
          value={query}
          aria-label="搜索仓库…"
          onFocus={() => setFocused(true)}
          onBlur={() => setFocused(false)}
          onChange={(event) => {
            void dispatch({ type: "setQuery", query: event.target.value });
          }}
          style={{ paddingLeft: 9, paddingRight: 30 }}
        />
        {query.length > 0 ? (
          <span className="input-actions">
            <button
              className="input-action"
              aria-label="清除"
              onClick={() => {
                void dispatch({ type: "setQuery", query: "" });
                inputRef.current?.focus();
              }}
            >
              <Icon name="circle-x" size={14} />
            </button>
          </span>
        ) : null}
        {query.length === 0 ? (
          <span
            className="input-placeholder"
            style={{ left: 34, right: hint ? hintWidth : 12 }}
          >
            搜索仓库…
          </span>
        ) : null}
        {focused ? (
          <span className="input-edge" style={{ height: 2 }} />
        ) : filled ? (
          <span className="input-edge" style={{ height: 1 }} />
        ) : (
          <span className="input-edge control" />
        )}
      </div>
      {hint ? (
        <span className="ctrl-hint">
          <span>Ctrl+F</span>
        </span>
      ) : null}
    </div>
  );
}
