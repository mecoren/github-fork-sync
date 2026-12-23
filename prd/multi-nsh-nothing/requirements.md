# 需求：multi-nsh 升级 nsh 0.10.1 + Nothing-inspired 界面重设计

## 1. 背景

`apps/multi-nsh` 之前基于 nsh 0.9.0 + `nsh-miuix` 0.1.5，视觉遵循 HyperOS / Miuix。
本轮需要：

1. 将项目使用的 nsh 升级到当前最新稳定版 **0.10.1**（`nsh-core`、`nsh-base`、
   `nsh-platform-windows` 同步固定，`vendor/nsh-core` 补丁同步迁移）。
2. 按给定的 Nothing 设计语言规范（v2 iter3，来源
   `https://stringers.io/brands/md/nothing.md`，参考图
   `https://stringers.io/brands/refs-zh/nothing.jpg`）重设计 App 界面；
   **只借鉴色彩、字体、圆角、排版与视觉密度，严禁使用 Nothing 的商标、Logo、
   品牌字体文件或原业务素材**。
3. 保留原有功能：仓库/令牌/设置三页、桌面三栏与移动端单列、搜索、筛选、排序、行选择、
   列宽/列顺序拖拽、右键菜单、详情拖拽、Token CRUD、主题/字号/并发设置、确认框、
   Toast、快捷键、窗口持久化。

## 2. 目标

- **框架升级**：依赖固定为 `nsh-core = "=0.10.1"`、`nsh-base = "=0.10.1"`（关闭默认
  features）、`nsh-platform-windows = "=0.10.1"`（`svg`）；移除 `nsh-miuix`。
- **设计系统自有化**：在 `apps/multi-nsh/src/theme.rs` 与 `src/ui/widgets.rs` /
  `src/ui/icons.rs` 建立应用自有设计层，不引入第三方视觉组件库。
- **视觉语言**：
  - 以纯黑底 + `#181818`/`#232323` tile 为主的深色主题，浅色主题为纸白/黑反相；
  - 冷灰阶文字（`#B1B3B3`/`#6F7070`），每屏最多一处红色点缀（`#E5162F` 深色 /
    `#C8102E` 浅色）；
  - 5×7 代码绘制点阵数字（未亮点保留，数字与 `×`/`:` 可用，不写中文）；
  - 中文标题 Light（≥24pt）、正文 Regular、不加粗；拉丁眉题用等宽 + 字距；
  - 26px widget 圆角、999px 胶囊按钮/分段/输入框、8px 小件圆角、发丝线；
  - 空态使用「全暗点阵圆盘 + 中心一颗红点」，不使用占位插画。
- **页面结构**：
  - 桌面：48px 标题条（品牌、当前 Token、搜索、刷新、主题）+ 184/48px 侧栏
    （<1080px 切底部胶囊导航）+ 页面头 + 点阵指标区 + 胶囊工具栏 + 数据网格/详情栏；
  - 移动端：安全区头部 + 单列点阵 widget 区 + 胶囊筛选 + 发丝线仓库列表 +
    底部胶囊导航 + 全屏详情；
  - 令牌页：胶囊输入框表单 + 已保存令牌列表 + 本地加密说明；
  - 设置页：发丝线分组行 + 模态选择器（外观/字号/并发）+ 关于与版本铭牌。
- **既有行为不退化**：所有状态变更仍走 `gfs-state` / `gfs-settings` / `gfs-vault`，
  UI 只做展示与交互适配。

## 3. 验收

- `cargo fmt -p multi-nsh --check`、`cargo clippy -p multi-nsh --all-targets`、
  `cargo test -p multi-nsh`（5 passed）、`cargo build -p multi-nsh` 通过。
- `cargo check -p multi-nsh -p github-fork-sync-dioxus` 通过，确认 `vendor/nsh-core`
  0.10.1 补丁仍解决同 workspace 的 taffy `flexbox_balance` 穷尽匹配问题。
- Windows fixture 截图核对：
  - 1180×760 深色/浅色：仓库（含详情栏）、令牌、设置；
  - 980×640 窄桌面：底部导航 + 两行工具栏；
  - 1600×900 宽桌面：完整列视图；
  - 强制移动端 420×860：仓库列表、令牌、设置、全屏详情、浅色主题。
- 截图只写入忽略目录 `/.screenshots/`，不进仓库。

## 4. 已知边界

- 官方 nsh CLI 0.10.1 会拒绝指向非 nsh checkout 的 `nsh-core` 路径补丁
  （`which is in no nsh checkout`）。根 workspace 为修复 Dioxus/Rune 同仓构建保留
  `vendor/nsh-core`；使用 nsh CLI 前需临时移除该 patch 并更新 `Cargo.lock`，完成后再恢复。
- 本机安装的 nsh CLI 为 0.10.0 nightly，版本与 0.10.1 依赖不一致，本轮未执行新的
  Android/iOS 打包；移动端布局用临时 420×860 桌面窗口强制 mobile 分支截图核对。
- 桌面端交互（对话框、右键菜单、设置选择器、拖拽）本轮未在未锁屏会话做真实鼠标/
  键盘回归，仅完成编译与静态布局级验证。
- 视觉只借鉴 Nothing 设计语言，不含 Nothing 商标、Logo、字体文件或产品素材。
