// Token 表单的跨页面状态：GPUI 端的输入框实例挂在应用上，切换页面不会丢失
// 未保存的输入；React 页面会卸载，因此把表单值放在模块级 store 里。
import { useSyncExternalStore } from "react";
import type { FormView } from "./types";

export interface TokenFormState {
  name: string;
  value: string;
  masked: boolean;
}

let state: TokenFormState = { name: "", value: "", masked: true };
const listeners = new Set<() => void>();

function emit(): void {
  for (const listener of listeners) listener();
}

export const tokenForm = {
  get: (): TokenFormState => state,
  subscribe(listener: () => void): () => void {
    listeners.add(listener);
    return () => {
      listeners.delete(listener);
    };
  },
  set(partial: Partial<TokenFormState>): void {
    state = { ...state, ...partial };
    emit();
  },
  applyScript(script: FormView | null): void {
    if (!script) return;
    if (script.clear) {
      state = { ...state, name: "", value: "" };
    } else {
      state = {
        ...state,
        name: script.name ?? state.name,
        value: script.value ?? state.value,
      };
    }
    emit();
  },
};

export function useTokenForm(): TokenFormState {
  return useSyncExternalStore(tokenForm.subscribe, tokenForm.get, tokenForm.get);
}
