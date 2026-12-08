# 验收记录：multi-flutter（2026-12-06）

## 1. 环境与版本

| 项 | 实测 |
|---|---|
| OS | Windows 10.0.26300 x64，系统缩放 175% |
| Rust | 1.100.0（仓库 toolchain） |
| Flutter / Dart | 3.50.2 / 3.14.2 |
| flutter_rust_bridge | 2.13.0（codegen 与运行时一致） |
| window_manager | 0.7.2 |
| 渲染后端 | Windows 默认 Impeller（GLESSDF） |

Flutter SDK 由 `mirrors.tuna.tsinghua.edu.cn/git/flutter-sdk.git` 升级到 3.50.2，引擎产物从 `storage.flutter-io.cn` 获取。

## 2. 构建与静态检查

| 检查 | 结果 |
|---|---|
| `cargo fmt -p gfs-ffi -- --check` | 通过 |
| `cargo clippy -p gfs-ffi --all-targets` | 通过（仅 gfs-settings 既有 warning） |
| `cargo test -p gfs-ffi` | 4/4 通过 |
| `cargo test --workspace --exclude github-fork-sync-slint` | 通过 |
| `cargo test --workspace` | **失败**：`apps/desktop-slint` 的 2 个 scroll 测试为在制品既有问题，本次未修改该应用 |
| `cargo build --release` | 通过；`target/release/github-fork-sync.exe` 生成 |
| `flutter analyze` | 无 error/warning；65 条 info（主要为 Flutter 3.50 对 `material.dart` 的迁移提示） |
| `flutter test` | 23/23 通过 |
| `flutter build windows --debug` | 通过 |
| `flutter build windows --release` | 通过；产物 `build/windows/x64/runner/Release/github-fork-sync-flutter.exe` + `gfs_ffi.dll` |
| `flutter build apk --release --target-platform android-arm64` | 通过；`build/app/outputs/flutter-apk/app-release.apk`（30.0MB） |

Android 构建为通过 AGP 9.1.1（Flutter 3.50 最低要求）完成；Gradle 对 Kotlin 插件版本给出非致命升级提示。

Flutter 测试包含：
- `desktop_smoke_test.dart`：fixture 渲染、点击行/详情、复选框、表头菜单、筛选、Ctrl+B、同步确认；
- `desktop_state_test.dart`：菜单锚点/子菜单 hover、详情栏拖拽/恢复、窗口 bounds 往返、列宽/列顺序、键盘 Escape 优先级、Token 新增/编辑/切换/删除；
- `tokens_parity_test.dart`：与 GPUI `theme.json` / `theme.rs` / `layout.rs` 逐值核对；
- `widget_units_test.dart`、`icon_render_test.dart`。

## 3. 视觉对比

截图位于 `.screenshots/verify-flutter/`：

- `scenarios/repos-dark.png`、`repos-light.png`、`tokens-dark.png`、`settings-dark.png`（1180×760 逻辑像素，离屏渲染）；
- `scenarios/mobile-dark.png`（390×844）、`tablet-dark.png`（800×1000）；
- `gpui-ref/repos-dark.png`（GPUI 同机同窗口尺寸，2065×1330 物理 / 175%）；
- `side-by-side-dark.png`、`gpui-dark-1180.png`、`diff-dark.png`。

结果：
- 采样纯色区域与 GPUI 完全一致：背景 `(11,13,18)`、指标带 `(23,25,30)`、表格卡 `(35,37,41)`、标题栏 `(31,32,37)`。
- 并排检查：标题栏、导航、指标带、工具栏三档、表格列/行、详情栏、状态栏、亮暗主题布局一致；工具栏在 624px 表格宽度下与 GPUI 一样降级为「Fork/全部 + 状态图标 + 三个 32px 图标按钮」。
- 差异百分比 29.78%（GPUI 2065px 下采样到 1180 后逐像素比较）。该数值主要来自不同文本栅格引擎的亚像素差异与下采样，不代表布局差异；只作为后续回归趋势参考，验收以并排检查与几何抽样为准。

## 4. 性能实测

同机、`--fixture --opaque-window`、各取多次中位数（Flutter 4 次，GPUI 3 次）：

| 指标 | GPUI | Flutter | 差值 | 约定目标 | 结论 |
|---|---:|---:|---:|---|---|
| 启动到窗口可见 | 1214.7 ms | 2061.2 ms | +846.5 ms | ≤ GPUI + 150 ms | **未达标** |
| 5s Working Set | 85.5 MB | 151.0 MB | +65.5 MB | ≤ GPUI + 80 MB | 达标 |
| 5s Private Bytes | 75.1 MB | 284.8 MB | +209.7 MB | ≤ GPUI + 80 MB | **未达标** |
| 10s Working Set | 85.0 MB | 147.0 MB | +62.0 MB | ≤ GPUI + 80 MB | 达标 |
| 10s Private Bytes | 74.7 MB | 278.8 MB | +204.1 MB | ≤ GPUI + 80 MB | **未达标** |

补充实验：
- 关闭运行时 `SegUIVar.ttf` 注册：启动 2106ms（字体注册约 280ms）。
- 字体注册与 Rust 初始化并行后：启动从 2385ms 降到 2111ms。
- 切换 Skia（`GFS_DISABLE_IMPELLER=1`）：启动 2290ms、Working Set 163MB、Private 178MB。启动与 Working Set 更差，Private 更好；当前默认仍选 Impeller。

