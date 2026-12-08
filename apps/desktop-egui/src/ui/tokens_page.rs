use std::time::Instant;

use egui::{Id, Rect, Sense, Ui, Vec2};

use crate::{
    app::ForkSyncEguiApp,
    icon_name::Icon,
    theme::{self, Palette},
    ui::{layout, paint, widgets},
    ui_state::{token_name_id, token_value_id},
};

pub fn render(app: &mut ForkSyncEguiApp, ui: &mut Ui, rect: Rect, palette: &Palette) {
    let page = layout::inset(
        rect,
        theme::PAGE_PADDING,
        theme::PAGE_PADDING,
        theme::PAGE_PADDING,
        theme::PAGE_PADDING,
    );
    page_header(
        app,
        ui,
        page,
        palette,
        "令牌",
        "Token 使用当前 Windows 用户的 DPAPI 加密保存在本机",
    );
    let viewport = Rect::from_min_max(egui::pos2(page.left(), page.top() + 44.), page.max);
    let scale = app.scale();
    // 与 GPUI 的自然高度一致：卡片随字号与说明文案换行增长，不再固定 152px。
    let label_height = 11.5 * scale * 1.4;
    let field_height = label_height + 4. + 32.;
    let helper_width = (viewport.width() - 10. - 32. - 240. - 12. - 160.).max(120.);
    let helper_height = paint::measure_block(
        ui.painter(),
        "建议使用仅授予 repo、workflow 权限的 fine-grained 或 classic token。",
        theme::sans_font(scale * 11.5),
        helper_width,
        1.4,
    )
    .y
    .max(32.);
    let card_height = 24. + 20. + 12. + field_height + 12. + helper_height;
    let token_height = 56.;
    let gap = 12.;
    let section_height = 24.;
    let count = app.state.vault.tokens.len();
    let list_height = if count == 0 {
        52.
    } else {
        count as f32 * token_height + (count.saturating_sub(1)) as f32 * gap
    };
    let note = "Token 仅以密文保存在 %APPDATA%\\github-fork-sync\\tokens.dat，所有请求只发送给 api.github.com。";
    let footer_height = 24.
        + paint::measure_block(
            ui.painter(),
            note,
            theme::sans_font(scale * 11.5),
            (viewport.width() - 10. - 24.).max(120.),
            1.4,
        )
        .y;
    let content_height =
        card_height + gap + section_height + list_height + gap + footer_height + 8.;
    let state = &mut app.ui_state.scroll_tokens;
    let max = (content_height - viewport.height()).max(0.);
    state.offset.y = state.offset.y.clamp(0., max);
    state.wheel(ui, viewport, Vec2::new(0., max));
    state.tick(Instant::now(), Vec2::new(0., max));
    if state.active() {
        ui.ctx().request_repaint();
    }
    let scroll = state.offset.y;
    let clip = Rect::from_min_max(
        viewport.min,
        egui::pos2(viewport.right() - 10., viewport.bottom()),
    );
    let painter = ui.painter().with_clip_rect(clip);
    let old_clip = ui.clip_rect();
    ui.set_clip_rect(clip);
    let width = viewport.width() - 10.;
    let mut y = viewport.top() - scroll;
    add_card(
        app,
        ui,
        &painter,
        Rect::from_min_size(
            egui::pos2(viewport.left(), y),
            Vec2::new(width, card_height),
        ),
        palette,
    );
    y += card_height + gap;
    let section = Rect::from_min_size(egui::pos2(viewport.left(), y + 4.), Vec2::new(width, 16.8));
    paint::text_left(
        &painter,
        section,
        &format!("已保存的 Token（{count}）"),
        theme::sans_font(app.scale() * 12.),
        palette.muted,
        1.4,
    );
    y += section_height;
    if count == 0 {
        paint::text_center(
            &painter,
            Rect::from_min_size(egui::pos2(viewport.left(), y + 14.), Vec2::new(width, 20.)),
            "还没有保存任何 Token。",
            theme::sans_font(app.scale() * 12.5),
            palette.faint,
            1.4,
        );
        y += list_height;
    } else {
        let tokens = app.state.vault.tokens.clone();
        let active = app.state.vault.active_id.clone();
        for (index, token) in tokens.iter().enumerate() {
            let card = Rect::from_min_size(
                egui::pos2(viewport.left(), y),
                Vec2::new(width, token_height),
            );
            token_card(app, ui, card, token, active.as_deref(), palette);
            y += token_height + if index + 1 < tokens.len() { gap } else { 0. };
        }
        y += gap;
    }
    let footer = Rect::from_min_size(
        egui::pos2(viewport.left(), y),
        Vec2::new(width, footer_height),
    );
    paint::fill(&painter, footer, palette.layer, 6.);
    paint::border(&painter, footer, palette.stroke, 6., 1.);
    paint::text_block(
        &painter,
        Rect::from_min_max(
            egui::pos2(footer.left() + 12., footer.top() + 12.),
            egui::pos2(footer.right() - 12., footer.bottom() - 12.),
        ),
        "Token 仅以密文保存在 %APPDATA%\\github-fork-sync\\tokens.dat，所有请求只发送给 api.github.com。",
        theme::sans_font(app.scale() * 11.5),
        palette.muted,
        1.4,
    );
    ui.set_clip_rect(old_clip);
    let track = Rect::from_min_max(
        egui::pos2(viewport.right() - 10., viewport.top()),
        viewport.max,
    );
    app.ui_state.scroll_tokens.vertical_bar(
        ui,
        track,
        viewport.height(),
        content_height.max(viewport.height()),
        palette,
        Id::new("tokens-scroll"),
    );
}

