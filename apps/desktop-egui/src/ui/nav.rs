use std::time::Duration;

use egui::{Id, Rect, Sense, Ui, Vec2};
use gfs_settings::Page;

use crate::{
    app::ForkSyncEguiApp,
    theme::{self, Palette},
    ui::paint,
};

const PAGES: [Page; 3] = [Page::Repos, Page::Tokens, Page::Settings];

pub fn render(app: &mut ForkSyncEguiApp, ui: &mut Ui, rect: Rect) {
    let palette = app.theme.palette;
    let expanded = app.state.nav_expanded;
    let width = rect.width();
    let inner_x = rect.left() + 4.;
    let item_width = width - 8.;
    let toggle = Rect::from_min_size(
        egui::pos2(inner_x, rect.top() + 8.),
        Vec2::new(item_width, theme::NAV_ITEM_HEIGHT),
    );
    nav_toggle(app, ui, toggle, expanded, &palette);
    let items_top = toggle.bottom() + theme::NAV_ITEM_GAP;
    let selected = PAGES
        .iter()
        .position(|page| *page == app.state.page)
        .unwrap_or(0) as f32;
    app.ui_state.nav.set_target(
        selected * (theme::NAV_ITEM_HEIGHT + theme::NAV_ITEM_GAP),
        Duration::from_millis(220),
    );
    let animated = app.ui_state.nav.advance();
    if app.ui_state.nav.active() {
        ui.ctx().request_repaint();
    }
    for (index, page) in PAGES.iter().enumerate() {
        let item = Rect::from_min_size(
            egui::pos2(
                inner_x,
                items_top + index as f32 * (theme::NAV_ITEM_HEIGHT + theme::NAV_ITEM_GAP),
            ),
            Vec2::new(item_width, theme::NAV_ITEM_HEIGHT),
        );
        nav_item(app, ui, item, *page, expanded, &palette);
    }
    // 与 GPUI 一样，指示条最后绘制，覆盖在选中项底色之上。
    let indicator = Rect::from_min_size(
        egui::pos2(rect.left() + 4., items_top + animated + 10.),
        Vec2::new(3., 16.),
    );
    paint::fill(ui.painter(), indicator, palette.accent, 2.);

    let footer = Rect::from_min_size(
        egui::pos2(inner_x, rect.bottom() - 8. - theme::NAV_ITEM_HEIGHT),
        Vec2::new(item_width, theme::NAV_ITEM_HEIGHT),
    );
    token_footer(app, ui, footer, expanded, &palette);
}

fn nav_toggle(
    app: &mut ForkSyncEguiApp,
    ui: &mut Ui,
    rect: Rect,
    expanded: bool,
    palette: &Palette,
) {
    let response = ui.interact(rect, Id::new("nav-toggle"), Sense::click());
    let hovered = response.hovered();
    let pressed = response.is_pointer_button_down_on();
    if pressed {
        paint::fill(ui.painter(), rect, palette.press, 4.);
    } else if hovered {
        paint::fill(ui.painter(), rect, palette.hover, 4.);
    }
    let control = "nav-toggle-icon";
    app.motion
        .set_hovered(control, crate::icon_name::Icon::Menu, hovered);
    let icon_rect = if expanded {
        Rect::from_min_size(
            egui::pos2(rect.left() + 12., rect.center().y - 7.),
            Vec2::splat(14.),
        )
    } else {
        Rect::from_center_size(rect.center(), Vec2::splat(14.))
    };
    app.icons.draw(
        ui.ctx(),
        ui.painter(),
        crate::icon_name::Icon::Menu,
        icon_rect,
        if hovered { palette.ink } else { palette.muted },
        app.motion.pose(control, crate::icon_name::Icon::Menu),
    );
    if response.clicked() {
        app.state.toggle_nav();
        app.ui_state.nav.set_target(
            app.state.page.index() as f32 * (theme::NAV_ITEM_HEIGHT + theme::NAV_ITEM_GAP),
            Duration::from_millis(220),
        );
    }
}

fn nav_item(
    app: &mut ForkSyncEguiApp,
    ui: &mut Ui,
    rect: Rect,
    page: Page,
    expanded: bool,
    palette: &Palette,
) {
    let response = ui.interact(
        rect,
        Id::new(("nav-item", page_label(page))),
        Sense::click(),
    );
    let selected = app.state.page == page;
    let hovered = response.hovered();
    let pressed = response.is_pointer_button_down_on();
    if pressed {
        paint::fill(ui.painter(), rect, palette.press, 4.);
    } else if selected {
        paint::fill(ui.painter(), rect, palette.hover_strong, 4.);
    } else if hovered {
        paint::fill(ui.painter(), rect, palette.hover, 4.);
    }
    let fg = if selected || hovered {
        palette.ink
    } else {
        palette.muted
    };
    let icon = crate::state::page_icon(page);
    let control = format!("nav-{}", page_label(page));
    let icon_rect = if expanded {
        Rect::from_min_size(
            egui::pos2(rect.left() + 12., rect.center().y - 7.),
            Vec2::splat(14.),
        )
    } else {
        Rect::from_center_size(rect.center(), Vec2::splat(14.))
    };
    app.motion.set_hovered(&control, icon, hovered && !selected);
    app.icons.draw(
        ui.ctx(),
        ui.painter(),
        icon,
        icon_rect,
        fg,
        app.motion.pose(&control, icon),
    );
    if expanded {
        paint::text_left(
            ui.painter(),
            Rect::from_min_max(
                egui::pos2(icon_rect.right() + 12., rect.top()),
                egui::pos2(rect.right(), rect.bottom()),
            ),
            page_label(page),
            theme::sans_font(app.scale() * 13.),
            fg,
            1.4,
        );
    }
    if response.clicked() {
        app.state.set_page(page);
        app.ui_state.page_changed(page);
        app.ui_state.nav.set_target(
            PAGES
                .iter()
                .position(|candidate| *candidate == page)
                .unwrap_or(0) as f32
                * (theme::NAV_ITEM_HEIGHT + theme::NAV_ITEM_GAP),
            Duration::from_millis(220),
        );
    }
}

