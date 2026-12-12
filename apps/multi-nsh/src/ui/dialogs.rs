//! The confirmation dialogs: sync and delete-token, as miuix dialogs.

use nsh_core::prelude::*;
use nsh_miuix::*;

use gfs_state::DialogKind;

use crate::store::Store;
use crate::theme::Palette;

pub fn render(store: Store, _palette: Palette) -> impl IntoElement {
    let Some((title, body, confirm, danger)) = ({
        let state = store.state.borrow();
        state.dialog.as_ref().map(|dialog| match &dialog.kind {
            DialogKind::SyncConfirm => (
                "同步选中的 Fork".to_owned(),
                format!(
                    "确定同步 {} 个 Fork？将把它们的默认分支更新到上游最新；如果 Fork 有本地改动，可能产生合并提交或冲突。",
                    dialog.count
                ),
                "开始同步".to_owned(),
                false,
            ),
            DialogKind::DeleteToken { name, .. } => (
                "删除 Token".to_owned(),
                format!("确定删除「{name}」？此操作无法撤销。"),
                "删除".to_owned(),
                true,
            ),
        })
    }) else {
        return view().into_element();
    };
    let cancel_store = store.clone();
    let cancel_again = store.clone();
    let confirm_store = store.clone();
    dialog()
        .open(true)
        .title(title)
        .summary(body)
        .cancel_text("取消")
        .confirm_text(confirm)
        .destructive(danger)
        .on_cancel(move || cancel_store.close_dialog())
        .on_confirm(move || confirm_store.confirm_dialog())
        .on_open_change(move |open: &bool| {
            if !open {
                cancel_again.close_dialog();
            }
        })
        .into_element()
}
