/// 与 GPUI 端 `IconName` 对应的图标语义。只包含应用实际使用的图标；
/// 各桌面端据此选择自带的 Lucide SVG，保证两版图标字形一致。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Icon {
    GitFork,
    Search,
    Contrast,
    WindowMinimize,
    WindowMaximize,
    WindowRestore,
    WindowClose,
    KeyRound,
    Settings,
    Menu,
    List,
    ArrowDown,
    ArrowUp,
    Check,
    CircleAlert,
    PanelRight,
    Book,
    ChevronDown,
    ChevronUp,
    ChevronRight,
    Inbox,
    CheckCheck,
    SortAscending,
    SortDescending,
    MoveHorizontal,
    Columns3,
    RotateCcw,
    Copy,
    SquareArrowOutUpRight,
    Eye,
    EyeOff,
    TriangleAlert,
    Info,
    CircleCheck,
    CircleX,
    Pencil,
    Trash,
    Monitor,
    Sun,
    Moon,
    RefreshCw,
}

impl Icon {
    pub const ALL: &'static [Self] = &[
        Self::GitFork,
        Self::Search,
        Self::Contrast,
        Self::WindowMinimize,
        Self::WindowMaximize,
        Self::WindowRestore,
        Self::WindowClose,
        Self::KeyRound,
        Self::Settings,
        Self::Menu,
        Self::List,
        Self::ArrowDown,
        Self::ArrowUp,
        Self::Check,
        Self::CircleAlert,
        Self::PanelRight,
        Self::Book,
        Self::ChevronDown,
        Self::ChevronUp,
        Self::ChevronRight,
        Self::Inbox,
        Self::CheckCheck,
        Self::SortAscending,
        Self::SortDescending,
        Self::MoveHorizontal,
        Self::Columns3,
        Self::RotateCcw,
        Self::Copy,
        Self::SquareArrowOutUpRight,
        Self::Eye,
        Self::EyeOff,
        Self::TriangleAlert,
        Self::Info,
        Self::CircleCheck,
        Self::CircleX,
        Self::Pencil,
        Self::Trash,
        Self::Monitor,
        Self::Sun,
        Self::Moon,
        Self::RefreshCw,
    ];

    /// 图标在 [`Self::ALL`] 中的序号；各端把图标放进界面模型时使用。
    pub fn id(self) -> i32 {
        Self::ALL
            .iter()
            .position(|icon| *icon == self)
            .map_or(-1, |index| index as i32)
    }

    /// 按 [`Self::ALL`] 中的序号取图标；各端把序号放进界面模型后靠它还原。
    pub fn from_id(id: i32) -> Option<Self> {
        usize::try_from(id)
            .ok()
            .and_then(|index| Self::ALL.get(index))
            .copied()
    }

    pub fn asset(self) -> &'static str {
        match self {
            Self::GitFork => "git-fork.svg",
            Self::Search => "search.svg",
            Self::Contrast => "contrast.svg",
            Self::WindowMinimize => "window-minimize.svg",
            Self::WindowMaximize => "window-maximize.svg",
            Self::WindowRestore => "window-restore.svg",
            Self::WindowClose => "window-close.svg",
            Self::KeyRound => "key-round.svg",
            Self::Settings => "settings.svg",
            Self::Menu => "menu.svg",
            Self::List => "list.svg",
            Self::ArrowDown => "arrow-down.svg",
            Self::ArrowUp => "arrow-up.svg",
            Self::Check => "check.svg",
            Self::CircleAlert => "circle-alert.svg",
            Self::PanelRight => "panel-right.svg",
            Self::Book => "book.svg",
            Self::ChevronDown => "chevron-down.svg",
            Self::ChevronUp => "chevron-up.svg",
            Self::ChevronRight => "chevron-right.svg",
            Self::Inbox => "inbox.svg",
            Self::CheckCheck => "check-check.svg",
            Self::SortAscending => "sort-ascending.svg",
            Self::SortDescending => "sort-descending.svg",
            Self::MoveHorizontal => "move-horizontal.svg",
            Self::Columns3 => "columns-3.svg",
            Self::RotateCcw => "rotate-ccw.svg",
            Self::Copy => "copy.svg",
            Self::SquareArrowOutUpRight => "square-arrow-out-up-right.svg",
            Self::Eye => "eye.svg",
            Self::EyeOff => "eye-off.svg",
            Self::TriangleAlert => "triangle-alert.svg",
            Self::Info => "info.svg",
            Self::CircleCheck => "circle-check.svg",
            Self::CircleX => "circle-x.svg",
            Self::Pencil => "pencil.svg",
            Self::Trash => "trash.svg",
            Self::Monitor => "monitor.svg",
            Self::Sun => "sun.svg",
            Self::Moon => "moon.svg",
            Self::RefreshCw => "refresh-cw.svg",
        }
    }

    /// 悬浮动效语义，与 GPUI `icon_motion.rs` 的 `Motion::of` 一致。
    pub fn motion(self) -> MotionKind {
        match self {
            Self::RefreshCw | Self::RotateCcw => MotionKind::Spin(-360.),
            Self::Settings => MotionKind::Spin(-60.),
            Self::Contrast => MotionKind::Swing(180.),
            Self::Eye | Self::EyeOff => MotionKind::Blink,
            Self::SquareArrowOutUpRight => MotionKind::Nudge(1.5, -1.5),
            Self::ArrowDown | Self::ChevronDown => MotionKind::Nudge(0., 2.),
            Self::ArrowUp | Self::ChevronUp => MotionKind::Nudge(0., -2.),
            Self::ChevronRight | Self::Menu | Self::PanelRight => MotionKind::Nudge(2., 0.),
            Self::GitFork => MotionKind::Swing(-12.),
            Self::Pencil | Self::Trash => MotionKind::Swing(-10.),
            _ => MotionKind::Pop,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MotionKind {
    Spin(f32),
    Swing(f32),
    Nudge(f32, f32),
    Pop,
    Blink,
    Enter,
}

impl MotionKind {
    pub fn duration_ms(self) -> u64 {
        match self {
            Self::Spin(degrees) if degrees.abs() >= 180. => 620,
            Self::Spin(_) => 420,
            Self::Swing(_) => 460,
            Self::Nudge(..) => 420,
            Self::Pop => 320,
            Self::Blink => 240,
            Self::Enter => 260,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn motion_mapping_matches_gpui() {
        assert_eq!(Icon::RefreshCw.motion(), MotionKind::Spin(-360.));
        assert_eq!(Icon::Settings.motion(), MotionKind::Spin(-60.));
        assert_eq!(Icon::Contrast.motion(), MotionKind::Swing(180.));
        assert_eq!(Icon::Eye.motion(), MotionKind::Blink);
        assert_eq!(Icon::ArrowDown.motion(), MotionKind::Nudge(0., 2.));
        assert_eq!(Icon::List.motion(), MotionKind::Pop);
    }
}
