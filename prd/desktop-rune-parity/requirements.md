# 需求文档：Rune 桌面端（功能对等 + 空气感玻璃设计）

## 1. 需求理解

在现有 `apps/desktop-gpui`（Rust + GPUI，功能与信息架构基准）之外，维护一个基于
**Rune**（`https://github.com/anomalyco/rune`，dev 分支固定提交 `62eb9134`）的原生桌面端：

- 不使用 WebView、不引入 HTML/CSS/JS 构建链；Rune 自绘 GPU 渲染。
- 功能、交互逻辑、快捷键与信息架构与 GPUI 端对等；视觉采用受 Apple iOS 26 启发的
  「空气感玻璃」设计语言（色彩、字体、圆角与排版规范），**只借鉴设计语言，不使用 Apple
  的商标、Logo 或业务素材**；视觉不再与 GPUI 逐像素对齐。
- 启动、渲染、交互延迟、内存等指标不低于 GPUI 端。
- 遵循 `crates/` + `apps/` 架构与 AGENTS.md 约定，复用 `gfs-*` 后端与 `gfs-state` 状态机。

目标产物：`apps/desktop-rune`，包名 `github-fork-sync-rune`，可执行文件
`github-fork-sync-rune.exe`。

## 2. 目标

1. **视觉规范**：沿用「空气感玻璃」的 26pt 卡片、同心 12/16pt 内层 tile、玻璃层与系统字体排版；
   **主题色与 GPUI 的 `resources/theme.json` 完全一致**：亮色 accent `#2B62EF` / 暗色 accent
   `#497EF7`，画布 `#F6F6F7`/`#0E0E10`、内容面 `#FFFFFF`/`#161618`、内层 tile `#EFEFF2`/`#1D1D20`、
   文字 `#1B1B1F`/`#5D5D67`/`#8B8B94`（暗色 `#EDEDEF`/`#A0A0A8`/`#75757D`）、成功 `#2F9B6B`/`#4CB782`、
   警告 `#B5851B`/`#F0BF4C`、危险 `#D9603A`/`#F2784B` 均与 GPUI 对齐；主题蓝只用于主按钮、复选框、
   链接、焦点描边、进度与选中行，导航/分段/菜单选中态使用中性 surface-2 胶囊。
2. **功能对等**：仓库加载/搜索/筛选/排序、状态检查、批量/单个同步、Token 管理、设置、主题、
   字号、窗口与列布局持久化、全部弹层与快捷键与 GPUI 一致。
3. **性能不降**：启动时间、500 行列表滚动帧率、交互到重绘延迟、内存占用不低于 GPUI；
   允许并鼓励更优。
4. **工程兼容**：新增独立应用目录；复用 `crates/gfs-*`；不修改 GPUI 应用与资源；遵循命名、
   注释、README、PRD 与构建约定。
5. **可验证**：视觉按 DESIGN.md 逐项对照并用无头/真实窗口截图校验；功能与性能沿用脚本与测量。

## 3. 技术基线

- Rune：`dev` 分支提交 `62eb91342221d03f30280ffb2249132fde6822d1`（2026-12-22），通过 git
  依赖固定；Rune 处于 pre-release，稳定版不存在。
- 该版本已退役旧的 `winit` / `wgpu-hal` / `naga` / `parley_engine` / `accesskit_*` /
  `sctk-adwaita` 工作区补丁；根 `Cargo.toml` 不再需要这些 `[patch.crates-io]`，升级时只需同步
  `rune` rev。
- `apps/desktop-rune` 使用 `default-features = false`，必须显式启用 `virtual-list`（否则
  `virtual_rows` 编译为空桩，仓库表格不挂载任何行）；验证构建使用 `--features rune-tooling`
  打开 `--snap`/`--tree`/`--script`。
- `gpu-allocator 0.28` 仍通过 `vendor/gpu-allocator` 把 `windows` 收紧到 0.62，避免其它端
  的 wgpu 解析到旧版 windows。
- Rust 1.100.0（仓库 `rust-toolchain.toml`），MSVC 工具链，Windows 10/11。
- 普通 Cargo 二进制；不引入 Node/pnpm、不依赖 WebView2。

