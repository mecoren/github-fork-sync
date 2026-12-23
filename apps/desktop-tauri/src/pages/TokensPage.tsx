import { Icon } from "../icons";
import { dispatch } from "../ipc";
import { tokenForm, useTokenForm } from "../formStore";
import type { AppState } from "../store";
import { Button, TextField } from "../components/primitives";

export function TokensPage({ state }: { state: AppState }) {
  const form = useTokenForm();
  const editing = state.form?.editing ?? false;
  return (
    <div className="page">
      <div className="page-header">
        <div className="page-heading">
          <div className="page-eyebrow">TOKENS</div>
          <div className="page-title">
            <span className="page-title-text">令牌</span>
            <span className="page-subtitle">
              Token 使用当前 Windows 用户的 DPAPI 加密保存在本机
            </span>
          </div>
        </div>
      </div>
      <div className="canvas-fill">
        <div className="canvas-stack">
          <section className="canvas-group">
            <div className="frame-label">{editing ? "编辑 Token" : "新增 Token"}</div>
            <div className="canvas-frame canvas-frame-card">
              <div className="field-row">
                <div className="field name">
                  <span className="field-label">名称</span>
                  <TextField
                    value={form.name}
                    onChange={(name) => tokenForm.set({ name })}
                    placeholder="名称"
                    ariaLabel="名称"
                  />
                </div>
                <div className="field token">
                  <span className="field-label">Token</span>
                  <TextField
                    value={form.value}
                    onChange={(value) => tokenForm.set({ value })}
                    placeholder="Token（ghp_…）"
                    masked={form.masked}
                    onToggleMask={() => tokenForm.set({ masked: !form.masked })}
                    ariaLabel="Token"
                  />
                </div>
              </div>
              <div className="form-footer">
                <span className="form-hint">
                  建议使用仅授予 repo、workflow 权限的 fine-grained 或 classic token。
                </span>
                <div className="toolbar-actions">
                  <Button
                    control="save-token"
                    tone="accent"
                    icon="check"
                    label={editing ? "保存修改" : "保存 Token"}
                    onClick={() => {
                      void dispatch({
                        type: "saveToken",
                        name: form.name,
                        value: form.value,
                      });
                    }}
                  />
                  {editing ? (
                    <Button
                      label="取消"
                      onClick={() => {
                        void dispatch({ type: "cancelEditToken" });
                      }}
                    />
                  ) : null}
                </div>
              </div>
            </div>
          </section>

          <section className="canvas-group">
            <div className="frame-label">
              已保存的 Token（{state.vault.tokens.length}）
            </div>
            <div className="canvas-frame canvas-frame-card">
              {state.vault.tokens.length === 0 ? (
                <div className="token-empty">还没有保存任何 Token。</div>
              ) : (
                <div className="token-list">
                  {state.vault.tokens.map((token) => {
                    const active = state.vault.activeId === token.id;
                    const revealed = state.revealed?.id === token.id;
                    return (
                      <div
                        key={token.id}
                        className={`token-card${active ? " active" : ""}`}
                      >
                        <span
                          className={`repo-tile repo-tile-lg ${
                            active ? "tile-indigo" : "tile-slate"
                          }`}
                        >
                          <Icon name="key-round" size={14} />
                        </span>
                        <span className="token-name">{token.name}</span>
                        <span className="token-value">
                          {revealed ? state.revealed?.value : token.masked}
                        </span>
                        {active ? <span className="token-current">当前</span> : null}
                        {!active ? (
                          <Button
                            label="设为当前"
                            onClick={() => {
                              void dispatch({ type: "activateToken", id: token.id });
                            }}
                          />
                        ) : null}
                        <Button
                          tone="ghost"
                          square
                          control={`reveal-${token.id}`}
                          icon={revealed ? "eye-off" : "eye"}
                          onClick={() => {
                            void dispatch({ type: "toggleRevealedToken", id: token.id });
                          }}
                        />
                        <Button
                          tone="ghost"
                          square
                          control={`edit-${token.id}`}
                          icon="pencil"
                          tooltip="编辑"
                          onClick={() => {
                            void dispatch({ type: "editToken", id: token.id });
                          }}
                        />
                        <Button
                          tone="ghost"
                          square
                          control={`delete-${token.id}`}
                          icon="trash"
                          tooltip="删除"
                          onClick={() => {
                            void dispatch({ type: "openDeleteToken", id: token.id });
                          }}
                        />
                      </div>
                    );
                  })}
                </div>
              )}
            </div>
          </section>

          <div className="comment-card">
            <span className="comment-pin">
              <span className="comment-avatar tile-indigo">
                <Icon name="key-round" size={11} />
              </span>
            </span>
            <div className="comment-main">
              <div className="comment-head">
                <span className="comment-author">本地加密</span>
                <span className="comment-meta">DPAPI</span>
              </div>
              <div className="comment-body">
                Token 仅以密文保存在 %APPDATA%\github-fork-sync\tokens.dat，所有请求只发送给
                api.github.com。
              </div>
            </div>
          </div>
        </div>
      </div>
    </div>
  );
}
