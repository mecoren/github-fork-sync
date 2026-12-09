//! The confirmation dialogs: sync and delete-token.

use nsh_core::prelude::*;

use gfs_state::DialogKind;

use crate::icons;
use crate::store::Store;
use crate::theme::Palette;
use crate::ui::widgets;

pub fn render(store: Store, palette: Palette) -> View {
    let Some((title, body, confirm, danger)) = ({
        let state = store.state.borrow();
        state.dialog.as_ref().map(|dialog| match &dialog.kind {
            DialogKind::SyncConfirm => (
                "同步选中的 Fork".to_owned(),
                format!(
                    "确定同步 {} 个 Fork？\n\n将把它们的默认分支更新到上游最新；如果 Fork 有本地改动，可能产生合并提交或冲突。",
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
        return view();
    };
    let cancel_store = store.clone();
    let confirm_store = store.clone();
    view()
        .absolute()
        .inset(px(0.))
        .flex()
        .items_center()
        .justify_center()
        .child(
            view()
                .absolute()
                .inset(px(0.))
                .bg(Hsla::from(nsh_core::color::rgba(0x00000047)))
                .on_press(move |_: &PressEvent| {}),
        )
        .child(
            view()
                .w(px(440.))
                .rounded(px(8.))
                .border_1()
                .border_color(palette.stroke)
                .bg(Hsla {
                    a: 1.,
                    ..palette.flyout
                })
                .p(px(20.))
                .flex()
                .flex_col()
                .gap(px(16.))
                .child(
                    view()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .child(icons::icon(
                            if danger {
                                icons::triangle_alert()
                            } else {
                                icons::git_fork()
                            },
                            20.,
                            if danger {
                                palette.danger
                            } else {
                                palette.accent
                            },
                        ))
                        .child(
                            text(title)
                                .text_size(palette.font(15.))
                                .font_weight(FontWeight::NORMAL),
                        ),
                )
                .child(
                    text(body)
                        .text_size(palette.font(12.5))
                        .line_height(px(palette.font(12.5).0 * 1.6))
                        .text_color(palette.muted),
                )
                .child(
                    view()
                        .flex()
                        .justify_end()
                        .gap(px(8.))
                        .child(
                            widgets::button(&palette, widgets::Tone::Plain)
                                .child("取消")
                                .on_press(move |_: &PressEvent| cancel_store.close_dialog()),
                        )
                        .child(
                            widgets::button(
                                &palette,
                                if danger {
                                    widgets::Tone::Danger
                                } else {
                                    widgets::Tone::Accent
                                },
                            )
                            .child(confirm)
                            .on_press(move |_: &PressEvent| confirm_store.confirm_dialog()),
                        ),
                ),
        )
}