## 4. 功能清单

### 4.1 启动与窗口

- CLI：`--theme dark|light`、`--fixture`、`--opaque-window`、`--page repos|tokens|settings`。
- 默认窗口 1180×760，最小 980×640；恢复上次位置/尺寸/最大化状态。
- 无边框标题栏（60px，透明浮在空气网格上）：应用标识（30pt tile 图标井）、标题、当前 Token 名、
  玻璃搜索胶囊（仅仓库页）、36px 玻璃圆钮（主题切换）、最小化/最大化(还原)/关闭；拖动、
  双击最大化、边缘缩放。
- Windows 11 支持时使用 DWM Mica；`--opaque-window` 或系统不支持时使用不透明背景。
- 跟随系统减少动态效果（页面切换、详情栏宽度、图标动效）。
- 窗口 bounds 400ms 防抖保存；关闭时立即保存。

### 4.2 导航与页面

- 悬浮玻璃侧栏：展开 184px / 收起 48px；三页：仓库、令牌、设置。
- 选中项为 surface-2 (tile) 胶囊 + 发丝描边（墨色图标与 13pt 半粗文字），未选中为钛色图标/文字；
  无滑动指示条。
- 折叠按钮、底部 Token 入口（玻璃胶囊，展开态显示成功绿状态点、名称与 chevron；收起态为圆形）；
  向上展开 18pt 圆角 Token 菜单，当前项为 surface-2 胶囊 + 对勾。
- 页面切换 160ms 淡入上浮；减少动态效果时瞬时。
- 导航折叠、当前页写入 settings，重启恢复。

### 4.3 仓库页

- 页头标题（30pt 粗体）/副标题（13pt 钛色）/重新加载仓库（玻璃胶囊）。
- 指标带：26pt 内容卡片内置四块 16pt 同心 tile（tile 底），12pt 钛色标题（前置语义状态点：总数 ink-3、
  Fork ink-2、落后 warning、已选 accent）+ 28pt 半粗等宽墨色数字 + 12pt 钛色 2 说明。
- 工具栏：Fork/全部、全部/落后/领先/最新/异常（带计数，中性 surface-2 选中胶囊）、检查状态（玻璃胶囊）、
  同步选中（N）（主题蓝主胶囊，与 GPUI Primary 一致）、详情栏开关（tile 圆形次要选中态）；窄宽度逐级降级为图标。
- 表格：26pt 内容卡片；固定选择列与名称列，其余列可水平滚动；表头两行汇总/列名+排序（表头 56px）；
  行高 38px，行间发丝线；复选框与全选/半选为主题蓝；名称列 24pt tile 图标井 + 13pt 墨色名称 + 12pt 钛色 owner；
  状态点与 12pt 墨色文本（落后=warning、已是/已同步=成功绿、异常=危险橙、未检查=ink-3、检查中=主题蓝）；
  最新提交相对时间；描述与主题蓝主页链接；选中详情行主题蓝 14% 浅底 + 3px 主题蓝左条；右键菜单；
  列宽拖动/双击自适应；列拖动换位；上下/左右滚动条与滚轮滚动。
- 详情栏：默认 348px；头部 40pt tile 图标井 + 16pt 半粗标题 + 中性胶囊徽章、13pt 钛色描述与主题蓝地址；
  正文含 tile 状态条（状态点为 GPUI 语义色）、错误详情危险浅底卡、12pt 圆角 tile 信息分组（发丝线分隔）；
  底部悬浮玻璃操作条：两枚玻璃圆钮（打开/检查）+ 主题蓝主操作胶囊（同步，与 GPUI 详情栏同色）；
  可拖动宽度、双击恢复。
- 空 Token、加载中、暂无仓库三种空态：64pt 玻璃圆球 + 墨色线性图标 + air-mint 微光。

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
- 同步确认、删除 Token 确认对话框；440px 宽、26pt 连续圆角、24px 内边距、无入场动画；
  确认主操作使用主题蓝主胶囊，删除为危险橙实心胶囊；背景为 `scrim` 遮罩。
