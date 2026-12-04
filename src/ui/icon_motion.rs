//! 图标悬浮动效。
//!
//! 指针进入控件时，图标播放一次 Argus 风格的短动效（旋转、摆动、轻推、
//! 弹跳或眨眼），结束后精确回到静止姿态；只播放一次，不循环，不改变布局。
//! 系统开启“减少动态效果”时由 [`set_still`] 关闭。

use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    f32::consts::PI,
    time::{Duration, Instant},
};

use gpui_kit::assets::IconName;
use gpui_kit::component::{Icon, Sizable};
use gpui_kit::*;

use crate::theme;

/// 图标在指针进入时做什么。
#[derive(Clone, Copy, Debug, PartialEq)]
enum Motion {
    /// 从该角度转回原位（起始角度与图标自身的对称角一致，所以看起来无跳变）。
    Spin(f32),
    /// 摆出该角度再回来。
    Swing(f32),
    /// 移动该距离再回来。
    Nudge(f32, f32),
    /// 轻微放大后回落。
    Pop,
    /// 像眨眼一样压扁再弹开。
    Blink,
    /// 图标被替换时的入场：由小放大并淡入。
    Enter,
}

/// 图标在某一时刻的姿态。
#[derive(Clone, Copy, Debug, PartialEq)]
struct Pose {
    scale: (f32, f32),
    /// 顺时针，弧度。
    turn: f32,
    shift: (f32, f32),
    alpha: f32,
}

impl Pose {
    const REST: Pose = Pose {
        scale: (1., 1.),
        turn: 0.,
        shift: (0., 0.),
        alpha: 1.,
    };
}

/// 先快速出去、再缓缓回来：两端为 0，约 1/5 处达到 1。
fn there_and_back(t: f32) -> f32 {
    (PI * theme::ease_enter(t)).sin()
}

impl Motion {
    /// 按图标语义选择动效；未列出的图标统一轻微弹跳。
    fn of(icon: IconName) -> Self {
        match icon {
            IconName::RefreshCw | IconName::RotateCw | IconName::RotateCcw => Self::Spin(-360.),
            IconName::Settings => Self::Spin(-60.),
            IconName::Contrast => Self::Swing(180.),
            IconName::Eye | IconName::EyeOff | IconName::EyeClosed => Self::Blink,
            IconName::SquareArrowOutUpRight => Self::Nudge(1.5, -1.5),
            IconName::ArrowDown | IconName::ChevronDown => Self::Nudge(0., 2.),
            IconName::ArrowUp | IconName::ChevronUp => Self::Nudge(0., -2.),
            IconName::ChevronRight | IconName::Menu | IconName::PanelRight => Self::Nudge(2., 0.),
            IconName::GitFork => Self::Swing(-12.),
            IconName::Pencil | IconName::Trash => Self::Swing(-10.),
            _ => Self::Pop,
        }
    }

    fn duration(self) -> Duration {
        Duration::from_millis(match self {
            Self::Spin(degrees) if degrees.abs() >= 180. => 620,
            Self::Spin(_) => 420,
            Self::Swing(_) => 460,
            Self::Nudge(..) => 420,
            Self::Pop => 320,
            Self::Blink => 240,
            Self::Enter => 260,
        })
    }

    /// 一次播放进行到 0..1；没有播放或已结束时为 `None`。
    fn played(self, since: Option<Instant>, now: Instant) -> Option<f32> {
        let t = now.saturating_duration_since(since?).as_secs_f32() / self.duration().as_secs_f32();
        (t < 1.).then_some(t)
    }

