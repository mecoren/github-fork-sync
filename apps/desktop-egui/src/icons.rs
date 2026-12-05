use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
    time::{Duration, Instant},
};

use egui::{
    Color32, ColorImage, Context, Mesh, Painter, Rect, TextureHandle, TextureId, TextureOptions,
};
use resvg::usvg;

use crate::{
    icon_name::{Icon, MotionKind},
    theme::{self, Color},
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub scale_x: f32,
    pub scale_y: f32,
    pub turn: f32,
    pub shift_x: f32,
    pub shift_y: f32,
    pub alpha: f32,
}

impl Pose {
    pub const REST: Self = Self {
        scale_x: 1.,
        scale_y: 1.,
        turn: 0.,
        shift_x: 0.,
        shift_y: 0.,
        alpha: 1.,
    };
}

fn there_and_back(t: f32) -> f32 {
    (std::f32::consts::PI * theme::ease_enter(t)).sin()
}

pub fn pose(kind: MotionKind, t: f32) -> Pose {
    if t >= 1. {
        return Pose::REST;
    }
    let t = t.max(0.);
    match kind {
        MotionKind::Spin(degrees) => Pose {
            turn: degrees.to_radians() * (1. - theme::ease_move(t)),
            ..Pose::REST
        },
        MotionKind::Swing(degrees) => Pose {
            turn: degrees.to_radians() * there_and_back(t),
            ..Pose::REST
        },
        MotionKind::Nudge(x, y) => {
            let far = there_and_back(t);
            Pose {
                shift_x: x * far,
                shift_y: y * far,
                ..Pose::REST
            }
        }
        MotionKind::Pop => {
            let scale = 1. + 0.14 * there_and_back(t);
            Pose {
                scale_x: scale,
                scale_y: scale,
                ..Pose::REST
            }
        }
        MotionKind::Blink => Pose {
            scale_y: 1. - 0.82 * (std::f32::consts::PI * t).sin(),
            ..Pose::REST
        },
        MotionKind::Enter => {
            let scale = 0.6 + 0.4 * theme::bezier(0.34, 1.56, 0.64, 1., t);
            Pose {
                scale_x: scale,
                scale_y: scale,
                alpha: theme::ease_out((t / 0.5).min(1.)),
                ..Pose::REST
            }
        }
    }
}

struct Play {
    plays: u64,
    since: Instant,
    icon: Icon,
    entered: bool,
}

#[derive(Default)]
pub struct MotionRegistry {
    still: bool,
    plays: HashMap<String, Play>,
    hovered: HashSet<String>,
}

impl MotionRegistry {
    pub fn set_still(&mut self, still: bool) {
        self.still = still;
    }

    pub fn set_hovered(&mut self, control: &str, icon: Icon, hovered: bool) {
        if hovered {
            if self.hovered.insert(control.to_owned()) && !self.still {
                self.start(control, icon, false);
            }
        } else {
            self.hovered.remove(control);
        }
    }

    fn start(&mut self, control: &str, icon: Icon, entered: bool) {
        let play = self.plays.entry(control.to_owned()).or_insert(Play {
            plays: 0,
            since: Instant::now(),
            icon,
            entered,
        });
        play.plays = play.plays.wrapping_add(1);
        play.since = Instant::now();
        play.icon = icon;
        play.entered = entered;
    }

    pub fn pose(&mut self, control: &str, icon: Icon) -> Option<Pose> {
        self.pose_for(control, icon).map(|(pose, _)| pose)
    }

    fn pose_for(&mut self, control: &str, icon: Icon) -> Option<(Pose, u64)> {
        let play = self.plays.entry(control.to_owned()).or_insert(Play {
            plays: 0,
            since: Instant::now(),
            icon,
            entered: false,
        });
        if play.icon != icon {
            play.icon = icon;
            if !self.still {
                play.plays = play.plays.wrapping_add(1);
                play.since = Instant::now();
                play.entered = true;
            }
        }
        if self.still {
            return None;
        }
        let play = self.plays.get(control)?;
        let kind = if play.entered {
            MotionKind::Enter
        } else {
            icon.motion()
        };
        let duration = Duration::from_millis(kind.duration_ms());
        let elapsed = Instant::now().saturating_duration_since(play.since);
        if elapsed >= duration {
            return None;
        }
        let t = elapsed.as_secs_f32() / duration.as_secs_f32();
        Some((pose(kind, t), play.plays))
    }

    pub fn active(&self) -> bool {
        !self.still
            && self.plays.values().any(|play| {
                let kind = if play.entered {
                    MotionKind::Enter
                } else {
                    play.icon.motion()
                };
                Instant::now().saturating_duration_since(play.since)
                    < Duration::from_millis(kind.duration_ms())
            })
    }
}

