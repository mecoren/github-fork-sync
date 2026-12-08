use dioxus_native::prelude::*;
use gfs_state::{icon_name::Icon, state_table::TableMenuItem};

use crate::{app::AppModel, icons::IconView};

const WIDTH: f32 = 250.0;
const ROW: f32 = 30.0;
const INSET: f32 = 4.0;
const GAP: f32 = 10.0;
const ICON: f32 = 16.0;
const CHEVRON: f32 = 12.0;
const SUB_GAP: f32 = 4.0;

#[component]
pub fn TableMenu() -> Element {
    let model = use_context::<AppModel>();
    let _ = (model.revision)();
    let theme = model.theme();
    let palette = theme.palette;
    let Some((items, position, open_sub)) = ({
        let state = model.state.borrow();
        state
            .table_menu
            .as_ref()
            .map(|menu| (menu.items.clone(), menu.position, menu.open_sub))
    }) else {
        return rsx! {};
    };
    let viewport_width = (model.viewport_width)();
    let viewport_height = (model.viewport_height)();
    let height = menu_height(&items);
    let x = position
        .0
        .clamp(4.0, (viewport_width - WIDTH - 4.0).max(4.0));
    let y = position
        .1
        .clamp(4.0, (viewport_height - height - 4.0).max(4.0));

    let submenu = open_sub
        .and_then(|index| items.get(index))
        .filter(|item| !item.children.is_empty())
        .map(|parent| {
            let sub_height = menu_height(&parent.children);
            let sub_x = if x + WIDTH + SUB_GAP + WIDTH <= viewport_width {
                x + WIDTH + SUB_GAP
            } else {
                (x - WIDTH - SUB_GAP).max(4.0)
            };
            let sub_y = (y + item_top(&items, open_sub.unwrap_or(0)))
                .clamp(4.0, (viewport_height - sub_height - 4.0).max(4.0));
            (parent.children.clone(), sub_x, sub_y, sub_height)
        });

    let flyout = palette.flyout_opaque().css();
    let stroke_strong = palette.stroke_strong.css();
    let stroke = palette.stroke.css();
    let ink = palette.ink.css();
    let muted = palette.muted.css();
    let faint = palette.faint.css();
    let accent = palette.accent.css();
    let font = theme.font(13.0);
    let hint_font = theme.font(12.0);
    let mut backdrop_model = model.clone();
    let panel_stop = move |event: MouseEvent| event.stop_propagation();

    rsx! {
        div {
            style: "position:fixed;left:0;top:0;right:0;bottom:0;",
            onclick: move |_| backdrop_model.update(|app| app.close_table_menu()),
        }
        div {
            style: "position:fixed;left:{x}px;top:{y}px;width:{WIDTH}px;height:{height}px;padding:{INSET}px;border:1px solid {stroke_strong};border-radius:8px;background:{flyout};",
            onclick: panel_stop,
            {menu_surface(&model, &items, false, &theme, x, y)}
        }
        if let Some((sub_items, sub_x, sub_y, sub_height)) = submenu {
            div {
                style: "position:fixed;left:{sub_x}px;top:{sub_y}px;width:{WIDTH}px;height:{sub_height}px;padding:{INSET}px;border:1px solid {stroke_strong};border-radius:8px;background:{flyout};",
                onclick: move |event: MouseEvent| event.stop_propagation(),
                {menu_surface(&model, &sub_items, true, &theme, sub_x, sub_y)}
            }
        }
    }
}

fn menu_surface(
    model: &AppModel,
    items: &[TableMenuItem],
    sub: bool,
    theme: &crate::theme::ThemeState,
    _x: f32,
    _y: f32,
) -> Element {
    let palette = theme.palette;
    let ink = palette.ink.css();
    let faint = palette.faint.css();
    let stroke = palette.stroke.css();
    let accent = palette.accent.css();
    let font = theme.font(13.0);
    let hint_font = theme.font(12.0);
    let rows: Vec<Element> = items.iter().enumerate().map(|(index, item)| {
        if item.separator {
            return rsx! {
                div { style: "height:9px;display:flex;align-items:center;padding:4px 0;",
                    div { style: "height:1px;width:100%;background:{stroke};" }
                }
            };
        }
        let item = item.clone();
        let model_hover = model.clone();
        let mut model_click = model.clone();
        let color = if item.disabled { faint.clone() } else { ink.clone() };
        let glyph = if item.checked { Some(Icon::Check) } else { item.icon };
        let has_children = !item.children.is_empty();
            rsx! {
            div {
                class: "g-menu-row",
                style: "height:30px;padding:0 10px;border-radius:4px;display:flex;align-items:center;gap:10px;color:{color};font-size:{font}px;",
                onmouseenter: move |_| {
                    let mut m = model_hover.clone();
                    m.update(|app| app.table_menu_hover(index, sub));
                },
                onclick: move |_| {
                    if !item.disabled {
                        model_click.update(|app| app.table_menu_click(index, sub));
                    }
                },
                if let Some(glyph) = glyph {
                    IconView { icon: glyph, size: 16.0, color: color.clone() }
                } else {
                    div { style: "width:16px;flex:0 0 16px;" }
                }
                span { style: "flex:1;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;", "{item.label}" }
                if let Some(hint) = &item.hint {
                    span { style: "font-size:{hint_font}px;color:{faint};", "{hint}" }
                }
                if has_children {
                    IconView { icon: Icon::ChevronRight, size: 12.0, color: faint.clone() }
                }
            }
        }
    }).collect();
    rsx! { {rows.into_iter()} }
}

fn menu_height(items: &[TableMenuItem]) -> f32 {
    INSET * 2.0
        + items
            .iter()
            .map(|item| {
                if item.separator {
                    1.0 + INSET * 2.0
                } else {
                    ROW
                }
            })
            .sum::<f32>()
}

fn item_top(items: &[TableMenuItem], index: usize) -> f32 {
    INSET
        + items
            .iter()
            .take(index)
            .map(|item| {
                if item.separator {
                    1.0 + INSET * 2.0
                } else {
                    ROW
                }
            })
            .sum::<f32>()
}
