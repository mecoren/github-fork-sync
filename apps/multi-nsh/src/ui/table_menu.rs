//! The 250px table context menus, with one level of submenu.

use nsh_core::element::ImageSrc;
use nsh_core::prelude::*;

use crate::icons;
use crate::store::Store;
use crate::theme::Palette;

const ROW: f32 = 30.;
const GAP: f32 = 10.;
const ICON: f32 = 16.;
const CHEVRON: f32 = 12.;
const INSET: f32 = 4.;
const WIDTH: f32 = 250.;
const SUB_GAP: f32 = 4.;

pub fn render(store: Store, palette: Palette) -> View {
    let Some((items, open_sub, position)) = ({
        let state = store.state.borrow();
        state
            .table_menu
            .as_ref()
            .map(|menu| (menu.items.clone(), menu.open_sub, menu.position))
    }) else {
        return view();
    };
    let viewport = store.viewport.get_untracked();
    let height = menu_height(&items);
    let x = position.0.clamp(4., (viewport.0 - WIDTH - 4.).max(4.));
    let y = position.1.clamp(4., (viewport.1 - height - 4.).max(4.));
    let close_store = store.clone();
    let mut surfaces = vec![surface(store.clone(), &palette, &items, x, y, false)];
    if let Some(index) = open_sub
        && let Some(parent) = items.get(index)
        && !parent.children.is_empty()
    {
        let sub_height = menu_height(&parent.children);
        let sub_x = if x + WIDTH + SUB_GAP + WIDTH <= viewport.0 {
            x + WIDTH + SUB_GAP
        } else {
            (x - WIDTH - SUB_GAP).max(4.)
        };
        let sub_y = (y + item_top(&items, index)).clamp(4., (viewport.1 - sub_height - 4.).max(4.));
        surfaces.push(surface(
            store.clone(),
            &palette,
            &parent.children,
            sub_x,
            sub_y,
            true,
        ));
    }
    view()
        .absolute()
        .inset(px(0.))
        .child(
            view()
                .absolute()
                .inset(px(0.))
                .on_press(move |_: &PressEvent| close_store.close_table_menu()),
        )
        .children(surfaces)
}

fn surface(
    store: Store,
    palette: &Palette,
    items: &[gfs_state::TableMenuItem],
    x: f32,
    y: f32,
    sub: bool,
) -> View {
    let mut panel = view()
        .absolute()
        .left(px(x))
        .top(px(y))
        .w(px(WIDTH))
        .flex()
        .flex_col()
        .p(px(INSET))
        .border_1()
        .border_color(palette.stroke_strong)
        .rounded(px(8.))
        .bg(Hsla {
            a: 1.,
            ..palette.flyout
        })
        .text_size(palette.font(13.))
        .line_height(px(palette.font(13.).0 * 1.4))
        .whitespace_nowrap();
    for (index, item) in items.iter().enumerate() {
        if item.separator {
            panel = panel.child(
                view()
                    .h(px(1.))
                    .mx(px(-INSET))
                    .my(px(INSET))
                    .flex_shrink_0()
                    .bg(palette.stroke),
            );
            continue;
        }
        let color = if item.disabled {
            palette.faint
        } else {
            palette.ink
        };
        let glyph = if item.checked {
            Some(icons::check())
        } else {
            item.icon.map(icon_for)
        };
        let has_children = !item.children.is_empty();
        let hover_store = store.clone();
        let click_store = store.clone();
        let mut row = view()
            .flex()
            .flex_shrink_0()
            .items_center()
            .h(px(ROW))
            .px(px(GAP))
            .gap(px(GAP))
            .rounded(px(4.))
            .text_color(color)
            .when(!item.disabled, |row| {
                row.cursor_pointer()
                    .hover(move |s| s.bg(palette.hover))
                    .on_mouse_enter(move |_: &MouseEvent| hover_store.table_menu_hover(index, sub))
                    .on_press(move |_: &PressEvent| click_store.table_menu_click(index, sub))
            })
            .child(
                view()
                    .flex()
                    .flex_shrink_0()
                    .w(px(ICON))
                    .h(px(ICON))
                    .when_some(glyph, |row, glyph| {
                        row.child(icons::icon(glyph, ICON, color))
                    }),
            )
            .child(text(item.label.clone()));
        if let Some(hint) = item.hint.clone() {
            row = row.child(view().flex_1()).child(
                text(hint)
                    .text_size(palette.font(12.))
                    .text_color(palette.faint),
            );
        }
        if has_children {
            row = row.child(view().flex_1()).child(icons::icon(
                icons::chevron_right(),
                CHEVRON,
                palette.faint,
            ));
        }
        panel = panel.child(row);
    }
    panel
}

fn menu_height(items: &[gfs_state::TableMenuItem]) -> f32 {
    INSET * 2.
        + items
            .iter()
            .map(|item| if item.separator { 1. + INSET * 2. } else { ROW })
            .sum::<f32>()
}

fn item_top(items: &[gfs_state::TableMenuItem], index: usize) -> f32 {
    INSET
        + items
            .iter()
            .take(index)
            .map(|item| if item.separator { 1. + INSET * 2. } else { ROW })
            .sum::<f32>()
}

fn icon_for(icon: gfs_state::Icon) -> ImageSrc {
    use gfs_state::Icon;
    match icon {
        Icon::GitFork => icons::git_fork(),
        Icon::Search => icons::search(),
        Icon::Contrast => icons::contrast(),
        Icon::WindowMinimize => icons::window_minimize(),
        Icon::WindowMaximize => icons::window_maximize(),
        Icon::WindowRestore => icons::window_restore(),
        Icon::WindowClose => icons::window_close(),
        Icon::KeyRound => icons::key_round(),
        Icon::Settings => icons::settings(),
        Icon::Menu => icons::menu(),
        Icon::List => icons::list(),
        Icon::ArrowDown => icons::arrow_down(),
        Icon::ArrowUp => icons::arrow_up(),
        Icon::Check => icons::check(),
        Icon::CircleAlert => icons::circle_alert(),
        Icon::PanelRight => icons::panel_right(),
        Icon::Book => icons::book(),
        Icon::ChevronDown => icons::chevron_down(),
        Icon::ChevronUp => icons::chevron_up(),
        Icon::ChevronRight => icons::chevron_right(),
        Icon::Inbox => icons::inbox(),
        Icon::CheckCheck => icons::check_check(),
        Icon::SortAscending => icons::sort_ascending(),
        Icon::SortDescending => icons::sort_descending(),
        Icon::MoveHorizontal => icons::move_horizontal(),
        Icon::Columns3 => icons::columns_3(),
        Icon::RotateCcw => icons::rotate_ccw(),
        Icon::Copy => icons::copy(),
        Icon::SquareArrowOutUpRight => icons::square_arrow_out_up_right(),
        Icon::Eye => icons::eye(),
        Icon::EyeOff => icons::eye_off(),
        Icon::TriangleAlert => icons::triangle_alert(),
        Icon::Info => icons::info(),
        Icon::CircleCheck => icons::circle_check(),
        Icon::CircleX => icons::circle_x(),
        Icon::Pencil => icons::pencil(),
        Icon::Trash => icons::trash(),
        Icon::Monitor => icons::monitor(),
        Icon::Sun => icons::sun(),
        Icon::Moon => icons::moon(),
        Icon::RefreshCw => icons::refresh_cw(),
    }
}
