import { useEffect } from "react";

import { dispatch } from "./ipc";
import { store } from "./store";

/** 全局键盘：逐条对应 GPUI 端 `ForkSyncApp::handle_key` 的分支与优先级。 */
export function useGlobalKeyboard(): void {
  useEffect(() => {
    const handler = (event: KeyboardEvent) => {
      const key = event.key.toLowerCase();
      const control = event.ctrlKey || event.metaKey;
      const shift = event.shiftKey;
      const alt = event.altKey;
      const target = document.activeElement as HTMLElement | null;
      const typing =
        target !== null &&
        (target.tagName === "INPUT" ||
          target.tagName === "TEXTAREA" ||
          target.isContentEditable);
      const state = store.get();
      const stop = () => {
        event.preventDefault();
        event.stopPropagation();
      };
      const focusSearch = () => {
        window.dispatchEvent(new CustomEvent("gfs:focus-search"));
      };

      if (event.key === "Escape") {
        if (state.tokenMenuOpen) {
          void dispatch({ type: "closeTokenMenu" });
          stop();
          return;
        }
        if (state.menu) {
          void dispatch({ type: "closeTableMenu" });
          stop();
          return;
        }
        if (state.dialog) {
          void dispatch({ type: "closeDialog" });
          stop();
          return;
        }
        if (state.query.length > 0) {
          void dispatch({ type: "clearSearch" });
        }
        stop();
        return;
      }
      if (control && key === "f") {
        focusSearch();
        stop();
        return;
      }
      if (control && key === "b") {
        void dispatch({ type: "toggleNav" });
        stop();
        return;
      }
      if (control && (key === "1" || key === "2" || key === "3")) {
        void dispatch({
          type: "setPage",
          page: key === "1" ? "repos" : key === "2" ? "tokens" : "settings",
        });
        stop();
        return;
      }
      if (control && key === "a") {
        if (!typing) {
          void dispatch({ type: "selectAllVisible", checked: true });
          stop();
        }
        return;
      }
      if (control && key === "c") {
        if (!typing) {
          void dispatch({ type: "copyDetail", details: shift });
          stop();
        }
        return;
      }
      if (key === "/" && !control && !alt && !typing) {
        focusSearch();
        stop();
        return;
      }
      if (event.code === "Space" && !typing) {
        void dispatch({ type: "toggleDetailSync" });
        stop();
        return;
      }
      if (!typing && state.page === "repos" && !state.dialog && !control && !alt) {
        switch (key) {
          case "arrowup":
            void dispatch({ type: "moveDetail", delta: -1 });
            stop();
            return;
          case "arrowdown":
            void dispatch({ type: "moveDetail", delta: 1 });
            stop();
            return;
          case "home":
            void dispatch({ type: "selectDetailEdge", last: false });
            stop();
            return;
          case "end":
            void dispatch({ type: "selectDetailEdge", last: true });
            stop();
            return;
          case "pageup":
            void dispatch({ type: "moveDetail", delta: -10 });
            stop();
            return;
          case "pagedown":
            void dispatch({ type: "moveDetail", delta: 10 });
            stop();
            return;
          default:
            break;
        }
      }
    };
    window.addEventListener("keydown", handler);
    return () => window.removeEventListener("keydown", handler);
  }, []);
}
