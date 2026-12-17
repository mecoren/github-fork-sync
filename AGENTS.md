# AGENTS.md

本文件记录本仓库对 AI 编码代理的约定，代理在本仓库执行任务时必须遵守。

## 仓库结构（强制）

```
crates/   后端逻辑，crate 名必须以 gfs- 为前缀
apps/     前端 UI 应用，每个应用一个独立子目录
prd/      需求与设计文档
```

### 后端（`crates/`）

- 所有后端逻辑代码（领域模型、外部 API 客户端、异步编排、本地存储、平台能力等）一律放在 `crates/` 下。
- crate 命名必须为 `gfs-<职责>`（kebab-case），例如 `gfs-model`、`gfs-github`、`gfs-runtime`。
- 每个 crate 职责单一、可独立复用；**不得依赖 `apps/` 下的任何代码**。
- crate 之间依赖必须无环；共享版本与依赖版本只在根 `Cargo.toml` 的 `[workspace.package]` / `[workspace.dependencies]` 声明一次。
- 平台专属依赖（如 `windows`）按实际使用声明；新增非 Windows 端时再按 target 门控（见「已知边界」）。

### 前端（`apps/`）

- 当前 UI 应用：`apps/desktop-gpui`（Rust + GPUI / GPUI Kit 0.11，包名 `github-fork-sync-gpui`，产物 `github-fork-sync.exe`）。
- 每个独立的前端应用对应 `apps/` 下的一个独立子目录，例如 `apps/desktop-gpui`。
- 应用目录自带全部专属文件：`Cargo.toml`、`src/`、`resources/`、`build.rs`、`build-support/`、`scripts/`。**不得把应用专属的资源、构建脚本或依赖散落在仓库根目录**。
- 应用只能依赖 `crates/gfs-*` 与自身专属依赖；**禁止应用之间互相依赖**，需要跨端共享的逻辑必须下沉到 `crates/`。
- 新增桌面端或移动端时：新建 `apps/<app-name>/`，复用 `crates/gfs-*`，**不要复制后端代码**；若发现后端逻辑写在了应用里，应先下沉到 `crates/` 再接入。

### 多端功能与 UI 基准（强制）

- **所有功能必须先在 `apps/desktop-gpui`（GPUI）上实现**，并以 GPUI 端为功能基准；其他端不得先于 GPUI 端定义功能行为。
- 桌面端与移动端的功能集合必须一致；功能逻辑（数据、状态、校验、错误口径等）统一下沉到 `crates/gfs-*`，各端只做展示与交互适配，不得重复实现。
- 各端 UI 必须符合所在平台的布局与操作习惯：桌面端按桌面习惯（多列布局、鼠标悬停、快捷键等），移动端按移动习惯（单列/纵向滚动、触控热区、手势、底部导航等）。
- 跨端只共享功能与信息架构，**不照搬具体布局实现**；新增端或迁移功能时，在 README / PRD 中同步说明与 GPUI 基准的功能对应关系及 UI 差异。

### README 必须写清启动、编译、构建（强制）

- 根 `README.md` 是唯一的启动入口文档。**新增、替换或迁移 UI 框架/应用时，必须同步更新 README**，不得只改代码。
- README 至少要包含以下内容：
  1. 应用一览：UI 框架、所在目录、包名、产物名（如 `apps/desktop-gpui` / GPUI / `github-fork-sync-gpui` / `github-fork-sync.exe`）；
  2. 启动命令：仓库根目录方式与应用目录方式都要给出，并注明启动参数；
  3. 编译/检查命令：`cargo fmt --check`、`cargo clippy --workspace --all-targets`、`cargo test --workspace`、`cargo build`；
  4. 生产构建命令与产物路径（如 `cargo build --release` → `target/release/github-fork-sync.exe`）；
  5. 运行前置条件（工具链、系统依赖等）。
- 命令必须是真实可执行的 PowerShell 写法，并经过实际运行验证；禁止写「见某脚本」或未验证的命令。
- 仓库存在多个 UI 应用时，README 的「应用一览」逐条列出，每个应用都要满足上述 1–5 项，并同步更新「目录结构」。
- 只更换 UI 框架（如 GPUI → 其他框架）而不改目录时，同样必须重写 README 中的框架名称、启动命令与构建说明。

