//! 悬浮玻璃侧栏：26pt 玻璃面板、surface-2 胶囊选中项、底部 Token 入口与向上展开的菜单。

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
/// 展开/收起时玻璃面板距侧栏外缘的留白；面板宽度计入导航总宽，内容列宽度不变。
const PANEL_INSET: f32 = 10.;
/// 收起态 48 − 2×3 留白 − 2×3 面板内边距 = 36，与导航项同宽，选中胶囊呈正圆。
const RAIL_INSET: f32 = 3.;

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
    let inset = if app.state.nav_expanded {
        PANEL_INSET
    } else {
        RAIL_INSET
    };
    // 页面切换动画仍由 app.rs 推进；新设计用墨色胶囊替代滑动指示条，不再需要逐帧重绘。
    let _ = app.nav_anim.value(Instant::now());

    let mut items = col().w_full().gap(ITEM_GAP);
    for page in PAGES {
        items = items.child(nav_item(app, styles, page));
    }

    let content = col()
        .w_full()
        .h_full()
        .padding(if app.state.nav_expanded { 8. } else { 3. })
        .gap(ITEM_GAP)
        .child(nav_toggle(app, styles))
        .child(items)
        .child(el().grow(1.))
        .child(token_footer(app, styles));
    let panel = widgets::glass_bar(content, &p, theme::CARD_RADIUS);

    col()
        .w(width)
        .h_full()
        .pl(inset)
        .pr(inset)
        .pt(2.)
        .pb(8.)
        .child(panel)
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
        .radius(ITEM_HEIGHT / 2.)
        .continuous_corners()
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
        .radius(ITEM_HEIGHT / 2.)
        .continuous_corners()
        .cursor(rune::Cursor::Pointer)
        .on_press(move |app: &mut ForkSyncApp| app.set_page(page));
    if selected {
        // 与 GPUI 导航选中态一致：surface-2 中性底 + 发丝描边 + 墨色文字。
        item = item.fill(p.tile).border(1., p.hair);
    } else {
        item = item.hover_fill(p.hover).press_fill(p.press);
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
                .font(if selected {
                    styles.semibold(13.)
                } else {
                    styles.medium(13.)
                })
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
    let active = app.active_token_name().is_some();
    let mut footer = row()
        .key("nav-token-footer")
        .h(ITEM_HEIGHT)
        .w_full()
        .gap(10.)
        .center_y()
        .radius(ITEM_HEIGHT / 2.)
        .continuous_corners()
        .cursor(rune::Cursor::Pointer)
        .fill(p.control)
        .border_gradient(0.75, p.glass_rim_top, p.glass_rim_bottom)
        .hover_fill(p.glass_hover)
        .on_press(move |app: &mut ForkSyncApp| {
            if app.state.vault.tokens.is_empty() {
                app.set_page(gfs_settings::Page::Tokens);
            } else {
                app.state.toggle_token_menu();
            }
        })
        .child(widgets::dot(if active { p.jade } else { p.faint }, 7.));
    if expanded {
        footer = footer.px(12.).child(
            text(name.to_owned())
                .font(styles.medium(12.5))
                .color(p.ink)
                .truncate()
                .grow(1.),
        );
        if !empty {
            footer = footer.child(icon(&icons::CHEVRON_DOWN, 12.).color(p.muted));
        }
    } else {
        footer = footer.justify_center().gap(0.);
    }
    footer
}

/// 侧栏底部 Token 下拉：18pt 圆角浮层、36px 行高、当前项用 surface-2 胶囊标记。
pub fn render_token_menu(app: &ForkSyncApp, styles: &TextStyles) -> Option<El> {
    if !app.state.token_menu_open || app.state.vault.tokens.is_empty() {
        return None;
    }
    let p = styles.state.palette;
    const ROW: f32 = 36.;
    const INSET: f32 = 6.;
    const GAP: f32 = 6.;
    let height = app.state.vault.tokens.len() as f32 * (ROW + 2.) + INSET * 2. + 2.;
    let top = app.window_size.get()[1] - 12. - ITEM_HEIGHT - GAP - height;
    let width = if app.state.nav_expanded {
        theme::NAV_WIDTH
    } else {
        theme::NAV_RAIL
    };
    let active_id = app.state.vault.active().map(|token| token.id.clone());

    let mut rows = col().w_full().gap(2.);
    for token in &app.state.vault.tokens {
        let selected = active_id.as_deref() == Some(token.id.as_str());
        let id = token.id.clone();
        let mut row_el = row()
            .key(format!("token-menu-row:{}", token.id))
            .h(ROW)
            .px(10.)
            .gap(8.)
            .center_y()
            .radius(12.)
            .continuous_corners()
            .cursor(rune::Cursor::Pointer)
            .on_press(move |app: &mut ForkSyncApp| app.state.activate_token(&id));
        if selected {
            row_el = row_el.fill(p.tile).border(1., p.hair);
        } else {
            row_el = row_el.hover_fill(p.hover).press_fill(p.press);
        }
        row_el = row_el.child(
            text(token.name.clone())
                .font(if selected {
                    styles.semibold(13.)
                } else {
                    styles.medium(13.)
                })
                .color(p.ink)
                .truncate()
                .grow(1.),
        );
        if selected {
            row_el = row_el.child(icon(&icons::CHECK, 14.).color(p.ink));
        }
        rows = rows.child(row_el);
    }

    let list = col()
        .key("token-menu")
        .pin(Some(PANEL_INSET), Some(top.max(8.)), None, None)
        .w((width - PANEL_INSET * 2.).clamp(160., 280.))
        .padding(INSET)
        .border(1., p.stroke)
        .radius(18.)
        .continuous_corners()
        .fill(p.flyout_opaque())
        .shadow(8., 28., p.shadow_strong)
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
