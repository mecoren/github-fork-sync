> 实现状态（2026-12-06）：Windows 桌面端与 Android 已实现并通过本机验证；视觉基准已按用户确认切换为 Salt Player（Windows/Android）界面语言，组件库使用 SaltUI 3.1.0（JVM 产物为 class file 69，桌面端必须 JDK 25）。iOS 的 Kotlin/Native + C ABI 方案未落地，窗口 Snap Layouts 未复现。详见 `verification.md`。

# Compose Multiplatform 设计

## 1. 架构决策

### 1.1 复用 Rust 核心，不在 Kotlin 重写业务逻辑

新增两层桥接：

- `crates/gfs-bridge`：平台无关的 JSON 快照/命令 API，内部直通 `gfs_state::AppState`。
- `crates/gfs-jni`：JNI 导出，桌面 JVM 与 Android 共用。

数据流：

```
Compose UI → AppController → CoreClient → JNI → gfs-bridge → gfs-state
                                                         └→ gfs-runtime / gfs-github / gfs-model / gfs-settings / gfs-vault
```

选择 `gfs-state` 而不是 `gfs-session` 的原因：`gfs-state` 是 Flutter 多端正在复用的状态机，包含 `handle_key`、Toast deadline、移动端菜单 heading、列宽/详情拖动等能力；`gfs-session` 是 GPUI/Tauri 的桌面专用状态机。为一套 Compose 代码同时服务桌面/移动端，必须使用 `gfs-state`，否则会出现两套状态与两套 UI 逻辑。

`AGENTS.md` 的“新增端必须复用 gfs-session”将同步改为：桌面单端复用 `gfs-session`；含移动端的多端应用复用 `gfs-state`；两者都不得重写业务逻辑。

### 1.2 快照与命令

`gfs-bridge` 提供：

- `create(config) -> handle`：初始化日志、设置、Vault、运行时与 `AppState`；`fixture` 或已有 Token 时执行首次加载。
- `meta()`：除表格行外的全部 UI 状态。
- `rows()`：仅在 `table_revision` 变化时拉取，避免 500 行重复传输。
- `pump()`：批量 drain 运行时事件并清理过期 Toast；Kotlin 仅在 `loading/checking/syncing` 时每 16ms 调用。
- `take_effects()`：`open_url` / `copy_text` / `focus_search` / `fit_column`。
- `take_scroll_target()`、`window_bounds()`、`save_window_bounds()`。
- `command(tagged JSON)`：所有 `AppState` 命令的直通，包含页面、主题、查询、筛选、排序、选择、详情、列、菜单、Token、对话框、键盘。

命令使用 `#[serde(tag = "type", rename_all = "snake_case")]`；Kotlin 使用 `@Serializable` sealed interface。快照使用 snake_case 字段，Kotlin 通过 `JsonNamingStrategy.SnakeCase` 解码。

### 1.3 线程与代际

与 `gfs-ffi` 一致：`Mutex<AppState>` + `AtomicU64 generation`。所有命令同步执行；JNI 调用在 UI 线程完成，单次命令为微秒级。`pump` 在 UI 线程执行，读取无界事件通道并批量应用；网络请求仍由 Rust tokio 后台线程执行，代际机制丢弃过期事件。

## 2. 工程结构

```
apps/multi-compose/
  settings.gradle.kts / build.gradle.kts / gradle.properties
  gradle/libs.versions.toml / gradle/wrapper/
  composeApp/build.gradle.kts
  composeApp/src/commonMain/kotlin/ai/githubforksync/compose/
    app/         # App、自适应 shell、根键盘/焦点
    core/        # CoreClient、DTO、命令、AppController、NativeLoader
    theme/       # 令牌、派生色、字体、动效、尺寸
    layout/      # 600/980 分档
    ui/desktop/  # 标题栏、侧栏、状态栏、仓库页、Token、设置、菜单
    ui/mobile/   # 顶栏、底栏、列表、底部面板、手势
    ui/components/ # 按钮、输入、分段、连贯滚动、工具提示、toast、图标
    platform/    # expect：剪贴板、打开 URL、安全存储、窗口、日志
  composeApp/src/commonTest/      # 令牌/键盘/状态/菜单一致性
  composeApp/src/desktopMain/     # main、窗口、JNA、字体加载
  composeApp/src/androidMain/     # MainActivity、Keystore、JNI 加载
  composeApp/src/iosMain/         # iOS 入口（源码）
  composeApp/src/commonMain/composeResources/ # 字体、图标
  scripts/                        # Rust 交叉编译、截图、对比、性能
crates/gfs-bridge/
crates/gfs-jni/
```

## 3. 技术栈