- 单槽 Toast，5s 自动消失（到期前按 ≤250ms 间隔唤醒重绘），右下 360px，20pt 圆角玻璃浮层，无动画。
- Token 下拉菜单向上展开（18pt 圆角、36px 行高、当前项 surface-2 胶囊 + 对勾），覆盖层点击关闭。

### 4.9 持久化与互操作

- 与 GPUI 共用 `%APPDATA%\github-fork-sync\settings.json`、`tokens.dat`、
  `%LOCALAPPDATA%\github-fork-sync\logs`。
- 设置保存项：主题、字号、并发、导航展开、详情栏显示/宽度、窗口 bounds、起始页、列布局。
- 不持久化：搜索词、筛选、排序、勾选、详情选择、Token 显隐/编辑态、菜单/对话框状态。
- 可与 GPUI 交替启动，设置与 Token 互通。

## 5. 视觉规格

以 `apps/desktop-rune/src/theme.rs`、`resources/theme.json` 与 `src/ui/*` 的实际代码为准；
设计规范来源为受 Apple iOS 26 启发的 DESIGN.md（只借鉴设计语言，不使用 Apple 商标/Logo/业务素材）。

- 色彩：主题色直接沿用 `apps/desktop-gpui/resources/theme.json`，不再自定色板。
  - 亮色：画布 `#F6F6F7`；内容面 `#FFFFFF`；tile / surface-2 `#EFEFF2`；文字 `#1B1B1F` /
    `#5D5D67` / `#8B8B94`；强调蓝 `#2B62EF`、`#FAFAFF` 前景；发丝线 `#00000012`、强描边 `#0000001F`；
    hover `rgb(0 0 0 / 0.04)`、press `#E5E5EA`、control `rgb(0 0 0 / 0.035)`；成功 `#2F9B6B`、
    警告 `#B5851B`、危险 `#D9603A`；浮层 `rgb(255 255 255 / 0.98)`、scrim `rgb(15 15 20 / 0.32)`。
  - 暗色：画布 `#0E0E10`；内容面 `#161618`；tile / surface-2 `#1D1D20`；文字 `#EDEDEF` /
    `#A0A0A8` / `#75757D`；强调蓝 `#497EF7`、`#F5F5FA` 前景；发丝线 `#FFFFFF12`、强描边 `#FFFFFF20`；
    成功 `#4CB782`、警告 `#F0BF4C`、危险 `#F2784B`；浮层 `rgb(22 22 25 / 0.98)`、scrim
    `rgb(0 0 0 / 0.55)`。
  - 强调蓝使用范围与 GPUI 一致：主按钮、复选框、链接、输入框焦点描边、进度环/进度条、Toast Info 图标、
    详情选中行浅底与左侧条、列宽/换位指示线、指标带「已选 Fork」状态点；导航/分段/菜单选中态使用中性
    surface-2 胶囊，不给整段状态文字染色（状态色只出现在状态点/符号上）。
  - 空气网格光晕仅作为画布上的极低对比装饰，取 GPUI 强调蓝/中性/成功色的浅淡派生色
    （亮色 `air-ice #E9EFFC`、`air-silver #F4F3F1`、`air-mint #EBF4EF`；暗色 `#101724` / `#141416` / `#0F1714`）。
- 层级：内容卡片 `fill=surface`（不透明 `#FFFFFF`/`#161618`）+ 顶部→底部受光描边 + 柔和阴影，
  26pt 连续圆角；玻璃控制层（标题栏搜索、侧栏/底栏、玻璃圆钮、主操作胶囊、Toast）使用
  `glass`/`glass-strong` 半透明面 + 受光描边 (+ `backdrop_blur 16`)；**内容永不使用玻璃**。
- 圆角同心：卡片 26 → 卡片内边距 14 的 tile 12、内边距 10 的 tile 16 → 图标井 8/9/10/12；
  圆形按钮 36（直径）；徽章/分段胶囊全圆角。
