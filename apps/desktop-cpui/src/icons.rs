//! Lucide 图标（24 网格、2px 描边）与窗口控制字形。
//!
//! `icons_generated.rs` 由 build.rs 从 `resources/icons/*.svg` 生成，只含
//! Move/Line/Quad/Cubic/Close 指令；运行时按尺寸缩放后用 CPUI Path 描边。

use cpui::{Color, LineCap, LineJoin, Painter, Path, Rect, Response, StrokeStyle, Ui};

use gfs_state::motion::Pose;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    ArrowDown,
    ArrowUp,
    Book,
    Check,
    CheckCheck,
    ChevronDown,
    ChevronRight,
    ChevronUp,
    CircleAlert,
    CircleCheck,
    CircleX,
    Columns3,
    Contrast,
    Copy,
    Eye,
    EyeOff,
    GitFork,
    Inbox,
    Info,
    KeyRound,
    List,
    Menu,
    Monitor,
    Moon,
    MoveHorizontal,
    PanelRight,
    Pencil,
    RefreshCw,
    RotateCcw,
    Search,
    Settings,
    SortAscending,
    SortDescending,
    SquareArrowOutUpRight,
    Sun,
    Trash,
    TriangleAlert,
}

/// 把状态机里的图标语义映射到本端 Lucide 字形；窗口控制图标单独返回。
pub fn from_state(icon: gfs_state::icon_name::Icon) -> Option<Icon> {
    use gfs_state::icon_name::Icon as S;
    Some(match icon {
        S::GitFork => Icon::GitFork,
        S::Search => Icon::Search,
        S::Contrast => Icon::Contrast,
        S::KeyRound => Icon::KeyRound,
        S::Settings => Icon::Settings,
        S::Menu => Icon::Menu,
        S::List => Icon::List,
        S::ArrowDown => Icon::ArrowDown,
        S::ArrowUp => Icon::ArrowUp,
        S::Check => Icon::Check,
        S::CircleAlert => Icon::CircleAlert,
        S::PanelRight => Icon::PanelRight,
        S::Book => Icon::Book,
        S::ChevronDown => Icon::ChevronDown,
        S::ChevronUp => Icon::ChevronUp,
        S::ChevronRight => Icon::ChevronRight,
        S::Inbox => Icon::Inbox,
        S::CheckCheck => Icon::CheckCheck,
        S::SortAscending => Icon::SortAscending,
        S::SortDescending => Icon::SortDescending,
        S::MoveHorizontal => Icon::MoveHorizontal,
        S::Columns3 => Icon::Columns3,
        S::RotateCcw => Icon::RotateCcw,
        S::Copy => Icon::Copy,
        S::SquareArrowOutUpRight => Icon::SquareArrowOutUpRight,
        S::Eye => Icon::Eye,
        S::EyeOff => Icon::EyeOff,
        S::TriangleAlert => Icon::TriangleAlert,
        S::Info => Icon::Info,
        S::CircleCheck => Icon::CircleCheck,
        S::CircleX => Icon::CircleX,
        S::Pencil => Icon::Pencil,
        S::Trash => Icon::Trash,
        S::Monitor => Icon::Monitor,
        S::Sun => Icon::Sun,
        S::Moon => Icon::Moon,
        S::RefreshCw => Icon::RefreshCw,
        S::WindowMinimize | S::WindowMaximize | S::WindowRestore | S::WindowClose => {
            return None;
        }
    })
}

pub fn window_glyph(icon: gfs_state::icon_name::Icon) -> Option<WindowGlyph> {
    use gfs_state::icon_name::Icon as S;
    Some(match icon {
        S::WindowMinimize => WindowGlyph::Minimize,
        S::WindowMaximize => WindowGlyph::Maximize,
        S::WindowRestore => WindowGlyph::Restore,
        S::WindowClose => WindowGlyph::Close,
        _ => return None,
    })
}

#[derive(Clone, Copy, Debug)]
pub enum Seg {
    Move(f32, f32),
    Line(f32, f32),
    Quad(f32, f32, f32, f32),
    Cubic(f32, f32, f32, f32, f32, f32),
    Close,
}

include!(concat!(env!("OUT_DIR"), "/icons_generated.rs"));

pub fn paint(ui: &mut Ui<'_>, icon: Icon, size: f32, color: Color) -> Response {
    ui.canvas(size, size)
        .paint(move |p| draw(p, icon, Rect::new(0.0, 0.0, size, size), color))
}

/// 在 Canvas 或表格行内直接绘制图标（不额外占用命中区域）。
pub fn draw(p: &mut Painter<'_>, icon: Icon, rect: Rect, color: Color) {
    draw_pose(p, icon, rect, color, gfs_state::motion::REST);
}

