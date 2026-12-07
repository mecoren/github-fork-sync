// 从 GPUI 使用的同一套 Lucide SVG 生成 Compose 图标路径表。
//
// Android 上 Compose 的资源系统不支持 SVG，因此不依赖 painterResource；
// 这里把 path/circle/rect/line/polyline 统一转成 SVG path 数据，运行时用
// Compose 的 PathParser 解析并绘制。窗口控制图标带 transform，直接手写。

import { readFileSync, readdirSync, writeFileSync, mkdirSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const scriptDir = dirname(fileURLToPath(import.meta.url));
const repoRoot = resolve(scriptDir, "../../..");
const sourceDir = join(repoRoot, "apps/desktop-egui/resources/icons");
const output = join(
  repoRoot,
  "apps/multi-compose/composeApp/src/commonMain/kotlin/ai/githubforksync/compose/theme/GfsIconData.kt",
);

const manual = {
  "window-minimize": ["M5 12h14"],
  "window-maximize": ["M5 5h14v14H5Z"],
  "window-restore": ["M9 5h10v10", "M5 9h10v10H5Z"],
  "window-close": ["M6 6l12 12", "M18 6L6 18"],
};

function attr(attrs, name) {
  const match = new RegExp(`${name}\\s*=\\s*(?:"([^"]*)"|'([^']*)')`).exec(attrs);
  return match ? (match[1] ?? match[2]) : null;
}

function num(attrs, name, fallback = 0) {
  const value = attr(attrs, name);
  return value == null ? fallback : Number.parseFloat(value);
}

function roundedRect(x, y, w, h, rx) {
  if (!rx) return `M${x} ${y}H${x + w}V${y + h}H${x}Z`;
  const ry = rx;
  return [
    `M${x + rx} ${y}`,
    `H${x + w - rx}`,
    `A${rx} ${ry} 0 0 1 ${x + w} ${y + ry}`,
    `V${y + h - ry}`,
    `A${rx} ${ry} 0 0 1 ${x + w - rx} ${y + h}`,
    `H${x + rx}`,
    `A${rx} ${ry} 0 0 1 ${x} ${y + h - ry}`,
    `V${y + ry}`,
    `A${rx} ${ry} 0 0 1 ${x + rx} ${y}`,
    "Z",
  ].join("");
}

function convertSvg(source) {
  const paths = [];
  for (const match of source.matchAll(/<path\b([^>]*?)\/?>/g)) {
    const d = attr(match[1], "d");
    if (d) paths.push(d);
  }
  for (const match of source.matchAll(/<circle\b([^>]*?)\/?>/g)) {
    const cx = num(match[1], "cx");
    const cy = num(match[1], "cy");
    const r = num(match[1], "r");
    paths.push(
      `M${cx - r} ${cy}a${r} ${r} 0 1 0 ${2 * r} 0a${r} ${r} 0 1 0 ${-2 * r} 0`,
    );
  }
  for (const match of source.matchAll(/<rect\b([^>]*?)\/?>/g)) {
    paths.push(
      roundedRect(
        num(match[1], "x"),
        num(match[1], "y"),
        num(match[1], "width"),
        num(match[1], "height"),
        num(match[1], "rx"),
      ),
    );
  }
  for (const match of source.matchAll(/<line\b([^>]*?)\/?>/g)) {
    paths.push(
      `M${num(match[1], "x1")} ${num(match[1], "y1")}L${num(match[1], "x2")} ${num(match[1], "y2")}`,
    );
  }
  for (const match of source.matchAll(/<polyline\b([^>]*?)\/?>/g)) {
    const points = (attr(match[1], "points") ?? "")
      .trim()
      .split(/\s+/)
      .filter(Boolean);
    if (points.length >= 2) {
      paths.push(`M${points[0]}L${points.slice(1).join("L")}`);
    }
  }
  for (const match of source.matchAll(/<ellipse\b([^>]*?)\/?>/g)) {
    const cx = num(match[1], "cx");
    const cy = num(match[1], "cy");
    const rx = num(match[1], "rx");
    const ry = num(match[1], "ry");
    paths.push(
      `M${cx - rx} ${cy}a${rx} ${ry} 0 1 0 ${2 * rx} 0a${rx} ${ry} 0 1 0 ${-2 * rx} 0`,
    );
  }
  return paths;
}

const names = readdirSync(sourceDir)
  .filter((name) => name.endsWith(".svg"))
  .map((name) => name.slice(0, -4))
  .sort();

const entries = [];
for (const name of names) {
  const paths = manual[name] ?? convertSvg(readFileSync(join(sourceDir, `${name}.svg`), "utf8"));
  if (paths.length === 0) {
    throw new Error(`icon ${name} produced no paths`);
  }
  entries.push([name, paths]);
}

const body = entries
  .map(([name, paths]) => {
    const data = paths.map((path) => `            "${path}",`).join("\n");
    return `    "${name}" to listOf(\n${data}\n    ),`;
  })
  .join("\n");

const kotlin = `// 由 scripts/gen-icons.mjs 生成，请勿手改。
package ai.githubforksync.compose.theme

internal val GfsIconPaths: Map<String, List<String>> = mapOf(
${body}
)
`;

mkdirSync(dirname(output), { recursive: true });
writeFileSync(output, kotlin, "utf8");
console.log(`wrote ${output} with ${entries.length} icons`);
