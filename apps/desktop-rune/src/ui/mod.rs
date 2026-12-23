//! 页面与覆盖层的 Rune 视图。根层由「空气网格底」+ 内容层 + 悬浮玻璃层组成。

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

use std::f32::consts::PI;
use std::time::Instant;

use rune::{Color, Cx, El, col, el, row};

use crate::{
    app::ForkSyncApp,
    theme::{Palette, ThemeState},
};

/// 空气网格底：冰蓝（上）、暖银（左下）、薄荷（右下）三团极低对比的光晕叠在空气底色上，
/// 让玻璃控件有可折射的色温变化；ΔL 控制在 6 以内，不抢内容。
fn air_mesh(palette: &Palette, mica: bool) -> Vec<El> {
    let k = if mica { 0.68 } else { 1.0 };
    let layer = |center: [f32; 2], radius: f32, color: Color| {
        el().pin(Some(0.), Some(0.), Some(0.), Some(0.))
            .radial_gradient(
                center,
                radius,
                [
                    (0.0, color),
                    (0.55, color.alpha(color.a * 0.28)),
                    (1.0, color.alpha(0.0)),
                ],
            )
    };
    vec![
        layer([0.03, 0.0], 660., palette.air_ice.alpha(0.88 * k)),
        layer([0.98, 1.0], 620., palette.air_mint.alpha(0.82 * k)),
        layer([0.02, 1.0], 560., palette.air_silver.alpha(0.86 * k)),
    ]
}

pub fn root(app: &ForkSyncApp, _cx: &mut Cx<ForkSyncApp>, t: &ThemeState, dark: bool) -> El {
    let palette = t.palette;
    let styles = crate::theme::TextStyles::new(*t);
    let now = Instant::now();
    // 页面入场：缓出上浮 6px 并淡入，减少动态效果时直接落位。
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

    let base = if app.mica && palette.glass_effect {
        palette.background.alpha(0.82)
    } else {
        palette.background
    };
    let mut root = col()
        .key("root")
        .w_full()
        .h_full()
        .fill(base)
        .on_pointer_move_any(move |event, tx| {
            pointer_cell.set([event.window_x, event.window_y]);
            tx.live_only();
        });
    if palette.glass_effect {
        root = root.linear_gradient(
            PI,
            [
                (
                    0.0,
                    palette.air_ice.alpha(if app.mica { 0.55 } else { 0.82 }),
                ),
                (0.38, palette.background.alpha(0.0)),
                (0.70, palette.background.alpha(0.0)),
                (
                    1.0,
                    palette.air_silver.alpha(if app.mica { 0.42 } else { 0.62 }),
                ),
            ],
        );
        for mesh in air_mesh(&palette, app.mica) {
            root = root.child(mesh);
        }
    }
    root = root.child(titlebar::render(app, &styles, dark)).child(body);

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
