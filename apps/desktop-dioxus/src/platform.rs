//! 兼容层：Win32 窗口能力已下沉到 `gfs-platform`，这里只做 re-export，
//! 保持 `crate::platform::*` 的既有调用点不变。

pub use gfs_platform::window::*;
