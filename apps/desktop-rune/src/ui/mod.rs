//! 页面与覆盖层的 Rune 视图。

pub mod details;
pub mod dialogs;
pub mod metrics;
pub mod nav;
pub mod repo_page;
pub mod repo_table;
pub mod settings_page;
pub mod statusbar;
pub mod table_menu;
pub mod titlebar;
pub mod toasts;
pub mod tokens_page;
pub mod widgets;

use std::time::Instant;

use rune::{Color, Cx, El, col, el, row};

use crate::{app::ForkSyncApp, theme::ThemeState};

pub fn root(app: &ForkSyncApp, _cx: &mut Cx<ForkSyncApp>, t: &ThemeState, dark: bool) -> El {
    let palette = t.palette;
    let styles = crate::theme::TextStyles::new(*t);
    let now = Instant::now();
    // GPUI 的页面入场是 cubic ease-out：1 - (1 - t)^3。
    let enter = if app.icon_still.get() {
        1.
    } else {
        let t = app.page_anim.progress(now);
        1. - (1. - t).powi(3)
    };

    let page = match app.state.page {
        gfs_settings::Page::Repos => repo_page::render(app, &styles),
        gfs_settings::Page::Tokens => tokens_page::render(app, &styles),
        gfs_settings::Page::Settings => settings_page::render(app, &styles),
    };

    let pointer_cell = app.pointer_cell.clone();
    let body = row()
        .grow(1.)
        .min_h(0.)
        .child(nav::render(app, &styles))
        .child(
            col()
                .grow(1.)
                .min_w(0.)
                .min_h(0.)
                .child(
                    el().grow(1.).min_h(0.).clip_soft(0.).child(
                        el().w_full()
                            .h_full()
                            .opacity(if app.icon_still.get() {
                                1.
                            } else {
                                0.4 + 0.6 * enter
                            })
                            .offset(
                                0.,
                                if app.icon_still.get() {
                                    0.
                                } else {
                                    (1. - enter) * 6.
                                },
                            )
                            .child(page),
                    ),
                )
                .child(statusbar::render(app, &styles)),
        );

    let mut root = col()
        .key("root")
        .w_full()
        .h_full()
        .fill(if app.mica {
            Color::TRANSPARENT
        } else {
            palette.background
        })
        .on_pointer_move_any(move |event, tx| {
            pointer_cell.set([event.window_x, event.window_y]);
            tx.live_only();
        })
        .child(titlebar::render(app, &styles, dark))
        .child(body);

    if let Some(dialog) = dialogs::render(app, &styles) {
        root = root.child(dialog);
    }
    if let Some(toast) = toasts::render(app, &styles) {
        root = root.child(toast);
    }
    if let Some(menu) = nav::render_token_menu(app, &styles) {
        root = root.child(menu);
    }
    if let Some(menu) = table_menu::render(app, &styles) {
        root = root.child(menu);
    }
    root
}
