# 设计文档：架构优化与结构梳理

## 1. 目标结构

```
github-fork-sync/
├── Cargo.toml                  # 虚拟 workspace（members: crates/*, apps/*）
├── Cargo.lock                  # 单一 lockfile（包名变化会重写，属预期）
├── rust-toolchain.toml         # 1.100.0（不变）
├── .cargo/config.toml          # target-dir = "target"（不变）
├── AGENTS.md                   # 新增：结构规范与多端扩展约定
├── README.md                   # 更新：目录结构与命令
├── crates/                     # 后端逻辑（gfs- 前缀）
│   ├── gfs-model/              # 领域模型 + 展示格式化
│   │   └── src/{lib.rs, format.rs}
│   ├── gfs-github/             # GitHub REST 客户端
│   │   └── src/lib.rs
│   ├── gfs-runtime/            # 异步编排 + 事件通道
│   │   └── src/lib.rs
│   ├── gfs-settings/           # 配置持久化 + 文件日志
│   │   └── src/{lib.rs, logger.rs}
│   ├── gfs-vault/              # DPAPI 凭据存储
│   │   └── src/lib.rs
│   ├── gfs-platform/           # Windows 平台能力
│   │   └── src/lib.rs
│   └── gfs-fixture/            # 演示数据（--fixture）
│       └── src/lib.rs
├── apps/                       # 前端 UI 应用
│   └── desktop-gpui/           # GPUI 桌面端（bin: github-fork-sync）
│       ├── Cargo.toml
│       ├── build.rs
│       ├── build-support/windows-runtime.rs
│       ├── resources/{app.ico, theme.json}
│       ├── scripts/{capture-window.ps1, make-icon.ps1}
│       └── src/{lib.rs, main.rs, app.rs, theme.rs, ui/*}
└── prd/
    ├── github-fork-sync-desktop/   # 历史档案（不动）
    └── architecture-refactor/      # 本次需求与设计
```

## 2. 关键技术决策

| 决策 | 选择 | 理由 |
|---|---|---|
| workspace 形态 | 单一根 workspace，`members = ["crates/*", "apps/*"]` + `default-members = ["apps/desktop-gpui"]` | 单一 lockfile、依赖版本统一；`default-members` 让根目录 `cargo run`/`cargo build` 行为与现在一致 |
| resolver | 显式 `resolver = "3"` | 虚拟 workspace 不会从 edition 推导 resolver，必须显式声明（edition 2024 对应 3） |
| 版本与依赖管理 | `[workspace.package]` + `[workspace.dependencies]`，各 crate 用 `version.workspace = true` / `dep.workspace = true` | 与 omnipass 一致，避免 7 个 crate 重复维护版本号 |
| crate 粒度 | 7 个（见下表） | 按「数据模型 / 外部 IO / 编排 / 本地存储 / 平台能力 / 演示数据」职责切分，便于后续多端按需引入 |
| 单文件 crate 的模块组织 | 原 `model.rs` → `gfs-model/src/lib.rs`，原 `format.rs` → `gfs-model/src/format.rs` | 避免 `gfs_model::model::X` 这类重复前缀；后端内部调用改为 `gfs_model::X` |
| `logger` 归属 | 作为 `gfs-settings` 的子模块 `logger` | 它唯一依赖 `settings::log_dir()`，独立成 crate 只会多一层依赖 |
| gpui-kit 声明位置 | 仅在 `apps/desktop-gpui/Cargo.toml` | 前端专属依赖，放进 `workspace.dependencies` 会诱导后端误引 |
| 包名与产物名 | package `github-fork-sync-gpui`、lib `github_fork_sync_gpui`、bin `github-fork-sync` | 目录名对齐 `desktop-gpui`，可执行文件名保持不变（README、脚本、`app_id`、`embed_resource` 均依赖它） |
| app 是否保留 lib | 保留 lib + bin | `main.rs` 保持 5 行薄壳，现有 `#[cfg(test)]` 模块无需改动 |
| windows 依赖 | 放入 `workspace.dependencies`，features 取实际使用的并集（去掉未使用的 `Win32_System_Memory`） | 版本统一；未使用特性属于冗余，编译验证可覆盖 |
| 脚本归属 | `scripts/` 迁入 `apps/desktop-gpui/scripts/` | 两个脚本都只服务于该应用（进程名、图标资源），随应用走 |
| 历史文档 | `prd/github-fork-sync-desktop/` 不改 | 冻结档案，其中旧路径失效属预期 |

## 3. 后端 crate 划分

