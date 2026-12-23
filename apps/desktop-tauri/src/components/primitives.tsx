import {
  memo,
  useCallback,
  useEffect,
  useLayoutEffect,
  useRef,
  useState,
  type CSSProperties,
  type MouseEvent as ReactMouseEvent,
  type ReactNode,
} from "react";

import { Icon, type IconKey } from "../icons";
import { playEnter, playIcon, prefersReducedMotion, registerIcon } from "../motion/iconMotion";

/* ---------- 图标（带悬浮动效包装） ---------- */

export function MovingIcon({
  control,
  icon,
  size = 14,
  color,
}: {
  control: string;
  icon: IconKey;
  size?: number;
  color?: string;
}) {
  const ref = useRef<HTMLSpanElement>(null);
  useEffect(() => {
    if (ref.current && registerIcon(control, ref.current, icon)) {
      playEnter(control);
    }
  }, [control, icon]);
  return (
    <span className="icon-motion" ref={ref}>
      <Icon name={icon} size={size} color={color} />
    </span>
  );
}

/* ---------- 提示气泡 ---------- */

interface TooltipState {
  text: string;
  rect: DOMRect;
}

let showTooltip: ((state: TooltipState | null) => void) | null = null;
let showTimer: number | undefined;
let hideTimer: number | undefined;
let lastHidden = 0;

function scheduleTooltip(text: string, element: HTMLElement): void {
  window.clearTimeout(showTimer);
  window.clearTimeout(hideTimer);
  const rect = element.getBoundingClientRect();
  const immediate = performance.now() - lastHidden < 300;
  showTimer = window.setTimeout(
    () => showTooltip?.({ text, rect }),
    immediate ? 0 : 500,
  );
}

function hideTooltip(): void {
  window.clearTimeout(showTimer);
  window.clearTimeout(hideTimer);
  hideTimer = window.setTimeout(() => {
    showTooltip?.(null);
    lastHidden = performance.now();
  }, 300);
}

export function useTooltip(text?: string | null) {  const ref = useRef<HTMLElement | null>(null);
  const enter = useCallback(
    (event: ReactMouseEvent<HTMLElement>) => {
      if (!text) return;
      ref.current = event.currentTarget;
      scheduleTooltip(text, event.currentTarget);
    },
    [text],
  );
  const leave = useCallback(() => {
    if (!text) return;
    hideTooltip();
  }, [text]);
  return { onMouseEnter: enter, onMouseLeave: leave, onMouseDown: leave };
}

export function TooltipLayer() {
  const [state, setState] = useState<TooltipState | null>(null);
  const ref = useRef<HTMLDivElement>(null);
  useEffect(() => {
    showTooltip = setState;
    return () => {
      showTooltip = null;
    };
  }, []);
  useLayoutEffect(() => {
    if (!state || !ref.current) return;
    const element = ref.current;
    const width = element.offsetWidth;
    const height = element.offsetHeight;
    const maxX = window.innerWidth - width - 4;
    const below = state.rect.bottom + 12;
    const above = state.rect.top - 12 - height;
    const fitsBelow = below + height <= window.innerHeight - 4;
    element.style.left = `${Math.min(Math.max(state.rect.left, 4), Math.max(4, maxX))}px`;
    element.style.top = `${fitsBelow ? below : Math.max(4, above)}px`;
    element.style.visibility = "visible";
  }, [state]);
  if (!state) return null;
  return (
    <div className="tooltip" ref={ref} style={{ visibility: "hidden" }}>
      {state.text}
    </div>
  );
}

/* ---------- 基础部件 ---------- */

export function Dot({ color, size }: { color: string; size: number }) {
  return <span className="dot" style={{ width: size, height: size, background: color }} />;
}

