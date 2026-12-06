# github_fork_sync

GitHub Fork Sync 的 Flutter 多端应用（Windows / Android / iOS）。

- 启动、构建、产物、数据路径与验证脚本见仓库根 [README](../../README.md)。
- 桌面端以 `apps/desktop-gpui` 为功能与视觉基准；移动端按窗口宽度分档。
- Rust 逻辑位于 `crates/gfs-*`，通过 `crates/gfs-ffi`（flutter_rust_bridge）接入。
