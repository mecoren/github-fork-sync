# 需求文档：GPUI 桌面端的 Flutter 多端复刻（multi-flutter）

## 1. 需求理解

在现有 `apps/desktop-gpui`（Rust + GPUI / GPUI Kit 0.11）之外，把在制品 `apps/mobile-flutter` 重命名为 `apps/multi-flutter`，用**同一份 Flutter 代码**交付：

- **Windows 桌面端**：功能、视觉、交互与 GPUI 1:1 对等，性能达到本文第 6 节口径；
- **Android / iOS 移动端**：按窗口宽度分档，手机以触摸手势与移动布局为准；
- 业务逻辑继续全部留在 `crates/gfs-*`（`gfs-state` / `gfs-runtime` / `gfs-vault` 等），Flutter 只做展示与交互适配。

GPUI 端为冻结基准，本任务不修改 `apps/desktop-gpui/**`；也不修改 `apps/desktop-egui/**`、`apps/desktop-slint/**`。

## 2. 目标

1. **视觉对等（桌面）**：配色、字号、字体、组件尺寸、间距、圆角、描边、阴影、动效曲线与 GPUI 一致；同一窗口尺寸/DPI 下并排检查无感知差异。
2. **功能对等（桌面）**：仓库加载/搜索/筛选/排序、状态检查、批量/单个同步、Token 管理、设置、主题、字号、窗口与列布局持久化、全部弹层与快捷键一致。
3. **移动端可用**：手机底栏单列、平板双栏、≥980 三栏；触摸手势、底部抽屉、长按菜单、44dp 热区；功能集合与桌面一致。
4. **性能达标**：启动、内存、帧间隔、输入延迟达到第 6 节口径。
5. **工程兼容**：单一 workspace、复用 `crates/gfs-*`、README/PRD 同步、命令可执行。
6. **可验证**：样式、功能、性能三个维度逐项对比，证据保存在本地忽略目录 `.screenshots/`。

## 3. 平台与技术栈（2026-12）

| 项 | 选择 |
|---|---|
| UI 框架 | Flutter **3.50.2** / Dart **3.14.2**（2026-12-04 最新 stable；Windows 默认 Impeller） |
| Rust 桥 | `flutter_rust_bridge` **2.13.0**（codegen 与运行时严格同版本） |
| 窗口 | `window_manager` **0.7.2**（要求 Flutter 3.50；无边框/拖动/缩放/最小尺寸/位置恢复） |
| 其他依赖 | `flutter_svg 2.5.1`、`flutter_secure_storage 11.2.0`、`path_provider 2.1.6`、`url_launcher 6.3.3` |
| 状态管理 | 不引入 Riverpod/Bloc；Rust `AppState` 为唯一权威，Dart 用 `ValueNotifier` 快照 |
| Android | 现有 AGP 9.1 / Kotlin 2.4 / Gradle 9.3.1 |
| iOS | Flutter 3.50 SwiftPM 模板 + Rust 静态库 |

交付平台：Windows（构建并验证）、Android（构建并验证）、iOS（完成工程与链接配置，需 macOS 最终验证）。

## 4. 功能清单

桌面端以 GPUI 源码（`apps/desktop-gpui/src/app.rs` 与 `ui/`）为准，移动端以现有实现为基线并复用同一 `gfs-state` 行为。

### 4.1 启动与窗口

- CLI：`--theme dark|light`、`--fixture`、`--opaque-window`、`--page repos|tokens|settings`；`--stats` 写入帧耗时/输入延迟统计（验证用）。
- 默认窗口 1180×760、最小 980×640、首次居中；恢复上次位置/尺寸/最大化；bounds 变化 400ms 防抖保存，退出即保存。
- 无边框标题栏 48：应用图标、标题「GitHub Fork 同步」、当前 Token 名、搜索框（仅仓库页）、主题切换、最小化/最大化(还原)/关闭（各 46×32）；拖动、双击最大化、6px 边缘缩放。
- 窗口标题「GitHub Fork 同步」；AUMID `github-fork-sync-flutter`；Win11 圆角/阴影/DWM 暗色标题栏；可用时 Mica，`--opaque-window` 关闭。
- 首帧后再显示窗口，避免白屏。
- 跟随系统「减少动态效果」。

