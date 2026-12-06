# 需求文档：GPUI 桌面端的 Slint 1:1 复刻

## 1. 需求理解

在现有 `apps/desktop-gpui`（Rust + GPUI / GPUI Kit 0.11）之外，新增一个基于 **Slint 1.19.1**（2026-11-24 发布，当前最新版）的 Rust 桌面端 `apps/desktop-slint`，实现功能、视觉、交互与 GPUI 版完全对等，并保证启动速度、渲染帧率、交互延迟、内存占用不低于 GPUI 版。

与同仓库的 egui 移植（[`prd/desktop-egui-parity/`](../desktop-egui-parity/)）是同一类任务，本文档沿用其需求框架，差异点集中在「技术栈」「共享逻辑落点」两处（见第 6 节）。

## 2. 目标

1. **视觉对等**：配色、字号、字体、组件尺寸、间距、圆角、描边、阴影、动效曲线与 GPUI 一致；同一窗口尺寸与 DPI 下并排检查无感知差异。
2. **功能对等**：仓库加载/搜索/筛选/排序、状态检查、批量/单个同步、Token 管理、设置、主题、字号、窗口与列布局持久化、全部弹层与快捷键一致。
3. **性能不降**：启动时间、500 行列表滚动帧率、交互到重绘延迟、内存占用均不低于 GPUI（指标口径见第 5 节）。
4. **工程兼容**：新增独立应用目录并复用 `crates/gfs-*`；不修改 GPUI 应用；遵循仓库命名、注释、README、PRD 与构建约定。
5. **可验证**：样式、功能、性能三个维度逐项对比，保留截图、差异图、测试与测量数据。

## 3. 功能清单

清单以 GPUI 源码（`apps/desktop-gpui/src/app.rs` 及 `ui/`）为准，逐项对照实现。

### 3.1 启动与窗口

- CLI：`--theme dark|light`、`--fixture`、`--opaque-window`、`--page repos|tokens|settings`；另提供 `--stats` 写出帧耗时统计。
- 默认窗口 1180×760，最小 980×640，居中或恢复上次位置/尺寸/最大化状态；bounds 变化后 400ms 防抖保存，退出立即保存。
- 无边框标题栏：应用图标、标题、当前 Token 名、搜索框（仅仓库页）、主题切换、最小化/最大化(还原)/关闭；拖动、双击最大化、边缘缩放。
- Windows 11 使用 Mica，Windows 10 或 `--opaque-window` 使用不透明背景；标题栏暗色跟随主题。
- 跟随系统「减少动态效果」。

### 3.2 导航与页面

- 侧边导航展开 184px / 收起 48px（无宽度动画）；三页：仓库、令牌、设置。
- 选中项指示条 220ms 滑动、折叠按钮、底部 Token 入口与向上展开的 Token 列表。
- 页面切换 160ms 淡入上浮（首页首帧同样播放）。

### 3.3 仓库页

- 页头标题/副标题/重新加载仓库。
- 指标带：仓库总数、Fork 数、落后上游、已选 Fork。
- 工具栏：Fork/全部、全部/落后/领先/最新/异常（带计数）、检查状态、同步选中（N）、详情栏开关；随表格宽度在「完整 / 去计数 / 仅图标」三档间降级，窄宽度下检查/同步退化为 32px 图标按钮。
- 表格：固定选择列与名称列，其余列可水平滚动；两行表头（汇总 + 列名/排序箭头）；行高 30；复选框与全选/半选；状态点与文本；最新提交相对时间；描述与主页链接；详情行高亮；右键菜单；列宽拖动/双击自适应；列拖动换位；上下滚动条常显与滚轮滑行。
- 详情栏：仓库地址、描述、状态、错误详情、信息行、主页、打开/检查/同步；可拖动宽度、双击恢复。
- 空 Token、加载中、暂无仓库三种空态。

### 3.4 检查与同步

- 批量检查当前过滤结果中的 Fork；单个检查；进度与状态实时更新。
- 同步前确认；结果区分已更新/本来最新/冲突/失败；Toast 汇总；忙碌时禁用操作。
- `--fixture` 模式使用 500 行演示数据并模拟检查/同步结果。

### 3.5 令牌页

- 新增/编辑 Token（名称、Token、掩码切换、清除、取消）。
- Token 列表：当前标记、设为当前、显示/隐藏、编辑、删除确认。
- DPAPI 加密持久化；编辑当前 Token 或切换 Token 后重新加载仓库；删除当前 Token 后的回退。

### 3.6 设置页

- 外观：跟随系统/亮/暗。
- 字号缩放：100%/110%/125%。
- 并发数：2/4/8。
- 关于：版本号、框架说明（显示 `Rust + Slint`）、GitHub API 文档链接。

### 3.7 键盘与剪贴板

