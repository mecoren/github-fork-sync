# 设计文档：mobile-cmp 架构与实施方案

## 1. 架构总览

```
apps/mobile-cmp/
├─ version.properties              # 版本唯一来源
├─ settings.gradle.kts / build.gradle.kts / gradle.properties
├─ gradle/libs.versions.toml       # Kotlin/Compose/AGP/Miuix 版本
├─ composeApp/
│  ├─ build.gradle.kts             # KMP: androidTarget + jvm("desktop") + iOS 声明
│  └─ src/
│     ├─ commonMain/kotlin/ai/githubforksync/mobile/
│     │  ├─ App.kt                 # 应用入口与主题/壳组装
│     │  ├─ core/                  # AppController / DTO / NativeCore 契约
│     │  ├─ theme/                 # Miuix ThemeController 主题、UiPrefs 本地偏好、色板
│     │  ├─ platform/              # 返回键 / 剪贴板 / 外链 expect
│     │  └─ ui/
│     │     ├─ components/         # 通用组件（仅基于 Compose + Miuix）
│     │     ├─ shell/              # 壳、OS4 顶栏/胶囊底栏、分页、浮层、状态胶囊
│     │     └─ pages/              # 仓库 / 令牌 / 设置 / 主题设置 / 关于
│     ├─ jvmSharedMain/            # JNI NativeCore actual
│     ├─ androidMain/              # Activity、Keystore、Manifest、资源
│     ├─ desktopMain/              # 预览入口（--size / --fixture / --theme / --page）
│     └─ commonTest/               # DTO/命令/主题令牌/状态逻辑测试
└─ scripts/
   ├─ build-android-jni.ps1
   ├─ build-desktop-jni.ps1
   ├─ release.ps1                  # 版本 bump、构建、校验、产物收集
   ├─ parity-check.ps1             # 常态化对标校验与报告
   └─ perf-check.ps1               # Android 滚动帧耗时采样
```

后端逻辑不复制：通过 `crates/gfs-bridge` 暴露的 JSON 命令与快照，经 `crates/gfs-jni` 调用。`gfs-jni` 为 Kotlin 类 `ai.githubforksync.mobile.core.NativeBridge` 增加同名 JNI 导出别名，保留既有 `ai.githubforksync.compose.core.NativeBridge` 导出，确保 `apps/multi-compose` 不受影响。

## 2. 状态与数据流

- `AppController` 是 Compose 侧唯一状态容器：创建 Rust 句柄、读取 `meta`/`rows` 快照、转发全部 `CoreCommand`。
- `rows` 仅在 `meta.tableRevision` 变化时重新拉取，避免每帧反序列化 500 行。
- 忙碌（loading/checking/syncing）时以 16ms 调度 `pump`，空闲停止；Toast 按 Rust 返回的 `remainingMs` 到期后重新拉取，不在 UI 伪造计时。
- 所有筛选、排序、选择、菜单可用性、校验、持久化均由 Rust 权威状态决定，UI 只渲染快照与派发命令。

## 3. 主题与外观（Miuix 原生 + OS4）

- 以 `ThemeController` 计算配色后套用 `MiuixTheme(colors = colors)`：默认（未开启系统主题色且主题颜色为默认）使用 Miuix `lightColorScheme()` / `darkColorScheme()` 原生色板（强调色亮 `#3482FF` / 暗 `#277AF7`）；开启系统主题色使用 `MonetLight/MonetDark`（系统取色）；选择主题颜色/自定义颜色时以种子色 + `ThemePaletteStyle` 生成配色。暗色主题将 `background` / `surface` 统一覆盖为 `#101010`，纯黑时覆盖为 `#000000`。
- `LocalGfsTheme` 暴露由 Miuix `Colors` 派生的语义色板（ink/muted/faint/accent/success/warning/danger/selectionTint 等），自绘小组件只读取它，不另建色板。
- 字号缩放通过 `LocalDensity` 的 `fontScale` 放大全部文本（包含 Miuix 组件），不改变控件高度与间距。
- 本地外观偏好（系统主题色、纯黑、主题颜色、自定义颜色、调色风格、底栏切换触感）由 `UiPrefs` expect/actual 持久化：Android SharedPreferences / 桌面 `java.util.prefs.Preferences`；主题模式、字号与并发仍由 Rust 共享状态持久化。
- 组件选型（全部 Miuix）：`Scaffold`、`GlassTopAppBar`、`GlassNavigationBar`、`GlassIconButton`、`OverlayBottomSheet`、`OverlayDialog`、`OverlayDropdownPreference`、`SwitchPreference`、`ArrowPreference`、`BasicComponent`、`SmallTitle`、`Card`、`Button`/`IconButton`、`TextField`、`Checkbox`、`Switch`、`PullToRefresh`、`NavigationRail`、`Icon`/`Text`。
- 图标统一来自 `miuix-icons-symbol`：`MiuixIcons.Symbol.*.toImageVector(defaultSize = 28.dp)` 缓存为 `ImageVector`，设置项前导图标 28dp、`padding(end = 8.dp)`、着色 `onBackground`；上/下箭头使用 `ArrowDown` / `ChevronForward` 旋转实现。
- 自绘（Compose 基础 API，仅读取 Miuix 色板）：筛选胶囊、分段控件、状态点、指标格。

## 4. 页面设计

### 4.1 壳与导航（OS4）

