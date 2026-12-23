//! 空气感玻璃通用控件：内容卡片、悬浮玻璃条、胶囊按钮/图标按钮、
//! 输入框面、中性分段胶囊、徽章、复选框、加载与空态；主题色与 GPUI 一致。

use std::{rc::Rc, time::Instant};

use rune::{Align, BackdropBlur, Color, El, Icon, col, el, icon, row, text};

use crate::{
    app::ForkSyncApp,
    icons,
    theme::{self, Palette, TextStyles},
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    /// 次级玻璃胶囊：GPUI `control` 浅面 + 受光描边。
    Plain,
    /// 主题蓝主操作胶囊（GPUI Primary）。
    Accent,
    /// 余烬/危险实心胶囊（GPUI Danger），只用于删除等破坏性操作。
    Danger,
    /// 透明幽灵按钮：仅悬停时出现浅墨洗。
    Ghost,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BadgeTone {
    Neutral,
    Positive,
    Alert,
    Ink,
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

/// 亮度提亮 1.08，仅保留给旧调用点（新界面用调色板里的 hover/press 令牌）。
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

struct ToneColors {
    fill: Color,
    fg: Color,
    hover: Color,
    press: Color,
    rim_top: Color,
    rim_bottom: Color,
    rimmed: bool,
}

impl Tone {
    fn colors(self, palette: &Palette, enabled: bool) -> ToneColors {
        let clear = Color::TRANSPARENT;
        match self {
            Tone::Plain => ToneColors {
                fill: if enabled {
                    palette.control
                } else {
                    palette.control.alpha(0.5)
                },
                fg: if enabled { palette.ink } else { palette.faint },
                hover: palette.glass_hover,
                press: palette.glass_press,
                rim_top: palette.glass_rim_top,
                rim_bottom: palette.glass_rim_bottom,
                rimmed: true,
            },
            Tone::Accent => ToneColors {
                fill: if enabled {
                    palette.accent
                } else {
                    palette.accent.alpha(0.38)
                },
                fg: palette.on_accent,
                hover: theme::mix(palette.accent, palette.on_accent, 0.10),
                press: theme::mix(palette.accent, palette.on_accent, 0.18),
                rim_top: palette.ink_rim_top,
                rim_bottom: palette.ink_rim_bottom,
                rimmed: enabled,
            },
            Tone::Danger => ToneColors {
                fill: if enabled {
                    palette.ember
                } else {
                    palette.ember.alpha(0.38)
                },
                fg: palette.on_danger,
                hover: theme::mix(palette.ember, palette.on_danger, 0.10),
                press: theme::mix(palette.ember, palette.on_danger, 0.18),
                rim_top: palette.ink_rim_top,
                rim_bottom: palette.ink_rim_bottom,
                rimmed: enabled,
            },
            Tone::Ghost => ToneColors {
                fill: clear,
                fg: if enabled { palette.ink } else { palette.faint },
                hover: palette.hover,
                press: palette.press,
                rim_top: clear,
                rim_bottom: clear,
                rimmed: false,
            },
        }
    }
}

/// 胶囊按钮外壳：36px 高、18px 全圆角、玻璃/主题蓝/危险三种语义。
pub fn button(
    key: impl Into<String> + rune::IntoMemoKey,
    palette: &Palette,
    tone: Tone,
    enabled: bool,
) -> El {
    let colors = tone.colors(palette, enabled);
    let mut face = row()
        .key(key)
        .h(36.)
        .px(14.)
        .gap(6.)
        .center_y()
        .justify_center()
        .radius(if palette.shape.control_radius >= 999. {
            18.
        } else {
            palette.shape.control_radius
        })
        .continuous_corners()
        .fill(colors.fill)
        .color(colors.fg)
        .disabled(!enabled);
    if colors.rimmed {
        face = face.border_gradient(0.75, colors.rim_top, colors.rim_bottom);
    }
    if enabled {
        face = face
            .cursor(rune::Cursor::Pointer)
            .hover_fill(colors.hover)
            .press_fill(colors.press);
    }
    face
}

#[allow(clippy::too_many_arguments)]
pub fn icon_text_button(
    app: &ForkSyncApp,
    key: impl Into<String> + rune::IntoMemoKey,
    control: &str,
    glyph: &'static Icon,
    label: impl Into<String>,
    palette: &Palette,
    styles: &TextStyles,
    tone: Tone,
    busy: bool,
    enabled: bool,
) -> El {
    let color = tone.colors(palette, enabled).fg;
    let leading = if busy {
        loading_spinner(&format!("button:{control}"), 16., color)
    } else {
        moving_icon_drawn(app, control, glyph, color, 16.)
    };
    let font = if tone == Tone::Accent {
        styles.semibold(13.)
    } else {
        styles.medium(13.)
    };
    let face = button(key, palette, tone, enabled)
        .child(leading)
        .child(text(label.into()).font(font).color(color).truncate());
    if enabled {
        let control = control.to_owned();
        face.on_hover(move |app: &mut ForkSyncApp| app.start_icon(&control, false))
    } else {
        face
    }
}

pub fn icon_button(
    app: &ForkSyncApp,
    key: impl Into<String> + rune::IntoMemoKey,
    control: &str,
    glyph: &'static Icon,
    palette: &Palette,
    tone: Tone,
    enabled: bool,
) -> El {
    icon_button_tinted(app, key, control, glyph, palette, tone, enabled, None)
}

/// 圆形图标按钮（36×36）；`tint` 可覆盖图标色。
#[allow(clippy::too_many_arguments)]
pub fn icon_button_tinted(
    app: &ForkSyncApp,
    key: impl Into<String> + rune::IntoMemoKey,
    control: &str,
    glyph: &'static Icon,
    palette: &Palette,
    tone: Tone,
    enabled: bool,
    tint: Option<Color>,
) -> El {
    let fg = tint.unwrap_or_else(|| tone.colors(palette, enabled).fg);
    let face = button(key, palette, tone, enabled)
        .w(36.)
        .h(36.)
        .px(0.)
        .gap(0.)
        .radius(18.)
        .justify_center()
        .child(moving_icon_drawn(app, control, glyph, fg, 17.));
    if enabled {
        let control = control.to_owned();
        face.on_hover(move |app: &mut ForkSyncApp| app.start_icon(&control, false))
    } else {
        face
    }
}

/// 可切换的圆形图标按钮：激活态用 surface-2 (tile) 底 + 墨色图标（GPUI 的中性选中态）。
pub fn icon_toggle_button(
    app: &ForkSyncApp,
    key: impl Into<String> + rune::IntoMemoKey,
    control: &str,
    glyph: &'static Icon,
    palette: &Palette,
    active: bool,
    enabled: bool,
) -> El {
    if active {
        let face = button(key, palette, Tone::Plain, enabled)
            .w(36.)
            .h(36.)
            .px(0.)
            .gap(0.)
            .radius(18.)
            .justify_center()
            .fill(palette.tile)
            .border(1., palette.hair)
            .child(moving_icon_drawn(app, control, glyph, palette.ink, 17.));
        if enabled {
            let control = control.to_owned();
            face.on_hover(move |app: &mut ForkSyncApp| app.start_icon(&control, false))
        } else {
            face
        }
    } else {
        icon_button(app, key, control, glyph, palette, Tone::Plain, enabled)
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

/// 输入框面：40px 高、12px 同心圆角（内容卡片 26 − 14 内边距）、tile 底。
/// 聚焦时用主题蓝描边（与 GPUI 输入框焦点口径一致）。
#[allow(clippy::too_many_arguments)]
pub fn input_face(
    key: impl Into<String> + rune::IntoMemoKey,
    palette: &Palette,
    styles: &TextStyles,
    focused: bool,
    _filled: bool,
    placeholder: Option<(&str, f32, f32)>,
    input: El,
) -> El {
    let border = if focused {
        palette.accent.alpha(0.72)
    } else {
        palette.stroke
    };
    let mut face = row()
        .w_full()
        .h_full()
        .center_y()
        .radius(palette.tile_radius())
        .continuous_corners()
        .border(if focused { 1.5 } else { 1. }, border)
        .fill(palette.tile);
    if !focused {
        face = face.hover_fill(theme::mix(palette.tile, palette.ink, 0.035));
    }
    if let Some((text, left, right)) = placeholder {
        face = face.child(input_placeholder(text, left, right, palette, styles));
    }
    col().key(key).h(40.).w_full().child(face.child(input))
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

/// 近白内容卡片：26pt 连续圆角、顶部→底部受光描边、极轻的悬浮阴影，并裁剪子元素。
pub fn card(root: El, palette: &Palette) -> El {
    let rounded = root
        .radius(palette.card_radius())
        .continuous_corners()
        .clip_soft(0.);
    if palette.glass_effect {
        rounded
            .fill(palette.layer)
            .border_gradient(0.75, palette.rim_top, palette.rim_bottom)
            .shadow(8., 36., palette.shadow)
    } else {
        let surface = rounded.fill(palette.surface).border(1., palette.hair);
        if palette.shape.flat {
            surface
        } else {
            surface.shadow(8., 36., palette.shadow)
        }
    }
}

/// 悬浮玻璃条（标题栏/侧栏/底栏/详情操作栏）：模糊窗内内容 + 半透明玻璃染 + 受光描边。
/// 只用于功能控制层，不用于内容卡片。
pub fn glass_bar(root: El, palette: &Palette, radius: f32) -> El {
    let rounded = root.radius(radius).continuous_corners().clip_soft(0.);
    if palette.glass_effect {
        rounded
            .backdrop_blur(
                BackdropBlur::new(16.)
                    .saturate(1.5)
                    .brightness(if palette.dark { 1.08 } else { 1.03 }),
            )
            .fill(palette.glass_strong)
            .border_gradient(0.75, palette.glass_rim_top, palette.glass_rim_bottom)
            .shadow(6., 24., palette.shadow)
    } else {
        rounded.fill(palette.surface).border(1., palette.hair)
    }
}

/// 玻璃面控件（不额外叠加背景模糊，避免玻璃叠玻璃）：半透明浅面 + 受光描边。
pub fn glass_control(root: El, palette: &Palette, radius: f32) -> El {
    let rounded = root.radius(radius).continuous_corners();
    if palette.glass_effect {
        rounded.fill(palette.glass).border_gradient(
            0.75,
            palette.glass_rim_top,
            palette.glass_rim_bottom,
        )
    } else {
        rounded.fill(palette.control).border(1., palette.hair)
    }
}

/// 卡片/列表内的细分割线。
pub fn hairline(palette: &Palette) -> El {
    el().w_full().h(1.).fill(palette.hair)
}

pub fn dot(color: Color, size: f32) -> El {
    el().w(size).h(size).radius(size / 2.).fill(color)
}

/// 胶囊徽章：中性（tile/钛色）、正向（玉色浅底）、错误（余烬浅底）、选中（墨色）。
pub fn badge(
    styles: &TextStyles,
    palette: &Palette,
    label: impl Into<String>,
    tone: BadgeTone,
) -> El {
    let (bg, fg) = match tone {
        BadgeTone::Neutral => (palette.tile, palette.muted),
        BadgeTone::Positive => (palette.jade_wash, palette.jade),
        BadgeTone::Alert => (palette.ember_wash, palette.ember),
        BadgeTone::Ink => (palette.ink, palette.on_ink),
    };
    row()
        .h(24.)
        .px(10.)
        .center_y()
        .radius(12.)
        .continuous_corners()
        .fill(bg)
        .child(
            text(label.into())
                .font(styles.medium(12.))
                .color(fg)
                .truncate(),
        )
}

/// 页面标题：大号系统字体标题 + 钛色副标题，右侧放玻璃圆钮/胶囊。
pub fn page_header(
    palette: &Palette,
    styles: &TextStyles,
    title: &str,
    subtitle: &str,
    actions: El,
) -> El {
    row()
        .w_full()
        .items_center()
        .gap(16.)
        .child(
            col()
                .min_w(0.)
                .gap(2.)
                .child(
                    text(title.to_owned())
                        .font(styles.display(30.))
                        .color(palette.ink)
                        .truncate(),
                )
                .child(
                    text(subtitle.to_owned())
                        .font(styles.plain(13.))
                        .color(palette.muted)
                        .truncate(),
                ),
        )
        .child(el().grow(1.))
        .child(actions)
}

/// 卡片/列表行的图标井：tile 底、发丝描边、同心圆角（卡片 26 − 内边距 14/16 ≈ 10–12）。
pub fn icon_well(
    palette: &Palette,
    glyph: &'static Icon,
    side: f32,
    radius: f32,
    glyph_side: f32,
    color: Color,
) -> El {
    el().size(side, side)
        .radius(radius)
        .continuous_corners()
        .fill(palette.tile)
        .border(1., palette.hair)
        .center()
        .child(icon(glyph, glyph_side).color(color))
}

/// 分组标题：12pt 中字重钛色，用于内容卡片之间的节标题。
pub fn section_caption(styles: &TextStyles, palette: &Palette, label: &str) -> El {
    text(label.to_owned())
        .font(styles.medium(12.))
        .color(palette.muted)
}

/// 加载指示器：细轨道环 + 12 点方向的实心点，1.2 秒一圈。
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
                .border(stroke, color.alpha(0.2)),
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
        glass_orb(
            palette,
            loading_spinner("page-loading", 26., palette.accent),
        ),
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
        glass_orb(palette, icon(glyph, 26.).color(palette.ink)),
        title,
        hint,
        action,
    )
}

/// 空态/加载态的 64pt 玻璃圆球：唯一允许的「插图」，内部只放墨色线性图标。
fn glass_orb(palette: &Palette, glyph: El) -> El {
    glass_control(el().size(64., 64.), palette, 32.)
        .center()
        .shadow(4., 16., palette.shadow)
        .child(glyph)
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
        .gap(12.)
        // 空态上方的一团空气微光（air-mint @ 0.5），只作氛围，不承载语义。
        .radial_gradient(
            [0.5, 0.32],
            300.,
            [
                (0.0, palette.air_mint.alpha(0.55)),
                (1.0, palette.air_mint.alpha(0.0)),
            ],
        )
        .child(leading)
        .child(
            text(title.to_owned())
                .font(styles.title(20.))
                .color(palette.ink),
        )
        .child(
            text(hint.to_owned())
                .font(styles.body(14.))
                .color(palette.muted)
                .max_w(400.)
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

/// 胶囊分段控件：40px 高轨道（surface 底 + 发丝描边），选中项为 surface-2 (tile)
/// 胶囊 + 发丝描边与墨色文字，未选项为钛色中字（与 GPUI 的分段配色一致）。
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
        .h(40.)
        .items_center()
        .gap(2.)
        .padding(3.)
        .radius(20.)
        .continuous_corners()
        .border(1., palette.hair)
        .fill(palette.surface)
        .on_layout_tx({
            let key = track_key.clone();
            move |app: &mut ForkSyncApp, rect, tx| {
                if app.set_segment_rect(&key, rect) {
                    tx.request_poll();
                }
            }
        });
    if let Some((left, width)) = pill {
        let pill = el()
            .pin(Some(left), Some(3.), None, Some(3.))
            .w(width)
            .radius(17.)
            .continuous_corners()
            .fill(palette.tile)
            .border(1., palette.hair);
        track = track.child(pill);
    }

    for (index, segment) in segments.into_iter().enumerate() {
        let chosen = index == selected;
        let icon_only = !style.shows_label();
        let color = if chosen { palette.ink } else { palette.muted };
        let mut option = row()
            .key(segment.id.clone())
            .h(34.)
            .center_y()
            .justify_center()
            .gap(6.)
            .px(if icon_only { 0. } else { 12. })
            .radius(17.)
            .continuous_corners()
            .cursor(rune::Cursor::Pointer);
        if icon_only {
            option = option.w(34.);
        }
        if chosen && pill.is_none() {
            option = option.fill(palette.tile).border(1., palette.hair);
        }
        if !chosen {
            option = option.hover_fill(palette.hover);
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
            let font = if chosen {
                styles.semibold(13.)
            } else {
                styles.medium(13.)
            };
            option = option.child(
                text(segment.label.clone())
                    .font(font)
                    .color(color)
                    .truncate(),
            );
        }
        if let Some(count) = segment.count
            && style.shows_count()
        {
            let count_color = if chosen { palette.muted } else { palette.faint };
            option = option.child(
                text(count.to_string())
                    .font(styles.medium(13.))
                    .color(count_color),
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
        .px(12.)
        .py(9.)
        .child(
            text(label.to_owned())
                .font(styles.medium(12.))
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

/// 复选框：18×18、6px 连续圆角、1.25px 描边；选中为主题蓝面 + 12px 对勾。
pub fn checkbox(palette: &Palette, checked: bool, indeterminate: bool) -> El {
    let active = checked || indeterminate;
    let mut face = el()
        .w(18.)
        .h(18.)
        .radius(6.)
        .continuous_corners()
        .border(
            1.25,
            if active {
                palette.accent
            } else {
                palette.stroke_strong
            },
        )
        .fill(if active { palette.accent } else { palette.tile })
        .items_center()
        .justify_center();
    if checked {
        face = face.child(icon(&icons::CHECK, 12.).color(palette.on_accent));
    } else if indeterminate {
        face = face.child(el().w(9.).h(2.).radius(1.).fill(palette.on_accent));
    }
    face
}
