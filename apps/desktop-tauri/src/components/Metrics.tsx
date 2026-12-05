import type { AppState } from "../store";
import { Dot } from "./primitives";

export function Metrics({ state }: { state: AppState }) {
  const metrics = state.metrics;
  return (
    <div className="metrics">
      <Metric
        label="仓库总数"
        value={metrics.repos}
        hint="已加载到本地的仓库"
        color="var(--ink)"
        divided={false}
      />
      <Metric
        label="Fork 数"
        value={metrics.forks}
        hint="可检查与同步的 Fork"
        color="var(--accent)"
        divided
      />
      <Metric
        label="落后上游"
        value={metrics.behind}
        hint="默认分支落后于上游"
        color="var(--warning)"
        divided
      />
      <Metric
        label="已选 Fork"
        value={metrics.selected}
        hint="将参与批量同步"
        color="var(--accent)"
        divided
      />
    </div>
  );
}

function Metric({
  label,
  value,
  hint,
  color,
  divided,
}: {
  label: string;
  value: number;
  hint: string;
  color: string;
  divided: boolean;
}) {
  return (
    <div className={`metric${divided ? " divided" : ""}`}>
      <div className="metric-label">
        <Dot color={color} size={6} />
        <span>{label}</span>
      </div>
      <div className="metric-value">{value}</div>
      <div className="metric-hint">{hint}</div>
    </div>
  );
}