| crate | 源码来源 | 内部依赖 | 外部依赖 |
|---|---|---|---|
| `gfs-model` | `src/model.rs` → `lib.rs`；`src/format.rs` → `format.rs` | — | `time`、`url` |
| `gfs-github` | `src/github.rs` → `lib.rs` | `gfs-model` | `serde`、`serde_json`、`reqwest`、`time`、`anyhow` |
| `gfs-runtime` | `src/runtime.rs` → `lib.rs` | `gfs-github`、`gfs-model` | `tokio`、`async-channel`、`futures-util`、`anyhow` |
| `gfs-settings` | `src/settings.rs` → `lib.rs`；`src/logger.rs` → `logger.rs` | — | `serde`、`serde_json`、`anyhow`、`time`、`log` |
| `gfs-vault` | `src/vault.rs` → `lib.rs` | `gfs-settings` | `anyhow`、`serde`、`serde_json`、`time`、`windows` |
| `gfs-platform` | `src/platform.rs` → `lib.rs` | — | `windows` |
| `gfs-fixture` | `src/fixture.rs` → `lib.rs` | `gfs-model` | `time` |

依赖方向（无环）：

```
gfs-model ──┬─> gfs-github ──┐
            │                ├─> gfs-runtime ──┐
            └─> gfs-fixture  │                 │
gfs-settings ──> gfs-vault   │                 ├─> apps/desktop-gpui
gfs-platform ───────────────────────────────────┘
```

`apps/desktop-gpui` 直接依赖：`gfs-model`、`gfs-runtime`、`gfs-settings`、`gfs-vault`、`gfs-platform`、`gfs-fixture` + `gpui-kit`、`anyhow`、`time`、`serde_json`、`async-channel`、`log`。
（`gfs-github` 当前不被前端直接命名引用；若编译期提示需要直接命名 `ApiError`，再补为直接依赖。）

## 4. 导入改写映射

后端内部：

| 位置 | 原 | 新 |
|---|---|---|
| `gfs-github/src/lib.rs` | `use crate::model::RepoRow;` | `use gfs_model::RepoRow;` |
| `gfs-fixture/src/lib.rs` | `use crate::model::{RepoRow, RepoStatus};` | `use gfs_model::{RepoRow, RepoStatus};` |
| `gfs-runtime/src/lib.rs` | `use crate::{github::{ApiError, GithubClient}, model::{RepoRow, RepoStatus}};` | `use gfs_github::{ApiError, GithubClient};` + `use gfs_model::{RepoRow, RepoStatus};` |
| `gfs-vault/src/lib.rs` | `crate::settings::config_dir()` | `gfs_settings::config_dir()` |
| `gfs-settings/src/logger.rs` | `crate::settings::log_dir()` | `crate::log_dir()` |

前端（`apps/desktop-gpui/src`）：

| 原 | 新 |
|---|---|
| `crate::format` | `gfs_model::format` |
| `crate::model::{...}` / `crate::model::StatusKind` | `gfs_model::{...}` / `gfs_model::StatusKind` |
| `crate::runtime::{...}` | `gfs_runtime::{...}` |
| `crate::settings::{...}` / `crate::settings::REPO_COLUMN_KEYS` | `gfs_settings::{...}` / `gfs_settings::REPO_COLUMN_KEYS` |
| `crate::vault::{...}` / `crate::vault::TokenEntry` | `gfs_vault::{...}` / `gfs_vault::TokenEntry` |
| `crate::platform::supports_mica()` | `gfs_platform::supports_mica()` |
| `crate::fixture::{rows, statuses, sample_status}` | `gfs_fixture::{rows, statuses, sample_status}` |
| `crate::logger::init()` | `gfs_settings::logger::init()` |
| `crate::app` / `crate::theme` / `crate::ui` | 不变（应用内模块） |
| `github_fork_sync::run()`（`main.rs`） | `github_fork_sync_gpui::run()` |

`apps/desktop-gpui/src/lib.rs` 模块声明收敛为：`pub mod app; pub mod theme; pub mod ui;`（删除全部后端模块声明）。

## 5. 迁移清单

| 目标路径 | 来源 |
|---|---|
| `crates/gfs-model/src/lib.rs` | `src/model.rs` |
| `crates/gfs-model/src/format.rs` | `src/format.rs` |
| `crates/gfs-github/src/lib.rs` | `src/github.rs` |
| `crates/gfs-runtime/src/lib.rs` | `src/runtime.rs` |
| `crates/gfs-settings/src/lib.rs` | `src/settings.rs` |
| `crates/gfs-settings/src/logger.rs` | `src/logger.rs` |
| `crates/gfs-vault/src/lib.rs` | `src/vault.rs` |
| `crates/gfs-platform/src/lib.rs` | `src/platform.rs` |
| `crates/gfs-fixture/src/lib.rs` | `src/fixture.rs` |
| `apps/desktop-gpui/src/{lib.rs,main.rs,app.rs,theme.rs,ui/*}` | `src/...` 同名文件 |
| `apps/desktop-gpui/build.rs` | `build.rs`（根目录删除） |
| `apps/desktop-gpui/build-support/windows-runtime.rs` | `build-support/windows-runtime.rs` |
| `apps/desktop-gpui/resources/{app.ico,theme.json}` | `resources/*` |
| `apps/desktop-gpui/scripts/{capture-window.ps1,make-icon.ps1}` | `scripts/*` |

迁移后相对路径仍然成立，无需改动：

