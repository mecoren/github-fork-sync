import { memo, useCallback, useEffect, useMemo, useRef, useState, type MouseEvent as ReactMouseEvent } from "react";

import { Icon } from "../icons";
import { dispatch } from "../ipc";
import { PIXELS_PER_LINE, ScrollGlide } from "../motion/scrollGlide";
import type { AppState } from "../store";
import type { CellView, ColumnView, StatusKind } from "../types";
import { Checkbox, MovingIcon, useTooltip } from "./primitives";

const ROW_HEIGHT = 30;
const HEADER_HEIGHT = 52;
const EDGE_REACH = 4;

/* 产品图标语言的 7 组浅底 / 饱和前景；按仓库 id 取色，保证同一行颜色稳定。 */
const TILE_TONES = [
  "tile-blue",
  "tile-purple",
  "tile-pink",
  "tile-green",
  "tile-orange",
  "tile-indigo",
  "tile-slate",
];

function repoTone(id: number): string {
  return TILE_TONES[Math.abs(id) % TILE_TONES.length];
}

const measureContext = document.createElement("canvas").getContext("2d");

export function statusColor(kind: StatusKind): string {
  switch (kind) {
    case "behind":
      return "var(--warning)";
    case "ahead":
    case "checking":
      return "var(--accent)";
    case "latest":
    case "synced":
      return "var(--success)";
    case "problem":
      return "var(--danger)";
    default:
      return "var(--ink-3)";
  }
}

function measureText(text: string, size: number, display = false, weight = 400): number {
  if (!measureContext || !text) return 0;
  const family = display ? "Segoe UI Variable Display" : "Segoe UI Variable Text";
  measureContext.font = `${weight} ${size}px "${family}", "Segoe UI", "Microsoft YaHei UI", "Yu Gothic UI", "Meiryo", "Segoe UI Symbol"`;
  return Math.ceil(measureContext.measureText(text).width);
}

