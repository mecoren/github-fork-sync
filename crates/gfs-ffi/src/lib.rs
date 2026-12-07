//! github-fork-sync 的移动端桥接层。
//!
//! 业务逻辑全部位于 `crates/gfs-*`；这里只负责把 [`gfs_state::AppState`]
//! 暴露为 Flutter（FRB）与 React Native（C ABI + JSON）可调用的命令与快照。

// flutter_rust_bridge 的宏内部使用 `cfg(frb_expand)`，稳定版 rustc 会报未知 cfg。
#![allow(unexpected_cfgs)]

mod api;
mod c_abi;
pub mod dto;
mod frb_generated;

pub use api::*;
pub use c_abi::*;
