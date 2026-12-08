# Compose Multiplatform 验收记录

日期：2026-12-06
功能基准：`apps/desktop-gpui`（GPUI Kit 0.11）
视觉基准：**Salt Player for Windows / Android 界面语言**，组件库 SaltUI 3.1.0（用户确认覆盖此前的 GPUI 1:1 要求）

## 1. 环境与版本

| 组件 | 实际值 |
|---|---|
| Kotlin | 2.5.0 |
| Compose Multiplatform | 1.13.0 |
| SaltUI | 3.1.0（`io.github.moriafly:salt-ui`） |
| Android Gradle Plugin | 9.4.1 |
| Gradle | 9.8.1 |
| JDK | 25.0.5.1（SaltUI JVM 产物为 class file 69） |
| Android compileSdk | 37.0 + `compileSdkMinor = 1` |
| Android NDK | 28.2.13676358 |
| Rust | 1.100.0 |
| Rust jni | 0.21.1 |
| 设备 | Android Emulator Pixel 10 Pro XL（1344×2992，411dp 宽） |

AGP 9 内置 Kotlin 与 KMP 插件互斥，构建显式设置 `android.builtInKotlin=false`、`android.newDsl=false`；这是 Kotlin 2.5 官方提示的兼容方式。SaltUI 3.1.0 的 JVM 字节码版本为 69，因此桌面构建、jpackage 运行时与应用运行都必须使用 JDK 25。

## 2. 构建与测试结果

| 检查 | 结果 |
|---|---|
| `cargo check -p gfs-bridge -p gfs-jni` | 通过 |
| `cargo test -p gfs-bridge` | 5/5 通过（fixture 初始态、筛选排序、检查/同步摘要、AES Token、JSON 命令契约） |
| `gradlew :composeApp:compileKotlinDesktop`（JDK 25） | 通过 |
| `gradlew :composeApp:desktopTest` | 通过（CoreJson 2 项；GPUI 令牌测试已随视觉基准切换移除） |
| `gradlew :composeApp:assembleDebug` | 通过；debug APK 含 arm64-v8a / x86_64 的 `libgfs_jni.so` |
| `gradlew :composeApp:assembleRelease` | 通过；未签名 APK |
| `cargo fmt --check` / `cargo clippy --workspace --all-targets` | 通过（clippy 仅有既有端警告，新 crate 无警告） |
| `cargo test --workspace` | 通过 |
| `gradlew :composeApp:createDistributable`（JDK 25） | 通过；`GitHubForkSync.exe` + 内置 JRE 25 + `app/resources/gfs_jni.dll` |
| Android 安装/启动 | 通过；`--ez fixture true` 显示 500 仓库/416 Fork/3 勾选 |
| 模拟器详情面板 | 通过（点击行弹出底部详情面板） |
| 模拟器长按操作面板 | 通过（长按行弹出操作面板，含复制子菜单入口） |
| 模拟器返回键 | 已接入 `PlatformBackHandler`；覆盖对话框→菜单→Token 面板→详情面板，未逐项手工回归 |

## 3. SaltUI / Salt Player 视觉验证

已验证截图（本地忽略目录 `.screenshots/verify-compose/`）：

