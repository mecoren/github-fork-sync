use egui::{Id, Rect, Sense, Ui, Vec2};

use crate::{
    app::ForkSyncEguiApp,
    icon_name::Icon,
    state::DialogKind,
    theme::{self, Color},
    ui::{paint, widgets},
};

pub fn render(app: &mut ForkSyncEguiApp, ui: &mut Ui, viewport: Rect) {
    let Some(dialog) = app.state.dialog.as_ref() else {
        return;
    };
    let palette = app.theme.palette;
    let (title, body, confirm_label, danger, icon) = match &dialog.kind {
        DialogKind::SyncConfirm => (
            "同步选中的 Fork".to_owned(),
            format!(
                "确定同步 {} 个 Fork？\n\n将把它们的默认分支更新到上游最新；如果 Fork 有本地改动，可能产生合并提交或冲突。",
                dialog.count
            ),
            "开始同步",
            false,
            Icon::GitFork,
        ),
        DialogKind::DeleteToken { name, .. } => (
            "删除 Token".to_owned(),
            format!("确定删除「{name}」？此操作无法撤销。"),
            "删除",
            true,
            Icon::TriangleAlert,
        ),
    };
    let width = 440.;
    let body_font = theme::sans_font(app.scale() * 12.5);
    let body_width = width - 40.;
    let body_size = paint::measure_block(ui.painter(), &body, body_font.clone(), body_width, 1.6);
    let height = 20. + 20. + 16. + body_size.y + 16. + 32. + 20.;
    let rect = Rect::from_center_size(viewport.center(), Vec2::new(width, height));
    egui::Area::new(Id::new("dialog-layer"))
        .order(egui::Order::Foreground)
        .fixed_pos(viewport.min)
        .show(ui.ctx(), |ui| {
            ui.set_min_size(viewport.size());
            let backdrop = ui.interact(viewport, Id::new("dialog-backdrop"), Sense::click());
            let _ = backdrop;
            paint::fill(
                ui.painter(),
                viewport,
                Color::rgb(0., 0., 0.).with_alpha(0.28),
                0.,
            );
            ui.interact(rect, Id::new("dialog-block"), Sense::click());
            paint::fill(ui.painter(), rect, palette.flyout, 8.);
            paint::border(ui.painter(), rect, palette.stroke, 8., 1.);
            let mut y = rect.top() + 20.;
            let icon_rect = Rect::from_min_size(egui::pos2(rect.left() + 20., y), Vec2::splat(20.));
            app.icons.draw(
                ui.ctx(),
                ui.painter(),
                icon,
                icon_rect,
                if danger {
                    palette.danger
                } else {
                    palette.accent
                },
                app.motion.pose("dialog-icon", icon),
            );
            paint::text_left(
                ui.painter(),
                Rect::from_min_size(
                    egui::pos2(icon_rect.right() + 8., y),
                    Vec2::new(width - 48., 20.),
                ),
                &title,
                theme::sans_font(app.scale() * 15.),
                palette.ink,
                1.4,
            );
            y += 20. + 16.;
            paint::text_block(
                ui.painter(),
                Rect::from_min_size(
                    egui::pos2(rect.left() + 20., y),
                    Vec2::new(body_width, body_size.y),
                ),
                &body,
                body_font,
                palette.muted,
                1.6,
            );
            y += body_size.y + 16.;
            let cancel_width = widgets::button_width(ui, "取消", app.scale() * 13., None);
            let confirm_width = widgets::button_width(ui, confirm_label, app.scale() * 13., None);
            let confirm_rect = Rect::from_min_size(
                egui::pos2(rect.right() - 20. - confirm_width, y),
                Vec2::new(confirm_width, 32.),
            );
            let cancel_rect = Rect::from_min_size(
                egui::pos2(confirm_rect.left() - 8. - cancel_width, y),
                Vec2::new(cancel_width, 32.),
            );
            let cancel = widgets::button(
                ui,
                Id::new("dialog-cancel"),
                cancel_rect,
                &palette,
                app.scale(),
                widgets::Tone::Plain,
                None,
                "取消",
                false,
                false,
                false,
                &mut app.icons,
                &mut app.motion,
            );
            if cancel.clicked() {
                app.state.close_dialog();
            }
            let confirm = widgets::button(
                ui,
                Id::new("dialog-confirm"),
                confirm_rect,
                &palette,
                app.scale(),
                if danger {
                    widgets::Tone::Danger
                } else {
                    widgets::Tone::Accent
                },
                None,
                confirm_label,
                false,
                false,
                false,
                &mut app.icons,
                &mut app.motion,
            );
            if confirm.clicked() {
                app.state.confirm_dialog();
            }
        });
}
