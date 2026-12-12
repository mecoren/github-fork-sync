//! The table context menus as miuix dropdown menus anchored at the pointer.

use nsh_core::prelude::*;

use nsh_miuix::components::dropdown_menu::{
    DropdownMenuEvent, DropdownMenuSubEvent, dropdown_menu, dropdown_menu_item,
    dropdown_menu_separator, dropdown_menu_sub, dropdown_menu_sub_trigger,
};
use nsh_miuix::foundation::icon::IconName;

use crate::store::Store;
use crate::theme::Palette;

pub fn render(store: Store, _palette: Palette) -> impl IntoElement {
    let Some((items, position)) = ({
        let state = store.state.borrow();
        state
            .table_menu
            .as_ref()
            .map(|menu| (menu.items.clone(), menu.position))
    }) else {
        return view().into_element();
    };
    let viewport = store.viewport.get_untracked();
    let x = position.0.clamp(4., (viewport.0 - 260.).max(4.));
    let y = position.1.clamp(4., (viewport.1 - 40.).max(4.));
    let close_store = store.clone();
    let mut menu = dropdown_menu()
        .trigger(view().w(px(1.)).h(px(1.)))
        .open(true)
        .placement(Placement::Bottom)
        .align(Align::Start)
        .on_open_change(move |event: &DropdownMenuEvent| {
            if let DropdownMenuEvent::OpenChange(false, _) = event {
                close_store.close_table_menu();
            }
        });
    menu = menu.children(menu_items(store.clone(), &items, false));
    view()
        .absolute()
        .left(px(x))
        .top(px(y))
        .child(menu)
        .into_element()
}

fn menu_items(store: Store, items: &[gfs_state::TableMenuItem], sub: bool) -> Vec<AnyElement> {
    let mut out = Vec::new();
    for (index, item) in items.iter().enumerate() {
        if item.separator {
            out.push(dropdown_menu_separator().into_element());
            continue;
        }
        if !item.children.is_empty() {
            let sub_children = menu_items(store.clone(), &item.children, true);
            let trigger = dropdown_menu_sub_trigger()
                .icon(icon_for_optional(item.icon))
                .child(item.label.clone());
            out.push(
                dropdown_menu_sub()
                    .trigger(trigger)
                    .on_open_change(move |_: &DropdownMenuSubEvent| {})
                    .children(sub_children)
                    .into_element(),
            );
            continue;
        }
        let click_store = store.clone();
        let mut entry = dropdown_menu_item()
            .disabled(item.disabled)
            .checked(item.checked);
        if let Some(icon) = icon_for_optional(item.icon) {
            entry = entry.icon(icon);
        }
        if let Some(hint) = &item.hint {
            entry = entry.child(format!("{}  {}", item.label, hint));
        } else {
            entry = entry.child(item.label.clone());
        }
        out.push(
            entry
                .on_select(move || click_store.table_menu_click(index, sub))
                .into_element(),
        );
    }
    out
}

fn icon_for_optional(icon: Option<gfs_state::Icon>) -> Option<IconName> {
    icon.map(icon_for)
}

fn icon_for(icon: gfs_state::Icon) -> IconName {
    use gfs_state::Icon;
    match icon {
        Icon::GitFork => IconName::new_static("Share"),
        Icon::Search => IconName::Search,
        Icon::Contrast => IconName::Theme,
        Icon::WindowMinimize => IconName::new_static("Remove1"),
        Icon::WindowMaximize => IconName::new_static("FullScreen"),
        Icon::WindowRestore => IconName::new_static("Window"),
        Icon::WindowClose => IconName::Close1,
        Icon::KeyRound => IconName::new_static("Key"),
        Icon::Settings => IconName::Settings,
        Icon::Menu => IconName::new_static("Menu"),
        Icon::List => IconName::new_static("List"),
        Icon::ArrowDown => IconName::new_static("ArrowDown"),
        Icon::ArrowUp => IconName::new_static("ArrowUp"),
        Icon::Check => IconName::Ok,
        Icon::CircleAlert => IconName::new_static("Info"),
        Icon::PanelRight => IconName::new_static("Sidebar"),
        Icon::Book => IconName::Book,
        Icon::ChevronDown => IconName::ChevronDown,
        Icon::ChevronUp => IconName::ChevronUp,
        Icon::ChevronRight => IconName::ChevronRight,
        Icon::Inbox => IconName::new_static("Inbox"),
        Icon::CheckCheck => IconName::new_static("SelectAll"),
        Icon::SortAscending => IconName::new_static("SortAscending"),
        Icon::SortDescending => IconName::new_static("SortDescending"),
        Icon::MoveHorizontal => IconName::new_static("Swap"),
        Icon::Columns3 => IconName::new_static("ViewColumn"),
        Icon::RotateCcw => IconName::Refresh,
        Icon::Copy => IconName::Copy,
        Icon::SquareArrowOutUpRight => IconName::new_static("OpenInNew"),
        Icon::Eye => IconName::new_static("Show"),
        Icon::EyeOff => IconName::new_static("Hide"),
        Icon::TriangleAlert => IconName::new_static("Warning"),
        Icon::Info => IconName::Info,
        Icon::CircleCheck => IconName::Ok,
        Icon::CircleX => IconName::Close1,
        Icon::Pencil => IconName::Edit,
        Icon::Trash => IconName::Delete,
        Icon::Monitor => IconName::Desktop,
        Icon::Sun => IconName::DisplayBrightness,
        Icon::Moon => IconName::Theme,
        Icon::RefreshCw => IconName::Refresh,
    }
}
