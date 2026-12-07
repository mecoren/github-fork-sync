import type {
  InitPayload,
  LaunchOptions,
  MetaSnapshot,
  SortKey,
  StatusFilter,
  ThemePref,
  TokenEditDto,
} from '../bridge/dto';
import { type GfsCore, nativeCore } from '../bridge/core';
import { runEffects } from '../platform/effects';
import { EVENT_PUMP_INTERVAL } from '../theme/motion';
import { useAppStore } from './store';

type Timeout = ReturnType<typeof setTimeout>;

/**
 * Rust AppState 的 JS 控制器。
 *
 * 所有命令直通 Rust；快照按代际拆分：meta 每次刷新，rows 只在
 * tableRevision 变化时拉取。busy 时 16ms pump，空闲停止。
 */
export class AppController {
  private readonly core: GfsCore;
  private lastTableRevision = -1;
  private pumpTimer: Timeout | null = null;
  private toastTimer: Timeout | null = null;
  private toastId: number | null = null;
  private disposed = false;

  launch: LaunchOptions = {
    fixture: false,
    page: null,
    theme: null,
    scenario: null,
  };

  constructor(core: GfsCore = nativeCore) {
    this.core = core;
  }

  start(viewportWidth: number): InitPayload {
    const payload = this.core.create(viewportWidth);
    this.lastTableRevision = payload.rows.tableRevision;
    useAppStore.getState().init(payload);
    this.launch = this.core.launchOptions();
    void runEffects(payload.effects, () =>
      useAppStore.getState().requestFocusSearch(),
    );
    this.schedulePump();
    this.scheduleToast();
    return payload;
  }

  refresh(): void {
    if (this.disposed) {
      return;
    }
    try {
      const meta = this.core.meta();
      const rowsDirty = meta.tableRevision !== this.lastTableRevision;
      const rows = rowsDirty ? this.core.rows() : undefined;
      if (rows) {
        this.lastTableRevision = rows.tableRevision;
      }
      useAppStore
        .getState()
        .applySnapshot(meta, rows?.rows, rows?.tableRevision);
      const effects = this.core.effects();
      if (effects.length > 0) {
        void runEffects(effects, () =>
          useAppStore.getState().requestFocusSearch(),
        );
      }
      this.schedulePump();
      this.scheduleToast();
      const target = this.core.scrollTarget();
      if (target >= 0) {
        useAppStore.getState().requestScroll(target);
      }
    } catch (error) {
      console.error('gfs refresh failed', error);
    }
  }

  /** 同步命令后立即刷新，保持点击顺序与 GPUI 一致。 */
  private dispatch<T>(method: string, args: Record<string, unknown> = {}): T {
    const value = this.core.call<T>(method, args);
    this.refresh();
    return value;
  }

  private schedulePump(): void {
    if (this.disposed) {
      return;
    }
    const meta = useAppStore.getState().meta;
    const busy = Boolean(meta && (meta.loading || meta.checking || meta.syncing));
    if (!busy) {
      if (this.pumpTimer !== null) {
        clearTimeout(this.pumpTimer);
        this.pumpTimer = null;
      }
      return;
    }
    if (this.pumpTimer === null) {
      this.pumpTimer = setTimeout(this.tick, EVENT_PUMP_INTERVAL);
    }
  }

  private tick = (): void => {
    this.pumpTimer = null;
    if (this.disposed) {
      return;
    }
    let changed = false;
    try {
      changed = this.core.pump();
    } catch (error) {
      console.error('gfs pump failed', error);
    }
    if (changed) {
      this.refresh();
    } else {
      this.schedulePump();
    }
  };

  private scheduleToast(): void {
    const toast = useAppStore.getState().meta?.toast ?? null;
    if (toast?.id === this.toastId) {
      return;
    }
    this.toastId = toast?.id ?? null;
    if (this.toastTimer !== null) {
      clearTimeout(this.toastTimer);
      this.toastTimer = null;
    }
    if (toast === null) {
      return;
    }
    this.toastTimer = setTimeout(() => {
      this.toastTimer = null;
      try {
        this.core.pump();
      } catch {
        // 由 refresh 展示最终快照。
      }
      this.refresh();
    }, toast.remainingMs);
  }

  syncViewport(width: number): void {
    const meta = useAppStore.getState().meta;
    if (meta && Math.abs(meta.viewportWidth - width) <= 1) {
      return;
    }
    this.core.call('set_viewport_width', { width });
  }

