//! GPUI 基准的通用控件：按钮、输入框面、分段控件、复选框、加载与空态。

use std::{rc::Rc, time::Instant};

use rune::{Align, Color, El, Icon, col, el, icon, row, text};

use crate::{
    app::ForkSyncApp,
    icons,
    theme::{self, Palette, TextStyles},
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Plain,
    Accent,
    Danger,
    Ghost,
}

fn hsl(color: Color) -> (f32, f32, f32) {
    let max = color.r.max(color.g).max(color.b);
    let min = color.r.min(color.g).min(color.b);
    let l = (max + min) / 2.;
    if (max - min).abs() < f32::EPSILON {
        return (0., 0., l);
    }
    let d = max - min;
    let s = if l > 0.5 {
        d / (2. - max - min)
    } else {
        d / (max + min)
    };
    let h = if (max - color.r).abs() < f32::EPSILON {
        (color.g - color.b) / d + if color.g < color.b { 6. } else { 0. }
    } else if (max - color.g).abs() < f32::EPSILON {
        (color.b - color.r) / d + 2.
    } else {
        (color.r - color.g) / d + 4.
    };
    (h / 6., s, l)
}

fn hsl_rgb(h: f32, s: f32, l: f32) -> (f32, f32, f32) {
    if s <= f32::EPSILON {
        return (l, l, l);
    }
    let q = if l < 0.5 { l * (1. + s) } else { l + s - l * s };
    let p = 2. * l - q;
    let hue = |mut t: f32| {
        if t < 0. {
            t += 1.;
        }
        if t > 1. {
            t -= 1.;
        }
        if t < 1. / 6. {
            p + (q - p) * 6. * t
        } else if t < 0.5 {
            q
        } else if t < 2. / 3. {
            p + (q - p) * (2. / 3. - t) * 6.
        } else {
            p
        }
    };
    (hue(h + 1. / 3.), hue(h), hue(h - 1. / 3.))
}

/// GPUI 的 `filter: brightness(1.08)`：HSL 亮度乘以 1.08。
pub fn brighter(color: Color) -> Color {
    let srgb = Color {
        r: theme::srgb_encode(color.r),
        g: theme::srgb_encode(color.g),
        b: theme::srgb_encode(color.b),
        a: 1.,
    };
    let (h, s, l) = hsl(srgb);
    let (r, g, b) = hsl_rgb(h, s, (l * 1.08).min(1.));
    Color {
        r: theme::srgb_decode(r),
        g: theme::srgb_decode(g),
        b: theme::srgb_decode(b),
        a: color.a,
    }
}

impl Tone {
    fn colors(self, palette: &Palette) -> (Color, Color, Color) {
        let clear = palette.background.alpha(0.);
        match self {
            Tone::Plain => (palette.control, palette.ink, palette.stroke),
            Tone::Accent => (palette.accent, palette.on_accent, clear),
            Tone::Danger => (palette.danger, palette.on_danger, clear),
            Tone::Ghost => (clear, palette.ink, clear),
        }
    }

    fn hover(self, palette: &Palette) -> Color {
        match self {
            Tone::Plain => palette.control_hover,
            Tone::Ghost => palette.hover,
            Tone::Accent => brighter(palette.accent),
            Tone::Danger => brighter(palette.danger),
        }
    }

    fn press(self, palette: &Palette) -> Color {
        match self {
            Tone::Plain | Tone::Ghost => palette.press,
            Tone::Accent => palette.accent.alpha(0.9),
            Tone::Danger => palette.danger.alpha(0.9),
        }
    }
}

