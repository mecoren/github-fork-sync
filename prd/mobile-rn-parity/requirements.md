# 需求：GPUI 桌面端的 React Native 移动端复刻（mobile-rn）

## 1. 背景

GPUI 桌面端（`apps/desktop-gpui`）是功能与视觉基准。Flutter 端已验证移动端信息架构与
`gfs-state` 复用方式。本次在 `apps/mobile-rn` 新增 React Native 0.88 移动端：

- 视觉令牌、组件尺寸、字体度量、阴影、动效与 GPUI 逐值一致；
- 业务逻辑全部在 Rust `gfs-state`，TypeScript 不做筛选、排序、状态机、菜单、文案或掩码；
- 交互以移动端为准：底栏、单列信息块、底部抽屉、长按菜单、下拉刷新、44dp 热区、Android 返回键。

## 2. 平台与技术栈

| 项 | 选择 |
|---|---|
| UI | React Native 0.88.1、React 19.3.1、TypeScript 6.0、Hermes、New Architecture |
| 动画/手势 | React Native Animated（native driver）+ PanResponder；不引入 Reanimated 原生依赖 |
| 列表/图标 | `@shopify/flash-list` 2.3.3、`react-native-svg` 15.16 + svg-transformer |
| 安全区 | `react-native-safe-area-context` 5.11 |
| 状态 | Rust `gfs-state` 为唯一权威；Zustand 只存快照 |
| Rust 桥 | `crates/gfs-ffi` 新增 C ABI + camelCase JSON；官方 TurboModule codegen（同步 JSI） |
| 原生 | Android Kotlin + Keystore；iOS Objective-C++ + Keychain |

交付：Android 构建并验证；iOS 工程、Podspec、Rust 交叉编译脚本，需 macOS/Xcode 最终验证。

## 3. 功能清单（与 GPUI 对等）

- 启动：设置/Token 加载、fixture 500 行、有 Token 自动加载、警告 Toast。
- 导航：仓库 / 令牌 / 设置三页；页面 160ms 入场。
- 仓库页：搜索（完整名 + 描述）、Fork/全部分段、状态筛选胶囊与计数、指标 2×2。
- 列表：固定行高 + FlashList 虚拟化、勾选（仅 Fork）、全选当前结果、详情选中高亮、相对时间与主页链接。
- 详情抽屉：完整字段、状态/错误详情、打开/检查/同步、关闭回写 `toggle_details`。
- 长按操作面板：完整渲染 Rust 菜单（查看详情/打开/复制子菜单/检查/勾选/同步/全选/清除），含禁用、勾选、分隔符与返回。
- 字段与排序：升降序、显示/隐藏、上下移、自动宽度、全宽、恢复默认。
- 检查/同步：批量与单个检查、进度、fixture 模拟、同步确认、冲突/失败详情与汇总 Toast。
- Token：新增/编辑/显隐/设为当前/删除确认；Keystore/Keychain 密钥 + AES-GCM 沙盒文件。
- 设置：系统/亮/暗主题、100/110/125% 字号、2/4/8 并发、关于与 API 文档。
- 全局：单条 Toast 5s、28% 遮罩对话框、减少动态、触觉反馈、Android 返回键。

## 4. 视觉与动效

- 25 个色板令牌逐值来自 `apps/desktop-gpui/resources/theme.json`；派生 `controlEdge`、`surface`、
  `selectionTint(accent 15%)`、`dangerTint(8%)`、状态色映射；菜单面板不透明，Toast 使用 GPUI `shadow_lg`。
- 字体：Inter Variable + JetBrains Mono；基准 13px / 行高 1.4 / 常规字重；指标数字 330；
  全局 tabular-nums；字号缩放 0.8–1.5，只缩放文字；关闭系统二次缩放（与 GPUI/Flutter 一致）。
- 尺寸：顶栏 48、搜索 36、指标单格 72、列表头 44、行高 84/62、底部导航 60、菜单行 44；
  按钮/输入视觉 32、热区 44/40；checkbox 16；圆角 4/6/8/12；描边 1。
- 动效：页面 160ms ease-out cubic、导航指示条 220ms、分段 250ms ease_move、抽屉 200/220ms、
  加载圈 1200ms 线性、图标按压 240–620ms、Toast 5s；减少动态时全部跳终态。
- 图标：与 GPUI/Flutter 相同的 41 个 Lucide SVG。

## 5. 移动端差异（有意为之）

- 启动页固定 Repos（可用启动参数 `--page` 覆盖），不恢复桌面 `start_page`。
- 系统主题实时跟随；主题按钮保留 GPUI 的 System → Dark → Light 语义。
- 非 Fork 行 checkbox 禁用（与 Flutter 一致，避免无效同步选择）；行操作菜单仍受 Rust 禁用逻辑约束。
- 列宽拖拽/分栏拖拽/悬停 Tooltip/常显滚动条/键盘快捷键不做呈现复刻；对应结果通过触摸 UI、
  字段面板、系统手势实现。`auto_width/full_width` 设置保留，但手机单列布局无视觉作用。
- 窗口最小化/最大化/关闭、Mica 属桌面窗口能力，移动端不适用。

## 6. 验收标准

1. `cargo fmt --check`、`cargo clippy --workspace --all-targets`、`cargo test --workspace` 通过。
2. `npm run typecheck`、`npm run lint`（0 error）、`npm test` 通过。
3. Android release APK 可构建；fixture 下 500/416、3 个选中、深/浅主题与全部页面/抽屉/对话框可操作。
4. 视觉：令牌、几何、字体度量与 GPUI 源逐值核对；截图矩阵与 GPUI/Flutter 并排检查。
5. 性能：见 design.md 第 8 节；同设备 Android Flutter 版为公平基线，GPUI 桌面数值仅参考。
6. README / PRD 更新，命令经过实际执行。

## 7. 非目标

- 不修改 GPUI / Tauri / egui / Dioxus / Slint / iced / Flutter 的现有行为。
- 不做平板多栏或 Windows/macOS 桌面 RN 端。
- 不新增业务规则；费用/网络策略沿用 `gfs-github` 现状。