- `build.rs` 的 `#[path = "build-support/windows-runtime.rs"]`、`CARGO_MANIFEST_DIR/resources/app.ico`（manifest 目录随包移动）。
- `theme.rs` 的 `include_str!("../resources/theme.json")`（`src/` 与 `resources/` 仍同级）。
- `make-icon.ps1` 的 `$PSScriptRoot '..\resources\app.ico'`（`scripts/` 与 `resources/` 仍同级）。
- `capture-window.ps1` 默认 `-ProcessName github-fork-sync`（bin 名不变）。
- `build.rs` 的 `embed_resource::compile_for(&rc, ["github-fork-sync"], ...)`（bin 名不变）。

## 6. 根 Cargo.toml 要点

```toml
[workspace]
resolver = "3"
members = ["crates/*", "apps/*"]
default-members = ["apps/desktop-gpui"]

[workspace.package]
version = "0.1.0"
edition = "2024"
rust-version = "1.100"
license = "MIT"

[workspace.dependencies]
gfs-model = { path = "crates/gfs-model" }
# ... 其余 gfs-* path 依赖
anyhow = "1"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
reqwest = { version = "0.13", default-features = false, features = ["native-tls", "system-proxy", "stream", "json", "query"] }
tokio = { version = "1", features = ["rt-multi-thread", "sync", "time"] }
futures-util = "0.3"
async-channel = "2"
time = { version = "0.3", features = ["formatting", "parsing", "local-offset", "macros"] }
url = "2"
log = { version = "0.4", features = ["std"] }
windows = { version = "0.62", features = ["Win32_Foundation", "Win32_Security_Cryptography", "Win32_System_SystemInformation"] }

# profile.release / profile.quick / profile.dev / profile.dev.package."*" 原样保留
[profile.dev.package.github-fork-sync-gpui]   # 原 github-fork-sync
opt-level = 2
```

## 7. 实现步骤

1. **基线验证**：`cargo check --all-targets` + `cargo test`，确认现状可编译并预热依赖缓存。
2. **建立骨架**：根 `Cargo.toml` 改为虚拟 workspace；创建 7 个 `crates/gfs-*/Cargo.toml` 与 `apps/desktop-gpui/Cargo.toml`。
3. **迁移与改写**：按迁移清单移动文件（保留 Git 历史），改写导入路径，收敛 app 的 `lib.rs` 模块声明。
4. **文档更新**：新增 `AGENTS.md`（结构规范 + 多端扩展约定），更新 `README.md` 目录结构与命令。
5. **验证**：fmt / clippy / test / build / `cargo tree` 依赖检查 / `--fixture` 联动冒烟 / 根目录 gpui 残留检查。

## 8. 验证方案

| 项 | 命令 | 期望 |
|---|---|---|
| 格式 | `cargo fmt --check` | 无差异 |
| 静态检查 | `cargo clippy --workspace --all-targets` | 无 error（现状无 warning 基线则保持） |
| 单测 | `cargo test --workspace` | 全部通过（后端测试随各 `gfs-*`，界面测试随 app） |
| 构建 | `cargo build --release`（必要时 `--profile quick`） | 产出 `target/release/github-fork-sync.exe` |
| 依赖关系 | `cargo tree -p github-fork-sync-gpui`、`cargo tree -p gfs-runtime` | app 仅依赖 `gfs-*` 与 gpui-kit；后端无环、无 app→app |
| 前后端联动 | `cargo run -p github-fork-sync-gpui -- --fixture` | 窗口启动、渲染 500 行示例数据 |
| gpui 残留 | 在根目录（排除 `prd/`）检索 `gpui` | 仅 `apps/desktop-gpui` 命中 |

截图等验证产物只放本地（`.gitignore` 已忽略 `/.screenshots/`），不入库。

## 9. 边界条件与风险

| 风险 | 影响 | 应对 |
|---|---|---|
| 虚拟 workspace 下 `cargo run` 需要 `-p` | 破坏现有使用习惯 | 设置 `default-members = ["apps/desktop-gpui"]` |
| 忘记显式 `resolver` | 依赖解析差异与警告 | 根 `Cargo.toml` 写 `resolver = "3"` |
| `[profile.dev.package.*]` 包名未同步 | dev 优化失效（仅性能，不报错） | 改为 `github-fork-sync-gpui`，构建后确认 |
| `Cargo.lock` 被重写 | 包名变化导致 diff 较大 | 属预期，重构后重新生成 |
| app 需要直接命名 `ApiError` | 缺直接依赖导致编译失败 | 编译期发现后补 `gfs-github` 直接依赖 |
| 历史 `prd/github-fork-sync-desktop/` 内路径失效 | 文档与代码不一致 | 视为冻结档案，不回改 |
| 未来移动端复用 | `gfs-vault` / `gfs-platform` 依赖 `windows`，非 Windows 平台无法编译 | 本次不做跨平台抽象；记入 `AGENTS.md` 待办，新增端时再按 target 门控 |
| 单测迁移遗漏 | 测试静默丢失 | `cargo test --workspace` 前后对比用例数量 |
