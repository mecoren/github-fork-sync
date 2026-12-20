# 需求文档：Compose Multiplatform 移动端（mobile-cmp）

## 1. 背景与目标

在 `apps/mobile-cmp` 新建移动端应用，使用 **Compose Multiplatform + Miuix** 交付可发布的移动端客户端，替代 Flutter 移动端成为新的移动功能与体验基准。

- 功能逻辑、交互流程、状态、文案、错误口径与 `apps/multi-flutter` 移动端完全一致，不新增也不缺失业务行为。
- 视觉采用 Miuix 原生 OS4 体系：OS4 玻璃顶栏（渐进模糊、大标题收起）、OS4 玻璃胶囊底栏、Miuix 原生色板与偏好组件；全部页面与组件使用 Miuix，不引入其他 UI 组件库。
- 动效以 Miuix 原生实现为基准（含 `springAnimateToPage` 弹簧切页）。
- 性能（启动、滚动帧耗时、响应延迟、内存占用）全面优于 Flutter 移动端。
- 完整复刻 Flutter 发版流程：版本号管理、自动化构建校验、多平台打包、测试验收、灰度发布、正式发布、回滚预案，并建立常态化对标校验与报告机制。

## 2. 技术栈与版本（锁定最新稳定/最新可用）

| 项 | 版本 | 说明 |
|---|---|---|
| Kotlin | 2.5.0 | 与工作区 Compose 端一致 |
| Compose Multiplatform | 1.13.0 | Android + Desktop 预览；iOS 源码结构保留 |
| Miuix | 0.9.5-rc06 | `miuix-ui` / `miuix-preference` / `miuix-glass` / `miuix-blur` / `miuix-material` / `miuix-icons-symbol` |
| Android Gradle Plugin | 9.5.3 | compileSdk 37.2 / minSdk 24 / targetSdk 37 |
| Gradle | 9.9.4 | Wrapper 锁定 |
| JDK | 25 | Gradle 与 Miuix 组件构建要求 |
| Rust 桥 | `gfs-bridge` + `gfs-jni` | 业务状态全部复用 `crates/gfs-*` |

约束：除 Compose / Miuix 外不引入其他 UI 框架或第三方组件库；图标统一使用 Miuix 图标库（`miuix-icons-symbol`）。

## 3. 功能矩阵（与 multi-flutter 移动端逐项对齐）

| 模块 | 功能项 | 验收口径 |
|---|---|---|
| 启动 | Intent `fixture` / `page` / `theme` 注入；fixture 500 行模拟仓库 | APK 启动与桌面预览均可进入指定页/主题 |
| 导航 | 每页独立 OS4 玻璃顶栏（大标题 + 当前 Token + 主题切换）；三页：仓库、令牌、设置；手机 OS4 玻璃胶囊底栏；平板左侧 Miuix NavigationRail；左右滑动切页（HorizontalPager + 弹簧动画） | 三页切换/滑动状态同步不丢失，系统返回键按浮层优先级关闭 |
| 仓库页 | 搜索框（可清空）、下拉刷新、2×2 指标带（总数/Fork/落后/已选） | 与 Flutter 数据与文案一致 |
| 仓库页 | 范围分段 Fork/全部、状态筛选胶囊（全部/落后/领先/最新/异常 + 计数）、检查、同步选中、字段入口、全选 | 所有操作直通 Rust 命令；忙碌状态禁用/转圈 |
| 仓库页 | 单列仓库卡片：勾选（仅 Fork）、Fork/普通图标、owner/name、描述、状态点、更新时间、主页链接；详情选中高亮；点击打开详情、长按打开操作面板 | 字段显隐受 `meta.columns` 控制；44dp 触控热区 |
| 仓库页 | 空态：无 Token、加载中、无匹配结果 + 操作按钮 | 文案、按钮行为与 Flutter 一致 |
| 详情 | 底部抽屉（平板右侧面板）：仓库名/Private 标记、描述、上游与本项目地址、状态、错误详情、默认分支/上游/语言/Stars/最新提交/主页、打开/检查/同步 | 下拉关闭；按钮忙碌态与禁用态正确 |
| 操作面板 | Rust 生成的菜单项、子菜单、返回、禁用项、图标/勾选/提示 | 13 类行/表头动作均可触发 |
| 字段面板 | 排序（升序/降序）、字段显隐（名称锁定）、上移/下移、自动宽度、全宽、恢复默认 | 映射到 Rust 布局命令，与 Flutter 一致 |
| 令牌页 | 名称 + Token 输入、掩码/明文切换、保存、编辑、取消、设为当前、显示/隐藏明文、删除确认、安全存储说明 | 使用 Android Keystore 包裹密钥 + `tokens.dat`，重启保持 |
| 设置页 | 主题设置子页（系统主题色、主题颜色 20 项含 6 位十六进制自定义颜色输入、调色风格 9 项、深色主题 跟随系统/总是开启/总是关闭、纯黑背景、底栏切换触感）、字号 100/110/125%、并发 2/4/8、关于子页（版本、框架、GitHub API 文档、fixture 提示） | 主题/字号/并发由 Rust 持久化，新增外观偏好由本地 UiPrefs 持久化；改动即时生效 |
| 浮层 | Token 底部面板、确认/删除对话框、Toast（5s，由 Rust deadline 驱动） | 返回键优先级：对话框 → 菜单 → Token 面板 → 字段/详情面板 |
| 无障碍 | 图标按钮 contentDescription、44dp 触控目标、深色/浅色对比度 | TalkBack 可读取主要操作 |