- `saltplayer-desktop-3.png`：1180×760、175% DPI、fixture、Salt Player 风格桌面壳（全高侧栏、彩色图标、白色内容、独立指标卡、悬浮状态胶囊）。
- `saltplayer-mobile2.png`：420×800、Salt Player 风格手机档（大标题、2×2 指标、胶囊筛选、白色列表、悬浮状态胶囊）。
- `saltplayer-android.png`：Android 模拟器上的 Salt Player 风格手机布局（前台 Activity `ai.githubforksync.compose`）。
- `saltplayer-desktop-3.png`、`saltplayer-mobile2.png` 为最终桌面/移动端布局。
- `saltui-desktop-light2.png`、`saltui-desktop-dark.png`、`saltui-mobile.png`：SaltUI 组件层验证。
- `saltui-tokens.png`：SaltUI 令牌页（卡片、输入框、圆形图标按钮、Salt 按钮）。
- `saltui-settings.png`：SaltUI 设置页（胶囊分段、Salt 卡片、Salt 按钮）。
- `saltui-dialog2.png`：尝试点击“同步”后的页面；SaltUI `BasicDialog` 的显示未确认（点击坐标落到其他工具按钮）。
- `saltui-android3.png`：Android 模拟器上的 SaltUI 版本，fixture 500 行、底部导航、筛选 chip、胶囊按钮。
- Android Salt Player 版本已重新安装并确认 `ai.githubforksync.compose/.MainActivity` 为前台 Activity。
- Android 截图 `android-fixture.png`、`android-detail.png`、`android-action-sheet2.png` 为切换 SaltUI 前的功能验证记录。

SaltUI 实际生效的组件/令牌：

- 根部 `SaltTheme(configs = SaltConfigs.default(isDarkTheme = ...))`；背景、卡片、文字、描边、highlight、success/warning/error 全部读取 `SaltTheme.colors`。
- `GfsButton` / `GfsIconButton` 包装 SaltUI `Button`：Filled/Subtle/Plain + Destructive，Small 尺寸；胶囊形、ripple。
- `GfsCard` 包装 SaltUI `Card`：`SaltTheme.shapes.medium`、subBackground、hairline stroke；指标带与表格卡片已切换。
- 确认对话框使用 SaltUI `BasicDialog` + `DialogTitle` + Salt 按钮。
- SaltUI 没有公开 TextField：`GfsTextField` 按 SaltUI 的 subBackground 面、medium 圆角、highlight 聚焦描边新增。
- SaltUI 没有表格/标题栏/侧栏/状态栏/分段/Toast/右键菜单：均按 Salt 语义色、胶囊/大圆角、Salt 排版新增。
- 页面标题与指标数值使用 `SaltTheme.textStyles.largeTitle`；说明文字使用 `sub`。

已知视觉差异/限制：

- Salt Player 与 GPUI 视觉不同，此前“逐像素 1:1 GPUI”的验收标准已被用户明确替换，不再适用。
- 桌面壳已按 Salt Player 截图重构：全高侧栏、彩色图标、灰色选中、白色内容、独立指标卡、悬浮状态胶囊；仓库页保留表格而非音乐卡片网格。
- 字体栅格化仍是 Skia 结果；与 SaltUI Android/桌面原生渲染存在抗锯齿差异。
- Windows 11 Snap Layouts 浮出未复现；Mica 的 DWM 调用已执行，但边缘效果未做像素级确认。
- 图标仍为 Lucide 路径表；SaltUI 自带图标未替换，避免图标集混用。

## 4. 性能实测

同一台机器、同一启动方式（Start-Process 到窗口出现）、5 秒后读取进程：

| 指标 | GPUI release | Compose + SaltUI 打包端（JDK 25） |
|---|---|---|
| 启动到窗口（热启动） | 1121 ms | 4.4–5.3 s |
| 首次冷启动 | — | 28.1 s（Defender/类加载冷缓存） |
| Working Set | 76.0 MB | 366–374 MB |
| Private Bytes | 63.8 MB | 392–398 MB |

尝试过：`SerialGC`、`-Xms32m -Xmx512m`、`-XX:MaxMetaspaceSize=160m`、OpenGL/Software 渲染、opaque 窗口。SaltUI 3.1.0 + JDK 25 相比此前的 GPUI 皮肤版本，启动与内存没有本质改善；Salt Player 布局的卡片/阴影数量增加后内存约 371–374MB。

结论：启动与内存存在 JVM/Skia 结构性下限，未达到 GPUI 水平；按计划如实记录，不宣称三项性能全部达标。Cold start 的 28s 是一次性缓存效应，仍需在干净环境用 ETW/AppCDS 进一步定位。滚动帧率与输入延迟尚未用 PresentMon/ETW 类工具量化。

