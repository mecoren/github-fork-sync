import { Icon } from "../icons";
import { dispatch } from "../ipc";
import { playIcon } from "../motion/iconMotion";
import type { AppState } from "../store";
import { MovingIcon, useTooltip } from "./primitives";

const PAGES = [
  { page: "repos", label: "仓库", icon: "git-fork" },
  { page: "tokens", label: "令牌", icon: "key-round" },
  { page: "settings", label: "设置", icon: "settings" },
] as const;

export function Nav({ state }: { state: AppState }) {
  const expanded = state.navExpanded;
  const width = expanded ? 184 : 48;
  const selected = PAGES.findIndex((page) => page.page === state.page);
  return (
    <nav className={`nav${expanded ? "" : " collapsed"}`} style={{ width }}>
      <NavToggle expanded={expanded} />
      {expanded ? <div className="nav-label">PAGES</div> : null}
      <div className="nav-list">
        {PAGES.map((page) => (
          <NavItem key={page.page} item={page} state={state} expanded={expanded} />
        ))}
        <div
          className="nav-indicator"
          style={{ top: Math.max(0, selected) * 40 + 10 }}
        />
      </div>
      <div className="spacer" />
      <TokenFooter state={state} expanded={expanded} />
    </nav>
  );
}

function NavToggle({ expanded }: { expanded: boolean }) {
  const tip = useTooltip(expanded ? "收起导航" : "展开导航");
  return (
    <div
      className="nav-item"
      style={expanded ? undefined : { justifyContent: "center", padding: 0 }}
      onClick={() => {
        void dispatch({ type: "toggleNav" });
      }}
      {...tip}
      onMouseEnter={(event) => {
        tip.onMouseEnter(event);
        playIcon("nav-toggle");
      }}
    >
      <MovingIcon control="nav-toggle" icon="menu" size={14} />
    </div>
  );
}

function NavItem({
  item,
  state,
  expanded,
}: {
  item: (typeof PAGES)[number];
  state: AppState;
  expanded: boolean;
}) {
  const selected = state.page === item.page;
  const control = `nav-${item.label}`;
  return (
    <div
      className={`nav-item${selected ? " selected" : ""}`}
      style={expanded ? undefined : { justifyContent: "center", padding: 0 }}
      onClick={() => {
        void dispatch({ type: "setPage", page: item.page });
      }}
      onMouseEnter={() => playIcon(control)}
    >
      <MovingIcon control={control} icon={item.icon} size={14} />
      {expanded ? <span className="nav-item-label">{item.label}</span> : null}
    </div>
  );
}

function TokenFooter({ state, expanded }: { state: AppState; expanded: boolean }) {
  const empty = state.vault.tokens.length === 0;
  return (
    <div
      className="nav-footer"
      style={expanded ? undefined : { justifyContent: "center", padding: 0 }}
      onClick={() => {
        if (empty) {
          void dispatch({ type: "setPage", page: "tokens" });
        } else {
          void dispatch({ type: "toggleTokenMenu" });
        }
      }}
    >
      <span
        className={`token-tile ${state.activeTokenName ? "tile-indigo" : "tile-slate"}`}
      >
        <Icon name="key-round" size={11} />
      </span>
      {expanded ? (
        <span className="nav-footer-name">{state.activeTokenName ?? "未选择 Token"}</span>
      ) : null}
      {expanded && !empty ? (
        <span className="nav-chevron">
          <Icon name="chevron-down" size={12} />
        </span>
      ) : null}
    </div>
  );
}
