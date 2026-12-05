use std::cell::RefCell;
use std::collections::HashMap;
use std::time::Duration;

use gpui_kit::assets::IconName;
use gpui_kit::base::Button;
use gpui_kit::base::ElementExt as _;
use gpui_kit::component::Icon;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::theme::{self, Palette};
use crate::ui::icon_motion;

/// Argus 按钮的色调：默认、主色、危险、幽灵。
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Plain,
    Accent,
    Danger,
    Ghost,
}

/// 与 Argus 相同的提亮（界面的 `filter: brightness(1.08)`）。
fn brighter(color: Hsla) -> Hsla {
    Hsla {
        l: (color.l * 1.08).min(1.),
        ..color
    }
}

impl Tone {
    fn colors(self, palette: &Palette) -> (Hsla, Hsla, Hsla) {
        let clear = palette.background.opacity(0.);
        match self {
            Tone::Plain => (palette.control, palette.ink, palette.stroke),
            Tone::Accent => (palette.accent, palette.on_accent, clear),
            Tone::Danger => (palette.danger, palette.on_danger, clear),
            Tone::Ghost => (clear, palette.ink, clear),
        }
    }
}

/// Argus 的 `.btn`：32px 高、1px 描边（默认按钮底部更强）、4px 圆角、13px 文字。
/// 直接用基础按钮着色，不让组件库 0.11 的 Button 变体按主题令牌重新着色。
pub fn button(id: impl Into<ElementId>, palette: &Palette, tone: Tone) -> Button {
    let palette = *palette;
    let (bg, fg, border) = tone.colors(&palette);
    Button::new(id)
        .relative()
        .h(px(32.))
        .px(px(12.))
        .flex_shrink_0()
        .gap(px(6.))
        .rounded(px(4.))
        .border_1()
        .border_color(border)
        .bg(bg)
        .text_color(fg)
        .text_size(theme::font(13.))
        .font_weight(theme::LABEL_WEIGHT)
        .whitespace_nowrap()
        .hover(move |style| {
            style.bg(match tone {
                Tone::Plain => palette.control_hover,
                Tone::Ghost => palette.hover,
                Tone::Accent => brighter(palette.accent),
                Tone::Danger => brighter(palette.danger),
            })
        })
        .active(move |style| match tone {
            Tone::Plain | Tone::Ghost => style.bg(palette.press).text_color(palette.muted),
            Tone::Accent => style.bg(palette.accent.opacity(0.9)),
            Tone::Danger => style.bg(palette.danger.opacity(0.9)),
        })
        .when(tone == Tone::Plain, |button| {
            button.child(control_edge(&palette))
        })
}

/// 带图标与文字的按钮：图标在前、文字在后，图标可播放悬浮动效。
/// 与 `Button::icon().label()` 使用同一套内容布局，但不走组件内置图标，
/// 以便把图标换成可动画的元素。
pub fn icon_text_button(
    id: impl Into<ElementId>,
    control: impl Into<SharedString>,
    icon: IconName,
    label: impl Into<SharedString>,
    palette: &Palette,
    tone: Tone,
    busy: bool,
) -> Button {
    let control: SharedString = control.into();
    let label: SharedString = label.into();
    // 忙碌时图标换成加载指示器；颜色沿用按钮文字色，保证各色调下都协调。
    let (_, foreground, _) = tone.colors(palette);
    let leading = if busy {
        loading_spinner(&control, 16., foreground)
    } else {
        icon_motion::moving_icon(&control, icon, None, None)
    };
    button(id, palette, tone)
        .accessibility_label(label.clone())
        .child(leading)
        .child(div().whitespace_nowrap().child(label))
}

/// 给按钮套一层相对容器并覆盖悬浮探针：指针进入按钮时启动图标动效。
pub fn with_icon_probe(button: Button, control: impl Into<SharedString>) -> Div {
    let control: SharedString = control.into();
    div()
        .relative()
        .flex_shrink_0()
        .child(button)
        .child(icon_motion::icon_probe(&control))
}

/// Argus 风格的方形图标按钮（32×32、4px 圆角），图标可播放悬浮动效。
pub fn icon_button(
    control: impl Into<SharedString>,
    icon: IconName,
    palette: &Palette,
    tone: Tone,
) -> Button {
    let control: SharedString = control.into();
    button(control.clone(), palette, tone)
        .w(px(32.))
        .px(px(0.))
        .child(icon_motion::moving_icon(&control, icon, None, None))
}

