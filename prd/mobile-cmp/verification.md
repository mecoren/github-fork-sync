# mobile-cmp 验证与对标记录

日期：2026-12-20  
版本：`0.2.1`（VERSION_CODE 3）  
平台：Windows 11 + Android 17（x86_64，Pixel_10_Pro_XL 模拟器，540×1170 覆盖分辨率 / 240dpi / SwiftShader 软件渲染）

## 1. 构建与静态检查

| 项目 | 命令 | 结果 |
|---|---|---|
| 桌面单测 | `.\gradlew.bat :composeApp:desktopTest` | PASS，11 tests / 0 failures / 0 errors |
| Android Lint | `.\gradlew.bat :composeApp:lintDebug` | PASS |
| Android Debug 构建 | `.\gradlew.bat :composeApp:assembleDebug` | PASS，`composeApp/build/outputs/apk/debug/composeApp-debug.apk` |
| JNI 构建 | `scripts/build-desktop-jni.ps1`、`scripts/build-android-jni.ps1` | PASS（arm64-v8a / x86_64） |
| 发版构建 | `scripts/release.ps1 -Build` | PASS；APK、AAB、SHA-256、build-info.json 产出；`apksigner verify` 通过 v2 签名 |
| 常态化对标 | `scripts/parity-check.ps1` | PASS，详见 `dist/mobile-cmp-report.md` |
| Rust 桥检查 | `cargo check -p gfs-jni` | PASS |

单测覆盖：

- `CoreJsonTest`（2）：命令 JSON tag/snake_case 编码、MetaSnapshot 解码；
- `CommandParityTest`（5）：仓库/详情/字段/令牌/设置/对话框命令与 Flutter 映射一致、Meta/Dialog/Menu 解码；
- `ThemeTokensTest`（4）：亮暗色板（accent `#3478F6` / `#2F7CF6`、背景、卡片、状态色）、Miuix 与 SaltUI 主题同源、系统主题解析。

### 最终产物

| 产物 | 大小 | SHA-256 |
|---|---|---|
| `dist/github-fork-sync-mobile-0.2.1-android.apk` | 7,069,181 bytes（6.74 MiB） | `29b6cfc0f46da39e57196c0e68036d4cd2029c8e20fce34f8a4f99998fc4adf0` |
| `dist/github-fork-sync-mobile-0.2.1-android.aab` | 14,978,160 bytes（14.28 MiB） | `538e06cbc13050ea2b51b42c763c8618c33e6e2eca96c99be9f347602054d0f6` |

APK 信息：`ai.githubforksync.mobile`，versionCode 3 / versionName 0.2.1，minSdk 24，targetSdk 37，compileSdk 37.2，含 `arm64-v8a` / `x86_64` 的 `libgfs_jni.so`，带自适应/传统启动图标与 API 35+ 边到边显示。

> 本地未配置正式签名 keystore，本次产物按脚本规则回退仓库 debug key 签名，仅用于安装验收；正式发布需配置 `MOBILE_CMP_KEYSTORE_*` secrets，详见 `release.md`。

## 2. 功能与交互验证（Android 模拟器）

安装最终 release APK（`adb install -r`），以 `--ez fixture true` 启动，验证记录：