/// Argus 的 `.btn` 外壳：调用方追加图标/文字。
pub fn button(key: impl Into<String>, palette: &Palette, tone: Tone, enabled: bool) -> El {
    let (bg, fg, border) = tone.colors(palette);
    let bg = if enabled { bg } else { palette.control };
    let fg = if enabled { fg } else { palette.faint };
    let mut face = row()
        .key(key)
        .h(32.)
        .px(12.)
        .gap(6.)
        .center_y()
        .justify_center()
        .radius(4.)
        .border(1., border)
        .fill(bg)
        .color(fg)
        .disabled(!enabled);
    if enabled {
        face = face
            .hover_fill(tone.hover(palette))
            .press_fill(tone.press(palette));
    }
    if tone == Tone::Plain {
        face = face.child(control_edge(palette));
    }
    face
}

#[allow(clippy::too_many_arguments)]
pub fn icon_text_button(
    app: &ForkSyncApp,
    key: impl Into<String>,
    control: &str,
    glyph: &'static Icon,
    label: impl Into<String>,
    palette: &Palette,
    styles: &TextStyles,
    tone: Tone,
    busy: bool,
    enabled: bool,
) -> El {
    let (_, fg, _) = tone.colors(palette);
    let fg = if enabled { fg } else { palette.faint };
    let leading = if busy {
        loading_spinner(&format!("button:{control}"), 16., fg)
    } else {
        moving_icon_drawn(app, control, glyph, fg, 16.)
    };
    let face = button(key, palette, tone, enabled).child(leading).child(
        text(label.into())
            .font(styles.label(13.))
            .color(fg)
            .truncate(),
    );
    if enabled {
        let control = control.to_owned();
        face.on_hover(move |app: &mut ForkSyncApp| app.start_icon(&control, false))
    } else {
        face
    }
}

pub fn icon_button(
    app: &ForkSyncApp,
    key: impl Into<String>,
    control: &str,
    glyph: &'static Icon,
    palette: &Palette,
    tone: Tone,
    enabled: bool,
) -> El {
    icon_button_tinted(app, key, control, glyph, palette, tone, enabled, None)
}

/// 图标按钮，可指定图标色（详情栏开关打开时用主题色）。
#[allow(clippy::too_many_arguments)]
pub fn icon_button_tinted(
    app: &ForkSyncApp,
    key: impl Into<String>,
    control: &str,
    glyph: &'static Icon,
    palette: &Palette,
    tone: Tone,
    enabled: bool,
    tint: Option<Color>,
) -> El {
    let (_, fg, _) = tone.colors(palette);
    let fg = tint.unwrap_or(if enabled { fg } else { palette.faint });
    let face = button(key, palette, tone, enabled)
        .w(32.)
        .px(0.)
        .justify_center()
        .child(moving_icon_drawn(app, control, glyph, fg, 16.));
    if enabled {
        let control = control.to_owned();
        face.on_hover(move |app: &mut ForkSyncApp| app.start_icon(&control, false))
    } else {
        face
    }
}

pub fn control_edge(palette: &Palette) -> El {
    el().pin(Some(3.), None, Some(3.), Some(-1.))
        .h(1.)
        .fill(palette.control_edge)
}

pub fn accent_edge(color: Color, width: f32) -> El {
    el().pin(Some(3.), None, Some(3.), Some(0.))
        .h(width)
        .fill(color)
}

/// Argus 的输入框面：32px、4px 圆角。
#[allow(clippy::too_many_arguments)]
pub fn input_face(
    key: impl Into<String>,
    palette: &Palette,
    styles: &TextStyles,
    focused: bool,
    filled: bool,
    placeholder: Option<(&str, f32, f32)>,
    input: El,
) -> El {
    let (border, background) = if filled {
        (
            palette.accent.alpha(0.55),
            theme::mix(palette.control, palette.accent, 0.09),
        )
    } else {
        (palette.stroke, palette.layer_strong)
    };
    let edge = if focused {
        Some(2.)
    } else if filled {
        Some(1.)
    } else {
        None
    };
    let mut face = row()
        .w_full()
        .h_full()
        .center_y()
        .radius(4.)
        .border(1., border)
        .fill(background);
    if !filled && !focused {
        face = face.hover_fill(theme::mix(palette.layer_strong, palette.accent, 0.05));
    }
    if edge.is_none() {
        face = face.child(control_edge(palette));
    }
    if let Some((text, left, right)) = placeholder {
        face = face.child(input_placeholder(text, left, right, palette, styles));
    }
    let outer = col().key(key).h(32.).w_full().child(face.child(input));
    match edge {
        Some(width) => outer.child(accent_edge(palette.accent, width)),
        None => outer,
    }
}

