//! github-fork-sync 跨端共享的皮肤框架：令牌、内置皮肤注册表与点阵数据。
//!
//! 本 crate 不依赖任何 UI 框架；各端把 [`ResolvedSkin`] 的颜色转换为自身类型，
//! 并按 `shape` / `motif` / `typography` 令牌在原生组件中绘制。

pub mod color;
pub mod dot;
pub mod skins;
pub mod tokens;

pub use color::{ColorScheme, Rgba};
pub use skins::{default_skin, find, options, resolve, skins};
pub use tokens::*;