M0 以构建结果锁定以下版本：

| 组件 | 版本 |
|---|---|
| Kotlin | 2.5.0 |
| Compose Multiplatform | 1.13.0 |
| Android Gradle Plugin | 9.4.1 |
| Gradle | 9.8.1 |
| JDK | 25（SaltUI 3.1.0 JVM 产物要求 class file 69） |
| kotlinx-coroutines | 1.11.0 |
| kotlinx-serialization | 1.13.0 |
| JNA | 5.19.1 |
| SaltUI | 3.1.0（`io.github.moriafly:salt-ui`） |
| Rust jni | 0.21.1（0.22 重写 Env API，沿用稳定接口） |

KMP 2.5.0 官方兼容范围为 Gradle 8.14–9.8.1、AGP 8.8.2–9.4.1，因此不使用更新的 Gradle 9.9.x / AGP 9.5.x。AGP 9 内置 Kotlin 与 KMP 插件互斥，构建使用官方兼容开关 `android.builtInKotlin=false`、`android.newDsl=false`；Android `compileSdk = 37` + `compileSdkMinor = 1`，因为 Compose 1.13 Android 产物要求 API 37.1。

## 4. 视觉实现（Salt Player / SaltUI 3.1.0）

- 外壳：桌面端全高 240/64px 侧栏 + 白色内容区 + 右上角窗口按钮 + 底部悬浮胶囊状态栏；移动端白底大标题 + 2×2 指标卡 + 胶囊筛选 + 白色列表 + 底部导航 + 悬浮状态胶囊。
- 主题：应用根部 `SaltTheme` 覆盖 Salt Player 配色（`background #F5F5F7`、`subBackground #FFFFFF`、`highlight #3478F6`），所有自绘组件通过适配后的 `GfsPalette` 读取。
- 控件：`GfsButton` / `GfsIconButton` 直接包装 SaltUI `Button`；`GfsCard` 包装 SaltUI `Card`；确认对话框使用 `BasicDialog` + `DialogTitle` + Salt 按钮。SaltUI 3.1.0 没有公开 TextField，`GfsTextField` 按 SaltUI 的 subBackground 面、medium 圆角、highlight 聚焦描边新增。
- 缺失组件：表格、标题栏、侧栏、状态栏、分段控件、Toast、右键菜单、底部面板按 SaltUI 语言新增（胶囊、Salt 语义色、`SaltTheme.shapes`、`SaltTheme.textStyles`）。
- 排版：页面标题/指标数值使用 `SaltTheme.textStyles.largeTitle`；说明使用 `sub`；表格等密集区域保留 12–13sp 以保证信息密度。
- 动效：Salt Button 自带 ripple/state；页面/导航/详情/分段沿用原 `GfsMotion` 时长。
- 图标：同一套 Lucide SVG，构建期转路径表，三端一致。
- SaltUI JVM 产物是 Java 25 字节码（class file 69），Gradle/Jpackage/应用运行时均使用 JDK 25；Android 由 D8 处理，不要求设备 Java 25。

## 5. 持久化

- 桌面：不传自定义路径/密钥，桥接层使用 `gfs_settings::config_dir()`，与 GPUI 共用 settings.json、tokens.dat（DPAPI）与日志目录。
- Android：`context.filesDir` 下的 `github-fork-sync/`；启动时从 Android Keystore 取出/生成 32 字节 AES 密钥并传给桥接层。
- iOS：Keychain 保存 32 字节密钥，沙盒路径；本轮仅源码。

## 6. 验证

- `TokensParityTest` 直接读取 GPUI `theme.json` / `theme.rs` / `gfs-state/layout.rs`，断言颜色、尺寸、动效常量。
- Rust `gfs-bridge/tests/bridge.rs` 复用 FFI 的 fixture 期望与 AES Token 往返。
- Kotlin 状态测试覆盖筛选、排序、选择、键盘 Escape 优先级、菜单结构。
- 视觉：GPUI 与 Compose 同场景截图，比较纯色区域 RGB 与组件包围盒；文字抗锯齿差异单独统计。
- 性能：启动、滚动 p95/p99、点击延迟、内存；外部脚本统一测量。
- 构建：`gradlew check`、Cargo 全量检查、桌面打包、APK。

## 7. 已知边界

- Compose/Skia 与 GPUI/DirectWrite 的文字抗锯齿无法逐像素一致。
- JVM 启动与内存预计高于 GPUI；按实测报告。
- Snap Layouts 依赖 WndProc 子类化，失败时退化为普通最大化。
- Windows 上不编译/运行 iOS。
- Mica 只影响圆角边缘，内容保持不透明。
- 不新增轮询、重试、取消或“优化”业务行为。
