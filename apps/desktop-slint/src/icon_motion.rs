//! 图标悬浮动效的播放登记与时间推进。
//!
//! 与 GPUI 的行为一致：指针进入控件时按图标语义播放一次短动效（旋转、摆动、
//! 轻推、弹跳或眨眼），图标被替换时播放「由小放大并淡入」的入场；同一时刻
//! Slint 只展示一个播放中的图标（界面快照里只有一组姿态属性）。系统开启
//! 「减少动态效果」时整体关闭。

use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};

use gfs_state::icon_name::{Icon, MotionKind};
use gfs_state::motion::Pose;

struct Play {
    icon: Icon,
    since: Option<Instant>,
    /// 最近一次播放是图标被替换（入场）而不是指针进入。
    entered: bool,
}

#[derive(Default)]
pub struct Registry {
    still: bool,
    plays: HashMap<String, Play>,
    hovered: HashSet<String>,
}

/// 正在播放的图标：控件名与当前姿态。
pub struct Playing {
    pub key: String,
    pub pose: Pose,
}

impl Registry {
    pub fn set_still(&mut self, still: bool) {
        self.still = still;
        if still {
            self.plays.clear();
        }
    }

    /// 指针进入/离开控件；进入时（同一次停留只触发一次）开始播放。
    pub fn hover(&mut self, control: &str, icon: Icon, hovered: bool) {
        if hovered {
            if self.hovered.insert(control.to_owned()) && !self.still {
                self.start(control, icon, false);
            }
        } else {
            self.hovered.remove(control);
        }
    }

    /// 图标被替换：播放入场。
    pub fn enter(&mut self, control: &str, icon: Icon) {
        if !control.is_empty() && !self.still {
            self.start(control, icon, true);
        }
    }

    fn start(&mut self, control: &str, icon: Icon, entered: bool) {
        let play = self.plays.entry(control.to_owned()).or_insert(Play {
            icon,
            since: None,
            entered,
        });
        play.icon = icon;
        play.entered = entered;
        play.since = Some(Instant::now());
    }

    /// 仍在播放的图标姿态；多个播放重叠时取最近开始的那个。
    pub fn playing(&self, now: Instant) -> Option<Playing> {
        if self.still {
            return None;
        }
        let mut best: Option<(&String, MotionKind, f32)> = None;
        for (key, play) in &self.plays {
            let Some(since) = play.since else { continue };
            let kind = if play.entered {
                MotionKind::Enter
            } else {
                play.icon.motion()
            };
            let duration = Duration::from_millis(kind.duration_ms());
            let elapsed = now.saturating_duration_since(since);
            if elapsed >= duration {
                continue;
            }
            let t = elapsed.as_secs_f32() / duration.as_secs_f32();
            if best.as_ref().is_none_or(|(_, _, best_t)| t < *best_t) {
                best = Some((key, kind, t));
            }
        }
        best.map(|(key, kind, t)| Playing {
            key: key.clone(),
            pose: kind.pose(t),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hovering_starts_one_play_per_visit() {
        let mut registry = Registry::default();
        registry.hover("a", Icon::Settings, true);
        let first = registry.playing(Instant::now()).expect("playing");
        assert_eq!(first.key, "a");
        // 同一次停留中重复 hover 不重新开始。
        registry.hover("a", Icon::Settings, true);
        let again = registry.playing(Instant::now()).expect("playing");
        assert!((again.pose.turn - first.pose.turn).abs() < 1e-6);
        registry.hover("a", Icon::Settings, false);
        registry.hover("a", Icon::Settings, true);
        assert!(registry.playing(Instant::now()).is_some());
    }

    #[test]
    fn still_disables_everything() {
        let mut registry = Registry::default();
        registry.set_still(true);
        registry.hover("a", Icon::Settings, true);
        registry.enter("a", Icon::Settings);
        assert!(registry.playing(Instant::now()).is_none());
    }
}