- Ctrl+F 搜索、Ctrl+B 折叠导航、Ctrl+1/2/3 切页。
- Ctrl+A 全选当前结果、Ctrl+C 复制详情仓库名、Ctrl+Shift+C 复制详情文本。
- `/` 聚焦搜索、Space 切换详情行同步勾选。
- 上下/Home/End/PageUp/PageDown 在过滤结果内移动详情行并滚动到视口顶部。
- Escape 按「Token 菜单 → 表菜单 → 对话框 → 清空搜索」优先级关闭。
- 输入框聚焦时不拦截 Ctrl+A/C、方向键等文本编辑快捷键。

## 4. 视觉规格

以下数值由 GPUI 源码逐文件提取（`theme.rs`、`ui/*.rs`、`resources/theme.json`），实现时仍以源码为准。**注意：`theme.json` 的 `layout`/`fontSize` 块已过期且未被代码读取，`theme.rs` 常量才是真实值。**

### 4.1 令牌与字体

- 色板令牌（dark / light）全部取自 `theme.json`：`accent #497ef7/#2b62ef`、`ink #eef2f9/#0f1216`、`window-bg #0b0d12/#fafcff`、`ink-2 #9298a5/#66696f`、`ink-3 #6d727b/#92959c`、`layer`、`layer-strong`、`hover`、`hover-strong`、`press`、`stroke`、`stroke-strong`、`control`、`control-hover`、`control-checked`、`flyout`、`success #00bc7d/#009966`、`warning #fe9a00/#e17100`、`danger #ff6467/#e7000b`、`scroll-thumb`、`scroll-thumb-hover`、`tip`。
- 派生色：`control_edge = remainder(stroke, stroke-strong)`；`surface = window-bg 混 layer`；输入框聚焦态 `mix(control, accent, 0.09)`；强调按钮悬停 `brighter(accent)`；状态色映射 落后→warning、领先/检查中→accent、最新/已同步→success、异常→danger、未知→ink-3。
- 字体：正文 `Segoe UI Variable Text`；页面标题/指标数字/表头汇总 `Segoe UI Variable Display`；Token 值 `Cascadia Mono`；CJK 回退 `Microsoft YaHei UI`。字重全部常规，仅指标数字为 **330**。行高 1.4。
- 字号缩放 0.8–1.5，只缩放字号，不缩放内边距与控件高度。
- 缓动：`ease_out = cubic-bezier(.1,.9,.2,1)`、`ease_enter = (.33,1,.68,1)`、`ease_move = (.33,0,.1,1)`、入场回弹 `(.34,1.56,.64,1)`、`there_and_back = sin(π·ease_enter(t))`。

### 4.2 关键尺寸

| 区域 | 规格 |
|---|---|
| 窗口 | 1180×760，最小 980×640，页面内边距 12 |
| 标题栏 | 高 48；左簇 `pl 12 pr 4 gap 10`；品牌图标 24、标题 14px、Token 名 12px；搜索框宽 `clamp(30%, 180, 480)` 高 32；`Ctrl+F` 提示片 11px；标题按钮 **46×32**（主题、最小化、最大化/还原、关闭，关闭悬停 `danger`） |
| 导航 | 184/48；条目 36 高、间距 4、圆角 4、图标 14、文字 13；指示条 3×16 圆角 2 accent，220ms |
| 状态栏 | `px 16 pt 6 pb 8`，12px，点 6px；进度条 120×3 |
| 指标带 | 高 78、上下外边距 12、圆角 8、1px `stroke`、底 `surface`；四等分卡片 `px 12 gap 3`，数字 22px/330、行高 1.05 |
| 页头 | 高 32，标题 20px、副标题 12px |
| 工具栏 | 高 48、`px 12 gap 12`；分段控件高 32、选项 26 高 `px 10` 圆角 4、胶囊 250ms `ease_move` |
| 表格 | 表头 52（汇总 15px Display + 列名 12px）、行高 30、单元格左右内边距 10、选择列 36、名称列 280（180–900）、状态 130（90–320）、最新提交 110（86–240）、描述 240（120–800）、主页 110（70–360）；复选框 16×16 圆角 4；状态点 7px |
| 表头/行菜单 | 宽 250、`p 4`、圆角 8、1px `stroke-strong`、不透明 `flyout`、无阴影；项 30 高 `px 10 gap 10`；子菜单偏移 `+250+4` |
| 详情栏 | 默认 348（300–560），200ms 展开；分隔条热区 8px、把手 2×32 |
| 对话框 | 宽 440、圆角 8、`p 20`、遮罩黑 28%；无开合动画 |
| Toast | 单条，`right 20 bottom 42`，宽 360、圆角 8、`shadow_lg`、`p 12`、文字 12px，5 秒 |
| Tooltip | 不透明 `flyout`、1px `stroke`、`shadow_md`、圆角 6、约 `4px 8px` 内边距、14px；悬停 500ms 后出现、离开 300ms 后消失；位置为指针右下方 13px（gpui-kit 实测行为，需求初稿写的“触发物上方 12px 居中”与实际不符），越界时向内钳制 |
| 滚动条 | 轨道 10px 透明、滑块 4px（悬停 6px）、圆角 2/3、最小长度 17、常显 |

