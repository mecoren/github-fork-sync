> 2026-12-12 起，`apps/multi-nsh` 已升级到 **nsh 0.9.0 + nsh-miuix 0.1.5**，UI 全面改用 miuix 组件，视觉基准由 GPUI 像素对齐改为 miuix / HyperOS 设计规范。当前版本的验收口径见 `prd/multi-nsh-miuix/`，本文件中关于 0.8.1 / GPUI 视觉对等的描述仅作历史记录。

# 需求：multi-nsh（Native Shell / nsh 端）

## 1. 背景

`apps/desktop-gpui` 是仓库的功能与视觉基准。本任务用 nsh 0.8.1 新增 `apps/multi-nsh`，
在不改后端 `crates/gfs-*` 的前提下复刻 GPUI 端的页面、视觉、交互与数据行为，并覆盖 nsh 支持的平台。

## 2. 目标

1. **功能对等**：仓库 / 令牌 / 设置三页，导航折叠、筛选排序、搜索、表格、详情栏、Token CRUD、对话框、
   Toast、快捷键、窗口位置与大小持久化、主题与字号缩放，全部与 GPUI 端一致。
2. **视觉对等**：配色、字号、间距、组件尺寸、圆角、阴影、动效与 GPUI 端一致；沿用 `resources/theme.json`
   与 `crates/gfs-state/src/layout.rs` 的共享常量。
3. **性能不下降**：启动到窗口可见、5s/10s 内存、空载 CPU 不高于 GPUI 基线。
4. **架构兼容**：仅新增 `apps/multi-nsh`，复用 `gfs-state` 等 `crates/gfs-*`，不复制后端逻辑。
5. **全平台**：同一 Rust root 覆盖 Windows / Android / iOS / macOS / Linux；本机验收 Windows 与 Android。

## 3. 验收

- `cargo fmt --check`、`cargo clippy -p multi-nsh --all-targets`、`cargo test -p multi-nsh`、
  `cargo build -p multi-nsh --profile quick` 退出码 0。
- Windows：`--fixture --theme dark|light --opaque-window` 启动，三页渲染；截图与 GPUI 同场景比较，
  关键几何 ≤1px，整图差异处于仓库既有 5–16% 区间（本端实测 4.2–8.5%）。
- 功能清单逐项核验：筛选、搜索、行选择、详情开关/拖拽、右键菜单、Token 新增/编辑/删除/显隐、
  对话框、Toast、主题与字号、窗口持久化。
- Android：`nsh package --target android` 产出 APK；安装启动后使用移动端信息架构（安全区顶栏 + 底栏 + 单列仓库卡片 + 全屏详情），
  Token 可用 Android Keystore 保护的密钥保存并在重启后读回。
- 性能：启动时间与内存不高于 GPUI；记录脚本输出。

## 4. 允许的已知差异

- Windows 原生 caption 由 nsh 提供（46×32，支持 Snap Layouts）；主题切换时 caption 跟随窗口外观而非应用色板。
- 窗口始终使用不透明 `window-bg`，与 GPUI 实际渲染一致（GPUI 的 Mica 被主题背景覆盖）；`--opaque-window` 可共用启动脚本但对 nsh 无额外效果。
- 表格列宽拖拽与列顺序拖拽均已实现（列顺序为单位测试覆盖的表头拖拽）。
- 页面入场使用 nsh 原生 `AnimatedValue`（160ms）；详情栏宽度用单个任务内 16ms 步进的 200ms 过渡（与 GPUI 时长一致）。
- Android / iOS 的移动端布局与桌面三栏共享功能与信息架构，不逐像素复刻。
- iOS 本轮未构建（需 macOS + Xcode）；macOS / Linux 目标未在本机运行验证。