pub fn input_placeholder(
    label: &str,
    left: f32,
    right: f32,
    palette: &Palette,
    styles: &TextStyles,
) -> El {
    row()
        .pin(Some(left), Some(0.), Some(right), Some(0.))
        .items_center()
        .child(
            text(label.to_owned())
                .font(styles.plain(13.))
                .color(palette.faint)
                .truncate(),
        )
}

pub fn card(palette: &Palette) -> El {
    col()
        .radius(theme::CARD_RADIUS)
        .border(1., palette.stroke)
        .fill(palette.layer)
}

pub fn dot(color: Color, size: f32) -> El {
    el().w(size).h(size).radius(size / 2.).fill(color)
}

pub fn page_header(
    palette: &Palette,
    styles: &TextStyles,
    title: &str,
    subtitle: &str,
    actions: El,
) -> El {
    row()
        .h(32.)
        .w_full()
        .center_y()
        .gap(16.)
        .child(
            row()
                .min_w(0.)
                .items_baseline()
                .gap(8.)
                .child(
                    text(title.to_owned())
                        .font(styles.display_line(20., 24.))
                        .color(palette.ink)
                        .truncate(),
                )
                .child(
                    text(subtitle.to_owned())
                        .font(styles.plain(12.))
                        .color(palette.muted)
                        .truncate(),
                ),
        )
        .child(el().grow(1.))
        .child(actions)
}

/// Orbit 加载指示器：细轨道环 + 12 点方向的实心点，1.2 秒一圈。
pub fn loading_spinner(control: &str, side: f32, color: Color) -> El {
    static START: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
    let start = START.get_or_init(Instant::now);
    let angle = start.elapsed().as_secs_f32() / 1.2 * std::f32::consts::TAU;
    let stroke = (side * 0.08).round().max(1.);
    let radius = (side - stroke) / 2.;
    let dot_radius = radius * 0.34;
    let orbit = radius * 0.42;
    el().key(format!("spinner:{control}"))
        .size(side, side)
        .child(
            el().pin(Some(0.), Some(0.), Some(0.), Some(0.))
                .radius(radius)
                .border(stroke, color.alpha(0.28)),
        )
        .child(
            el().absolute(side / 2. - dot_radius, side / 2. - orbit - dot_radius)
                .size(dot_radius * 2., dot_radius * 2.)
                .radius(dot_radius)
                .fill(color),
        )
        .rotate(angle)
}

pub fn loading_state(palette: &Palette, styles: &TextStyles, title: &str, hint: &str) -> El {
    state_layout(
        palette,
        styles,
        loading_spinner("page-loading", 40., palette.faint),
        title,
        hint,
        None,
    )
}

pub fn empty_state(
    palette: &Palette,
    styles: &TextStyles,
    glyph: &'static Icon,
    title: &str,
    hint: &str,
    action: Option<El>,
) -> El {
    state_layout(
        palette,
        styles,
        icon(glyph, 40.).color(palette.faint),
        title,
        hint,
        action,
    )
}

fn state_layout(
    palette: &Palette,
    styles: &TextStyles,
    leading: El,
    title: &str,
    hint: &str,
    action: Option<El>,
) -> El {
    let mut body = col()
        .w_full()
        .h_full()
        .items_center()
        .justify_center()
        .gap(10.)
        .child(leading)
        .child(
            text(title.to_owned())
                .font(styles.plain(13.5))
                .color(palette.ink),
        )
        .child(
            text(hint.to_owned())
                .font(styles.plain(12.5))
                .color(palette.muted)
                .max_w(360.)
                .wrap()
                .align(Align::Center),
        );
    if let Some(action) = action {
        body = body.child(action);
    }
    body
}

