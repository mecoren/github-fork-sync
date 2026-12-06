// 状态机已下沉到 `gfs-state` crate，与 Slint 端共用同一份逻辑。
// 这里保留模块路径，让 egui 端其余代码的 `crate::state::…` 引用保持不变。
pub use gfs_state::{
    AppState, Dialog, DialogKind, Effect, KeyMods, TableMenuState, Toast, ToastKind, page_icon,
    page_label,
};
