# 设计文档：mobile-cmp 架构与实施方案

## 1. 架构总览

```
apps/mobile-cmp/
├─ version.properties              # 版本唯一来源
├─ settings.gradle.kts / build.gradle.kts / gradle.properties
├─ gradle/libs.versions.toml       # Kotlin/Compose/AGP/Miuix/SaltUI 版本
├─ composeApp/
│  ├─ build.gradle.kts             # KMP: androidTarget + jvm("desktop") + iOS 声明
│  └─ src/
│     ├─ commonMain/kotlin/ai/githubforksync/mobile/
│     │  ├─ App.kt                 # 应用入口与主题/壳组装
│     │  ├─ core/                  # AppController / DTO / NativeCore 契约
│     │  ├─ theme/                 # Miuix+SaltUI 融合主题、色板、字体、动效
│     │  ├─ platform/              # 返回键 / 剪贴板 / 外链 expect
│     │  └─ ui/
│     │     ├─ components/         # 自有组件（仅基于 Compose + Miuix + SaltUI）
│     │     ├─ shell/              # 壳、顶栏、导航、浮层、状态胶囊
│     │     └─ pages/              # 仓库 / 令牌 / 设置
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

## 3. 主题：Miuix 为主、SaltUI 融合

- 外层 `MiuixTheme(colors = MiuixColors(dark))`：颜色基于 Miuix `lightColorScheme()` / `darkColorScheme()`，覆盖页面底、卡片面、主强调色以对齐 `c001apk` + Salt Player。
- 内层 `SaltTheme(configs = SaltConfigs.default(isDarkTheme = dark), dynamicColors = SaltColors(dark))`：仅提供 SaltUI 组件令牌；不覆盖 Miuix CompositionLocal。
- `LocalGfsTheme` 暴露统一语义色板（ink/muted/faint/surface/layer/accent/success/warning/danger/selectionTint 等），自绘卡片/文字读取它，保证两套库颜色一致。
- 字体：系统 Sans（Android 中文回退由系统处理），Token 等宽用 Monospace；字号缩放只作用于文字不改变控件高度。
- 组件选型：
  - Miuix：`Scaffold`、`TopAppBar`/`SmallTitle`、`Card`、`NavigationBar`/`NavigationRail`、`Switch`、`TextField`、`TextFieldState`、主题/排版/涟漪。
  - SaltUI：`Button`（主/次/危险操作）、`Card`（指标带/详情卡片）、`BasicDialog` + `DialogTitle`（确认对话框）、`SaltTheme` 形状与颜色。
  - 自绘（Compose 基础 API）：列表卡片、筛选胶囊、指标格、底部抽屉、分段控件、Toast、图标（沿用仓库 Lucide 路径表）。

## 4. 页面设计

### 4.1 壳与导航

- 手机（<600dp）：顶栏 + `Scaffold` 内容 + Miuix `FloatingNavigationBar`（三项悬浮胶囊）+ Salt 风格悬浮状态胶囊。
- 平板（≥600dp）：Miuix `NavigationRail` + 内容；详情以右侧面板呈现（`Box` 叠加，宽 42% clamp 300–560dp）。
- 顶栏：大标题/居中标题结合 c001apk；当前 Token 胶囊入口、主题切换；仓库页保留搜索入口。
- 状态胶囊：悬浮于列表上方或底部导航之上，展示当前 Token、仓库/Fork 数、进度与已选数（Salt Player 风格）。
- 页面切换：`AnimatedContent` 180ms 淡入 + 上移；浮层/抽屉 260ms。

### 4.2 仓库页

- 顶部：标题行（仓库 + 当前 Token 下拉、主题）→ 搜索框 → 2×2 指标分组卡 → 范围分段（Fork/全部）+ 筛选胶囊横向滚动 → 动作条（检查 / 同步 N / 字段 / 全选）。
- 列表：`LazyColumn` + 稳定 `key = row.id` + `contentType`；卡片式行（圆角 16dp，白底/暗色 `surfaceContainer`），字段由 `meta.columns` 控制；左侧选择框（仅 Fork 可用）、Fork/Book 图标、名称与 owner、描述、状态点 + 状态文字 + 更新时间 + 主页链接。
- 手势：点击选择详情；长按触觉反馈 + 打开操作面板；下拉刷新（`PullToRefreshBox` 或 Material pullRefresh，不引入额外 UI 库；实际实现使用 `androidx.compose.material.pullrefresh`，它随 Compose Material 提供，属 Compose 官方 API）；空态/加载态。
- 浮层：详情底部抽屉（平板侧栏）、操作面板、字段/排序面板、删除/同步确认对话框、Toast。

### 4.3 令牌页

- Miuix 分组偏好风格：表单卡（名称、Token 掩码/显隐、保存/取消）、已保存列表卡（激活状态、当前标记、显示/隐藏、编辑、删除）、安全存储说明。

### 4.4 设置页

- `PreferenceGroup` 风格分组卡：外观（Miuix TabRow/分段）、字号缩放、并发数、关于（版本、Rust + Compose Multiplatform、fixture 提示、GitHub API 文档按钮）。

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
