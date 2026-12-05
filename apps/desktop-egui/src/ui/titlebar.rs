use egui::{Id, Rect, Sense, Ui, Vec2};

use crate::{
    app::ForkSyncEguiApp,
    icon_name::Icon,
    state::page_label,
    theme::{self, Color, Palette},
    ui::{
        paint,
        widgets::{self},
    },
    ui_state::search_id,
};

pub fn render(app: &mut ForkSyncEguiApp, ui: &mut Ui, rect: Rect) {
    let palette = app.theme.palette;
    let scale = app.scale();
    let title_font = theme::sans_font(scale * 14.);
    let token_font = theme::sans_font(scale * 12.);
    let title = "GitHub Fork 同步";
    let token = app
        .state
        .active_token_name()
        .unwrap_or("未选择 Token")
        .to_owned();
    let title_w = paint::measure_width(ui.painter(), title, title_font.clone(), 1.4);
    let token_w = paint::measure_width(ui.painter(), &token, token_font.clone(), 1.4).min(220.);
    let left_width = 12. + 24. + 10. + title_w + 10. + token_w + 4.;
    let caption_left = rect.right() - theme::CAPTION_WIDTH * 4.;
    let center = Rect::from_min_max(
        egui::pos2(rect.left() + left_width, rect.top()),
        egui::pos2(caption_left.max(rect.left() + left_width), rect.bottom()),
    );

    // 左侧拖动区 + 图标 + 标题 + 当前 Token。
    drag_area(
        ui,
        rect,
        Rect::from_min_size(rect.min, Vec2::new(left_width, rect.height())),
        "titlebar-left",
    );
    let icon_rect = Rect::from_min_size(
        egui::pos2(rect.left() + 12., rect.center().y - 12.),
        Vec2::splat(24.),
    );
    app.icons.draw(
        ui.ctx(),
        ui.painter(),
        Icon::GitFork,
        icon_rect,
        palette.accent,
        app.motion.pose("titlebar-fork", Icon::GitFork),
    );
    paint::text_left(
        ui.painter(),
        Rect::from_min_max(
            egui::pos2(icon_rect.right() + 10., rect.top()),
            egui::pos2(icon_rect.right() + 10. + title_w, rect.bottom()),
        ),
        title,
        title_font,
        palette.ink,
        1.4,
    );
    let token_rect = Rect::from_min_max(
        egui::pos2(icon_rect.right() + 10. + title_w + 10., rect.top()),
        egui::pos2(rect.left() + left_width, rect.bottom()),
    );
    paint::text_left(
        ui.painter(),
        token_rect,
        &token,
        token_font,
        palette.muted,
        1.4,
    );

    if app.state.page == gfs_settings::Page::Repos {
        let width = (rect.width() * 0.3).clamp(180., 480.);
        let width = width.min(center.width() - 8.).max(120.);
        let search = Rect::from_center_size(center.center(), Vec2::new(width, 32.));
        // 搜索框两侧的空白仍是拖动区。
        drag_area(
            ui,
            rect,
            Rect::from_min_max(center.min, egui::pos2(search.left(), center.bottom())),
            "titlebar-drag-a",
        );
        drag_area(
            ui,
            rect,
            Rect::from_min_max(egui::pos2(search.right(), center.top()), center.max),
            "titlebar-drag-b",
        );
        search_box(app, ui, search, &palette);
    } else {
        drag_area(ui, rect, center, "titlebar-center");
    }

    caption_cluster(app, ui, rect, caption_left, &palette);
}

fn search_box(app: &mut ForkSyncEguiApp, ui: &mut Ui, rect: Rect, palette: &Palette) {
    let ctx = ui.ctx().clone();
    let focus_id = search_id();
    let focused = ctx.memory(|memory| memory.has_focus(focus_id));
    let empty = app.state.query.is_empty();
    let filled = !app.state.query.trim().is_empty();
    let placeholder = "搜索仓库…";
    let font13 = theme::sans_font(app.scale() * 13.);
    let font11 = theme::sans_font(app.scale() * 11.);
    let fit = paint::measure_width(ui.painter(), placeholder, font13.clone(), 1.4) + 34. + 12. + 2.;
    let hint_width =
        paint::measure_width(ui.painter(), "Ctrl+F", font11.clone(), 1.4) + 10. + 2. + 8.;
    let hint = empty && !focused && rect.width() >= fit + hint_width;

    widgets::input_face(ui, rect, palette, focused, filled);
    let icon_rect = Rect::from_min_size(
        egui::pos2(rect.left() + 9., rect.center().y - 8.),
        Vec2::splat(16.),
    );
    app.icons.draw(
        &ctx,
        ui.painter(),
        Icon::Search,
        icon_rect,
        if filled {
            palette.accent
        } else {
            palette.muted
        },
        app.motion.pose("search-icon", Icon::Search),
    );
    app.motion
        .set_hovered("search-icon", Icon::Search, ui.rect_contains_pointer(rect));

    let right = if hint { hint_width } else { 12. };
    if empty {
        paint::text_left(
            ui.painter(),
            Rect::from_min_max(
                egui::pos2(rect.left() + 34., rect.top()),
                egui::pos2(rect.right() - right, rect.bottom()),
            ),
            placeholder,
            font13.clone(),
            palette.faint,
            1.4,
        );
    }
    if hint {
        let hint_rect = Rect::from_min_size(
            egui::pos2(rect.right() - 7. - hint_width + 8., rect.center().y - 9.),
            Vec2::new(hint_width - 8., 18.),
        );
        paint::border(ui.painter(), hint_rect, palette.stroke_strong, 3., 1.);
        paint::text_center(
            ui.painter(),
            hint_rect,
            "Ctrl+F",
            font11,
            palette.faint,
            1.4,
        );
    }
    let clear_rect = Rect::from_min_size(
        egui::pos2(rect.right() - 8. - 14., rect.center().y - 7.),
        Vec2::splat(14.),
    );
    let text_rect = Rect::from_min_max(
        egui::pos2(rect.left() + 34., rect.center().y - 10.),
        egui::pos2(
            if filled || !empty {
                clear_rect.left() - 4.
            } else {
                rect.right() - 12.
            },
            rect.center().y + 10.,
        ),
    );
    let edit_size = app.scale() * 13.;
    let response = widgets::text_edit(
        ui,
        text_rect,
        focus_id,
        &mut app.state.query,
        edit_size,
        palette.ink,
        false,
    );
    if response.changed() {
        app.state.query_changed();
    }
    if !empty {
        let clear = ui.interact(clear_rect, Id::new("search-clear"), Sense::click());
        app.icons.draw(
            &ctx,
            ui.painter(),
            Icon::CircleX,
            clear_rect,
            if clear.hovered() {
                palette.ink
            } else {
                palette.muted
            },
            app.motion.pose("search-clear", Icon::CircleX),
        );
        app.motion
            .set_hovered("search-clear", Icon::CircleX, clear.hovered());
        if clear.clicked() {
            app.state.clear_search();
            ctx.memory_mut(|memory| memory.request_focus(focus_id));
            ctx.request_repaint();
        }
    }
}

