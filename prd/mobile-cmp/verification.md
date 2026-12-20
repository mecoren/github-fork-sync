# mobile-cmp 验证与对标记录

日期：2026-12-21

版本：`0.2.2`（VERSION_CODE 4）

平台：Windows 11 + Android 17（x86_64，Pixel_10_Pro_XL 模拟器，540×1170 覆盖分辨率 / 240dpi / SwiftShader 软件渲染）

## 1. 依赖与架构审计

| 项 | 版本 | 结论 |
|---|---|---|
| Kotlin | 2.5.0 | Maven Central 最新稳定版 |
| Compose Multiplatform | 1.13.0 | 最新稳定版（1.14.0 仅有 alpha） |
| Miuix | 0.9.5-rc06 | Maven Central 最新可用版本；`miuix-ui` / `miuix-preference` / `miuix-glass` / `miuix-blur` / `miuix-material` / `miuix-icons-symbol` |
| Android Gradle Plugin | 9.5.3 | 最新稳定版（9.6.0 仅有 rc） |
| Gradle | 9.9.4 | 当前最新版，Wrapper 锁定 |
| kotlinx-coroutines | 1.11.0 | 最新稳定版（1.12.0 仅有 rc） |
| kotlinx-serialization | 1.13.0 | 最新稳定版 |
| androidx.activity-compose / core-ktx | 1.13.1 / 1.20.0 | 最新稳定版 |
| rustls-platform-verifier | 0.6.2（Android Kotlin 组件 0.1.1） | 与 Cargo.lock 一致 |

- `apps/mobile-cmp` 依赖仅包含 Compose 官方运行时/基础库、Miuix 六个模块、协程/序列化、Android 平台集成（Activity/Core/rustls 校验组件）与桌面 JNI 预览依赖；源码检索无 SaltUI、Material3 或其他第三方 UI 组件库引用。
- `parity-check.ps1` 实测：`miuix refs=147`、`glass refs=5`、`salt refs=0`。
- 应用包名 `ai.githubforksync.mobile`（Debug 为 `.debug`），与 `multi-compose` 可共存安装；不读取桌面 `%APPDATA%` 数据。

## 2. 构建与静态检查（最终代码）

| 项目 | 命令 | 结果 |
|---|---|---|
| Rust 格式 | `cargo fmt --all --check` | PASS |
| Rust 检查 | `cargo check -p gfs-jni --locked` | PASS |
| Rust 单测 | `cargo test -p gfs-state -p gfs-bridge -p gfs-jni --locked` | PASS，21 tests（gfs-state 14、gfs-bridge 7、gfs-jni 0） |
| 桌面 JNI | `scripts/build-desktop-jni.ps1` | PASS |
| Kotlin 桌面单测 | `.\gradlew.bat :composeApp:desktopTest` | PASS，23 tests / 0 failures / 0 errors |
| Android Lint | `.\gradlew.bat :composeApp:lintDebug` | PASS，0 errors / 7 warnings（均不阻断） |
| Android JNI | `scripts/build-android-jni.ps1` | PASS，arm64-v8a + x86_64；双 ABI 均含 `AndroidNativeBridge_nativeInitAndroid` 与 `NativeBridge_nativeCreate` 符号 |
| Android Debug 构建 | `.\gradlew.bat :composeApp:assembleDebug` | PASS |
| 发版构建 | `scripts/release.ps1 -Build -Channel stable` | PASS；APK、AAB、SHA-256、build-info.json 产出；`apksigner verify` 通过 v2 签名 |
| 常态化对标 | `scripts/parity-check.ps1` | PASS（7/7），详见 `dist/mobile-cmp-report.md` |

单测覆盖（23 项）：

- `CoreJsonTest`（4）：命令 JSON tag/`snake_case` 编码、`MetaSnapshot`/`RowsSnapshot`/`TokenDto`/`EffectDto`/`WindowBoundsDto` 解码；
- `CommandParityTest`（7）：仓库/详情/字段/令牌/设置/对话框命令与 Flutter 映射一致，剩余移动命令 tag 与可选字段解码；
- `ThemeTokensTest`（8）：亮暗色板（accent `#3482FF` / `#277AF7`、背景、卡片、状态色）、系统主题解析、UiPrefs 元数据与 Miuix 参考项一致、`ThemeController` 的调色风格/种子色/动态取色；
- `ColumnLayoutTest`（4）：字段列宽、显隐与移动映射。