- 手机（<600dp）：每页自带 OS4 `GlassTopAppBar`（渐进模糊采样内容区、大标题随滚动收起，右侧 Token 胶囊 + 主题切换玻璃按钮），`HorizontalPager` 承载三页并支持左右滑动（Miuix `springAnimateToPage`），底栏为 `GlassNavigationBar` 玻璃胶囊，状态胶囊悬浮于底栏上方。
- 平板（≥600dp）：左侧 Miuix `NavigationRail` + 复用同一 `HorizontalPager`；详情以右侧面板呈现（宽 42% clamp 300–560dp）。
- 页面与底栏双向同步：点击底栏即时更新选中态、派发 `SetPage` 并弹簧动画切页；滑动 settle 后同步选中态与 Rust 页面；外部 `SetPage` 触发动画切页；设置子页打开时隐藏底栏/状态胶囊并禁用滑动。
- 顶栏与底栏共用 `LayerBackdrop` 采样内容区；运行时着色器不可用时退化为不透明 Miuix 栏。
- 浮层：`OverlayBottomSheet`（操作面板、令牌选择、字段排序、详情）、`OverlayDialog`（确认/删除、自定义主题颜色）、`OverlayDropdownPreference`（下拉偏好）、Toast。

### 4.2 仓库页

- 页面内容置于 `PullToRefresh`（Miuix）+ `LazyColumn`（nestedScroll 接入顶栏滚动）：搜索框（Miuix `TextField`）→ 2×2 指标分组卡 → 范围分段（Fork/全部）+ 检查/同步/字段动作条 → 筛选胶囊横向滚动 → 列表头（全选/排序展示）→ 仓库卡片。
- 列表：`LazyColumn` + 稳定 `key = row.id` + `contentType`；卡片式行使用 Miuix `Card`（圆角 16dp，`surfaceContainer`），字段由 `meta.columns` 控制；左侧选择框（Miuix `Checkbox`，仅 Fork 可用）、Fork/Book 图标、名称与 owner、描述、状态点 + 状态文字 + 更新时间 + 主页链接。
- 手势：点击选择详情；长按触觉反馈 + 打开操作面板；下拉刷新使用 Miuix `PullToRefresh`；空态/加载态使用 Miuix 文本与 `CircularProgressIndicator`。

### 4.3 令牌页

- Miuix 页面骨架 + `SmallTitle` + `Card`：表单卡（Miuix `TextField`、名称、Token 掩码/显隐、保存/取消）、已保存列表卡（激活状态、当前/编辑中标记、设为当前/显示隐藏/编辑/删除图标按钮）、安全存储说明。

### 4.4 设置页与子页

- 主设置页采用 Miuix 偏好分组：`SmallTitle`（个性化 / 同步 / 其他）+ `Card` + `ArrowPreference` / `OverlayDropdownPreference`；包含主题设置入口、字号缩放（100/110/125%）、并发数（2/4/8）、关于应用入口。
- 主题设置子页（`GlassTopAppBar` 返回）：外观卡与参考实现保持同一配置口径：`系统主题色` 开关；关闭时显示 `主题颜色`（20 项：默认 / 19 个内置种子色 / 自定义）与 `调色风格`（9 项，主题颜色非默认时显示）；`深色主题`（跟随系统 / 总是开启 / 总是关闭）；`纯黑背景`（非总是关闭时显示）；每行带 Miuix 变量符号前导图标。自定义颜色使用 6 位十六进制输入对话框（hint `6650A4`，仅允许 `0-9a-fA-F`，满 6 位后可保存）。导航与动画卡保留 `底栏切换触感`。
- 关于子页：应用图标/名称/版本、技术栈卡（Rust + Compose Multiplatform · Miuix）、GitHub API 文档入口、fixture 演示提示。

## 5. 发布与回滚

- `version.properties` 为唯一版本源；`scripts/release.ps1` 支持 `-Bump patch|minor|major|build`、`-Channel beta|stable`、`-Build` 开关。
- 本地未配置签名时 release 使用 debug 签名仅限本地验证；CI 正式发布强制 `MOBILE_CMP_KEYSTORE_*` 环境变量签名，缺失即失败。
- 构建产物：`dist/github-fork-sync-mobile-<version>-android.apk`、`.aab`、`.sha256`、`build-info.json`。
- GitHub Actions：`mobile-cmp-release.yml`（main 推送自动生成 Beta 预发布；`mobile-cmp-v<version>` tag 或手动 stable 触发正式发布，要求 `MOBILE_CMP_KEYSTORE_*` secrets）；`ci.yml` 新增 `mobile-cmp` 门禁 job。
- 回滚：保留历史版本产物与 tag；回滚采用上一稳定 tag 重新构建并提升 `VERSION_CODE` 发布；Android 侧提供 staged rollout 建议步骤（详见 `release.md`）。

## 6. 原子节点与验收

| 节点 | 内容 | 验收 |
|---|---|---|
| P0 | PRD + 版本锁定 | 文档齐全，版本与参考工程一致 |
| P1 | Gradle 骨架、JNI 别名、控制器、Keystore | `compileDebugKotlinAndroid`、`desktopTest` 通过 |
| P2 | 主题、组件 | 主题令牌单测通过；桌面预览亮暗截图 |
| P3 | 壳与三页、浮层 | 功能矩阵逐项验证；UI 逻辑测试通过 |
| P4 | 构建/发布脚本/CI | `assembleDebug`/`assembleRelease` 产出；脚本可执行 |
| P5 | 性能与视觉验收 | 500 行滚动测试与截图；记录数据 |
| P6 | README/验证文档/提交 | 根 README 更新；提交并合并 main |
