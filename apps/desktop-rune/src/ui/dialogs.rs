//! 同步确认 / 删除 Token 确认对话框：440px、26pt 连续圆角、24px 内边距、无入场动画。

use rune::{El, col, el, row, text};

use crate::{app::ForkSyncApp, icons, theme, theme::TextStyles, ui::widgets};

pub fn render(app: &ForkSyncApp, styles: &TextStyles) -> Option<El> {
    let dialog = app.state.dialog.as_ref()?;
    let p = styles.state.palette;
    let (title, body, confirm, danger) = match &dialog.kind {
        gfs_state::DialogKind::SyncConfirm => (
            "同步选中的 Fork".to_owned(),
            format!(
                "确定同步 {} 个 Fork？\n\n将把它们的默认分支更新到上游最新；如果 Fork 有本地改动，可能产生合并提交或冲突。",
                dialog.count
            ),
            "开始同步".to_owned(),
            false,
        ),
        gfs_state::DialogKind::DeleteToken { name, .. } => (
            "删除 Token".to_owned(),
            format!("确定删除「{name}」？此操作无法撤销。"),
            "删除".to_owned(),
            true,
        ),
    };
    let confirm_face = widgets::button(
        "dialog-confirm",
        &p,
        if danger {
            widgets::Tone::Danger
        } else {
            widgets::Tone::Accent
        },
        true,
    )
    .on_press(|app: &mut ForkSyncApp| app.state.confirm_dialog())
    .child(text(confirm).font(styles.semibold(13.)).color(if danger {
        p.on_danger
    } else {
        p.on_accent
    }));
    let cancel_face = widgets::button("dialog-cancel", &p, widgets::Tone::Plain, true)
        .on_press(|app: &mut ForkSyncApp| app.state.close_dialog())
        .child(text("取消").font(styles.medium(13.)).color(p.ink));

    Some(
        el().key("dialog-layer")
            .pin(Some(0.), Some(0.), Some(0.), Some(0.))
            .items_center()
            .justify_center()
            .fill(p.scrim)
            .on_press(|_app: &mut ForkSyncApp| {})
            .child(
                col()
                    .key("dialog")
                    .w(440.)
                    .padding(24.)
                    .gap(16.)
                    .radius(theme::CARD_RADIUS)
                    .continuous_corners()
                    .border_gradient(0.75, p.rim_top, p.rim_bottom)
                    .fill(p.surface)
                    .shadow(18., 64., p.shadow_strong)
                    .child(
                        row()
                            .center_y()
                            .gap(12.)
                            .child(widgets::icon_well(
                                &p,
                                if danger {
                                    &icons::TRIANGLE_ALERT
                                } else {
                                    &icons::GIT_FORK
                                },
                                44.,
                                theme::TILE_RADIUS,
                                20.,
                                if danger { p.ember } else { p.ink },
                            ))
                            .child(text(title).font(styles.semibold(17.)).color(p.ink)),
                    )
                    .child(
                        text(body)
                            .font(styles.plain(13.5).lh(styles.state.font(13.5) * 1.55))
                            .color(p.muted)
                            .wrap(),
                    )
                    .child(
                        row()
                            .justify_end()
                            .gap(8.)
                            .child(cancel_face)
                            .child(confirm_face),
                    ),
            ),
    )
}