pub fn page_header(
    app: &ForkSyncEguiApp,
    ui: &mut Ui,
    page: Rect,
    palette: &Palette,
    title: &str,
    subtitle: &str,
) {
    let title_font = theme::display_font(app.scale() * 20.);
    let subtitle_font = theme::sans_font(app.scale() * 12.);
    let title_w = paint::measure_width(ui.painter(), title, title_font.clone(), 1.4);
    paint::text_left(
        ui.painter(),
        Rect::from_min_size(egui::pos2(page.left(), page.top()), Vec2::new(title_w, 32.)),
        title,
        title_font,
        palette.ink,
        1.4,
    );
    paint::text_left(
        ui.painter(),
        Rect::from_min_size(
            egui::pos2(page.left() + title_w + 8., page.top()),
            Vec2::new(page.width() - title_w - 8., 32.),
        ),
        subtitle,
        subtitle_font,
        palette.muted,
        1.4,
    );
}

fn add_card(
    app: &mut ForkSyncEguiApp,
    ui: &mut Ui,
    painter: &egui::Painter,
    rect: Rect,
    palette: &Palette,
) {
    let editing = app.state.editing_token.is_some();
    paint::fill(painter, rect, palette.layer, 6.);
    paint::border(
        painter,
        rect,
        if editing {
            palette.accent.with_alpha(0.6)
        } else {
            palette.stroke
        },
        6.,
        1.,
    );
    let x = rect.left() + 16.;
    let width = rect.width() - 32.;
    let mut y = rect.top() + 12.;
    let icon_rect = Rect::from_min_size(egui::pos2(x, y), Vec2::splat(20.));
    app.icons.draw(
        ui.ctx(),
        painter,
        Icon::KeyRound,
        icon_rect,
        palette.accent,
        app.motion.pose("token-add-icon", Icon::KeyRound),
    );
    paint::text_left(
        painter,
        Rect::from_min_size(
            egui::pos2(icon_rect.right() + 8., y),
            Vec2::new(width - 28., 20.),
        ),
        if editing {
            "编辑 Token"
        } else {
            "添加 Token"
        },
        theme::sans_font(app.scale() * 13.),
        palette.ink,
        1.4,
    );
    y += 20. + 12.;
    let name_width = 240.;
    let gap = 12.;
    let name_rect = Rect::from_min_size(egui::pos2(x, y), Vec2::new(name_width, 52.));
    let token_rect = Rect::from_min_size(
        egui::pos2(name_rect.right() + gap, y),
        Vec2::new(width - name_width - gap, 52.),
    );
    field_label(app, painter, name_rect, palette, "名称");
    field_label(app, painter, token_rect, palette, "Token");
    let name_input = Rect::from_min_size(
        egui::pos2(name_rect.left(), name_rect.top() + 20.),
        Vec2::new(name_rect.width(), 32.),
    );
    let token_input = Rect::from_min_size(
        egui::pos2(token_rect.left(), token_rect.top() + 20.),
        Vec2::new(token_rect.width(), 32.),
    );
    let name_focused = ui.ctx().memory(|memory| memory.has_focus(token_name_id()));
    let token_focused = ui.ctx().memory(|memory| memory.has_focus(token_value_id()));
    widgets::input_face(
        ui,
        name_input,
        palette,
        name_focused,
        !app.ui_state.token_name.is_empty(),
    );
    let token_filled = !app.ui_state.token_value.is_empty();
    widgets::input_face(ui, token_input, palette, token_focused, token_filled);
    if app.ui_state.token_name.is_empty() {
        paint::text_left(
            ui.painter(),
            Rect::from_min_max(
                egui::pos2(name_input.left() + 10., name_input.top()),
                egui::pos2(name_input.right() - 10., name_input.bottom()),
            ),
            "名称",
            theme::sans_font(app.scale() * 13.),
            palette.faint,
            1.4,
        );
    }
    if !token_filled {
        paint::text_left(
            ui.painter(),
            Rect::from_min_max(
                egui::pos2(token_input.left() + 10., token_input.top()),
                egui::pos2(token_input.right() - 54., token_input.bottom()),
            ),
            "Token（ghp_…）",
            theme::sans_font(app.scale() * 13.),
            palette.faint,
            1.4,
        );
    }
    let name_edit_rect = Rect::from_min_max(
        egui::pos2(name_input.left() + 10., name_input.center().y - 10.),
        egui::pos2(name_input.right() - 10., name_input.center().y + 10.),
    );
    let token_edit_rect = Rect::from_min_max(
        egui::pos2(token_input.left() + 10., token_input.center().y - 10.),
        egui::pos2(token_input.right() - 54., token_input.center().y + 10.),
    );
    let edit_size = app.scale() * 13.;
    widgets::text_edit(
        ui,
        name_edit_rect,
        token_name_id(),
        &mut app.ui_state.token_name,
        edit_size,
        palette.ink,
        false,
    );
    let mask_rect = Rect::from_min_size(
        egui::pos2(token_input.right() - 8. - 14., token_input.center().y - 7.),
        Vec2::splat(14.),
    );
    let clear_rect = Rect::from_min_size(
        egui::pos2(mask_rect.left() - 6. - 14., token_input.center().y - 7.),
        Vec2::splat(14.),
    );
    widgets::text_edit(
        ui,
        token_edit_rect,
        token_value_id(),
        &mut app.ui_state.token_value,
        edit_size,
        palette.ink,
        app.ui_state.token_masked,
    );
    let mask_icon = if app.ui_state.token_masked {
        Icon::EyeOff
    } else {
        Icon::Eye
    };
    let mask = ui.interact(mask_rect, Id::new("token-mask-toggle"), Sense::click());
    app.icons.draw(
        ui.ctx(),
        ui.painter(),
        mask_icon,
        mask_rect,
        if mask.hovered() {
            palette.ink
        } else {
            palette.muted
        },
        app.motion.pose("token-mask-toggle", mask_icon),
    );
    app.motion
        .set_hovered("token-mask-toggle", mask_icon, mask.hovered());
    if mask.clicked() {
        app.ui_state.token_masked = !app.ui_state.token_masked;
        ui.ctx()
            .memory_mut(|memory| memory.request_focus(token_value_id()));
    }
    if token_filled {
        let clear = ui.interact(clear_rect, Id::new("token-clear"), Sense::click());
        app.icons.draw(
            ui.ctx(),
            ui.painter(),
            Icon::CircleX,
            clear_rect,
            if clear.hovered() {
                palette.ink
            } else {
                palette.muted
            },
            app.motion.pose("token-clear", Icon::CircleX),
        );
        if clear.clicked() {
            app.ui_state.token_value.clear();
            ui.ctx()
                .memory_mut(|memory| memory.request_focus(token_value_id()));
        }
    }
    y += 52. + 12.;
    let hint_width = width - 220.;
    let hint_height = 11.5 * app.scale() * 1.4;
    paint::text_left(
        painter,
        Rect::from_min_size(
            egui::pos2(x, y + (32. - hint_height) / 2.),
            Vec2::new(hint_width.max(80.), hint_height),
        ),
        "建议使用仅授予 repo、workflow 权限的 fine-grained 或 classic token。",
        theme::sans_font(app.scale() * 11.5),
        palette.faint,
        1.4,
    );
    let save_label = if editing {
        "保存修改"
    } else {
        "保存 Token"
    };
    let save_width = widgets::button_width(ui, save_label, app.scale() * 13., Some(Icon::Check));
    let cancel_width = if editing {
        widgets::button_width(ui, "取消", app.scale() * 13., None)
    } else {
        0.
    };
    let actions_width = save_width + if editing { cancel_width + 8. } else { 0. };
    let save_rect = Rect::from_min_size(
        egui::pos2(rect.right() - 16. - save_width, y),
        Vec2::new(save_width, 32.),
    );
    let save = widgets::button(
        ui,
        Id::new("save-token"),
        save_rect,
        palette,
        app.scale(),
        widgets::Tone::Accent,
        Some(Icon::Check),
        save_label,
        false,
        false,
        false,
        &mut app.icons,
        &mut app.motion,
    );
    if save.clicked() {
        let name = app.ui_state.token_name.clone();
        let value = app.ui_state.token_value.clone();
        if app.state.save_token(name, value) {
            app.ui_state.token_name.clear();
            app.ui_state.token_value.clear();
            app.ui_state.token_masked = true;
        }
    }
    if editing {
        let cancel_rect = Rect::from_min_size(
            egui::pos2(save_rect.left() - 8. - cancel_width, y),
            Vec2::new(cancel_width, 32.),
        );
        let cancel = widgets::button(
            ui,
            Id::new("cancel-token-edit"),
            cancel_rect,
            palette,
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
            app.state.cancel_edit_token();
            app.ui_state.token_name.clear();
            app.ui_state.token_value.clear();
            app.ui_state.token_masked = true;
        }
    }
    let _ = actions_width;
}

