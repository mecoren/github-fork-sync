# 验收记录：mobile-rn（2026-12）

## 1. 环境

| 项 | 实测 |
|---|---|
| OS | Windows 10.0.26300 x64 |
| Rust | 1.100.0（仓库 toolchain） |
| Node.js / npm | 24.16.0 / 11.13.0 |
| React Native / React | 0.88.1 / 19.3.1（New Architecture、Hermes） |
| JDK | 17.0.2（Gradle 9.4.1；wrapper 使用腾讯镜像） |
| Android | SDK 37 / build-tools 37.0.0 / NDK 27.1.12297006 / CMake 3.22.1 |
| 模拟器 | `sdk_gphone16k_x86_64`（Android API 37，16KB page，x86_64） |

> Windows worktree 路径较长时 CMake 会触发 260 字符限制；本次 Android 验证在短路径副本
> `C:\gfsrn` 中执行 Gradle，仓库源码保持一致。

## 2. 构建与静态检查

| 检查 | 结果 |
|---|---|
| `cargo fmt --check` | 通过 |
| `cargo clippy -p gfs-ffi --all-targets` | 通过（新增代码无 warning） |
| `cargo clippy --workspace --all-targets` | 通过（既有 `gfs-settings` needless_return warning 未改动） |
| `cargo test -p gfs-ffi` | 8/8 通过（4 Flutter bridge + 4 C ABI） |
| `cargo test --workspace` | 通过（含 8 个 gfs-ffi/C ABI 测试） |
| `npm run typecheck` | 通过 |
| `npm run lint` | 0 error（21 个既有风格 warning：inline style / no-void） |
| `npm test` | 4 suites / 14 tests 通过 |
| `./gradlew assembleRelease`（R8 + 资源裁剪） | 通过 |
| APK | `app-release.apk` 52MB（arm64-v8a + x86_64 universal；含 `libappmodules.so`、`libgfsbridge.so`、Inter/JetBrains Mono、Hermes bundle） |

Rust 交叉编译产物：`android/app/src/main/rust/{arm64-v8a,x86_64}/libgfs_ffi.a`（生成目录已忽略）。

## 3. 视觉验证

### 3.1 自动 parity

`__tests__/parity.test.ts` 直接读取：

- `apps/desktop-gpui/resources/theme.json`：25 个亮/暗色令牌逐值一致；
- `apps/desktop-gpui/src/theme.rs`：标题栏 48、页面内边距 12、卡片圆角 8、基准字号 13；
- `crates/gfs-state/src/icon_name.rs`：图标动效类型与时长（Spin/Swing/Nudge/Pop/Blink）。

另由 `repo_row.test.tsx` 固定状态文字 use `ink`、更新时间 use `muted` 的 GPUI 语义。

### 3.2 截图

证据位于 `.screenshots/verify-rn/`（不进仓库）：

| 文件 | 场景 |
|---|---|
| `final-fixture.png` | 仓库页 · 暗色 · fixture 500/416/3 |
| `repos-light-verified.png` | 仓库页 · 亮色 · fixture |
| `tokens-light3.png` | 令牌页 · 亮色 |
| `settings-light3.png` | 设置页 · 亮色 |
| `detail-dark3.png` | 详情底部抽屉 |
| `menu-dark3.png` | 长按操作面板 |
| `columns-dark3.png` | 字段与排序面板 |
| `dialog-modal2.png` | 同步确认对话框（Modal） |
| `dialog-confirmed-final.png` | 同步完成后的冲突/失败状态与汇总 Toast |

并排检查结论：配色（window-bg/surface/flyout/selection tint）、组件尺寸、字体层级、圆角/描边、
菜单不透明度、底部导航指示条与抽屉层级均与 GPUI 规范一致。文本栅格化在不同渲染引擎下存在
亚像素差异，不作为像素级判定依据。

### 3.3 设备交互抽查

- fixture 自动加载：500 仓库 / 416 Fork / 3 选中；
- Fork/全部分段、状态筛选胶囊、字段面板、长按菜单与复制子菜单；
- 详情抽屉打开/关闭、状态与信息行；
- 同步确认 → fixture 冲突/失败结果与 Toast 汇总；
- 亮/暗主题切换、Android 系统栏透明与亮暗图标；
- Android 返回键：对话框 → 表菜单 → Token 菜单 → 详情/字段面板。

## 4. 性能实测

同机、release APK、fixture、硬件 GPU 模拟器（`-gpu host`），冷启动与 PSS 各 3 次：

| 指标 | RN 实测 | GPUI 参考 |
|---|---:|---:|
| 启动 TotalTime 中位数 | **497 ms**（491/630/497） | 1214.7 ms |
| 5s PSS 中位数 | **90.2 MB**（89.8/90.2/90.8） | 74.7 MB Private Bytes |
| 空闲 | 无 busy 时 pump 停止 | — |

