//! 48px 自定义标题栏：应用标识、搜索框、主题切换与窗口按钮。

use rune::{Color, El, col, el, icon, row, text};

use crate::{
    app::ForkSyncApp,
    icons,
    theme::{self, TextStyles},
    ui::widgets,
};

pub(crate) const CAPTION_WIDTH: f32 = 46.;
pub(crate) const CAPTION_HEIGHT: f32 = 32.;

pub fn render(app: &ForkSyncApp, styles: &TextStyles, _dark: bool) -> El {
    let p = styles.state.palette;
    let center = if app.state.page == gfs_settings::Page::Repos {
        row()
            .grow(1.)
            .h_full()
            .min_w(0.)
            .child(el().grow(1.).h_full().window_drag())
            .child(search_box(app, styles))
            .child(el().grow(1.).h_full().window_drag())
    } else {
        row()
            .grow(1.)
            .h_full()
            .child(el().grow(1.).h_full().window_drag())
    };

    row()
        .key("title-bar")
        .h(theme::TITLEBAR_HEIGHT)
        .w_full()
        .center_y()
        .window_drag()
        .child(
            row()
                .h_full()
                .pl(12.)
                .pr(4.)
                .gap(10.)
                .center_y()
                .window_drag()
                .child(icon(&icons::GIT_FORK, 24.).color(p.accent))
                .child(
                    text("GitHub Fork 同步")
                        .font(styles.plain(14.))
                        .color(p.ink),
                )
                .child(
                    text(app.active_token_name().unwrap_or("未选择 Token").to_owned())
                        .font(styles.plain(12.))
                        .color(p.muted),
                ),
        )
        .child(center)
        .child(caption_cluster(app, styles))
}

fn search_box(app: &ForkSyncApp, styles: &TextStyles) -> El {
    let p = styles.state.palette;
    let width = (app.window_size.get()[0] * 0.3).clamp(180., 480.);
    let placeholder = "搜索仓库…";
    let filled = !app.state.query.trim().is_empty();
    let empty = app.search.text.is_empty();
    let focused = app.search_focused;
    let (border, background) = if filled {
        (p.accent.alpha(0.55), theme::mix(p.control, p.accent, 0.09))
    } else {
        (p.stroke, p.layer_strong)
    };
    let hint_width = rune::text::measure("Ctrl+F", &[], styles.plain(11.), None).0 + 10. + 2. + 8.;
    let hint = empty && !focused && width >= 220.;
    let input = rune::text_input(&app.search, styles.plain(13.))
        .key("search")
        .single_line()
        .on_edit(|app: &mut ForkSyncApp| &mut app.search)
        .on_input_change(|app: &mut ForkSyncApp, _tx| {
            app.state.query = app.search.text.clone();
            app.state.query_changed();
        })
        .on_focus_change(|app: &mut ForkSyncApp, focused, _tx| {
            app.search_focused = focused;
        })
        .grow(1.)
        .min_w(0.)
        // 不设 h_full：拉伸高度会让文字贴顶；由外层 row 的 center_y 垂直居中。
        .color(p.ink)
        .caret(p.ink, p.accent.alpha(0.25));

    let mut face = row()
        .h_full()
        .radius(4.)
        .border(1., border)
        .fill(background)
        .pl(9.)
        .pr(7.)
        .gap(9.)
        .center_y()
        .no_window_drag();
    if !filled && !focused {
        face = face.hover_fill(theme::mix(p.layer_strong, p.accent, 0.05));
    }
    if empty {
        face = face.child(
            row()
                .pin(
                    Some(34.),
                    Some(0.),
                    Some(if hint { hint_width } else { 12. }),
                    Some(0.),
                )
                .items_center()
                .child(
                    text(placeholder.to_owned())
                        .font(styles.plain(13.))
                        .color(p.faint)
                        .truncate(),
                ),
        );
    }
    face = face
        .child(icon(&icons::SEARCH, 16.).color(if filled { p.accent } else { p.muted }))
        .child(input);
    if filled {
        face = face.child(
            el().key("search-clear")
                .size(20., 20.)
                .center()
                .radius(3.)
                .cursor(rune::Cursor::Pointer)
                .hover_fill(p.hover)
                .on_press(|app: &mut ForkSyncApp| {
                    app.search.replace_text("");
                    app.state.clear_search();
                })
                .child(icon(&icons::CIRCLE_X, 14.).color(p.faint)),
        );
    }
    if hint {
        face = face.child(
            el().key("search-hint")
                .px(5.)
                .border(1., p.stroke_strong)
                .radius(3.)
                .center_y()
                .child(text("Ctrl+F").font(styles.plain(11.)).color(p.faint)),
        );
    }

    let edge = if focused {
        Some(2.)
    } else if filled {
        Some(1.)
    } else {
        None
    };
    let mut outer = col().key("toolbar-search").w(width).h(32.).child(face);
    if edge.is_none() {
        outer = outer.child(widgets::control_edge(&p));
    } else {
        outer = outer.child(widgets::accent_edge(p.accent, edge.unwrap_or(1.)));
    }
    outer
}

