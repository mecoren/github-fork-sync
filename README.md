# GitHub Fork Sync

把个人 Fork 的默认分支批量同步到上游最新提交的 Windows 桌面工具。

仓库内包含三个功能对等的 Windows 桌面端，共用 `crates/gfs-*` 后端、设置文件与 DPAPI Token 存储：

| 应用 | UI 框架 | 目录 | 包名 | 产物 |
|---|---|---|---|---|
| GitHub Fork Sync 桌面端（默认） | Rust + GPUI（GPUI Kit 0.11） | `apps/desktop-gpui` | `github-fork-sync-gpui` | `target/release/github-fork-sync.exe` |
| GitHub Fork Sync（Tauri） | Rust + Tauri 2 + React 19 / TypeScript（WebView2） | `apps/desktop-tauri` | `github-fork-sync-tauri` | `target/release/github-fork-sync-tauri.exe` |
| GitHub Fork Sync egui 桌面端 | Rust + egui / eframe 0.38 | `apps/desktop-egui` | `github-fork-sync-egui` | `target/release/github-fork-sync-egui.exe` |

GPUI 与 Tauri 端共用 `gfs-session` 状态机；三个端均复用同一套后端逻辑。GPUI / egui 为原生窗口，Tauri 端使用系统 WebView2。

## 为什么做这个

原有的单文件网页版（[`prd/github-fork-sync-desktop/reference/github-fork-sync.html`](prd/github-fork-sync-desktop/reference/github-fork-sync.html)）能完成同步，但需要手动打开网页、Token 明文存在浏览器 `localStorage`，列表规模变大后表格性能和交互也不理想。

因此将功能迁移为原生桌面应用，目标：

- 功能与网页版等价：多 Token、加载仓库、搜索筛选、状态检查、批量同步、结果反馈。
- 视觉与交互复刻 Argus：标题栏、侧边导航、指标带、虚拟表格、详情栏、状态栏、亮暗主题。
- Token 通过 Windows DPAPI 加密保存，不再落在浏览器存储里。
- 性能：500 行仓库列表滚动流畅，状态批量更新不触发整表重绘。
- GPUI / egui 单文件分发，不依赖 WebView2 与 VC++ 运行库；Tauri 端与 GPUI 端共用后端与状态机。

## 环境要求

- Windows 10/11 x64
- Rust 1.100.0（仓库内 `rust-toolchain.toml` 已锁定，rustup 会自动安装）
- MSVC 工具链（Visual Studio Build Tools，含 C++ 生成工具与 Windows SDK）
- GPUI / egui 端：无额外运行时
- Tauri 端：Node.js ≥ 20.19 + pnpm（本仓库使用 pnpm 11），以及 **WebView2 Runtime**（Windows 11 自带；Windows 10 需安装 Evergreen Runtime）

## 启动（GPUI 桌面端，默认）

`apps/desktop-gpui`（包名 `github-fork-sync-gpui`，可执行文件 `github-fork-sync.exe`）是根目录 `cargo run` / `cargo build` 的默认应用。以下命令任选其一：

```powershell
# 1. 仓库根目录直接启动（default-members 已指向 desktop-gpui）
cargo run

# 2. 进入 GPUI 应用目录启动
cd apps/desktop-gpui
cargo run

# 3. 从根目录显式指定包
cargo run -p github-fork-sync-gpui
```

启动参数（GPUI / egui / Tauri 通用，可选）：

```powershell
cargo run -- --theme dark        # 临时覆盖主题：dark | light
cargo run -- --fixture           # 演示模式：无需 Token，加载 500 行示例仓库
cargo run -- --opaque-window     # 关闭 Mica 背景，使用不透明窗口
cargo run -- --page tokens       # 启动页：repos（默认）| tokens | settings
```

首次编译需要拉取并构建 GPUI 依赖，耗时较长；后续增量编译很快。根 `Cargo.toml` 的 dev profile 已对依赖开启 `opt-level = 2`，兼顾调试与运行性能。

## 启动（Tauri 桌面端）

开发模式（Tauri CLI 会启动 Vite 并运行调试构建，Vite 端口为 5273）：

```powershell
cd apps/desktop-tauri
pnpm install
pnpm tauri dev
```

调试构建（`cargo run`）按 Tauri 约定加载 `devUrl`，因此需要先单独启动 Vite：

```powershell
# 终端 1
cd apps/desktop-tauri
pnpm dev

# 终端 2（仓库根目录）
cargo run -p github-fork-sync-tauri -- --fixture
```

运行嵌入前端资源的独立构建（不依赖 Vite；`quick` 使用 release 配置但关闭 LTO，适合验证）：

```powershell
cd apps/desktop-tauri
pnpm build
cd ..\..
cargo build --profile quick -p github-fork-sync-tauri --features custom-protocol
target\quick\github-fork-sync-tauri.exe --fixture
```

## 启动（egui 桌面端）

`apps/desktop-egui`（包名 `github-fork-sync-egui`，可执行文件 `github-fork-sync-egui.exe`）与 GPUI 版共享数据文件，命令行参数相同：

```powershell
# 1. 仓库根目录启动
cargo run -p github-fork-sync-egui

# 2. 进入 egui 应用目录启动
cd apps/desktop-egui
cargo run

# 3. 演示模式（无需 Token，500 行模拟仓库）
cargo run -p github-fork-sync-egui -- --fixture --opaque-window

# 4. 指定初始页面与主题
cargo run -p github-fork-sync-egui -- --page tokens --theme dark
```

参数：`--theme dark|light`、`--fixture`、`--opaque-window`、`--page repos|tokens|settings`、`--wgpu`、`--stats`（写入帧耗时统计，默认输出到 `%LOCALAPPDATA%\github-fork-sync\logs\egui-stats.jsonl`）。

