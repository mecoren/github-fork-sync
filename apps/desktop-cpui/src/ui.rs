//! 自绘控件套件：按钮、输入框、分段、复选框、滚动条、Spinner。
//!
//! CPUI 内置控件的尺寸/状态色不可逐控件覆盖，而 GPUI 端全部为自绘；这里用
//! Canvas + Path 复刻同一套几何与状态色。

use std::collections::HashMap;
use std::time::{Duration, Instant};

use cpui::{Color, CursorIcon, Font, LineCap, LineJoin, Path, Rect, Response, StrokeStyle, Ui};
use gfs_state::icon_name::MotionKind;

use crate::icons::{self, Icon};
use crate::theme::{self, Palette};

pub const LINE: f32 = 1.4;
pub const BUTTON_HEIGHT: f32 = 32.0;

thread_local! {
    /// 每个控件的悬浮动效起点；指针离开即移除，下次进入重新播放。
    static ICON_HOVER: std::cell::RefCell<HashMap<String, (Instant, MotionKind)>> =
        std::cell::RefCell::new(HashMap::new());
    static ICON_ACTIVE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static ICON_REDUCE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

pub fn set_icon_motion_reduce(reduce: bool) {
    ICON_REDUCE.with(|reduce_motion| reduce_motion.set(reduce));
}

/// 每帧开始清空“仍有动效”标记，绘制过程中再按需置位。
pub fn begin_icon_motion_frame() {
    ICON_ACTIVE.with(|active| active.set(false));
}

/// 本帧是否还有图标动效在播放；应用据此请求下一帧。
pub fn icon_motion_active() -> bool {
    ICON_ACTIVE.with(|active| active.get())
}

fn motion_duration(kind: MotionKind) -> f32 {
    match kind {
        MotionKind::Spin(degrees) if degrees.abs() >= 180. => 0.62,
        MotionKind::Spin(_) => 0.42,
        MotionKind::Swing(_) => 0.46,
        MotionKind::Nudge(_, _) => 0.42,
        MotionKind::Pop | MotionKind::Enter => 0.32,
        MotionKind::Blink => 0.24,
    }
}

fn motion_for(icon: Icon) -> MotionKind {
    match icon {
        Icon::RefreshCw | Icon::RotateCcw => MotionKind::Spin(-360.),
        Icon::Settings => MotionKind::Spin(-60.),
        Icon::Contrast => MotionKind::Swing(180.),
        Icon::Eye | Icon::EyeOff => MotionKind::Blink,
        Icon::SquareArrowOutUpRight => MotionKind::Nudge(1.5, -1.5),
        Icon::ArrowDown | Icon::ChevronDown => MotionKind::Nudge(0., 2.),
        Icon::ArrowUp | Icon::ChevronUp => MotionKind::Nudge(0., -2.),
        Icon::ChevronRight | Icon::Menu | Icon::PanelRight => MotionKind::Nudge(2., 0.),
        Icon::GitFork => MotionKind::Swing(-12.),
        Icon::Pencil | Icon::Trash => MotionKind::Swing(-10.),
        _ => MotionKind::Pop,
    }
}

/// 按控件键维护悬浮进度并画图标；与 GPUI 的 icon_motion 语义一致。
pub fn draw_icon_hover(
    p: &mut cpui::Painter<'_>,
    key: &str,
    icon: Icon,
    rect: Rect,
    color: Color,
    hovered: bool,
) {
    if ICON_REDUCE.with(|reduce| reduce.get()) || !hovered {
        ICON_HOVER.with(|hover| {
            hover.borrow_mut().remove(key);
        });
        icons::draw(p, icon, rect, color);
        return;
    }
    let now = Instant::now();
    let (started, kind) = ICON_HOVER.with(|hover| {
        let mut hover = hover.borrow_mut();
        let entry = hover
            .entry(key.to_owned())
            .or_insert((now, motion_for(icon)));
        entry.1 = motion_for(icon);
        *entry
    });
    let duration = motion_duration(kind);
    let elapsed = now.duration_since(started).as_secs_f32();
    if elapsed < duration {
        ICON_ACTIVE.with(|active| active.set(true));
    }
    icons::draw_pose(p, icon, rect, color, kind.pose(elapsed / duration));
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Plain,
    Accent,
    Danger,
    Ghost,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    Start,
    Center,
    End,
}

pub fn font(size: f32) -> Font {
    Font::ui(size)
}

pub fn text_top(rect: Rect, size: f32) -> f32 {
    rect.y + (rect.h - size * LINE) / 2.0
}

pub fn fit_text(p: &mut cpui::Painter<'_>, font: Font, text: &str, width: f32) -> String {
    if width <= 0.0 {
        return String::new();
    }
    if p.measure(font, text) <= width {
        return text.to_owned();
    }
    let ellipsis = "…";
    let mut end = text.len();
    while end > 0 {
        end = text[..end]
            .char_indices()
            .next_back()
            .map_or(0, |(index, _)| index);
        let candidate = format!("{}{}", &text[..end], ellipsis);
        if p.measure(font, &candidate) <= width {
            return candidate;
        }
    }
    ellipsis.to_owned()
}

pub fn draw_text(
    p: &mut cpui::Painter<'_>,
    font: Font,
    rect: Rect,
    text: &str,
    color: Color,
    align: Align,
) {
    let text = fit_text(p, font, text, rect.w);
    let width = p.measure(font, &text);
    let x = match align {
        Align::Start => rect.x,
        Align::Center => rect.x + (rect.w - width) / 2.0,
        Align::End => rect.x + rect.w - width,
    };
    p.text(font, (x, text_top(rect, font.size)), text, color);
}

pub fn draw_icon(p: &mut cpui::Painter<'_>, icon: Icon, rect: Rect, color: Color) {
    icons::draw(p, icon, rect, color);
}

pub fn draw_icon_pose(
    p: &mut cpui::Painter<'_>,
    icon: Icon,
    rect: Rect,
    color: Color,
    pose: gfs_state::motion::Pose,
) {
    icons::draw_pose(p, icon, rect, color, pose);
}

/// 圆角边框（描边居内）。
pub fn stroke_rounded(
    p: &mut cpui::Painter<'_>,
    rect: Rect,
    radius: f32,
    width: f32,
    color: Color,
) {
    let inset = width / 2.0;
    let rect = Rect::new(
        rect.x + inset,
        rect.y + inset,
        (rect.w - width).max(0.0),
        (rect.h - width).max(0.0),
    );
    let mut path = Path::new();
    rounded_rect_path(&mut path, rect, (radius - inset).max(0.0));
    p.stroke_path(
        &path,
        StrokeStyle::new(width)
            .cap(LineCap::Round)
            .join(LineJoin::Round),
        color,
    );
}

pub fn rounded_rect_path(path: &mut Path, rect: Rect, radius: f32) {
    let r = radius.min(rect.w / 2.0).min(rect.h / 2.0).max(0.0);
    if r <= 0.0 {
        path.move_to(rect.x, rect.y)
            .line_to(rect.right(), rect.y)
            .line_to(rect.right(), rect.bottom())
            .line_to(rect.x, rect.bottom())
            .close();
        return;
    }
    let k = 0.552_284_8 * r;
    path.move_to(rect.x + r, rect.y)
        .line_to(rect.right() - r, rect.y)
        .cubic_to(
            rect.right() - r + k,
            rect.y,
            rect.right(),
            rect.y + r - k,
            rect.right(),
            rect.y + r,
        )
        .line_to(rect.right(), rect.bottom() - r)
        .cubic_to(
            rect.right(),
            rect.bottom() - r + k,
            rect.right() - r + k,
            rect.bottom(),
            rect.right() - r,
            rect.bottom(),
        )
        .line_to(rect.x + r, rect.bottom())
        .cubic_to(
            rect.x + r - k,
            rect.bottom(),
            rect.x,
            rect.bottom() - r + k,
            rect.x,
            rect.bottom() - r,
        )
        .line_to(rect.x, rect.y + r)
        .cubic_to(
            rect.x,
            rect.y + r - k,
            rect.x + r - k,
            rect.y,
            rect.x + r,
            rect.y,
        )
        .close();
}

/// GPUI 按钮：32px、px12、gap6、radius4、1px 描边与底部更强边。
pub struct ButtonSpec<'a> {
    pub label: &'a str,
    pub icon: Option<Icon>,
    pub tone: Tone,
    pub width: Option<f32>,
    pub busy: bool,
    pub size: f32,
}

