use egui::{Rect, Ui, Vec2};

use crate::{
    app::ForkSyncEguiApp,
    theme::{self, Color},
    ui::{layout, paint},
};

pub fn render(app: &mut ForkSyncEguiApp, ui: &mut Ui, rect: Rect) {
    let palette = app.theme.palette;
    paint::fill(ui.painter(), rect, palette.surface, theme::CARD_RADIUS);
    paint::border(ui.painter(), rect, palette.stroke, theme::CARD_RADIUS, 1.);
    let forks = app.state.repos.iter().filter(|row| row.fork).count();
    let values = [
        (
            "仓库总数",
            app.state.repos.len().to_string(),
            "已加载到本地的仓库",
            palette.ink,
            false,
        ),
        (
            "Fork 数",
            forks.to_string(),
            "可检查与同步的 Fork",
            palette.accent,
            true,
        ),
        (
            "落后上游",
            app.state.counts.behind.to_string(),
            "默认分支落后于上游",
            palette.warning,
            true,
        ),
        (
            "已选 Fork",
            app.state.sync_selected.len().to_string(),
            "将参与批量同步",
            palette.accent,
            true,
        ),
    ];
    let columns = layout::split_equal(rect, 4, 0.);
    for (index, (label, value, hint, color, divided)) in values.into_iter().enumerate() {
        let column = columns[index];
        if divided {
            paint::line(
                ui.painter(),
                egui::pos2(column.left(), rect.top()),
                egui::pos2(column.left(), rect.bottom()),
                palette.stroke,
                1.,
            );
        }
        metric(app, ui, column, label, &value, hint, color);
    }
}

fn metric(
    app: &ForkSyncEguiApp,
    ui: &mut Ui,
    rect: Rect,
    label: &str,
    value: &str,
    hint: &str,
    color: Color,
) {
    let palette = app.theme.palette;
    let scale = app.scale();
    let label_font = theme::sans_font(scale * 12.);
    let value_font = theme::display_font(scale * 22.);
    let hint_font = theme::sans_font(scale * 12.);
    let label_height = label_font.size * 1.4;
    let value_height = value_font.size * 1.05;
    let hint_height = hint_font.size * 1.4;
    let content_height = label_height + 3. + value_height + 3. + hint_height;
    let mut y = rect.center().y - content_height / 2.;
    let x = rect.left() + 12.;
    paint::dot(
        ui.painter(),
        egui::pos2(x + 3., y + label_height / 2.),
        6.,
        color,
    );
    paint::text_top_left(
        ui.painter(),
        egui::pos2(x + 6. + 6., y),
        label,
        label_font,
        palette.muted,
        1.4,
    );
    y += label_height + 3.;
    paint::text_top_left(
        ui.painter(),
        egui::pos2(x, y),
        value,
        value_font,
        palette.ink,
        1.05,
    );
    y += value_height + 3.;
    paint::text_left(
        ui.painter(),
        Rect::from_min_size(egui::pos2(x, y), Vec2::new(rect.width() - 24., hint_height)),
        hint,
        hint_font,
        palette.muted,
        1.4,
    );
}
