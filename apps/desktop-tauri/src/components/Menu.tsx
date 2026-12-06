import { Icon } from "../icons";
import { dispatch } from "../ipc";
import type { AppState } from "../store";
import type { MenuItemView, MenuView } from "../types";

export function TableMenu({ state }: { state: AppState }) {
  const menu = state.menu;
  if (!menu) return null;
  return <MenuLayer menu={menu} />;
}

function MenuLayer({ menu }: { menu: MenuView }) {
  const width = 250;
  const height = menuHeight(menu.items);
  const x = Math.min(
    Math.max(menu.position[0], 4),
    Math.max(4, window.innerWidth - width - 4),
  );
  const y = Math.min(
    Math.max(menu.position[1], 4),
    Math.max(4, window.innerHeight - height - 4),
  );
  const submenu =
    menu.openSub !== null ? menu.items[menu.openSub] : undefined;
  let subX = 0;
  let subY = 0;
  if (submenu && submenu.children.length > 0) {
    subX =
      x + width + 4 + width <= window.innerWidth
        ? x + width + 4
        : Math.max(4, x - width - 4);
    subY = Math.min(
      y + itemTop(menu.items, menu.openSub as number),
      Math.max(4, window.innerHeight - menuHeight(submenu.children) - 4),
    );
  }
  return (
    <div
      className="menu-layer"
      onMouseDown={(event) => {
        event.stopPropagation();
        void dispatch({ type: "closeTableMenu" });
      }}
      onContextMenu={(event) => {
        event.preventDefault();
        event.stopPropagation();
        void dispatch({ type: "closeTableMenu" });
      }}
    >
      <MenuPanel
        items={menu.items}
        x={x}
        y={y}
        sub={false}
        menu={menu}
      />
      {submenu && submenu.children.length > 0 ? (
        <MenuPanel
          items={submenu.children}
          x={subX}
          y={subY}
          sub
          menu={menu}
        />
      ) : null}
    </div>
  );
}

function MenuPanel({
  items,
  x,
  y,
  sub,
  menu,
}: {
  items: MenuItemView[];
  x: number;
  y: number;
  sub: boolean;
  menu: MenuView;
}) {
  return (
    <div
      className="menu-panel"
      style={{ left: x, top: y }}
      onMouseDown={(event) => event.stopPropagation()}
      onContextMenu={(event) => event.stopPropagation()}
    >
      {items.map((item, index) => (
        <MenuRow
          key={`${sub ? "sub" : "main"}-${index}`}
          item={item}
          index={index}
          sub={sub}
          menu={menu}
        />
      ))}
    </div>
  );
}

function MenuRow({
  item,
  index,
  sub,
  menu,
}: {
  item: MenuItemView;
  index: number;
  sub: boolean;
  menu: MenuView;
}) {
  if (item.separator) {
    return <div className="menu-separator" />;
  }
  const hasChildren = item.children.length > 0;
  const color = item.disabled ? "var(--ink-3)" : "var(--ink)";
  return (
    <div
      className={`menu-row${item.disabled ? " disabled" : ""}`}
      style={{ color }}
      onMouseEnter={() => {
        if (!item.disabled) {
          void dispatch({ type: "menuHover", index, sub });
        }
      }}
      onClick={() => {
        if (!item.disabled) {
          void dispatch({ type: "menuClick", index, sub });
        }
      }}
    >
      <span className="menu-icon">
        {item.checked ? (
          <Icon name="check" size={16} color={color} />
        ) : item.icon ? (
          <Icon name={menuIcon(item.icon)} size={16} color={color} />
        ) : null}
      </span>
      <span>{item.label}</span>
      {item.hint ? <span className="menu-hint">{item.hint}</span> : null}
      {hasChildren ? (
        <span className="menu-chevron">
          <Icon name="chevron-right" size={12} color="var(--ink-3)" />
        </span>
      ) : null}
    </div>
  );
}

function menuIcon(name: string): string {
  switch (name) {
    case "sortAscending":
      return "sort-ascending";
    case "sortDescending":
      return "sort-descending";
    case "eyeOff":
      return "eye-off";
    case "moveHorizontal":
      return "move-horizontal";
    case "columns3":
      return "columns-3";
    case "rotateCcw":
      return "rotate-ccw";
    case "panelRight":
      return "panel-right";
    case "squareArrowOutUpRight":
      return "square-arrow-out-up-right";
    case "refreshCw":
      return "refresh-cw";
    case "gitFork":
      return "git-fork";
    default:
      return name;
  }
}

function menuHeight(items: MenuItemView[]): number {
  return (
    8 +
    items.reduce((sum, item) => sum + (item.separator ? 9 : 30), 0)
  );
}

function itemTop(items: MenuItemView[], index: number): number {
  return (
    4 +
    items
      .slice(0, index)
      .reduce((sum, item) => sum + (item.separator ? 9 : 30), 0)
  );
}

export function TokenMenu({ state }: { state: AppState }) {
  if (!state.tokenMenuOpen || state.vault.tokens.length === 0) return null;
  const navWidth = state.navExpanded ? 184 : 48;
  const height = state.vault.tokens.length * 32 + 4 * 2 + 2;
  const top = window.innerHeight - 8 - 36 - 4 - height;
  return (
    <div
      className="token-menu-layer"
      onMouseDown={(event) => {
        event.stopPropagation();
        void dispatch({ type: "closeTokenMenu" });
      }}
    >
      <div
        className="token-menu"
        style={{
          left: 4,
          top,
          minWidth: navWidth - 8,
          maxWidth: 280,
        }}
        onMouseDown={(event) => event.stopPropagation()}
      >
        {state.vault.tokens.map((token) => {
          const selected = state.vault.activeId === token.id;
          return (
            <div
              key={token.id}
              className={`token-menu-row${selected ? " selected" : ""}`}
              onClick={() => {
                void dispatch({ type: "activateToken", id: token.id });
              }}
            >
              {token.name}
            </div>
          );
        })}
      </div>
    </div>
  );
}
