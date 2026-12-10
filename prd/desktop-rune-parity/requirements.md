# 需求文档：GPUI 桌面端的 Rune 1:1 复刻

## 1. 需求理解

在现有 `apps/desktop-gpui`（Rust + GPUI / GPUI Kit 0.11，功能与视觉基准）之外，新增一个基于
**Rune**（`https://github.com/anomalyco/rune`，dev 分支固定提交 `3510090c`）的原生桌面端：

- 不使用 WebView、不引入 HTML/CSS/JS 构建链；Rune 自绘 GPU 渲染。
- 功能、视觉、交互逻辑与 GPUI 端完全对等。
- 启动、渲染、交互延迟、内存等指标不低于 GPUI 端。
- 遵循 `crates/` + `apps/` 架构与 AGENTS.md 约定，复用 `gfs-*` 后端与 `gfs-state` 状态机。

目标产物：`apps/desktop-rune`，包名 `github-fork-sync-rune`，可执行文件
`github-fork-sync-rune.exe`。

## 2. 目标

1. **视觉对等**：配色、字体族/字号/字重、组件尺寸、间距、圆角、描边、阴影、动效时长/曲线与
   GPUI 一致；同 DPI、同窗口尺寸下并排检查无感知差异。
2. **功能对等**：仓库加载/搜索/筛选/排序、状态检查、批量/单个同步、Token 管理、设置、主题、
   字号、窗口与列布局持久化、全部弹层与快捷键一致。
3. **性能不降**：启动时间、500 行列表滚动帧率、交互到重绘延迟、内存占用不低于 GPUI；
   允许并鼓励更优。
4. **工程兼容**：新增独立应用目录；复用 `crates/gfs-*`；不修改 GPUI 应用与资源；遵循命名、
   注释、README、PRD 与构建约定。
5. **可验证**：样式、功能、性能三个维度逐项对比，保留截图、差异图、测量数据。

## 3. 技术基线

- Rune：`dev` 分支提交 `3510090ceca50458afdf2a1166d36712862a558e`，通过 git 依赖固定；
  Rune 处于 pre-release，稳定版不存在。
- Rune 要求的工作区级补丁：`winit`、`wgpu-hal`、`naga`、`parley_engine`、
  `accesskit_windows` / `accesskit_macos` / `accesskit_atspi_common` / `accesskit_unix`、
  `sctk-adwaita`，全部固定同一 URL/rev。
- `gpu-allocator 0.28` 的 `windows` 依赖范围放宽到 0.53–0.62，Cargo 会复用图里已有的
  0.57，与 Rune 的 `wgpu-hal` fork 需要的 0.62 冲突；仓库内 vendor 该 crate 并收紧到
  `windows = "0.62"`。
- Rust 1.100.0（仓库 `rust-toolchain.toml`），MSVC 工具链，Windows 10/11。
- 普通 Cargo 二进制；不引入 Node/pnpm、不依赖 WebView2。

## 4. 功能清单

### 4.1 启动与窗口

- CLI：`--theme dark|light`、`--fixture`、`--opaque-window`、`--page repos|tokens|settings`。
- 默认窗口 1180×760，最小 980×640；恢复上次位置/尺寸/最大化状态。
- 无边框标题栏（48px）：应用图标、标题、当前 Token 名、搜索框（仅仓库页）、主题切换、
  最小化/最大化(还原)/关闭；拖动、双击最大化、边缘缩放。
- Windows 11 支持时使用 DWM Mica；`--opaque-window` 或系统不支持时使用不透明背景。
- 跟随系统减少动态效果（页面切换、导航指示条、详情栏宽度、图标动效）。
- 窗口 bounds 400ms 防抖保存；关闭时立即保存。

### 4.2 导航与页面

- 侧边导航展开 184px / 收起 48px；三页：仓库、令牌、设置。
- 选中项 3×16px 指示条滑动（220ms）、折叠按钮、底部 Token 入口与向上展开的 Token 列表。
- 页面切换 160ms 淡入上浮；减少动态效果时瞬时。
- 导航折叠、当前页写入 settings，重启恢复。

### 4.3 仓库页

- 页头标题/副标题/重新加载仓库。
- 指标带：仓库总数、Fork 数、落后上游、已选 Fork。
- 工具栏：Fork/全部、全部/落后/领先/最新/异常（带计数）、检查状态、同步选中（N）、详情栏开关；
  窄宽度逐级降级为图标。
- 表格：固定选择列与名称列，其余列可水平滚动；表头两行汇总/列名+排序；行高 30；复选框与
  全选/半选；状态点与文本；最新提交相对时间；描述与主页链接；选中详情高亮；右键菜单；
  列宽拖动/双击自适应；列拖动换位；上下/左右滚动条与滚轮滚动。