pub fn svg_bytes(icon: Icon) -> &'static [u8] {
    match icon {
        Icon::GitFork => include_bytes!("../resources/icons/git-fork.svg"),
        Icon::Search => include_bytes!("../resources/icons/search.svg"),
        Icon::Contrast => include_bytes!("../resources/icons/contrast.svg"),
        Icon::WindowMinimize => include_bytes!("../resources/icons/window-minimize.svg"),
        Icon::WindowMaximize => include_bytes!("../resources/icons/window-maximize.svg"),
        Icon::WindowRestore => include_bytes!("../resources/icons/window-restore.svg"),
        Icon::WindowClose => include_bytes!("../resources/icons/window-close.svg"),
        Icon::KeyRound => include_bytes!("../resources/icons/key-round.svg"),
        Icon::Settings => include_bytes!("../resources/icons/settings.svg"),
        Icon::Menu => include_bytes!("../resources/icons/menu.svg"),
        Icon::List => include_bytes!("../resources/icons/list.svg"),
        Icon::ArrowDown => include_bytes!("../resources/icons/arrow-down.svg"),
        Icon::ArrowUp => include_bytes!("../resources/icons/arrow-up.svg"),
        Icon::Check => include_bytes!("../resources/icons/check.svg"),
        Icon::CircleAlert => include_bytes!("../resources/icons/circle-alert.svg"),
        Icon::PanelRight => include_bytes!("../resources/icons/panel-right.svg"),
        Icon::Book => include_bytes!("../resources/icons/book.svg"),
        Icon::ChevronDown => include_bytes!("../resources/icons/chevron-down.svg"),
        Icon::ChevronUp => include_bytes!("../resources/icons/chevron-up.svg"),
        Icon::ChevronRight => include_bytes!("../resources/icons/chevron-right.svg"),
        Icon::Inbox => include_bytes!("../resources/icons/inbox.svg"),
        Icon::CheckCheck => include_bytes!("../resources/icons/check-check.svg"),
        Icon::SortAscending => include_bytes!("../resources/icons/sort-ascending.svg"),
        Icon::SortDescending => include_bytes!("../resources/icons/sort-descending.svg"),
        Icon::MoveHorizontal => include_bytes!("../resources/icons/move-horizontal.svg"),
        Icon::Columns3 => include_bytes!("../resources/icons/columns-3.svg"),
        Icon::RotateCcw => include_bytes!("../resources/icons/rotate-ccw.svg"),
        Icon::Copy => include_bytes!("../resources/icons/copy.svg"),
        Icon::SquareArrowOutUpRight => {
            include_bytes!("../resources/icons/square-arrow-out-up-right.svg")
        }
        Icon::Eye => include_bytes!("../resources/icons/eye.svg"),
        Icon::EyeOff => include_bytes!("../resources/icons/eye-off.svg"),
        Icon::TriangleAlert => include_bytes!("../resources/icons/triangle-alert.svg"),
        Icon::Info => include_bytes!("../resources/icons/info.svg"),
        Icon::CircleCheck => include_bytes!("../resources/icons/circle-check.svg"),
        Icon::CircleX => include_bytes!("../resources/icons/circle-x.svg"),
        Icon::Pencil => include_bytes!("../resources/icons/pencil.svg"),
        Icon::Trash => include_bytes!("../resources/icons/trash.svg"),
        Icon::Monitor => include_bytes!("../resources/icons/monitor.svg"),
        Icon::Sun => include_bytes!("../resources/icons/sun.svg"),
        Icon::Moon => include_bytes!("../resources/icons/moon.svg"),
        Icon::RefreshCw => include_bytes!("../resources/icons/refresh-cw.svg"),
    }
}

fn white_svg(icon: Icon) -> String {
    let text = String::from_utf8_lossy(svg_bytes(icon));
    text.replace("currentColor", "#ffffff")
        .replace("fill=\"#000000\"", "fill=\"#ffffff\"")
        .replace("fill=\"#000\"", "fill=\"#ffffff\"")
        .replace("stroke=\"#000000\"", "stroke=\"#ffffff\"")
        .replace("stroke=\"#000\"", "stroke=\"#ffffff\"")
}

#[derive(Default)]
pub struct IconCache {
    trees: HashMap<Icon, Arc<usvg::Tree>>,
    textures: HashMap<(Icon, u32), TextureHandle>,
}

impl IconCache {
    fn tree(&mut self, icon: Icon) -> Option<Arc<usvg::Tree>> {
        if let Some(tree) = self.trees.get(&icon) {
            return Some(tree.clone());
        }
        let text = white_svg(icon);
        let options = usvg::Options::default();
        match usvg::Tree::from_data(text.as_bytes(), &options) {
            Ok(tree) => {
                let tree = Arc::new(tree);
                self.trees.insert(icon, tree.clone());
                Some(tree)
            }
            Err(error) => {
                log::warn!("parse icon {} failed: {error}", icon.asset());
                None
            }
        }
    }