### 命名与注释

- 标识符、文件名、目录名一律使用英文（字母、数字、下划线、短横线），禁止拼音或中文。
- 复杂逻辑（分支嵌套 ≥3 层、递归/并发/非常规算法、超过 15 行的非平凡代码）必须添加中文注释，说明「为什么这样做」。

## 依赖与构建约定

- 单一 Cargo workspace、单一 `Cargo.lock`；`default-members` 指向当前主应用，保证根目录 `cargo run` / `cargo build` / `cargo test` 直接可用。
- 工具链由根 `rust-toolchain.toml` 锁定，`target-dir` 由 `.cargo/config.toml` 统一，不要在子包内另设。
- 可执行文件名、运行时数据路径、CLI 参数属于对外契约，重构时不得变更。

## 敏感数据与本地产物（强制）

- **不得入库**：测试与界面验证截图、录屏、视觉回归比对输出（`png` / `jpg` / `webp` / `gif` / `mp4`），以及构建/测试日志、性能采样、崩溃转储。
- **不得入库**：真实凭据与隐私数据，包括 GitHub Token、Cookie、私钥、证书、口令、DPAPI 密文、Android Keystore 导出物、代理账号，以及真实接口抓包（HAR、网络日志）和真实用户仓库数据的导出文件（`*.json` / `*.db` / `*.sqlite`）。
- 验证产物只写本地已被忽略的目录：`/.screenshots/`、`/.tmp/`、`/target/`；需要保留时放在这些目录内，**不得新建会被跟踪的目录存放截图或日志**。
- 文档、PRD、测试用例、提交信息中涉及凭据一律用占位符（如 `GITHUB_TOKEN`、`ghp_xxxxxxxx`、`<redacted>`），禁止粘贴真实值或新增 `*.env` / `local.properties` 之类的本地配置文件。
- 提交前用 `git status --ignored` 与 `git check-ignore -v <path>` 确认忽略规则生效；**禁止用 `git add -f` 绕过 `.gitignore`**。
- 一旦发现敏感文件已被跟踪：先 `git rm --cached <path>` 并补充 `.gitignore`，同时提示用户轮换已泄露的凭据，不得直接提交。

## 提交前验证

```powershell
cargo fmt --check
cargo clippy --workspace --all-targets
cargo test --workspace
cargo build --release   # 或 --profile quick
```

- 界面验证产物（截图等）只放本地已被忽略的目录（`/.screenshots/`），具体口径见「敏感数据与本地产物（强制）」。
- 未经用户明确要求，不执行 `git commit` / `git push`。

## 文档约定

- 需求与设计文档放 `prd/<topic>/`（`requirements.md` + `design.md`）；复杂改造先出文档并等用户确认，再写代码。
- 历史 `prd/github-fork-sync-desktop/` 为冻结档案，不回改。

## 已知边界

