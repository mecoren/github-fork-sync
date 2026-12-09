//! The 48px title bar: brand and token, the search field, the theme
//! toggle, and the native 46x32 caption buttons nsh draws at the top
//! right.

use std::rc::Rc;

use nsh_core::element::input;
use nsh_core::prelude::*;

use crate::icons;
use crate::store::Store;
use crate::theme::{self, Palette};
use crate::ui::icon_motion::{self, Motion};
use crate::ui::widgets;

const CAPTION_WIDTH: f32 = 46.;
const CAPTION_HEIGHT: f32 = 32.;

pub fn render(store: Store, palette: Palette) -> View {
    let page = store.page_value();
    let center = if page == gfs_settings::Page::Repos {
        let search = search_box(store.clone(), palette, false);
        let drag_store = store.clone();
        view()
            .flex_1()
            .min_w(px(0.))
            .h_full()
            .flex()
            .items_center()
            .child(drag(store.clone()))
            .child(search)
            .child(drag(drag_store))
    } else {
        view()
            .flex_1()
            .min_w(px(0.))
            .h_full()
            .flex()
            .items_center()
            .child(drag(store.clone()))
    };
    view()
        .h(px(theme::TITLEBAR_HEIGHT))
        .flex_shrink_0()
        .flex()
        .items_center()
        .child(brand(store.clone(), palette))
        .child(center)
        .child(caption_cluster(store, palette))
}

fn drag(store: Store) -> View {
    let _ = store;
    view().flex_1().h_full().window_drag(true)
}

fn brand(store: Store, palette: Palette) -> View {
    let token_store = store.clone();
    view()
        .h_full()
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(10.))
        .pl(px(12.))
        .pr(px(4.))
        .window_drag(true)
        .child(icons::icon(icons::git_fork(), 24., palette.accent))
        .child(
            text("GitHub Fork 同步")
                .whitespace_nowrap()
                .text_size(palette.font(14.))
                .font_weight(FontWeight::NORMAL),
        )
        .child(
            text(move || {
                token_store.revision.get();
                token_store
                    .state
                    .borrow()
                    .active_token_name()
                    .unwrap_or("未选择 Token")
                    .to_owned()
            })
            .whitespace_nowrap()
            .text_size(palette.font(12.))
            .text_color(palette.muted),
        )
}

/// The titlebar's 32px search field; mobile reuses it at full width and
/// 36px (a comfortable touch height) without the Ctrl+F hint.
pub(crate) fn search_box(store: Store, palette: Palette, mobile: bool) -> View {
    let focused: Rc<dyn Fn() -> bool> = Rc::new({
        let store = store.clone();
        move || store.search_focused.get()
    });
    let filled: Rc<dyn Fn() -> bool> = Rc::new({
        let store = store.clone();
        move || {
            store.revision.get();
            !store.state.borrow().query.trim().is_empty()
        }
    });
    let icon_filled = filled.clone();
    let value_store = store.clone();
    let change_store = store.clone();
    let focus_store = store.clone();
    let blur_store = store.clone();
    let input = input()
        .value(move || {
            value_store.revision.get();
            value_store.state.borrow().query.clone()
        })
        .on_change(move |text: &str| change_store.set_query(text.to_owned()))
        .on_focus(move |_: &()| focus_store.set_search_focused(true))
        .on_blur(move |_: &()| blur_store.set_search_focused(false))
        // Ctrl+F 的 `Effect::FocusSearch` 通过这个 ref 聚焦输入框；缺了它
        // 焦点命令没有目标，快捷键看起来就像没响应。
        .element_ref(&store.search_ref)
        .h_full()
        .flex_1()
        .pl(px(0.))
        .pr(px(0.))
        .text_size(palette.font(13.))
        .text_color(palette.ink)
        .caret_color(palette.accent)
        .placeholder_color(palette.faint);
    let body = view()
        .flex()
        .items_center()
        .gap(px(9.))
        .pl(px(9.))
        .child(
            icons::icon(icons::search(), 16., palette.muted).text_color(move || {
                if icon_filled() {
                    palette.accent
                } else {
                    palette.muted
                }
            }),
        )
        .child(input);
    let face = widgets::input_face(
        &palette,
        focused.clone(),
        filled.clone(),
        Some(("搜索仓库…", 34., 12.)),
        body,
    );
    let clear_store = store.clone();
    let clear = widgets::clean_button(&palette, move || {
        clear_store.set_query(String::new());
        clear_store.clear_search();
    });
    let hint_filled = filled.clone();
    let hint_focused = focused.clone();
    let hint_filled_again = hint_filled.clone();
    let hint_focused_again = hint_focused.clone();
    let hint_store = store.clone();
    let hint_store_again = hint_store.clone();
    let hint = view()
        .absolute()
        .top(px(0.))
        .bottom(px(0.))
        .right(px(7.))
        .flex()
        .items_center()
        .child(
            text("Ctrl+F")
                .px(px(5.))
                .border_1()
                .border_color(palette.stroke_strong)
                .rounded(px(3.))
                .text_size(palette.font(11.))
                .text_color(palette.faint),
        );
    let mut field = view()
        .relative()
        .h(px(if mobile { 36. } else { CAPTION_HEIGHT }))
        .flex_shrink_0();
    if mobile {
        field = field.w_full();
    } else {
        field = field.w(move || {
            let width = hint_store.viewport.get().0;
            nsh_core::geometry::px((width * 0.3).clamp(180., 480.))
        });
    }
    field
        .child(face)
        .child(when(move || hint_filled() && !hint_focused(), {
            let clear = clear;
            move || clear.clone()
        }))
        .child(when(
            move || {
                !mobile
                    && !hint_filled_again()
                    && !hint_focused_again()
                    && hint_store_again.viewport.get().0 * 0.3 >= 330.
            },
            move || hint.clone(),
        ))
}

fn caption_cluster(store: Store, palette: Palette) -> View {
    let toggle_store = store;
    let toggle = view()
        .relative()
        .w(px(CAPTION_WIDTH))
        .h(px(CAPTION_HEIGHT))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .rounded_none()
        .text_color(palette.ink)
        .hover(move |s| s.bg(palette.control_hover))
        .active(move |s| s.bg(palette.press))
        .on_mouse_enter(move |_: &MouseEvent| {
            icon_motion::play("theme-toggle", Motion::Swing(180.))
        })
        .on_press(move |_: &PressEvent| toggle_store.toggle_theme())
        .child(icon_motion::moving_icon(
            "theme-toggle",
            icons::contrast(),
            16.,
            None,
            Motion::Swing(180.),
        ));
    view()
        .h_full()
        .flex_shrink_0()
        .flex()
        .flex_col()
        .child(
            view()
                .flex()
                .h(px(CAPTION_HEIGHT))
                .child(toggle)
                // The native caption buttons nsh draws occupy the top-right
                // 138x32; the console's theme toggle sits just left of them.
                .child(view().w(px(CAPTION_WIDTH * 3.)).h(px(CAPTION_HEIGHT))),
        )
        .child(view().w_full().flex_1().window_drag(true))
}
