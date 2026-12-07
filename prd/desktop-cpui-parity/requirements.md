# GitHub Fork 同步 · CPUI 桌面端需求

## 1. 背景与目标

在 `apps/desktop-gpui`（GPUI Kit 0.11）之外新增 `apps/desktop-cpui`，以 CPUI 0.1.4
（2026-12-06 发布，CPU 立即模式渲染，Apache-2.0）实现功能、视觉、交互 1:1 对等。

- 视觉基准：`apps/desktop-gpui/src/theme.rs`、`resources/theme.json` 与 `ui/*`。
- 功能基准：`crates/gfs-state`（与 egui/Dioxus/Slint/Flutter 同源的 UI 无关状态机，
  含筛选/排序/菜单/表格布局/Token/设置/Toast/对话框/快捷键）。
- 不修改 GPUI 基线与其它端；新端只做呈现与交互适配。
- 性能不低于 GPUI：启动、空闲、500 行滚动、输入延迟与内存。

## 2. 技术栈与硬约束

- Rust 1.100.0（根 `rust-toolchain.toml`）；CPUI `=0.1.4`，CPU 渲染、无 GPU/WebView。
- 单一 Cargo workspace、单一 `Cargo.lock`；`default-members` 仍为 GPUI。
- 产物：`target/{debug,release,quick}/github-fork-sync-cpui.exe`。
- 包名 `github-fork-sync-cpui`，lib `github_fork_sync_cpui`，目录 `apps/desktop-cpui`。
- 共享 `%APPDATA%\github-fork-sync\settings.json`、`tokens.dat` 与日志目录。
- CLI 契约不变：`--theme dark|light`、`--fixture`、`--opaque-window`、
  `--page repos|tokens|settings`；预留 `--stats` / `--screenshot`（本轮未实现，见验收记录）。

### 2.1 CPUI 补丁

CPUI 0.1.4 的 `TextInput::bare()` 仅 crate 内可见，无法在自绘 GPUI 等价输入框外壳中
复用 IME/撤销/选区。按仓库既有 `egui_glow`、`iced_graphics` 的 vendor 先例，在
`vendor/cpui` 锁定 0.1.4 并做最小补丁：

- `bare()` 公开；
- `bare` 模式保留完整 32px 高度与垂直居中，只去掉边框和水平内边距，保证整框可点击。

补丁不改变框架行为；升级 CPUI 时必须重新应用并重跑视觉矩阵。

## 3. 功能需求

与 GPUI 端逐项一致：

### 3.1 窗口与外壳

- 1180×760，最小 980×640；恢复上次位置/尺寸/最大化；400ms 防抖保存；关闭前保存。
- 无系统标题栏；48px 自绘标题栏：品牌图标 24、标题 14、“GitHub Fork 同步”、
  Token 名 12、搜索框（clamp(30%,180,480)×32、Ctrl+F 提示）、主题按钮、46×32
  最小化/最大化/关闭；拖动、双击最大化。
- 导航 184/48px，三项，36px 项高、4px gap、3×16 指示条 220ms、底部 Token 菜单。
- 状态栏 px16/pt6/pb8、12px、Token 点 6、进度条 120×3。
- Mica 在 Win11 22H2+ 可用且未传 `--opaque-window` 时尝试；否则不透明 `window-bg`。
- 系统深浅色、减少动态效果、字体缩放 0.8–1.5（只缩放文字，不缩放布局）。

### 3.2 仓库页

- 页头 32px、指标带 78px（4 等分，22px Display 330 数字）。
- 工具栏 48px：Fork/全部、状态筛选+计数、检查、同步选中(N)、详情开关；
  <980×scale 时操作降级为 32×32 图标。
- 虚拟表格：表头 52px 两行、行 30px；固定选择 36 + 名称 280(180–900)；
  其余列（状态 130、最新提交 110、描述 240、主页 110）水平滚动。
- 列宽拖动、双击适配、拖动排序、隐藏/显示、auto/full/reset，全部持久化。
- 表头/行右键菜单与子菜单、复制组、4px 列边缘热区、2px 指示线、拖动 ghost。
- 单元格：三态复选框 16px、Fork/Book 图标 16、状态点 7、相对时间、主页链接、
  详情选中 accent@0.15 + 3px 左条、同步选中 hover。
