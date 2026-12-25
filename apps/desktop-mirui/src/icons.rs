//! Lucide 线性图标：由 build.rs 生成路径，按 24 网格缩放后描边绘制。

use mirui::prelude::*;
use mirui::render::command::DrawCommand;
use mirui::render::paint::Paint;
use mirui::render::raster::{LineCap, LineJoin};
use mirui::types::Transform;

include!(concat!(env!("OUT_DIR"), "/icons_generated.rs"));

#[component]
#[derive(Clone, Copy, PartialEq)]
pub struct Glyph {
    #[property]
    pub icon: i32,
    #[property]
    pub stroke: i32,
}

impl Default for Glyph {
    fn default() -> Self {
        Self {
            icon: ICON_SEARCH,
            stroke: 2,
        }
    }
}

#[view(component = Glyph, name = "Glyph", priority = 70)]
fn glyph_render(glyph: component!(), theme: res!(mirui::ui::Theme), paint: paint!()) {
    let rect = paint.rect();
    let size = rect.w.min(rect.h);
    if size <= Fixed::ZERO {
        return;
    }
    let scale = size / Fixed::from_int(24);
    let transform = paint
        .transform()
        .compose(&Transform::translate(rect.x, rect.y))
        .compose(&Transform::scale(scale, scale));
    let color = paint
        .typography()
        .text_color
        .resolve_in(&theme, paint.state());
    let stroke_paint = Paint::Color(color);
    let dash: [Fixed; 0] = [];
    paint.draw(&DrawCommand::StrokePath {
        path: path(glyph.icon),
        transform,
        paint: &stroke_paint,
        width: Fixed::from_int(glyph.stroke.max(1)),
        opa: 255,
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        miter_limit: Fixed::from_int(4),
        dash: &dash,
    });
}

/// 把共享状态机的图标语义映射到生成的 Lucide 图标序号。
pub fn from_state(icon: gfs_state::Icon) -> i32 {
    use gfs_state::Icon as I;
    match icon {
        I::GitFork => ICON_GIT_FORK,
        I::Search => ICON_SEARCH,
        I::Contrast => ICON_CONTRAST,
        I::WindowMinimize => ICON_WINDOW_MINIMIZE,
        I::WindowMaximize => ICON_WINDOW_MAXIMIZE,
        I::WindowRestore => ICON_WINDOW_RESTORE,
        I::WindowClose => ICON_WINDOW_CLOSE,
        I::KeyRound => ICON_KEY_ROUND,
        I::Settings => ICON_SETTINGS,
        I::Menu => ICON_MENU,
        I::List => ICON_LIST,
        I::ArrowDown => ICON_ARROW_DOWN,
        I::ArrowUp => ICON_ARROW_UP,
        I::Check => ICON_CHECK,
        I::CircleAlert => ICON_CIRCLE_ALERT,
        I::PanelRight => ICON_PANEL_RIGHT,
        I::Book => ICON_BOOK,
        I::ChevronDown => ICON_CHEVRON_DOWN,
        I::ChevronUp => ICON_CHEVRON_UP,
        I::ChevronRight => ICON_CHEVRON_RIGHT,
        I::Inbox => ICON_INBOX,
        I::CheckCheck => ICON_CHECK_CHECK,
        I::SortAscending => ICON_SORT_ASCENDING,
        I::SortDescending => ICON_SORT_DESCENDING,
        I::MoveHorizontal => ICON_MOVE_HORIZONTAL,
        I::Columns3 => ICON_COLUMNS_3,
        I::RotateCcw => ICON_ROTATE_CCW,
        I::Copy => ICON_COPY,
        I::SquareArrowOutUpRight => ICON_SQUARE_ARROW_OUT_UP_RIGHT,
        I::Eye => ICON_EYE,
        I::EyeOff => ICON_EYE_OFF,
        I::TriangleAlert => ICON_TRIANGLE_ALERT,
        I::Info => ICON_INFO,
        I::CircleCheck => ICON_CIRCLE_CHECK,
        I::CircleX => ICON_CIRCLE_X,
        I::Pencil => ICON_PENCIL,
        I::Trash => ICON_TRASH,
        I::Monitor => ICON_MONITOR,
        I::Sun => ICON_SUN,
        I::Moon => ICON_MOON,
        I::RefreshCw => ICON_REFRESH_CW,
    }
}

pub use glyph_render::view as glyph_view;
