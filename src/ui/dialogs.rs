use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::*;

use crate::{
    app::ForkSyncApp,
    theme::{self, Palette},
    ui::widgets,
};

pub struct Dialog {
    pub kind: DialogKind,
    pub count: usize,
}

pub enum DialogKind {
    SyncConfirm,
    DeleteToken { id: String, name: String },
}

pub fn render(
    app: &ForkSyncApp,
    _window: &mut Window,
    cx: &mut Context<ForkSyncApp>,
) -> Option<AnyElement> {
    let dialog = app.dialog.as_ref()?;
    let palette = Palette::current(cx);
    let (title, body, confirm_label, danger) = match &dialog.kind {
        DialogKind::SyncConfirm => (
            "同步选中的 Fork".to_owned(),
            format!(
                "确定同步 {} 个 Fork？\n\n将把它们的默认分支更新到上游最新；如果 Fork 有本地改动，可能产生合并提交或冲突。",
                dialog.count
            ),
            "开始同步",
            false,
        ),
        DialogKind::DeleteToken { name, .. } => (
            "删除 Token".to_owned(),
            format!("确定删除「{name}」？此操作无法撤销。"),
            "删除",
            true,
        ),
    };
    Some(
        div()
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .bg(gpui_kit::gpui::black().opacity(0.28))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(
                div()
                    .w(px(440.))
                    .rounded(px(8.))
                    .border_1()
                    .border_color(palette.stroke)
                    .bg(palette.flyout)
                    .p(px(20.))
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                Icon::new(if danger {
                                    IconName::TriangleAlert
                                } else {
                                    IconName::GitFork
                                })
                                .size_5()
                                .text_color(if danger {
                                    palette.danger
                                } else {
                                    palette.accent
                                }),
                            )
                            .child(
                                div()
                                    .text_size(theme::font(15.))
                                    .font_weight(theme::LABEL_WEIGHT)
                                    .child(title),
                            ),
                    )
                    .child(
                        div()
                            .text_size(theme::font(12.5))
                            .line_height(relative(1.6))
                            .text_color(palette.muted)
                            .child(body),
                    )
                    .child(
                        div()
                            .flex()
                            .justify_end()
                            .gap_2()
                            .child(
                                widgets::button("dialog-cancel", &palette, widgets::Tone::Plain)
                                    .child("取消")
                                    .on_click(cx.listener(|this, _, _, cx| this.close_dialog(cx))),
                            )
                            .child(
                                widgets::button(
                                    "dialog-confirm",
                                    &palette,
                                    if danger {
                                        widgets::Tone::Danger
                                    } else {
                                        widgets::Tone::Accent
                                    },
                                )
                                .child(confirm_label)
                                .on_click(cx.listener(|this, _, _, cx| this.confirm_dialog(cx))),
                            ),
                    ),
            )
            .into_any_element(),
    )
}
