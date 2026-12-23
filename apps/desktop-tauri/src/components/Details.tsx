import type { PointerEvent as ReactPointerEvent } from "react";

import { Icon } from "../icons";
import { dispatch } from "../ipc";
import type { AppState } from "../store";
import type { DetailView } from "../types";
import { Button, useTooltip } from "./primitives";
import { statusColor } from "./RepoTable";

export function Details({
  state,
  onBeginDrag,
  onResetDrag,
}: {
  state: AppState;
  onBeginDrag: (event: ReactPointerEvent<HTMLDivElement>) => void;
  onResetDrag: () => void;
}) {
  const detail = state.detail;
  const busyCheck = state.flags.checking && detail?.statusKind === "checking";
  const busySync =
    state.flags.syncing && detail ? state.syncSet.has(detail.id) : false;
  const actionsDisabled = state.flags.checking || state.flags.syncing;

  return (
    <div className="details-inner" style={{ width: "100%", height: "100%" }}>
      {detail ? (
        <>
          <div
            className="splitter"
            onPointerDown={onBeginDrag}
            onDoubleClick={onResetDrag}
          >
            <span className="splitter-grip" />
          </div>
          <DetailsHeader detail={detail} />
          <div className="details-body">
            <div className="details-status">
              <span
                className="dot"
                style={{ width: 7, height: 7, background: statusColor(detail.statusKind) }}
              />
              <span>{detail.statusText}</span>
            </div>
            {detail.statusDetail ? (
              <div className="details-error">{detail.statusDetail}</div>
            ) : null}
            <div className="info-list">
              <InfoRow label="默认分支" value={detail.defaultBranch} />
              <InfoRow label="上游仓库" value={detail.parentFullName ?? "—"} />
              <InfoRow label="语言" value={detail.language ?? "—"} />
              <InfoRow label="Stars" value={String(detail.stars)} />
              <InfoRow label="最新提交" value={detail.latestCommit} />
            </div>
            {detail.homepage ? (
              <span
                className="details-homepage"
                onClick={() => {
                  void dispatch({ type: "openUrl", url: detail.homepage as string });
                }}
              >
                {detail.homepageLabel ?? detail.homepage}
              </span>
            ) : null}
          </div>
          <div className="details-footer">
            <div>
              <Button
                control="details-open"
                full
                icon="square-arrow-out-up-right"
                label="打开"
                tooltip="在浏览器中打开仓库"
                onClick={() => {
                  void dispatch({ type: "openUrl", url: detail.htmlUrl });
                }}
              />
            </div>
            <div>
              <Button
                control="details-check"
                full
                icon="refresh-cw"
                label="检查"
                busy={busyCheck}
                disabled={actionsDisabled}
                tooltip="检查此仓库的上游状态"
                onClick={() => {
                  void dispatch({ type: "checkOne", id: detail.id });
                }}
              />
            </div>
            <div>
              <Button
                control="details-sync"
                full
                tone="select"
                icon="git-fork"
                label="同步"
                busy={busySync}
                disabled={actionsDisabled}
                tooltip="同步此 Fork 的默认分支"
                onClick={() => {
                  void dispatch({ type: "syncOne", id: detail.id });
                }}
              />
            </div>
          </div>
        </>
      ) : (
        <div className="state state-canvas">
          <div className="empty-frame">
            <span className="state-tile tile-slate">
              <Icon name="inbox" size={18} />
            </span>
            <div className="state-title">选择仓库</div>
            <div className="state-hint">
              单击列表中的仓库查看详细信息、上游状态与操作。
            </div>
          </div>
        </div>
      )}
    </div>
  );
}

function DetailsHeader({ detail }: { detail: DetailView }) {
  return (
    <div className="details-header">
      <div className="frame-label">INSPECTOR</div>
      <div className="details-title-row">
        <span className={`repo-tile repo-tile-lg ${detail.fork ? "tile-blue" : "tile-slate"}`}>
          <Icon name={detail.fork ? "git-fork" : "book"} size={15} />
        </span>
        <span className="details-name">{detail.fullName}</span>
        <span className={`chip${detail.private ? " chip-private" : ""}`}>
          {detail.private ? "Private" : "Public"}
        </span>
      </div>
      <div className="details-description">
        {detail.description.length > 0 ? detail.description : "暂无描述"}
      </div>
      <div className="column" style={{ gap: 4 }}>
        <AddressRow
          label="上游仓库"
          text={detail.upstreamUrl ?? "—"}
          url={detail.upstreamUrl}
        />
        <AddressRow label="本项目" text={detail.htmlUrl} url={detail.htmlUrl} />
      </div>
    </div>
  );
}

function AddressRow({
  label,
  text,
  url,
}: {
  label: string;
  text: string;
  url: string | null;
}) {
  const tip = useTooltip(url);
  return (
    <div className="details-address-row">
      <span className="details-address-label">{label}</span>
      <span
        className={`details-address-value${url ? " link" : ""}`}
        {...(url ? tip : {})}
        onClick={() => {
          if (url) void dispatch({ type: "openUrl", url });
        }}
      >
        {text}
      </span>
    </div>
  );
}

function InfoRow({ label, value }: { label: string; value: string }) {
  return (
    <div className="info-row">
      <span className="info-label">{label}</span>
      <span className="info-value">{value}</span>
    </div>
  );
}
