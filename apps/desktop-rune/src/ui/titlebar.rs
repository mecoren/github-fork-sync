//! 60px 透明标题栏：左侧应用标识与 Token，中间玻璃搜索胶囊，右侧 36px 玻璃圆钮
//! （主题切换 + 最小化/最大化/关闭）。圆钮直接浮在空气网格上，不加深色栏底。

use rune::{Color, El, col, el, icon, row, text};

use crate::{
    app::ForkSyncApp,
    icons,
    theme::{self, Palette, TextStyles},
    ui::widgets,
};

/// 标题栏右侧圆形窗口按钮：36×36，间距 6，右边距 12。
pub(crate) const CAPTION_WIDTH: f32 = 36.;
pub(crate) const CAPTION_HEIGHT: f32 = 36.;
pub(crate) const CAPTION_GAP: f32 = 6.;
pub(crate) const CAPTION_RIGHT_MARGIN: f32 = 12.;
/// 最大化按钮右缘到窗口右缘的距离（关闭按钮 36 + 间距 6 + 右边距 12）。
pub(crate) const CAPTION_MAX_RIGHT_INSET: f32 = CAPTION_RIGHT_MARGIN + CAPTION_WIDTH + CAPTION_GAP;
/// 最大化按钮顶缘（垂直居中于 60px 标题栏）。
pub(crate) const CAPTION_TOP: f32 = (theme::TITLEBAR_HEIGHT - CAPTION_HEIGHT) / 2.;

pub fn render(app: &ForkSyncApp, styles: &TextStyles, _dark: bool) -> El {
    let p = styles.state.palette;
    let center = if app.state.page == gfs_settings::Page::Repos {
        // center_y 让 36px 搜索胶囊与右侧 36px 窗口圆钮共用同一条水平中轴。
        row()
            .grow(1.)
            .h_full()
            .min_w(0.)
            .center_y()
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
                .pl(16.)
                .gap(10.)
                .center_y()
                .window_drag()
                .child(widgets::icon_well(
                    &p,
                    &icons::GIT_FORK,
                    30.,
                    9.,
                    16.,
                    p.ink,
                ))
                .child(
                    text("GitHub Fork 同步")
                        .font(styles.semibold(15.))
                        .color(p.ink),
                )
                .child(widgets::dot(p.faint, 3.))
                .child(
                    text(app.active_token_name().unwrap_or("未选择 Token").to_owned())
                        .font(styles.medium(12.))
                        .color(p.muted)
                        .max_w(170.)
                        .truncate(),
                ),
        )
        .child(center)
        .child(caption_cluster(app, styles))
}