pub fn button(ui: &mut Ui<'_>, palette: &Palette, spec: ButtonSpec<'_>) -> Response {
    let font = font(spec.size);
    let text_width = ui.font_system().measure(font, spec.label);
    let gap = if spec.icon.is_some() { 6.0 } else { 0.0 };
    let icon_size = if spec.icon.is_some() { 16.0 } else { 0.0 };
    let padding = 12.0;
    let width = spec
        .width
        .unwrap_or(text_width + icon_size + gap + padding * 2.0);
    let (bg, fg, border, hover, active, active_fg) = tone_colors(palette, spec.tone);
    let palette = *palette;
    let label = spec.label.to_owned();
    let key = format!("btn:{label}:{width:.0}");
    let icon = spec.icon;
    let busy = spec.busy;
    let now = Instant::now();
    let response = ui.canvas(width, BUTTON_HEIGHT).paint(move |p| {
        let r = p.response();
        let background = if r.pressed() {
            active
        } else if r.hovered() {
            hover
        } else {
            bg
        };
        let color = if r.pressed() { active_fg } else { fg };
        let rect = Rect::new(0.0, 0.0, width, BUTTON_HEIGHT);
        if background.a > 0.0 {
            p.rounded(rect, 4.0, background);
        }
        if border.a > 0.0 {
            stroke_rounded(p, rect, 4.0, 1.0, border);
        }
        if matches!(spec.tone, Tone::Plain) {
            p.rect(
                Rect::new(3.0, BUTTON_HEIGHT - 1.0, (width - 6.0).max(0.0), 1.0),
                palette.control_edge,
            );
        }
        let group = icon_size + gap + text_width;
        let mut x = (width - group) / 2.0;
        if busy {
            draw_spinner(p, Rect::new(x, 8.0, 16.0, 16.0), color, now);
            x += 16.0 + gap;
        } else if let Some(icon) = icon {
            draw_icon_hover(
                p,
                &key,
                icon,
                Rect::new(x, 8.0, 16.0, 16.0),
                color,
                r.hovered(),
            );
            x += 16.0 + gap;
        }
        p.text(
            font,
            (x, (BUTTON_HEIGHT - spec.size * LINE) / 2.0),
            label,
            color,
        );
    });
    if response.clicked() {
        // 状态变化由调用方处理。
    }
    response
}

