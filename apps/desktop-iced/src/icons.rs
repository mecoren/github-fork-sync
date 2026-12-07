use std::{collections::HashMap, sync::Mutex, sync::OnceLock};

use iced::advanced::svg::{self, Handle};
use iced::{Color, Rectangle};

/// 与 GPUI Kit 使用同一套 Lucide 图标（gpui-kit-assets 0.11）。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[allow(dead_code)]
pub enum Icon {
    GitFork,
    KeyRound,
    Settings,
    Menu,
    RefreshCw,
    List,
    ArrowDown,
    ArrowUp,
    Check,
    CircleAlert,
    PanelRight,
    Search,
    Contrast,
    WindowMinimize,
    WindowMaximize,
    WindowRestore,
    WindowClose,
    ChevronDown,
    ChevronUp,
    ChevronRight,
    SquareArrowOutUpRight,
    Eye,
    EyeOff,
    Pencil,
    Trash,
    Info,
    CircleCheck,
    CircleX,
    TriangleAlert,
    Inbox,
    Book,
    Columns3,
    Copy,
    MoveHorizontal,
    RotateCcw,
    SortAscending,
    SortDescending,
    CheckCheck,
    Monitor,
    Sun,
    Moon,
    X,
}

impl Icon {
    fn bytes(self) -> &'static [u8] {
        match self {
            Self::GitFork => include_bytes!("../resources/icons/git-fork.svg"),
            Self::KeyRound => include_bytes!("../resources/icons/key-round.svg"),
            Self::Settings => include_bytes!("../resources/icons/settings.svg"),
            Self::Menu => include_bytes!("../resources/icons/menu.svg"),
            Self::RefreshCw => include_bytes!("../resources/icons/refresh-cw.svg"),
            Self::List => include_bytes!("../resources/icons/list.svg"),
            Self::ArrowDown => include_bytes!("../resources/icons/arrow-down.svg"),
            Self::ArrowUp => include_bytes!("../resources/icons/arrow-up.svg"),
            Self::Check => include_bytes!("../resources/icons/check.svg"),
            Self::CircleAlert => include_bytes!("../resources/icons/circle-alert.svg"),
            Self::PanelRight => include_bytes!("../resources/icons/panel-right.svg"),
            Self::Search => include_bytes!("../resources/icons/search.svg"),
            Self::Contrast => include_bytes!("../resources/icons/contrast.svg"),
            Self::WindowMinimize => include_bytes!("../resources/icons/window-minimize.svg"),
            Self::WindowMaximize => include_bytes!("../resources/icons/window-maximize.svg"),
            Self::WindowRestore => include_bytes!("../resources/icons/window-restore.svg"),
            Self::WindowClose => include_bytes!("../resources/icons/window-close.svg"),
            Self::ChevronDown => include_bytes!("../resources/icons/chevron-down.svg"),
            Self::ChevronUp => include_bytes!("../resources/icons/chevron-up.svg"),
            Self::ChevronRight => include_bytes!("../resources/icons/chevron-right.svg"),
            Self::SquareArrowOutUpRight => {
                include_bytes!("../resources/icons/square-arrow-out-up-right.svg")
            }
            Self::Eye => include_bytes!("../resources/icons/eye.svg"),
            Self::EyeOff => include_bytes!("../resources/icons/eye-off.svg"),
            Self::Pencil => include_bytes!("../resources/icons/pencil.svg"),
            Self::Trash => include_bytes!("../resources/icons/trash.svg"),
            Self::Info => include_bytes!("../resources/icons/info.svg"),
            Self::CircleCheck => include_bytes!("../resources/icons/circle-check.svg"),
            Self::CircleX => include_bytes!("../resources/icons/circle-x.svg"),
            Self::TriangleAlert => include_bytes!("../resources/icons/triangle-alert.svg"),
            Self::Inbox => include_bytes!("../resources/icons/inbox.svg"),
            Self::Book => include_bytes!("../resources/icons/book.svg"),
            Self::Columns3 => include_bytes!("../resources/icons/columns-3.svg"),
            Self::Copy => include_bytes!("../resources/icons/copy.svg"),
            Self::MoveHorizontal => include_bytes!("../resources/icons/move-horizontal.svg"),
            Self::RotateCcw => include_bytes!("../resources/icons/rotate-ccw.svg"),
            Self::SortAscending => include_bytes!("../resources/icons/sort-ascending.svg"),
            Self::SortDescending => include_bytes!("../resources/icons/sort-descending.svg"),
            Self::CheckCheck => include_bytes!("../resources/icons/check-check.svg"),
            Self::Monitor => include_bytes!("../resources/icons/monitor.svg"),
            Self::Sun => include_bytes!("../resources/icons/sun.svg"),
            Self::Moon => include_bytes!("../resources/icons/moon.svg"),
            Self::X => include_bytes!("../resources/icons/x.svg"),
        }
    }

    pub fn handle(self) -> Handle {
        static HANDLES: OnceLock<Mutex<HashMap<Icon, Handle>>> = OnceLock::new();
        let handles = HANDLES.get_or_init(|| Mutex::new(HashMap::new()));
        let mut handles = handles.lock().expect("icon cache");
        handles
            .entry(self)
            .or_insert_with(|| Handle::from_memory(self.bytes()))
            .clone()
    }
}

