export type Page = "repos" | "tokens" | "settings";
export type ThemePref = "system" | "light" | "dark";
export type StatusFilter = "all" | "behind" | "ahead" | "latest" | "problem";
export type StatusKind =
  | "unknown"
  | "checking"
  | "behind"
  | "ahead"
  | "latest"
  | "synced"
  | "problem";
export type SortKey = "name" | "status" | "updated" | "description" | "homepage";

export interface CellView {
  id: number;
  rowId: string;
  checkboxId: string;
  homepageId: string | null;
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

export interface ColumnView {
  key: string;
  label: string;
  description: string;
  summary: string | null;
  width: number;
  min: number;
  max: number;
  sortKey: SortKey | null;
  right: boolean;
}

export interface SettingsView {
  theme: ThemePref;
  fontScale: number;
  concurrency: number;
  detailsShown: boolean;
  detailsWidth: number;
  detailsMinWidth: number;
  detailsMaxWidth: number;
}

export interface TokenView {
  id: string;
  name: string;
  masked: string;
}

export interface VaultView {
  activeId: string | null;
  activeName: string | null;
  tokens: TokenView[];
}

export interface ToastView {
  id: number;
  kind: "info" | "success" | "error";
  text: string;
}

export interface DialogView {
  title: string;
  body: string;
  confirmLabel: string;
  danger: boolean;
  icon: "warning" | "fork";
}

export interface MenuItemView {
  label: string;
  icon: string | null;
  checked: boolean;
  disabled: boolean;
  separator: boolean;
  hint: string | null;
  children: MenuItemView[];
}

export interface MenuView {
  items: MenuItemView[];
  position: [number, number];
  openSub: number | null;
}

export interface ProgressView {
  phase: "check" | "sync";
  done: number;
  total: number;
  text: string;
  share: number;
  label: string;
}

export interface CountsView {
  all: number;
  behind: number;
  ahead: number;
  latest: number;
  problem: number;
}

export interface MetricsView {
  repos: number;
  forks: number;
  behind: number;
  selected: number;
}

export interface StatusbarView {
  token: string | null;
  repos: number;
  forks: number;
  phase: "check" | "sync" | null;
  progressText: string | null;
  progressShare: number;
  selected: number;
  concurrency: number;
}

export interface FlagsView {
  loading: boolean;
  checking: boolean;
  syncing: boolean;
  onlyForks: boolean;
  filter: StatusFilter;
  sortKey: SortKey;
  sortDescending: boolean;
}

export interface RowsView {
  view: number[] | null;
  cells: CellView[];
  counts: CountsView;
  metrics: MetricsView;
  statusbar: StatusbarView;
  flags: FlagsView;
}

export interface FormView {
  clear: boolean;
  name: string | null;
  value: string | null;
  editing: boolean;
}

export interface RevealedView {
  id: string;
  value: string;
}

export interface DetailView {
  id: number;
  fullName: string;
  owner: string;
  name: string;
  fork: boolean;
  private: boolean;
  description: string;
  homepage: string | null;
  homepageLabel: string | null;
  defaultBranch: string;
  parentFullName: string | null;
  parentDefaultBranch: string | null;
  htmlUrl: string;
  upstreamUrl: string | null;
  language: string | null;
  stars: number;
  latestCommit: string;
  statusKind: StatusKind;
  statusText: string;
  statusDetail: string | null;
}

export interface Snapshot {
  page: Page;
  navExpanded: boolean;
  settings: SettingsView;
  vault: VaultView;
  query: string;
  flags: FlagsView;
  counts: CountsView;
  metrics: MetricsView;
  statusbar: StatusbarView;
  progress: ProgressView | null;
  cells: CellView[];
  view: number[];
  columns: ColumnView[];
  nameWidth: number;
  segmentStyle: "full" | "withoutCounts" | "icons";
  compactActions: boolean;
  syncSelected: number[];
  detailId: number | null;
  detail: DetailView | null;
  toast: ToastView | null;
  dialog: DialogView | null;
  menu: MenuView | null;
  tokenMenuOpen: boolean;
  form: FormView | null;
  revealed: RevealedView | null;
  activeTokenName: string | null;
  fixture: boolean;
  mica: boolean;
  themeOverride: ThemePref | null;
  version: string;
}

export type Patch =
  | { kind: "page"; page: Page; tokenMenuOpen: boolean }
  | {
      kind: "settings";
      settings: SettingsView;
      navExpanded: boolean;
      statusbar: StatusbarView;
    }
  | { kind: "vault"; vault: VaultView; statusbar: StatusbarView }
  | { kind: "query"; query: string }
  | {
      kind: "selection";
      syncSelected: number[];
      detailId: number | null;
      detail: DetailView | null;
      scrollTo: number | null;
      metrics: MetricsView;
      statusbar: StatusbarView;
    }
  | { kind: "rows"; rows: RowsView; detail: DetailView | null }
  | {
      kind: "progress";
      progress: ProgressView | null;
      statusbar: StatusbarView;
      flags: FlagsView;
    }
  | { kind: "toast"; toast: ToastView | null }
  | { kind: "dialog"; dialog: DialogView | null }
  | { kind: "menu"; menu: MenuView | null }
  | { kind: "tokenMenu"; open: boolean }
  | {
      kind: "tableLayout";
      columns: ColumnView[];
      nameWidth: number;
      segmentStyle: "full" | "withoutCounts" | "icons";
      compactActions: boolean;
    }
  | {
      kind: "form";
      form: FormView | null;
      revealed: RevealedView | null;
      editing: boolean;
    };

export interface EffectEvent {
  type: "focusSearch" | "fitColumn";
  key?: string;
}

export interface WidthEntry {
  key: string;
  width: number;
}

export type Command =
  | { type: "setPage"; page: Page }
  | { type: "toggleNav" }
  | { type: "setQuery"; query: string }
  | { type: "clearSearch" }
  | { type: "setOnlyForks"; onlyForks: boolean }
  | { type: "setFilter"; filter: StatusFilter }
  | { type: "setSort"; key: SortKey; descending: boolean }
  | { type: "selectDetail"; id: number }
  | { type: "showDetail"; id: number }
  | { type: "moveDetail"; delta: number }
  | { type: "selectDetailEdge"; last: boolean }
  | { type: "toggleDetailSync" }
  | { type: "setSyncSelected"; id: number; checked: boolean }
  | { type: "selectAllVisible"; checked: boolean }
  | { type: "checkAll" }
  | { type: "checkOne"; id: number }
  | { type: "syncOne"; id: number }
  | { type: "requestSync" }
  | { type: "confirmSync" }
  | { type: "loadRepos" }
  | { type: "confirmDialog" }
  | { type: "closeDialog" }
  | { type: "saveToken"; name: string; value: string }
  | { type: "editToken"; id: string }
  | { type: "cancelEditToken" }
  | { type: "activateToken"; id: string }
  | { type: "deleteToken"; id: string }
  | { type: "openDeleteToken"; id: string }
  | { type: "toggleTokenMenu" }
  | { type: "closeTokenMenu" }
  | { type: "toggleRevealedToken"; id: string }
  | { type: "setTheme"; theme: ThemePref }
  | { type: "setFontScale"; scale: number }
  | { type: "setConcurrency"; amount: number }
  | { type: "toggleDetails" }
  | { type: "beginDetailsDrag"; x: number }
  | { type: "dragDetails"; x: number }
  | { type: "endDetailsDrag" }
  | { type: "resetDetailsWidth" }
  | { type: "toggleRepoColumn"; key: string }
  | { type: "setRepoAutoWidth"; value: boolean }
  | { type: "toggleRepoFullWidth" }
  | { type: "resetRepoColumns" }
  | { type: "setColumnWidths"; widths: WidthEntry[] }
  | { type: "setColumnOrder"; visible: string[] }
  | { type: "openHeaderMenu"; key: string; x: number; y: number }
  | { type: "openRowMenu"; rowIx: number; column: string | null; x: number; y: number }
  | { type: "closeTableMenu" }
  | { type: "menuHover"; index: number; sub: boolean }
  | { type: "menuClick"; index: number; sub: boolean }
  | { type: "copyDetail"; details: boolean }
  | { type: "openUrl"; url: string }
  | { type: "clearToast"; id: number }
  | { type: "viewportChanged"; width: number };