fn tone_colors(palette: &Palette, tone: Tone) -> (Color, Color, Color, Color, Color, Color) {
    let clear = palette.background.alpha(0.0);
    match tone {
        Tone::Plain => (
            palette.control,
            palette.ink,
            palette.stroke,
            palette.control_hover,
            palette.press,
            palette.muted,
        ),
        Tone::Accent => (
            palette.accent,
            palette.on_accent,
            clear,
            theme::brighter(palette.accent),
            palette.accent.alpha(0.9),
            palette.on_accent,
        ),
        Tone::Danger => (
            palette.danger,
            palette.on_danger,
            clear,
            theme::brighter(palette.danger),
            palette.danger.alpha(0.9),
            palette.on_danger,
        ),
        Tone::Ghost => (
            clear,
            palette.ink,
            clear,
            palette.hover,
            palette.press,
            palette.muted,
        ),
    }
}

pub fn icon_button(
    ui: &mut Ui<'_>,
    palette: &Palette,
    icon: Icon,
    tone: Tone,
    toggled: bool,
) -> Response {
    let palette = *palette;
    let (bg, fg, border, hover, active, active_fg) = tone_colors(&palette, tone);
    let response = ui.canvas(32, 32).paint(move |p| {
        let r = p.response();
        let background = if r.pressed() {
            active
        } else if r.hovered() {
            hover
        } else {
            bg
        };
        let color = if r.pressed() {
            active_fg
        } else if toggled {
            palette.accent
        } else {
            fg
        };
        let rect = Rect::new(0.0, 0.0, 32.0, 32.0);
        if background.a > 0.0 {
            p.rounded(rect, 4.0, background);
        }
        if border.a > 0.0 {
            stroke_rounded(p, rect, 4.0, 1.0, border);
        }
        if matches!(tone, Tone::Plain) {
            p.rect(Rect::new(3.0, 31.0, 26.0, 1.0), palette.control_edge);
        }
        draw_icon(p, icon, Rect::new(8.0, 8.0, 16.0, 16.0), color);
    });
    response
}

