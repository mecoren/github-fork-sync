//! Confirmation dialogs (sync and delete-token) drawn in the app's own
//! Nothing-style modal layer.

use nsh_base::dialog as base_dialog;
use nsh_core::prelude::*;

use gfs_state::DialogKind;

use crate::store::Store;
use crate::theme::{self, Palette};
use crate::ui::widgets::{PillVariant, body_text, eyebrow, pill_button, red_dot};

pub fn render(store: Store, palette: Palette) -> impl IntoElement {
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
    let p = palette;
    let close_store = store.clone();
    let cancel_store = store.clone();
    let confirm_store = store.clone();
    let backdrop_store = store.clone();
    let cancel_button = pill_button(
        "取消",
        PillVariant::Secondary,
        store.mobile,
        false,
        false,
        p,
        move || cancel_store.close_dialog(),
    );
    let confirm_button = pill_button(
        confirm,
        if danger {
            PillVariant::Danger
        } else {
            PillVariant::Primary
        },
        store.mobile,
        false,
        false,
        p,
        move || confirm_store.confirm_dialog(),
    );
    let mut meta = view().flex().items_center().gap(px(7.)).child(eyebrow(
        if danger { "DELETE TOKEN" } else { "SYNC FORKS" },
        p,
    ));
    if !danger && p.is_nothing() {
        meta = meta.child(red_dot(p, 5.));
    }
    let mut card = view()
        .relative()
        .w_full()
        .max_w(px(430.))
        .mx(px(16.))
        .p(px(22.))
        .rounded(px(p.shape.panel_radius))
        .bg(p.tile)
        .border(px(1.))
        .border_color(p.rule)
        .flex()
        .flex_col()
        .gap(px(12.))
        .on_press(|| {});
    if p.header_is_labeled() {
        card = card.child(meta);
    }
    let card = card
        .child(
            text(title.clone())
                .font_family(if p.header_is_labeled() {
                    theme::DISPLAY
                } else {
                    theme::SANS
                })
                .font_weight(p.weight(p.typography.dialog_title_weight))
                .text_size(p.font(p.typography.dialog_title_size))
                .text_color(p.ink),
        )
        .child(body_text(body, 12.5, p.muted, p))
        .child(
            view()
                .flex()
                .items_center()
                .justify_end()
                .gap(px(8.))
                .pt(px(4.))
                .child(cancel_button)
                .child(confirm_button),
        );
    base_dialog()
        .label(SharedString::from(title))
        .on_cancel(move || close_store.close_dialog())
        .child(
            overlay()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
                .child(
                    view()
                        .absolute()
                        .inset(px(0.))
                        .bg(p.scrim)
                        .on_press(move || backdrop_store.close_dialog()),
                )
                .child(card),
        )
        .into_element()
}
