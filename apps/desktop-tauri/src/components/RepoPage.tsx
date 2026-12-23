import { useEffect, useRef, useState, type PointerEvent as ReactPointerEvent } from "react";

import { Icon } from "../icons";
import { dispatch } from "../ipc";
import type { AppState } from "../store";
import { Details } from "./Details";
import { Metrics } from "./Metrics";
import { Button, Segmented } from "./primitives";
import { RepoTable } from "./RepoTable";

export function RepoPage({ state }: { state: AppState }) {
  // 宽度上下限由 Rust 的 `Session::clamp_details_width` 下发，前端不再复制公式。
  const paneWidth = state.settings.detailsShown
    ? Math.min(
        state.settings.detailsMaxWidth,
        Math.max(state.settings.detailsMinWidth, state.settings.detailsWidth),
      )
    : 0;
  const [dragging, setDragging] = useState(false);
  const [dragOrigin, setDragOrigin] = useState<{ x: number; width: number } | null>(null);

  useEffect(() => {
    if (!dragOrigin) return;
    const move = (event: PointerEvent) => {
      void dispatch({ type: "dragDetails", x: event.clientX });
    };
    const up = () => {
      setDragOrigin(null);
      setDragging(false);
      void dispatch({ type: "endDetailsDrag" });
    };
    window.addEventListener("pointermove", move);
    window.addEventListener("pointerup", up);
    return () => {
      window.removeEventListener("pointermove", move);
      window.removeEventListener("pointerup", up);
    };
  }, [dragOrigin]);

  return (
    <div className="page">
      <div className="page-header">
        <div className="page-heading">
          <div className="page-eyebrow">REPOSITORIES</div>
          <div className="page-title">
            <span className="page-title-text">仓库</span>
            <span className="page-subtitle">批量同步 Fork 到上游默认分支</span>
          </div>
        </div>
        <div className="spacer" />
        <Button
          control="reload-repos"
          icon="refresh-cw"
          label="重新加载仓库"
          busy={state.flags.loading}
          disabled={state.flags.loading}
          onClick={() => {
            void dispatch({ type: "loadRepos" });
          }}
        />
      </div>
      <Metrics state={state} />
      <div className="content-card">
        <div className="table-card">
          <Toolbar state={state} />
          <RepoBody state={state} />
        </div>
        <div
          className={`details${dragging ? " dragging" : ""}`}
          style={{
            width: paneWidth,
            borderLeftWidth: paneWidth > 0 ? 1 : 0,
          }}
        >
          <Details
            state={state}
            onBeginDrag={(event: ReactPointerEvent<HTMLDivElement>) => {
              event.preventDefault();
              setDragging(true);
              setDragOrigin({ x: event.clientX, width: paneWidth });
              void dispatch({ type: "beginDetailsDrag", x: event.clientX });
            }}
            onResetDrag={() => {
              void dispatch({ type: "resetDetailsWidth" });
            }}
          />
        </div>
      </div>
    </div>
  );
}

