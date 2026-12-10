//! 侧边导航：184/48px、选中指示条、底部 Token 入口与向上展开的菜单。

use std::time::Instant;

use rune::{Color, El, col, el, icon, row, text};

use crate::{
    app::ForkSyncApp,
    icons,
    theme::{self, Palette, TextStyles},
    ui::widgets,
};

const ITEM_HEIGHT: f32 = 36.;
const ITEM_GAP: f32 = 4.;

const PAGES: [gfs_settings::Page; 3] = [
    gfs_settings::Page::Repos,
    gfs_settings::Page::Tokens,
    gfs_settings::Page::Settings,
];

pub fn render(app: &ForkSyncApp, styles: &TextStyles) -> El {
    let p = styles.state.palette;
    let width = if app.state.nav_expanded {
        theme::NAV_WIDTH
    } else {
        theme::NAV_RAIL
    };
    let index = app.nav_anim.value(Instant::now());
    let top = 10. + index * (ITEM_HEIGHT + ITEM_GAP);

    let mut items = col().w_full().gap(ITEM_GAP);
    for page in PAGES {
        items = items.child(nav_item(app, styles, page));
    }
    items = items.child(
        el().pin(Some(0.), Some(top), None, None)
            .w(3.)
            .h(16.)
            .radius(2.)
            .fill(p.accent),
    );

    col()
        .w(width)
        .h_full()
        .py(8.)
        .px(4.)
        .gap(ITEM_GAP)
        .child(nav_toggle(app, styles))
        .child(items)
        .child(el().grow(1.))
        .child(token_footer(app, styles))
}

fn nav_toggle(app: &ForkSyncApp, styles: &TextStyles) -> El {
    let p = styles.state.palette;
    let expanded = app.state.nav_expanded;
    let mut toggle = row()
        .key("nav-toggle")
        .h(ITEM_HEIGHT)
        .w_full()
        .gap(12.)
        .center_y()
        .radius(4.)
        .cursor(rune::Cursor::Pointer)
        .hover_fill(p.hover)
        .press_fill(p.press)
        .help(if expanded {
            "收起导航"
        } else {
            "展开导航"
        })
        .on_hover(|app: &mut ForkSyncApp| app.start_icon("nav-toggle", false))
        .on_press(|app: &mut ForkSyncApp| app.toggle_nav())
        .child(widgets::moving_icon_drawn(
            app,
            "nav-toggle",
            &icons::MENU,
            p.muted,
            16.,
        ));
    if expanded {
        toggle = toggle.px(12.);
    } else {
        toggle = toggle.justify_center();
    }
    toggle
}

fn nav_item(app: &ForkSyncApp, styles: &TextStyles, page: gfs_settings::Page) -> El {
    let p = styles.state.palette;
    let selected = app.state.page == page;
    let expanded = app.state.nav_expanded;
    let control = format!("nav-{}", crate::page_label(page));
    let glyph = match page {
        gfs_settings::Page::Repos => &icons::GIT_FORK,
        gfs_settings::Page::Tokens => &icons::KEY_ROUND,
        gfs_settings::Page::Settings => &icons::SETTINGS,
    };
    let color = if selected { p.ink } else { p.muted };
    let mut item = row()
        .key(control.clone())
        .h(ITEM_HEIGHT)
        .w_full()
        .gap(12.)
        .center_y()
        .radius(4.)
        .cursor(rune::Cursor::Pointer)
        .on_press(move |app: &mut ForkSyncApp| app.set_page(page));
    if selected {
        item = item.fill(p.hover_strong).hover_fill(p.hover_strong);
    } else {
        item = item.hover_fill(p.hover);
    }
    if expanded {
        item = item.px(12.);
    } else {
        item = item.justify_center();
    }
    let hover_control = control.clone();
    item = item
        .on_hover(move |app: &mut ForkSyncApp| app.start_icon(&hover_control, false))
        .child(widgets::moving_icon_drawn(app, &control, glyph, color, 16.));
    if expanded {
        item = item.child(
            text(crate::page_label(page).to_owned())
                .font(styles.label(13.))
                .color(color),
        );
    }
    item
}

