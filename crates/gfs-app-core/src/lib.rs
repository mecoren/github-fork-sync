//! UI 无关的应用状态与表格数据层。
//!
//! 该 crate 从 GPUI 基准实现抽象而来，供各桌面端复用：
//! 领域数据、命令、异步事件应用、筛选/排序/列布局都在这里，
//! 各 UI 只负责渲染与把输入翻译成命令。

pub mod icon_name;
pub mod layout;
pub mod state;
pub mod state_table;
