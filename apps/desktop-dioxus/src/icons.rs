use std::time::Instant;

use dioxus_native::prelude::*;
use gfs_state::{MotionKind, icon_name::Icon};

use crate::app::AppModel;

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
pub fn IconView(
    icon: Icon,
    size: f32,
    color: String,
    /// 仅按钮/导航/分段等交互图标启用；普通装饰图标保持零帧开销。
    #[props(default = false)]
    motion: bool,
    /// 父控件的悬停代数；变化时让图标在控件整体被悬停时播放一次动效。
    #[props(default)]
    trigger: Option<u64>,
) -> Element {
    let markup = markup(icon, size, &color);
    if motion {
        rsx! {
            MotionIcon { icon, size, markup, trigger }
        }
    } else {
        rsx! {
            div {
                style: "width:{size}px;height:{size}px;display:flex;align-items:center;justify-content:center;flex:0 0 auto;",
                dangerous_inner_html: "{markup}",
            }
        }
    }
}

/// 图标悬浮动效：按 `gfs-state` 的 MotionKind 逐帧写入 transform/opacity。
/// 播放来源有二：控件整体悬停（父级 `trigger`）或图标自身悬停；图标被替换
/// 时播放一次入场动效。只在播放期间订阅帧时钟，静止后不再逐帧重绘。
#[component]
fn MotionIcon(
    icon: Icon,
    size: f32,
    markup: String,
    #[props(default)] trigger: Option<u64>,
) -> Element {
    let model = use_context::<AppModel>();
    let mut play = use_signal(|| None::<(MotionKind, Instant)>);
    let mut last_trigger = use_signal(|| trigger.unwrap_or(0));
    let mut last_icon = use_signal(|| icon);
    let now = Instant::now();
    let mut restart = None;
    if let Some(tick) = trigger
        && tick != last_trigger()
    {
        last_trigger.set(tick);
        restart = Some((icon.motion(), now));
    }
    if last_icon() != icon {
        last_icon.set(icon);
        if restart.is_none() {
            restart = Some((MotionKind::Enter, now));
        }
    }
    if let Some(started) = restart {
        play.set(Some(started));
        if !model.reduce_motion {
            model.start_animation(started.0.duration_ms() + 16);
        }
    }
    let mut transform = String::new();
    if !model.reduce_motion
        && let Some((kind, started)) = play()
    {
        let duration = kind.duration_ms().max(1) as f32 / 1000.0;
        let elapsed = now.saturating_duration_since(started).as_secs_f32();
        if elapsed < duration {
            // 仅播放期间订阅帧时钟，结束后自动退订。
            let _ = (model.frame)();
            let pose = kind.pose(elapsed / duration);
            transform = format!(
                "transform:translate({:.2}px,{:.2}px) rotate({:.4}rad) scale({:.4},{:.4});opacity:{:.3};transform-origin:center;",
                pose.shift.0, pose.shift.1, pose.turn, pose.scale.0, pose.scale.1, pose.alpha
            );
        }
    }
    let enter_model = model.clone();
    let mut hover_play = play;
    // 控件整体悬停已负责触发时，图标自身的 mouseenter 不再重复播放。
    let own_hover = trigger.is_none();
    rsx! {
        div {
            style: "width:{size}px;height:{size}px;display:flex;align-items:center;justify-content:center;flex:0 0 auto;{transform}",
            onmouseenter: move |_| {
                if !own_hover || enter_model.reduce_motion {
                    return;
                }
                let started = (icon.motion(), Instant::now());
                hover_play.set(Some(started));
                enter_model.start_animation(started.0.duration_ms() + 16);
            },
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
