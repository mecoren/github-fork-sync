//! 图标悬浮动效的姿态计算与通用缓动曲线，与 GPUI `icon_motion.rs` / `theme.rs`
//! 的公式一致；各桌面端只需按时钟取姿态。

use std::f32::consts::PI;

use crate::icon_name::MotionKind;

/// 图标在某一时刻的姿态。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub scale: (f32, f32),
    /// 顺时针，弧度。
    pub turn: f32,
    pub shift: (f32, f32),
    pub alpha: f32,
}

pub const REST: Pose = Pose {
    scale: (1., 1.),
    turn: 0.,
    shift: (0., 0.),
    alpha: 1.,
};

/// CSS cubic-bezier 曲线在 `t` 处的取值。
pub fn bezier(x1: f32, y1: f32, x2: f32, y2: f32, t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    let curve = |a: f32, b: f32, s: f32| {
        let u = 1. - s;
        3. * u * u * s * a + 3. * u * s * s * b + s * s * s
    };
    let (mut low, mut high) = (0f32, 1f32);
    for _ in 0..24 {
        let mid = (low + high) / 2.;
        if curve(x1, x2, mid) < t {
            low = mid;
        } else {
            high = mid;
        }
    }
    curve(y1, y2, (low + high) / 2.)
}

pub fn ease_out(t: f32) -> f32 {
    bezier(0.1, 0.9, 0.2, 1., t)
}

pub fn ease_enter(t: f32) -> f32 {
    bezier(0.33, 1., 0.68, 1., t)
}

pub fn ease_move(t: f32) -> f32 {
    bezier(0.33, 0., 0.1, 1., t)
}

/// 先快速出去、再缓缓回来：两端为 0，约 1/5 处达到 1。
pub fn there_and_back(t: f32) -> f32 {
    (PI * ease_enter(t)).sin()
}

impl MotionKind {
    /// 播放进度 `t`（0..1）处的姿态；`t >= 1` 时精确回到静止姿态。
    pub fn pose(self, t: f32) -> Pose {
        if t >= 1. {
            return REST;
        }
        let t = t.max(0.);
        match self {
            Self::Spin(degrees) => Pose {
                turn: degrees.to_radians() * (1. - ease_move(t)),
                ..REST
            },
            Self::Swing(degrees) => Pose {
                turn: degrees.to_radians() * there_and_back(t),
                ..REST
            },
            Self::Nudge(x, y) => Pose {
                shift: {
                    let far = there_and_back(t);
                    (x * far, y * far)
                },
                ..REST
            },
            Self::Pop => Pose {
                scale: {
                    let scale = 1. + 0.14 * there_and_back(t);
                    (scale, scale)
                },
                ..REST
            },
            Self::Blink => Pose {
                scale: (1., 1. - 0.82 * (PI * t).sin()),
                ..REST
            },
            Self::Enter => {
                // 稍微超过目标尺寸再落回。
                let scale = 0.6 + 0.4 * bezier(0.34, 1.56, 0.64, 1., t);
                Pose {
                    scale: (scale, scale),
                    alpha: ease_out((t / 0.5).min(1.)),
                    ..REST
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
        for motion in [
            MotionKind::Spin(-60.),
            MotionKind::Spin(-360.),
            MotionKind::Swing(180.),
            MotionKind::Nudge(2., 0.),
            MotionKind::Pop,
            MotionKind::Blink,
            MotionKind::Enter,
        ] {
            assert_eq!(motion.pose(1.), REST, "{motion:?}");
            assert_eq!(motion.pose(1.5), REST, "{motion:?}");
        }
    }

    #[test]
    fn motions_that_go_and_return_start_at_rest() {
        assert!(there_and_back(0.).abs() < 1e-5);
        assert!(there_and_back(0.2) > 0.9);
        for motion in [
            MotionKind::Swing(-18.),
            MotionKind::Nudge(2., 0.),
            MotionKind::Pop,
            MotionKind::Blink,
        ] {
            assert!(rest(motion.pose(0.)), "{motion:?}");
            assert!(!rest(motion.pose(0.1)), "{motion:?}");
        }
    }
}
