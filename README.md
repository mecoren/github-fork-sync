# GitHub Fork Sync

把个人 Fork 的默认分支批量同步到上游最新提交的 Windows 桌面工具。

仓库内有两个功能、视觉与交互完全对等的桌面端，共用 `crates/` 下的后端逻辑与 `gfs-session` 状态机：

| 应用 | UI 框架 | 目录 | 包名 | 产物 |
|---|---|---|---|---|
| GitHub Fork Sync 桌面端 | Rust + GPUI（GPUI Kit 0.11） | `apps/desktop-gpui` | `github-fork-sync-gpui` | `target/release/github-fork-sync.exe` |
| GitHub Fork Sync（Tauri） | Rust + Tauri 2 + React 19 / TypeScript（WebView2） | `apps/desktop-tauri` | `github-fork-sync-tauri` | `target/release/github-fork-sync-tauri.exe` |

## 为什么做这个

原有的单文件网页版（[`prd/github-fork-sync-desktop/reference/github-fork-sync.html`](prd/github-fork-sync-desktop/reference/github-fork-sync.html)）能完成同步，但需要手动打开网页、Token 明文存在浏览器 `localStorage`，列表规模变大后表格性能和交互也不理想。

因此将功能迁移为原生桌面应用，目标：

- 功能与网页版等价：多 Token、加载仓库、搜索筛选、状态检查、批量同步、结果反馈。
- 视觉与交互复刻 Argus：标题栏、侧边导航、指标带、虚拟表格、详情栏、状态栏、亮暗主题。
- Token 通过 Windows DPAPI 加密保存，不再落在浏览器存储里。
- 性能：500 行仓库列表滚动流畅，状态批量更新不触发整表重绘。
- Tauri 端与 GPUI 端共用后端与状态机，行为与视觉保持一致。

## 环境要求

- Windows 10/11 x64
- Rust 1.100.0（仓库内 `rust-toolchain.toml` 已锁定，rustup 会自动安装）
- MSVC 工具链（Visual Studio Build Tools，含 C++ 生成工具与 Windows SDK）
- GPUI 端：无额外运行时（不依赖 WebView2 / VC++ 运行库）
- Tauri 端：Node.js ≥ 20.19 + pnpm（本仓库使用 pnpm 11），以及 **WebView2 Runtime**（Windows 11 自带；Windows 10 需安装 Evergreen Runtime）

## 启动（GPUI 桌面端）

```powershell
# 1. 仓库根目录直接启动（default-members 已指向 desktop-gpui）
cargo run

# 2. 进入 GPUI 应用目录启动
cd apps/desktop-gpui
cargo run

# 3. 从根目录显式指定包
cargo run -p github-fork-sync-gpui
```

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

启动参数（两个端一致，可选）：

```powershell
cargo run -- --theme dark        # 临时覆盖主题：dark | light
cargo run -- --fixture           # 演示模式：无需 Token，加载 500 行示例仓库
cargo run -- --opaque-window     # 关闭 Mica 背景，使用不透明窗口
cargo run -- --page tokens       # 启动页：repos（默认）| tokens | settings
cargo run --profile quick -p github-fork-sync-tauri -- --fixture
```

## 编译与检查

```powershell
cargo fmt --check                      # 格式检查
cargo clippy --workspace --all-targets # 静态检查
cargo test --workspace                 # 单元测试（后端 crates + 两个桌面端）
cargo build                            # 开发构建（默认只构建 desktop-gpui）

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
- 两个端各自把 VC++ 运行时静态链接进 exe，并嵌入应用图标与版本信息。
- 主题令牌 `apps/desktop-gpui/resources/theme.json` 是两端共同的色板来源；Tauri 端把它固化为 CSS 变量。
- Tauri 端必须在前端构建之后再执行 `cargo build --release --features custom-protocol`；否则嵌入的是空的 `dist`。
  `pnpm tauri build` 会自动启用该 feature。

需要快速验证发布行为、但不想等完整 LTO 时，可用：

```powershell
cargo build --profile quick
cargo build --profile quick -p github-fork-sync-tauri --features custom-protocol
```

产物位于 `target/quick/github-fork-sync.exe` 与 `target/quick/github-fork-sync-tauri.exe`。

## 数据位置（两个端共用）

- 设置：`%APPDATA%\github-fork-sync\settings.json`
- 日志：`%LOCALAPPDATA%\github-fork-sync\logs`
- Token：DPAPI 加密后保存为同目录下的 `tokens.dat`

两个端可互换使用同一份设置与 Token；同时运行时以最后写入为准。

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
prd/            需求、设计与网页版参考实现
```

结构约定见 [`AGENTS.md`](AGENTS.md)：后端逻辑一律放 `crates/`（`gfs-` 前缀），前端应用一律放 `apps/<app-name>/`；跨端功能逻辑必须下沉到 `crates/`，不得在应用内重复实现。

## 与 GPUI 基准的已知差异（Tauri 端）

- Windows 11 贴靠布局（悬停最大化按钮时的布局浮出）：GPUI 使用原生 `WM_NCHITTEST` 命中，Tauri 自绘标题栏无法复现；拖动、双击最大化与 Aero Snap 保留。
- 文本抗锯齿由不同渲染器完成（两者均使用 DirectWrite 与同一字体），字形细节可能有肉眼可见的轻微差异。
- Tauri 端依赖系统 WebView2，内存与冷启动受 WebView2 多进程架构影响；设计文档附录记录了实测数据。
- 设置页「关于」副标题为 Tauri 文案（`Rust + Tauri · WebView2 桌面应用`）。