- 详情栏：默认 348，clamp 300–560 且保留固定列+200px；200ms 过渡，
  拖动 0ms；8px splitter、2×32 grip、双击复位；头部/滚动正文/错误框/三按钮。
- 空态：无 Token、加载中、筛选后无仓库。

### 3.3 检查/同步

- 检查可见 Fork 或单个仓库；并发 2/4/8；逐行状态、进度事件、完成 Toast。
- 批量同步仅选中 Fork；确认对话框；结果 updated/latest/conflict/failed 映射；
  失败详情可复制；旧 session 事件不得覆盖新数据。

### 3.4 Token 页

- 多 Token：新增/编辑/删除/切换；名称≤40；掩码显示（前 4 + •••• + 后 3）。
- DPAPI 持久化；删除确认；切换 Token 清空仓库并重新加载。
- 显示/隐藏、当前徽标、隐私说明。

### 3.5 设置页

- 外观 System/Light/Dark；字号 100/110/125%；并发 2/4/8；关于与 GitHub API 文档。
- 共享 `gfs-settings`。

### 3.6 键盘

- Ctrl+F、`/` 聚焦搜索；Ctrl+B 折叠导航；Ctrl+1/2/3 切页；
  Ctrl+A 全选可见；Ctrl+C 复制全名；Ctrl+Shift+C 复制详情；
  Space 切换详情行同步选择；Up/Down/Home/End/PageUp/PageDown 移动详情；
  Esc 优先级：Token 菜单 → 表格菜单 → 对话框 → 清空搜索。
- 输入框聚焦时快捷键让位；IME/中文输入正常。

## 4. 视觉规范

- 颜色：`resources/theme.json` 的 25 个 light/dark token 全部一致；
  `surface = window-bg blend layer`、`control_edge = remainder(stroke, stroke-strong)`。
- 字体：正文 Segoe UI Variable（`SegUIVar.ttf`，opsz 默认 10.5）；
  展示 Display（avar 强制 opsz=36）；mono Cascadia Mono；
  CJK 回退 Microsoft YaHei UI；行高 1.4；指标数字权重 330。
- 圆角：4（按钮/输入/行）、6（分段/卡片内）、8（卡片/对话框/菜单/Toast）、
  9（徽标）；描边 1px；输入聚焦 2px accent 底边。
- 动效：页面 160ms（opacity 0.4→1、y 6→0）、导航 220ms、分段 250ms ease_move、
  详情 200ms、图标 240–620ms、Spinner 1200ms、滚轮 6–12 帧、Toast 5s。
- 滚动条：10px 透明轨道、4px 滑块（hover 6px）、圆角 2/3、最小 17、始终可见。

## 5. 性能与验收

- 启动 ≤ GPUI 中位数；Working Set/Private ≤ GPUI +16MB。
- 500 行滚动/动画帧 p95 ≤16.7ms、p99 ≤33ms。
- 输入到可见重绘 p95 ≤ GPUI +16ms 且 ≤100ms；空闲 CPU≈0。
- 非文字几何 ≤1 逻辑 px；纯色采样精确；整图 diff 记录并人工并排复核。
- 功能矩阵逐项通过；`cargo fmt --check`、`cargo clippy --workspace --all-targets`、
  `cargo test --workspace`、`cargo build --release` 通过（既有失败单独记录）。

## 6. 已知差异

1. 文字栅格化：DirectWrite vs CPUI 字体栈，仅亚像素差异。
2. 自绘标题栏无法触发 Windows 11 Snap Layouts 浮出与系统标题栏菜单。
3. Mica 实机模糊背景可能不可得；截图与 GPUI 一致。
4. CPUI 无 OpenType `tnum`；数字用固定步进或按比例记录。
5. 关于页显示 `Rust + CPUI 0.1.4`。
6. 最大化恢复在首帧应用；若出现闪窗，用 Win32 预最大化消除。

## 7. 非目标

- 不修改 GPUI/其它端；不新增 OAuth、PR、托盘、系统通知、安装包、签名或自动更新。
- 不做 macOS/Linux（`gfs-vault`/`gfs-platform` 仍为 Windows）。
- 未经明确要求不执行 `git commit` / `git push`。
