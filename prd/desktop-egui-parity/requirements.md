# 需求文档：GPUI 桌面端的 egui 1:1 复刻

## 1. 需求理解

在现有 `apps/desktop-gpui`（Rust + GPUI / GPUI Kit 0.11）之外，新增一个同样基于 Rust 的 egui 桌面端，实现功能、视觉与交互的完全对等，并保证启动、渲染帧率、交互延迟与内存等性能指标不低于 GPUI 版本。

## 2. 目标

1. **视觉对等**：配色、字号、字体、组件尺寸、间距、圆角、描边、阴影、动效曲线与 GPUI 一致；同一窗口尺寸与 DPI 下并排检查无感知差异。
2. **功能对等**：仓库加载/搜索/筛选/排序、状态检查、批量/单个同步、Token 管理、设置、主题、字号、窗口与列布局持久化、全部弹层与快捷键一致。
3. **性能不降**：启动时间、500 行列表滚动帧率、交互到重绘延迟、内存占用不低于 GPUI。
4. **工程兼容**：新增独立应用目录，复用 `crates/gfs-*`；不修改 GPUI 应用；遵循仓库命名、注释、README、PRD 与构建约定。
5. **可验证**：样式、功能、性能三个维度逐项对比，保留截图、差异图、测试与测量数据。

## 3. 功能清单

### 3.1 启动与窗口

- CLI：`--theme dark|light`、`--fixture`、`--opaque-window`、`--page repos|tokens|settings`。
- 默认窗口 1180×760，最小 980×640，居中或恢复上次位置/尺寸/最大化状态。
- 无边框标题栏：应用图标、标题、当前 Token 名、搜索框（仅仓库页）、主题切换、最小化/最大化(还原)/关闭；拖动、双击最大化、边缘缩放。
- Windows 11 使用 Mica，Windows 10 或 `--opaque-window` 使用不透明背景；跟随系统减少动态效果。
- 退出保存设置；重启恢复。

### 3.2 导航与页面

- 侧边导航展开 184px / 收起 48px；三页：仓库、令牌、设置。
- 选中项指示条滑动、折叠按钮、底部 Token 入口与向上展开的 Token 列表。
- 页面切换 160ms 淡入上浮。

### 3.3 仓库页

- 页头标题/副标题/重新加载仓库。
- 指标带：仓库总数、Fork 数、落后上游、已选 Fork。
- 工具栏：Fork/全部、全部/落后/领先/最新/异常（带计数）、检查状态、同步选中（N）、详情栏开关；窄宽度逐级降级为图标。
- 表格：固定选择列与名称列，其余列可水平滚动；表头两行汇总/列名+排序；行高 30；复选框与全选/半选；状态点与文本；最新提交相对时间；描述与主页链接；选中详情高亮；右键菜单；列宽拖动/双击自适应；列拖动换位；上下/左右滚动条与滚轮滑行。
- 详情栏：仓库地址、描述、状态、错误详情、信息行、主页、打开/检查/同步；可拖动宽度、双击恢复。
- 空 Token、加载中、暂无仓库三种空态。

### 3.4 检查与同步

- 批量检查当前过滤结果中的 Fork；单个检查；进度与状态实时更新。
- 同步前确认；同步结果区分已更新/本来最新/冲突/失败；Toast 汇总；忙碌时禁用操作。
- `--fixture` 模式使用 500 行演示数据并模拟检查/同步结果。

### 3.5 令牌页

- 新增/编辑 Token（名称、Token、掩码切换、清除、取消）。
- Token 列表：当前标记、设为当前、显示/隐藏、编辑、删除确认。
- DPAPI 加密持久化；编辑当前 Token 或切换 Token 后重新加载仓库；删除当前 Token 后的回退。

### 3.6 设置页

- 外观：跟随系统/亮/暗。
- 字号缩放：100%/110%/125%。
- 并发数：2/4/8。
- 关于：版本号、框架说明、GitHub API 文档链接。

### 3.7 键盘与剪贴板

