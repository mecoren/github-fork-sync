//! The left navigation: 36px items, the sliding accent indicator, the
//! current-token footer and its popup list.

use nsh_core::element::ImageSrc;
use nsh_core::prelude::*;

use crate::icons;
use crate::store::Store;
use crate::theme::{self, Palette};
use crate::ui::icon_motion::{self, Motion};
use crate::ui::widgets;

const ITEM_HEIGHT: f32 = 36.;
const ITEM_GAP: f32 = 4.;
const ROW: f32 = 32.;
const INSET: f32 = 4.;

pub fn render(store: Store, palette: Palette) -> View {
    let (expanded, page, active_token, tokens_empty) = {
        let state = store.state.borrow();
        (
            state.nav_expanded,
            state.page,
            state.active_token_name().map(ToOwned::to_owned),
            state.vault.tokens.is_empty(),
        )
    };
    let width = if expanded {
        theme::NAV_WIDTH
    } else {
        theme::NAV_RAIL
    };
    let selected = match page {
        gfs_settings::Page::Repos => 0.,
        gfs_settings::Page::Tokens => 1.,
        gfs_settings::Page::Settings => 2.,
    };
    let mut nav = view()
        .w(px(width))
        .h_full()
        .test_id("nav")
        .flex_shrink_0()
        .flex()
        .flex_col()
        .gap(px(ITEM_GAP))
        .py(px(8.))
        .px(px(4.))
        .child(toggle(store.clone(), &palette, expanded));
    let items = view()
        .relative()
        .flex()
        .flex_col()
        .gap(px(ITEM_GAP))
        .child(item(
            store.clone(),
            &palette,
            expanded,
            gfs_settings::Page::Repos,
        ))
        .child(item(
            store.clone(),
            &palette,
            expanded,
            gfs_settings::Page::Tokens,
        ))
        .child(item(
            store.clone(),
            &palette,
            expanded,
            gfs_settings::Page::Settings,
        ))
        .child(
            view()
                .absolute()
                .left(px(0.))
                .top(px(selected * (ITEM_HEIGHT + ITEM_GAP) + 10.))
                .w(px(3.))
                .h(px(16.))
                .rounded(px(2.))
                .bg(palette.accent),
        );
    nav = nav.child(items).child(view().flex_1()).child(footer(
        store,
        &palette,
        expanded,
        active_token,
        tokens_empty,
    ));
    nav
}

fn toggle(store: Store, palette: &Palette, expanded: bool) -> View {
    let palette = *palette;
    let toggle_store = store.clone();
    view()
        .relative()
        .h(px(ITEM_HEIGHT))
        .w_full()
        .test_id("nav-toggle")
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(12.))
        .rounded(px(4.))
        .cursor_pointer()
        .text_color(palette.muted)
        .when(expanded, |this| this.px(px(12.)))
        .when(!expanded, |this| this.justify_center())
        .hover(move |s| s.bg(palette.hover).text_color(palette.ink))
        .active(move |s| s.bg(palette.press).text_color(palette.muted))
        .on_mouse_enter(move |_: &MouseEvent| {
            icon_motion::play("nav-toggle", Motion::Nudge(2., 0.))
        })
        .on_press(move |_: &PressEvent| toggle_store.mutate(|state| state.toggle_nav()))
        .child(icon_motion::moving_icon(
            "nav-toggle",
            icons::menu(),
            16.,
            None,
            Motion::Nudge(2., 0.),
        ))
}

fn item(store: Store, palette: &Palette, expanded: bool, page: gfs_settings::Page) -> View {
    let palette = *palette;
    let selected = store.state.borrow().page == page;
    let (icon_src, label, control, motion): (ImageSrc, &str, &str, Motion) = match page {
        gfs_settings::Page::Repos => (icons::git_fork(), "仓库", "nav-repos", Motion::Swing(-12.)),
        gfs_settings::Page::Tokens => (icons::key_round(), "令牌", "nav-tokens", Motion::Pop),
        gfs_settings::Page::Settings => (
            icons::settings(),
            "设置",
            "nav-settings",
            Motion::Spin(-60.),
        ),
    };
    let item_store = store.clone();
    let mut item = view()
        .relative()
        .h(px(ITEM_HEIGHT))
        .w_full()
        .test_id(control)
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(12.))
        .rounded(px(4.))
        .cursor_pointer()
        .text_color(if selected { palette.ink } else { palette.muted })
        .when(expanded, |this| this.px(px(12.)))
        .when(!expanded, |this| this.justify_center())
        .bg(if selected {
            palette.hover_strong
        } else {
            Hsla::from(nsh_core::color::rgba(0x00000000))
        })
        .hover(move |s| {
            s.bg(if selected {
                palette.hover_strong
            } else {
                palette.hover
            })
            .text_color(palette.ink)
        })
        .active(move |s| s.bg(palette.press))
        .on_mouse_enter(move |_: &MouseEvent| icon_motion::play(control, motion))
        .on_press(move |_: &PressEvent| item_store.set_page(page))
        .child(icon_motion::moving_icon(
            control, icon_src, 16., None, motion,
        ));
    if expanded {
        item = item.child(
            text(label)
                .whitespace_nowrap()
                .text_size(palette.font(13.))
                .font_weight(FontWeight::NORMAL),
        );
    }
    item
}

