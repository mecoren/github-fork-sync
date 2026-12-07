import Clipboard from '@react-native-clipboard/clipboard';
import type {
  EffectDto,
  InitPayload,
  MetaSnapshot,
  RowsSnapshot,
  RowDto,
} from '../src/bridge/dto';
import type { GfsCore } from '../src/bridge/core';
import { AppController } from '../src/state/controller';
import { useAppStore } from '../src/state/store';

const row: RowDto = {
  id: 1,
  fork: true,
  name: 'sample-repo-001',
  owner: 'octocat',
  description: 'demo',
  statusText: '已是最新',
  statusKind: 'latest',
  updated: '1 小时前',
  homepageLabel: null,
  homepageUrl: null,
};

function makeMeta(overrides: Partial<MetaSnapshot> = {}): MetaSnapshot {
  return {
    generation: 1,
    tableRevision: 7,
    page: 'repos',
    navExpanded: true,
    fixture: true,
    theme: 'dark',
    fontScale: 1,
    concurrency: 4,
    query: '',
    onlyForks: true,
    filter: 'all',
    sortKey: 'updated',
    sortDescending: true,
    loading: false,
    checking: false,
    syncing: false,
    progress: null,
    counts: { all: 1, behind: 0, ahead: 0, latest: 1, problem: 0 },
    repoCount: 1,
    forkCount: 1,
    selectedCount: 1,
    visibleSelected: 1,
    allVisibleSelected: true,
    selectedIds: [1],
    detailId: 1,
    detailsShown: true,
    detailsWidth: 348,
    tokens: [],
    activeTokenName: '演示 Token',
    editingToken: null,
    revealedToken: null,
    tokenMenuOpen: false,
    dialog: null,
    toast: null,
    menu: null,
    columns: [
      {
        key: 'name',
        label: '名称',
        description: '仓库名称',
        width: 280,
        hidden: false,
      },
    ],
    layout: {
      order: ['name'],
      hidden: [],
      autoWidth: true,
      fullWidth: false,
    },
    detail: null,
    syncSummary: { updated: 0, latest: 0, conflict: 0, failed: 0 },
    viewLen: 1,
    viewportWidth: 390,
    tableWidth: 390,
    ...overrides,
  };
}

function resetStore() {
  useAppStore.setState({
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
    scrollRequest: null,
    localSheetOpen: false,
  });
}

beforeEach(() => {
  resetStore();
  jest.clearAllMocks();
});

describe('snapshot store', () => {
  it('initializes rows, pages and selection from the bridge payload', () => {
    const payload: InitPayload = {
      meta: makeMeta(),
      rows: { tableRevision: 7, rows: [row] },
      version: '0.1.0',
      pages: [{ key: 'repos', label: '仓库', icon: 'git-fork.svg' }],
      effects: [],
    };
    useAppStore.getState().init(payload);
    const state = useAppStore.getState();
    expect(state.rows).toEqual([row]);
    expect(state.pages).toHaveLength(1);
    expect(state.selectedSet.has(1)).toBe(true);
  });

  it('keeps Set identity when selection did not change', () => {
    useAppStore.getState().init({
      meta: makeMeta(),
      rows: { tableRevision: 7, rows: [row] },
      version: '0.1.0',
      pages: [],
      effects: [],
    });
    const before = useAppStore.getState();
    useAppStore
      .getState()
      .applySnapshot(makeMeta({ generation: 2, selectedIds: [1] }));
    const after = useAppStore.getState();
    expect(after.selectedSet).toBe(before.selectedSet);
    expect(after.selectionVersion).toBe(before.selectionVersion);
    expect(after.columns).toBe(before.columns);
  });

  it('rebuilds selection and cached columns only when they change', () => {
    useAppStore.getState().init({
      meta: makeMeta(),
      rows: { tableRevision: 7, rows: [row] },
      version: '0.1.0',
      pages: [],
      effects: [],
    });
    useAppStore
      .getState()
      .applySnapshot(
        makeMeta({
          selectedIds: [1, 2],
          columns: [
            {
              key: 'name',
              label: '名称',
              description: '仓库名称',
              width: 280,
              hidden: true,
            },
          ],
        }),
      );
    const state = useAppStore.getState();
    expect(state.selectedSet.has(2)).toBe(true);
    expect(state.selectionVersion).toBeGreaterThan(0);
    expect(state.columns[0]?.hidden).toBe(true);
  });
});

class FakeCore implements GfsCore {
  nextMeta = makeMeta();
  nextRows: RowsSnapshot = { tableRevision: 7, rows: [row] };
  pendingEffects: EffectDto[] = [];
  pumpResult = false;
  calls: Array<[string, Record<string, unknown>?]> = [];
  rowsReads = 0;
  pumpReads = 0;

  create(): InitPayload {
    return {
      meta: this.nextMeta,
      rows: this.nextRows,
      version: '0.1.0',
      pages: [],
      effects: [],
    };
  }
  call<T>(method: string, args: Record<string, unknown> = {}): T {
    this.calls.push([method, args]);
    return undefined as T;
  }
  meta(): MetaSnapshot {
    return this.nextMeta;
  }
  rows(): RowsSnapshot {
    this.rowsReads += 1;
    return this.nextRows;
  }
  pump(): boolean {
    this.pumpReads += 1;
    return this.pumpResult;
  }
  effects(): EffectDto[] {
    const value = this.pendingEffects;
    this.pendingEffects = [];
    return value;
  }
  scrollTarget(): number {
    return -1;
  }
  destroy(): void {}
  launchOptions() {
    return { fixture: true, page: null, theme: null, scenario: null };
  }
  setSystemBars(): void {}
}

describe('AppController', () => {
  it('fetches rows only when tableRevision changes', () => {
    const core = new FakeCore();
    const controller = new AppController(core);
    controller.start(390);
    expect(core.rowsReads).toBe(0);

    controller.refresh();
    expect(core.rowsReads).toBe(0);

    core.nextMeta = makeMeta({ generation: 2, tableRevision: 8 });
    core.nextRows = { tableRevision: 8, rows: [row] };
    controller.refresh();
    expect(core.rowsReads).toBe(1);
    expect(useAppStore.getState().tableRevision).toBe(8);
    controller.dispose();
  });

  it('forwards commands and refreshes immediately', () => {
    const core = new FakeCore();
    const controller = new AppController(core);
    controller.start(390);
    controller.setFilter('behind');
    expect(core.calls.at(-1)).toEqual(['set_filter', { filter: 'behind' }]);
    controller.setSyncSelected(9, true);
    expect(core.calls.at(-1)).toEqual([
      'set_sync_selected',
      { id: 9, checked: true },
    ]);
    controller.dispose();
  });

  it('runs copy effects synchronously', () => {
    const core = new FakeCore();
    const controller = new AppController(core);
    controller.start(390);
    core.pendingEffects = [{ kind: 'copy_text', text: 'hello' }];
    controller.refresh();
    expect(Clipboard.setString).toHaveBeenCalledWith('hello');
    controller.dispose();
  });
});