## 4. 视觉与交互动效规范

### 4.1 视觉基准

- 全部界面使用 Miuix 0.9.5 原生组件与 OS4 玻璃体系：顶部 `GlassTopAppBar`（渐进模糊 + 可收起大标题 + 玻璃图标按钮），底部 `GlassNavigationBar`（玻璃胶囊 + 选中指示胶囊），页面底 `surface`、分组卡 `surfaceContainer`，设置页使用 `SmallTitle` + `Card` + 原生偏好行。
- 强调色与 Miuix 默认色板一致（亮 `#3482FF` / 暗 `#277AF7`）；主题配置与 Miuix 参考实现保持一致：`系统主题色` 开关、`主题颜色` 20 项（默认/19 个内置种子色/自定义 6 位十六进制输入）、`调色风格` 9 项、`深色主题`（跟随系统/总是开启/总是关闭）、`纯黑背景` 开关；暗色页面底与卡片面为 `#101010`（纯黑时 `#000000`）。
- 图标统一使用 Miuix 变量符号（`miuix-icons-symbol`，28dp 默认画布）：设置项、导航、顶栏、按钮与菜单图标风格一致。

### 4.2 令牌

| 令牌 | 亮色 | 暗色 |
|---|---|---|
| accent | `#3482FF` | `#277AF7` |
| 页面底 `surface` | `#F7F7F7` | `#101010`（纯黑 `#000000`） |
| 卡片 `surfaceContainer` | `#FFFFFF` | `#242424` |
| 高层面 `surfaceContainerHigh` | `#F0F0F0` | `#292929` |
| 主文字 `onSurface` | `#000000` | `#F2F2F2` |
| 次文字 | `#99000000` | `#80FFFFFF` |
| 分隔线 | `#E0E0E0` | `#393939` |
| 成功 / 警告 / 错误 | `#34C759` / `#FF9F0A` / `#E94634` | `#30D158` / `#FFD60A` / `#F12522` |

### 4.3 尺寸与动效

- 页面左右边距 12dp；卡片圆角 16dp；列表卡片间距 10dp；卡片内边距 12–16dp。
- 指标带 2×2 分组卡（单格高 82dp，内部分隔线 1dp）；搜索框为 Miuix `TextField` 圆角 20dp；筛选胶囊 36dp 高。
- 手机底部 `GlassNavigationBar` 胶囊（水平留白 16dp、底部安全区 + 8dp 且不小于 24dp），平板左侧 Miuix `NavigationRail`；每页顶栏为 `GlassTopAppBar`，右侧为 Token 胶囊与主题切换玻璃按钮。
- 底部抽屉与对话框使用 Miuix `OverlayBottomSheet` / `OverlayDialog`（拖拽关闭、遮罩、返回关闭）。
- 页面切换使用 `HorizontalPager` + Miuix `springAnimateToPage`；设置子页打开时隐藏底栏/状态胶囊并禁用滑动；Miuix 原生按压/开关/导航动效优先。