- 详情栏：仓库地址、描述、状态、错误详情、信息行、主页、打开/检查/同步；可拖动宽度、
  双击恢复。
- 空 Token、加载中、暂无仓库三种空态。

### 4.4 检查与同步

- 批量检查当前过滤结果中的 Fork；单个检查；进度与状态实时更新。
- 同步前确认；同步结果区分已更新/本来最新/冲突/失败；Toast 汇总；忙碌时禁用操作。
- `--fixture` 模式使用 500 行演示数据并模拟检查/同步结果。

### 4.5 令牌页

- 新增/编辑 Token（名称、Token、掩码切换、清除、取消）。
- Token 列表：当前标记、设为当前、显示/隐藏、编辑、删除确认。
- DPAPI 加密持久化；编辑当前 Token 或切换 Token 后重新加载仓库；删除当前 Token 后的回退。
- 搜索框与 Token 名称支持 Windows 中文输入法（Rune 原生 IMM32 IME 链路）。

### 4.6 设置页

- 外观：跟随系统/亮/暗。
- 字号缩放：100%/110%/125%。
- 并发数：2/4/8。
- 关于：版本号、框架说明（`Rust + Rune`）、GitHub API 文档链接。

### 4.7 键盘与剪贴板

- Ctrl+F 搜索、Ctrl+B 折叠导航、Ctrl+1/2/3 切页。
- Ctrl+A 全选当前结果、Ctrl+C 复制详情仓库名、Ctrl+Shift+C 复制详情文本。
- `/` 聚焦搜索、Space 切换详情行同步勾选。
- 上下/Home/End/PageUp/PageDown 在过滤结果内移动详情行并滚动到视口。
- Escape 按「Token 菜单 → 表菜单 → 对话框 → 清空搜索」优先级关闭。
- 输入框聚焦时不拦截 Ctrl+A/C、方向键等文本编辑快捷键。

### 4.8 菜单、对话框、Toast

- 表头菜单：升序/降序、隐藏列、自动调整列宽、选择列子菜单、自动宽度、全宽、恢复默认列。
- 行菜单：查看详情、浏览器打开、复制子菜单、检查、加入/移出同步选择、同步此仓库、
  全选/清除。
- 同步确认、删除 Token 确认对话框；440px 宽、20px 内边距、无入场动画。
- 单槽 Toast，5s 自动消失，右下 360px，无动画。
- Token 下拉菜单向上展开，覆盖层点击关闭。

### 4.9 持久化与互操作

- 与 GPUI 共用 `%APPDATA%\github-fork-sync\settings.json`、`tokens.dat`、
  `%LOCALAPPDATA%\github-fork-sync\logs`。
- 设置保存项：主题、字号、并发、导航展开、详情栏显示/宽度、窗口 bounds、起始页、列布局。
- 不持久化：搜索词、筛选、排序、勾选、详情选择、Token 显隐/编辑态、菜单/对话框状态。
- 可与 GPUI 交替启动，设置与 Token 互通。

## 5. 视觉规格

以 `apps/desktop-gpui/src/theme.rs`、`src/ui/*`、`resources/theme.json` 的实际代码为准。

- 窗口/标题栏/页面内边距/状态栏：1180×760 / 48 / 12 / ≈31。
- 导航：184/48px，条目 36px、间距 4px，指示条 3×16、220ms。
- 指标带 78px（上下外边距 12），卡片圆角 8px。
- 表格：表头 52px、行高 30px、选择列 36px、名称列默认 280（180–900）。
- 详情栏默认 348px（300–560，room floor 280），200ms 过渡。
- 基础字号 13px，缩放 0.8–1.5；字体 Segoe UI Variable Text/Display、Cascadia Mono、
  Microsoft YaHei UI 回退；行高 1.4；标签统一常规字重。
- 滚动条轨道 10px 透明、滑块 4px（悬停 6px）、最小 17px、常显。
- 动效：页面 160ms、导航 220ms、详情宽度 200ms、分段胶囊 250ms、图标 240–620ms、
  Spinner 1200ms。
- 色值、阴影、菜单/对话框/Toast 尺寸与内边距完全照搬 GPUI；图标直接复用 GPUI Kit 资产中
  同一批 Lucide SVG（相同路径与 2px 描边）。

## 6. 性能目标