/// 分段控件层级（与 GPUI/gfs-session 的 SegmentStyle 相同）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SegmentStyle {
    Full,
    WithoutCounts,
    Icons,
}

impl SegmentStyle {
    pub fn shows_label(self) -> bool {
        !matches!(self, Self::Icons)
    }

    pub fn shows_count(self) -> bool {
        matches!(self, Self::Full)
    }

    pub fn for_width(table_width: f32, font_scale: f32) -> Self {
        let scale = font_scale.max(0.01);
        if table_width >= gfs_state::layout::SEGMENT_FULL_WIDTH * scale {
            Self::Full
        } else if table_width >= gfs_state::layout::SEGMENT_WITHOUT_COUNTS_WIDTH * scale {
            Self::WithoutCounts
        } else {
            Self::Icons
        }
    }
}

pub type SegmentAction = Rc<dyn Fn(&mut ForkSyncApp)>;

pub struct Segment {
    pub id: String,
    pub label: String,
    pub icon: Option<&'static Icon>,
    pub count: Option<usize>,
    pub selected: bool,
    pub on: Option<SegmentAction>,
}

impl Segment {
    pub fn new(id: impl Into<String>, label: impl Into<String>, selected: bool) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            count: None,
            selected,
            on: None,
        }
    }

    pub fn icon(mut self, icon: &'static Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn count(mut self, count: usize) -> Self {
        self.count = Some(count);
        self
    }

    pub fn on(mut self, on: impl Fn(&mut ForkSyncApp) + 'static) -> Self {
        self.on = Some(Rc::new(on));
        self
    }
}