/// Argus 控制面的更强底边（`control_edge`）：Flux 工具栏按钮与输入框共用。
pub fn control_edge(palette: &Palette) -> Div {
    div()
        .absolute()
        .left(px(3.))
        .right(px(3.))
        .bottom(px(-1.))
        .h(px(1.))
        .bg(palette.control_edge)
}

/// 输入框获得内容时的 accent 底边，叠在 1px 描边之上。
pub fn accent_edge(color: Hsla, width: Pixels) -> Div {
    div()
        .absolute()
        .left(px(3.))
        .right(px(3.))
        .bottom_0()
        .h(width)
        .bg(color)
}

/// Argus 的 `::placeholder`：绝对定位在输入文字起点，13px、ink-3、单行。
pub fn input_placeholder(text: &str, left: Pixels, right: Pixels, palette: &Palette) -> Div {
    div()
        .absolute()
        .top_0()
        .bottom_0()
        .left(left)
        .right(right)
        .flex()
        .items_center()
        .overflow_hidden()
        .whitespace_nowrap()
        .text_size(theme::font(13.))
        .line_height(relative(1.25))
        .text_color(palette.faint)
        .child(text.to_owned())
}

/// Argus 的输入框面（标题栏搜索框与全部表单输入框共用）：32px 高、4px 圆角。
/// 空闲：`control` 面 + `stroke` 描边 + 更强底边，悬停提亮；
/// 聚焦：`layer_strong` 面 + 2px accent 底边；
/// 有内容：accent 55% 描边 + 淡 accent 面 + 1px accent 底边。
pub fn input_face(
    id: impl Into<ElementId>,
    palette: &Palette,
    focused: bool,
    filled: bool,
    placeholder: Option<(&str, Pixels, Pixels)>,
    input: impl IntoElement,
) -> Stateful<Div> {
    let (border, background) = if filled {
        (
            palette.accent.opacity(0.55),
            theme::mix(palette.control, palette.accent, 0.09),
        )
    } else {
        // 常态直接使用可输入/聚焦时的白色层面：灰色 control 面看起来像禁用。
        (palette.stroke, palette.layer_strong)
    };
    let edge = if focused {
        Some(px(2.))
    } else {
        filled.then_some(px(1.))
    };
    let face = div()
        .relative()
        .size_full()
        .flex()
        .items_center()
        .rounded(px(4.))
        .border_1()
        .border_color(border)
        .bg(background)
        .when(!filled && !focused, {
            let palette = *palette;
            // 悬停只淡淡提亮一层 accent，不再回到灰色的 control 面。
            move |this| {
                this.hover(move |style| {
                    style.bg(theme::mix(palette.layer_strong, palette.accent, 0.05))
                })
            }
        })
        .when(edge.is_none(), |this| this.child(control_edge(palette)))
        .when_some(placeholder, |this, (text, left, right)| {
            this.child(input_placeholder(text, left, right, palette))
        })
        .child(input);
    div()
        .id(id)
        .relative()
        .h(px(32.))
        .child(face)
        .when_some(edge, |this, width| {
            this.child(accent_edge(palette.accent, width))
        })
}

/// Argus 的 32×32 工具按钮面：描边 + `control` 底色 + 更强底边，
/// 悬停/按下使用 Fluent 控件色。调用方决定内容（图标、旋转指示器）。
pub fn tool_face(id: impl Into<ElementId>, palette: &Palette) -> Button {
    button(id, palette, Tone::Plain).w(px(32.)).px(px(0.))
}

/// 32×32 的图标工具按钮（刷新、详情栏开关等）：图标可播放悬浮动效，
/// 加载时原地换成旋转指示器；`toggled` 为真时图标用主题色（与 Argus 的
/// 按下面一致，例如详情栏打开时的面板按钮）。
pub fn tool_button(
    control: impl Into<SharedString>,
    palette: &Palette,
    icon: IconName,
    loading: bool,
    toggled: bool,
) -> Button {
    let control: SharedString = control.into();
    let face = tool_face(control.clone(), palette);
    if loading {
        face.child(loading_spinner(&control, 16., palette.ink))
    } else {
        let color = toggled.then_some(palette.accent);
        face.child(icon_motion::moving_icon(&control, icon, color, None))
    }
}

/// 纯文本 tooltip：`div().tooltip(...)` 需要返回视图的闭包，这里统一包装。
pub fn text_tooltip(
    text: impl Into<SharedString>,
) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    let text: SharedString = text.into();
    move |window, cx| gpui_kit::component::tooltip::Tooltip::new(text.clone()).build(window, cx)
}