    pub fn texture_id(&mut self, ctx: &Context, icon: Icon, physical_px: u32) -> Option<TextureId> {
        let physical_px = physical_px.clamp(8, 192);
        let key = (icon, physical_px);
        if let Some(texture) = self.textures.get(&key) {
            return Some(texture.id());
        }
        let tree = self.tree(icon)?;
        let render_px = physical_px.saturating_mul(2).min(512);
        let mut pixmap = resvg::tiny_skia::Pixmap::new(render_px, render_px)?;
        let size = tree.size();
        let scale = render_px as f32 / size.width().max(1.);
        let transform = resvg::tiny_skia::Transform::from_scale(scale, scale);
        resvg::render(&tree, transform, &mut pixmap.as_mut());
        let image = ColorImage::from_rgba_premultiplied(
            [render_px as usize, render_px as usize],
            pixmap.data(),
        );
        let texture = ctx.load_texture(
            format!("gfs-icon-{:?}-{physical_px}", icon),
            image,
            TextureOptions::LINEAR,
        );
        let id = texture.id();
        self.textures.insert(key, texture);
        Some(id)
    }

    pub fn draw(
        &mut self,
        ctx: &Context,
        painter: &Painter,
        icon: Icon,
        rect: Rect,
        color: Color,
        pose: Option<Pose>,
    ) {
        let physical = (rect.width().max(rect.height()) * ctx.pixels_per_point()).round() as u32;
        let Some(texture) = self.texture_id(ctx, icon, physical) else {
            return;
        };
        let color = color.to_color32();
        match pose.filter(|pose| *pose != Pose::REST) {
            None => {
                painter.image(
                    texture,
                    rect,
                    Rect::from_min_max(egui::pos2(0., 0.), egui::pos2(1., 1.)),
                    color,
                );
            }
            Some(pose) => {
                let alpha = (color.a() as f32 * pose.alpha).round().clamp(0., 255.) as u8;
                let color = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha);
                let center = rect.center();
                let half = rect.size() * 0.5;
                let (sin, cos) = pose.turn.sin_cos();
                let corners = [
                    (-1.0f32, -1.0f32),
                    (1.0f32, -1.0f32),
                    (1.0f32, 1.0f32),
                    (-1.0f32, 1.0f32),
                ];
                let mut mesh = Mesh::with_texture(texture);
                for (index, (x, y)) in corners.into_iter().enumerate() {
                    let x = x * half.x * pose.scale_x;
                    let y = y * half.y * pose.scale_y;
                    let pos = egui::pos2(
                        center.x + x * cos - y * sin + pose.shift_x,
                        center.y + x * sin + y * cos + pose.shift_y,
                    );
                    let uv = match index {
                        0 => egui::pos2(0., 0.),
                        1 => egui::pos2(1., 0.),
                        2 => egui::pos2(1., 1.),
                        _ => egui::pos2(0., 1.),
                    };
                    mesh.vertices.push(egui::epaint::Vertex { pos, uv, color });
                }
                mesh.add_triangle(0, 1, 2);
                mesh.add_triangle(0, 2, 3);
                painter.add(egui::Shape::mesh(mesh));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_motion_ends_at_rest() {
        for motion in [
            MotionKind::Spin(-60.),
            MotionKind::Spin(-360.),
            MotionKind::Swing(180.),
            MotionKind::Nudge(2., 0.),
            MotionKind::Pop,
            MotionKind::Blink,
            MotionKind::Enter,
        ] {
            assert_eq!(pose(motion, 1.), Pose::REST, "{motion:?}");
            assert_eq!(pose(motion, 1.5), Pose::REST, "{motion:?}");
        }
    }

    #[test]
    fn motions_start_and_end_at_rest() {
        assert!(there_and_back(0.).abs() < 1e-5);
        assert!(there_and_back(0.2) > 0.9);
        for motion in [
            MotionKind::Swing(-18.),
            MotionKind::Nudge(2., 0.),
            MotionKind::Pop,
            MotionKind::Blink,
        ] {
            let start = pose(motion, 0.);
            assert!((start.shift_x).abs() < 1e-4);
            assert!((start.turn).abs() < 1e-4);
            assert!((start.scale_x - 1.).abs() < 1e-4);
        }
    }

    #[test]
    fn every_icon_svg_parses() {
        for icon in Icon::ALL {
            let text = white_svg(*icon);
            let options = usvg::Options::default();
            assert!(
                usvg::Tree::from_data(text.as_bytes(), &options).is_ok(),
                "icon {} failed to parse",
                icon.asset()
            );
        }
    }
}