fn token_footer(
    app: &mut ForkSyncEguiApp,
    ui: &mut Ui,
    rect: Rect,
    expanded: bool,
    palette: &Palette,
) {
    let response = ui.interact(rect, Id::new("nav-token-footer"), Sense::click());
    if response.hovered() {
        paint::fill(ui.painter(), rect, palette.hover, 4.);
    }
    let dot_x = if expanded {
        rect.left() + 12. + 3.5
    } else {
        rect.center().x
    };
    paint::dot(
        ui.painter(),
        egui::pos2(dot_x, rect.center().y),
        7.,
        if app.state.active_token_name().is_some() {
            palette.success
        } else {
            palette.faint
        },
    );
    if expanded {
        let name = app.state.active_token_name().unwrap_or("未选择 Token");
        paint::text_left(
            ui.painter(),
            Rect::from_min_max(
                egui::pos2(dot_x + 3.5 + 12., rect.top()),
                egui::pos2(rect.right() - 20., rect.bottom()),
            ),
            name,
            theme::sans_font(app.scale() * 12.5),
            palette.muted,
            1.4,
        );
        if !app.state.vault.tokens.is_empty() {
            let icon_rect = Rect::from_min_size(
                egui::pos2(rect.right() - 20., rect.center().y - 6.),
                Vec2::splat(12.),
            );
            app.icons.draw(
                ui.ctx(),
                ui.painter(),
                crate::icon_name::Icon::ChevronDown,
                icon_rect,
                palette.faint,
                app.motion
                    .pose("token-footer-chevron", crate::icon_name::Icon::ChevronDown),
            );
        }
    }
    if response.clicked() {
        if app.state.vault.tokens.is_empty() {
            app.state.set_page(Page::Tokens);
            app.ui_state.page_changed(Page::Tokens);
        } else {
            app.state.toggle_token_menu();
        }
    }
}

pub fn render_token_menu(app: &mut ForkSyncEguiApp, ui: &mut Ui, viewport: Rect) {
    if !app.state.token_menu_open || app.state.vault.tokens.is_empty() {
        return;
    }
    let palette = app.theme.palette;
    let suppress_close = app.state.token_menu_suppress_close
        || app.state.token_menu_opened_at.elapsed() < std::time::Duration::from_millis(150);
    app.state.token_menu_suppress_close = false;
    let tokens = app.state.vault.tokens.clone();
    let active = app.state.vault.active_id.clone();
    let nav_width = if app.state.nav_expanded {
        theme::NAV_WIDTH
    } else {
        theme::NAV_RAIL
    };
    const ROW: f32 = 32.;
    const INSET: f32 = 4.;
    let height = tokens.len() as f32 * ROW + INSET * 2. + 2.;
    let top = viewport.bottom() - 8. - theme::NAV_ITEM_HEIGHT - 4. - height;
    let width = (nav_width - 8.).max(176.);
    let menu = Rect::from_min_size(
        egui::pos2(viewport.left() + 4., top),
        Vec2::new(width, height),
    );
    egui::Area::new(Id::new("token-menu-layer"))
        .order(egui::Order::Foreground)
        .fixed_pos(viewport.min)
        .show(ui.ctx(), |ui| {
            ui.set_min_size(viewport.size());
            let backdrop = ui.interact(viewport, Id::new("token-menu-backdrop"), Sense::click());
            if backdrop.clicked() && !suppress_close {
                app.state.close_token_menu();
            }
            ui.interact(menu, Id::new("token-menu-block"), Sense::click());
            paint::fill(ui.painter(), menu, palette.flyout.with_alpha(1.), 8.);
            paint::border(ui.painter(), menu, palette.stroke_strong, 8., 1.);
            for (index, token) in tokens.iter().enumerate() {
                let row = Rect::from_min_size(
                    egui::pos2(menu.left() + INSET, menu.top() + INSET + index as f32 * ROW),
                    Vec2::new(menu.width() - INSET * 2., ROW),
                );
                let selected = active.as_deref() == Some(token.id.as_str());
                let response = ui.interact(row, Id::new(("token-menu-row", index)), Sense::click());
                if response.hovered() {
                    paint::fill(ui.painter(), row, palette.hover, 4.);
                }
                if selected {
                    paint::fill(
                        ui.painter(),
                        Rect::from_min_size(
                            egui::pos2(row.left(), row.center().y - 8.),
                            Vec2::new(3., 16.),
                        ),
                        palette.accent,
                        2.,
                    );
                }
                paint::text_left(
                    ui.painter(),
                    Rect::from_min_max(
                        egui::pos2(row.left() + 12., row.top()),
                        egui::pos2(row.right(), row.bottom()),
                    ),
                    &token.name,
                    theme::sans_font(app.scale() * 13.),
                    if selected {
                        palette.accent
                    } else {
                        palette.ink
                    },
                    1.4,
                );
                if response.clicked() {
                    let id = token.id.clone();
                    app.state.activate_token(&id);
                }
            }
        });
}

trait PageIndex {
    fn index(self) -> usize;
}

impl PageIndex for Page {
    fn index(self) -> usize {
        match self {
            Page::Repos => 0,
            Page::Tokens => 1,
            Page::Settings => 2,
        }
    }
}

fn page_label(page: Page) -> &'static str {
    crate::state::page_label(page)
}
