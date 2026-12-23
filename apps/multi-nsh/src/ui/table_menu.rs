//! Table/row context menus rendered with nsh/base Menu and styled as dark
//! rounded capsules with hairline separators and cascading submenus.

use nsh_base::{MenuEvent, menu, menu_item, menu_separator, submenu};
use nsh_core::prelude::*;

use crate::store::Store;
use crate::theme::{self, Palette};
use crate::ui::icons::{IconName, icon};

pub fn render(store: Store, palette: Palette) -> impl IntoElement {
    let Some((items, position)) = ({
        let state = store.state.borrow();
        state
            .table_menu
            .as_ref()
            .map(|menu| (menu.items.clone(), menu.position))
    }) else {
        return view().into_element();
    };
    let p = palette;
    let viewport = store.viewport.get_untracked();
    let x = position.0.clamp(4., (viewport.0 - 260.).max(4.));
    let y = position.1.clamp(4., (viewport.1 - 40.).max(4.));
    let close_store = store.clone();
    let mut menu_element = menu()
        .trigger(view().w(px(1.)).h(px(1.)))
        .open(true)
        .placement(Placement::Bottom)
        .align(Align::Start)
        .popup_style(move |s| {
            s.p(px(6.))
                .rounded(px(p.shape.menu_radius))
                .bg(p.components.menu_bg)
                .border(px(1.))
                .border_color(p.rule)
        })
        .on_open_change(move |event: &MenuEvent| {
            if let MenuEvent::OpenChange(false, _) = event {
                close_store.close_table_menu();
            }
        });
    for element in menu_items(store.clone(), &items, false, p) {
        menu_element = menu_element.child(element);
    }
    view()
        .absolute()
        .left(px(x))
        .top(px(y))
        .child(menu_element)
        .into_element()
}

fn menu_items(
    store: Store,
    items: &[gfs_state::TableMenuItem],
    sub: bool,
    p: Palette,
) -> Vec<AnyElement> {
    let mut out = Vec::new();
    for (index, item) in items.iter().enumerate() {
        if item.separator {
            out.push(
                menu_separator()
                    .h(px(1.))
                    .my(px(4.))
                    .bg(p.rule)
                    .into_element(),
            );
            continue;
        }
        if !item.children.is_empty() {
            let sub_children = menu_items(store.clone(), &item.children, true, p);
            let trigger = menu_item()
                .disabled(item.disabled)
                .h(px(32.))
                .px(px(10.))
                .rounded(px(p.shape.menu_item_radius))
                .flex()
                .items_center()
                .gap(px(8.))
                .hover(move |s| s.bg(p.components.menu_hover))
                .child(icon_slot(item.icon, p))
                .child(
                    text(item.label.clone())
                        .flex_1()
                        .font_family(theme::SANS)
                        .text_size(p.font(12.5))
                        .text_color(if item.disabled { p.faint } else { p.ink }),
                )
                .child(icon(IconName::ChevronRight, 12., p.faint));
            let mut submenu_element = submenu().trigger(trigger);
            // 父项本身也可能携带动作（例如切换列），子菜单触发器只负责展开。
            for child in sub_children {
                submenu_element = submenu_element.child(child);
            }
            out.push(submenu_element.into_element());
            continue;
        }
        let click_store = store.clone();
        let disabled = item.disabled;
        let check_slot = if item.checked {
            view()
                .child(icon(IconName::Check, 12., p.ink))
                .into_element()
        } else {
            view().into_element()
        };
        let mut row = view().flex().items_center().gap(px(8.)).child(
            view()
                .w(px(14.))
                .h(px(14.))
                .flex()
                .items_center()
                .justify_center()
                .child(check_slot),
        );
        if let Some(icon_value) = item.icon {
            row = row.child(icon(
                icon_for(icon_value),
                14.,
                if disabled { p.faint } else { p.muted },
            ));
        }
        row = row.child(
            text(item.label.clone())
                .flex_1()
                .font_family(theme::SANS)
                .text_size(p.font(12.5))
                .text_color(if disabled { p.faint } else { p.ink })
                .whitespace_nowrap(),
        );
        if let Some(hint) = &item.hint {
            row = row.child(
                text(hint.clone())
                    .font_family(theme::MONO)
                    .text_size(p.font(10.))
                    .text_color(p.faint)
                    .whitespace_nowrap(),
            );
        }
        let checked = item.checked;
        let entry = menu_item()
            .disabled(disabled)
            .checked(move || Some(checked))
            .on_select(move || click_store.table_menu_click(index, sub))
            .h(px(32.))
            .px(px(10.))
            .rounded(px(p.shape.menu_item_radius))
            .flex()
            .items_center()
            .hover(move |s| s.bg(p.components.menu_hover))
            .child(row);
        out.push(entry.into_element());
    }
    out
}

fn icon_slot(value: Option<gfs_state::Icon>, p: Palette) -> AnyElement {
    if let Some(value) = value {
        view()
            .w(px(14.))
            .h(px(14.))
            .flex()
            .items_center()
            .justify_center()
            .child(icon(icon_for(value), 14., p.muted))
            .into_element()
    } else {
        view().w(px(14.)).h(px(14.)).flex_shrink_0().into_element()
    }
}

fn icon_for(value: gfs_state::Icon) -> IconName {
    use gfs_state::Icon;
    match value {
        Icon::GitFork => IconName::Fork,
        Icon::Search => IconName::Search,
        Icon::Contrast => IconName::Sun,
        Icon::WindowMinimize => IconName::Minus,
        Icon::WindowMaximize => IconName::Columns,
        Icon::WindowRestore => IconName::Sidebar,
        Icon::WindowClose => IconName::Close,
        Icon::KeyRound => IconName::Key,
        Icon::Settings => IconName::Settings,
        Icon::Menu => IconName::Columns,
        Icon::List => IconName::FileText,
        Icon::ArrowDown => IconName::ChevronDown,
        Icon::ArrowUp => IconName::ChevronUp,
        Icon::Check => IconName::Check,
        Icon::CircleAlert => IconName::Alert,
        Icon::PanelRight => IconName::Sidebar,
        Icon::Book => IconName::Repos,
        Icon::ChevronDown => IconName::ChevronDown,
        Icon::ChevronUp => IconName::ChevronUp,
        Icon::ChevronRight => IconName::ChevronRight,
        Icon::Inbox => IconName::FileText,
        Icon::CheckCheck => IconName::SelectAll,
        Icon::SortAscending => IconName::SortAsc,
        Icon::SortDescending => IconName::SortDesc,
        Icon::MoveHorizontal => IconName::Columns,
        Icon::Columns3 => IconName::Columns,
        Icon::RotateCcw => IconName::Refresh,
        Icon::Copy => IconName::Copy,
        Icon::SquareArrowOutUpRight => IconName::External,
        Icon::Eye => IconName::Eye,
        Icon::EyeOff => IconName::EyeOff,
        Icon::TriangleAlert => IconName::Alert,
        Icon::Info => IconName::Info,
        Icon::CircleCheck => IconName::Check,
        Icon::CircleX => IconName::Close,
        Icon::Pencil => IconName::Edit,
        Icon::Trash => IconName::Trash,
        Icon::Monitor => IconName::Monitor,
        Icon::Sun => IconName::Sun,
        Icon::Moon => IconName::Moon,
        Icon::RefreshCw => IconName::Refresh,
    }
}