## 3. 最终产物

| 产物 | 大小 | SHA-256 |
|---|---|---|
| `dist/github-fork-sync-mobile-0.2.2-android.apk` | 7,098,872 bytes（6.77 MiB） | `e3ef9b99648f9986cacf86c87c6776c92d3656bdb1d7ab6f1b2ffeeee137679a` |
| `dist/github-fork-sync-mobile-0.2.2-android.aab` | 15,291,714 bytes（14.58 MiB） | `3bb93162bd0e7e6551902f2652985dbfbdd72d3ce0fa0ed908acb1e6a5be6d79` |

- `build-info.json`：`versionName=0.2.2`、`versionCode=4`、`channel=stable`、`commit=3be1b29`、`builtAt=2026-12-20T22:52:48Z`。
- APK 信息：`ai.githubforksync.mobile`，versionCode 4 / versionName 0.2.2，minSdk 24，targetSdk 37，compileSdk 37.2，含 `lib/arm64-v8a/libgfs_jni.so` 与 `lib/x86_64/libgfs_jni.so`，带自适应/传统启动图标与 API 35+ 边到边显示。
- 本地未配置正式签名 keystore，本次产物按脚本规则回退仓库 debug key 签名（v2），仅用于安装验收；正式发布需配置 `MOBILE_CMP_KEYSTORE_*` secrets，详见 `release.md`。

## 4. 运行时验证（最终 Release APK，Android 17 模拟器）

安装最终 `dist/github-fork-sync-mobile-0.2.2-android.apk`（`adb install -r`），验证记录：

| 功能 | 操作 | 结果 |
|---|---|---|
| 启动页与详情归属 | `--ez fixture true --es page settings` 冷启动 | 停留在设置页，顶栏/底栏正确，**不弹出详情抽屉**；切到仓库页后初始详情正常 |
| fixture 500 行 | `--ez fixture true --es page repos` | 加载 500 仓库 / 416 Fork / 119 落后 / 3 已选；详情抽屉展示完整字段与操作按钮 |
| 长按操作面板 | 先关闭详情，长按仓库卡片 | 打开 13 类动作面板，**不误弹详情抽屉**；「查看详情」仍可打开详情 |
| 返回键优先级 | 详情/主题子页/设置页按 Back | 详情关闭、主题子页返回设置、设置页返回不退出应用 |
| 令牌新增与掩码 | 输入名称 + Token 保存 | 新增后列表计数增加并设为当前；输入框掩码为等长圆点；表单清空 |
| 令牌持久化 | `am force-stop` 后重启 | 2 个 Token 与当前 Token 保留（Android Keystore 包裹密钥 + `tokens.dat`） |
| 主题与设置 | 顶栏主题按钮、主题设置子页 | 暗色立即生效并持久化；系统主题色/主题颜色/调色风格/深色主题/纯黑背景/底栏触感项齐全 |
| 左右滑动切页 | 触摸横滑 | 三页切换、底栏选中态与 Rust 页面状态同步 |
| 关于页版本 | 设置 → 关于应用 | 显示「版本 0.2.2」，技术栈「Rust + Compose Multiplatform · Miuix」 |
| Android TLS | 无 fixture，保存占位 Token 后下拉刷新 | Toast「加载失败：Bad credentials」；确认 rustls-platform-verifier 注入 Context 后 HTTPS 握手成功到达 GitHub API，无 panic/abort |
| 日志 | 全流程 logcat | 无 `FATAL EXCEPTION` / `UnsatisfiedLinkError` / TLS 初始化异常 |

本地验收截图（忽略目录 `.screenshots/`）：`android-smoke-launch.png`、`android-smoke-repos.png`、`android-smoke-longpress.png`、`android-smoke-tokens.png`、`android-smoke-tokens-persisted.png`、`android-smoke-settings.png`、`android-smoke-settings-dark.png`、`android-smoke-theme-settings.png`、`android-release-about.png`、`android-release-network2.png`、`android-final-settings-start.png`。

## 5. 功能矩阵核验

