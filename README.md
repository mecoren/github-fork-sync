# GitHub Fork Sync

把个人 Fork 的默认分支批量同步到上游最新提交的 Windows 桌面工具，使用 Rust + GPUI 开发，产物为单个便携 exe。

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

## 开发启动

```powershell
cargo run
```

首次编译需要拉取并构建 GPUI 依赖，耗时较长；后续增量编译很快。`Cargo.toml` 的 dev profile 已对依赖开启 `opt-level = 2`，兼顾调试与运行性能。

常用开发命令：

```powershell
cargo fmt --check          # 格式检查
cargo clippy --all-targets # 静态检查
cargo test                 # 单元测试
```

调试时可用 `--theme dark|light` 临时覆盖主题。

## 生产编译

```powershell
cargo build --release
```

产物：`target/release/github-fork-sync.exe`，可直接拷走运行，无需安装。

release 配置说明：

- `lto = "fat"`、`codegen-units = 1`、`strip = true`、`panic = "abort"`：体积最小、运行最快。
- `build.rs` 将 VC++ 运行时静态链接进 exe，并嵌入 `resources/app.ico` 与版本信息。
- 主题令牌 `resources/theme.json` 通过 `include_str!` 编译进二进制。

需要快速验证发布行为、但不想等完整 LTO 时，可用：

```powershell
cargo build --profile quick
```

产物位于 `target/quick/github-fork-sync.exe`，体积更大、未 strip，但编译明显更快。

## 数据位置

- 设置：`%APPDATA%\github-fork-sync\settings.json`
- 日志：`%LOCALAPPDATA%\github-fork-sync\logs`
- Token：DPAPI 加密后保存为同目录下的 `tokens.dat`

## 目录结构

```
src/            应用源码（app、runtime、github、vault、ui 等）
resources/      图标与主题令牌
build-support/  Windows 构建辅助（静态 VC 运行时）
prd/            需求、设计与网页版参考实现
scripts/        辅助脚本（图标生成、窗口截图）
```
