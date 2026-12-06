# GitHub Fork Sync

把个人 Fork 的默认分支批量同步到上游最新提交的 Windows 桌面工具。

当前仓库包含三个功能对等的 Windows 桌面端：

- **GPUI 桌面端**（默认应用）：Rust + GPUI / GPUI Kit 0.11 原生窗口，代码位于 [`apps/desktop-gpui/`](apps/desktop-gpui/)，产物 `github-fork-sync.exe`。
- **egui 桌面端**：Rust + egui / eframe 原生窗口，代码位于 [`apps/desktop-egui/`](apps/desktop-egui/)，产物 `github-fork-sync-egui.exe`。
- **Dioxus Native 桌面端**：Rust + Dioxus Native / Blitz 原生渲染，代码位于 [`apps/desktop-dioxus/`](apps/desktop-dioxus/)，产物 `github-fork-sync-dioxus.exe`。

三者共享 `crates/gfs-*` 后端、`gfs-app-core` 状态机、设置文件与 DPAPI Token 存储，均不使用 WebView 或前端框架。

## 为什么做这个

原有的单文件网页版（[`prd/github-fork-sync-desktop/reference/github-fork-sync.html`](prd/github-fork-sync-desktop/reference/github-fork-sync.html)）能完成同步，但需要手动打开网页、Token 明文存在浏览器 `localStorage`，列表规模变大后表格性能和交互也不理想。

因此将功能迁移为原生桌面应用，目标：

- 功能与网页版等价：多 Token、加载仓库、搜索筛选、状态检查、批量同步、结果反馈。
- 视觉与交互复刻 Argus：标题栏、侧边导航、指标带、虚拟表格、详情栏、状态栏、亮暗主题。
- 单文件分发：不依赖 WebView2、VC++ 运行库和外部资源目录。
- 性能：500 行仓库列表滚动流畅，状态批量更新不触发整表重绘。
- Token 通过 Windows DPAPI 加密保存，不再落在浏览器存储里。

详细需求与设计见 [`prd/github-fork-sync-desktop/`](prd/github-fork-sync-desktop/)。

## 环境要求

- Windows 10/11 x64
- Rust 1.100.0（仓库内 `rust-toolchain.toml` 已锁定，rustup 会自动安装）
- MSVC 工具链（Visual Studio Build Tools，含 C++ 生成工具与 Windows SDK）

## 应用一览

| 应用 | UI 框架 | 目录 | 包名 | 产物 |
|---|---|---|---|---|
| GitHub Fork Sync 桌面端（默认） | Rust + GPUI（GPUI Kit 0.11） | `apps/desktop-gpui` | `github-fork-sync-gpui` | `github-fork-sync.exe` |
| GitHub Fork Sync egui 桌面端 | Rust + egui / eframe 0.38 | `apps/desktop-egui` | `github-fork-sync-egui` | `github-fork-sync-egui.exe` |
| GitHub Fork Sync Dioxus 桌面端 | Rust + Dioxus Native 0.8 alpha / Blitz 0.3 beta | `apps/desktop-dioxus` | `github-fork-sync-dioxus` | `github-fork-sync-dioxus.exe` |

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

启动参数（可选）：

```powershell
cargo run -- --theme dark        # 临时覆盖主题：dark | light
cargo run -- --fixture           # 演示模式：无需 Token，加载 500 行示例仓库
cargo run -- --opaque-window     # 关闭 Mica 背景，使用不透明窗口
```

首次编译需要拉取并构建 GPUI 依赖，耗时较长；后续增量编译很快。根 `Cargo.toml` 的 dev profile 已对依赖开启 `opt-level = 2`，兼顾调试与运行性能。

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

## 启动（Dioxus Native 桌面端）

`apps/desktop-dioxus`（包名 `github-fork-sync-dioxus`，可执行文件 `github-fork-sync-dioxus.exe`）使用 Dioxus Native + Blitz 原生渲染，不用 WebView、不用 `dx serve/bundle`：

```powershell
# 1. 仓库根目录启动
cargo run -p github-fork-sync-dioxus

# 2. 进入应用目录启动
cd apps/desktop-dioxus
cargo run

# 3. 演示模式（无需 Token，500 行模拟仓库）
cargo run -p github-fork-sync-dioxus -- --fixture --opaque-window

# 4. 指定初始页面、主题与帧统计
cargo run -p github-fork-sync-dioxus -- --page tokens --theme dark --stats
```

