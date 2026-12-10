//! 与 GPUI 端完全相同的 Lucide 图标（同一份 SVG 路径与 2px 描边），
//! 避免用近似图标破坏 1:1 视觉。

use rune::{Color, El, Icon, icon};

macro_rules! icons {
    ($($name:ident => $file:literal),* $(,)?) => {
        $(
            pub static $name: Icon = Icon::svg(
                stringify!($name),
                include_str!(concat!("../resources/icons/", $file)),
            );
        )*
    };
}

icons! {
    GIT_FORK => "git-fork.svg",
    REFRESH_CW => "refresh-cw.svg",
    SEARCH => "search.svg",
    KEY_ROUND => "key-round.svg",
    SETTINGS => "settings.svg",
    MENU => "menu.svg",
    PANEL_RIGHT => "panel-right.svg",
    EYE => "eye.svg",
    EYE_OFF => "eye-off.svg",
    PENCIL => "pencil.svg",
    TRASH => "trash.svg",
    CHECK => "check.svg",
    INFO => "info.svg",
    CIRCLE_CHECK => "circle-check.svg",
    CIRCLE_X => "circle-x.svg",
    WINDOW_MINIMIZE => "window-minimize.svg",
    WINDOW_MAXIMIZE => "window-maximize.svg",
    WINDOW_RESTORE => "window-restore.svg",
    WINDOW_CLOSE => "window-close.svg",
    CHEVRON_DOWN => "chevron-down.svg",
    CHEVRON_UP => "chevron-up.svg",
    CHEVRON_RIGHT => "chevron-right.svg",
    SQUARE_ARROW_OUT_UP_RIGHT => "square-arrow-out-up-right.svg",
    BOOK => "book.svg",
    LIST => "list.svg",
    ARROW_UP => "arrow-up.svg",
    ARROW_DOWN => "arrow-down.svg",
    CIRCLE_ALERT => "circle-alert.svg",
    CHECK_CHECK => "check-check.svg",
    COPY => "copy.svg",
    MOVE_HORIZONTAL => "move-horizontal.svg",
    COLUMNS_3 => "columns-3.svg",
    ROTATE_CCW => "rotate-ccw.svg",
    SORT_ASCENDING => "sort-ascending.svg",
    SORT_DESCENDING => "sort-descending.svg",
    CONTRAST => "contrast.svg",
    TRIANGLE_ALERT => "triangle-alert.svg",
    INBOX => "inbox.svg",
    MONITOR => "monitor.svg",
    SUN => "sun.svg",
    MOON => "moon.svg",
}

/// 绘制一个图标。`size` 为逻辑点，与 GPUI 的 `Icon::size` 一致。
pub fn glyph(source: &'static Icon, size: f32, color: Color) -> El {
    icon(source, size).color(color)
}

/// 菜单图标使用 `gfs_state` 的枚举，这里集中映射，避免各页面各写一份。
pub fn from_menu_icon(icon: gfs_state::icon_name::Icon) -> &'static Icon {
    use gfs_state::icon_name::Icon as I;
    match icon {
        I::SortAscending => &SORT_ASCENDING,
        I::SortDescending => &SORT_DESCENDING,
        I::EyeOff => &EYE_OFF,
        I::MoveHorizontal => &MOVE_HORIZONTAL,
        I::Columns3 => &COLUMNS_3,
        I::RotateCcw => &ROTATE_CCW,
        I::PanelRight => &PANEL_RIGHT,
        I::SquareArrowOutUpRight => &SQUARE_ARROW_OUT_UP_RIGHT,
        I::Copy => &COPY,
        I::RefreshCw => &REFRESH_CW,
        I::Check => &CHECK,
        I::CheckCheck => &CHECK_CHECK,
        I::GitFork => &GIT_FORK,
        _ => &CHECK,
    }
}
