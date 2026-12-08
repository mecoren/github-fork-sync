# 需求：非 GPUI 端布局对齐与框架特性补齐

## 1. 背景

仓库内除 GPUI 基准外还有 9 个 UI 实现：Tauri、iced、egui、Dioxus、Slint、CPUI、Compose、Flutter、React Native。历史 parity 文档记录了 1:1 验收，但本次逐文件审计发现桌面端存在可量化的布局漂移，移动端存在状态源不一致与宽屏布局缺口。

## 2. 目标

1. 所有桌面端（Tauri、iced、egui、Dioxus、Slint、CPUI）在 1180×760、100% 与 110%/125% 字号下，关键几何与 GPUI 一致（误差 ≤1 逻辑像素）：
   - 标题栏 48、导航 184/48、条目 36/间距 4、页面内边距 12、指标带 78（上下 12）、工具栏 48、表头 52、行 30、状态栏派生高度、详情 348（300–560）、选择列 36、名称 280（180–900）、单元格 10、菜单 250/行 30、对话框 440、Toast 360。
2. 交互行为对齐：选中行高亮不随详情栏显隐、详情宽度 200ms 过渡、列缘 resize 光标、分段控件 250ms 胶囊、页面入场 160ms、滚动条 4/6px 常显。
3. 移动端（Compose、Flutter、RN）按平台适配，但信息架构与状态语义一致：
   - 详情开合以 Rust `detailsShown` 为单一真相；
   - 手机底栏、平板 rail、≥980 三栏（Compose/Flutter 已有，RN 补齐）；
   - 44dp 触控热区、安全区、IME 避让。
4. 补齐各框架已文档化的能力缺口：CPUI 图标/分段动效与页面位移；Dioxus Tooltip、逐帧动画、滚动条拖拽、精确列宽 fit；Slint/Tauri 列缘 cursor；egui 字号缩放下的动态卡片高度。

## 3. 验收

- Rust 六端 `cargo fmt --check`、`cargo clippy -p <pkg> --all-targets`、`cargo test -p <pkg>`、`cargo build -p <pkg> --profile quick` 通过。
- Tauri `pnpm run typecheck && pnpm run build`，`cargo check -p github-fork-sync-tauri --features custom-protocol` 通过。
- Compose `:composeApp:compileKotlinDesktop :composeApp:desktopTest` 通过；Flutter `flutter analyze && flutter test` 通过；RN `npm run typecheck && npm test` 通过。
- 桌面端以 `--fixture --opaque-window`、1180×760、亮/暗截图，与 GPUI 同场景并排比对；关键边界误差 ≤1px。
- 审计表除平台固有限制外无未关闭项。

## 4. 允许的已知差异

- Windows 11 Snap Layouts 浮出、真实 Mica 透出（自绘标题栏/不透明 surface）。
- DirectWrite 与各框架字体栅格的亚像素差异、`tnum` 缺失。
- Compose 继续 Salt Player / SaltUI 视觉语言，不按 GPUI 像素复刻。
- RN expanded 采用移动列表 + 详情侧栏，不复刻桌面表头列拖拽。
