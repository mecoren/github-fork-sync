# 设计文档：GPUI 桌面端的 Flutter 多端复刻（multi-flutter）

## 1. 目标结构

```
crates/gfs-state/                  # 既有：与 UI 无关的状态机（不改）
crates/gfs-ffi/                    # FRB 桥，本次只做直通扩展
apps/multi-flutter/                # 由 apps/mobile-flutter 重命名
  pubspec.yaml                     # Flutter 3.50.2 / FRB 2.13.0 / window_manager 0.7.2
  flutter_rust_bridge.yaml
  lib/
    main.dart                      # CLI/dart-define、FRB、窗口恢复、首帧后显示
    app.dart                       # MaterialApp、主题/字号、Provider 注入
    src/
      bridge/                      # FRB 生成代码
      state/app_controller.dart    # 快照差分 + 命令直通 + 事件泵
      platform/
        effects.dart               # open_url / copy_text / focus_search / fit_column
        secure_store.dart          # 移动端 32 字节密钥
        window.dart                # window_manager + DWM MethodChannel + bounds 防抖
      theme/
        tokens.dart palette.dart typography.dart motion.dart metrics.dart
      layout/
        breakpoints.dart           # compact <600 / medium <980 / expanded
      ui/
        shared/                    # 按钮/分段/复选框/输入/Spinner/菜单/对话框/Toast/Tooltip/滚动条
        desktop/                   # titlebar nav statusbar repos(toolbar,table,metrics,details) pages
        tablet/                    # 导航栏 + 单内容栏 + 详情抽屉
        mobile/                    # 现有手机页面（迁移并修正）
  windows/                         # flutter create --platforms=windows 生成并改造
  android/ ios/                    # 现有工程补齐 Rust 链接
  scripts/                         # capture-matrix / compare-screenshots / perf / input-latency
prd/multi-flutter-parity/          # 本文档
```

## 2. 数据流

```
gfs-runtime(tokio) ─AppEvent▶ AppState ──pump_events()──▶ 快照
                                                             │
用户输入 ─AppController 命令▶ gfs-ffi ────────────────────────┤
                                                             ▼
                                             ValueNotifier<MetaSnapshot> / 行列表
                                                             │
                                              Widget 层只读快照并渲染
```

- **唯一权威**：`gfs_state::AppState`。Dart 不复制过滤/排序/状态机/文案。
- **事件泵**：`loading || checking || syncing` 时 16ms `Timer.periodic` 调 `handle.pump()`；有变化才 `refresh()`。空闲无轮询。
- **差分**：每次 `refresh()` 拉 `meta()`；仅当 `table_revision` 变化时拉 `rows()`。行列表按 `RowDto` 逐字段比较，只有变化行重建（桌面表格按可见行构建）。
- **副作用**：`take_effects()` 一次性队列；`OpenUrl/CopyText/FocusSearch/FitColumn` 由 Dart 解释。`take_scroll_target()` 把键盘移动的详情行滚到视口顶部。
- **Toast**：Rust 给 deadline，Dart 到期调 `pump()`；新 Toast 取代旧 Toast。

## 3. 技术栈与关键决策