pub fn card(palette: &Palette) -> Div {
    div()
        .rounded(px(theme::CARD_RADIUS))
        .border_1()
        .border_color(palette.stroke)
        .bg(palette.layer)
}

pub fn dot(color: Hsla, size: f32) -> Div {
    div()
        .w(px(size))
        .h(px(size))
        .rounded(px(size / 2.))
        .bg(color)
        .flex_shrink_0()
}

/// Argus 的页面栏：单行 32px，20px display 标题与副标题同行，右侧放工具按钮。
pub fn page_header(
    palette: &Palette,
    title: impl Into<SharedString>,
    subtitle: impl Into<SharedString>,
    actions: impl IntoElement,
) -> AnyElement {
    div()
        .h(px(32.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap_4()
        .child(
            div()
                .min_w_0()
                .flex()
                .items_baseline()
                .gap_2()
                .child(
                    div()
                        .flex_shrink_0()
                        .whitespace_nowrap()
                        .font_family(theme::display())
                        .text_size(theme::font(20.))
                        // Argus 的中文标题最终由 YaHei UI 常规字面渲染，
                        // 这里用同一个标签字重保持观感一致。
                        .font_weight(theme::LABEL_WEIGHT)
                        .child(title.into()),
                )
                .child(
                    div()
                        .min_w_0()
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .text_size(theme::font(12.))
                        .text_color(palette.muted)
                        .child(subtitle.into()),
                ),
        )
        .child(div().flex_1())
        .child(actions)
        .into_any_element()
}

/// Orbit 桌面端加载指示器的几何尺寸。
///
/// 比例与原实现一致：描边 8%、绕行半径 42%、点半径 34%；
/// 描边取整到物理像素，避免细环发虚。
struct SpinnerGeometry {
    stroke: f32,
    radius: f32,
    dot_radius: f32,
}

fn spinner_geometry(side: f32) -> SpinnerGeometry {
    let stroke = (side * 0.08).round().max(1.);
    let radius = (side - stroke) / 2.;
    SpinnerGeometry {
        stroke,
        radius,
        dot_radius: radius * 0.34,
    }
}

/// Orbit 风格的加载指示器：细轨道环内有一个 12 点方向的实心点，
/// 整组以 1.2 秒一圈匀速旋转；开启“减少动态效果”时停在初始姿态。
///
/// `control` 用于区分同一界面内同时出现的多个指示器。
pub fn loading_spinner(control: &str, side: f32, color: Hsla) -> AnyElement {
    div()
        .w(px(side))
        .h(px(side))
        .flex_shrink_0()
        .with_animation(
            ElementId::Name(SharedString::from(format!("loading-spinner:{control}"))),
            Animation::new(Duration::from_millis(1200)).repeat(),
            move |this, delta| {
                this.child(spinner_canvas(side, color, delta * std::f32::consts::TAU))
            },
        )
        .into_any_element()
}

/// 绘制一帧：轨道环固定，实心点沿轨道顺时针绕行。
fn spinner_canvas(side: f32, color: Hsla, angle: f32) -> impl IntoElement {
    let geometry = spinner_geometry(side);
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _cx| {
            let center = bounds.center();
            let mut ring = PathBuilder::stroke(px(geometry.stroke));
            push_circle(&mut ring, center, px(geometry.radius));
            if let Ok(path) = ring.build() {
                window.paint_path(path, color.opacity(0.28));
            }
            let orbit = geometry.radius * 0.42;
            let dot_center = point(
                center.x + px(orbit * angle.sin()),
                center.y - px(orbit * angle.cos()),
            );
            let mut dot = PathBuilder::fill();
            push_circle(&mut dot, dot_center, px(geometry.dot_radius));
            if let Ok(path) = dot.build() {
                window.paint_path(path, color);
            }
        },
    )
    .size_full()
}

/// 用两段半圆弧拼出一个整圆；`builder` 决定描边还是填充。
fn push_circle(builder: &mut PathBuilder, center: Point<Pixels>, radius: Pixels) {
    let left = point(center.x - radius, center.y);
    let right = point(center.x + radius, center.y);
    builder.move_to(left);
    builder.arc_to(point(radius, radius), px(0.), false, true, right);
    builder.arc_to(point(radius, radius), px(0.), false, true, left);
    builder.close();
}

/// 加载中的占位状态：Orbit 风格旋转指示器 + 标题 + 提示。
pub fn loading_state(
    palette: &Palette,
    title: impl Into<SharedString>,
    hint: impl Into<SharedString>,
) -> AnyElement {
    state_layout(
        palette,
        loading_spinner("page-loading", 40., palette.faint),
        title.into(),
        hint.into(),
        None,
    )
}

pub fn empty_state(
    palette: &Palette,
    icon: IconName,
    title: impl Into<SharedString>,
    hint: impl Into<SharedString>,
    action: Option<AnyElement>,
) -> AnyElement {
    state_layout(
        palette,
        Icon::new(icon)
            .size(px(40.))
            .text_color(palette.faint)
            .into_any_element(),
        title.into(),
        hint.into(),
        action,
    )
}

/// 占位状态的公共布局：指示器、标题、提示与可选操作。
fn state_layout(
    palette: &Palette,
    leading: AnyElement,
    title: SharedString,
    hint: SharedString,
    action: Option<AnyElement>,
) -> AnyElement {
    div()
        .size_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(10.))
        .child(leading)
        .child(
            div()
                .text_size(theme::font(13.5))
                .font_weight(theme::LABEL_WEIGHT)
                .child(title),
        )
        .child(
            div()
                .max_w(px(360.))
                .text_center()
                .text_size(theme::font(12.5))
                .text_color(palette.muted)
                .child(hint),
        )
        .when_some(action, |this, action| this.child(action))
        .into_any_element()
}