| 功能 | 操作 | 结果 |
|---|---|---|
| fixture 500 行启动 | Intent extra `fixture=true` | 列表加载 500 仓库 / 416 Fork / 119 落后 / 3 已选；Toast 提示 fixture 模式 |
| 顶栏/导航 | 点击底部悬浮导航图标 | 仓库/令牌/设置三页切换正常；选中态更新 |
| 返回键优先级 | 初始详情抽屉打开时按 Back | 关闭详情返回列表，不退出应用；再次按 Back 才退出 |
| 筛选/分段/指标 | 查看并操作 Fork/全部分段、状态胶囊 | 指标带、筛选胶囊、排序标签与列表联动（命令直通 Rust） |
| 详情底部抽屉 | 点击仓库卡片 | 显示完整仓库名、Public 标记、描述、上游/本项目链接、状态、错误区（如有）、信息行、主页、打开/检查/同步操作 |
| 字段与排序面板 | 点击「字段与排序」图标 | 展示名称/状态/最新提交/描述/主页、升降序、显隐、上移/下移、自动宽度/全宽开关、恢复默认列 |
| 操作面板 | 长按仓库卡片 | 显示 13 类动作菜单（查看详情、浏览器打开、复制子菜单、检查、移出同步、同步此仓库、全选/清除） |
| 同步确认对话框 | 点击「同步 3」 | SaltUI `BasicDialog` 显示数量与风险说明，取消/开始同步按钮可用 |
| 令牌新增 | 输入名称与 Token 后保存 | 列表由 1 个变为 2 个，新 Token 成为当前并自动清空表单 |
| 令牌持久化 | `am force-stop` 后重新启动 | 2 个 Token 仍在，当前 Token 与显隐状态正确（Android Keystore + `tokens.dat` 验证通过） |
| 亮/暗主题 | 顶栏主题按钮 | 暗色立即生效并持久化（黑底、`#1C1C1E` 卡片、蓝色高亮、Miuix 开关/图标同步） |
| 启动图标与包信息 | `aapt dump badging` | 包名、版本、min/target/compile SDK 与自适应图标正确 |

截图（本地忽略目录 `.screenshots/`）：`android-mobile-cmp-repos.png`、`android-mobile-cmp-detail.png`、`android-mobile-cmp-tokens.png`、`android-mobile-cmp-tokens-saved.png`、`android-mobile-cmp-tokens-persisted.png`、`android-mobile-cmp-settings.png`、`android-mobile-cmp-settings-dark.png`、`android-mobile-cmp-repos-dark.png`、`android-mobile-cmp-columns.png`、`android-mobile-cmp-sync-dialog.png`、`android-mobile-cmp-action-sheet.png`。桌面预览截图：`mobile-cmp-light-list.png`、`mobile-cmp-light-tokens.png`、`mobile-cmp-light-repos.png`。

功能未逐一手工点测的边界（代码已实现、命令单测覆盖、与 Flutter 同源）：Token 编辑/取消/删除确认、单条同步/检查结果 Toast、复制子菜单全部格式、平板 NavigationRail + 侧栏详情。其中平板布局与组件复用同一套状态机。

## 3. 性能对比（Flutter 移动端）

对比对象：仓库现有 `apps/multi-flutter/build/app/outputs/flutter-apk/app-release.apk`（50.2 MiB，未编译 fixture 的 release 包，空状态启动）。同一模拟器、同一时段测量。

### 3.1 包体

| 端 | APK 大小 | 相对 |
|---|---|---|
| mobile-cmp | 6.74 MiB | 基准 |
| Flutter | 50.2 MiB | 约为 mobile-cmp 的 7.4 倍 |

### 3.2 内存（PSS，启动后约 4s）

| 运行 | mobile-cmp（fixture 500 行） | Flutter（空状态，无 fixture） |
|---|---|---|
| 1 | 42,193 KB | 88,887 KB |
| 2 | 40,780 KB | 89,127 KB |
| 3 | 42,420 KB | 92,689 KB |
| 中位数 | **42,193 KB（约 41.2 MiB）** | **89,127 KB（约 87.0 MiB）** |

mobile-cmp 在加载 500 行模拟数据的情况下 PSS 约为 Flutter 空状态的 47%，降低约 53%。

### 3.3 冷启动（`am start -W` TotalTime，4 轮交替测量）

| 轮次 | mobile-cmp（fixture 500 行） | Flutter（空状态） |
|---|---|---|
| 1 | 3,283 ms | 5,419 ms |
| 2 | 3,773 ms | 3,541 ms |
| 3 | 2,094 ms | 2,357 ms |
| 4 | 1,943 ms | 1,985 ms |
| 中位数 | **2,688.5 ms** | **2,949.0 ms** |