function Toolbar({ state }: { state: AppState }) {
  const flags = state.flags;
  const counts = state.counts;
  const style = state.segmentStyle;
  const detailsTip = "显示或隐藏详情栏";
  const checkDisabled =
    flags.loading || flags.checking || flags.syncing || state.metrics.repos === 0;
  const syncDisabled =
    flags.checking || flags.syncing || state.syncSelected.length === 0;
  const syncLabel = `同步选中 (${state.syncSelected.length})`;

  return (
    <div className="toolbar">
      <Segmented
        control="repo-scope"
        style={style}
        options={[
          {
            id: "scope-forks",
            label: "Fork",
            icon: "git-fork",
            selected: flags.onlyForks,
            onClick: () => {
              void dispatch({ type: "setOnlyForks", onlyForks: true });
            },
          },
          {
            id: "scope-all",
            label: "全部",
            icon: "list",
            selected: !flags.onlyForks,
            onClick: () => {
              void dispatch({ type: "setOnlyForks", onlyForks: false });
            },
          },
        ]}
      />
      <span className="toolbar-divider" />
      <Segmented
        control="repo-filter"
        style={style}
        options={[
          {
            id: "chip-全部",
            label: "全部",
            icon: "list",
            count: counts.all,
            selected: flags.filter === "all",
            onClick: () => {
              void dispatch({ type: "setFilter", filter: "all" });
            },
          },
          {
            id: "chip-落后",
            label: "落后",
            icon: "arrow-down",
            count: counts.behind,
            selected: flags.filter === "behind",
            onClick: () => {
              void dispatch({ type: "setFilter", filter: "behind" });
            },
          },
          {
            id: "chip-领先",
            label: "领先",
            icon: "arrow-up",
            count: counts.ahead,
            selected: flags.filter === "ahead",
            onClick: () => {
              void dispatch({ type: "setFilter", filter: "ahead" });
            },
          },
          {
            id: "chip-最新",
            label: "最新",
            icon: "check",
            count: counts.latest,
            selected: flags.filter === "latest",
            onClick: () => {
              void dispatch({ type: "setFilter", filter: "latest" });
            },
          },
          {
            id: "chip-异常",
            label: "异常",
            icon: "circle-alert",
            count: counts.problem,
            selected: flags.filter === "problem",
            onClick: () => {
              void dispatch({ type: "setFilter", filter: "problem" });
            },
          },
        ]}
      />
      <span className="spacer" />
      <div className="toolbar-actions">
        {state.compactActions ? (
          <Button
            control="check-status"
            square
            icon="refresh-cw"
            busy={flags.checking}
            tooltip="检查状态"
            disabled={checkDisabled}
            onClick={() => {
              void dispatch({ type: "checkAll" });
            }}
          />
        ) : (
          <Button
            control="check-status"
            icon="refresh-cw"
            label="检查状态"
            busy={flags.checking}
            disabled={checkDisabled}
            onClick={() => {
              void dispatch({ type: "checkAll" });
            }}
          />
        )}
        {state.compactActions ? (
          <Button
            control="sync-selected"
            tone="accent"
            square
            icon="git-fork"
            busy={flags.syncing}
            tooltip={syncLabel}
            disabled={syncDisabled}
            onClick={() => {
              void dispatch({ type: "requestSync" });
            }}
          />
        ) : (
          <Button
            control="sync-selected"
            tone="accent"
            icon="git-fork"
            label={syncLabel}
            busy={flags.syncing}
            disabled={syncDisabled}
            onClick={() => {
              void dispatch({ type: "requestSync" });
            }}
          />
        )}
      </div>
      <Button
        control="toggle-details"
        tone="ghost"
        square
        icon="panel-right"
        tooltip={detailsTip}
        style={
          state.settings.detailsShown
            ? { color: "var(--select)", background: "var(--select-tint)" }
            : undefined
        }
        onClick={() => {
          void dispatch({ type: "toggleDetails" });
        }}
      />
    </div>
  );
}

function RepoBody({ state }: { state: AppState }) {
  if (!state.activeTokenName && !state.fixture) {
    return (
      <div className="table-wrap">
        <div className="state state-canvas">
          <div className="empty-frame">
            <span className="state-tile tile-slate">
              <Icon name="key-round" size={18} />
            </span>
            <div className="state-title">还没有可用的 Token</div>
            <div className="state-hint">
              先添加一个 GitHub Personal Access Token，再加载仓库。
            </div>
            <Button
              tone="accent"
              label="添加 Token"
              onClick={() => {
                void dispatch({ type: "setPage", page: "tokens" });
              }}
            />
          </div>
        </div>
      </div>
    );
  }
  if (state.flags.loading) {
    return (
      <div className="table-wrap">
        <div className="state state-canvas">
          <div className="empty-frame">
            <span className="spin">
              <Orbit size={32} color="var(--ink-3)" />
            </span>
            <div className="state-title">正在加载仓库…</div>
            <div className="state-hint">
              正在从 api.github.com 读取仓库列表与默认分支最新提交。
            </div>
          </div>
        </div>
      </div>
    );
  }
  return <RepoTable state={state} />;
}

function Orbit({ size, color }: { size: number; color: string }) {
  const stroke = Math.max(1, Math.round(size * 0.08));
  const radius = (size - stroke) / 2;
  const center = size / 2;
  const dot = radius * 0.34;
  const orbit = radius * 0.42;
  return (
    <svg width={size} height={size} viewBox={`0 0 ${size} ${size}`}>
      <circle
        cx={center}
        cy={center}
        r={radius}
        fill="none"
        stroke={color}
        strokeOpacity={0.28}
        strokeWidth={stroke}
      />
      <circle cx={center} cy={center - orbit} r={dot} fill={color} />
    </svg>
  );
}
