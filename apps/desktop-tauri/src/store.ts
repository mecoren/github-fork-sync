// 前端唯一的状态容器：保存 Rust 端下发的快照，并按增量 patch 合并。
// 所有派生数据（筛选/排序/文案/掩码/汇总）都由 Rust 计算，这里只做存储与
// 结构替换，保证与 GPUI 端行为一致。
import { useSyncExternalStore } from "react";
import { tokenForm } from "./formStore";
import type { CellView, Patch, Snapshot } from "./types";

export interface AppState extends Snapshot {
  rows: Map<number, CellView>;
  syncSet: Set<number>;
  rowVersion: number;
  selectionVersion: number;
  formSeq: number;
  scrollRequest: { index: number; seq: number } | null;
}

type Listener = () => void;

class Store {
  state: AppState | null = null;
  private listeners = new Set<Listener>();
  private buffered: Patch[] = [];
  private scrollSeq = 0;

  init(snapshot: Snapshot): void {
    this.state = {
      ...snapshot,
      rows: new Map(snapshot.cells.map((cell) => [cell.id, cell])),
      syncSet: new Set(snapshot.syncSelected),
      rowVersion: 0,
      selectionVersion: 0,
      formSeq: 0,
      scrollRequest: null,
    };
    tokenForm.applyScript(snapshot.form);
    const buffered = this.buffered;
    this.buffered = [];
    if (buffered.length > 0) {
      this.applyNow(buffered);
    }
    this.emit();
  }

  apply(patches: Patch[]): void {
    if (!this.state) {
      this.buffered.push(...patches);
      return;
    }
    this.applyNow(patches);
    this.emit();
  }

  private applyNow(patches: Patch[]): void {
    let next = this.state as AppState;
    for (const patch of patches) {
      if (patch.kind === "form") {
        tokenForm.applyScript(patch.form);
      }
      next = reduce(next, patch, () => {
        this.scrollSeq += 1;
        return this.scrollSeq;
      });
    }
    this.state = next;
  }

  subscribe = (listener: Listener): (() => void) => {
    this.listeners.add(listener);
    return () => {
      this.listeners.delete(listener);
    };
  };

  get = (): AppState => this.state as AppState;

  private emit(): void {
    for (const listener of this.listeners) listener();
  }
}

function reduce(state: AppState, patch: Patch, nextSeq: () => number): AppState {
  switch (patch.kind) {
    case "page":
      return { ...state, page: patch.page, tokenMenuOpen: patch.tokenMenuOpen };
    case "settings":
      return {
        ...state,
        settings: patch.settings,
        navExpanded: patch.navExpanded,
        statusbar: patch.statusbar,
      };
    case "vault":
      return {
        ...state,
        vault: patch.vault,
        activeTokenName: patch.vault.activeName,
        statusbar: patch.statusbar,
      };
    case "query":
      return { ...state, query: patch.query };
    case "selection": {
      const scrollRequest =
        patch.scrollTo === null
          ? state.scrollRequest
          : { index: patch.scrollTo, seq: nextSeq() };
      return {
        ...state,
        syncSelected: patch.syncSelected,
        syncSet: new Set(patch.syncSelected),
        detailId: patch.detailId,
        detail: patch.detail,
        metrics: patch.metrics,
        statusbar: patch.statusbar,
        selectionVersion: state.selectionVersion + 1,
        scrollRequest,
      };
    }
    case "rows": {
      const rows = new Map(state.rows);
      for (const cell of patch.rows.cells) {
        rows.set(cell.id, cell);
      }
      return {
        ...state,
        rows,
        view: patch.rows.view ?? state.view,
        counts: patch.rows.counts,
        metrics: patch.rows.metrics,
        statusbar: patch.rows.statusbar,
        flags: patch.rows.flags,
        detail: patch.detail,
        rowVersion: state.rowVersion + 1,
      };
    }
    case "progress":
      return {
        ...state,
        progress: patch.progress,
        statusbar: patch.statusbar,
        flags: patch.flags,
      };
    case "toast":
      return { ...state, toast: patch.toast };
    case "dialog":
      return { ...state, dialog: patch.dialog };
    case "menu":
      return { ...state, menu: patch.menu };
    case "tokenMenu":
      return { ...state, tokenMenuOpen: patch.open };
    case "tableLayout":
      return {
        ...state,
        columns: patch.columns,
        nameWidth: patch.nameWidth,
        segmentStyle: patch.segmentStyle,
        compactActions: patch.compactActions,
      };
    case "form": {
      // 切换 Token 显隐只会标记 Form 而没有表单脚本；此时保留已有表单值，
      // 仅同步编辑态，避免点“眼睛”后编辑卡片消失或输入被清空。
      const form = patch.form ?? (state.form ? { ...state.form, editing: patch.editing } : null);
      return { ...state, form, revealed: patch.revealed, formSeq: state.formSeq + 1 };
    }
    default:
      return state;
  }
}

export const store = new Store();

export function useApp(): AppState {
  return useSyncExternalStore(store.subscribe, store.get, store.get);
}