/// 由调用方在 Canvas 内绘制的复选框。
pub fn draw_checkbox(
    p: &mut cpui::Painter<'_>,
    rect: Rect,
    checked: bool,
    mixed: bool,
    hovered: bool,
    palette: &Palette,
) {
    let bg = if checked || mixed {
        palette.accent
    } else if hovered {
        palette.hover
    } else {
        palette.background
    };
    let border = if checked || mixed {
        palette.accent
    } else {
        palette.stroke_strong
    };
    p.rounded(rect, 4.0, bg);
    stroke_rounded(p, rect, 4.0, 1.0, border);
    if mixed {
        p.rect(
            Rect::new(rect.x + 4.0, rect.y + 7.25, 8.0, 1.5),
            palette.on_accent,
        );
    } else if checked {
        let scale = 11.0 / 24.0;
        let mut path = Path::new();
        let points = [(20.0, 6.0), (9.0, 17.0), (4.0, 12.0)];
        let mut first = true;
        for (x, y) in points {
            let x = rect.x + 2.5 + x * scale;
            let y = rect.y + 2.5 + y * scale;
            if first {
                path.move_to(x, y);
                first = false;
            } else {
                path.line_to(x, y);
            }
        }
        p.stroke_path(
            &path,
            StrokeStyle::new(2.0 * scale)
                .cap(LineCap::Round)
                .join(LineJoin::Round),
            palette.on_accent,
        );
    }
}

pub fn draw_spinner(p: &mut cpui::Painter<'_>, rect: Rect, color: Color, _now: Instant) {
    let side = rect.w.min(rect.h);
    let stroke = (side * 0.08).max(1.0);
    let center = (rect.x + side / 2.0, rect.y + side / 2.0);
    let radius = (side - stroke) / 2.0;
    p.circle(center, radius, stroke, color.alpha(0.28));
    // 用系统时钟而不是「刚创建的 Instant」：后者 elapsed() 恒为 0，动画不会转。
    let seconds = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0.0, |duration| duration.as_secs_f32());
    let angle = (seconds * std::f32::consts::TAU / 1.2).rem_euclid(std::f32::consts::TAU)
        - std::f32::consts::FRAC_PI_2;
    let orbit = radius * 0.42;
    let dot = radius * 0.34;
    p.circle(
        (
            center.0 + angle.cos() * orbit,
            center.1 + angle.sin() * orbit,
        ),
        dot,
        dot,
        color,
    );
}

