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
        <div className="page-title">
          <span className="page-title-text">令牌</span>
          <span className="page-subtitle">
            Token 使用当前 Windows 用户的 DPAPI 加密保存在本机
          </span>
        </div>
      </div>
      <div className="scroll-page">
        <div className={`token-add-card${editing ? " editing" : ""}`}>
          <div className="card-title-row">
            <Icon name="key-round" size={20} color="var(--accent)" />
            <span className="card-title">{editing ? "编辑 Token" : "添加 Token"}</span>
          </div>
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

        <div className="token-list-label">
          已保存的 Token（{state.vault.tokens.length}）
        </div>
        {state.vault.tokens.map((token) => {
          const active = state.vault.activeId === token.id;
          const revealed = state.revealed?.id === token.id;
          return (
            <div key={token.id} className={`token-card${active ? " active" : ""}`}>
              <span
                className="dot"
                style={{
                  width: 8,
                  height: 8,
                  background: active ? "var(--success)" : "var(--ink-3)",
                }}
              />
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
        {state.vault.tokens.length === 0 ? (
          <div className="token-empty">还没有保存任何 Token。</div>
        ) : null}
        <div className="token-note">
          Token 仅以密文保存在 %APPDATA%\github-fork-sync\tokens.dat，所有请求只发送给
          api.github.com。
        </div>
      </div>
    </div>
  );
}
