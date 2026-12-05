# GitHub Fork Sync

把个人 Fork 的默认分支批量同步到上游最新提交的 Windows 桌面工具。

仓库提供两个功能、样式与交互对等的原生桌面端：

- **GPUI 桌面端**（Rust + GPUI / GPUI Kit 0.11）：[`apps/desktop-gpui/`](apps/desktop-gpui/)，基准实现。
- **iced 桌面端**（Rust + iced 0.14）：[`apps/desktop-iced/`](apps/desktop-iced/)，逐项复刻 GPUI 版本。

两端共享 `crates/gfs-*` 后端、同一份设置与 Token 数据，均为单个便携 exe，不使用 WebView 或前端框架。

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
| GitHub Fork Sync（GPUI） | Rust + GPUI（GPUI Kit 0.11） | `apps/desktop-gpui` | `github-fork-sync-gpui` | `github-fork-sync.exe` |
| GitHub Fork Sync（iced） | Rust + iced 0.14 | `apps/desktop-iced` | `github-fork-sync-iced` | `github-fork-sync-iced.exe` |

## 启动（GPUI 桌面端）

`apps/desktop-gpui`（包名 `github-fork-sync-gpui`，可执行文件 `github-fork-sync.exe`）。以下命令任选其一：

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

## 启动（iced 桌面端）

`apps/desktop-iced`（包名 `github-fork-sync-iced`，可执行文件 `github-fork-sync-iced.exe`）。以下命令任选其一：

```powershell
# 1. 仓库根目录显式指定包（default-members 是 GPUI，不能直接 cargo run）
cargo run -p github-fork-sync-iced

# 2. 进入 iced 应用目录启动
cd apps/desktop-iced
cargo run
```

启动参数与 GPUI 端一致：

```powershell
cargo run -p github-fork-sync-iced -- --theme dark
cargo run -p github-fork-sync-iced -- --fixture
cargo run -p github-fork-sync-iced -- --page tokens
cargo run -p github-fork-sync-iced -- --opaque-window
```

iced 端始终使用不透明窗口背景：wgpu 的 Win32 HWND surface 只支持 `Opaque` alpha 模式，无法像 GPUI 那样透出 Mica；浅色/深色背景由同一份主题令牌绘制，静态视觉与 GPUI 的 Mica 背景一致。`--opaque-window` 可与 GPUI 端共用同一启动脚本，但对 iced 端没有额外效果。

iced 端同样复用 `crates/gfs-*` 后端，并读写与 GPUI 端相同的 `%APPDATA%\github-fork-sync\settings.json` 与 `tokens.dat`；两端可以交替启动，设置、主题、列宽与 Token 均互通。

iced 端使用 iced 0.14 + wgpu 渲染；`apps/desktop-iced/vendor/iced_graphics` 只为字体系统做了裁剪（不再全量加载 Windows Fonts 目录），其余与 iced_graphics 0.14.0 一致，通过根 `Cargo.toml` 的 `[patch.crates-io]` 接入。`Cargo.lock` 固定了可用的 `wgpu-hal 27.0.3`，升级依赖前需重新验证 iced 渲染。

## 编译与检查

```powershell
cargo fmt --check                      # 格式检查
cargo clippy --workspace --all-targets # 静态检查
cargo test --workspace                 # 单元测试（后端 crates + GPUI + iced）
cargo build                            # 开发构建（默认只构建 desktop-gpui）
cargo build -p github-fork-sync-iced   # 单独构建 iced 桌面端
```

## 构建（生产）

```powershell
cargo build --release
```

产物：

- GPUI：`target/release/github-fork-sync.exe`
- iced：`target/release/github-fork-sync-iced.exe`

两者均可直接拷走运行，无需安装。

```powershell
cargo build --release -p github-fork-sync-iced
```

release 配置说明：

- `lto = "fat"`、`codegen-units = 1`、`strip = true`、`panic = "abort"`：体积最小、运行最快。
- 两个应用的 `build.rs` 都将 VC++ 运行时静态链接进 exe，并嵌入各自 `resources/app.ico` 与版本信息。
- 主题令牌通过 `include_str!` 编译进二进制（GPUI 与 iced 各有一份 `resources/theme.json`）。

需要快速验证发布行为、但不想等完整 LTO 时，可用：

```powershell
cargo build --profile quick
cargo build --profile quick -p github-fork-sync-iced
```

产物位于 `target/quick/github-fork-sync.exe` 与 `target/quick/github-fork-sync-iced.exe`，体积更大、未 strip，但编译明显更快。

## 数据位置

两个桌面端共用以下路径，可交替启动：

- 设置：`%APPDATA%\github-fork-sync\settings.json`
- 日志：`%LOCALAPPDATA%\github-fork-sync\logs`
- Token：DPAPI 加密后保存为同目录下的 `tokens.dat`

## 目录结构

```
crates/         后端逻辑（gfs- 前缀 crate）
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
  desktop-iced/   iced 桌面端（产物 github-fork-sync-iced.exe）
    src/            界面源码（app、theme、icons、table_model、ui）
    resources/      Lucide 图标、主题令牌与 exe 图标
    build-support/  Windows 构建辅助（静态 VC 运行时）
    scripts/        辅助脚本（图标生成、窗口截图）
prd/            需求、设计与网页版参考实现
```

结构约定见 [`AGENTS.md`](AGENTS.md)：后端逻辑一律放 `crates/`（`gfs-` 前缀），前端应用一律放 `apps/<app-name>/`，新增桌面端或移动端时复用 `crates/`，不要复制后端代码。
