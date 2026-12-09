//! The phone shell: a safe-area-aware top bar, the bottom tab bar and the
//! page surface between them. The desktop shell (titlebar + nav rail +
//! statusbar) is only built where nsh reports a desktop backend.

use nsh_core::prelude::*;

use gfs_settings::Page;

use crate::icons;
use crate::store::Store;
use crate::theme::Palette;

const TOPBAR_HEIGHT: f32 = 52.;
const TABBAR_HEIGHT: f32 = 56.;

pub fn shell(store: Store, palette: Palette, page: Page, content: View) -> View {
    let page_name = match page {
        Page::Repos => "仓库",
        Page::Tokens => "令牌",
        Page::Settings => "设置",
    };
    view()
        .size_full()
        .flex()
        .flex_col()
        .bg(palette.background)
        .child(topbar(store.clone(), palette, page_name))
        .child(view().flex_1().min_h(px(0.)).child(content))
        .child(tabbar(store, palette, page))
}

fn topbar(store: Store, palette: Palette, page_name: &'static str) -> View {
    let toggle_store = store;
    view()
        .flex_shrink_0()
        .pt_safe_area()
        .bg(palette.surface)
        .border_b_1()
        .border_color(palette.stroke)
        .child(
            view()
                .h(px(TOPBAR_HEIGHT))
                .flex()
                .items_center()
                .gap(px(9.))
                .px(px(14.))
                .child(icons::icon(icons::git_fork(), 22., palette.accent))
                .child(
                    text("GitHub Fork 同步")
                        .whitespace_nowrap()
                        .text_size(palette.font(15.))
                        .font_weight(FontWeight::NORMAL),
                )
                .child(
                    text(page_name)
                        .whitespace_nowrap()
                        .text_size(palette.font(12.))
                        .text_color(palette.muted),
                )
                .child(view().flex_1())
                .child(
                    view()
                        .w(px(40.))
                        .h(px(40.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(6.))
                        .cursor_pointer()
                        .text_color(palette.ink)
                        .active(move |style| style.bg(palette.press))
                        .on_press(move |_: &PressEvent| toggle_store.toggle_theme())
                        .child(icons::icon(icons::contrast(), 18., palette.ink)),
                ),
        )
}

fn tabbar(store: Store, palette: Palette, page: Page) -> View {
    view()
        .flex_shrink_0()
        .pb_safe_area()
        .bg(palette.surface)
        .border_t_1()
        .border_color(palette.stroke)
        .child(
            view()
                .h(px(TABBAR_HEIGHT))
                .flex()
                .items_center()
                .child(tab(
                    store.clone(),
                    &palette,
                    icons::git_fork(),
                    "仓库",
                    page == Page::Repos,
                    Page::Repos,
                ))
                .child(tab(
                    store.clone(),
                    &palette,
                    icons::key_round(),
                    "令牌",
                    page == Page::Tokens,
                    Page::Tokens,
                ))
                .child(tab(
                    store.clone(),
                    &palette,
                    icons::settings(),
                    "设置",
                    page == Page::Settings,
                    Page::Settings,
                )),
        )
}

fn tab(
    store: Store,
    palette: &Palette,
    icon_src: nsh_core::element::ImageSrc,
    label: &'static str,
    selected: bool,
    page: Page,
) -> View {
    let palette = *palette;
    let color = if selected {
        palette.accent
    } else {
        palette.muted
    };
    view()
        .flex_1()
        .h_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(3.))
        .cursor_pointer()
        .when(!selected, |this| {
            this.active(move |style| style.bg(palette.press))
        })
        .on_press(move |_: &PressEvent| store.set_page(page))
        .child(
            view()
                .h(px(26.))
                .px(px(11.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(13.))
                .when(selected, |this| this.bg(palette.accent.opacity(0.12)))
                .child(icons::icon(icon_src, 20., color)),
        )
        .child(
            text(label)
                .text_size(palette.font(10.5))
                .font_weight(FontWeight::NORMAL)
                .text_color(color),
        )
}
