// 从 gpui-kit-assets 的 Lucide 资源生成前端内联图标，保证两个端使用同一份
// SVG path（stroke 宽度、圆角、填充与 GPUI 一致）。
//
// 用法：node scripts/gen-icons.mjs <gpui-kit-assets 目录>
// 生成结果提交到 src/icons.tsx，不在构建期依赖 Rust registry。

import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const names = [
  "git-fork",
  "search",
  "contrast",
  "window-minimize",
  "window-maximize",
  "window-restore",
  "window-close",
  "menu",
  "chevron-down",
  "chevron-up",
  "chevron-right",
  "list",
  "arrow-down",
  "arrow-up",
  "check",
  "circle-alert",
  "panel-right",
  "refresh-cw",
  "key-round",
  "inbox",
  "book",
  "square-arrow-out-up-right",
  "info",
  "circle-check",
  "circle-x",
  "triangle-alert",
  "sort-ascending",
  "sort-descending",
  "eye-off",
  "eye",
  "move-horizontal",
  "columns-3",
  "rotate-ccw",
  "pencil",
  "trash",
  "copy",
  "check-check",
  "monitor",
  "sun",
  "moon",
  "settings",
];

const root = process.argv[2];
if (!root) {
  console.error("usage: node scripts/gen-icons.mjs <gpui-kit-assets dir>");
  process.exit(1);
}

const stroke = {};
const filled = {};

for (const name of names) {
  const svg = readFileSync(join(root, "assets", "icons", `${name}.svg`), "utf8");
  const inner = svg
    .replace(/^[\s\S]*?<svg[^>]*>/, "")
    .replace(/<\/svg>\s*$/, "")
    .trim();
  const isStroke = /stroke="currentColor"/.test(svg);
  if (isStroke) {
    stroke[name] = inner;
  } else {
    filled[name] = inner
      .replace(/fill="#[0-9a-fA-F]{3,8}"/g, 'fill="currentColor"')
      .replace(/fill="none"/g, 'fill="none"');
  }
}

const quote = (value) => JSON.stringify(value);
const renderMap = (map) =>
  Object.entries(map)
    .map(([key, value]) => `  ${quote(key)}: ${quote(value)},`)
    .join("\n");

const out = `// 由 scripts/gen-icons.mjs 从 gpui-kit-assets 0.11.0（Lucide 1.43.0）生成，勿手改。
// 内联 SVG 与 GPUI 端使用同一份路径数据；尺寸由调用方按 GPUI 的 size 规则设置。
import type { CSSProperties } from "react";

const STROKE: Record<string, string> = {
${renderMap(stroke)}
};

const FILLED: Record<string, string> = {
${renderMap(filled)}
};

export type IconKey = string;

export function Icon({
  name,
  size = 14,
  color,
  className,
  style,
}: {
  name: IconKey;
  size?: number | string;
  color?: string;
  className?: string;
  style?: CSSProperties;
}) {
  const stroke = STROKE[name];
  const filled = FILLED[name];
  if (stroke !== undefined) {
    return (
      <svg
        width={size}
        height={size}
        viewBox="0 0 24 24"
        fill="none"
        stroke={color ?? "currentColor"}
        strokeWidth={2}
        strokeLinecap="round"
        strokeLinejoin="round"
        className={className}
        style={style}
        dangerouslySetInnerHTML={{ __html: stroke }}
      />
    );
  }
  if (filled !== undefined) {
    return (
      <svg
        width={size}
        height={size}
        viewBox="0 0 24 24"
        fill={color ?? "currentColor"}
        className={className}
        style={style}
        dangerouslySetInnerHTML={{ __html: filled }}
      />
    );
  }
  return null;
}
`;

writeFileSync(join(process.cwd(), "src", "icons.tsx"), out);
console.log(`wrote src/icons.tsx (${Object.keys(stroke).length} stroke, ${Object.keys(filled).length} filled)`);
