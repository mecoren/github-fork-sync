# 需求：multi-nsh 升级 nsh 0.9 + nsh-miuix

## 1. 背景

`apps/multi-nsh` 当前基于 nsh 0.8.1 + 自绘主题（`resources/theme.json`，对齐 GPUI 端）。
nsh 0.9.0 已发布（crates.io 最新稳定版，Rust 1.97+）；`nsh-miuix` 0.1.5 同时发布，
是面向 nsh 0.9 的 HyperOS / Miuix 设计语言组件库（纯 Rust nshm，桌面与移动端共用）。
本任务把 `apps/multi-nsh` 整体升级到 nsh 0.9.0，并把 UI 层重建到 `nsh-miuix` 组件之上。

## 2. 目标

1. **框架升级**：`nsh-core` / `nsh-base` / `nsh-platform-windows` 固定到 `0.9.0`，
   新增 `nsh-miuix = 0.1.5`；修复 0.8→0.9 的 API 迁移（已知 `virtual_list`→`list`、
   `set_clipboard`→`set_clipboard_text`）。
2. **UI 全面 miuix 化**：根节点使用 `ThemeScope`，桌面外壳使用 `Scaffold` +
   `NavigationRail`（可折叠、玻璃样式，官方 262px 宽度），移动端使用 `Scaffold` +
   `NavigationBar`；桌面窗口窄于 1080px 时同样切换为 `NavigationBar`；
   按钮、输入框、菜单、对话框、开关、滑块、标签页、进度、卡片、文本、图标全部换成
   `nsh-miuix` 原生组件。
3. **布局不变**：保留仓库 / 令牌 / 设置三页与桌面三栏（导航 + 内容 + 详情）结构；
   保留标题栏、状态栏、页面头、指标卡、工具栏、表格、详情栏、移动端单列与全屏详情。
4. **功能对等**：筛选、排序、搜索、行选择、列宽拖拽、列顺序拖拽、右键菜单、详情开关/拖拽、
   Token CRUD、对话框、Toast、快捷键、窗口持久化、主题/字号设置全部保留。
5. **全端适配**：桌面与移动端共用 `crates/gfs-*` 状态机，只做展示与交互适配；
   移动端使用安全区与底部导航，桌面端使用侧边栏，桌面窄窗口（<1080px）切换为底部导航；
   仓库列表工具栏在表格宽度不足 940px 时把筛选页签折到第二行，避免裁切。

## 3. 验收

- `cargo fmt --check`、`cargo clippy -p multi-nsh --all-targets`、`cargo test -p multi-nsh`、
  `cargo build -p multi-nsh` 退出码 0。
- Windows 启动三页正常，无 miuix 组件叠层/命中/尺寸冲突；截图记录到 `/.screenshots/`。
- 桌面：侧边栏折叠/展开、Token 页脚菜单、搜索、筛选、表格列宽/列顺序、详情拖拽、
  主题切换、字号缩放可用。
- 移动端（Android）：`nsh package --target android` 可构建（本机工具链允许时），
  安全区、底部导航、返回手势、Token 持久化可用。
- 与 `nsh-miuix` 官方示例一致：使用 `ThemeScope` + `Scaffold` + 内置导航/表单/浮层组件，
  不自绘替代品。

## 4. 允许的已知差异

- 视觉基准从 GPUI 像素对齐改为 nsh-miuix / HyperOS 设计语言；字体使用 miuix 内置 MiSans
  与语义字号，不再使用仓库 `theme.json` 的 GPUI 色板。
- 仓库表格是业务数据网格，miuix 无对应表格组件：保留表格结构，用 miuix 的 Surface /
  MiuixText / Divider / DropdownMenu / 虚拟列表组合实现，不使用第三方控件。
- Windows 原生 caption 按钮仍由 nsh 平台提供；标题栏为窗口拖拽区，使用 miuix 图标与语义色，
  但不属于 miuix 组件库（平台窗口 chrome）。
- 0.8 端的自定义图标悬停动效（Spin/Swing/Nudge/Pop）不再保留，改用 miuix 组件的原生
  按压/弹性动效。
- 0.8 端的 GPUI 截图像素比对不再作为验收项。