egui 端默认使用 OpenGL（glow）渲染器，内存占用明显低于 wgpu 软件适配器；仅在做渲染器对比或排查驱动问题时加 `--wgpu` 切换到 wgpu。

## 编译与检查

```powershell
cargo fmt --check                      # 格式检查
cargo clippy --workspace --all-targets # 静态检查
cargo test --workspace                 # 单元测试（后端 crates + 三个桌面端）
cargo build                            # 开发构建（默认只构建 desktop-gpui）
cargo build -p github-fork-sync-egui   # 单独构建 egui 桌面端

cd apps/desktop-tauri
pnpm run typecheck                     # TypeScript 检查
pnpm run build                         # 前端生产构建（tsc + vite）
```

## 构建（生产）

GPUI 端：

```powershell
cargo build --release
```

产物：`target/release/github-fork-sync.exe`，可直接拷走运行，无需安装。

egui 端：

```powershell
cargo build --release -p github-fork-sync-egui
```

产物：`target/release/github-fork-sync-egui.exe`，可直接拷走运行，无需安装。

Tauri 端：

```powershell
cd apps/desktop-tauri
pnpm install
pnpm build
cd ..\..
cargo build --release -p github-fork-sync-tauri --features custom-protocol
```

`custom-protocol` 让 Tauri 使用内嵌前端资源；不启用时按开发模式加载 `devUrl`。
产物：`target/release/github-fork-sync-tauri.exe`，需要系统 WebView2 运行时。

也可以使用 Tauri CLI（当前配置关闭了安装包，只产出便携 exe）：

```powershell
cd apps/desktop-tauri
pnpm tauri build
```

release 配置说明：

- `lto = "fat"`、`codegen-units = 1`、`strip = true`、`panic = "abort"`：体积最小、运行最快。
- 三个应用各自的 `build.rs` 都将 VC++ 运行时静态链接进 exe，并嵌入应用图标与版本信息。
- 主题令牌：GPUI / egui 通过 `include_str!` 编译进二进制（`apps/desktop-gpui/resources/theme.json`、`apps/desktop-egui/resources/theme.json`）；Tauri 端把它固化为 CSS 变量。
- Tauri 端必须在前端构建之后再执行 `cargo build --release --features custom-protocol`；否则嵌入的是空的 `dist`。
  `pnpm tauri build` 会自动启用该 feature。

需要快速验证发布行为、但不想等完整 LTO 时，可用：

```powershell
cargo build --profile quick
cargo build --profile quick -p github-fork-sync-egui
cargo build --profile quick -p github-fork-sync-tauri --features custom-protocol
```

产物位于 `target/quick/github-fork-sync.exe`、`target/quick/github-fork-sync-egui.exe` 与
`target/quick/github-fork-sync-tauri.exe`，体积更大、未 strip，但编译明显更快。

## 数据位置（三个端共用）

- 设置：`%APPDATA%\github-fork-sync\settings.json`
- 日志：`%LOCALAPPDATA%\github-fork-sync\logs`
- Token：DPAPI 加密后保存为同目录下的 `tokens.dat`

三个端可互换使用同一份设置与 Token；同时运行时以最后写入为准。

## 目录结构

```
crates/         后端逻辑（gfs- 前缀 crate）
  gfs-model       领域模型与展示格式化
  gfs-github      GitHub REST API 客户端
  gfs-runtime     异步任务编排与事件通道
  gfs-session     跨端状态机、菜单模型与表格视图数据
  gfs-settings    配置持久化与文件日志
  gfs-vault       Token 存储（Windows DPAPI 加密）
  gfs-platform    Windows 平台能力探测
  gfs-fixture     演示数据（--fixture 模式）
apps/           前端 UI 应用
  desktop-gpui/   GPUI 桌面端（产物 github-fork-sync.exe）
    src/            界面源码（app、theme、ui）
    resources/      图标与主题令牌
    build-support/  Windows 构建辅助（静态 VC 运行时）
    scripts/        辅助脚本（图标生成、窗口截图）
  desktop-tauri/  Tauri 桌面端（产物 github-fork-sync-tauri.exe）
    src/            React 前端（组件、页面、动效、样式）
    src-tauri/      Tauri 壳（命令、事件、窗口、构建配置）
    scripts/        图标生成与验证脚本
  desktop-egui/   egui 桌面端（产物 github-fork-sync-egui.exe）
    src/            界面源码（app、state、theme、fonts、icons、ui）
    resources/      图标、主题令牌与窗口图标
    build-support/  Windows 构建辅助（静态 VC 运行时）
    scripts/        窗口截图、UI 驱动、性能测量与对比脚本
prd/            需求、设计与网页版参考实现
```

结构约定见 [`AGENTS.md`](AGENTS.md)：后端逻辑一律放 `crates/`（`gfs-` 前缀），前端应用一律放 `apps/<app-name>/`；跨端功能逻辑必须下沉到 `crates/`，不得在应用内重复实现。

## 与 GPUI 基准的已知差异（Tauri 端）

- Windows 11 贴靠布局（悬停最大化按钮时的布局浮出）：GPUI 使用原生 `WM_NCHITTEST` 命中，Tauri 自绘标题栏无法复现；拖动、双击最大化与 Aero Snap 保留。
- 文本抗锯齿由不同渲染器完成（两者均使用 DirectWrite 与同一字体），字形细节可能有肉眼可见的轻微差异。
- Tauri 端依赖系统 WebView2，内存与冷启动受 WebView2 多进程架构影响；设计文档附录记录了实测数据。
- 设置页「关于」副标题为 Tauri 文案（`Rust + Tauri · WebView2 桌面应用`）。
