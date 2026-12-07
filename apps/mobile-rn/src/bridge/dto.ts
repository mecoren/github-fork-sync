export type Page = 'repos' | 'tokens' | 'settings';
export type ThemePref = 'system' | 'light' | 'dark';
export type StatusFilter = 'all' | 'behind' | 'ahead' | 'latest' | 'problem';
export type StatusKind =
  | 'unknown'
  | 'checking'
  | 'behind'
  | 'ahead'
  | 'latest'
  | 'synced'
  | 'problem';
export type SortKey = 'name' | 'status' | 'updated' | 'description' | 'homepage';
export type ToastKind = 'info' | 'success' | 'error';

export interface ProgressDto {
  phase: 'check' | 'sync';
  done: number;
  total: number;
}

export interface CountsDto {
  all: number;
  behind: number;
  ahead: number;
  latest: number;
  problem: number;
}

export interface SyncSummaryDto {
  updated: number;
  latest: number;
  conflict: number;
  failed: number;
}

export interface TokenDto {
  id: string;
  name: string;
  masked: string;
  active: boolean;
  revealed: boolean;
  value: string | null;
}

export interface TokenEditDto {
  id: string;
  name: string;
  value: string;
}

export interface ColumnDto {
  key: string;
  label: string;
  description: string;
  width: number;
  hidden: boolean;
}

export interface LayoutDto {
  order: string[];
  hidden: string[];
  autoWidth: boolean;
  fullWidth: boolean;
}

export interface DetailDto {
  id: number;
  fullName: string;
  fork: boolean;
  description: string;
  htmlUrl: string;
  upstreamName: string | null;
  upstreamUrl: string | null;
  homepage: string | null;
  homepageLabel: string | null;
  defaultBranch: string;
  private: boolean;
  language: string | null;
  stars: number;
  latestCommit: string | null;
  statusKind: StatusKind;
  statusText: string;
  statusDetail: string | null;
  busyCheck: boolean;
  busySync: boolean;
}

export interface DialogDto {
  kind: 'sync' | 'delete_token';
  count: number;
  tokenName: string | null;
  tokenId: string | null;
}

export interface ToastDto {
  id: number;
  kind: ToastKind;
  text: string;
  remainingMs: number;
}

export interface MenuItemDto {
  label: string;
  icon: string | null;
  checked: boolean;
  disabled: boolean;
  separator: boolean;
  hint: string | null;
  hasChildren: boolean;
}

export interface MenuDto {
  heading: string;
  items: MenuItemDto[];
  openSub: number | null;
  subItems: MenuItemDto[];
  x: number;
  y: number;
}

export interface RowDto {
  id: number;
  fork: boolean;
  name: string;
  owner: string;
  description: string | null;
  statusText: string;
  statusKind: StatusKind;
  updated: string;
  homepageLabel: string | null;
  homepageUrl: string | null;
}

export interface MetaSnapshot {
  generation: number;
  tableRevision: number;
  page: Page;
  navExpanded: boolean;
  fixture: boolean;
  theme: ThemePref;
  fontScale: number;
  concurrency: number;
  query: string;
  onlyForks: boolean;
  filter: StatusFilter;
  sortKey: SortKey;
  sortDescending: boolean;
  loading: boolean;
  checking: boolean;
  syncing: boolean;
  progress: ProgressDto | null;
  counts: CountsDto;
  repoCount: number;
  forkCount: number;
  selectedCount: number;
  visibleSelected: number;
  allVisibleSelected: boolean;
  selectedIds: number[];
  detailId: number | null;
  detailsShown: boolean;
  detailsWidth: number;
  tokens: TokenDto[];
  activeTokenName: string | null;
  editingToken: string | null;
  revealedToken: string | null;
  tokenMenuOpen: boolean;
  dialog: DialogDto | null;
  toast: ToastDto | null;
  menu: MenuDto | null;
  columns: ColumnDto[];
  layout: LayoutDto;
  detail: DetailDto | null;
  syncSummary: SyncSummaryDto;
  viewLen: number;
  viewportWidth: number;
  tableWidth: number;
}

export interface RowsSnapshot {
  tableRevision: number;
  rows: RowDto[];
}

export interface EffectDto {
  kind: 'open_url' | 'copy_text' | 'focus_search' | 'fit_column';
  text: string;
}

export interface PageDto {
  key: Page;
  label: string;
  icon: string;
}

export interface InitPayload {
  meta: MetaSnapshot;
  rows: RowsSnapshot;
  version: string;
  pages: PageDto[];
  effects: EffectDto[];
}

export interface LaunchOptions {
  fixture: boolean;
  page: Page | null;
  theme: ThemePref | null;
  scenario: string | null;
}

export interface Envelope<T> {
  ok: boolean;
  data?: T;
  error?: string;
}