## 5. 功能覆盖

已实现并有代码路径：

- 桌面：标题栏（拖动/双击/最小化/最大化/关闭/主题）、侧栏、三页、搜索、Fork/状态筛选、排序、两行表头、列宽拖动、列序拖动、双击 fit、隐藏/全宽/恢复默认、表头/行右键菜单、选择/详情联动、检查/同步/对话框、Token 增删改查/显示/激活、设置（主题/字号/并发）、Toast、工具提示、键盘快捷键、窗口 bounds 持久化、Mica/圆角/暗色。
- 移动：三档布局（<600 / 600–979 / ≥980）、顶部 Token、底部导航、搜索、指标、筛选 chip、下拉刷新、长按操作面板、详情底部面板、Token/设置页、返回键优先级、44dp 触控区、Android Keystore 密钥。
- 业务逻辑：全部经 `gfs-bridge` 直通 `gfs-state`，未在 Kotlin 重写筛选/排序/菜单/文案。

尚未完成或未验证：

- iOS：没有可运行的 Kotlin/Native + C ABI 实现；Windows 无法编译验证，属本轮缺口。
- 全量键盘快捷键（Ctrl+F/B/1/2/3、Ctrl+A/C、Escape 优先级、方向键/Home/End/PgUp/PgDn）未逐项手工回归。
- 列宽/列序拖动、双击 fit、Token 快捷切换菜单、删除确认对话框、窗口最大化/还原、bounds 持久化未逐项截图验证。
- SaltUI 的 Token/设置/暗色截图已补齐；确认对话框的 SaltUI 实际显示尚未截图验证。
- Windows 11 Snap Layouts 未实现；Mica 边缘效果未像素级确认。
- Android release APK 已构建但未签名。

## 6. 结论

SaltUI 3.1.0 已实际接入并成为桌面/移动端的视觉基准：主题、按钮、卡片、对话框已使用 SaltUI 组件，SaltUI 缺失的表格/标题栏/分段/Toast/菜单/底部面板按 Salt 语言新增。功能仍由 Rust `gfs-state` 驱动，Android 与桌面构建、测试、打包均通过。
性能仍显著高于 GPUI；iOS 与 Snap Layouts 未完成，不能宣称所有平台与交互已 100% 对等。

## 7. 布局对齐审计（2026-12-08）

依据 `prd/layout-parity/`：

- 详情面板开合改为完全由 Rust `detailsShown`/`detailId` 推导；返回键、遮罩、关闭按钮统一派发 `ToggleDetails`，与 Flutter/RN 一致。
- 行高亮增加 `detailsShown` 条件；非 Fork 行复选框禁用，与 Flutter/RN 的移动端语义一致。
- 新增「字段与排序」移动 sheet：升/降序、显隐、上/下移、自动宽度、全宽、恢复默认，复用 `CoreCommand`；入口位于仓库页工具栏「字段」。
- sheet 关闭阈值由原始 80px 改为 `80.dp` 换算；Shell 增加 safeDrawing 横向安全区，搜索与令牌页加 `imePadding()`。
- Salt Player/SaltUI 颜色、圆角与排版保持不变，不按 GPUI 像素复刻。
- 验证：`./gradlew :composeApp:compileKotlinDesktop` 通过（2026-12-08）。

### 第二轮复核（2026-12-08 晚）

- 状态栏高度由固定 30.8 改为 `GfsMetrics.statusBarHeight(fontScale)`（14 + 12×1.4×scale），110%/125% 不再裁切。
- 分段阈值 940/700 改用 `GfsMetrics`，紧凑操作阈值继续用 `COMPACT_ACTIONS_WIDTH`。
- SaltUI 的 24/36/56/112 视觉尺寸保持不变（允许差异）；`compileKotlinDesktop`、`desktopTest` 通过（本机 JDK 21）。