| 决策 | 选择 | 理由 |
|---|---|---|
| UI 框架 | Flutter 3.50.2 | 2026-12 最新 stable；Windows 自 3.47 默认 Impeller |
| Rust 桥 | FRB 2.13.0，全部 `#[frb(sync)]` | 与现有移动端架构一致；无 isolate 调度开销 |
| 状态管理 | ValueNotifier + 自定义控制器 | Rust 已持有状态；引入 Riverpod/Bloc 只会增加重绘与依赖 |
| 窗口 | window_manager 0.7.2 + 自绘标题栏 | 0.7.2 明确支持 Flutter 3.50；DWM 细节用自建 MethodChannel |
| 依赖 | 不引入 flutter_acrylic（2 年未更新） | DWM 调用在 runner 内实现，避免过期插件 |
| 字体 | Windows 系统 Segoe UI Variable/Cascadia Mono；必要时运行时加载 `SegUIVar.ttf` | 不随包分发商业字体；可变轴显式设置 wght/opsz |
| 表格 | 自绘虚拟化（可见行 + 固定列 + 共享横向偏移） | Flutter 内置 Table/ListView 无法同时满足固定列、两行表头、列拖拽与自定义滚动条 |
| 滚动 | 移植 `scroll_glide.rs` 的 Chromium 滑行 | 与 GPUI 手感一致；触摸板像素滚动直接应用 |
| 动效 | 与 GPUI 相同的时长与 cubic-bezier | 逐帧公式一致，减少动态效果时跳终态 |
| 图标 | GPUI 同源 Lucide SVG + `flutter_svg` | 无需额外字体；按需解析 |

## 4. FFI 扩展（仅 `crates/gfs-ffi`）

| 能力 | 变更 |
|---|---|
| 菜单锚点 | `MenuDto` 增加 `x/y`；`open_repo_header_menu(key,x,y)`、`open_repo_row_menu(row,col,x,y)` |
| 子菜单 hover | 新增 `table_menu_hover(index,sub)`（桌面悬停展开；移动端仍用点击） |
| 详情栏 | `MetaSnapshot.details_width`；`begin_details_drag(x)`/`drag_details(x)`/`end_details_drag()`/`reset_details_width()` |
| 窗口 bounds | `window_bounds() -> Option<WindowBoundsDto>`、`save_window_bounds(x,y,w,h,maximized)`（读写 `Settings.window` 并保存） |
| 版本 | `flutter_rust_bridge = "=2.13.0"`，重新生成 Rust/Dart 绑定 |

`gfs-state` 不新增业务规则；其已有方法足以覆盖。桌面/egui/Slint 不受影响。

## 5. 桌面端实现要点

### 5.1 窗口与平台

- `main.dart` 解析 CLI（桌面）或 `GFS_*` dart-define（移动）；Windows 不传自定义数据路径，走 `gfs-settings` 默认值（`%APPDATA%` / DPAPI）。
- `window_manager`：无边框、最小 980×640、默认 1180×760 居中、恢复 bounds/maximized；`waitUntilReadyToShow` 后等首帧再 `show()`。
- runner 内 MethodChannel `gfs/window_effects`：`setDark(bool)`、`setMica(bool)`、`setRoundedCorners()`、`setAumid()`；主题切换/系统亮暗变化时同步。
- 6px 边缘 `startResizing`；标题栏空白区 `startDragging`；双击切换最大化；无 Snap Layouts（已知差异）。
- bounds 变化 400ms 防抖写回 `gfs-ffi` 的 `save_window_bounds`；退出前再保存一次。

### 5.2 主题与字体

- `theme.json` 复制进 Dart 常量；`tokens_parity_test` 直接读取 GPUI 源码校验。
- 派生色与状态色逐项移植；`surface` 用 `Color.alphaBlend`。
- 字号统一走 `GfsType.font(size) = size × fontScale`；固定尺寸不缩放。
- 字体 spike：先试系统族 + `FontVariation('wght',330)`；若 Display 无法解析，运行时 `FontLoader` 加载 `SegUIVar.ttf`，按角色设置 `opsz/wght`；失败退回 Segoe UI 并截图校准。
- `fontFamilyFallback` 固定为 `Microsoft YaHei UI, Segoe UI, Yu Gothic UI, Meiryo, Segoe UI Symbol`；`FontFeature.tabularFigures()`。
- 桌面禁用系统文字缩放（`TextScaler.noScaling`），只用应用字号设置。

### 5.3 外壳

- 标题栏：左簇、居中搜索（仅仓库页）、右侧主题 + 三个窗口按钮。
- 导航：184/48，指示条 `AnimatedPositioned` 220ms；底部 Token 弹层按视口高度定位。
- 状态栏：Token/计数/进度/已选与并发；`sync_selected` 总数取 `selected_ids.length`（与 GPUI 一致，包含非 Fork）。
- 页面切换：`AnimatedSwitcher`/自定义 160ms 淡入上浮，首页首帧播放。

