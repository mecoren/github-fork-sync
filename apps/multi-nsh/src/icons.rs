//! The Lucide icons the GPUI console uses, drawn as SVG with `currentColor`.

use nsh_core::element::{ImageSrc, Svg, svg};
use nsh_core::prelude::*;

macro_rules! icon_set {
    ($($name:ident => $file:literal),* $(,)?) => {
        $(
            pub fn $name() -> ImageSrc {
                static SRC: std::sync::OnceLock<ImageSrc> = std::sync::OnceLock::new();
                SRC.get_or_init(|| {
                    ImageSrc::svg_markup(include_str!(concat!("../resources/icons/", $file)))
                })
                .clone()
            }
        )*
    };
}

icon_set! {
    git_fork => "git-fork.svg",
    key_round => "key-round.svg",
    settings => "settings.svg",
    menu => "menu.svg",
    search => "search.svg",
    refresh_cw => "refresh-cw.svg",
    list => "list.svg",
    arrow_down => "arrow-down.svg",
    arrow_up => "arrow-up.svg",
    check => "check.svg",
    circle_alert => "circle-alert.svg",
    circle_check => "circle-check.svg",
    circle_x => "circle-x.svg",
    info => "info.svg",
    triangle_alert => "triangle-alert.svg",
    panel_right => "panel-right.svg",
    inbox => "inbox.svg",
    chevron_down => "chevron-down.svg",
    chevron_up => "chevron-up.svg",
    chevron_left => "chevron-left.svg",
    chevron_right => "chevron-right.svg",
    book => "book.svg",
    contrast => "contrast.svg",
    eye => "eye.svg",
    eye_off => "eye-off.svg",
    pencil => "pencil.svg",
    trash => "trash.svg",
    sort_ascending => "sort-ascending.svg",
    sort_descending => "sort-descending.svg",
    move_horizontal => "move-horizontal.svg",
    columns_3 => "columns-3.svg",
    rotate_ccw => "rotate-ccw.svg",
    copy => "copy.svg",
    check_check => "check-check.svg",
    monitor => "monitor.svg",
    sun => "sun.svg",
    moon => "moon.svg",
    square_arrow_out_up_right => "square-arrow-out-up-right.svg",
    window_minimize => "window-minimize.svg",
    window_maximize => "window-maximize.svg",
    window_restore => "window-restore.svg",
    window_close => "window-close.svg",
    x => "x.svg",
}

/// An icon of `size` points in the current text color.
pub fn icon(src: ImageSrc, size: f32, color: Hsla) -> Svg {
    svg(src)
        .size(px(size))
        .text_color(color)
        .pointer_events(PointerEvents::None)
}

/// An icon in the surrounding text color: it follows the control's hover
/// and selected colors, as GPUI's icons do.
pub fn icon_inherit(src: ImageSrc, size: f32) -> Svg {
    svg(src).size(px(size)).pointer_events(PointerEvents::None)
}
