use std::time::Duration;

use gpui_kit::assets::IconName;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::{
    app::{ForkSyncApp, page_icon, page_label},
    settings::Page,
    theme::{self, Palette},
    ui::{icon_motion, widgets},
};

const PAGES: [Page; 3] = [Page::Repos, Page::Tokens, Page::Settings];
/// Argus 的导航条目：36px 行高、4px 间距。
const ITEM_HEIGHT: f32 = 36.;
const ITEM_GAP: f32 = 4.;

pub fn render(app: &ForkSyncApp, window: &mut Window, cx: &mut Context<ForkSyncApp>) -> AnyElement {
    let palette = Palette::current(cx);
    let width = if app.nav_expanded {
        theme::NAV_WIDTH
    } else {
        theme::NAV_RAIL
    };
    let selected = PAGES.iter().position(|page| *page == app.page).unwrap_or(0) as f32;
    // 选中指示条在相邻条目之间滑动（36px 行高 + 4px 间距，16px 指示条居中）。
    let indicator_top = gpui_kit::base::motion::transition(
        "nav-indicator",
        px(selected * (ITEM_HEIGHT + ITEM_GAP) + 10.),
        gpui_kit::base::motion::Transition::new(Duration::from_millis(220)),
        window,
        cx,
    );
    div()
        .w(px(width))
        .h_full()
        .flex_shrink_0()
        .flex()
        .flex_col()
        .gap(px(ITEM_GAP))
        .py(px(8.))
        .px(px(4.))
        .child(nav_toggle(app, &palette, cx))
        .child(
            div()
                .relative()
                .flex()
                .flex_col()
                .gap(px(ITEM_GAP))
                .children(PAGES.iter().map(|&page| nav_item(app, &palette, page, cx)))
                .child(
                    div()
                        .absolute()
                        .left(px(0.))
                        .top(indicator_top)
                        .w(px(3.))
                        .h(px(16.))
                        .rounded(px(2.))
                        .bg(palette.accent),
                ),
        )
        .child(div().flex_1())
        .child(token_footer(app, &palette, cx))
        .into_any_element()
}

/// 导航顶部的折叠按钮，与 Argus 一样占一个条目高度。
fn nav_toggle(app: &ForkSyncApp, palette: &Palette, cx: &mut Context<ForkSyncApp>) -> AnyElement {
    let expanded = app.nav_expanded;
    div()
        .id("nav-toggle")
        .relative()
        .h(px(ITEM_HEIGHT))
        .w_full()
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(12.))
        .rounded(px(4.))
        .cursor_pointer()
        .text_color(palette.muted)
        .when(expanded, |this| this.px(px(12.)))
        .when(!expanded, |this| this.justify_center())
        .hover(move |style| style.bg(palette.hover).text_color(palette.ink))
        .active(move |style| style.bg(palette.press).text_color(palette.muted))
        .tooltip(widgets::text_tooltip(if expanded {
            "收起导航"
        } else {
            "展开导航"
        }))
        .on_click(cx.listener(|this, _, window, cx| this.toggle_nav(window, cx)))
        .child(
            div()
                .relative()
                .flex_shrink_0()
                .child(icon_motion::moving_icon(
                    "nav-toggle",
                    IconName::Menu,
                    None,
                    None,
                )),
        )
        .child(icon_motion::icon_probe("nav-toggle"))
        .into_any_element()
}

fn nav_item(
    app: &ForkSyncApp,
    palette: &Palette,
    page: Page,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let selected = app.page == page;
    let expanded = app.nav_expanded;
    let control = SharedString::from(format!("nav-{}", page_label(page)));
    div()
        .id(control.clone())
        .relative()
        .h(px(ITEM_HEIGHT))
        .w_full()
        .flex()
        .items_center()
        .gap(px(12.))
        .rounded(px(4.))
        .cursor_pointer()
        .text_color(if selected { palette.ink } else { palette.muted })
        .when(expanded, |this| this.px(px(12.)))
        .when(!expanded, |this| this.justify_center())
        .when(selected, |this| this.bg(palette.hover_strong))
        .hover(move |style| {
            style
                .bg(if selected {
                    palette.hover_strong
                } else {
                    palette.hover
                })
                .text_color(palette.ink)
        })
        .active(move |style| style.bg(palette.press))
        .on_click(cx.listener(move |this, _, _, cx| this.set_page(page, cx)))
        .child(
            div()
                .relative()
                .flex_shrink_0()
                .child(icon_motion::moving_icon(
                    &control,
                    page_icon(page),
                    None,
                    None,
                )),
        )
        .when(expanded, |this| {
            this.child(
                div()
                    .whitespace_nowrap()
                    .text_size(theme::font(13.))
                    .font_weight(theme::LABEL_WEIGHT)
                    .child(page_label(page)),
            )
        })
        .child(icon_motion::icon_probe(&control))
        .into_any_element()
}

fn token_footer(app: &ForkSyncApp, palette: &Palette, cx: &mut Context<ForkSyncApp>) -> AnyElement {
    let name = app.active_token_name().unwrap_or("未选择 Token");
    let expanded = app.nav_expanded;
    div()
        .id("nav-token-footer")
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
        .hover(move |style| style.bg(palette.hover))
        .on_click(cx.listener(|this, _, _, cx| this.set_page(Page::Tokens, cx)))
        .child(widgets::dot(
            if app.active_token_name().is_some() {
                palette.success
            } else {
                palette.faint
            },
            7.,
        ))
        .when(expanded, |this| {
            this.child(
                div()
                    .min_w_0()
                    .flex_1()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .text_size(theme::font(12.5))
                    .text_color(palette.muted)
                    .child(name.to_owned()),
            )
        })
        .into_any_element()
}