    fn pose(self, t: f32) -> Pose {
        if t >= 1. {
            return Pose::REST;
        }
        let t = t.max(0.);
        match self {
            Self::Spin(degrees) => Pose {
                turn: degrees.to_radians() * (1. - theme::ease_move(t)),
                ..Pose::REST
            },
            Self::Swing(degrees) => Pose {
                turn: degrees.to_radians() * there_and_back(t),
                ..Pose::REST
            },
            Self::Nudge(x, y) => {
                let far = there_and_back(t);
                Pose {
                    shift: (x * far, y * far),
                    ..Pose::REST
                }
            }
            Self::Pop => {
                let scale = 1. + 0.14 * there_and_back(t);
                Pose {
                    scale: (scale, scale),
                    ..Pose::REST
                }
            }
            Self::Blink => Pose {
                scale: (1., 1. - 0.82 * (PI * t).sin()),
                ..Pose::REST
            },
            Self::Enter => {
                // 稍微超过目标尺寸再落回。
                let scale = 0.6 + 0.4 * theme::bezier(0.34, 1.56, 0.64, 1., t);
                Pose {
                    scale: (scale, scale),
                    alpha: theme::ease_out((t / 0.5).min(1.)),
                    ..Pose::REST
                }
            }
        }
    }
}

/// 一个控件的图标播放状态。
struct Play {
    plays: u64,
    /// 最近一次播放的起始时刻；播放进度以它为准。
    since: Option<Instant>,
    icon: IconName,
    /// 最近一次播放是图标被替换（入场）而不是指针进入。
    entered: bool,
}

thread_local! {
    static STILL: Cell<bool> = const { Cell::new(false) };
    static PLAYS: RefCell<HashMap<SharedString, Play>> = RefCell::new(HashMap::new());
    /// 根视图 id：悬浮回调不在布局阶段，`window.current_view()` 不可用，
    /// 由根视图渲染时记录，供探针请求重绘。
    static VIEW: Cell<Option<EntityId>> = const { Cell::new(None) };
}

/// 记录根视图 id；在根视图渲染时调用。
pub fn set_view(view: EntityId) {
    VIEW.with(|state| state.set(Some(view)));
}

/// 跟随系统的“减少动态效果”设置；在根视图每次渲染时更新。
pub fn set_still(still: bool) {
    STILL.with(|state| state.set(still));
}

/// 当前是否关闭动效。
pub fn still() -> bool {
    STILL.with(Cell::get)
}

fn icon_element(icon: IconName, color: Option<Hsla>, side: Option<Pixels>) -> Icon {
    let icon = match side {
        Some(side) => Icon::new(icon).size(side),
        None => Icon::new(icon).small(),
    };
    match color {
        Some(color) => icon.text_color(color),
        None => icon,
    }
}

/// 控件 `control` 的图标；被替换时播放入场，指针进入后按 [`Motion`] 播放一次。
/// 不传颜色时继承周围文字色。
pub fn moving_icon(
    control: &str,
    icon: IconName,
    color: Option<Hsla>,
    side: Option<Pixels>,
) -> AnyElement {
    let still = still();
    let key: SharedString = control.to_owned().into();
    let (plays, entered, since) = PLAYS.with(|all| {
        let mut all = all.borrow_mut();
        // 对话框与通知会带来大量一次性控件名：超过上限时直接清空，避免无限增长。
        if all.len() > 512 && !all.contains_key(&key) {
            all.clear();
        }
        let play = all.entry(key).or_insert_with(|| Play {
            plays: 0,
            since: None,
            icon,
            entered: false,
        });
        if play.icon != icon {
            play.icon = icon;
            if !still {
                play.plays += 1;
                play.since = Some(Instant::now());
                play.entered = true;
            }
        }
        (play.plays, play.entered, play.since)
    });
    let motion = if entered {
        Motion::Enter
    } else {
        Motion::of(icon)
    };
    let now = Instant::now();
    let Some(_since) = since.filter(|&at| !still && motion.played(Some(at), now).is_some()) else {
        return icon_element(icon, color, side).into_any_element();
    };
    // 每次播放使用新的 id，确保 `with_animation` 重新开始；姿态按播放自己的时钟推进。
    icon_element(icon, color, side)
        .with_animation(
            ElementId::NamedInteger("icon-motion".into(), plays),
            Animation::new(motion.duration()),
            move |glyph, delta| {
                let pose = motion.pose(delta);
                if pose == Pose::REST {
                    return glyph;
                }
                let glyph = glyph.transform(
                    Transformation::scale(size(pose.scale.0, pose.scale.1))
                        .with_rotation(radians(pose.turn))
                        .with_translation(point(px(pose.shift.0), px(pose.shift.1))),
                );
                match color {
                    Some(color) if pose.alpha < 1. => glyph.text_color(color.opacity(pose.alpha)),
                    _ => glyph,
                }
            },
        )
        .into_any_element()
}