export function RepoTable({ state }: { state: AppState }) {
  const wrapRef = useRef<HTMLDivElement>(null);
  const bodyRef = useRef<HTMLDivElement>(null);
  const headerRef = useRef<HTMLDivElement>(null);
  const [scrollTop, setScrollTop] = useState(0);
  const [scrollLeft, setScrollLeft] = useState(0);
  const [bodySize, setBodySize] = useState({ width: 0, height: 0 });
  const [localWidths, setLocalWidths] = useState<Record<string, number>>({});
  const [edge, setEdge] = useState<{ key: string; x: number } | null>(null);
  const [resizing, setResizing] = useState<{
    key: string;
    startX: number;
    startWidth: number;
    min: number;
    max: number;
  } | null>(null);
  const [dragging, setDragging] = useState<{
    key: string;
    x: number;
    y: number;
    insert: number;
  } | null>(null);

  const stateRef = useRef(state);
  stateRef.current = state;
  const scrollLeftRef = useRef(0);
  scrollLeftRef.current = scrollLeft;
  const localWidthsRef = useRef(localWidths);
  localWidthsRef.current = localWidths;
  const lastPointerX = useRef(0);
  const pendingDrag = useRef<{ key: string; startX: number; startY: number } | null>(null);
  const draggingRef = useRef<{ key: string; x: number; y: number; insert: number } | null>(null);
  const suppressClick = useRef(false);
  const verticalGlide = useRef<ScrollGlide | null>(null);
  const horizontalGlide = useRef<ScrollGlide | null>(null);

  const columns = state.columns;
  const nameColumn = columns[0];
  const scrollColumns = useMemo(() => columns.slice(1), [columns]);
  const widthOf = useCallback(
    (column: ColumnView) => localWidths[column.key] ?? column.width,
    [localWidths],
  );
  const nameWidth = nameColumn ? widthOf(nameColumn) : 280;
  const fixedWidth = 36 + nameWidth;
  const scrollContentWidth = scrollColumns.reduce((sum, column) => sum + widthOf(column), 0);
  const contentHeight = state.view.length * ROW_HEIGHT;
  const verticalScrollable = contentHeight > bodySize.height;
  // 纵向滚动条常显时覆盖在表格右侧 10px，横向可滚动宽度必须扣掉它。
  const scrollbar = verticalScrollable ? 10 : 0;
  const available = Math.max(0, bodySize.width - fixedWidth - scrollbar);
  const maxScrollLeft = Math.max(0, scrollContentWidth - available);
  const horizontalScrollable = maxScrollLeft > 0;
  const maxLeftRef = useRef(0);
  maxLeftRef.current = maxScrollLeft;
  const maxTopRef = useRef(0);
  maxTopRef.current = Math.max(0, contentHeight - bodySize.height);

  useEffect(() => {
    const body = bodyRef.current;
    if (!body) return;
    const update = () => setBodySize({ width: body.clientWidth, height: body.clientHeight });
    update();
    const observer = new ResizeObserver(update);
    observer.observe(body);
    return () => observer.disconnect();
  }, []);

  useEffect(() => {
    const body = bodyRef.current;
    if (!body) return;
    const onScroll = () => setScrollTop(body.scrollTop);
    body.addEventListener("scroll", onScroll);
    verticalGlide.current = new ScrollGlide({
      offset: () => body.scrollTop,
      max: () => maxTopRef.current,
      setOffset: (_, value) => {
        body.scrollTop = value;
      },
      paint: () => {},
    });
    horizontalGlide.current = new ScrollGlide({
      offset: () => scrollLeftRef.current,
      max: () => maxLeftRef.current,
      setOffset: (_, value) => {
        scrollLeftRef.current = value;
        setScrollLeft(value);
      },
      paint: () => {},
    });
    return () => {
      body.removeEventListener("scroll", onScroll);
      verticalGlide.current?.dispose();
      horizontalGlide.current?.dispose();
    };
  }, []);

  // 滚轮：行事件走 Chromium 风格缓动，像素事件即时应用；水平滚动只在表头/正文内接管。
  useEffect(() => {
    const wrap = wrapRef.current;
    const body = bodyRef.current;
    if (!wrap || !body) return;
    const onWheel = (event: WheelEvent) => {
      if (event.ctrlKey) return;
      const unit = event.deltaMode === 1 ? 1 : 1 / PIXELS_PER_LINE;
      let x = event.deltaX * unit;
      let y = event.deltaY * unit;
      let axis: "x" | "y" = Math.abs(x) > Math.abs(y) ? "x" : "y";
      if (event.shiftKey && x === 0) {
        axis = "x";
        x = y;
        y = 0;
      }
      if (axis === "y" && !body.contains(event.target as Node)) return;
      const glide = axis === "y" ? verticalGlide.current : horizontalGlide.current;
      if (!glide) return;
      glide.scrollByLines(axis, axis === "y" ? y : x);
      event.preventDefault();
    };
    wrap.addEventListener("wheel", onWheel, { passive: false });
    return () => wrap.removeEventListener("wheel", onWheel);
  }, []);

  // 列宽拖拽结束：把全部列宽回传给会话持久化。
  useEffect(() => {
    if (!resizing) return;
    const move = (event: PointerEvent) => {
      lastPointerX.current = event.clientX;
      const delta = event.clientX - resizing.startX;
      const width = Math.min(resizing.max, Math.max(resizing.min, resizing.startWidth + delta));
      setLocalWidths((previous) => ({ ...previous, [resizing.key]: width }));
    };
    const up = () => {
      const delta = lastPointerX.current - resizing.startX;
      const width = Math.min(resizing.max, Math.max(resizing.min, resizing.startWidth + delta));
      const widths = columns.map((column) => ({
        key: column.key,
        width:
          column.key === resizing.key
            ? width
            : (localWidthsRef.current[column.key] ?? column.width),
      }));
      setResizing(null);
      void dispatch({ type: "setColumnWidths", widths });
    };
    window.addEventListener("pointermove", move);
    window.addEventListener("pointerup", up);
    return () => {
      window.removeEventListener("pointermove", move);
      window.removeEventListener("pointerup", up);
    };
  }, [resizing, columns]);

  // 列换位：按下表头后移动超过 6px 才进入拖拽，松手回传可见列顺序。
  useEffect(() => {
    const move = (event: PointerEvent) => {
      const pending = pendingDrag.current;
      if (!pending) return;
      if (!draggingRef.current) {
        if (Math.hypot(event.clientX - pending.startX, event.clientY - pending.startY) <= 6) {
          return;
        }
        const rect = headerRef.current?.getBoundingClientRect();
        if (!rect) return;
        draggingRef.current = { key: pending.key, x: event.clientX, y: rect.top, insert: -1 };
      }
      const rect = headerRef.current?.getBoundingClientRect();
      if (!rect) return;
      let boundary = fixedWidth - scrollLeft;
      let insert = 0;
      for (const column of scrollColumns) {
        const width = widthOf(column);
        if (event.clientX > boundary + width / 2) insert += 1;
        boundary += width;
      }
      draggingRef.current = { ...draggingRef.current, x: event.clientX, y: rect.top, insert };
      setDragging(draggingRef.current);
    };
    const up = () => {
      pendingDrag.current = null;
      const drag = draggingRef.current;
      draggingRef.current = null;
      setDragging(null);
      if (!drag) return;
      suppressClick.current = true;
      const keys = scrollColumns.map((column) => column.key);
      const from = keys.indexOf(drag.key);
      if (from < 0) return;
      const insert = drag.insert > from ? drag.insert - 1 : drag.insert;
      if (insert === from) return;
      const reordered = [...keys];
      const [moved] = reordered.splice(from, 1);
      reordered.splice(insert, 0, moved);
      void dispatch({ type: "setColumnOrder", visible: reordered });
    };
    window.addEventListener("pointermove", move);
    window.addEventListener("pointerup", up);
    return () => {
      window.removeEventListener("pointermove", move);
      window.removeEventListener("pointerup", up);
    };
  }, [fixedWidth, scrollLeft, scrollColumns, widthOf]);

  // 列集合/宽度变化后清掉本地预览，使用后端落盘后的宽度。
  const columnsSignature = columns.map((column) => `${column.key}:${column.width}`).join("|");
  useEffect(() => {
    setLocalWidths({});
  }, [columnsSignature]);

  // 键盘移动详情行时把目标行滚进视口。
  useEffect(() => {
    const request = state.scrollRequest;
    const body = bodyRef.current;
    if (!request || !body) return;
    const top = request.index * ROW_HEIGHT;
    if (top < body.scrollTop) {
      body.scrollTop = top;
    } else if (top + ROW_HEIGHT > body.scrollTop + body.clientHeight) {
      body.scrollTop = top + ROW_HEIGHT - body.clientHeight;
    }
  }, [state.scrollRequest?.seq]);

  const fitColumn = useCallback((key: string) => {
    const current = stateRef.current;
    const columnsNow = current.columns;
    const column = columnsNow.find((value) => value.key === key);
    if (!column) return;
    const scale = current.settings.fontScale;
    const size = (value: number) => value * scale;
    let content = measureText(column.label, size(12));
    if (column.sortKey) content += 14;
    if (column.summary) {
      content = Math.max(content, measureText(column.summary, size(15), true));
    }
    let widest = 0;
    for (const id of current.view) {
      const row = current.rows.get(id);
      if (!row) continue;
      const width =
        key === "name"
          ? 16 +
            8 +
            measureText(row.name, size(13)) +
            6 +
            measureText(row.owner, size(12))
          : key === "status"
            ? 7 + 7 + measureText(row.statusText, size(12))
            : key === "updated"
              ? measureText(row.updated, size(12))
              : key === "description"
                ? measureText(row.description ?? "—", size(12))
                : key === "homepage"
                  ? measureText(row.homepageLabel ?? "—", size(12))
                  : 0;
      widest = Math.max(widest, width);
    }
    const fitted = Math.min(
      column.max,
      Math.max(column.min, Math.ceil(Math.max(content, widest) + 2) + 20),
    );
    const widths = columnsNow.map((value) => ({
      key: value.key,
      width: value.key === key ? fitted : (localWidthsRef.current[value.key] ?? value.width),
    }));
    void dispatch({ type: "setColumnWidths", widths });
  }, []);

  useEffect(() => {
    const handler = (event: Event) => {
      const key = (event as CustomEvent<string>).detail;
      if (key) fitColumn(key);
    };
    window.addEventListener("gfs:fit-column", handler);
    return () => window.removeEventListener("gfs:fit-column", handler);
  }, [fitColumn]);

  const edges = useMemo(() => {
    const list: { key: string; x: number }[] = [];
    list.push({ key: "select", x: 36 });
    if (nameColumn) list.push({ key: "name", x: 36 + nameWidth });
    let offset = 36 + nameWidth;
    for (const column of scrollColumns) {
      offset += widthOf(column);
      list.push({ key: column.key, x: offset });
    }
    return list;
  }, [nameColumn, nameWidth, scrollColumns, widthOf]);

  const onHeaderMove = (event: ReactMouseEvent<HTMLDivElement>) => {
    const rect = headerRef.current?.getBoundingClientRect();
    if (!rect) return;
    const x = event.clientX - rect.left;
    let nearest: { key: string; x: number } | null = null;
    let distance = EDGE_REACH + 1;
    for (const candidate of edges) {
      const screenX = candidate.x <= fixedWidth ? candidate.x : candidate.x - scrollLeft;
      if (candidate.x > fixedWidth && screenX < fixedWidth) continue;
      if (screenX > rect.width + EDGE_REACH) continue;
      const delta = Math.abs(screenX - x);
      if (delta <= EDGE_REACH && delta < distance) {
        distance = delta;
        nearest = { key: candidate.key, x: screenX };
      }
    }
    setEdge(nearest);
  };

  const onHeaderDown = (event: ReactMouseEvent<HTMLDivElement>) => {
    if (event.button !== 0) return;
    if (edge) {
      const column = columns.find((value) => value.key === edge.key);
      if (column && edge.key !== "select") {
        event.preventDefault();
        lastPointerX.current = event.clientX;
        setResizing({
          key: edge.key,
          startX: event.clientX,
          startWidth: widthOf(column),
          min: column.min,
          max: column.max,
        });
        return;
      }
    }
    const target = (event.target as HTMLElement).closest("[data-column]");
    const key = target?.getAttribute("data-column");
    const column = columns.find((value) => value.key === key);
    if (column && column.key !== "name") {
      pendingDrag.current = {
        key: column.key,
        startX: event.clientX,
        startY: event.clientY,
      };
    }
  };

  const sortBy = (column: ColumnView) => {
    if (!column.sortKey) return;
    if (edge) return;
    if (suppressClick.current) {
      suppressClick.current = false;
      return;
    }
    const descending =
      state.flags.sortKey === column.sortKey ? !state.flags.sortDescending : false;
    void dispatch({ type: "setSort", key: column.sortKey, descending });
  };

  const start = Math.max(0, Math.floor(scrollTop / ROW_HEIGHT) - 4);
  const end = Math.min(
    state.view.length,
    Math.ceil((scrollTop + bodySize.height) / ROW_HEIGHT) + 4,
  );
  const visible: { index: number; cell: CellView }[] = [];
  for (let index = start; index < end; index += 1) {
    const id = state.view[index];
    const cell = state.rows.get(id);
    if (cell) visible.push({ index, cell });
  }

  const forkIds = state.view
    .map((id) => state.rows.get(id))
    .filter((cell): cell is CellView => Boolean(cell?.fork))
    .map((cell) => cell.id);
  const selectedCount = forkIds.filter((id) => state.syncSet.has(id)).length;
  const allSelected = forkIds.length > 0 && selectedCount === forkIds.length;
  const someSelected = selectedCount > 0 && !allSelected;

  const verticalThumb = verticalScrollable
    ? {
        height: Math.max(17, (bodySize.height * bodySize.height) / contentHeight),
        top: (scrollTop / Math.max(1, maxTopRef.current)) *
          Math.max(0, bodySize.height - Math.max(17, (bodySize.height * bodySize.height) / contentHeight)),
      }
    : null;
  const horizontalThumb = horizontalScrollable
    ? (() => {
        const barWidth = Math.max(1, available - 10);
        const thumbWidth = Math.max(17, (barWidth * available) / scrollContentWidth);
        return {
          width: thumbWidth,
          left:
            (scrollLeft / Math.max(1, maxScrollLeft)) *
            Math.max(0, barWidth - thumbWidth),
        };
      })()
    : null;

  const dragColumn = dragging ? columns.find((column) => column.key === dragging.key) : null;
  const dropX = dragging
    ? fixedWidth -
      scrollLeft +
      scrollColumns
        .slice(0, dragging.insert)
        .reduce((sum, column) => sum + widthOf(column), 0)
    : 0;

  return (
    <div className="table-wrap" ref={wrapRef}>
      <div
        className={`table-header${edge ? " resizing" : ""}`}
        ref={headerRef}
        onMouseMove={onHeaderMove}
        onMouseLeave={() => setEdge(null)}
        onPointerDown={onHeaderDown}
        onDoubleClick={() => {
          if (edge) fitColumn(edge.key);
        }}
      >
        <div className="fixed-cells" style={{ width: fixedWidth }}>
          <div className="th th-select" style={{ width: 36, padding: 0, justifyContent: "center", alignItems: "center" }}>
            <Checkbox
              checked={allSelected}
              indeterminate={someSelected}
              onClick={(event) => {
                event.stopPropagation();
                void dispatch({ type: "selectAllVisible", checked: !allSelected });
              }}
            />
          </div>
          {nameColumn ? (
            <HeaderCell
              column={nameColumn}
              width={nameWidth}
              state={state}
              onSort={sortBy}
              onContextMenu={(event) => {
                event.preventDefault();
                event.stopPropagation();
                void dispatch({
                  type: "openHeaderMenu",
                  key: nameColumn.key,
                  x: event.clientX,
                  y: event.clientY,
                });
              }}
            />
          ) : null}
        </div>
        <div className="scroll-region" style={{ left: fixedWidth }}>
          <div
            className="scroll-inner"
            style={{ transform: `translateX(${-scrollLeft}px)`, width: scrollContentWidth }}
          >
            {scrollColumns.map((column) => (
              <HeaderCell
                key={column.key}
                column={column}
                width={widthOf(column)}
                state={state}
                onSort={sortBy}
                onContextMenu={(event) => {
                  event.preventDefault();
                  event.stopPropagation();
                  void dispatch({
                    type: "openHeaderMenu",
                    key: column.key,
                    x: event.clientX,
                    y: event.clientY,
                  });
                }}
              />
            ))}
          </div>
        </div>
        <div className="table-header-divider" />
        {edge ? <div className="column-edge" style={{ left: edge.x - 1 }} /> : null}
      </div>

      <div className="table-body" ref={bodyRef}>
        <div className="table-canvas" style={{ height: contentHeight }}>
          {visible.map(({ index, cell }) => (
            <Row
              key={cell.id}
              index={index}
              cell={cell}
              selected={state.detailId === cell.id}
              syncSelected={state.syncSet.has(cell.id)}
              nameWidth={nameWidth}
              fixedWidth={fixedWidth}
              scrollLeft={scrollLeft}
              scrollColumns={scrollColumns}
              localWidths={localWidths}
              scrollContentWidth={scrollContentWidth}
              onSelect={() => {
                void dispatch({ type: "selectDetail", id: cell.id });
              }}
              onToggle={() => {
                void dispatch({
                  type: "setSyncSelected",
                  id: cell.id,
                  checked: !state.syncSet.has(cell.id),
                });
              }}
              onContextMenu={(event) => {
                event.preventDefault();
                event.stopPropagation();
                const target = (event.target as HTMLElement).closest("[data-column]");
                const column = target?.getAttribute("data-column") ?? null;
                void dispatch({
                  type: "openRowMenu",
                  rowIx: index,
                  column,
                  x: event.clientX,
                  y: event.clientY,
                });
              }}
            />
          ))}
        </div>
      </div>
      {state.view.length === 0 ? (
        <div className="table-empty">
          <EmptyBody />
        </div>
      ) : null}

      {verticalThumb ? (
        <div className="scrollbar y">
          <div
            className="scrollbar-thumb"
            style={{ height: verticalThumb.height, top: verticalThumb.top }}
            onPointerDown={(event) => {
              event.preventDefault();
              const body = bodyRef.current;
              if (!body) return;
              const startY = event.clientY;
              const startTop = body.scrollTop;
              const ratio =
                maxTopRef.current /
                Math.max(1, bodySize.height - verticalThumb.height);
              const move = (moveEvent: PointerEvent) => {
                body.scrollTop = Math.min(
                  maxTopRef.current,
                  Math.max(0, startTop + (moveEvent.clientY - startY) * ratio),
                );
                verticalGlide.current?.cancel();
              };
              const up = () => {
                window.removeEventListener("pointermove", move);
                window.removeEventListener("pointerup", up);
              };
              window.addEventListener("pointermove", move);
              window.addEventListener("pointerup", up);
            }}
          />
        </div>
      ) : null}
      {horizontalThumb ? (
        <div
          className="scrollbar x"
          style={{ left: fixedWidth }}
          onPointerDown={(event) => {
            if (event.target !== event.currentTarget) return;
            const rect = (event.currentTarget as HTMLElement).getBoundingClientRect();
            const ratio = Math.min(
              1,
              Math.max(0, (event.clientX - rect.left) / rect.width),
            );
            scrollLeftRef.current = ratio * maxScrollLeft;
            setScrollLeft(scrollLeftRef.current);
            horizontalGlide.current?.cancel();
          }}
        >
          <div
            className="scrollbar-thumb"
            style={{ width: horizontalThumb.width, left: horizontalThumb.left }}
            onPointerDown={(event) => {
              event.preventDefault();
              event.stopPropagation();
              const startX = event.clientX;
              const startLeft = scrollLeftRef.current;
              const ratio =
                maxScrollLeft / Math.max(1, available - horizontalThumb.width);
              const move = (moveEvent: PointerEvent) => {
                scrollLeftRef.current = Math.min(
                  maxScrollLeft,
                  Math.max(0, startLeft + (moveEvent.clientX - startX) * ratio),
                );
                setScrollLeft(scrollLeftRef.current);
                horizontalGlide.current?.cancel();
              };
              const up = () => {
                window.removeEventListener("pointermove", move);
                window.removeEventListener("pointerup", up);
              };
              window.addEventListener("pointermove", move);
              window.addEventListener("pointerup", up);
            }}
          />
        </div>
      ) : null}

      {dragging && dragColumn ? (
        <div
          className="column-ghost"
          style={{ left: dragging.x + 8, top: dragging.y, width: widthOf(dragColumn) }}
        >
          {dragColumn.summary ? <div className="th-summary">{dragColumn.summary}</div> : null}
          <div className="th-label">
            <span>{dragColumn.label}</span>
          </div>
        </div>
      ) : null}
      {dragging ? (
        <div className="drop-line" style={{ left: dropX, top: dragging.y, height: HEADER_HEIGHT }} />
      ) : null}
    </div>
  );
}