#[allow(clippy::too_many_arguments)]
pub fn draw_scrollbar(
    p: &mut cpui::Painter<'_>,
    track: Rect,
    offset: f32,
    max: f32,
    viewport: f32,
    content: f32,
    horizontal: bool,
    hovered: bool,
    palette: &Palette,
) {
    let length_track = if horizontal { track.w } else { track.h };
    let Some((start, length)) = crate::scroll::thumb(offset, max, length_track, viewport, content)
    else {
        return;
    };
    let (thickness, color, radius) = if hovered {
        (6.0, palette.scroll_thumb_hover, 3.0)
    } else {
        (4.0, palette.scroll_thumb, 2.0)
    };
    if horizontal {
        let y = track.y + (track.h - thickness) / 2.0;
        p.rounded(
            Rect::new(track.x + start, y, length, thickness),
            radius,
            color,
        );
    } else {
        let x = track.x + (track.w - thickness) / 2.0;
        p.rounded(
            Rect::new(x, track.y + start, thickness, length),
            radius,
            color,
        );
    }
}

/// 分段控件的一项。宽度与文字位置由组级绘制统一计算，避免每项各自留白。
pub struct SegmentItem<'a> {
    pub label: &'a str,
    pub count: Option<usize>,
    pub icon: Option<Icon>,
    pub enabled: bool,
}

pub struct SegmentGroupSpec<'a> {
    pub key: &'a str,
    pub items: &'a [SegmentItem<'a>],
    pub selected: usize,
    pub show_label: bool,
    pub show_count: bool,
    pub size: f32,
    pub reduce_motion: bool,
}

pub struct SegmentGroupResponse {
    pub response: Response,
    pub hovered: Option<usize>,
    pub clicked: Option<usize>,
}

/// 选中胶囊的上一帧/目标几何，用于 250ms 滑动。
#[derive(Default)]
struct SegmentAnim {
    selected: Option<usize>,
    from_x: f32,
    from_w: f32,
    to_x: f32,
    to_w: f32,
    started: Option<Instant>,
}

impl SegmentAnim {
    fn capsule_at(&self, now: Instant) -> (f32, f32) {
        match self.started {
            Some(started) => {
                let t = (now.saturating_duration_since(started).as_secs_f32() / 0.25).min(1.0);
                if t >= 1.0 {
                    (self.to_x, self.to_w)
                } else {
                    let eased = gfs_state::motion::ease_move(t);
                    (
                        self.from_x + (self.to_x - self.from_x) * eased,
                        self.from_w + (self.to_w - self.from_w) * eased,
                    )
                }
            }
            None => (self.to_x, self.to_w),
        }
    }
}

struct DrawnSegment {
    label: String,
    count: Option<String>,
    icon: Option<Icon>,
    enabled: bool,
    selected: bool,
    x: f32,
    width: f32,
    icon_x: f32,
    label_x: f32,
    count_x: f32,
    key: String,
}

/// GPUI 分段项宽度：有标签时左右 10px，仅图标时 8px（14px 图标 → 30px 宽）；
/// 图标与文字、标签与计数之间各留 6px，计数与标签同字号。
fn segment_width(
    has_icon: bool,
    show_label: bool,
    label_width: f32,
    count_width: f32,
) -> (f32, f32, f32) {
    let padding = if show_label { 10.0 } else { 8.0 };
    let icon_width = if has_icon { 14.0 } else { 0.0 };
    let icon_gap = if has_icon && (label_width > 0.0 || count_width > 0.0) {
        6.0
    } else {
        0.0
    };
    let label_gap = if label_width > 0.0 && count_width > 0.0 {
        6.0
    } else {
        0.0
    };
    (
        padding * 2.0 + icon_width + icon_gap + label_width + label_gap + count_width,
        icon_gap,
        label_gap,
    )
}

