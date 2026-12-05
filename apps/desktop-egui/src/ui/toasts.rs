use egui::{Id, Rect, Ui, Vec2};

use crate::{
    app::ForkSyncEguiApp,
    icon_name::Icon,
    state::ToastKind,
    theme::{self},
    ui::paint,
};

pub fn render(app: &mut ForkSyncEguiApp, ui: &mut Ui, viewport: Rect) {
    let Some(toast) = app.state.toast.as_ref() else {
        return;
    };
    let palette = app.theme.palette;
    let (icon, color) = match toast.kind {
        ToastKind::Info => (Icon::Info, palette.accent),
        ToastKind::Success => (Icon::CircleCheck, palette.success),
        ToastKind::Error => (Icon::CircleX, palette.danger),
    };
    let width = 360.;
    let text_width = width - 24. - 14. - 8.;
    let font = theme::sans_font(app.scale() * 12.);
    let text_size = paint::measure_block(ui.painter(), &toast.text, font.clone(), text_width, 1.45);
    let height = (text_size.y.max(14.) + 24.).max(38.);
    let rect = Rect::from_min_size(
        egui::pos2(
            viewport.right() - 20. - width,
            viewport.bottom() - 42. - height,
        ),
        Vec2::new(width, height),
    );
    egui::Area::new(Id::new("toast-layer"))
        .order(egui::Order::Foreground)
        .fixed_pos(viewport.min)
        .show(ui.ctx(), |ui| {
            ui.set_min_size(viewport.size());
            paint::shadow(
                ui.painter(),
                rect,
                8.,
                Vec2::new(0., 12.),
                24.,
                -4.,
                crate::theme::Color::rgb(0., 0., 0.).with_alpha(0.18),
            );
            paint::fill(ui.painter(), rect, palette.tip, 8.);
            paint::border(ui.painter(), rect, palette.stroke, 8., 1.);
            let icon_rect = Rect::from_min_size(
                egui::pos2(rect.left() + 12., rect.top() + 12.),
                Vec2::splat(14.),
            );
            app.icons.draw(
                ui.ctx(),
                ui.painter(),
                icon,
                icon_rect,
                color,
                app.motion.pose("toast-icon", icon),
            );
            paint::text_block(
                ui.painter(),
                Rect::from_min_size(
                    egui::pos2(icon_rect.right() + 8., rect.top() + 12.),
                    Vec2::new(text_width, text_size.y),
                ),
                &toast.text,
                font,
                palette.ink,
                1.45,
            );
        });
}