### 5.4 仓库页

- 指标带：4 等分，数字 Display 330。
- 工具栏：分段控件按 `table_width` 三档；`< 980 × fontScale` 时检查/同步图标化。
- 表格：
  - 固定选择列 36 + 名称列；其余列在 `ClipRect + Transform.translate(sharedX)` 内。
  - 两行表头固定；`ListView.builder`（`itemExtent: 30`）虚拟化正文；横向滚动条独立。
  - 列宽拖动用 4px 命中区与 2px 指示线；松手才写回状态（避免设置文件高频写）。
  - 列拖动换位用 Overlay 幽灵 + 2px 插入线；固定列不可跨越。
  - 右键菜单坐标取全局位置传给 FFI；子菜单悬停调 `table_menu_hover`。
  - 行：详情选中 `accent@15%` + 3px 左条；同步选中 `hover`；悬停 `hover`。
  - `fit_column` 用 `TextPainter` 复刻 GPUI `fitted_width` 的测量口径。
- 详情栏：宽 348，拖拽 300–560；分隔条把手；双击恢复；200ms 开关。
- 滚动：移植 `scroll_glide`（100/3 px 每行、6–12 帧、速度接力、像素对齐）；Shift 横向；触摸板小增量直接应用。
- 滚动条：自绘 `RawScrollbar` 风格，常显 10px 轨道、4/6px 滑块、最小 17。
- 快捷键：映射到 `gfs-state.handle_key`；`typing` 由当前焦点是否在文本输入决定；输入框内不拦截编辑键。

### 5.5 浮层

- 统一 Overlay 层：Tooltip、Token 菜单、表菜单、对话框、Toast。
- 层级与 GPUI 一致：对话框 → Toast → Token 菜单 → 表格菜单；Tooltip 在菜单打开时抑制。
- 菜单按锚点 +4px 边界钳制；子菜单优先右侧，空间不足翻左侧。
- Tooltip 500ms/300ms、上方 12px、放不下翻下方。
- 对话框不播放开合动画；点击遮罩不关闭；Escape 关闭。

### 5.6 三档响应式

| 档位 | 宽度 | 布局 | 交互 |
|---|---|---|---|
| compact | <600 | 顶栏 + 底栏 + 单列 + 详情底部抽屉 | 触摸、长按菜单、下拉刷新、44dp |
| medium | 600–979 | 导航栏 + 单内容栏；详情侧滑/底部抽屉 | 触摸优先 |
| expanded | ≥980 | 桌面三栏（导航/表格/详情） | Windows 鼠标；触摸设备长按菜单、点按详情 |

输入设备与布局解耦：`PointerDeviceKind.mouse` 时启用 hover 与 Tooltip，触摸则禁用；所有档位共享同一状态与组件视觉。

## 6. 平台工程

### 6.1 Windows

- `flutter create --platforms=windows .` 生成 runner；`BINARY_NAME=github-fork-sync-flutter`。
- `scripts/build-windows-rust.ps1`：按 Debug/Release 构建 `gfs-ffi`，复制 `target/{debug,release}/gfs_ffi.dll` 到 `$<TARGET_FILE_DIR>`；CMake POST_BUILD 调用。
- runner 设置窗口标题「GitHub Fork 同步」、AUMID、最小尺寸；DWM MethodChannel。
- 复用 `apps/desktop-gpui/resources/app.ico` 与 `assets/icons/`。

### 6.2 Android

- Gradle Rust 任务默认 `arm64-v8a,x86_64`（避免缺失 ABI 启动失败）或补齐 `armeabi-v7a`。
- debug/release APK 构建验证。

### 6.3 iOS