fn footer(
    store: Store,
    palette: &Palette,
    expanded: bool,
    active_token: Option<String>,
    tokens_empty: bool,
) -> View {
    let palette = *palette;
    let click_store = store.clone();
    let mut footer = view()
        .h(px(ITEM_HEIGHT))
        .w_full()
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(12.))
        .rounded(px(4.))
        .cursor_pointer()
        .when(expanded, |this| this.px(px(12.)))
        .when(!expanded, |this| this.justify_center())
        .hover(move |s| s.bg(palette.hover))
        .on_press(move |_: &PressEvent| {
            if tokens_empty {
                click_store.set_page(gfs_settings::Page::Tokens);
            } else {
                click_store.toggle_token_menu();
            }
        })
        .child(widgets::dot(
            if active_token.is_some() {
                palette.success
            } else {
                palette.faint
            },
            7.,
        ));
    if expanded {
        footer = footer
            .child(
                text(active_token.unwrap_or_else(|| "未选择 Token".to_owned()))
                    .min_w(px(0.))
                    .flex_1()
                    .overflow_hidden()
                    .truncate()
                    .text_size(palette.font(12.5))
                    .text_color(palette.muted),
            )
            .child(when(
                move || !tokens_empty,
                move || icons::icon(icons::chevron_down(), 12., palette.faint),
            ));
    }
    footer
}

/// The token list above the footer, on a full-window click-away layer.
pub fn token_menu(store: Store, palette: Palette) -> View {
    let (tokens, active_id, expanded) = {
        let state = store.state.borrow();
        (
            state.vault.tokens.clone(),
            state.vault.active_id.clone(),
            state.nav_expanded,
        )
    };
    let viewport = store.viewport.get_untracked();
    let height = tokens.len() as f32 * ROW + INSET * 2. + 2.;
    let top = viewport.1 - 8. - ITEM_HEIGHT - ITEM_GAP - height;
    let width = if expanded {
        theme::NAV_WIDTH
    } else {
        theme::NAV_RAIL
    };
    let close_store = store.clone();
    let mut panel = view()
        .absolute()
        .left(px(4.))
        .top(px(top))
        .min_w(px(width - 8.))
        .max_w(px(280.))
        .p(px(INSET))
        .border_1()
        .border_color(palette.stroke_strong)
        .rounded(px(8.))
        .bg(Hsla {
            a: 1.,
            ..palette.flyout
        })
        .text_size(palette.font(13.))
        .text_color(palette.ink);
    for token in tokens {
        let id = token.id.clone();
        let selected = active_id.as_deref() == Some(token.id.as_str());
        let row_store = store.clone();
        let palette2 = palette;
        let row = view()
            .relative()
            .h(px(ROW))
            .px(px(12.))
            .flex()
            .items_center()
            .flex_shrink_0()
            .rounded(px(4.))
            .whitespace_nowrap()
            .when(selected, |this| {
                this.text_color(palette2.accent).child(
                    view()
                        .absolute()
                        .left(px(0.))
                        .top(px((ROW - 16.) / 2.))
                        .w(px(3.))
                        .h(px(16.))
                        .rounded(px(2.))
                        .bg(palette2.accent),
                )
            })
            .hover(move |s| s.bg(palette2.hover))
            .active(move |s| s.bg(palette2.press))
            .on_press(move |_: &PressEvent| row_store.activate_token(&id))
            .child(text(token.name.clone()));
        panel = panel.child(row);
    }
    view()
        .absolute()
        .inset(px(0.))
        .child(
            view()
                .absolute()
                .inset(px(0.))
                .on_press(move |_: &PressEvent| close_store.close_token_menu()),
        )
        .child(panel)
}
