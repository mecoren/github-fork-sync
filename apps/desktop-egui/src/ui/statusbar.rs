use egui::{Rect, Ui, Vec2};

use gfs_runtime::Phase;

use crate::{
    app::ForkSyncEguiApp,
    theme::{self},
    ui::{paint, widgets},
};

pub fn render(app: &mut ForkSyncEguiApp, ui: &mut Ui, rect: Rect) {
    let palette = app.theme.palette;
    let font = theme::sans_font(app.scale() * 12.);
    let mut x = rect.left() + 16.;
    let center_y = rect.center().y + 1.;
    paint::dot(
        ui.painter(),
        egui::pos2(x + 3., center_y),
        6.,
        if app.state.active_token_name().is_some() {
            palette.success
        } else {
            palette.faint
        },
    );
    x += 6. + 12.;
    let token = app
        .state
        .active_token_name()
        .unwrap_or("未选择 Token")
        .to_owned();
    let token_width = paint::measure_width(ui.painter(), &token, font.clone(), 1.4);
    paint::text_left(
        ui.painter(),
        Rect::from_min_max(
            egui::pos2(x, rect.top()),
            egui::pos2(x + token_width, rect.bottom()),
        ),
        &token,
        font.clone(),
        palette.faint,
        1.4,
    );
    x += token_width + 12.;
    let counts = format!(
        "{} 个仓库 / {} 个 Fork",
        app.state.repos.len(),
        app.state.repos.iter().filter(|row| row.fork).count()
    );
    paint::text_left(
        ui.painter(),
        Rect::from_min_max(
            egui::pos2(x, rect.top()),
            egui::pos2(rect.right() - 16., rect.bottom()),
        ),
        &counts,
        font.clone(),
        palette.faint,
        1.4,
    );

    let selected = format!(
        "已选 {} · {} 并发",
        app.state.sync_selected.len(),
        app.state.settings.value.concurrency
    );
    let selected_width = paint::measure_width(ui.painter(), &selected, font.clone(), 1.4);
    let selected_left = rect.right() - 16. - selected_width;
    paint::text_left(
        ui.painter(),
        Rect::from_min_max(
            egui::pos2(selected_left, rect.top()),
            egui::pos2(rect.right() - 16., rect.bottom()),
        ),
        &selected,
        font.clone(),
        palette.faint,
        1.4,
    );

    if let Some((phase, done, total)) = app.state.progress {
        let label = match phase {
            Phase::Check => format!("检查 {done}/{total} 检查中"),
            Phase::Sync => format!("同步 {done}/{total} 同步中"),
        };
        let label_width = paint::measure_width(ui.painter(), &label, font.clone(), 1.4);
        let bar_width = 120.;
        let block_width = 12. + 8. + label_width + 8. + bar_width;
        let left = selected_left - 12. - block_width;
        let spinner_center = egui::pos2(left + 6., center_y);
        widgets::spinner(ui, spinner_center, 12., palette.accent);
        paint::text_left(
            ui.painter(),
            Rect::from_min_max(
                egui::pos2(left + 20., rect.top()),
                egui::pos2(left + 20. + label_width, rect.bottom()),
            ),
            &label,
            font,
            palette.faint,
            1.4,
        );
        let bar = Rect::from_min_size(
            egui::pos2(left + 20. + label_width + 8., center_y - 1.5),
            Vec2::new(bar_width, 3.),
        );
        paint::fill(ui.painter(), bar, palette.stroke, 1.5);
        let share = if total == 0 {
            0.
        } else {
            done as f32 / total as f32
        };
        paint::fill(
            ui.painter(),
            Rect::from_min_size(bar.min, Vec2::new(bar.width() * share, bar.height())),
            palette.accent,
            1.5,
        );
    }
}