function HeaderCell({
  column,
  width,
  state,
  onSort,
  onContextMenu,
}: {
  column: ColumnView;
  width: number;
  state: AppState;
  onSort: (column: ColumnView) => void;
  onContextMenu: (event: ReactMouseEvent<HTMLDivElement>) => void;
}) {
  const tip = useTooltip(state.menu ? null : column.description);
  const active = state.flags.sortKey === column.sortKey;
  return (
    <div
      className={`th${column.right ? " right" : ""}`}
      style={{ width }}
      data-column={column.key}
      onClick={() => onSort(column)}
      onContextMenu={onContextMenu}
      {...tip}
    >
      <div className="th-hit" />
      {column.summary ? <div className="th-summary">{column.summary}</div> : null}
      <div className={`th-label${active ? " active" : ""}`}>
        <span>{column.label}</span>
        {active ? (
          <Icon
            name={state.flags.sortDescending ? "chevron-down" : "chevron-up"}
            size={12}
            color="var(--ink)"
          />
        ) : null}
      </div>
    </div>
  );
}

const Row = memo(function Row({
  index,
  cell,
  selected,
  syncSelected,
  nameWidth,
  fixedWidth,
  scrollLeft,
  scrollColumns,
  localWidths,
  scrollContentWidth,
  onSelect,
  onToggle,
  onContextMenu,
}: {
  index: number;
  cell: CellView;
  selected: boolean;
  syncSelected: boolean;
  nameWidth: number;
  fixedWidth: number;
  scrollLeft: number;
  scrollColumns: ColumnView[];
  localWidths: Record<string, number>;
  scrollContentWidth: number;
  onSelect: () => void;
  onToggle: () => void;
  onContextMenu: (event: ReactMouseEvent<HTMLDivElement>) => void;
}) {
  return (
    <div
      className={`trow${selected ? " selected" : ""}${!selected && syncSelected ? " sync-selected" : ""}`}
      style={{ top: index * ROW_HEIGHT }}
      onClick={onSelect}
      onContextMenu={onContextMenu}
    >
      <div className="fixed-cells" style={{ width: fixedWidth }}>
        <div className="cell cell-select">
          <Checkbox
            checked={syncSelected}
            onClick={(event) => {
              event.stopPropagation();
              onToggle();
            }}
          />
        </div>
        <div className="cell cell-name" style={{ width: nameWidth }} data-column="name">
          <span className={`repo-tile ${repoTone(cell.id)}`}>
            <Icon name={cell.fork ? "git-fork" : "book"} size={12} />
          </span>
          <div className="cell-name-main">
            <span className="cell-name-text">{cell.name}</span>
            <span className="cell-owner">{cell.owner}</span>
          </div>
        </div>
      </div>
      <div className="scroll-region" style={{ left: fixedWidth }}>
        <div
          className="scroll-inner"
          style={{ transform: `translateX(${-scrollLeft}px)`, width: scrollContentWidth }}
        >
          {scrollColumns.map((column) => (
            <Cell key={column.key} column={column} cell={cell} width={localWidths[column.key] ?? column.width} />
          ))}
        </div>
      </div>
    </div>
  );
});

