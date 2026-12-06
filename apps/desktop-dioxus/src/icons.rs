use dioxus_native::prelude::*;
use gfs_app_core::icon_name::Icon;

pub fn svg(icon: Icon) -> &'static str {
    match icon {
        Icon::GitFork => include_str!("../resources/icons/git-fork.svg"),
        Icon::Search => include_str!("../resources/icons/search.svg"),
        Icon::Contrast => include_str!("../resources/icons/contrast.svg"),
        Icon::WindowMinimize => include_str!("../resources/icons/window-minimize.svg"),
        Icon::WindowMaximize => include_str!("../resources/icons/window-maximize.svg"),
        Icon::WindowRestore => include_str!("../resources/icons/window-restore.svg"),
        Icon::WindowClose => include_str!("../resources/icons/window-close.svg"),
        Icon::KeyRound => include_str!("../resources/icons/key-round.svg"),
        Icon::Settings => include_str!("../resources/icons/settings.svg"),
        Icon::Menu => include_str!("../resources/icons/menu.svg"),
        Icon::List => include_str!("../resources/icons/list.svg"),
        Icon::ArrowDown => include_str!("../resources/icons/arrow-down.svg"),
        Icon::ArrowUp => include_str!("../resources/icons/arrow-up.svg"),
        Icon::Check => include_str!("../resources/icons/check.svg"),
        Icon::CircleAlert => include_str!("../resources/icons/circle-alert.svg"),
        Icon::PanelRight => include_str!("../resources/icons/panel-right.svg"),
        Icon::Book => include_str!("../resources/icons/book.svg"),
        Icon::ChevronDown => include_str!("../resources/icons/chevron-down.svg"),
        Icon::ChevronUp => include_str!("../resources/icons/chevron-up.svg"),
        Icon::ChevronRight => include_str!("../resources/icons/chevron-right.svg"),
        Icon::Inbox => include_str!("../resources/icons/inbox.svg"),
        Icon::CheckCheck => include_str!("../resources/icons/check-check.svg"),
        Icon::SortAscending => include_str!("../resources/icons/sort-ascending.svg"),
        Icon::SortDescending => include_str!("../resources/icons/sort-descending.svg"),
        Icon::MoveHorizontal => include_str!("../resources/icons/move-horizontal.svg"),
        Icon::Columns3 => include_str!("../resources/icons/columns-3.svg"),
        Icon::RotateCcw => include_str!("../resources/icons/rotate-ccw.svg"),
        Icon::Copy => include_str!("../resources/icons/copy.svg"),
        Icon::SquareArrowOutUpRight => {
            include_str!("../resources/icons/square-arrow-out-up-right.svg")
        }
        Icon::Eye => include_str!("../resources/icons/eye.svg"),
        Icon::EyeOff => include_str!("../resources/icons/eye-off.svg"),
        Icon::TriangleAlert => include_str!("../resources/icons/triangle-alert.svg"),
        Icon::Info => include_str!("../resources/icons/info.svg"),
        Icon::CircleCheck => include_str!("../resources/icons/circle-check.svg"),
        Icon::CircleX => include_str!("../resources/icons/circle-x.svg"),
        Icon::Pencil => include_str!("../resources/icons/pencil.svg"),
        Icon::Trash => include_str!("../resources/icons/trash.svg"),
        Icon::Monitor => include_str!("../resources/icons/monitor.svg"),
        Icon::Sun => include_str!("../resources/icons/sun.svg"),
        Icon::Moon => include_str!("../resources/icons/moon.svg"),
        Icon::RefreshCw => include_str!("../resources/icons/refresh-cw.svg"),
    }
}

pub fn markup(icon: Icon, size: f32, color: &str) -> String {
    svg(icon)
        .replace("width=\"24\"", &format!("width=\"{size:.2}\""))
        .replace("height=\"24\"", &format!("height=\"{size:.2}\""))
        .replace("currentColor", color)
}

#[component]
pub fn IconView(icon: Icon, size: f32, color: String) -> Element {
    let markup = markup(icon, size, &color);
    rsx! {
        div {
            style: "width:{size}px;height:{size}px;display:flex;align-items:center;justify-content:center;flex:0 0 auto;",
            dangerous_inner_html: "{markup}",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_icon_has_svg_markup() {
        for icon in Icon::ALL {
            assert!(svg(*icon).contains("<svg"));
        }
    }

    #[test]
    fn markup_sets_size_and_color() {
        let text = markup(Icon::GitFork, 16., "#2b62ef");
        assert!(text.contains("width=\"16.00\""));
        assert!(text.contains("stroke=\"#2b62ef\""));
    }
}
