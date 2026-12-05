# 需求文档：Tauri 桌面端（与 GPUI 端 1:1 对等）

## 1. 需求理解

在保持现有 GPUI 桌面端（`apps/desktop-gpui`）不变更行为与视觉的前提下，新增一个 Tauri 桌面端（`apps/desktop-tauri`）：功能、UI 样式、交互逻辑与 GPUI 端完全对等，技术栈为 2026-12 最新稳定版本，性能不低于 GPUI 端，并遵循仓库现有架构与工程约定。

## 2. 目标

1. **视觉 1:1**：配色、组件尺寸、间距、字体、阴影、圆角、动效曲线与时长与 GPUI 端一致。
2. **功能 1:1**：页面、筛选/搜索/排序、虚拟表格（列拖宽/换位/隐藏/自适应/右键菜单）、详情栏、Token 管理、设置、键盘快捷键、CLI 参数、fixture 演示、窗口状态持久化、Mica/不透明窗口行为全部等价。
3. **行为 1:1**：筛选/排序/状态推导/文案/错误口径/toast/进度/异步事件批处理/会话失效逻辑与 GPUI 端完全一致。
4. **性能**：release 构建下实测启动、帧率、交互延迟、内存，与 GPUI 端对比并给出报告；内存/冷启动若因 WebView2 架构略差，如实报告差距与优化项，其余指标严格不低于 GPUI。
5. **架构兼容**：跨端逻辑下沉 `crates/gfs-session`，两个端共用；不复制后端代码；README/PRD 同步。

## 3. 非目标

- 不引入安装包、自动更新、代码签名（保持便携 exe）。
- 不做跨平台（仍仅 Windows 10/11 x64）。
- 不使用 Tauri 3 预览版。
- 不修改 GPUI 端的视觉与功能（仅允许行为不变的重构）。

## 4. 技术决策（默认值，计划批准即生效）

| 项 | 决策 | 理由 |
|---|---|---|
| 前端框架 | React 19 + TypeScript + Vite + pnpm，纯手写 CSS | 官方模板主流栈；样式可控，便于 1:1 |
| 状态机共享 | 新建 `crates/gfs-session`，GPUI 改为薄适配层 | AGENTS.md：各端不得重复实现功能逻辑 |
| 运行时数据 | 与 GPUI 共享 `%APPDATA%\github-fork-sync`、`%LOCALAPPDATA%\github-fork-sync\logs` | 「数据处理行为一致」的最强语义；两版可互换 |
| 性能口径 | 实测报告；WebView2 固有差距据实说明，其余指标不劣于 GPUI | 多进程 WebView 架构存在客观成本 |
| Tauri 版本 | `tauri = "2"`（最新稳定 2.13.x，实现时锁定） | 3.0 仍为里程碑，不用于生产 |

## 5. 约束

| 约束 | 说明 |
|---|---|
| 单一 workspace / 单一 lockfile | `apps/desktop-tauri/src-tauri` 作为 workspace 成员；根 `cargo run/build/test` 默认仍作用于 GPUI 端 |
| 产物 | `target/release/github-fork-sync-tauri.exe`，可独立运行；依赖系统 WebView2 |
| 对外契约 | 窗口标题、CLI（`--theme/--fixture/--opaque-window/--page`）、设置/日志/Token 路径、文案与 GPUI 一致（设置页「关于」副标题除外，见已知差异） |
| 命名 | 标识符/文件名英文；复杂逻辑中文注释 |
| 构建命令 | README 中每条命令真实可执行并经验证；Tauri 端需 Node 24/pnpm/WebView2 |
| 验证产物 | 截图/差异图/基准数据只放 `/.screenshots/`，不入库 |

## 6. 验收标准

1. `cargo fmt --check`、`cargo clippy --workspace --all-targets`、`cargo test --workspace` 全部通过。
2. `pnpm -C apps/desktop-tauri run typecheck` 与 `run build` 通过；`pnpm tauri build` 与 `cargo build --release -p github-fork-sync-tauri` 均产出可运行 exe。
3. 两版在 1180×760、相同设置下 fixture 模式逐状态截图：非文本区域逐像素一致；文本区域并排评审无明显差异。
4. PRD 功能矩阵逐项通过（两版行为一致）。
5. 性能报告给出四项指标实测值与结论。
6. README 已包含两个应用的启动/开发/编译/检查/生产构建命令与前置条件；AGENTS.md 已知边界已更新。

## 7. 已知差异（接受并记录）

1. Windows 11「贴靠布局」浮出：GPUI 通过原生 `WM_NCHITTEST`（HTMAXBUTTON）获得，Tauri 自绘标题栏无法复现；拖动、双击最大化、Aero Snap 保留。
2. 文本抗锯齿/字形渲染差异（同字体、不同渲染器），仅影响文本区域。
3. WebView2 运行时依赖与多进程内存/冷启动固有成本。
4. 设置页「关于」副标题改为 Tauri 文案，避免事实错误。