/// Argus 分段控件：轨道 + 可滑动的描边胶囊 + 图标/文字选项。
pub fn segmented(
    app: &ForkSyncApp,
    palette: &Palette,
    styles: &TextStyles,
    control: &str,
    style: SegmentStyle,
    segments: Vec<Segment>,
) -> El {
    let selected = segments
        .iter()
        .position(|segment| segment.selected)
        .unwrap_or(0);
    let track_key = format!("seg:{control}");
    let track_rect = app.segment_rect(&track_key);
    let item_key = |index: usize| format!("seg:{control}:{index}");
    let geometry = track_rect.and_then(|track| {
        app.segment_rect(&item_key(selected))
            .map(|item| (item[0] - track[0], item[2]))
    });
    let now = Instant::now();
    let (from, to, animating) =
        app.segment_slide(control, selected, geometry, now, app.icon_still.get());
    let pill = match (from, to) {
        (Some(from), Some(to)) if animating => {
            let t = ((now.saturating_duration_since(
                app.segment_slides
                    .borrow()
                    .get(control)
                    .map_or(now, |slide| slide.start),
            ))
            .as_secs_f32()
                / 0.25)
                .min(1.);
            let t = theme::ease_move(t);
            Some((from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t))
        }
        (_, Some(to)) => Some(to),
        _ => None,
    };

    let mut track = row()
        .key(format!("segmented:{control}"))
        .items_center()
        .gap(2.)
        .padding(2.)
        .radius(6.)
        .border(1., palette.stroke)
        .fill(palette.layer)
        .on_layout_tx({
            let key = track_key.clone();
            move |app: &mut ForkSyncApp, rect, tx| {
                if app.set_segment_rect(&key, rect) {
                    tx.request_poll();
                }
            }
        });
    if let Some((left, width)) = pill {
        let mut pill = el()
            .pin(Some(left - 1.), Some(1.), None, Some(1.))
            .w(width + 2.)
            .radius(5.)
            .border(1., palette.stroke)
            .child(
                el().w_full()
                    .h_full()
                    .radius(4.)
                    .fill(palette.control_checked),
            );
        if palette.control_checked.a >= 1. {
            pill = pill.shadow(1., 2., Color::BLACK.alpha(0.08));
        }
        track = track.child(pill);
    }

    for (index, segment) in segments.into_iter().enumerate() {
        let chosen = index == selected;
        let icon_only = !style.shows_label();
        let color = if chosen { palette.ink } else { palette.muted };
        let mut option = row()
            .key(segment.id.clone())
            .h(26.)
            .center_y()
            .justify_center()
            .gap(6.)
            .px(if icon_only { 8. } else { 10. })
            .radius(4.)
            .cursor(rune::Cursor::Pointer);
        if chosen && pill.is_none() {
            option = option.fill(palette.control_checked);
        }
        if !chosen {
            option = option.hover_group().hover_fill(palette.hover);
        }
        let tip = match segment.count {
            Some(count) if !style.shows_count() => format!("{} {}", segment.label, count),
            _ => segment.label.clone(),
        };
        if style != SegmentStyle::Full {
            option = option.help(tip);
        }
        if let Some(on) = segment.on.clone() {
            option = option.on_press(move |app: &mut ForkSyncApp| on(app));
        }
        option = option.on_layout_tx({
            let key = item_key(index);
            move |app: &mut ForkSyncApp, rect, tx| {
                if app.set_segment_rect(&key, rect) {
                    tx.request_poll();
                }
            }
        });
        if let Some(glyph) = segment.icon {
            let icon_control = format!("seg:{control}:{index}:icon");
            let icon_color = color;
            if !chosen {
                let deduct = icon_control.clone();
                option = option.on_hover(move |app: &mut ForkSyncApp| {
                    app.start_icon(&deduct, false);
                });
            }
            option = option.child(moving_icon_drawn(
                app,
                &icon_control,
                glyph,
                icon_color,
                16.,
            ));
        }
        if style.shows_label() {
            let mut label = text(segment.label.clone())
                .font(styles.plain(13.))
                .color(color)
                .truncate();
            if !chosen {
                label = label.group_color(palette.ink);
            }
            option = option.child(label);
        }
        if let Some(count) = segment.count
            && style.shows_count()
        {
            option = option.child(
                text(count.to_string())
                    .font(styles.plain(13.))
                    .color(palette.faint),
            );
        }
        track = track.child(option);
    }
    track
}

pub fn info_row(palette: &Palette, styles: &TextStyles, label: &str, value: El) -> El {
    row()
        .items_start()
        .gap(12.)
        .py(5.)
        .child(
            text(label.to_owned())
                .font(styles.plain(12.))
                .color(palette.muted)
                .w(76.),
        )
        .child(el().grow(1.).min_w(0.).child(value))
}

/// 图标动效的渲染：没有播放时是静止图标。
pub fn moving_icon_drawn(
    app: &ForkSyncApp,
    control: &str,
    glyph: &'static Icon,
    color: Color,
    side: f32,
) -> El {
    let Some((sx, sy, turn, dx, dy, alpha)) = app.icon_pose(control, glyph) else {
        return icon(glyph, side).color(color);
    };
    icon(glyph, side)
        .color(color)
        .scale_xy(sx, sy)
        .rotate(turn)
        .offset(dx, dy)
        .opacity(alpha)
}

/// 复选框：16×16、4px 圆角、1px 描边；选中为 accent 面 + 11px 对勾。
pub fn checkbox(palette: &Palette, checked: bool, indeterminate: bool) -> El {
    let active = checked || indeterminate;
    let mut face = el()
        .w(16.)
        .h(16.)
        .radius(4.)
        .border(
            1.,
            if active {
                palette.accent
            } else {
                palette.stroke_strong
            },
        )
        .fill(if active {
            palette.accent
        } else {
            palette.background
        })
        .items_center()
        .justify_center();
    if checked {
        face = face.child(icon(&icons::CHECK, 11.).color(palette.on_accent));
    } else if indeterminate {
        face = face.child(el().w(8.).h(1.5).fill(palette.on_accent));
    }
    face
}