fn token_footer(app: &ForkSyncApp, styles: &TextStyles) -> El {
    let p = styles.state.palette;
    let name = app.active_token_name().unwrap_or("未选择 Token");
    let expanded = app.state.nav_expanded;
    let empty = app.state.vault.tokens.is_empty();
    let mut footer = row()
        .key("nav-token-footer")
        .h(ITEM_HEIGHT)
        .w_full()
        .gap(12.)
        .center_y()
        .radius(4.)
        .cursor(rune::Cursor::Pointer)
        .hover_fill(p.hover)
        .on_press(move |app: &mut ForkSyncApp| {
            if app.state.vault.tokens.is_empty() {
                app.set_page(gfs_settings::Page::Tokens);
            } else {
                app.state.toggle_token_menu();
            }
        })
        .child(widgets::dot(
            if app.active_token_name().is_some() {
                p.success
            } else {
                p.faint
            },
            7.,
        ));
    if expanded {
        footer = footer.px(12.).child(
            text(name.to_owned())
                .font(styles.plain(12.5))
                .color(p.muted)
                .truncate()
                .grow(1.),
        );
        if !empty {
            footer = footer.child(icon(&icons::CHEVRON_DOWN, 12.).color(p.faint));
        }
    } else {
        footer = footer.justify_center();
    }
    footer
}

/// 侧栏底部 Token 下拉：32px 行高、4px 内边距、8px 圆角，向上展开。
pub fn render_token_menu(app: &ForkSyncApp, styles: &TextStyles) -> Option<El> {
    if !app.state.token_menu_open || app.state.vault.tokens.is_empty() {
        return None;
    }
    let p = styles.state.palette;
    const ROW: f32 = 32.;
    const INSET: f32 = 4.;
    const GAP: f32 = 4.;
    let height = app.state.vault.tokens.len() as f32 * ROW + INSET * 2. + 2.;
    let top = app.window_size.get()[1] - 8. - ITEM_HEIGHT - GAP - height;
    let width = if app.state.nav_expanded {
        theme::NAV_WIDTH
    } else {
        theme::NAV_RAIL
    };
    let active_id = app.state.vault.active().map(|token| token.id.clone());

    let mut rows = col().w_full();
    for token in &app.state.vault.tokens {
        let selected = active_id.as_deref() == Some(token.id.as_str());
        let id = token.id.clone();
        let mut row_el = row()
            .key(format!("token-menu-row:{}", token.id))
            .h(ROW)
            .px(12.)
            .center_y()
            .radius(4.)
            .cursor(rune::Cursor::Pointer)
            .hover_fill(p.hover)
            .press_fill(p.press)
            .on_press(move |app: &mut ForkSyncApp| app.state.activate_token(&id))
            .child(
                text(token.name.clone())
                    .font(styles.plain(13.))
                    .color(if selected { p.accent } else { p.ink })
                    .truncate(),
            );
        if selected {
            row_el = row_el.child(
                el().pin(Some(0.), Some((ROW - 16.) / 2.), None, None)
                    .w(3.)
                    .h(16.)
                    .radius(2.)
                    .fill(p.accent),
            );
        }
        rows = rows.child(row_el);
    }

    let list = col()
        .key("token-menu")
        .pin(Some(4.), Some(top), None, None)
        .w((width - 8.).min(280.))
        .padding(INSET)
        .border(1., p.stroke_strong)
        .radius(8.)
        .fill(p.flyout_opaque())
        .child(rows);

    Some(
        el().key("token-menu-layer")
            .pin(Some(0.), Some(0.), Some(0.), Some(0.))
            .on_press(move |app: &mut ForkSyncApp| {
                if Instant::now().saturating_duration_since(app.state.token_menu_opened_at)
                    > std::time::Duration::from_millis(80)
                {
                    app.state.close_token_menu();
                }
            })
            .child(list),
    )
}

pub fn nav_width(app: &ForkSyncApp) -> f32 {
    if app.state.nav_expanded {
        theme::NAV_WIDTH
    } else {
        theme::NAV_RAIL
    }
}

pub fn _palette(_p: &Palette) -> Color {
    Color::TRANSPARENT
}
