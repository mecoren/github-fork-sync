//! 自绘控件套件：按钮、输入框、分段、复选框、滚动条、Spinner。
//!
//! CPUI 内置控件的尺寸/状态色不可逐控件覆盖，而 GPUI 端全部为自绘；这里用
//! Canvas + Path 复刻同一套几何与状态色。

use std::collections::HashMap;
use std::time::Instant;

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

/// 段控件的单个选项（自绘；选中态直接着色，后续再补 250ms 滑动胶囊）。
pub struct SegmentSpec<'a> {
    pub label: &'a str,
    pub count: Option<usize>,
    pub icon: Option<Icon>,
    pub selected: bool,
    pub enabled: bool,
}

pub fn segment_option(
    ui: &mut Ui<'_>,
    palette: &Palette,
    spec: SegmentSpec<'_>,
    size: f32,
) -> Response {
    let font = font(size);
    let icon_size = if spec.icon.is_some() { 14.0 } else { 0.0 };
    let gap = if spec.icon.is_some() { 6.0 } else { 0.0 };
    let count = spec
        .count
        .map(|count| format!(" {count}"))
        .unwrap_or_default();
    let text = format!("{}{}", spec.label, count);
    let text_width = ui.font_system().measure(font, &text);
    let icon_only = spec.label.is_empty() && spec.icon.is_some();
    let width = if icon_only {
        26.0
    } else {
        10.0 * 2.0 + icon_size + gap + text_width
    };
    let palette = *palette;
    let selected = spec.selected;
    let enabled = spec.enabled;
    let label = spec.label.to_owned();
    let count = spec.count;
    let icon = spec.icon;
    let response = ui.canvas(width, 26).paint(move |p| {
        let r = p.response();
        let rect = Rect::new(0.0, 0.0, width, 26.0);
        if selected {
            p.rounded(rect, 4.0, palette.control_checked);
            stroke_rounded(p, rect, 4.0, 1.0, palette.stroke);
        } else if r.hovered() && enabled {
            p.rounded(rect, 4.0, palette.hover);
        }
        let color = if !enabled {
            palette.faint
        } else if selected {
            palette.ink
        } else {
            palette.muted
        };
        if icon_only {
            if let Some(icon) = icon {
                draw_icon_hover(
                    p,
                    &format!("seg:{icon:?}:{width:.0}"),
                    icon,
                    Rect::new((width - 14.0) / 2.0, 6.0, 14.0, 14.0),
                    if selected { palette.ink } else { palette.muted },
                    r.hovered() && enabled,
                );
            }
            return;
        }
        let mut x = 10.0;
        if let Some(icon) = icon {
            draw_icon_hover(
                p,
                &format!("seg:{label}:{icon:?}"),
                icon,
                Rect::new(x, 6.0, icon_size, icon_size),
                if selected { palette.ink } else { palette.muted },
                r.hovered() && enabled,
            );
            x += icon_size + gap;
        }
        p.text(font, (x, (26.0 - size * LINE) / 2.0), label, color);
        if let Some(count) = count {
            let x = x + p.measure(font, spec.label);
            p.text(
                font,
                (x, (26.0 - size * LINE) / 2.0),
                format!(" {count}"),
                palette.faint,
            );
        }
    });
    if enabled && response.hovered() {
        ui.set_cursor(CursorIcon::Pointer);
    }
    response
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
