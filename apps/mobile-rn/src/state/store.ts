import { create } from 'zustand';
import type {
  ColumnDto,
  DetailDto,
  InitPayload,
  LayoutDto,
  MetaSnapshot,
  PageDto,
  RowDto,
  TokenDto,
} from '../bridge/dto';

function sameIds(left: number[] | undefined, right: number[]): boolean {
  if (!left || left.length !== right.length) {
    return false;
  }
  for (let index = 0; index < left.length; index += 1) {
    if (left[index] !== right[index]) {
      return false;
    }
  }
  return true;
}

export interface ScrollRequest {
  index: number;
  seq: number;
}

function sameJson(left: unknown, right: unknown): boolean {
  return JSON.stringify(left) === JSON.stringify(right);
}

export interface AppStoreState {
  meta: MetaSnapshot | null;
  pages: PageDto[];
  version: string;
  columns: ColumnDto[];
  layout: LayoutDto | null;
  tokens: TokenDto[];
  detail: DetailDto | null;
  rows: RowDto[];
  tableRevision: number;
  selectedSet: Set<number>;
  selectionVersion: number;
  focusSearch: number;
  localSheetOpen: boolean;
  scrollRequest: ScrollRequest | null;
  init(payload: InitPayload): void;
  applySnapshot(meta: MetaSnapshot, rows?: RowDto[], revision?: number): void;
  requestFocusSearch(): void;
  setLocalSheetOpen(open: boolean): void;
  requestScroll(index: number): void;
}

let scrollSeq = 0;

export const useAppStore = create<AppStoreState>((set, get) => ({
  meta: null,
  pages: [],
  version: '0.1.0',
  columns: [],
  layout: null,
  tokens: [],
  detail: null,
  rows: [],
  tableRevision: -1,
  selectedSet: new Set(),
  selectionVersion: 0,
  focusSearch: 0,
  localSheetOpen: false,
  scrollRequest: null,

  init(payload: InitPayload) {
    set({
      meta: payload.meta,
      pages: payload.pages,
      version: payload.version,
      columns: payload.meta.columns,
      layout: payload.meta.layout,
      tokens: payload.meta.tokens,
      detail: payload.meta.detail,
      rows: payload.rows.rows,
      tableRevision: payload.rows.tableRevision,
      selectedSet: new Set(payload.meta.selectedIds),
      selectionVersion: get().selectionVersion + 1,
    });
  },

  applySnapshot(meta, rows, revision) {
    const previous = get();
    const selectionChanged = !sameIds(
      previous.meta?.selectedIds,
      meta.selectedIds,
    );
    const columnsChanged = !sameJson(previous.columns, meta.columns);
    const layoutChanged = !sameJson(previous.layout, meta.layout);
    const tokensChanged = !sameJson(previous.tokens, meta.tokens);
    const detailChanged = !sameJson(previous.detail, meta.detail);
    set(state => ({
      meta,
      rows: rows ?? state.rows,
      tableRevision: revision ?? state.tableRevision,
      selectedSet: selectionChanged
        ? new Set(meta.selectedIds)
        : state.selectedSet,
      selectionVersion: selectionChanged
        ? state.selectionVersion + 1
        : state.selectionVersion,
      columns: columnsChanged ? meta.columns : state.columns,
      layout: layoutChanged ? meta.layout : state.layout,
      tokens: tokensChanged ? meta.tokens : state.tokens,
      detail: detailChanged ? meta.detail : state.detail,
    }));
  },

  requestFocusSearch() {
    set(state => ({ focusSearch: state.focusSearch + 1 }));
  },

  setLocalSheetOpen(open: boolean) {
    set({ localSheetOpen: open });
  },

  requestScroll(index: number) {
    scrollSeq += 1;
    set({ scrollRequest: { index, seq: scrollSeq } });
  },
}));

export const selectMeta = (state: AppStoreState): MetaSnapshot | null =>
  state.meta;
export const selectRows = (state: AppStoreState): RowDto[] => state.rows;
export const selectSelectedSet = (state: AppStoreState): Set<number> =>
  state.selectedSet;
