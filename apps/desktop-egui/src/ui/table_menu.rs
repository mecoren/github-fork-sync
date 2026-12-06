use egui::{Id, Rect, Sense, Ui, Vec2};

use crate::{
    app::ForkSyncEguiApp,
    state_table::TableMenuItem,
    theme::{self, Palette},
    ui::paint,
};

const WIDTH: f32 = 250.;
const ROW: f32 = 30.;
const INSET: f32 = 4.;
const GAP: f32 = 10.;
const ICON: f32 = 16.;
const CHEVRON: f32 = 12.;
const SUB_GAP: f32 = 4.;

pub fn render(app: &mut ForkSyncEguiApp, ui: &mut Ui, viewport: Rect) {
    let Some(menu) = app.state.table_menu.as_ref() else {
        return;
    };
    let palette = app.theme.palette;
    let items = menu.items.clone();
    let position = menu.position;
    let open_sub = menu.open_sub;
    let height = menu_height(&items);
    let x = position
        .0
        .clamp(4., (viewport.width() - WIDTH - 4.).max(4.));
    let y = position
        .1
        .clamp(4., (viewport.height() - height - 4.).max(4.));
    let surface = Rect::from_min_size(egui::pos2(x, y), Vec2::new(WIDTH, height));
    let sub = open_sub
        .and_then(|index| items.get(index))
        .filter(|item| !item.children.is_empty())
        .map(|parent| {
            let sub_height = menu_height(&parent.children);
            let sub_x = if x + WIDTH + SUB_GAP + WIDTH <= viewport.width() {
                x + WIDTH + SUB_GAP
            } else {
                (x - WIDTH - SUB_GAP).max(4.)
            };
            let sub_y = (y + item_top(&items, open_sub.unwrap_or(0)))
                .clamp(4., (viewport.height() - sub_height - 4.).max(4.));
            (
                parent.children.clone(),
                Rect::from_min_size(egui::pos2(sub_x, sub_y), Vec2::new(WIDTH, sub_height)),
            )
        });
    egui::Area::new(Id::new("table-menu-layer"))
        .order(egui::Order::Foreground)
        .fixed_pos(viewport.min)
        .show(ui.ctx(), |ui| {
            ui.set_min_size(viewport.size());
            let backdrop = ui.interact(viewport, Id::new("table-menu-backdrop"), Sense::click());
            let pointer = ui.ctx().input(|input| input.pointer.interact_pos());
            if backdrop.clicked()
                && pointer.is_some_and(|pos| {
                    !surface.contains(pos)
                        && !sub.as_ref().is_some_and(|(_, rect)| rect.contains(pos))
                })
            {
                app.state.close_table_menu();
            }
            ui.interact(surface, Id::new("table-menu-block"), Sense::click());
            draw_surface(app, ui, &palette, surface, &items, false);
            if let Some((items, rect)) = sub {
                ui.interact(rect, Id::new("table-submenu-block"), Sense::click());
                draw_surface(app, ui, &palette, rect, &items, true);
            }
        });
}

fn draw_surface(
    app: &mut ForkSyncEguiApp,
    ui: &mut Ui,
    palette: &Palette,
    rect: Rect,
    items: &[TableMenuItem],
    sub: bool,
) {
    paint::fill(ui.painter(), rect, palette.flyout.with_alpha(1.), 8.);
    paint::border(ui.painter(), rect, palette.stroke_strong, 8., 1.);
    let mut y = rect.top() + INSET;
    for (index, item) in items.iter().enumerate() {
        if item.separator {
            paint::line(
                ui.painter(),
                egui::pos2(rect.left(), y + INSET + 0.5),
                egui::pos2(rect.right(), y + INSET + 0.5),
                palette.stroke,
                1.,
            );
            y += 1. + INSET * 2.;
            continue;
        }
        let row = Rect::from_min_size(
            egui::pos2(rect.left() + INSET, y),
            Vec2::new(rect.width() - INSET * 2., ROW),
        );
        let response = ui.interact(
            row,
            Id::new(("table-menu-row", if sub { 1000 + index } else { index })),
            Sense::click(),
        );
        if response.hovered() && !item.disabled {
            paint::fill(ui.painter(), row, palette.hover, 4.);
            let before = app.state.table_menu.as_ref().and_then(|menu| menu.open_sub);
            app.state.table_menu_hover(index, sub);
            let after = app.state.table_menu.as_ref().and_then(|menu| menu.open_sub);
            if before != after {
                ui.ctx().request_repaint();
            }
        }
        let color = if item.disabled {
            palette.faint
        } else {
            palette.ink
        };
        let glyph = if item.checked {
            Some(crate::icon_name::Icon::Check)
        } else {
            item.icon
        };
        if let Some(icon) = glyph {
            let icon_rect = Rect::from_min_size(
                egui::pos2(row.left() + GAP, row.center().y - ICON / 2.),
                Vec2::splat(ICON),
            );
            app.icons.draw(
                ui.ctx(),
                ui.painter(),
                icon,
                icon_rect,
                color,
                app.motion
                    .pose(&format!("menu-icon-{}-{index}", sub as u8), icon),
            );
        }
        let label_left = row.left() + GAP + ICON + GAP;
        paint::text_left(
            ui.painter(),
            Rect::from_min_max(
                egui::pos2(label_left, row.top()),
                egui::pos2(
                    row.right() - if !item.children.is_empty() { 22. } else { GAP },
                    row.bottom(),
                ),
            ),
            &item.label,
            theme::sans_font(app.scale() * 13.),
            color,
            1.4,
        );
        if let Some(hint) = &item.hint {
            paint::text_right(
                ui.painter(),
                Rect::from_min_max(
                    egui::pos2(row.right() - 100., row.top()),
                    egui::pos2(row.right() - GAP, row.bottom()),
                ),
                hint,
                theme::sans_font(app.scale() * 12.),
                palette.faint,
                1.4,
            );
        }
        if !item.children.is_empty() {
            let chevron_rect = Rect::from_min_size(
                egui::pos2(row.right() - GAP - CHEVRON, row.center().y - CHEVRON / 2.),
                Vec2::splat(CHEVRON),
            );
            app.icons.draw(
                ui.ctx(),
                ui.painter(),
                crate::icon_name::Icon::ChevronRight,
                chevron_rect,
                palette.faint,
                app.motion.pose(
                    &format!("menu-chevron-{index}"),
                    crate::icon_name::Icon::ChevronRight,
                ),
            );
        }
        if response.clicked() && !item.disabled {
            app.state.table_menu_click(index, sub);
        }
        y += ROW;
    }
}

fn menu_height(items: &[TableMenuItem]) -> f32 {
    INSET * 2.
        + items
            .iter()
            .map(|item| if item.separator { 1. + INSET * 2. } else { ROW })
            .sum::<f32>()
}

fn item_top(items: &[TableMenuItem], index: usize) -> f32 {
    INSET
        + items
            .iter()
            .take(index)
            .map(|item| if item.separator { 1. + INSET * 2. } else { ROW })
            .sum::<f32>()
}