### 4.3 需原样保留的 GPUI 细节

- 应用按钮**从不**显示手形光标；导航项、菜单项、分段选项、复选框、链接等显示手形光标；列缘与分隔条显示列缩放光标。
- 指针距列右缘 **4px** 内（代码常量 `EDGE_REACH = 4`，注释写的是 5）显示 2px `accent@0.8` 指示线，拖动中为 `accent`。
- Token 下拉菜单的 `top` 按整个视口高度计算，会盖住底部入口约 9px，而非悬浮其上。
- 对话框卡片半透明（96%），菜单面板不透明。
- 分段控件胶囊阴影亮暗两套主题都有。
- 详情栏状态片没有背景色。
- 减少动态效果时：图标动效、分段胶囊滑动、指示条/面板过渡、页面入场全部跳到终态，加载圈停在 12 点钟位置；Tooltip 入场动画不受影响。

### 4.4 允许的差异

- 不同文本栅格引擎（GPUI 走 DirectWrite，Slint 走 swash）产生的亚像素字形差异。
- **等宽数字**：GPUI 全局开启 `tnum`，Slint 1.19.1 未暴露 OpenType feature 开关，数字为比例宽度（单字形相同，多位数字总宽可能相差 1px 级）。
- 关于页显示 `Rust + Slint`。
- 最大化按钮的 Windows Snap Layouts 悬浮面板、标题栏右键系统菜单不保证出现。

## 5. 性能目标

| 指标 | 口径 | 目标 |
|---|---|---|
| 启动到窗口可见 | 外部脚本：进程创建 → 首个可见主窗口；各 5 次取中位数 | ≤ GPUI + 50ms，力争不高于 GPUI |
| 空闲内存 | `--fixture` 500 行，10s 时 Working Set / Private Bytes | ≤ GPUI + 16MB，力争低于 GPUI |
| 滚动/动效帧间隔 | `--stats` 记录帧时间戳，p50 / p95 / p99 | p95 ≤ 16.7ms、p99 ≤ 33ms，且各项不劣于 GPUI |
| 输入到可见重绘 | 原生输入事件时间戳 → 该帧渲染完成 | p95 ≤ GPUI + 16ms 且 ≤ 100ms |
| 空闲行为 | 无输入/动画/网络事件 | 不持续重绘，CPU 接近 0 |

## 6. 约束与已知偏离

- **不修改 `apps/desktop-gpui/**`**（沿用 egui 任务约定，GPUI 为冻结基准）；`default-members` 与 `github-fork-sync.exe` 保持不变。
- **`apps/desktop-egui/**` 的改动范围**：仅允许把已复刻的状态机切换为 `gfs-state` 的薄转发层（`state.rs` / `state_table.rs` / `icon_name.rs` / 布局常量再导出）及相应依赖，不改变 egui 端任何行为与视觉。该目录其余内容不动（其正被另一会话并发修改 Flutter/FFI 相关部分）。
- **共享逻辑落点**：与 UI 框架无关的状态机已提取为 `crates/gfs-state`（egui 与 Slint 共用；egui 迁移后仅保留薄转发层），符合 AGENTS.md「跨端逻辑下沉 crates」；先前 egui 在应用内复刻的已知偏离随之消除。
- **Slint 许可**：Slint 以 `GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-3.0` 发布，与项目的 MIT 不同。应用自身源码仍为 MIT；二进制整体按所选 Slint 许可分发。
- 三端共享 `%APPDATA%\github-fork-sync\settings.json`、`tokens.dat` 与日志目录，不新增数据路径；AUMID 为 `github-fork-sync-slint`。
- 不引入 WebView、前端框架、服务端或新功能。
- 未经用户明确要求不提交 Git。

## 7. 验收标准

1. `cargo fmt --check`、`cargo clippy --workspace --all-targets`、`cargo test --workspace` 通过。
2. `cargo build -p github-fork-sync-slint --release` 产出 `target/release/github-fork-sync-slint.exe`；`cargo build --release` 仍只产出 GPUI 的 `github-fork-sync.exe`。
3. 第 3 节功能清单逐项通过（含 fixture、真实数据、Token 增删改、检查/同步、快捷键、持久化、两版交替启动的数据互操作）。
4. 截图矩阵并排检查无感知差异；关键几何误差 ≤1px，纯色区域色值与令牌一致。
5. 性能数据达到第 5 节目标，证据保存在本地 `.screenshots/`。
6. README 已补充新应用一览、启动、构建、产物与验证脚本，并说明与 GPUI 基准的功能对应及差异。