fn segment_hit(
    pointer: Option<(f32, f32)>,
    rect: Rect,
    hit_boxes: &[(f32, f32, bool)],
) -> Option<usize> {
    let (px, py) = pointer?;
    if px < rect.x || px >= rect.x + rect.w || py < rect.y || py >= rect.y + rect.h {
        return None;
    }
    let local = px - rect.x;
    hit_boxes
        .iter()
        .position(|(x, width, enabled)| *enabled && local >= *x && local < *x + *width)
}

/// 组级分段控件：轨道、胶囊、图标/标签/计数一次排版，并自行做子项命中。
///
/// GPUI 的轨道为 32px（1px 边框 + 2px 内边距 + 26px 选项），胶囊从选项左缘
/// 外扩 1px、高 30px；这里保持同一几何，选中变化时按 `ease_move` 滑动 250ms。
pub fn segment_group(
    ui: &mut Ui<'_>,
    palette: &Palette,
    spec: SegmentGroupSpec<'_>,
) -> SegmentGroupResponse {
    let font = font(spec.size);
    let show_label = spec.show_label;
    let mut x = 3.0;
    let mut drawn = Vec::with_capacity(spec.items.len());
    for (index, item) in spec.items.iter().enumerate() {
        let label = if show_label {
            item.label.to_owned()
        } else {
            String::new()
        };
        let count = if spec.show_count {
            item.count.map(|count| count.to_string())
        } else {
            None
        };
        let label_width = if label.is_empty() {
            0.0
        } else {
            ui.font_system().measure(font, &label)
        };
        let count_width = count
            .as_ref()
            .map(|count| ui.font_system().measure(font, count))
            .unwrap_or(0.0);
        let icon_width = if item.icon.is_some() { 14.0 } else { 0.0 };
        let padding = if show_label { 10.0 } else { 8.0 };
        let (width, icon_gap, label_gap) =
            segment_width(item.icon.is_some(), show_label, label_width, count_width);
        let icon_x = x + padding;
        let label_x = icon_x + icon_width + icon_gap;
        let count_x = label_x + label_width + label_gap;
        drawn.push(DrawnSegment {
            label,
            count,
            icon: item.icon,
            enabled: item.enabled,
            selected: index == spec.selected,
            x,
            width,
            icon_x,
            label_x,
            count_x,
            key: format!("seg:{}:{index}", spec.key),
        });
        x += width + 2.0;
    }
    let track_width = if drawn.is_empty() { 6.0 } else { x - 2.0 + 3.0 };
    let hit_boxes: Vec<(f32, f32, bool)> = drawn
        .iter()
        .map(|item| (item.x, item.width, item.enabled))
        .collect();

    let selected = spec.selected.min(drawn.len().saturating_sub(1));
    let (capsule, animating) = if drawn.is_empty() {
        ((0.0, 0.0), false)
    } else {
        let target_x = drawn[selected].x - 1.0;
        let target_w = drawn[selected].width + 2.0;
        let now = Instant::now();
        ui.local_mut(("segment-anim", spec.key), SegmentAnim::default, |anim| {
            match anim.selected {
                None => {
                    anim.from_x = target_x;
                    anim.from_w = target_w;
                    anim.to_x = target_x;
                    anim.to_w = target_w;
                    anim.started = None;
                }
                Some(previous) if previous != selected => {
                    let current = anim.capsule_at(now);
                    anim.from_x = current.0;
                    anim.from_w = current.1;
                    anim.to_x = target_x;
                    anim.to_w = target_w;
                    anim.started = if spec.reduce_motion {
                        anim.from_x = target_x;
                        anim.from_w = target_w;
                        None
                    } else {
                        Some(now)
                    };
                }
                Some(_) => {
                    anim.to_x = target_x;
                    anim.to_w = target_w;
                    if anim.started.is_none() {
                        anim.from_x = target_x;
                        anim.from_w = target_w;
                    }
                }
            }
            anim.selected = Some(selected);
            let (x, width) = anim.capsule_at(now);
            let running = anim
                .started
                .is_some_and(|started| now.saturating_duration_since(started).as_secs_f32() < 0.25);
            if !running {
                anim.started = None;
                anim.from_x = anim.to_x;
                anim.from_w = anim.to_w;
            }
            ((x, width), running)
        })
    };
    if animating {
        ui.request_repaint_after(Duration::from_millis(16));
    }

    let palette = *palette;
    let pointer = ui.input().pointer;
    let hit_boxes_paint = hit_boxes.clone();
    let response = ui.canvas(track_width, 32.0).paint(move |p| {
        let r = p.response();
        let hover = if r.hovered() {
            segment_hit(pointer, r.rect(), &hit_boxes_paint)
        } else {
            None
        };
        let track = Rect::new(0.0, 0.0, track_width, 32.0);
        p.rounded(track, 6.0, palette.layer);
        stroke_rounded(p, track, 6.0, 1.0, palette.stroke);
        let (capsule_x, capsule_w) = capsule;
        let pill = Rect::new(capsule_x, 1.0, capsule_w, 30.0);
        // CPU 位图没有高斯模糊，用 1px 偏移的半透明圆角近似 GPUI 的胶囊阴影。
        if palette.control_checked.a >= 1.0 {
            p.rounded(
                Rect::new(capsule_x, 2.0, capsule_w, 30.0),
                5.0,
                Color::hex(0).alpha(0.08),
            );
        }
        p.rounded(pill, 5.0, palette.control_checked);
        stroke_rounded(p, pill, 5.0, 1.0, palette.stroke);
        let text_y = 3.0 + (26.0 - spec.size * LINE) / 2.0;
        for (index, item) in drawn.iter().enumerate() {
            let hovered = hover == Some(index);
            if hovered && !item.selected {
                p.rounded(Rect::new(item.x, 3.0, item.width, 26.0), 4.0, palette.hover);
            }
            let color = if !item.enabled {
                palette.faint
            } else if item.selected || hovered {
                palette.ink
            } else {
                palette.muted
            };
            if let Some(icon) = item.icon {
                draw_icon_hover(
                    p,
                    &item.key,
                    icon,
                    Rect::new(item.icon_x, 9.0, 14.0, 14.0),
                    color,
                    hovered && !item.selected && item.enabled,
                );
            }
            if !item.label.is_empty() {
                p.text(font, (item.label_x, text_y), item.label.clone(), color);
            }
            if let Some(count) = &item.count {
                p.text(font, (item.count_x, text_y), count.clone(), palette.faint);
            }
        }
    });
    let hovered = if response.hovered() {
        segment_hit(pointer, response.rect(), &hit_boxes)
    } else {
        None
    };
    let clicked = if response.clicked() {
        segment_hit(pointer, response.rect(), &hit_boxes)
    } else {
        None
    };
    if hovered.is_some() {
        ui.set_cursor(CursorIcon::Pointer);
    }
    SegmentGroupResponse {
        response,
        hovered,
        clicked,
    }
}

