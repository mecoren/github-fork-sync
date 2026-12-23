import { Icon } from "../icons";
import { dispatch } from "../ipc";
import type { AppState } from "../store";
import { Button, Segmented } from "../components/primitives";

const DOCS_URL =
  "https://docs.github.com/en/rest/repos/repos#sync-a-fork-branch-with-the-upstream-repository";

export function SettingsPage({ state }: { state: AppState }) {
  const settings = state.settings;
  return (
    <div className="page">
      <div className="page-header">
        <div className="page-heading">
          <div className="page-eyebrow">SETTINGS</div>
          <div className="page-title">
            <span className="page-title-text">设置</span>
            <span className="page-subtitle">外观、字号、并发与关于信息</span>
          </div>
        </div>
      </div>
      <div className="canvas-fill">
        <div className="canvas-stack">
          <section className="canvas-group">
            <div className="frame-label">首选项</div>
            <div className="canvas-frame settings-frame">
              <div className="settings-row">
                <span className="repo-tile tile-blue">
                  <Icon name="contrast" size={16} />
                </span>
                <div className="settings-label-block">
                  <span className="settings-title">外观</span>
                  <span className="settings-hint">跟随系统或固定亮/暗主题</span>
                </div>
                <div className="settings-control">
                  <Segmented
                    control="theme-choice"
                    style="full"
                    options={[
                      {
                        id: "theme-seg-跟随系统",
                        label: "跟随系统",
                        icon: "monitor",
                        selected: settings.theme === "system",
                        onClick: () => {
                          void dispatch({ type: "setTheme", theme: "system" });
                        },
                      },
                      {
                        id: "theme-seg-亮",
                        label: "亮",
                        icon: "sun",
                        selected: settings.theme === "light",
                        onClick: () => {
                          void dispatch({ type: "setTheme", theme: "light" });
                        },
                      },
                      {
                        id: "theme-seg-暗",
                        label: "暗",
                        icon: "moon",
                        selected: settings.theme === "dark",
                        onClick: () => {
                          void dispatch({ type: "setTheme", theme: "dark" });
                        },
                      },
                    ]}
                  />
                </div>
              </div>

              <div className="settings-row">
                <span className="repo-tile tile-purple">
                  <Icon name="list" size={16} />
                </span>
                <div className="settings-label-block">
                  <span className="settings-title">字号缩放</span>
                  <span className="settings-hint">调整整个界面的字号与布局比例</span>
                </div>
                <div className="settings-control">
                  <Segmented
                    control="font-scale"
                    style="full"
                    options={[1, 1.1, 1.25].map((scale) => ({
                      id: `scale-seg-${Math.round(scale * 100)}%`,
                      label: `${Math.round(scale * 100)}%`,
                      selected: Math.abs(settings.fontScale - scale) < 0.001,
                      onClick: () => {
                        void dispatch({ type: "setFontScale", scale });
                      },
                    }))}
                  />
                </div>
              </div>

              <div className="settings-row">
                <span className="repo-tile tile-green">
                  <Icon name="git-fork" size={16} />
                </span>
                <div className="settings-label-block">
                  <span className="settings-title">并发数</span>
                  <span className="settings-hint">检查与同步时同时请求的仓库数量</span>
                </div>
                <div className="settings-control">
                  <Segmented
                    control="concurrency"
                    style="full"
                    options={[2, 4, 8].map((amount) => ({
                      id: `concurrency-seg-${amount}`,
                      label: String(amount),
                      selected: settings.concurrency === amount,
                      onClick: () => {
                        void dispatch({ type: "setConcurrency", amount });
                      },
                    }))}
                  />
                </div>
              </div>
            </div>
          </section>

          <section className="canvas-group">
            <div className="frame-label">关于本应用</div>
            <div className="canvas-frame about-frame">
              <span className="repo-tile tile-slate">
                <Icon name="git-fork" size={16} />
              </span>
              <div className="about-text">
                <span className="about-title">GitHub Fork 同步 {state.version}</span>
                <span className="about-subtitle">Rust + Tauri · WebView2 桌面应用</span>
              </div>
              <span className="spacer" />
              <Button
                control="open-docs"
                icon="square-arrow-out-up-right"
                label="GitHub API 文档"
                onClick={() => {
                  void dispatch({ type: "openUrl", url: DOCS_URL });
                }}
              />
            </div>
          </section>

          <div className="canvas-footer">
            GITHUB FORK SYNC · VERSION {state.version}
          </div>
        </div>
      </div>
    </div>
  );
}
