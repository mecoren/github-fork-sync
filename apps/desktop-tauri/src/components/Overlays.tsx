import { Icon } from "../icons";
import { dispatch } from "../ipc";
import type { AppState } from "../store";
import { Button } from "./primitives";

export function DialogOverlay({ state }: { state: AppState }) {
  const dialog = state.dialog;
  if (!dialog) return null;
  return (
    <div className="dialog-scrim" onMouseDown={(event) => event.stopPropagation()}>
      <div className="dialog">
        <div className="dialog-title">
          <Icon
            name={dialog.icon === "warning" ? "triangle-alert" : "git-fork"}
            size={20}
            color={dialog.danger ? "var(--danger)" : "var(--accent)"}
          />
          <span className="dialog-title-text">{dialog.title}</span>
        </div>
        <div className="dialog-body">{dialog.body}</div>
        <div className="dialog-actions">
          <Button
            label="取消"
            onClick={() => {
              void dispatch({ type: "closeDialog" });
            }}
          />
          <Button
            tone={dialog.danger ? "danger" : "accent"}
            label={dialog.confirmLabel}
            onClick={() => {
              void dispatch({ type: "confirmDialog" });
            }}
          />
        </div>
      </div>
    </div>
  );
}

export function ToastOverlay({ state }: { state: AppState }) {
  const toast = state.toast;
  if (!toast) return null;
  const icon =
    toast.kind === "success" ? "circle-check" : toast.kind === "error" ? "circle-x" : "info";
  const color =
    toast.kind === "success"
      ? "var(--success)"
      : toast.kind === "error"
        ? "var(--danger)"
        : "var(--accent)";
  return (
    <div className="toast">
      <Icon name={icon} size={14} color={color} />
      <span className="toast-text">{toast.text}</span>
    </div>
  );
}