function Cell({ column, cell, width }: { column: ColumnView; cell: CellView; width: number }) {
  switch (column.key) {
    case "status":
      return (
        <div className="cell cell-status" style={{ width }} data-column={column.key}>
          <span
            className="dot"
            style={{ width: 7, height: 7, background: statusColor(cell.statusKind) }}
          />
          <span className="cell-status-text">{cell.statusText}</span>
        </div>
      );
    case "updated":
      return (
        <div className="cell cell-updated" style={{ width }} data-column={column.key}>
          {cell.updated}
        </div>
      );
    case "description":
      return (
        <div
          className={`cell cell-description${cell.description ? "" : " empty"}`}
          style={{ width }}
          data-column={column.key}
        >
          {cell.description ?? "—"}
        </div>
      );
    case "homepage":
      return (
        <div
          className={`cell cell-homepage${cell.homepageLabel ? "" : " empty"}`}
          style={{ width }}
          data-column={column.key}
          onClick={(event) => {
            if (!cell.homepageUrl) return;
            event.preventDefault();
            void dispatch({ type: "openUrl", url: cell.homepageUrl });
          }}
        >
          {cell.homepageLabel ?? "—"}
        </div>
      );
    default:
      return <div className="cell" style={{ width }} data-column={column.key} />;
  }
}

function EmptyBody() {
  return (
    <div className="state state-canvas">
      <div className="empty-frame">
        <span className="state-tile tile-slate">
          <Icon name="inbox" size={18} />
        </span>
        <div className="state-title">暂无仓库</div>
        <div className="state-hint">选择一个 Token 后加载仓库，或调整搜索与筛选条件。</div>
      </div>
    </div>
  );
}

export { HEADER_HEIGHT, ROW_HEIGHT };
