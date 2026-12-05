import { Spinner } from "./primitives";

import type { AppState } from "../store";

export function StatusBar({ state }: { state: AppState }) {
  const status = state.statusbar;
  return (
    <div className="statusbar">
      <span
        className="dot"
        style={{
          width: 6,
          height: 6,
          background: status.token ? "var(--success)" : "var(--ink-3)",
        }}
      />
      <span>{status.token ?? "未选择 Token"}</span>
      <span>·</span>
      <span>
        {status.repos} 个仓库 / {status.forks} 个 Fork
      </span>
      <span className="spacer" />
      {state.progress ? (
        <span className="status-progress">
          <Spinner size={12} color="var(--accent)" />
          <span>
            {state.progress.text} {state.progress.label}
          </span>
          <span className="progress-track">
            <span
              className="progress-fill"
              style={{ width: `${state.progress.share * 100}%` }}
            />
          </span>
        </span>
      ) : null}
      <span>
        已选 {status.selected} · {status.concurrency} 并发
      </span>
    </div>
  );
}
