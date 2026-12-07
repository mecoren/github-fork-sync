//! Compose Multiplatform 桥接核心。
//!
//! 所有状态与业务规则都在 `gfs-state` 中；这里只把 `AppState` 映射为 JSON
//! 快照/命令，供 JNI（桌面 JVM 与 Android）以及未来的 C ABI（iOS）调用。

pub mod api;
pub mod dto;

pub use api::{AppConfig, AppHandle, Command, create_app, create_app_from_json};
pub use dto::*;