/// 填充一个简单圆点。
pub fn dot(p: &mut cpui::Painter<'_>, center: (f32, f32), radius: f32, color: Color) {
    // Painter::circle 是描边；圆点用等半径的圆角矩形填充，避免方形边缘。
    p.rounded(
        Rect::new(
            center.0 - radius,
            center.1 - radius,
            radius * 2.0,
            radius * 2.0,
        ),
        radius,
        color,
    );
}

/// 输入框外壳 + CPUI TextInput（bare）。
pub struct InputSpec<'a> {
    pub placeholder: &'a str,
    pub width: Option<f32>,
    pub pad_left: f32,
    pub pad_right: f32,
    pub icon: Option<Icon>,
    pub hint: Option<&'a str>,
    pub filled: bool,
}

pub struct InputResult {
    pub response: Response,
    pub input: Response,
    pub changed: bool,
    pub submitted: bool,
    pub focused: bool,
}

pub fn input(
    ui: &mut Ui<'_>,
    value: &mut String,
    palette: &Palette,
    spec: InputSpec<'_>,
) -> InputResult {
    let palette = *palette;
    let filled = spec.filled || !value.is_empty();
    let border = if filled {
        palette.accent.alpha(0.55)
    } else {
        palette.stroke
    };
    let background = if filled {
        theme::mix(palette.control, palette.accent, 0.09)
    } else {
        palette.layer_strong
    };
    let focus_bg = palette.layer_strong;
    let width = spec.width;
    let pad_left = spec.pad_left;
    let pad_right = spec.pad_right;
    let icon = spec.icon;
    let hint = spec.hint.map(str::to_owned);
    let placeholder = spec.placeholder.to_owned();

    let mut input_response = None;
    let mut icon_clicked = false;
    let mut row_clicked = false;
    let mut stack = ui.stack().h(BUTTON_HEIGHT);
    if let Some(width) = width {
        stack = stack.w(width);
    } else {
        stack = stack.w_fill();
    }
    let (_, response) = stack.children_with_response(|ui| {
        let frame = ui
            .row()
            .h(BUTTON_HEIGHT)
            .w_fill()
            .items_center()
            .rounded(4.0)
            .border(1.0, border)
            .bg(background)
            .pl(pad_left)
            .pr(pad_right)
            .gap(9.0)
            .focus_within(move |s| s.bg(focus_bg));
        let (_, row_response) = frame.children_with_response(|ui| {
            if let Some(icon) = icon {
                let response = icons::paint(ui, icon, 16.0, palette.muted);
                icon_clicked = response.clicked();
            }
            let response = ui
                .text_input(value)
                .bare()
                .w_fill()
                .placeholder(placeholder.clone())
                .response();
            input_response = Some(response);
            if let Some(hint) = hint {
                let chip = ui.canvas(5.0 + 8.0 + 26.0, 20.0).paint(move |p| {
                    let rect = Rect::new(0.0, 0.0, 39.0, 20.0);
                    stroke_rounded(p, rect, 3.0, 1.0, p.theme().border_strong);
                    p.text(
                        Font::ui(11.0),
                        (5.0, (20.0 - 11.0 * LINE) / 2.0),
                        hint,
                        palette.faint,
                    );
                });
                if chip.hovered() {
                    ui.set_cursor(CursorIcon::Default);
                }
            }
        });
        row_clicked = row_response.clicked();
    });
    let input_response = input_response.expect("text input is placed");
    if icon_clicked || row_clicked {
        ui.focus(&input_response);
    }
    InputResult {
        response,
        input: input_response,
        changed: input_response.changed(),
        submitted: input_response.submitted(),
        focused: input_response.focused(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icon_only_segment_keeps_gpui_width() {
        assert_eq!(segment_width(true, false, 0.0, 0.0).0, 30.0);
    }

    #[test]
    fn segment_widths_add_icon_and_count_gaps() {
        assert_eq!(segment_width(true, true, 50.0, 0.0).0, 90.0);
        assert_eq!(segment_width(false, true, 50.0, 20.0).0, 96.0);
        assert_eq!(segment_width(true, true, 50.0, 20.0).0, 116.0);
    }

    #[test]
    fn capsule_eases_and_finishes_on_target() {
        let start = Instant::now();
        let anim = SegmentAnim {
            selected: Some(0),
            from_x: 3.0,
            from_w: 32.0,
            to_x: 103.0,
            to_w: 48.0,
            started: Some(start),
        };
        let (mid_x, mid_w) = anim.capsule_at(start + Duration::from_millis(125));
        assert!(mid_x > 3.0 && mid_x < 103.0);
        assert!(mid_w > 32.0 && mid_w < 48.0);
        let (end_x, end_w) = anim.capsule_at(start + Duration::from_millis(260));
        assert_eq!((end_x, end_w), (103.0, 48.0));
    }
}