列表连续合成滑动后的 `gfxinfo`：

| 指标 | 实测 | 目标 |
|---|---:|---:|
| Janky frames | 5.54%（21/379） | <5% |
| p50 / p90 / p95 / p99 | 17 / 18 / 18 / 19 ms | p95 ≤16.7ms |

启动与 PSS 明显优于 GPUI 桌面参考；帧率接近目标，但 p95 与 jank 比例略高于目标。该结果来自
Android 模拟器 + 合成 `input swipe` 连续抛掷，且 `gfxinfo` 会把 Launcher/系统动画计入；仍需在
真机上复测。已安装的 Flutter Android 包为 debuggable 构建（冷启动 6.7–10s、PSS 299–311MB），
不能作为 Flutter release 基线；如需公平基线，应重新构建 release APK 后复测。

## 5. 功能对照

| 功能 | RN 状态 |
|---|---|
| fixture / Token 自动加载 | 已验证 |
| 仓库搜索、Fork/全部、状态筛选、排序 | 已验证（控件与 Rust 快照联动） |
| 指标 2×2、结果计数、状态栏进度 | 已验证 |
| 列表勾选、全选、详情选中、相对时间、主页链接 | 已验证 |
| 详情抽屉（字段/错误/打开/检查/同步） | 已验证 |
| 长按菜单（复制子菜单/检查/勾选/同步/全选/清除） | 已验证 |
| 字段与排序（升降序/显隐/移动/自动宽度/全宽/恢复） | 已验证 |
| 同步确认对话框与结果 Toast | 已验证（含 Modal 按钮） |
| 令牌页表单/列表/显隐/当前标记 | 已验证 |
| Token CRUD 与密钥持久化 | Rust C ABI 测试覆盖；设备手工流程未完整走查 |
| 设置（主题/字号/并发/关于） | 已验证 |
| 亮/暗主题、系统栏配色 | 已验证 |
| R8 release | 已验证 |
| iOS | 工程/Podspec/脚本完成，**未在 macOS 构建** |
| 真实 Token 联网加载/检查/同步 | 未测试（fixture 覆盖状态机；网络链路沿用 `gfs-github`） |
| 设备级帧率/输入延迟 | 仅软件渲染模拟器结果，需真机复测 |

## 6. 已知差异

- 启动页固定 Repos，不恢复桌面 `start_page`；系统主题实时跟随。
- 非 Fork 行 checkbox 禁用；列宽拖拽/分栏/悬停 Tooltip/常显滚动条/键盘快捷键不做呈现复刻。
- 底部抽屉、长按菜单、字段面板是 GPUI 桌面菜单/表格的移动端映射，视觉令牌一致但布局按触摸习惯。
- iOS 使用 Keychain，Android 使用 Keystore；两者均不读取桌面 `%APPDATA%` 数据。
- Universal APK 52MB；生产可按 ABI 拆分或使用 AAB 降低体积。

## 7. 未完成 / 后续

1. 在 macOS 上执行 `scripts/build-ios-rust.sh`、`pod install` 与 Xcode 真机构建。
2. 在硬件 GPU 真机上补测滚动帧率、输入延迟与 5/10s 内存稳定性。
3. 用真实 Token 走查加载/检查/同步与 GitHub 错误文案。
4. 重新构建 Flutter `--release` APK 作为同设备公平性能基线。
5. 如需更低体积，启用 ABI splits 或 Android App Bundle。

## 8. 布局对齐审计（2026-12-08）

- 新增 600/980 三档：<600 底部导航；600–979 76px 左 rail；≥980 184px 导航 + 列表 + 348px 详情侧栏（300–560 约束）。
- 详情开合仍以 Rust `detailsShown`/`detailId` 为唯一来源；宽屏侧栏与底部 `DetailSheet` 共用同一组字段/操作。
- Shell 增加左右安全区；`mobileMetrics.ts` 补充 navRail/navExpanded/detailPanel 尺寸。
- `parity.test.ts` 增加移动 shell 全量几何与三档断点断言；`npm run typecheck`、`npm test`（16 项）通过。
- 宽屏仍使用移动列表，不复刻桌面表头与列宽拖拽（移动端允许差异）。

### 第二轮复核（2026-12-08 晚）

- 复核 600/980 断点、76 rail、184 导航、348 详情侧栏、300–560 约束、44 触控热区与安全区；本轮无代码改动。
- `npm run typecheck`、`npm test`（16 项）通过；移动端继续按平台适配，不参与桌面三栏像素对齐。
