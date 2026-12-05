# 需求文档：架构优化与结构梳理

## 1. 需求理解

把当前「单个 crate 内混装后端逻辑与 GPUI 界面」的 github-fork-sync，重构为与 omnipass 一致的「`crates/` 后端 + `apps/` 前端」单仓多端结构：后端逻辑全部拆成以 `gfs-` 为前缀的独立 crate，GPUI 桌面端整体迁入 `apps/desktop-gpui`，并把该结构规范写入 `AGENTS.md` 以约束后续多桌面端/移动端开发。

## 2. 现状问题

| 问题 | 证据 |
|---|---|
| 后端与界面耦合在同一 crate | `src/lib.rs` 同时声明 `github`/`model`/`runtime`/`settings`/`vault`/`platform`/`logger`/`fixture` 与 `app`/`theme`/`ui` |
| 后端无法被其他端复用 | 只有一个 package（`github-fork-sync`），后端模块只能整包引入 |
| gpui 依赖与资源散落在根目录 | 根 `Cargo.toml` 直接依赖 `gpui-kit`；`build.rs`、`build-support/`、`resources/`、`scripts/` 均在根目录 |
| 缺少结构规范 | 无 `AGENTS.md`，后续新增端没有约定可循 |

## 3. 目标

1. **后端模块化**：所有后端逻辑代码统一放入 `crates/`，拆为 7 个 `gfs-` 前缀 crate，职责单一、可独立复用。
2. **前端独立**：前端 UI 应用统一放入 `apps/`，每个应用一个独立子目录。
3. **gpui 完整迁移**：所有 gpui 相关代码、依赖、构建配置、资源与脚本完整迁入 `apps/desktop-gpui`，路径引用与依赖配置同步更新。
4. **可验证**：编译通过、模块依赖关系正确、前后端联动正常。
5. **规范沉淀**：结构规范写入 `AGENTS.md`，指导后续多桌面端/移动端开发。

## 4. 非目标

- 不改变任何业务功能、界面行为与交互。
- 不新增功能、不重构内部算法、不调整代码风格（除必要的导入路径）。
- 不升级依赖版本（`gpui-kit` 保持 `=0.11.0`）。
- 不修改历史档案 `prd/github-fork-sync-desktop/`。
- 不做跨平台适配（当前仅 Windows），不提前为移动端抽象接口。
- 不主动提交 Git。

## 5. 约束

| 约束 | 说明 |
|---|---|
| 产物名不变 | 可执行文件仍为 `github-fork-sync.exe`；`app_id`、`embed_resource` 目标名保持一致 |
| 运行时行为不变 | 设置/日志/Token 路径（`%APPDATA%`、`%LOCALAPPDATA%`）、CLI 参数（`--theme`/`--fixture`/`--opaque-window`）不变 |
| 工具链不变 | `rust-toolchain.toml` 锁定 1.100.0；`.cargo/config.toml` 的 `target-dir = "target"` 不变；单一 `Cargo.lock` |
| 根目录命令可用 | 根目录 `cargo run` / `cargo build` / `cargo test` 行为保持可用 |
| 命名规范 | 标识符、文件名、目录名全英文；复杂代码中文注释 |

## 6. 验收标准

1. `cargo fmt --check`、`cargo clippy --workspace --all-targets`、`cargo test --workspace` 全部通过。
2. `cargo build --release`（或 `--profile quick`）成功产出 `github-fork-sync.exe`。
3. `cargo tree` 证明：`apps/desktop-gpui` 只依赖 `gfs-*` 与 `gpui-kit`；`crates/` 之间无循环依赖；不存在 app → app 依赖。
4. 根目录除历史 `prd/` 档案外，不再出现 gpui 相关代码、依赖、构建脚本与资源。
5. `cargo run -p github-fork-sync-gpui -- --fixture` 能启动窗口并渲染 500 行示例数据（前后端联动冒烟）。
6. `AGENTS.md` 与 `README.md` 已按新结构更新。