fn field_label(
    app: &ForkSyncEguiApp,
    painter: &egui::Painter,
    rect: Rect,
    palette: &Palette,
    text: &str,
) {
    paint::text_left(
        painter,
        Rect::from_min_size(rect.min, Vec2::new(rect.width(), 16.)),
        text,
        theme::sans_font(app.scale() * 11.5),
        palette.muted,
        1.4,
    );
}

fn token_card(
    app: &mut ForkSyncEguiApp,
    ui: &mut Ui,
    rect: Rect,
    token: &gfs_vault::TokenEntry,
    active: Option<&str>,
    palette: &Palette,
) {
    let is_active = active == Some(token.id.as_str());
    paint::fill(ui.painter(), rect, palette.layer, 6.);
    paint::border(
        ui.painter(),
        rect,
        if is_active {
            palette.accent.with_alpha(0.55)
        } else {
            palette.stroke
        },
        6.,
        1.,
    );
    let y = rect.center().y;
    let x = rect.left() + 16.;
    paint::dot(
        ui.painter(),
        egui::pos2(x + 4., y),
        8.,
        if is_active {
            palette.success
        } else {
            palette.faint
        },
    );
    paint::text_left(
        ui.painter(),
        Rect::from_min_max(
            egui::pos2(x + 8. + 12., rect.top()),
            egui::pos2(x + 8. + 12. + 160., rect.bottom()),
        ),
        &token.name,
        theme::sans_font(app.scale() * 12.5),
        palette.ink,
        1.4,
    );
    let value = if app.state.revealed_token.as_deref() == Some(token.id.as_str()) {
        token.value.clone()
    } else {
        gfs_model::format::mask_token(&token.value)
    };
    paint::text_left(
        ui.painter(),
        Rect::from_min_max(
            egui::pos2(x + 8. + 12. + 160. + 12., rect.top()),
            egui::pos2(rect.right() - 300., rect.bottom()),
        ),
        &value,
        theme::mono_font(app.scale() * 11.5),
        palette.muted,
        1.4,
    );
    let mut right = rect.right() - 16.;
    let delete_rect = Rect::from_min_size(egui::pos2(right - 32., y - 16.), Vec2::splat(32.));
    right = delete_rect.left() - 4.;
    let edit_rect = Rect::from_min_size(egui::pos2(right - 32., y - 16.), Vec2::splat(32.));
    right = edit_rect.left() - 4.;
    let eye_rect = Rect::from_min_size(egui::pos2(right - 32., y - 16.), Vec2::splat(32.));
    right = eye_rect.left() - 12.;
    let delete = widgets::icon_button(
        ui,
        Id::new(("delete-token", token.id.as_str())),
        delete_rect,
        palette,
        widgets::Tone::Ghost,
        Icon::Trash,
        false,
        &mut app.icons,
        &mut app.motion,
    );
    let delete_clicked = delete.clicked();
    delete.on_hover_text("删除");
    if delete_clicked {
        app.state.open_delete_token(&token.id);
    }
    let edit = widgets::icon_button(
        ui,
        Id::new(("edit-token", token.id.as_str())),
        edit_rect,
        palette,
        widgets::Tone::Ghost,
        Icon::Pencil,
        false,
        &mut app.icons,
        &mut app.motion,
    );
    let edit_clicked = edit.clicked();
    edit.on_hover_text("编辑");
    if edit_clicked && let Some((name, value)) = app.state.edit_token(&token.id) {
        app.ui_state.token_name = name;
        app.ui_state.token_value = value;
        app.ui_state.token_masked = true;
    }
    let eye_icon = if app.state.revealed_token.as_deref() == Some(token.id.as_str()) {
        Icon::EyeOff
    } else {
        Icon::Eye
    };
    let eye = widgets::icon_button(
        ui,
        Id::new(("reveal-token", token.id.as_str())),
        eye_rect,
        palette,
        widgets::Tone::Ghost,
        eye_icon,
        false,
        &mut app.icons,
        &mut app.motion,
    );
    if eye.clicked() {
        app.state.toggle_reveal_token(&token.id);
    }
    if is_active {
        let pill_width = paint::measure_width(
            ui.painter(),
            "当前",
            theme::sans_font(app.scale() * 10.5),
            1.4,
        ) + 14.;
        let pill = Rect::from_min_size(
            egui::pos2(right - pill_width, y - 9.),
            Vec2::new(pill_width, 18.),
        );
        paint::fill(ui.painter(), pill, palette.accent.with_alpha(0.14), 9.);
        paint::text_center(
            ui.painter(),
            pill,
            "当前",
            theme::sans_font(app.scale() * 10.5),
            palette.accent,
            1.4,
        );
    } else {
        let width = widgets::button_width(ui, "设为当前", app.scale() * 13., None);
        let button_rect =
            Rect::from_min_size(egui::pos2(right - width, y - 16.), Vec2::new(width, 32.));
        let response = widgets::button(
            ui,
            Id::new(("use-token", token.id.as_str())),
            button_rect,
            palette,
            app.scale(),
            widgets::Tone::Plain,
            None,
            "设为当前",
            false,
            false,
            false,
            &mut app.icons,
            &mut app.motion,
        );
        if response.clicked() {
            app.state.activate_token(&token.id);
        }
    }
}