| 模块 | 验收口径 | 结果 |
|---|---|---|
| 启动 | Intent `fixture` / `page` / `theme`；fixture 500 行 | 通过（并修复启动页被首帧 `settledPage` 回写为仓库页的问题） |
| 导航 | OS4 玻璃顶栏/胶囊底栏、平板 NavigationRail、HorizontalPager + Miuix 弹簧动画 | 通过（手机端实测；平板布局代码复用同一状态机） |
| 仓库页 | 搜索、下拉刷新、2×2 指标、范围/状态筛选、检查/同步/字段、卡片、空态 | 通过；fixture 下下拉刷新重装本地数据，不发起网络请求 |
| 详情 | 底部抽屉/右侧面板、地址、状态、信息行、打开/检查/同步 | 通过 |
| 操作面板/字段面板 | Rust 菜单、13 类动作、排序/显隐/移动/宽度/恢复默认 | 通过（组件与命令单测覆盖） |
| 令牌页 | 名称/Token 输入、掩码/显隐、保存/编辑/取消/激活/删除确认、安全存储说明 | 通过（新增/掩码/激活/持久化实测，其余命令单测覆盖） |
| 设置页 | 主题设置子页（20 色 + 自定义 hex、9 调色风格、深色三档、纯黑、触感）、字号 100/110/125%、并发 2/4/8、关于页 | 通过 |
| 浮层 | Token 面板、确认/删除对话框、Toast（Rust deadline 驱动）、返回优先级 | 通过 |
| 无障碍 | 图标按钮 contentDescription、44dp 触控目标、深浅对比度 | 通过（UI 层级可见关闭/主题/字段等描述） |

## 6. 性能记录（历史对比，沿用同一模拟器口径）

对比对象：`apps/multi-flutter/build/app/outputs/flutter-apk/app-release.apk`（50.2 MiB，空状态启动），同一 SwiftShader 模拟器。

| 指标 | mobile-cmp | Flutter | 结论 |
|---|---|---|---|
| APK 大小 | 6.74 MiB（0.2.1 实测；当前 0.2.2 为 6.77 MiB） | 50.2 MiB | 约为 Flutter 的 1/7.4 |
| 5s PSS 中位数 | 42,193 KB（fixture 500 行） | 89,127 KB（空状态） | 降低约 53% |
| 冷启动中位数（4 轮） | 2,688.5 ms | 2,949.0 ms | 略优；本轮最终包冷启动 1.9–3.5 s |

滚动帧耗时：`scripts/perf-check.ps1` 在本环境（540×1170 / 240dpi / 无 GPU SwiftShader）采集 p50≈98 ms、p95≈166–187 ms，全部帧超过 16.7 ms。**该数据为无硬件 GPU 软件渲染模拟器结果，不能代表真机性能**；设计目标 p95 ≤ 16.7ms / p99 ≤ 33ms 需在硬件加速真机/模拟器上复测。代码侧已实施：`LazyColumn` 稳定 `key=row.id` 与 `contentType`、`rows` 仅随 `tableRevision` 拉取、空闲不轮询、R8 压缩资源、后台线程初始化、无额外图像/阴影库。

## 7. 已知边界与发版前外部事项

1. **正式签名**：本地产物为 debug key 签名验收包；正式发版需在 CI 配置 `MOBILE_CMP_KEYSTORE_BASE64` / `MOBILE_CMP_KEYSTORE_PASSWORD` / `MOBILE_CMP_KEY_ALIAS` / `MOBILE_CMP_KEY_PASSWORD` secrets，`release.ps1 -RequireSigning` 会强制校验。
2. **真机性能**：硬件 GPU 设备上的滚动帧耗时与启动耗时需在发版前补一次复测；当前 SwiftShader 环境未达到 p95 目标。
3. **iOS**：源码结构保留，`iosX64/iosArm64/iosSimulatorArm64` 仅在 macOS 注册；原生桥接与打包需 macOS + Xcode，本轮未验证。
4. **平板宽屏**：≥600dp 的 `NavigationRail` + 右侧详情面板未在平板真机手工点测，但与手机端共用同一状态机与命令层。
5. **边缘交互**：Token 编辑/取消/删除确认、单条同步/检查结果 Toast、复制子菜单格式由命令单测覆盖，尚未在真机逐项手工点测。