fn caption_cluster(
    app: &mut ForkSyncEguiApp,
    ui: &mut Ui,
    rect: Rect,
    left: f32,
    palette: &Palette,
) {
    let ctx = ui.ctx().clone();
    let maximized = ctx
        .input(|input| input.viewport().maximized)
        .unwrap_or(false);
    let theme_rect = Rect::from_min_size(
        egui::pos2(left, rect.top()),
        Vec2::new(theme::CAPTION_WIDTH, theme::CAPTION_HEIGHT),
    );
    let theme_response = caption_face(
        app,
        ui,
        theme_rect,
        palette,
        "caption-theme",
        Icon::Contrast,
        false,
    );
    if theme_response.clicked() {
        app.toggle_theme(&ctx);
    }
    let min = Rect::from_min_size(
        egui::pos2(left + theme::CAPTION_WIDTH, rect.top()),
        Vec2::new(theme::CAPTION_WIDTH, theme::CAPTION_HEIGHT),
    );
    let min_response = caption_face(
        app,
        ui,
        min,
        palette,
        "caption-min",
        Icon::WindowMinimize,
        false,
    );
    if min_response.clicked() {
        ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
    }
    let max = Rect::from_min_size(
        egui::pos2(left + theme::CAPTION_WIDTH * 2., rect.top()),
        Vec2::new(theme::CAPTION_WIDTH, theme::CAPTION_HEIGHT),
    );
    let max_response = caption_face(
        app,
        ui,
        max,
        palette,
        "caption-max",
        if maximized {
            Icon::WindowRestore
        } else {
            Icon::WindowMaximize
        },
        false,
    );
    if max_response.clicked() {
        ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!maximized));
    }
    let close = Rect::from_min_size(
        egui::pos2(left + theme::CAPTION_WIDTH * 3., rect.top()),
        Vec2::new(theme::CAPTION_WIDTH, theme::CAPTION_HEIGHT),
    );
    let close_response = caption_face(
        app,
        ui,
        close,
        palette,
        "caption-close",
        Icon::WindowClose,
        true,
    );
    if close_response.clicked() {
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }
    // 窗口按钮下方的空白继续作为拖动区。
    drag_area(
        ui,
        rect,
        Rect::from_min_max(
            egui::pos2(left, rect.top() + theme::CAPTION_HEIGHT),
            egui::pos2(rect.right(), rect.bottom()),
        ),
        "titlebar-caption-drag",
    );
}

fn caption_face(
    app: &mut ForkSyncEguiApp,
    ui: &mut Ui,
    rect: Rect,
    palette: &Palette,
    control: &str,
    icon: Icon,
    close: bool,
) -> egui::Response {
    let response = ui.interact(rect, Id::new(control), Sense::click());
    let hovered = response.hovered();
    let pressed = response.is_pointer_button_down_on();
    if close && hovered {
        paint::fill(ui.painter(), rect, palette.danger, 0.);
    } else if pressed {
        paint::fill(ui.painter(), rect, palette.press, 0.);
    } else if hovered {
        paint::fill(ui.painter(), rect, palette.control_hover, 0.);
    }
    let color = if close && hovered {
        palette.on_danger
    } else {
        palette.ink
    };
    let icon_rect = Rect::from_center_size(rect.center(), Vec2::splat(14.));
    app.icons.draw(
        ui.ctx(),
        ui.painter(),
        icon,
        icon_rect,
        color,
        app.motion.pose(control, icon),
    );
    app.motion.set_hovered(control, icon, hovered);
    response
}

fn drag_area(ui: &mut Ui, _window: Rect, rect: Rect, id: &str) {
    let response = ui.interact(rect, Id::new(id), Sense::click_and_drag());
    if response.double_clicked() {
        let maximized = ui
            .ctx()
            .input(|input| input.viewport().maximized)
            .unwrap_or(false);
        ui.ctx()
            .send_viewport_cmd(egui::ViewportCommand::Maximized(!maximized));
    } else if response.drag_started() {
        ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
    }
}

#[allow(dead_code)]
fn unused(_: Color, _: &str) {
    let _ = page_label(gfs_settings::Page::Repos);
}