/// 分段选项的点击回调。
type SegmentClick = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// 分段控件的一个选项。
pub struct Segment {
    id: SharedString,
    label: SharedString,
    icon: Option<IconName>,
    count: Option<usize>,
    selected: bool,
    on_click: Option<SegmentClick>,
}

impl Segment {
    pub fn new(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        selected: bool,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            count: None,
            selected,
            on_click: None,
        }
    }

    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn count(mut self, count: usize) -> Self {
        self.count = Some(count);
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Pill {
    left: f32,
    width: f32,
}

struct Slide {
    selected: usize,
    /// 选择每变化一次加一，用作动画 id，确保每次切换都重新滑动。
    generation: u64,
    from: Option<Pill>,
    to: Option<Pill>,
}

thread_local! {
    static SEGMENT_ANCHORS: RefCell<HashMap<SharedString, Bounds<Pixels>>> =
        RefCell::new(HashMap::new());
    static SEGMENT_SLIDES: RefCell<HashMap<SharedString, Slide>> = RefCell::new(HashMap::new());
}

/// 记录轨道或选项的窗口坐标；几何变化时请求一次重绘，让胶囊在下一帧就位。
fn remember_segment_anchor(
    key: SharedString,
) -> impl Fn(Bounds<Pixels>, &mut Window, &mut App) + 'static {
    move |bounds, window, cx| {
        let changed = SEGMENT_ANCHORS
            .with(|anchors| anchors.borrow_mut().insert(key.clone(), bounds) != Some(bounds));
        if changed {
            let view = window.current_view();
            window.defer(cx, move |_, cx| cx.notify(view));
        }
    }
}

/// 推进一次分段控件的滑动状态：选择变化时把旧胶囊位置记为起点，
/// 代号加一以重启动画；同一选择的重绘保持代号不变。
fn update_slide(
    slide: &mut Slide,
    selected: usize,
    geometry: Option<Pill>,
) -> (Option<Pill>, Option<Pill>, u64) {
    if slide.selected != selected {
        slide.from = slide.to;
        slide.selected = selected;
        slide.generation += 1;
    }
    if geometry.is_some() {
        slide.to = geometry;
    }
    (slide.from, slide.to, slide.generation)
}

/// 分段控件的紧凑层级：宽度不足时逐级省略计数与文字，避免控件被裁切。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SegmentStyle {
    /// 图标 + 文字 + 计数（宽表格）。
    Full,
    /// 图标 + 文字（隐藏计数）。
    WithoutCounts,
    /// 仅图标，名称放进 tooltip（窄表格，对应 Argus 的紧凑层级）。
    Icons,
}

impl SegmentStyle {
    fn shows_label(self) -> bool {
        !matches!(self, Self::Icons)
    }

    fn shows_count(self) -> bool {
        matches!(self, Self::Full)
    }
}