### 4.2 导航与页面

- 侧边导航展开 184 / 收起 48；三页：仓库、令牌、设置。
- 选中项 3×16 指示条 220ms 滑动；折叠按钮；底部 Token 入口与向上展开的 Token 列表。
- 页面切换 160ms 淡入上浮（首页首帧同样播放）。

### 4.3 仓库页

- 页头标题/副标题/重新加载仓库。
- 指标带：仓库总数、Fork 数、落后上游、已选 Fork。
- 工具栏：Fork/全部、全部/落后/领先/最新/异常（带计数）、检查状态、同步选中(N)、详情栏开关；按表格宽度在「完整 / 去计数 / 仅图标」三档降级；表格宽 <980 时检查/同步退化为 32px 图标按钮。
- 表格：固定选择列与名称列，其余列可水平滚动；两行表头（汇总 + 列名/排序箭头）；行高 30；复选框 16 与全选/半选；状态点 7 + 文本；最新提交相对时间；描述与主页链接；详情行高亮；右键菜单；列宽拖动/双击自适应；列拖动换位；上下 Scrollbar 常显；鼠标滚轮滑行。
- 详情栏：仓库地址、描述、状态、错误详情、信息行、主页、打开/检查/同步；可拖动宽度（300–560，默认 348）、双击恢复。
- 空 Token、加载中、暂无仓库三种空态。

### 4.4 检查与同步

- 批量检查当前过滤结果中的 Fork；单个检查；进度与状态实时更新。
- 同步前确认；结果区分已更新/本来最新/冲突/失败；Toast 汇总；忙碌时禁用操作。
- `--fixture` 使用 500 行演示数据并模拟检查/同步结果。

### 4.5 令牌页

- 新增/编辑 Token（名称、Token、掩码切换、清除、取消）。
- Token 列表：当前标记、设为当前、显示/隐藏、编辑、删除确认。
- Windows 使用 DPAPI 加密持久化，与 GPUI 共用 `%APPDATA%\github-fork-sync\tokens.dat`；移动端使用沙盒 + `flutter_secure_storage` 密钥 + AES-GCM。
- 编辑当前 Token 或切换 Token 后重新加载仓库；删除当前 Token 后的回退。

### 4.6 设置页

- 外观：跟随系统/亮/暗。
- 字号缩放：100%/110%/125%。
- 并发数：2/4/8。
- 关于：版本号、框架说明（显示 `Rust + Flutter 3.50`）、GitHub API 文档链接。

### 4.7 键盘与剪贴板

- Ctrl+F 搜索、Ctrl+B 折叠导航、Ctrl+1/2/3 切页。
- Ctrl+A 全选当前结果、Ctrl+C 复制详情仓库名、Ctrl+Shift+C 复制详情文本。
- `/` 聚焦搜索、Space 切换详情行同步勾选。
- 上下/Home/End/PageUp/PageDown 在过滤结果内移动详情行并滚动到视口顶部。
- Escape 按「Token 菜单 → 表菜单 → 对话框 → 清空搜索」优先级关闭。
- 输入框聚焦时不拦截 Ctrl+A/C、方向键等文本编辑快捷键。

### 4.8 移动端分档与触摸

- `<600`：手机布局。顶栏、2×2 指标带、搜索框、Fork/全部 分段、状态筛选胶囊、虚拟列表、详情底部抽屉、长按操作面板、字段面板、Token/设置页、底部导航。
- `600–979`：平板双栏。导航栏（48/184）+ 单内容栏；详情用侧滑/底部抽屉。
- `≥980`：桌面三栏布局，但触摸优先：长按行菜单、点按行显示详情、不依赖 hover、无 Tooltip、列配置走面板、可点区域 ≥44dp。
- 手势：下拉刷新（重新加载仓库）、长按上下文菜单、抽屉拖动关闭、确认操作触觉反馈；均为现有功能的触摸映射，不新增业务行为。
- 功能集合、状态、文案、错误口径与桌面一致。