export function Spinner({ size = 16, color = "currentColor" }: { size?: number; color?: string }) {
  const stroke = Math.max(1, Math.round(size * 0.08));
  const radius = (size - stroke) / 2;
  const dot = radius * 0.34;
  const orbit = radius * 0.42;
  const center = size / 2;
  return (
    <svg className="spin" width={size} height={size} viewBox={`0 0 ${size} ${size}`}>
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

export function Checkbox({
  checked,
  indeterminate,
  onClick,
}: {
  checked: boolean;
  indeterminate?: boolean;
  onClick: (event: ReactMouseEvent<HTMLButtonElement>) => void;
}) {
  const active = checked || Boolean(indeterminate);
  return (
    <button
      className={`checkbox${active ? " active" : ""}`}
      onClick={onClick}
      aria-checked={checked}
      role="checkbox"
    >
      {checked ? (
        <Icon name="check" size={Math.max(9, 11)} color="var(--on-accent)" />
      ) : indeterminate ? (
        <span className="checkbox-bar" />
      ) : null}
    </button>
  );
}

/* ---------- 按钮 ---------- */

export type Tone = "plain" | "accent" | "danger" | "ghost" | "select";

export interface ButtonProps {
  id?: string;
  control?: string;
  tone?: Tone;
  icon?: IconKey;
  label?: string;
  children?: ReactNode;
  busy?: boolean;
  disabled?: boolean;
  square?: boolean;
  full?: boolean;
  tooltip?: string;
  ariaLabel?: string;
  onClick?: (event: ReactMouseEvent<HTMLButtonElement>) => void;
  className?: string;
  style?: CSSProperties;
}

export const Button = memo(function Button({
  control,
  tone = "plain",
  icon,
  label,
  children,
  busy,
  disabled,
  square,
  full,
  tooltip,
  ariaLabel,
  onClick,
  className,
  style,
}: ButtonProps) {
  const tip = useTooltip(tooltip);
  const hover = control
    ? {
        onMouseEnter: (event: ReactMouseEvent<HTMLButtonElement>) => {
          tip.onMouseEnter(event);
          playIcon(control);
        },
      }
    : {};
  return (
    <button
      className={`btn btn-${tone}${square ? " square" : ""}${full ? " full" : ""}${
        className ? ` ${className}` : ""
      }`}
      disabled={disabled}
      onClick={onClick}
      aria-label={ariaLabel ?? label}
      style={style}
      {...tip}
      {...hover}
    >
      {tone === "plain" ? <span className="control-edge" /> : null}
      {busy ? (
        <Spinner size={16} />
      ) : icon ? (
        <MovingIcon control={control ?? `icon-${icon}`} icon={icon} size={14} />
      ) : null}
      {label ? <span>{label}</span> : null}
      {children}
    </button>
  );
});

/* ---------- 分段控件 ---------- */

export interface SegmentOption {
  id: string;
  label: string;
  icon?: IconKey;
  count?: number;
  selected: boolean;
  onClick: () => void;
}

export type SegmentStyle = "full" | "withoutCounts" | "icons";

export function Segmented({
  control,
  style: segmentStyle,
  options,
}: {
  control: string;
  style: SegmentStyle;
  options: SegmentOption[];
}) {
  const trackRef = useRef<HTMLDivElement>(null);
  const itemRefs = useRef<(HTMLDivElement | null)[]>([]);
  const pillRef = useRef<HTMLDivElement>(null);
  const [pill, setPill] = useState<{ left: number; width: number } | null>(null);
  const previous = useRef<{ left: number; width: number } | null>(null);
  const previousSelected = useRef<number>(-1);
  const selected = options.findIndex((option) => option.selected);
  const signature =
    options
      .map((option) => `${option.id}:${option.label}:${option.count ?? ""}:${option.selected ? 1 : 0}`)
      .join("|") + segmentStyle;

  const measure = useCallback(() => {
    const track = trackRef.current;
    const item = itemRefs.current[selected];
    if (!track || !item) return;
    const trackRect = track.getBoundingClientRect();
    const itemRect = item.getBoundingClientRect();
    const next = { left: itemRect.left - trackRect.left, width: itemRect.width };
    const old = previous.current;
    const changedSelection = previousSelected.current !== selected;
    previousSelected.current = selected;
    previous.current = next;
    if (
      old &&
      changedSelection &&
      !prefersReducedMotion() &&
      (old.left !== next.left || old.width !== next.width)
    ) {
      const element = pillRef.current;
      if (element) {
        element.animate(
          [
            { left: `${old.left - 1}px`, width: `${old.width + 2}px` },
            { left: `${next.left - 1}px`, width: `${next.width + 2}px` },
          ],
          { duration: 250, easing: "cubic-bezier(0.33, 0, 0.1, 1)" },
        );
      }
    }
    setPill((prev) =>
      prev && prev.left === next.left && prev.width === next.width ? prev : next,
    );
  }, [selected]);

  useLayoutEffect(() => {
    measure();
    const observer = new ResizeObserver(() => measure());
    if (trackRef.current) observer.observe(trackRef.current);
    for (const item of itemRefs.current) {
      if (item) observer.observe(item);
    }
    return () => observer.disconnect();
  }, [measure, signature]);

  return (
    <div className="segmented" ref={trackRef} id={`segmented:${control}`}>
      {pill ? (
        <div
          className="segment-pill"
          ref={pillRef}
          style={{ left: pill.left - 1, width: pill.width + 2 }}
        >
          <div className="segment-pill-face" />
        </div>
      ) : null}
      {options.map((option, index) => (
        <Segment
          key={option.id}
          control={control}
          index={index}
          option={option}
          style={segmentStyle}
          fallback={pill === null && option.selected}
          onRef={(element) => {
            itemRefs.current[index] = element;
          }}
        />
      ))}
    </div>
  );
}

function Segment({
  control,
  index,
  option,
  style: segmentStyle,
  fallback,
  onRef,
}: {
  control: string;
  index: number;
  option: SegmentOption;
  style: SegmentStyle;
  fallback: boolean;
  onRef: (element: HTMLDivElement | null) => void;
}) {
  const iconOnly = segmentStyle === "icons";
  const showsCount = segmentStyle === "full";
  const tipText =
    option.count !== undefined && !showsCount
      ? `${option.label} ${option.count}`
      : option.label;
  const tip = useTooltip(segmentStyle !== "full" ? tipText : null);
  const optionControl = `${control}:${index}`;
  return (
    <div
      ref={onRef}
      className={`segment${option.selected ? " selected" : ""}${iconOnly ? " icon-only" : ""}`}
      style={fallback ? { background: "var(--control-checked)" } : undefined}
      onClick={option.onClick}
      onMouseEnter={(event) => {
        tip.onMouseEnter(event);
        if (!option.selected) playIcon(optionControl);
      }}
      onMouseLeave={tip.onMouseLeave}
    >
      {option.icon ? (
        <MovingIcon
          control={optionControl}
          icon={option.icon}
          size={14}
          color={option.selected ? "var(--ink)" : "var(--ink-2)"}
        />
      ) : null}
      {!iconOnly ? <span>{option.label}</span> : null}
      {option.count !== undefined && showsCount ? (
        <span className="segment-count">{option.count}</span>
      ) : null}
    </div>
  );
}

/* ---------- 文本输入 ---------- */

export function TextField({
  value,
  onChange,
  placeholder,
  masked,
  onToggleMask,
  ariaLabel,
}: {
  value: string;
  onChange: (value: string) => void;
  placeholder: string;
  masked?: boolean;
  onToggleMask?: () => void;
  ariaLabel: string;
}) {
  const [focused, setFocused] = useState(false);
  const filled = value.trim().length > 0;
  const actions = (masked !== undefined ? 1 : 0) + (filled ? 1 : 0);
  const rightPadding = 10 + actions * 22;
  return (
    <div className={`input-face${filled ? " filled" : ""}${focused ? " focused" : ""}`}>
      <input
        type={masked ? "password" : "text"}
        value={value}
        aria-label={ariaLabel}
        onFocus={() => setFocused(true)}
        onBlur={() => setFocused(false)}
        onChange={(event) => onChange(event.target.value)}
        style={{ paddingLeft: 10, paddingRight: rightPadding }}
      />
      {!filled ? (
        <span className="input-placeholder" style={{ left: 10, right: 34 }}>
          {placeholder}
        </span>
      ) : null}
      <span className="input-actions">
        {masked !== undefined ? (
          <button
            className="input-action"
            aria-label={masked ? "显示 Token" : "隐藏 Token"}
            onClick={() => onToggleMask?.()}
          >
            <Icon name={masked ? "eye" : "eye-off"} size={14} />
          </button>
        ) : null}
        {filled ? (
          <button className="input-action" aria-label="清除" onClick={() => onChange("")}>
            <Icon name="circle-x" size={14} />
          </button>
        ) : null}
      </span>
      {focused ? (
        <span className="input-edge" style={{ height: 2 }} />
      ) : filled ? (
        <span className="input-edge" style={{ height: 1 }} />
      ) : (
        <span className="input-edge control" />
      )}
    </div>
  );
}