参数：`--theme dark|light`、`--fixture`、`--opaque-window`、`--page repos|tokens|settings`、`--stats`（写入帧耗时统计，默认 `%LOCALAPPDATA%\github-fork-sync\logs\dioxus-stats.jsonl`，可用 `GFS_STATS_PATH` 覆盖）。

Dioxus 端使用 Blitz 的 `vello-cpu-softbuffer` 后端；Blitz 0.3 beta 已实现 IME 组合输入，中文输入法可直接在搜索框/Token 名称中使用。该端处于 Dioxus 0.8 alpha / Blitz 0.3 beta 阶段，依赖版本在 `apps/desktop-dioxus/Cargo.toml` 中精确锁定。

## 编译与检查

```powershell
cargo fmt --check                      # 格式检查
cargo clippy --workspace --all-targets # 静态检查
cargo test --workspace                 # 单元测试（后端 crates + 三个桌面端）
cargo build                            # 开发构建（默认只构建 desktop-gpui）
cargo build -p github-fork-sync-egui   # 单独构建 egui 桌面端
cargo build -p github-fork-sync-dioxus # 单独构建 Dioxus 桌面端
```

## 构建（生产）

```powershell
cargo build --release                        # GPUI 默认应用
cargo build -p github-fork-sync-egui --release
cargo build -p github-fork-sync-dioxus --release
```

产物：

- GPUI：`target/release/github-fork-sync.exe`
- egui：`target/release/github-fork-sync-egui.exe`
- Dioxus：`target/release/github-fork-sync-dioxus.exe`

三个 exe 都可直接拷走运行，无需安装。

release 配置说明：

- `lto = "fat"`、`codegen-units = 1`、`strip = true`、`panic = "abort"`：体积最小、运行最快。
- 三个应用各自的 `build.rs` 都将 VC++ 运行时静态链接进 exe，并嵌入各自的 `resources/app.ico` 与版本信息。
- 主题令牌通过 `include_str!` 编译进二进制；GPUI/egui 使用 `resources/theme.json`，Dioxus 使用同一份令牌的副本 `apps/desktop-dioxus/resources/theme.json`。

需要快速验证发布行为、但不想等完整 LTO 时，可用：

```powershell
cargo build --profile quick                        # GPUI
cargo build --profile quick -p github-fork-sync-egui
cargo build --profile quick -p github-fork-sync-dioxus
```

产物位于 `target/quick/github-fork-sync.exe`、`target/quick/github-fork-sync-egui.exe` 与 `target/quick/github-fork-sync-dioxus.exe`，体积更大、未 strip，但编译明显更快。

## 数据位置

- 设置：`%APPDATA%\github-fork-sync\settings.json`
- 日志：`%LOCALAPPDATA%\github-fork-sync\logs`
- Token：DPAPI 加密后保存为同目录下的 `tokens.dat`

## 目录结构

```
crates/         后端逻辑（gfs- 前缀 crate）
  gfs-app-core     UI 无关的应用状态、表格数据、图标语义与布局常量
  gfs-model       领域模型与展示格式化
  gfs-github      GitHub REST API 客户端
  gfs-runtime     异步任务编排与事件通道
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
  desktop-egui/   egui 桌面端（产物 github-fork-sync-egui.exe）
    src/            界面源码（app、state、theme、fonts、icons、ui）
    resources/      图标、主题令牌与窗口图标
    build-support/  Windows 构建辅助（静态 VC 运行时）
    scripts/        窗口截图、UI 驱动、性能测量与对比脚本
  desktop-dioxus/ Dioxus Native 桌面端（产物 github-fork-sync-dioxus.exe）
    src/            界面源码（app、theme、icons、platform、ui）
    resources/      图标、主题令牌与窗口图标
    build-support/  Windows 构建辅助（静态 VC 运行时）
    scripts/        窗口截图、UI 驱动、性能测量与对比脚本
prd/            需求、设计与网页版参考实现
```

结构约定见 [`AGENTS.md`](AGENTS.md)：后端逻辑一律放 `crates/`（`gfs-` 前缀），前端应用一律放 `apps/<app-name>/`，新增桌面端或移动端时复用 `crates/`，不要复制后端代码。