fn search_box(app: &ForkSyncApp, styles: &TextStyles) -> El {
    let p = styles.state.palette;
    let width = (app.window_size.get()[0] * 0.32).clamp(220., 480.);
    let placeholder = "搜索仓库…";
    let filled = !app.state.query.trim().is_empty();
    let empty = app.search.text.is_empty();
    let focused = app.search_focused;
    let hint_width = rune::text::measure("Ctrl+F", &[], styles.medium(12.), None).0 + 12. + 2. + 8.;
    let hint = empty && !focused && width >= 260.;
    let input = rune::text_input(&app.search, styles.plain(13.))
        .key("search")
        .label("搜索仓库")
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
        .caret(p.accent, p.accent.alpha(0.16));

    let mut face = row()
        .key("toolbar-search")
        .w(width)
        .h(36.)
        .radius(18.)
        .continuous_corners()
        .fill(if focused { p.glass_hover } else { p.control })
        .pl(12.)
        .pr(8.)
        .gap(8.)
        .center_y()
        .no_window_drag();
    if focused {
        face = face
            .border(1.25, p.accent.alpha(0.65))
            .shadow(2., 10., p.shadow);
    } else {
        face = face
            .border_gradient(0.75, p.glass_rim_top, p.glass_rim_bottom)
            .hover_fill(p.glass_hover);
    }
    if empty {
        face = face.child(
            row()
                .pin(
                    Some(36.),
                    Some(0.),
                    Some(if hint { hint_width } else { 10. }),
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
        .child(icon(&icons::SEARCH, 16.).color(if filled || focused { p.accent } else { p.muted }))
        .child(input);
    if filled {
        face = face.child(
            el().key("search-clear")
                .size(24., 24.)
                .center()
                .radius(12.)
                .cursor(rune::Cursor::Pointer)
                .hover_fill(p.hover)
                .on_press(|app: &mut ForkSyncApp| {
                    app.search.replace_text("");
                    app.state.clear_search();
                })
                .child(icon(&icons::CIRCLE_X, 14.).color(p.muted)),
        );
    }
    if hint {
        face = face.child(
            el().key("search-hint")
                .h(22.)
                .px(6.)
                .center_y()
                .border(1., p.stroke)
                .radius(6.)
                .fill(p.tile)
                .child(text("Ctrl+F").font(styles.medium(12.)).color(p.muted)),
        );
    }
    face
}

/// 36px 玻璃圆钮外壳：悬浮在空气网格上，带顶部受光描边与极轻阴影。
fn glass_circle(palette: &Palette) -> El {
    col()
        .w(CAPTION_WIDTH)
        .h(CAPTION_HEIGHT)
        .radius(18.)
        .continuous_corners()
        .center()
        .fill(palette.control)
        .border_gradient(0.75, palette.glass_rim_top, palette.glass_rim_bottom)
        .shadow(2., 10., palette.shadow)
        .no_window_drag()
        .hover_fill(palette.glass_hover)
        .press_fill(palette.glass_press)
}

fn caption_cluster(app: &ForkSyncApp, styles: &TextStyles) -> El {
    let p = styles.state.palette;
    let theme_toggle = glass_circle(&p)
        .key("theme-toggle")
        .cursor(rune::Cursor::Pointer)
        .on_press(|app: &mut ForkSyncApp| app.toggle_theme())
        .help("切换主题")
        .on_hover(|app: &mut ForkSyncApp| app.start_icon("theme-toggle", false))
        .child(widgets::moving_icon_drawn(
            app,
            "theme-toggle",
            &icons::CONTRAST,
            p.ink,
            17.,
        ));
    let minimize = glass_circle(&p)
        .key("caption-min")
        .cursor(rune::Cursor::Pointer)
        .on_press(|_app: &mut ForkSyncApp, tx: &mut rune::Tx| tx.minimize())
        .child(
            icon(&icons::WINDOW_MINIMIZE, 15.)
                .color(p.ink)
                .icon_one_color(),
        );
    let maximize = glass_circle(&p)
        .key("caption-max")
        .cursor(rune::Cursor::Pointer)
        .on_press(|_app: &mut ForkSyncApp, tx: &mut rune::Tx| tx.toggle_maximized())
        .child(
            icon(
                if app.maximized {
                    &icons::WINDOW_RESTORE
                } else {
                    &icons::WINDOW_MAXIMIZE
                },
                15.,
            )
            .color(p.ink)
            .icon_one_color(),
        );
    let close = glass_circle(&p)
        .key("caption-close")
        .cursor(rune::Cursor::Pointer)
        .hover_fill(p.ember)
        .press_fill(theme::mix(p.ember, p.on_danger, 0.12))
        .hover_group()
        .on_press(|_app: &mut ForkSyncApp, tx: &mut rune::Tx| tx.close_window())
        .child(
            el().size(15., 15.)
                .child(
                    icon(&icons::WINDOW_CLOSE, 15.)
                        .color(p.ink)
                        .icon_one_color()
                        .group_opacity(1., 0.),
                )
                .child(
                    icon(&icons::WINDOW_CLOSE, 15.)
                        .pin(Some(0.), Some(0.), Some(0.), Some(0.))
                        .color(p.on_danger)
                        .icon_one_color()
                        .group_opacity(0., 1.),
                ),
        );

    row()
        .pr(CAPTION_RIGHT_MARGIN)
        .gap(10.)
        .center_y()
        .child(theme_toggle)
        .child(
            row()
                .gap(CAPTION_GAP)
                .center_y()
                .child(minimize)
                .child(maximize)
                .child(close),
        )
}

/// 透明的窗口拖拽热区：供调试或覆盖层复用。
#[allow(dead_code)]
fn transparent() -> Color {
    Color::TRANSPARENT
}

/// 让 `el()` 的未使用告警保持安静（本文件只在需要时用 col/row 组合）。
#[allow(dead_code)]
fn _unused(_: El) {}