/// 按表格可用宽度选择分段控件的紧凑层级；阈值随字号缩放。
/// 工具栏右侧已有检查状态、同步选中与详情开关，状态分段需要更早收起，
/// 避免右侧操作按钮被卡片裁切。
pub fn segment_style(table_width: f32) -> SegmentStyle {
    let scale = f32::from(theme::font(13.)) / 13.;
    if table_width >= 940. * scale {
        SegmentStyle::Full
    } else if table_width >= 700. * scale {
        SegmentStyle::WithoutCounts
    } else {
        SegmentStyle::Icons
    }
}

/// Argus 分段控件：轨道 + 可滑动的描边胶囊 + 图标/文字选项。
pub fn segmented(
    control: impl Into<SharedString>,
    palette: &Palette,
    style: SegmentStyle,
    segments: Vec<Segment>,
) -> AnyElement {
    let palette = *palette;
    let control: SharedString = control.into();
    let selected = segments
        .iter()
        .position(|segment| segment.selected)
        .unwrap_or(0);
    let track_key = SharedString::from(format!("seg:{control}"));
    let item_key = |index: usize| SharedString::from(format!("seg:{control}:{index}"));
    let geometry = SEGMENT_ANCHORS.with(|anchors| {
        let anchors = anchors.borrow();
        let track = anchors.get(&track_key)?;
        let item = anchors.get(&item_key(selected))?;
        Some(Pill {
            left: f32::from(item.left() - track.left()),
            width: f32::from(item.size.width),
        })
    });
    // 选择变化时记下旧几何与新几何；首次布局不播放滑动。
    let (from, to, generation) = SEGMENT_SLIDES.with(|slides| {
        let mut slides = slides.borrow_mut();
        let slide = slides.entry(control.clone()).or_insert(Slide {
            selected,
            generation: 0,
            from: None,
            to: geometry,
        });
        update_slide(slide, selected, geometry)
    });
    let mut track = div()
        .id(SharedString::from(format!("segmented:{control}")))
        .relative()
        .flex()
        .items_center()
        .gap(px(2.))
        .p(px(2.))
        .flex_shrink_0()
        .rounded(px(6.))
        .border_1()
        .border_color(palette.stroke)
        .bg(palette.layer)
        .on_prepaint(remember_segment_anchor(track_key.clone()));
    if let Some(to) = to {
        // 胶囊 = 选项的盒 + 1px 描边；面画在描边内部，阴影只在亮色不透明面上绘制。
        let pill = div()
            .absolute()
            .top(px(1.))
            .bottom(px(1.))
            .left(px(to.left - 1.))
            .w(px(to.width + 2.))
            .rounded(px(5.))
            .border_1()
            .border_color(palette.stroke)
            .child(
                div()
                    .size_full()
                    .rounded(px(4.))
                    .bg(palette.control_checked),
            )
            .when(palette.control_checked.a >= 1., |this| {
                this.shadow(vec![BoxShadow {
                    color: hsla(0., 0., 0., 0.08),
                    offset: point(px(0.), px(1.)),
                    blur_radius: px(2.),
                    spread_radius: px(0.),
                    inset: false,
                }])
            });
        let pill = match (from, generation > 0) {
            (Some(from), true) if !icon_motion::still() && from != to => pill
                .with_animation(
                    ElementId::NamedInteger(
                        SharedString::from(format!("seg-slide:{control}")),
                        generation,
                    ),
                    Animation::new(Duration::from_millis(250)),
                    move |pill, delta| {
                        let t = theme::ease_move(delta);
                        let left = from.left + (to.left - from.left) * t;
                        let width = from.width + (to.width - from.width) * t;
                        pill.left(px(left - 1.)).w(px(width + 2.))
                    },
                )
                .into_any_element(),
            _ => pill.into_any_element(),
        };
        track = track.child(pill);
    }
    for (index, segment) in segments.into_iter().enumerate() {
        let Segment {
            id,
            label,
            icon,
            count,
            selected: _,
            on_click,
        } = segment;
        let chosen = index == selected;
        let option_control = SharedString::from(format!("{track_key}:{index}"));
        let has_icon = icon.is_some();
        let icon_only = !style.shows_label();
        let tip: SharedString = match count {
            Some(count) if !style.shows_count() => format!("{label} {count}").into(),
            _ => label.clone(),
        };
        let mut option = div()
            .id(id)
            .relative()
            .h(px(26.))
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .gap(px(6.))
            .px(px(if icon_only { 8. } else { 10. }))
            .rounded(px(4.))
            .cursor_pointer()
            .whitespace_nowrap()
            .text_size(theme::font(13.))
            .text_color(if chosen { palette.ink } else { palette.muted })
            // 首帧还没有测量结果：由选中项自己先画胶囊面，下一帧换成真正的胶囊。
            .when(chosen && to.is_none(), |this| {
                this.bg(palette.control_checked)
            })
            .when(!chosen, |this| {
                this.hover(move |style| style.bg(palette.hover).text_color(palette.ink))
            })
            .when(style != SegmentStyle::Full, |this| {
                this.tooltip(text_tooltip(tip.clone()))
            })
            .on_click(move |event, window, cx| {
                if let Some(handler) = &on_click {
                    handler(event, window, cx);
                }
            })
            .on_prepaint(remember_segment_anchor(item_key(index)));
        if let Some(icon) = icon {
            let color = if chosen { palette.ink } else { palette.muted };
            option = option.child(icon_motion::moving_icon(
                &option_control,
                icon,
                Some(color),
                None,
            ));
        }
        if style.shows_label() {
            option = option.child(label);
        }
        if let Some(count) = count
            && style.shows_count()
        {
            option = option.child(div().text_color(palette.faint).child(count.to_string()));
        }
        // 与 Argus 一致：只有未选中项在悬停时播放图标动效。
        if !chosen && has_icon {
            option = option.child(icon_motion::icon_probe(&option_control));
        }
        track = track.child(option);
    }
    track.into_any_element()
}