fn caption_cluster(app: &ForkSyncApp, styles: &TextStyles) -> El {
    let p = styles.state.palette;
    let theme_toggle = caption_face("theme-toggle", app, styles)
        .on_press(|app: &mut ForkSyncApp| app.toggle_theme())
        .help("切换主题")
        .child(widgets::moving_icon_drawn(
            app,
            "theme-toggle",
            &icons::CONTRAST,
            p.ink,
            16.,
        ));
    let minimize = caption_face("caption-min", app, styles)
        .on_press(|_app: &mut ForkSyncApp, tx: &mut rune::Tx| tx.minimize())
        .child(
            icon(&icons::WINDOW_MINIMIZE, 14.)
                .color(p.ink)
                .icon_one_color(),
        );
    let maximize = caption_face("caption-max", app, styles)
        .on_press(|_app: &mut ForkSyncApp, tx: &mut rune::Tx| tx.toggle_maximized())
        .child(
            icon(
                if app.maximized {
                    &icons::WINDOW_RESTORE
                } else {
                    &icons::WINDOW_MAXIMIZE
                },
                14.,
            )
            .color(p.ink)
            .icon_one_color(),
        );
    let close = col()
        .key("caption-close")
        .w(CAPTION_WIDTH)
        .h(CAPTION_HEIGHT)
        .center()
        .no_window_drag()
        .hover_group()
        .hover_fill(p.danger)
        .press_fill(p.danger.alpha(0.9))
        .on_press(|_app: &mut ForkSyncApp, tx: &mut rune::Tx| tx.close_window())
        .child(
            el().size(14., 14.)
                .child(
                    icon(&icons::WINDOW_CLOSE, 14.)
                        .color(p.ink)
                        .icon_one_color()
                        .group_opacity(1., 0.),
                )
                .child(
                    icon(&icons::WINDOW_CLOSE, 14.)
                        .pin(Some(0.), Some(0.), Some(0.), Some(0.))
                        .color(p.on_danger)
                        .icon_one_color()
                        .group_opacity(0., 1.),
                ),
        );

    col()
        .h_full()
        .child(
            row()
                .h(CAPTION_HEIGHT)
                .child(theme_toggle)
                .child(minimize)
                .child(maximize)
                .child(close),
        )
        .child(el().w_full().grow(1.).window_drag())
}

fn caption_face(key: &'static str, app: &ForkSyncApp, styles: &TextStyles) -> El {
    let p = styles.state.palette;
    let control = match key {
        "theme-toggle" => "theme-toggle",
        "caption-min" => "caption-min",
        _ => "caption-max",
    };
    let _ = app;
    col()
        .key(key)
        .w(CAPTION_WIDTH)
        .h(CAPTION_HEIGHT)
        .center()
        .no_window_drag()
        .hover_fill(p.control_hover)
        .press_fill(p.press)
        .on_hover(move |app: &mut ForkSyncApp| app.start_icon(control, false))
}

#[allow(dead_code)]
fn transparent() -> Color {
    Color::TRANSPARENT
}