说明：模拟器为共享 SwiftShader 软件渲染环境，单轮波动较大；中位数与后两轮稳定值 mobile-cmp 略优于 Flutter，且 mobile-cmp 额外完成了 500 行 fixture、Keystore 与 JNI 初始化。最终代码将 Keystore/JNI/首帧数据初始化移到 `Dispatchers.Default`，先绘制启动壳以缩短首帧阻塞。

### 3.4 滚动帧耗时（待真机复核）

`scripts/perf-check.ps1` 使用 `Window.OnFrameMetricsAvailableListener` 采集 fixture 列表连续滑动帧（输出 `dist/frame-stats.json`）：

| 轮次 | 帧数 | avg | p50 | p95 | p99 | >16.7ms |
|---|---|---|---|---|---|---|
| 1 | 120 | 132.94 ms | 98.81 ms | 165.92 ms | 1447.73 ms | 120 / 120 |
| 2 | 96 | 151.45 ms | 97.42 ms | 187.28 ms | 2044.47 ms | 96 / 96 |

**未达标 / 环境限制**：测试环境为无 GPU 的 SwiftShader 软件渲染共享模拟器（540×1170、240dpi），帧耗时显著高于真实设备；设计目标 p95 ≤ 16.7ms / p99 ≤ 33ms 尚未在硬件加速模拟器或真机上验证。已实施的结构性优化：`LazyColumn` 稳定 `key=row.id` 与 `contentType`、`rows` 仅在 `tableRevision` 变化时拉取、空闲不轮询、R8 压缩资源、后台线程初始化、无额外图像/阴影库。**遗留事项**：在硬件 GPU 真机/模拟器上复测并记录帧耗时，若仍不达标需继续做卡片简化/基线 Profile。

## 4. 视觉与交互对标

- 主视觉参考 `c001apk`：浅灰页面底、白色分组卡片、16–18dp 圆角、居中标题顶栏、悬浮胶囊底部导航、无重描边；暗色黑底 + `#1C1C1E` 卡片。
- Salt Player / SaltUI 融合：`#3478F6` 蓝色高亮、列表卡片、悬浮状态胶囊、克制的阴影；按钮/卡片/对话框使用 SaltUI 3.1.0，主题/设置分组/导航/开关/输入框使用 Miuix 0.9.5-rc06。
- 桌面 420×900 预览与 Android 540×1170 截图均通过目视复核；字体由平台系统字体渲染（Android 中文回退正常）。
- 已验证返回键优先级：详情 → 字段面板/操作面板 → Token 面板 → 对话框 → 退出；底部导航/状态胶囊已阻止点击穿透到列表卡片。

## 5. 结论与遗留

已满足：

- 工程、依赖、JNI、Keystore、全部页面与核心交互、自动化测试/Lint、APK/AAB 构建、签名校验、发版脚本、CI 工作流、灰度/正式/回滚手册、对标报告机制；
- 包体与内存显著优于 Flutter；冷启动中位数略优（软件模拟器环境）。

未完成/需后续跟进：

1. **正式签名发布**：需配置 GitHub secrets 后才可产出正式签名包（本地产物为 debug key 签名验收包）；
2. **iOS**：源码结构保留，需 macOS + Xcode 配置原生桥接与打包，本轮未验证（与仓库内其他跨端一致）；
3. **真机滚动帧耗时**：SwiftShader 模拟器帧耗时未能达到 p95 ≤ 16.7ms，需在硬件加速设备上复测确认；
4. **部分边缘交互手工回归**：Token 编辑/删除、单条同步/检查 Toast、复制子菜单格式、平板 NavigationRail + 侧栏详情需在真机/平板补一次手工冒烟。
