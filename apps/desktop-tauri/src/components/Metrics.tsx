import type { AppState } from "../store";
import { Icon, type IconKey } from "../icons";

/* 画布带里的主视觉：被选中的巨型数字 + 三枚属性字段。
   一屏只允许一个选框 / 一支光标，因此这里集中承担本页的 Figma 画布语法。 */
export function Metrics({ state }: { state: AppState }) {
  const metrics = state.metrics;
  const hasRepos = metrics.repos > 0;
  return (
    <section className="canvas-band" aria-label="仓库概览">
      <div className="frame-label">仓库概览</div>
      <div className="canvas-frame">
        <div className="frame-body">
          <div className="hero-metric">
            <div className="hero-label">
              <span
                className="dot"
                style={{ width: 6, height: 6, background: "var(--warning)" }}
              />
              <span>落后上游</span>
            </div>
            <div className={`selection${hasRepos ? "" : " selection-muted"}`}>
              <span className="hero-value">{metrics.behind}</span>
              <span className="selection-handle tl" />
              <span className="selection-handle tr" />
              <span className="selection-handle bl" />
              <span className="selection-handle br" />
              <span className="dimension-tag">
                {metrics.behind} / {metrics.repos}
              </span>
              {hasRepos ? (
                <span className="peer-cursor" aria-hidden="true">
                  <svg width="16" height="16" viewBox="0 0 18 18">
                    <path
                      d="M2.5 1.5 L2.5 15.2 L6.3 11.6 L8.9 16.6 L11.4 15.4 L8.8 10.4 L13.8 10.4 Z"
                      fill="var(--cursor-purple)"
                      stroke="#ffffff"
                      strokeWidth="1.5"
                      strokeLinejoin="round"
                    />
                  </svg>
                  <span className="peer-name">你</span>
                </span>
              ) : null}
            </div>
          </div>
          <div className="metric-fields">
            <MetricField
              label="仓库总数"
              value={metrics.repos}
              hint="已加载到本地的仓库"
              icon="book"
              tone="tile-blue"
            />
            <MetricField
              label="Fork 数"
              value={metrics.forks}
              hint="可检查与同步的 Fork"
              icon="git-fork"
              tone="tile-purple"
            />
            <MetricField
              label="已选 Fork"
              value={metrics.selected}
              hint="将参与批量同步"
              icon="check"
              tone="tile-indigo"
            />
          </div>
        </div>
      </div>
    </section>
  );
}

function MetricField({
  label,
  value,
  hint,
  icon,
  tone,
}: {
  label: string;
  value: number;
  hint: string;
  icon: IconKey;
  tone: string;
}) {
  return (
    <div className="metric-field">
      <div className="metric-field-head">
        <span className={`metric-field-icon ${tone}`}>
          <Icon name={icon} size={11} />
        </span>
        <span className="metric-field-label">{label}</span>
      </div>
      <div className="metric-field-value">{value}</div>
      <div className="metric-field-hint">{hint}</div>
    </div>
  );
}