## 5. 性能指标

| 指标 | 口径 | 目标 |
|---|---|---|
| 500 行 fixture 列表滚动 | 帧耗时 p95 / p99 | p95 ≤ 16.7ms，p99 ≤ 33ms |
| 启动到首帧 | 冷启动 Android / 桌面预览 | 不劣于 Flutter 移动端，目标 ≤ 1.2s（中端设备） |
| 5s 空闲内存 | Android PSS / JVM RSS | 低于 Flutter 版实测 |
| 操作响应 | 点击/筛选/菜单到画面更新 | ≤ 1 帧调度延迟，无主线程阻塞 |
| 空闲行为 | 无轮询/后台动画 | CPU 接近 0，仅 Rust busy 时 16ms pump |

## 6. 发版流程要求

1. **版本号管理**：版本唯一来源 `apps/mobile-cmp/version.properties`（`VERSION_NAME` + `VERSION_CODE`），Gradle 生成 `BuildConfig`/manifest；`scripts/release.ps1` 支持 bump major/minor/patch/build。
2. **自动化构建校验**：Gradle 单测、Android Lint、JNI 构建、`assembleDebug`/`assembleRelease`/`bundleRelease`、APK 校验（`apksigner verify`、sha256、大小、清单）。
3. **多平台打包**：Android APK + AAB（arm64-v8a、x86_64）；桌面预览分发包用于截图/视觉回归；iOS 工程结构保留，需 macOS 构建（文档注明）。
4. **测试验收**：单元测试（JSON/命令/UI 逻辑）、桌面预览冒烟、Android fixture 模拟器安装启动验收（设备可用时）。
5. **灰度发布**：`main` 推送（受影响路径）自动构建 Beta 预发布（`<base>-beta.<run_number>`、`mobile-cmp-v*-beta.*` tag、Pre-release 标记）；手工 `workflow_dispatch` 可发布 beta/stable。
6. **回滚预案**：见 `prd/mobile-cmp/release.md`；保留历史 tag/产物，回滚通过上一稳定 tag 重发并递增 `VERSION_CODE` 热修；Play 分发使用 staged rollout 暂停/下架。
7. **常态化对标校验**：`scripts/parity-check.ps1` 汇总功能矩阵、测试结果、APK 校验与性能记录，输出 `dist/mobile-cmp-report.md`。

## 7. 验收标准

1. `:composeApp:desktopTest` 与 `:composeApp:lintDebug` 通过。
2. `scripts/build-android-jni.ps1` 构建 arm64-v8a / x86_64 JNI；`assembleDebug` / `assembleRelease` 产出 APK；`bundleRelease` 产出 AAB。
3. 桌面预览 420×900 亮/暗主题截图与 Miuix OS4 规范一致（顶栏/底栏玻璃、卡片、字体、间距、颜色令牌）。
4. 第 3 节功能矩阵逐项通过；fixture 500 行列表可用、长按/筛选/详情/令牌/设置可用。
5. 性能数据与对比记录写入 `prd/mobile-cmp/verification.md`。
6. 根 `README.md` 增加应用一览、启动、编译、构建、产物、前置条件；发布流程文档齐全。

## 8. 已知差异与边界

- iOS 原生桥接与打包需 macOS / Xcode，本轮在 Windows 上不执行编译验证（与仓库内 Flutter/Compose 端同一口径）。
- Compose 文本栅格化与 Flutter Impeller 存在亚像素差异，属允许差异。
- 移动端不提供桌面端表格列拖拽、悬停 Tooltip、快捷键；保留字段排序/显隐/自动宽度/全宽等移动映射。
- 应用包名固定 `ai.githubforksync.mobile`，与 `ai.githubforksync.compose` 可共存安装；使用独立沙盒，不读取桌面 `%APPDATA%` 数据。