/// 与 `gfs_state::Icon` 一一对应：状态机只产出语义图标，各端自行取资源。
impl From<gfs_state::Icon> for Icon {
    fn from(icon: gfs_state::Icon) -> Self {
        use gfs_state::Icon as StateIcon;
        match icon {
            StateIcon::GitFork => Self::GitFork,
            StateIcon::KeyRound => Self::KeyRound,
            StateIcon::Settings => Self::Settings,
            StateIcon::Menu => Self::Menu,
            StateIcon::RefreshCw => Self::RefreshCw,
            StateIcon::List => Self::List,
            StateIcon::ArrowDown => Self::ArrowDown,
            StateIcon::ArrowUp => Self::ArrowUp,
            StateIcon::Check => Self::Check,
            StateIcon::CircleAlert => Self::CircleAlert,
            StateIcon::PanelRight => Self::PanelRight,
            StateIcon::Search => Self::Search,
            StateIcon::Contrast => Self::Contrast,
            StateIcon::WindowMinimize => Self::WindowMinimize,
            StateIcon::WindowMaximize => Self::WindowMaximize,
            StateIcon::WindowRestore => Self::WindowRestore,
            StateIcon::WindowClose => Self::WindowClose,
            StateIcon::ChevronDown => Self::ChevronDown,
            StateIcon::ChevronUp => Self::ChevronUp,
            StateIcon::ChevronRight => Self::ChevronRight,
            StateIcon::SquareArrowOutUpRight => Self::SquareArrowOutUpRight,
            StateIcon::Eye => Self::Eye,
            StateIcon::EyeOff => Self::EyeOff,
            StateIcon::Pencil => Self::Pencil,
            StateIcon::Trash => Self::Trash,
            StateIcon::Info => Self::Info,
            StateIcon::CircleCheck => Self::CircleCheck,
            StateIcon::CircleX => Self::CircleX,
            StateIcon::TriangleAlert => Self::TriangleAlert,
            StateIcon::Inbox => Self::Inbox,
            StateIcon::Book => Self::Book,
            StateIcon::Columns3 => Self::Columns3,
            StateIcon::Copy => Self::Copy,
            StateIcon::MoveHorizontal => Self::MoveHorizontal,
            StateIcon::RotateCcw => Self::RotateCcw,
            StateIcon::SortAscending => Self::SortAscending,
            StateIcon::SortDescending => Self::SortDescending,
            StateIcon::CheckCheck => Self::CheckCheck,
            StateIcon::Monitor => Self::Monitor,
            StateIcon::Sun => Self::Sun,
            StateIcon::Moon => Self::Moon,
        }
    }
}

/// 自定义 widget 中直接绘制图标；颜色过滤与 SVG widget 的 `Style::color` 一致。
pub fn draw(
    renderer: &mut iced::Renderer,
    icon: Icon,
    bounds: Rectangle,
    color: Color,
    clip: Rectangle,
) {
    use iced::advanced::svg::Renderer as _;
    renderer.draw_svg(
        svg::Svg {
            handle: icon.handle(),
            color: Some(color),
            rotation: iced::Radians(0.0),
            opacity: 1.,
        },
        bounds,
        clip,
    );
}