原因判断：启动差距主要来自 Flutter 引擎初始化（AOT/Impeller/插件注册）与首帧前的 Rust/窗口初始化；Private Bytes 差距来自引擎与图形栈的提交内存（Working Set 已在容差内）。

未完成：Flutter 端到端输入延迟与滚动帧耗时。`measure-input-latency.ps1` 在 GPUI 上得到 p50 25.5ms / p95 47.6ms；Flutter 窗口在测试机上被其他应用窗口遮挡，hover 轮询未取得可靠样本（脚本已尝试置顶）。滚动帧耗时也需要在无遮挡环境补测。

## 5. 功能实现与已验证项

已实现：
- 三档布局：手机底栏、平板左侧导航栏、桌面三栏；
- 桌面标题栏（搜索、主题、最小化/最大化/关闭、拖动/双击最大化）、导航（折叠、指示条、Token 弹层）、状态栏（进度/并发/已选）；
- 仓库页：指标带、工具栏三档、虚拟表格、固定选择/名称列、横向滚动、列宽拖动/双击自适应、列拖动换位、表头/行右键菜单与子菜单、详情栏拖拽/恢复、键盘快捷键、滚轮滑行、常显滚动条；
- 令牌页（新增/编辑/显示隐藏/设为当前/删除确认）、设置页（主题/字号/并发/关于）、同步确认对话框、Toast、自定义 Tooltip；
- 窗口 bounds/列表布局/详情宽度持久化，Windows 与 GPUI 共享 APPDATA/DPAPI 数据；
- 移动端：下拉刷新、长按操作面板、底部抽屉、44dp 触控热区、返回键只处理真实浮层。

已验证：
- 单元/组件测试覆盖上述核心状态与交互；
- 截图矩阵覆盖三页、亮暗、手机/平板/桌面；
- GPUI/Flutter 同一 fixture 数据、同一窗口尺寸截图并排一致。

尚未验证（需后续补齐）：
- 右键菜单/列拖拽/列换位/滚轮滑行的截图级或真机交互验证（状态机测试已覆盖菜单与列顺序，视觉未逐帧比对）；
- 窗口拖动/缩放/最大化恢复、关闭时 bounds 保存的真机手动验证；
- Android 双 ABI（`arm64-v8a,x86_64`）的完整 release 构建（本次只验证 arm64；Gradle 默认已改为这两个 ABI）；
- iOS 构建（Windows 上无法执行；已在 Debug/Release xcconfig 中加入 `libgfs_ffi.a` 搜索路径与 `-force_load`）；
- 真实 Token 联网流程（fixture 已覆盖检查/同步；真实网络受环境限制未测）；
- Flutter 输入延迟与滚动帧率（见第 4 节）。

## 6. 已知差异

- 文本栅格化：Impeller/Skia vs DirectWrite，亚像素字形差异；字体族、字号、行高、字重已按 GPUI 对齐。
- Windows 11 Snap Layouts 悬浮面板不保证（与既有 egui/Slint 移植口径一致）。
- 关于页显示 `Rust + Flutter 3.50 · Windows 原生多端应用`。
- 分发形态为 exe + `gfs_ffi.dll` + Flutter data 目录，而非 GPUI 单 exe。
- Mica 仅设置 DWM backdrop，内容面不透明；视觉与 GPUI 截图一致。
- 移动端无 Segoe/Cascadia，使用随包 Inter / JetBrains Mono。

## 7. 后续建议

1. 若必须满足启动容差：在 `main` 中先 `runApp` 一个与窗口底色一致的启动壳，再异步初始化 Rust/窗口后替换为完整 UI；代价是首帧到内容出现之间约有 0.8–1s 的过渡画面。
2. 若必须满足 Private Bytes 容差：改用 Skia（Private 178MB）并接受启动 +180ms 与 Working Set +15MB；或进一步裁掉 Windows 上未使用的插件注册。
3. 在无其他窗口遮挡的环境补测输入延迟与滚动帧耗时（脚本已提供）。
4. 用 macOS 完成 iOS 静态库链接与真机构建验证。

## 8. 布局对齐审计（2026-12-08）

- 平板（≥600）详情由底部抽屉改为右侧面板：宽度 clamp 300–560，四角 12px 圆角，禁用下拉关闭；手机仍保持底部抽屉与拖拽关闭。
- 仓库行长按/复选框加入 `HapticFeedback`；`SafeArea` 默认已覆盖左右横屏安全区。
- `tokens_parity_test.dart` 增加分段阈值 940/700 与 `gfs-state/layout.rs` 的逐值核对；行高 84/62 已在 widget 测试中守卫。
- 本机 Flutter 为 3.47.6（Dart 3.13.5），低于仓库要求的 Flutter 3.50.2（Dart 3.14），本次仅完成 `dart format` 与静态代码修改；`flutter analyze/test/build` 需在 3.50.2 环境复跑。

### 第二轮复核（2026-12-08 晚）

- 桌面分段阈值 940/700/980 改用 `GfsDesktop.segmentFullThreshold` / `segmentNoCountsThreshold` / `compactActionsThreshold`，不再保留字面量。
- `TabletShell` 注释更新：平板已是 76px rail + 仓库页右侧详情面板，不再是“后续替换”。
- 本机仍受 Flutter 3.47.6 < 3.50.2 限制，未执行 analyze/test。