pub fn draw_pose(p: &mut Painter<'_>, icon: Icon, rect: Rect, color: Color, pose: Pose) {
    let scale = rect.w.min(rect.h) / 24.0;
    let center = (rect.x + rect.w / 2.0, rect.y + rect.h / 2.0);
    let rotate = |x: f32, y: f32| {
        let (sin, cos) = pose.turn.sin_cos();
        let (dx, dy) = (x * pose.scale.0, y * pose.scale.1);
        (
            center.0 + dx * cos - dy * sin + pose.shift.0,
            center.1 + dx * sin + dy * cos + pose.shift.1,
        )
    };
    let point = |x: f32, y: f32| {
        let local = (rect.x + x * scale - center.0, rect.y + y * scale - center.1);
        rotate(local.0, local.1)
    };
    let mut path = Path::new();
    for segment in shapes(icon) {
        match *segment {
            Seg::Move(x, y) => {
                let (x, y) = point(x, y);
                path.move_to(x, y);
            }
            Seg::Line(x, y) => {
                let (x, y) = point(x, y);
                path.line_to(x, y);
            }
            Seg::Quad(x1, y1, x, y) => {
                let (x1, y1) = point(x1, y1);
                let (x, y) = point(x, y);
                path.quad_to(x1, y1, x, y);
            }
            Seg::Cubic(x1, y1, x2, y2, x, y) => {
                let (x1, y1) = point(x1, y1);
                let (x2, y2) = point(x2, y2);
                let (x, y) = point(x, y);
                path.cubic_to(x1, y1, x2, y2, x, y);
            }
            Seg::Close => {
                path.close();
            }
        }
    }
    let width = 2.0 * scale * (pose.scale.0 + pose.scale.1) / 2.0;
    p.stroke_path(
        &path,
        StrokeStyle::new(width)
            .cap(LineCap::Round)
            .join(LineJoin::Round),
        color.alpha(color.a * pose.alpha),
    );
}

/// 窗口右上角的四个系统字形。GPUI 使用 24 网格的实心图标，
/// 这里以 1.5px 描边近似，尺寸经截图校准。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowGlyph {
    Minimize,
    Maximize,
    Restore,
    Close,
}

pub fn paint_window_glyph(
    ui: &mut Ui<'_>,
    glyph: WindowGlyph,
    size: f32,
    color: Color,
) -> Response {
    ui.canvas(size, size).paint(move |p| {
        draw_window_glyph(p, glyph, Rect::new(0.0, 0.0, size, size), color);
    })
}

/// 在已有 Painter 上直接绘制窗口控制字形。
pub fn draw_window_glyph(p: &mut Painter<'_>, glyph: WindowGlyph, rect: Rect, color: Color) {
    let scale = rect.w.min(rect.h) / 24.0;
    let ox = rect.x;
    let oy = rect.y;
    let width = 1.5 * scale;
    let mut path = Path::new();
    match glyph {
        WindowGlyph::Minimize => {
            path.move_to(ox + 6.0 * scale, oy + 12.0 * scale)
                .line_to(ox + 18.0 * scale, oy + 12.0 * scale);
        }
        WindowGlyph::Maximize => glyph_rect(&mut path, ox, oy, 5.0, 5.0, 14.0, 14.0, 2.0, scale),
        WindowGlyph::Restore => {
            glyph_rect(&mut path, ox, oy, 4.0, 8.0, 12.0, 12.0, 1.5, scale);
            path.move_to(ox + 8.0 * scale, oy + 8.0 * scale)
                .line_to(ox + 8.0 * scale, oy + 5.5 * scale)
                .quad_to(
                    ox + 8.0 * scale,
                    oy + 4.0 * scale,
                    ox + 9.5 * scale,
                    oy + 4.0 * scale,
                )
                .line_to(ox + 18.5 * scale, oy + 4.0 * scale)
                .quad_to(
                    ox + 20.0 * scale,
                    oy + 4.0 * scale,
                    ox + 20.0 * scale,
                    oy + 5.5 * scale,
                )
                .line_to(ox + 20.0 * scale, oy + 14.5 * scale)
                .quad_to(
                    ox + 20.0 * scale,
                    oy + 16.0 * scale,
                    ox + 18.5 * scale,
                    oy + 16.0 * scale,
                )
                .line_to(ox + 16.0 * scale, oy + 16.0 * scale);
        }
        WindowGlyph::Close => {
            path.move_to(ox + 6.0 * scale, oy + 6.0 * scale)
                .line_to(ox + 18.0 * scale, oy + 18.0 * scale);
            path.move_to(ox + 18.0 * scale, oy + 6.0 * scale)
                .line_to(ox + 6.0 * scale, oy + 18.0 * scale);
        }
    }
    p.stroke_path(
        &path,
        StrokeStyle::new(width)
            .cap(LineCap::Round)
            .join(LineJoin::Round),
        color,
    );
}

fn glyph_rect(
    path: &mut Path,
    ox: f32,
    oy: f32,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    r: f32,
    scale: f32,
) {
    let k = 0.552_284_75 * r;
    let (x, y, w, h, r, k) = (
        ox + x * scale,
        oy + y * scale,
        w * scale,
        h * scale,
        r * scale,
        k * scale,
    );
    path.move_to(x + r, y)
        .line_to(x + w - r, y)
        .cubic_to(x + w - r + k, y, x + w, y + r - k, x + w, y + r)
        .line_to(x + w, y + h - r)
        .cubic_to(x + w, y + h - r + k, x + w - r + k, y + h, x + w - r, y + h)
        .line_to(x + r, y + h)
        .cubic_to(x + r - k, y + h, x, y + h - r + k, x, y + h - r)
        .line_to(x, y + r)
        .cubic_to(x, y + r - k, x + r - k, y, x + r, y)
        .close();
}