  dispose(): void {
    if (this.disposed) {
      return;
    }
    this.disposed = true;
    if (this.pumpTimer !== null) {
      clearTimeout(this.pumpTimer);
      this.pumpTimer = null;
    }
    if (this.toastTimer !== null) {
      clearTimeout(this.toastTimer);
      this.toastTimer = null;
    }
    this.core.destroy();
  }

  // ---- 页面 / 外观 ----

  setPage(page: string): void {
    this.dispatch('set_page', { page });
  }

  setTheme(theme: ThemePref): void {
    this.dispatch('set_theme', { theme });
  }

  setFontScale(scale: number): void {
    this.dispatch('set_font_scale', { scale });
  }

  setConcurrency(amount: number): void {
    this.dispatch('set_concurrency', { amount });
  }

  // ---- 仓库页 ----

  queryChanged(query: string): void {
    this.dispatch('query_changed', { query });
  }

  clearSearch(): void {
    this.dispatch('clear_search');
  }

  setOnlyForks(onlyForks: boolean): void {
    this.dispatch('set_only_forks', { only_forks: onlyForks });
  }

  setFilter(filter: StatusFilter): void {
    this.dispatch('set_filter', { filter });
  }

  setSort(key: SortKey, descending: boolean): void {
    this.dispatch('set_sort', { key, descending });
  }

  loadRepos(): void {
    this.dispatch('load_repos');
  }

  checkStatus(): void {
    this.dispatch('check_status');
  }

  checkSingle(id: number): void {
    this.dispatch('check_single', { id });
  }

  requestSync(): void {
    this.dispatch('request_sync');
  }

  syncSingle(id: number): void {
    this.dispatch('sync_single', { id });
  }

  setSyncSelected(id: number, checked: boolean): void {
    this.dispatch('set_sync_selected', { id, checked });
  }

  selectAllVisible(checked: boolean): void {
    this.dispatch('select_all_visible', { checked });
  }

  selectDetail(id: number): void {
    this.dispatch('select_detail', { id });
  }

  showDetail(id: number): void {
    this.dispatch('show_detail', { id });
  }

  toggleDetails(): void {
    this.dispatch('toggle_details');
  }

  copyDetail(details: boolean): void {
    this.dispatch('copy_detail', { details });
  }

  // ---- 字段与排序 ----

  toggleRepoColumn(key: string): void {
    this.dispatch('toggle_repo_column', { key });
  }

  setRepoAutoWidth(value: boolean): void {
    this.dispatch('set_repo_auto_width', { value });
  }

  toggleRepoFullWidth(): void {
    this.dispatch('toggle_repo_full_width');
  }

  resetRepoColumns(): void {
    this.dispatch('reset_repo_columns');
  }

  moveColumn(from: number, to: number): void {
    this.dispatch('move_column', { from, to });
  }

  // ---- 菜单 ----

  openRepoHeaderMenu(key: string, x = 0, y = 0): void {
    this.dispatch('open_repo_header_menu', { key, x, y });
  }

  openRepoRowMenu(
    rowIndex: number,
    column: string | null = null,
    x = 0,
    y = 0,
  ): void {
    this.dispatch('open_repo_row_menu', { row_index: rowIndex, column, x, y });
  }

  menuClick(index: number, sub: boolean): void {
    this.dispatch('menu_click', { index, sub });
  }

  menuBack(): void {
    this.dispatch('menu_back');
  }

  closeTableMenu(): void {
    this.dispatch('close_table_menu');
  }

  // ---- Token ----

  saveToken(name: string, value: string): boolean {
    return this.dispatch<boolean>('save_token', { name, value });
  }

  editToken(id: string): TokenEditDto | null {
    return this.dispatch<TokenEditDto | null>('edit_token', { id });
  }

  cancelEditToken(): void {
    this.dispatch('cancel_edit_token');
  }

  toggleRevealToken(id: string): void {
    this.dispatch('toggle_reveal_token', { id });
  }

  activateToken(id: string): void {
    this.dispatch('activate_token', { id });
  }

  toggleTokenMenu(): void {
    this.dispatch('toggle_token_menu');
  }

  closeTokenMenu(): void {
    this.dispatch('close_token_menu');
  }

  openDeleteToken(id: string): void {
    this.dispatch('open_delete_token', { id });
  }

  deleteToken(id: string): void {
    this.dispatch('delete_token', { id });
  }

  // ---- 对话框 ----

  confirmDialog(): void {
    this.dispatch('confirm_dialog');
  }

  closeDialog(): void {
    this.dispatch('close_dialog');
  }

  /** 供开发/截图场景使用；正式 UI 不调用。 */
  metaSnapshot(): MetaSnapshot | null {
    return useAppStore.getState().meta;
  }
}