## 5. 视觉规格

以 `apps/desktop-gpui/src/theme.rs`、`resources/theme.json` 与 `ui/*.rs` 为准。

### 5.1 色板

亮/暗两套 25 个令牌（`theme.json`）：`accent #2b62ef/#497ef7`、`on-accent #fcfcfc`、`ink #0f1216/#eef2f9`、`window-bg #fafcff/#0b0d12`、`ink-2 #66696f/#9298a5`、`ink-3 #92959c/#6d727b`、`layer`、`layer-strong`、`hover #eef2f9/#212630`、`hover-strong #ebeff5/#1a1f29`、`press #e4e8ef/#1d1f24`、`stroke #e3e4e8`/`rgb(255 255 255/.10)`、`stroke-strong #d5d7db`/`rgb(255 255 255/.15)`、`control`、`control-hover`、`control-checked`、`flyout`、`scrim`、`success #009966/#00bc7d`、`warning #e17100/#fe9a00`、`danger #e7000b/#ff6467`、`on-danger`、`scroll-thumb*`、`tip`。

派生：`control_edge = remainder(stroke, stroke-strong)`；`surface = window-bg 叠 layer（不透明）`；输入聚焦 `mix(control, accent, 0.09)`；选中行 `accent@0.15`；错误详情 `danger@0.08`；状态映射：落后→warning、领先/检查中→accent、最新/已同步→success、异常→danger、未知→ink-3。

### 5.2 字体

- 正文 `Segoe UI Variable Text`；页面标题/指标数字/表头汇总 `Segoe UI Variable Display`；Token 值 `Cascadia Mono`；CJK 回退 `Microsoft YaHei UI`。
- 全部常规字重，仅指标数字 330；行高 1.4；全局 `tnum` 等宽数字。
- 字号缩放 0.8–1.5，只缩放字号，不缩放内边距与控件高度。
- 移动端无 Segoe/Cascadia，使用随包 Inter / JetBrains Mono，字号与度量对齐 GPUI。

### 5.3 关键尺寸

| 区域 | 规格 |
|---|---|
| 窗口 | 1180×760，最小 980×640，页面内边距 12 |
| 标题栏 | 高 48；左簇 pl 12/pr 4/gap 10；图标 24、标题 14px、Token 名 12px；搜索宽 `clamp(30%,180,480)` 高 32；Ctrl+F 提示 11px；按钮 46×32 |
| 导航 | 184/48；条目 36 高、间距 4、圆角 4、图标 16、文字 13；指示条 3×16 圆角 2 accent，220ms |
| 状态栏 | px 16 pt 6 pb 8，12px，点 6px；进度条 120×3 |
| 指标带 | 高 78、上下外边距 12、圆角 8、1px stroke、底 surface；四等分卡片 px 12 gap 3，数字 22px/330、行高 1.05 |
| 页头 | 高 32，标题 20px、副标题 12px |
| 工具栏 | 高 48、px 12 gap 12；分段高 32、选项 26 高 px 10 圆角 4、胶囊 250ms ease_move；三档阈值 940/700 |
| 表格 | 表头 52（汇总 15px Display + 列名 12px）、行高 30、单元格左右 10、选择列 36、名称 280（180–900）、状态 130（90–320）、最新提交 110（86–240）、描述 240（120–800）、主页 110（70–360）；复选框 16 圆角 4；状态点 7 |
| 表头/行菜单 | 宽 250、p 4、圆角 8、1px stroke-strong、不透明 flyout、无阴影；项 30 高 px 10 gap 10；子菜单偏移 +250+4 |
| 详情栏 | 默认 348（300–560），200ms 展开；分隔条热区 8、把手 2×32 |
| 对话框 | 宽 440、圆角 8、p 20、遮罩黑 28%、无开合动画 |
| Toast | 单条，right 20 bottom 42，宽 360、圆角 8、shadow_lg、p 12、文字 12px，5 秒 |
| Tooltip | 不透明 flyout、1px stroke、shadow_md、圆角 6、2px 8px 内边距、14px；悬停 500ms 出现、离开 300ms 消失、上方 12px 居中 |
| 滚动条 | 轨道 10px 透明、滑块 4px（悬停 6px）、圆角 2/3、最小长度 17、常显 |