/// 控件上的透明覆盖层：指针进入时让该控件的图标播放一次。
/// 覆盖层自身不改变外观，也不拦截点击（没有点击监听，事件继续冒泡）。
pub fn icon_probe(control: &str) -> Stateful<Div> {
    let control: SharedString = control.to_owned().into();
    let play_key = control.clone();
    div()
        .id(SharedString::from(format!("icon-probe:{control}")))
        .absolute()
        .inset_0()
        .hover(|style| style)
        .on_hover(move |hovered, _window, cx| {
            if !*hovered || cx.reduce_motion() {
                return;
            }
            PLAYS.with(|all| {
                if let Some(play) = all.borrow_mut().get_mut(&play_key) {
                    play.plays += 1;
                    play.since = Some(Instant::now());
                    play.entered = false;
                }
            });
            // on_hover 只改注册表，需要主动重绘一次，moving_icon 才会读到新的播放。
            if let Some(view) = VIEW.with(Cell::get) {
                cx.notify(view);
            }
        })
}

#[cfg(test)]
mod tests {
    use super::{Motion, Pose, there_and_back};

    fn rest(pose: Pose) -> bool {
        (pose.scale.0 - 1.).abs() < 1e-4
            && (pose.scale.1 - 1.).abs() < 1e-4
            && pose.turn.abs() < 1e-4
            && pose.shift.0.abs() < 1e-4
            && pose.shift.1.abs() < 1e-4
            && pose.alpha > 0.9999
    }

    #[test]
    fn every_motion_ends_on_the_icon_at_rest() {
        let all = [
            Motion::Spin(-60.),
            Motion::Spin(-360.),
            Motion::Swing(180.),
            Motion::Nudge(2., 0.),
            Motion::Pop,
            Motion::Blink,
            Motion::Enter,
        ];
        for motion in all {
            assert_eq!(motion.pose(1.), Pose::REST, "{motion:?}");
            assert_eq!(motion.pose(1.5), Pose::REST, "{motion:?}");
        }
    }

    #[test]
    fn motions_that_go_and_return_start_at_rest() {
        assert!(there_and_back(0.).abs() < 1e-5);
        assert!(there_and_back(0.2) > 0.9);
        for motion in [
            Motion::Swing(-18.),
            Motion::Nudge(2., 0.),
            Motion::Pop,
            Motion::Blink,
        ] {
            assert!(rest(motion.pose(0.)), "{motion:?}");
            assert!(!rest(motion.pose(0.1)), "{motion:?}");
        }
    }

    #[test]
    fn icons_get_the_motion_their_shape_asks_for() {
        use gpui_kit::assets::IconName;
        assert_eq!(Motion::of(IconName::RefreshCw), Motion::Spin(-360.));
        assert_eq!(Motion::of(IconName::Settings), Motion::Spin(-60.));
        assert_eq!(Motion::of(IconName::Contrast), Motion::Swing(180.));
        assert_eq!(Motion::of(IconName::Eye), Motion::Blink);
        assert_eq!(Motion::of(IconName::ArrowDown), Motion::Nudge(0., 2.));
        assert_eq!(Motion::of(IconName::List), Motion::Pop);
        // 入场由小放大：起始明显小于目标尺寸，并带淡入。
        let coming = Motion::Enter.pose(0.);
        assert!(coming.scale.0 < 0.7 && coming.alpha < 0.1);
    }
}