pub fn info_row(
    palette: &Palette,
    label: impl Into<SharedString>,
    value: impl IntoElement,
) -> AnyElement {
    div()
        .flex()
        .items_start()
        .gap_3()
        .py(px(5.))
        .child(
            div()
                .w(px(76.))
                .flex_shrink_0()
                .text_size(theme::font(12.))
                .text_color(palette.muted)
                .child(label.into()),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .text_size(theme::font(12.5))
                .child(value),
        )
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::{Pill, SegmentStyle, Slide, segment_style, spinner_geometry, update_slide};

    #[test]
    fn spinner_geometry_keeps_the_dot_inside_the_track() {
        for side in [16., 24., 32., 40., 64.] {
            let geometry = spinner_geometry(side);
            let inner_edge = geometry.radius - geometry.stroke / 2.;
            let dot_far_edge = geometry.radius * 0.42 + geometry.dot_radius;
            assert!(dot_far_edge < inner_edge, "side={side}");
            assert!(geometry.radius > geometry.dot_radius, "side={side}");
        }
    }

    fn slide(selected: usize, to: Option<Pill>) -> Slide {
        Slide {
            selected,
            generation: 0,
            from: None,
            to,
        }
    }

    #[test]
    fn first_layout_places_the_pill_without_sliding() {
        let mut slide = slide(0, None);
        let pill = Pill {
            left: 2.,
            width: 80.,
        };
        assert_eq!(
            update_slide(&mut slide, 0, Some(pill)),
            (None, Some(pill), 0)
        );
    }

    #[test]
    fn choosing_another_option_slides_from_the_old_pill() {
        let first = Pill {
            left: 2.,
            width: 80.,
        };
        let second = Pill {
            left: 120.,
            width: 92.,
        };
        let mut slide = slide(0, Some(first));
        assert_eq!(
            update_slide(&mut slide, 2, Some(second)),
            (Some(first), Some(second), 1)
        );
    }

    #[test]
    fn re_rendering_with_the_same_choice_keeps_the_animation_id() {
        let pill = Pill {
            left: 2.,
            width: 80.,
        };
        let mut slide = slide(1, Some(pill));
        assert_eq!(
            update_slide(&mut slide, 1, Some(pill)),
            (None, Some(pill), 0)
        );
        // 窗口缩放后新几何直接落位，不重播滑动。
        let moved = Pill {
            left: 4.,
            width: 90.,
        };
        assert_eq!(
            update_slide(&mut slide, 1, Some(moved)),
            (None, Some(moved), 0)
        );
    }

    #[test]
    fn segmented_style_steps_down_as_the_table_narrows() {
        // 默认字号（1.0）：宽表格保留计数，中宽隐藏计数，窄表格只留图标。
        assert_eq!(segment_style(1000.), SegmentStyle::Full);
        assert_eq!(segment_style(800.), SegmentStyle::WithoutCounts);
        assert_eq!(segment_style(520.), SegmentStyle::Icons);
    }
}