| 指标 | 目标 |
|---|---|
| 启动到窗口可见 | ≤ GPUI 同机、同 profile 中位数 |
| 500 行空闲内存 | Working Set / Private ≤ GPUI 同机值；无持续增长 |
| 滚动/动效帧耗时 | p95 ≤ 16.7ms（quick/release）；无可避免的持续重绘 |
| 输入到可见重绘 | p95 ≤ GPUI + 16ms，且 ≤ 100ms |
| 空闲行为 | 无输入/动画/网络事件时不持续重绘，CPU 接近 0 |

## 7. 约束与已知偏离

- Rune 为 pre-release：只支持固定 `dev` rev；升级需同步全部 `[patch.crates-io]`。
- 工作区级补丁会同时替换其他端使用的 `winit`/`wgpu-hal`/`naga` 等；已用
  `cargo check --workspace` 验证 egui / iced / Slint / CPUI / Dioxus 仍可构建。
- 自绘标题栏使用 Rune 的 `Titlebar::new(48).controls(false)`，保留系统缩放边缘、Aero Snap、
  Alt+Space 与右键系统菜单。最大化按钮通过 Win32 子类化把客户区命中改为 `HTMAXBUTTON`：
  Windows 11 Snap Layouts 浮出可用，最大化/还原点击由应用在该子类中接管；Windows 10 保持
  普通按钮行为。
- 文本栅格由 Rune（Parley + DirectWrite 后端）完成，字形亚像素与 GPUI 的 DirectWrite 结果
  存在不可消除的差异；字号、行高、列宽与换行规则一致。
- 滚轮显式配置为 `wheel_line(100.0)`、`wheel_glide(true)`、`WheelCurve::Chromium`，与 GPUI
  的每格 100px、`cubic-bezier(0.42, 0, 0.58, 1)`、6–12 帧时长使用同一组常量；触摸板像素
  滚动与 Shift+滚轮横向滚动一致。Rune 的时长按设备像素归一，175% DPI 下单格比 GPUI 少约
  1 帧，属量化差异。
- 自绘滚动条轨道空白单击按 90% 视口翻页（与 Rune `scroll_page` 一致），滑块拖动行为不变。
- 列换位拖动显示 2px 插入位置指示线，落点与松手后实际换位一致；列宽拖拽指示线、悬停边缘线
  保持原样。
- Rune 的滚动条为应用自绘（10px 轨道、4/6px 滑块、Live 绑定零提交滚动帧），与 GPUI
  的 `ScrollbarTheme` 配置同参数。
- Rune 的 tooltip（`El::help`）延迟/动画由框架控制，内容与 GPUI 一致。
- 内存：Rune 在 Windows/175% DPI 下的 wgpu + 文本/渲染栈固定开销明显高于 GPUI；同机实测
  500 行 Working Set 约 201 MB（quick 202.7 / release 201.6；GPUI 85.2 MB），Private 约
  199 MB（quick 198.5 / release 199.1；GPUI 73.4 MB），裁剪特性、字体链、GPU 子分配与
  CPU-first 均无法消除。启动（quick 预热 0.31 s、release 预热 0.33 s vs GPUI 0.74 s）与
  帧预算（p95 约 1.3 ms）优于 GPUI。内存属**已知未达标项**，详见 `design.md` 12.3/12.6。
- 文本平滑使用 Rune 的 `FontSmoothing::DirectWrite`。已对比 DirectWrite / WindfoilChromium /
  ClearType / WindfoilRgb / Off 五种模式，没有一种能消除差异（头部整体差异相差 ≤0.2%，
  文本区域相差 ≤2%）；DirectWrite 与 GPUI 的 DirectWrite/Skia 链路语义一致，保留为生产
  模式。字形仍由 Parley 排版、DirectWrite 栅格化，与 GPUI 存在不可消除的亚像素差异。
- 本端不使用 `gfs-session`（其 Effect 与 GPUI 实体耦合），行为来自 `gfs-state`；两者由
  同一份 session 逻辑派生，功能清单逐项对齐。
- 不引入 WebView、前端框架、服务端或新功能。
- 未经用户明确要求不执行 `git commit/push`。

## 8. 验收标准

1. `cargo fmt --check`、`cargo clippy --workspace --all-targets`、`cargo test --workspace` 通过。
2. `cargo build -p github-fork-sync-rune --release` 产出
   `target/release/github-fork-sync-rune.exe`；`cargo build --release` 仍产出 GPUI 的
   `github-fork-sync.exe`。
3. 功能清单逐项通过（含 fixture、真实 Token、检查/同步、快捷键、中文 IME、持久化）。
4. 截图矩阵并排检查无感知差异；关键几何误差 ≤1px，纯色区域色值与令牌一致。
5. 性能数据达到第 6 节目标，证据保存在本地 `.screenshots/rune-*`。
6. README 已补充新应用一览、启动、构建、产物与验证脚本；PRD 记录最终结果。