- `scripts/build-ios-rust.sh` 产出 `ios/Frameworks/libgfs_ffi.a`。
- Xcode Run Script + `LIBRARY_SEARCH_PATHS=$(SRCROOT)/Frameworks` + `OTHER_LDFLAGS=-force_load .../libgfs_ffi.a`。
- 本机无法构建，PRD 标注待 macOS 验证。

## 7. 实施步骤与验证

| # | 步骤 | 验证 |
|---|---|---|
| 0 | PRD、改名、workspace exclude、清理生成物 | `cargo metadata` 可解析；无 `mobile-flutter` 引用 |
| 1 | Flutter 3.50.2 / FRB 2.13 / Windows runner / DLL / 窗口 | 空窗口 1180×760、无白屏；拖动/缩放/最小化/关闭 |
| 2 | FFI 扩展 + 控制器 | `cargo test -p gfs-ffi`；Dart 单测 |
| 3 | 设计系统与字体 spike | 组件画廊与 GPUI 并排；字体/行高/中文回退 |
| 4 | 桌面外壳 | 三页 × 亮暗截图；Ctrl+B/1/2/3 |
| 5 | 桌面仓库页 | 截图矩阵；坐标驱动点击结果一致；滚动帧耗时 |
| 6 | 令牌/设置/浮层/持久化 | 功能清单；GPUI/Flutter 交替启动数据互操作 |
| 7 | 移动端三档与手势 | 390×844 / 800×1280 / 1280×800 截图；Android 模拟器 |
| 8 | 三维验收与文档 | 截图 diff、功能表、性能 JSON、README/PRD |

## 8. 验证方案

- **静态**：`cargo fmt --check`、`cargo clippy --workspace --all-targets`、`cargo test --workspace`、`flutter analyze`、`dart format --output=none --set-exit-if-changed .`、`flutter test`。
- **构建**：`flutter build windows --release`、`flutter build apk --release`、`cargo build --release`（GPUI 不变）。
- **样式**：复用 `apps/desktop-slint/scripts/capture-matrix.ps1`（进程名/参数化）与 `compare-screenshots.ps1`；1180×760、100%、fixture、`--opaque-window`、亮暗两套；三页、工具栏三档、详情开合、菜单、对话框、Toast、空态、滚动、rail、wide/narrow。Impeller 下 `PrintWindow` 失败时回退 `BitBlt` 客户区截图。
- **功能**：PRD 功能表逐项；`integration_test` 驱动真实 FFI；坐标脚本同位置点击两版；fixture + 真实 Token；数据互操作。
- **性能**：`measure-performance.ps1`（启动/内存）与 `measure-input-latency.ps1`（hover 像素变化）各 5 次取中位数；Flutter `--stats` 记录 `SchedulerBinding` 帧时间；GPUI 用 PresentMon（若可用），否则以外部延迟 + 既有基线补证。证据存 `.screenshots/verify-flutter/`。

## 9. 风险与回退

| 风险 | 应对 |
|---|---|
| Segoe Display/330 解析失败 | 运行时加载 `SegUIVar.ttf` + 显式 wght/opsz；再退回 Segoe UI 并校准 |
| Impeller 截图/兼容问题 | 截图回退 BitBlt；必要时 `--no-enable-impeller` 对比渲染与内存后择优选 |
| Flutter 内存/启动超容差 | release + Impeller/Skia 对比、延迟加载 SVG/详情、复用行、关闭文字缩放；如实报告 |
| 无边框窗口缩放/阴影/Mica | window_manager + 6px 热区 + DWM 通道；Snap Layouts 记录为已知差异 |
| FRB 2.13 生成差异 | codegen 与运行时锁定 2.13.0；失败则暂留 2.12 并记录 |
| 表格拖拽/滚动偏差 | 按 `scroll_glide.rs` / `repo_table.rs` 常量移植，逐项截图与坐标驱动 |
| iOS 无法本机验证 | 完成链接配置与脚本，标注待 macOS 验证 |