- Ctrl+F 搜索、Ctrl+B 折叠导航、Ctrl+1/2/3 切页。
- Ctrl+A 全选当前结果、Ctrl+C 复制详情仓库名、Ctrl+Shift+C 复制详情文本。
- `/` 聚焦搜索、Space 切换详情行同步勾选。
- 上下/Home/End/PageUp/PageDown 在过滤结果内移动详情行并滚动到视口顶部。
- Escape 按「Token 菜单 → 表菜单 → 对话框 → 清空搜索」优先级关闭。
- 输入框聚焦时不拦截 Ctrl+A/C、方向键等文本编辑快捷键。

## 4. 视觉规格

以 `apps/desktop-gpui/resources/theme.json`、`apps/desktop-gpui/src/theme.rs` 与 `ui/` 组件为准，关键值：

- 窗口/标题栏/页面内边距/状态栏：1180×760 / 48 / 12 / ≈30。
- 导航：184/48px，条目 36px、间距 4px，指示条 3×16、220ms。
- 指标带 78px（上下外边距 12），卡片圆角 8px。
- 表格：表头 52px、行高 30px、选择列 36px、名称列默认 280（180–900）。
- 详情栏默认 348px（300–560），200ms 过渡。
- 基础字号 13px，缩放 0.8–1.5；字体 Segoe UI Variable Text/Display、Cascadia Mono、Microsoft YaHei UI 回退。
- 滚动条轨道 10px 透明、滑块 4px（悬停 6px）、常显。
- 动效：页面 160ms、导航 220ms、详情宽度 200ms、分段胶囊 250ms、图标 240–620ms。
- 色值、阴影、菜单/对话框/Toast 尺寸与内边距完全照搬 GPUI。

允许差异：不同文本栅格引擎产生的亚像素字形差异；egui 关于页显示 `Rust + egui`；最大化按钮的 Windows Snap Layouts 悬浮面板不保证出现。

## 5. 性能目标

| 指标 | 目标 |
|---|---|
| 启动到窗口可见 | ≤ GPUI 中位数 + 100ms，且尽量不高于 GPUI |
| 500 行空闲内存 | Working Set ≤ GPUI + 50MB；无持续增长 |
| 滚动/动效帧耗时 | p95 ≤ 16.7ms，p99 ≤ 33ms |
| 输入到可见重绘 | p95 ≤ GPUI + 16ms，且 ≤ 100ms |
| 空闲行为 | 无输入/动画/网络事件时不持续重绘，CPU 接近 0 |

## 6. 约束与已知偏离

- 用户明确要求**不修改 GPUI 应用代码与资源**。egui 端最初在应用内复刻 `app.rs` 状态逻辑（对 AGENTS.md「跨端功能逻辑下沉 crates」的已知偏离）；该偏离已在 Slint 端任务中消除：状态机提取为 `crates/gfs-state`，egui 的 `state.rs` / `state_table.rs` / `icon_name.rs` 与布局常量改为薄转发层，行为不变。
- GPUI 保持 `github-fork-sync.exe` 与默认构建；egui 产物为 `github-fork-sync-egui.exe`。
- 两版共享 `%APPDATA%\github-fork-sync\settings.json`、`tokens.dat` 与日志目录，不新增数据路径。
- 实测 GPUI 在当前机器上标题栏/导航/页面底色均为不透明主题色；egui 采用相同的不透明底色（DWM Mica 属性仍设置），不追求 OpenGL 透明表面的真实 Mica 透出，否则会退化成系统边框灰并与 GPUI 产生可见色差。
- 不引入 WebView、前端框架、服务端或新功能。
- 未经用户明确要求不提交 Git。

## 7. 验收标准

1. `cargo fmt --check`、`cargo clippy -p github-fork-sync-egui --all-targets`、`cargo test -p github-fork-sync-egui` 通过。
2. `cargo build -p github-fork-sync-egui --release` 产出 `target/release/github-fork-sync-egui.exe`；`cargo build --release` 仍产出 GPUI 的 `github-fork-sync.exe`。
3. 功能清单逐项通过（含 fixture、真实数据、Token 增删改、检查/同步、快捷键、持久化）。
4. 截图矩阵并排检查无感知差异；关键几何误差 ≤1px，纯色区域色值与令牌一致。
5. 性能数据达到第 5 节目标，证据保存在本地 `.screenshots/verify-*`。
6. README 已补充新应用一览、启动、构建、产物与验证脚本；PRD 记录最终结果。