- `gfs-vault` / `gfs-platform` 直接依赖 Windows API，新增非 Windows 端时需按 target 门控或抽出平台接口。
- `gfs-fixture` 仅提供演示数据（`--fixture`），生产链路不得依赖它。
- `gfs-session` 是 GPUI / Tauri 两个桌面端共用的状态机与视图数据；只做桌面单端时复用它。含移动端/新端的应用复用 `gfs-state`（egui / Dioxus / iced / Slint / CPUI / Rune / nsh / Flutter / Compose / React Native）。两者都封装筛选/排序/菜单/表格布局逻辑，UI 端不得重写。
- `apps/desktop-tauri` 依赖系统 WebView2 运行时与 Node.js/pnpm 构建前端；生产构建前必须先执行 `pnpm build`。
- `apps/multi-compose` 通过 `crates/gfs-bridge` + `crates/gfs-jni` 复用 `gfs-state`；视觉基准为 Salt Player（Windows/Android）界面语言，组件库 SaltUI 3.1.0（用户确认覆盖 GPUI 1:1），桌面端必须 JDK 25。Windows 与 GPUI 共用设置/DPAPI Token，Android 使用 Android Keystore 包裹的 32 字节 AES 密钥。iOS 目标本轮未完成运行验证。
- Compose 桌面端使用 Win32/DWM 实现 Mica、圆角与暗色外观；Windows 11 Snap Layouts 浮出尚未复现，属已知差异。
- GPUI 端使用原生窗口命中测试（含 Windows 11 贴靠布局）；Tauri / CPUI 等自绘标题栏无法复现该浮出，属已知差异。
- `apps/desktop-cpui` 使用 CPUI 0.1.4 CPU 渲染；`vendor/cpui` 仅公开 `TextInput::bare`（自绘输入框外壳），升级 CPUI 时必须重新应用补丁并重跑视觉矩阵。自绘标题栏无法提供 Snap Layouts/系统标题栏菜单，Mica 以不透明 `window-bg` 近似，`tnum` 特性不可用。
- `apps/desktop-rune` 使用 Rune pre-release，固定到 `dev` 提交 `3510090ceca50458afdf2a1166d36712862a558e`；Rune 的渲染/窗口/文本栈依赖其自家 fork，根 `Cargo.toml` 的 `[patch.crates-io]`（`winit`/`wgpu-hal`/`naga`/`parley_engine`/`accesskit_*`/`sctk-adwaita`）必须与 rune 依赖使用同一 URL 与 rev。`vendor/gpu-allocator` 仅把 `windows` 依赖收紧到 0.62，以匹配 Rune 的 `wgpu-hal` fork。升级 Rune 时同步全部 rev/补丁，并重跑 `cargo check --workspace` 确认其他端未受影响。
- Rune 端自绘标题栏使用 `Titlebar::new(48).controls(false)`：保留系统缩放边缘、Aero Snap、Alt+Space 与右键系统菜单；`gfs-platform::window::Platform::install_snap_layouts` 通过 Win32 子类化把最大化按钮映射为 `HTMAXBUTTON` 并接管点击，Windows 11 Snap Layouts 可用。滚轮显式配置 `wheel_line(100.0)` + `WheelCurve::Chromium` 对齐 GPUI（175% DPI 下单格约少 1 帧，属量化差异）；滚动条轨道空白单击翻页，列换位有插入线。文本 `FontSmoothing::DirectWrite` 的字形亚像素仍与 GPUI 存在不可消除差异。
- `apps/multi-nsh` 使用 nsh 0.9.0 + nsh-miuix 0.1.5：`ThemeScope` / `Scaffold` /
  `NavigationRail` / `NavigationBar` 等均为 miuix 组件；视觉基准是 miuix（HyperOS）而非 GPUI。
  桌面窗口 <1080px 时侧栏切换为底部导航；侧栏使用 miuix 官方 262px 展开宽度，
  `gfs-state` 仍按 184/48 推算表格宽度，Store 会补偿视口宽度差。
  仓库表格是业务数据网格，用 miuix 文本、分割线、菜单与 nsh `list` 组合实现（miuix 无表格组件）。
  全窗口覆盖层宿主必须 `pointer_events(BoxNone)`，否则会吞掉外壳点击。
  Android/iOS 打包需 nsh CLI ≥ 0.9.0；本机已用 x86_64 APK 在 Android 17（API 37）模拟器验证
  导航、Token 增删、对话框、主题切换与 Keystore 持久化；arm64 编译通过，armv7/iOS 未验证。
- `apps/mobile-rn` 通过 `crates/gfs-ffi` 的新 C ABI（camelCase JSON）复用 `gfs-state`；构建需要 JDK 17、Android SDK/NDK 27.1、CMake 3.22.1 与 Android Rust targets，iOS 需 macOS/Xcode/CocoaPods。RN 端不恢复桌面 `start_page`，使用独立应用沙盒与 Keystore/Keychain 密钥。
- `vendor/nsh-core` 是 nsh-core 0.9.0 的定向副本：仅为 `FlexWrap` 匹配补通配兜底。
  taffy 0.16.1 的 `flexbox_balance` 特性（blitz/stylo_taffy 在同一 workspace 构建时
  开启）会新增 `Balance`/`BalanceReverse`，而 nsh 只使用 NoWrap/Wrap/WrapReverse；
  升级 nsh 时必须重新应用此补丁并重跑 `cargo check --workspace`。