### 5.4 动效

- 页面入场：160ms，opacity 0.4→1、y +6→0。
- 导航指示条 220ms；详情栏 200ms；分段胶囊 250ms `cubic-bezier(.33,0,.1,1)`；图标 240–620ms（Spin/Swing/Nudge/Pop/Blink/Enter）。
- 加载圈 1200ms 线性；减少动态效果时全部跳到终态，加载圈停在 12 点。

### 5.5 需保留的 GPUI 细节

- 应用按钮不显示手形光标；导航项、菜单项、分段选项、复选框、链接显示手形光标；列缘与分隔条显示缩放光标。
- 指针距列右缘 4px 内显示 2px `accent@0.8` 竖线，拖动中为 `accent`。
- Token 下拉按视口高度定位，会盖住底部入口约 9px。
- 对话框卡片 96% 不透明；菜单面板不透明、无阴影。
- 分段胶囊阴影亮暗两套主题都有。
- 详情栏状态片没有背景色。
- 减少动态效果时：图标动效、分段胶囊、指示条/面板过渡、页面入场全部跳到终态；Tooltip 入场不受影响。

## 6. 性能目标

桌面端 GPUI 与 Flutter 同机对比，各 5 次取中位数：

| 指标 | 口径 | 目标 |
|---|---|---|
| 启动到窗口可见 | 进程创建 → 首个可见主窗口 | ≤ GPUI + 150ms |
| 空闲内存 | `--fixture` 500 行，5s/10s Working Set / Private | ≤ GPUI + 80MB，且无明显增长 |
| 滚动/动效帧间隔 | 内部帧时间戳 p50/p95/p99 | p95 ≤ 16.7ms、p99 ≤ 33ms，且不劣于 GPUI |
| 输入到可见重绘 | 原生输入时间 → 该帧完成 | p95 ≤ GPUI + 16ms 且 ≤ 100ms |
| 空闲行为 | 无输入/动画/网络 | 不持续重绘，CPU 接近 0 |

## 7. 约束与已知差异

- 不修改 GPUI/egui/Slint；GPUI 的 `github-fork-sync.exe` 与根目录默认构建不变。
- Flutter 产物为 `github-fork-sync-flutter.exe` + `gfs_ffi.dll` + Flutter data 目录（非单 exe）。
- Windows 与 Flutter 桌面共用 `%APPDATA%\github-fork-sync\settings.json`、`tokens.dat` 与日志目录，可交替启动。
- 允许差异：文本栅格化（Impeller/Skia vs DirectWrite）的亚像素字形差异；Windows 11 Snap Layouts 悬浮面板不保证；关于页显示 `Rust + Flutter 3.50`；移动端字体 Inter/JetBrains Mono。
- Mica 只设置 DWM backdrop，内容面不透明；与 GPUI 截图一致，若实测引入色差则固定 opaque。
- iOS 工程配置完成，但需 macOS 最终构建验证。

## 8. 验收标准

1. `cargo fmt --check`、`cargo clippy --workspace --all-targets`、`cargo test --workspace` 通过。
2. `flutter analyze`、`dart format --output=none --set-exit-if-changed .`、`flutter test` 通过。
3. `flutter build windows --release` 产出 `github-fork-sync-flutter.exe`；`cargo build --release` 仍产出 GPUI 的 `github-fork-sync.exe`。
4. 第 4 节功能清单逐项通过（fixture、真实 Token、检查/同步、快捷键、持久化、两版数据互操作）。
5. 截图矩阵并排检查无感知差异；关键几何误差 ≤1px，纯色区域色值与令牌一致。
6. 性能数据达到第 6 节目标，证据保存在 `.screenshots/verify-flutter/`。
7. README 已补充应用一览、启动/构建/产物/前置条件；PRD 记录最终结果与差异清单。

实测结果、未完成项与性能差距见 [`verification.md`](verification.md)。