- 排版：系统字体栈 Segoe UI Variable Display/Text + Microsoft YaHei UI 回退；字重 400/500/600/700；
  标题 30 bold、区块/卡片标题 14–17 semibold、正文 13、说明 12 medium/regular（中文不低于 12pt）；
  数字使用 `tnum` 等宽并给数字主视觉 28 semibold；中文与拉丁/数字间留半角空格。
- 尺寸：窗口标题栏 60；页面内边距 16；卡片间距 12；指标带 112；卡片工具栏 56；表头 56；行高 38；
  状态栏 36；导航展开 184 / 收起 48（悬浮玻璃面板：展开 inset 10 / 收起 inset 3）；详情栏默认 348
  （300–560，room floor 280），200ms 过渡；分段胶囊轨道 40、选项 34、选中 surface-2 胶囊 250ms 滑动。
- 滚动条：10px 透明轨道、4px（悬停 6px）圆角 3 滑块、最小 17px、常显。
- 动效：页面 160ms、详情宽度 200ms、分段胶囊 250ms、图标 240–620ms、Spinner 1200ms。
- 图标：Lucide SVG（2px 描边），仅作为功能性图标；不使用 emoji/插图/Apple 素材。

## 6. 性能目标

| 指标 | 目标 |
|---|---|
| 启动到窗口可见 | ≤ GPUI 同机、同 profile 中位数 |
| 500 行空闲内存 | Working Set / Private ≤ GPUI 同机值；无持续增长 |
| 滚动/动效帧耗时 | p95 ≤ 16.7ms（quick/release）；无可避免的持续重绘 |
| 输入到可见重绘 | p95 ≤ GPUI + 16ms，且 ≤ 100ms |
| 空闲行为 | 无输入/动画/网络事件时不持续重绘，CPU 接近 0 |

## 7. 约束与已知偏离

- Rune 为 pre-release：只支持固定 `dev` rev；2026-12-22 起升级到 `62eb9134`，旧版工作区级
  `[patch.crates-io]` 已退役，升级时只需同步 `rune` rev 并重跑 `cargo check --workspace`。
- `apps/desktop-rune` 关闭了默认特性，必须显式启用 `virtual-list`；验证构建额外启用
  `rune-tooling`（打开 `--snap`/`--tree`/`--script`）。
- 自绘标题栏使用 Rune 的 `Titlebar::new(60).controls(false)` 并按「空气感玻璃」重排，保留系统
  缩放边缘、Aero Snap、Alt+Space 与右键系统菜单。最大化按钮通过 Win32 子类化把客户区命中改为
  `HTMAXBUTTON`（右侧 inset 54 = 右边距 12 + 关闭 36 + 间距 6、尺寸 36×36、顶部 12）：
  Windows 11 Snap Layouts 浮出可用，最大化/还原点击由应用在该子类中接管；Windows 10 保持普通按钮行为。
- 视觉设计语言采用受 Apple iOS 26 启发的「空气感玻璃」规范，因此不再与 GPUI 逐像素对齐；
  功能、状态机、信息架构、键盘与持久化仍以 GPUI 为基准。
- 文本栅格由 Rune 的 DirectWrite 模式完成；字体族/字号/字重/换行由同一套 `TextStyles` 管理，
  字形亚像素与其他桌面端存在不可消除的差异。
- 滚轮显式配置为 `wheel_line(100.0)`、`wheel_glide(true)`、`WheelCurve::Chromium`，与 GPUI
  的每格 100px、`cubic-bezier(0.42, 0, 0.58, 1)`、6–12 帧时长使用同一组常量；触摸板像素
  滚动与 Shift+滚轮横向滚动一致。Rune 的时长按设备像素归一，175% DPI 下单格比 GPUI 少约
  1 帧，属量化差异。
- 自绘滚动条轨道空白单击按 90% 视口翻页（与 Rune `scroll_page` 一致），滑块拖动行为不变。
- 列换位拖动显示 2px 插入位置指示线，落点与松手后实际换位一致；列宽拖拽指示线、悬停边缘线
  保持原样。
- Rune 的滚动条为应用自绘（10px 轨道、4/6px 滑块、Live 绑定零提交滚动帧）。
- Rune 的 tooltip（`El::help`）延迟/动画由框架控制，内容与其他端一致。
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
