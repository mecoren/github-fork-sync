//! Procreate-inspired 皮肤的纯视觉原语与压感笔触引擎。
//!
//! 只借鉴色彩、字体、圆角与排版语言，不使用 Procreate 的商标、Logo 或业务素材。
//! 所有数字与文案来自本应用真实仓库 / Token / 设置数据；画布永远比工具层更黑。

use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use time::{Month, OffsetDateTime, Weekday};

use crate::theme::{self, Palette, ProcreateSkin};

/// 绘图板 / 画布圆角 6、浮出面板圆角 13、工具条 44、画布绘图参考线 24pt（规范 §1、§5）。
pub const CANVAS_RADIUS: f32 = 6.;
pub const PANEL_RADIUS: f32 = 13.;
pub const GRID_STEP: f32 = 24.;
pub const MARGIN: f32 = 16.;
pub const COLUMN: f32 = 900.;

/// 卡片 / 工具栏标题统一用系统字；不引入商业字体文件。
pub fn sans() -> SharedString {
    theme::sans()
}

pub fn display() -> SharedString {
    theme::display()
}

pub fn tabular(div: Div) -> Div {
    div.font_features(theme::tabular())
}

pub fn today() -> String {
    let now = OffsetDateTime::now_local().unwrap_or_else(|_| OffsetDateTime::now_utc());
    let month = match now.month() {
        Month::January => "1月",
        Month::February => "2月",
        Month::March => "3月",
        Month::April => "4月",
        Month::May => "5月",
        Month::June => "6月",
        Month::July => "7月",
        Month::August => "8月",
        Month::September => "9月",
        Month::October => "10月",
        Month::November => "11月",
        Month::December => "12月",
    };
    let weekday = match now.weekday() {
        Weekday::Monday => "周一",
        Weekday::Tuesday => "周二",
        Weekday::Wednesday => "周三",
        Weekday::Thursday => "周四",
        Weekday::Friday => "周五",
        Weekday::Saturday => "周六",
        Weekday::Sunday => "周日",
    };
    format!("{month}{}日 · {weekday}", now.day())
}

fn procreate(palette: &Palette) -> ProcreateSkin {
    palette
        .procreate
        .expect("procreate primitives need procreate palette")
}

// ===========================================================================
// 压感笔触引擎（规范 §4）
// ===========================================================================

/// 一个圆形笔印（dab）：路径上按固定种子抖动透明度、直径与法线偏移，叠加成颗粒干笔。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StrokeDab {
    pub x: f32,
    pub y: f32,
    pub radius: f32,
    pub alpha: f32,
    /// 沿笔触弧长的进度 0..=1（用于起笔淡入与收笔收尖，也便于纯函数测试）。
    pub progress: f32,
}

/// 笔压半径：sqrt 尺度；低值 0 时半径取最大半径的 25%（直径 = 最大直径的 25%），
/// 低值段也能读成一笔而不是看不见的发丝。
pub fn pressure_radius(value: u32, max_value: u32, max_diameter: f32) -> f32 {
    let max_radius = max_diameter * 0.5;
    if max_value == 0 {
        return max_radius * 0.25;
    }
    let ratio = (value as f32 / max_value as f32).clamp(0., 1.);
    max_radius * (0.25 + 0.75 * ratio.sqrt())
}

/// Catmull-Rom 采样点：`(x, y, 归一化 sqrt 笔压 0..1)`。
fn catmull_rom_samples(values: &[u32], width: f32, height: f32) -> Vec<(f32, f32, f32)> {
    let vals: Vec<f32> = if values.len() == 1 {
        vec![values[0] as f32, values[0] as f32]
    } else {
        values.iter().map(|v| *v as f32).collect()
    };
    if vals.is_empty() || width <= 1. || height <= 1. {
        return Vec::new();
    }
    let max_v = vals.iter().copied().fold(0f32, f32::max).max(1.);
    let pad_x = (width * 0.07).clamp(8., 26.);
    let pad_y = (height * 0.16).clamp(10., 28.);
    let x_start = pad_x;
    let x_end = (width - pad_x).max(x_start + 4.);
    let plot_top = pad_y;
    let plot_h = (height - pad_y * 2.).max(6.);
    let points: Vec<(f32, f32, f32)> = vals
        .iter()
        .enumerate()
        .map(|(index, value)| {
            let x = if vals.len() <= 1 {
                x_start
            } else {
                x_start + (x_end - x_start) * index as f32 / (vals.len() - 1) as f32
            };
            let pressure = (*value / max_v).clamp(0., 1.).sqrt();
            let y = plot_top + (1. - pressure) * plot_h;
            (x, y, pressure)
        })
        .collect();
    if points.len() == 1 {
        return points;
    }
    let steps = 20usize;
    let mut samples = Vec::with_capacity((points.len() - 1) * steps + 1);
    for seg in 0..points.len() - 1 {
        let p0 = points[seg.saturating_sub(1)];
        let p1 = points[seg];
        let p2 = points[seg + 1];
        let p3 = points[(seg + 2).min(points.len() - 1)];
        for step in 0..steps {
            let t = step as f32 / steps as f32;
            let t2 = t * t;
            let t3 = t2 * t;
            let cx = 0.5
                * ((2. * p1.0)
                    + (-p0.0 + p2.0) * t
                    + (2. * p0.0 - 5. * p1.0 + 4. * p2.0 - p3.0) * t2
                    + (-p0.0 + 3. * p1.0 - 3. * p2.0 + p3.0) * t3);
            let cy = 0.5
                * ((2. * p1.1)
                    + (-p0.1 + p2.1) * t
                    + (2. * p0.1 - 5. * p1.1 + 4. * p2.1 - p3.1) * t2
                    + (-p0.1 + 3. * p1.1 - 3. * p2.1 + p3.1) * t3);
            let cp = p1.2 + (p2.2 - p1.2) * t;
            samples.push((cx, cy, cp));
        }
    }
    let last = *points.last().expect("at least two points");
    samples.push(last);
    samples
}

fn next_rand(state: &mut u32) -> f32 {
    // xorshift32：固定种子下每次画出同一笔，不随帧抖动。
    let mut x = *state;
    x ^= x << 13;
    x ^= x >> 17;
    x ^= x << 5;
    *state = x;
    (x as f64 / u32::MAX as f64) as f32
}

/// 生成压感笔触的圆印序列：√ 尺度、Catmull-Rom 曲线、间距 = 直径 × 0.12（至少 0.6pt）、
/// 起笔 8% 淡入、收笔 6% 收尖到 20%，颗粒透明度 0.10–0.42、直径 ±12%、法线偏移 ±18%。
pub fn stroke_dabs(values: &[u32], width: f32, height: f32, seed: u32) -> Vec<StrokeDab> {
    let samples = catmull_rom_samples(values, width, height);
    if samples.len() < 2 {
        return Vec::new();
    }
    let max_d = (height * 0.32).clamp(18., 58.);
    let max_r = max_d * 0.5;

    // 累积弧长，用来按间距盖章并计算进度 t。
    let mut lengths = Vec::with_capacity(samples.len());
    let mut total = 0f32;
    lengths.push(0f32);
    for pair in samples.windows(2) {
        let dx = pair[1].0 - pair[0].0;
        let dy = pair[1].1 - pair[0].1;
        total += (dx * dx + dy * dy).sqrt();
        lengths.push(total);
    }
    if total <= 0.5 {
        return Vec::new();
    }

    let mut rng_state = seed.max(1).wrapping_mul(0x9E37_79B9);
    let mut dabs = Vec::new();
    let mut cursor = 0f32;
    let mut seg = 0usize;
    while cursor <= total {
        while seg + 1 < lengths.len() - 1 && lengths[seg + 1] < cursor {
            seg += 1;
        }
        let span = (lengths[seg + 1] - lengths[seg]).max(0.0001);
        let local = ((cursor - lengths[seg]) / span).clamp(0., 1.);
        let a = samples[seg];
        let b = samples[seg + 1];
        let x = a.0 + (b.0 - a.0) * local;
        let y = a.1 + (b.1 - a.1) * local;
        let pressure = (a.2 + (b.2 - a.2) * local).clamp(0., 1.);
        let radius = max_r * (0.25 + 0.75 * pressure);
        let progress = (cursor / total).clamp(0., 1.);

        // 切线 → 法线：给每个笔印一个沿法线方向的随机偏移，边缘才毛糙。
        let tx = b.0 - a.0;
        let ty = b.1 - a.1;
        let tlen = (tx * tx + ty * ty).sqrt().max(0.0001);
        let nx = -ty / tlen;
        let ny = tx / tlen;

        let alpha_rand = next_rand(&mut rng_state);
        let radius_rand = next_rand(&mut rng_state);
        let offset_rand = next_rand(&mut rng_state);

        let mut alpha = 0.10 + 0.32 * alpha_rand;
        if progress < 0.08 {
            // 起笔前 8%：由 0 渐出，避免起笔处突然出现一坨硬圆点。
            alpha *= progress / 0.08;
        }
        // 收笔最后 6%：笔尖收到 20%，去掉平段被圆头堆出的「鸭头」钩。
        let taper = if progress > 0.94 {
            (1. - 0.8 * ((progress - 0.94) / 0.06)).clamp(0.2, 1.)
        } else {
            1.
        };
        let diameter_jitter = 0.88 + 0.24 * radius_rand;
        let radius = radius * taper * diameter_jitter;
        let normal_offset = (offset_rand * 2. - 1.) * 0.18 * (radius * 2.);
        let dab = StrokeDab {
            x: x + nx * normal_offset,
            y: y + ny * normal_offset,
            radius,
            alpha,
            progress,
        };
        if dab.alpha > 0.001 {
            dabs.push(dab);
        }
        let step = ((radius * 2.) * 0.12).max(0.6);
        cursor += step;
    }
    dabs
}

/// 压感笔触 canvas：在给定区域内画一笔（所有圆印用圆角 quad 批量绘制，无渐变无发光）。
pub fn stroke_paint(
    values: Vec<u32>,
    color: Hsla,
    seed: u32,
) -> impl FnOnce(Bounds<Pixels>, (), &mut Window, &mut App) + 'static {
    move |bounds, _, window, _| {
        let width = f32::from(bounds.size.width);
        let height = f32::from(bounds.size.height);
        let left = f32::from(bounds.left());
        let top = f32::from(bounds.top());
        let dabs = stroke_dabs(&values, width, height, seed);
        for dab in dabs {
            let d = (dab.radius * 2.).max(0.8);
            window.paint_quad(
                fill(
                    Bounds::new(
                        point(px(left + dab.x - dab.radius), px(top + dab.y - dab.radius)),
                        size(px(d), px(d)),
                    ),
                    color.opacity(dab.alpha.clamp(0., 1.)),
                )
                .corner_radii(px(dab.radius)),
            );
        }
    }
}

/// 画在调用方画布内的压感笔触（铺满父容器；父容器应为黑色画布并裁切圆角）。
pub fn stroke_canvas(values: &[u32], color: Hsla, seed: u32) -> AnyElement {
    let values = values.to_vec();
    canvas(|_, _, _| (), stroke_paint(values, color, seed))
        .absolute()
        .inset_0()
        .into_any_element()
}

// ===========================================================================
// 画布、绘图参考线与变换框
// ===========================================================================

/// 黑色画布容器：`void` 底、6pt 圆角、白 12% 细边、裁切内部笔触。
pub fn canvas_surface(palette: &Palette, height: f32) -> Div {
    let p = procreate(palette);
    div()
        .relative()
        .w_full()
        .h(px(height))
        .flex_shrink_0()
        .rounded(px(CANVAS_RADIUS))
        .border_1()
        .border_color(p.canvas_line)
        .bg(p.void)
        .overflow_hidden()
}

/// 空画布的绘图参考线：24pt 方格、白 8%，让「空」有质感而不是一块死黑。
pub fn drawing_grid(palette: &Palette) -> AnyElement {
    let grid = procreate(palette).grid;
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let left = f32::from(bounds.left());
            let top = f32::from(bounds.top());
            let right = f32::from(bounds.right());
            let bottom = f32::from(bounds.bottom());
            if right - left <= 4. || bottom - top <= 4. {
                return;
            }
            let mut lines = PathBuilder::stroke(px(1.));
            let mut x = left + GRID_STEP;
            while x < right - 1. {
                lines.move_to(point(px(x), px(top)));
                lines.line_to(point(px(x), px(bottom)));
                x += GRID_STEP;
            }
            let mut y = top + GRID_STEP;
            while y < bottom - 1. {
                lines.move_to(point(px(left), px(y)));
                lines.line_to(point(px(right), px(y)));
                y += GRID_STEP;
            }
            if let Ok(path) = lines.build() {
                window.paint_path(path, grid);
            }
        },
    )
    .absolute()
    .inset_0()
    .into_any_element()
}

/// 文字层变换框：1pt 蓝框 + 四角白芯蓝边小圆钮，只用在画布里的当前文字层上（规范 §1.6）。
pub fn transform_box(palette: &Palette, content: impl IntoElement) -> Div {
    let blue = procreate(palette).blue;
    let knob = |top: f32, left: Option<f32>, right: Option<f32>| {
        let mut dot = div()
            .absolute()
            .top(px(top))
            .size(px(9.))
            .rounded_full()
            .border(px(1.5))
            .border_color(blue)
            .bg(procreate(palette).knob_core);
        if let Some(left) = left {
            dot = dot.left(px(left));
        }
        if let Some(right) = right {
            dot = dot.right(px(right));
        }
        dot
    };
    div()
        .relative()
        .w_full()
        .rounded(px(2.))
        .border_1()
        .border_color(blue)
        .p(px(14.))
        .child(content)
        .child(knob(-5., Some(-5.), None))
        .child(knob(-5., None, Some(-5.)))
        .child(
            div()
                .absolute()
                .bottom(px(-5.))
                .left(px(-5.))
                .size(px(9.))
                .rounded_full()
                .border(px(1.5))
                .border_color(blue)
                .bg(procreate(palette).knob_core),
        )
        .child(
            div()
                .absolute()
                .bottom(px(-5.))
                .right(px(-5.))
                .size(px(9.))
                .rounded_full()
                .border(px(1.5))
                .border_color(blue)
                .bg(procreate(palette).knob_core),
        )
}

/// 圆形当前颜色圆点（22pt、白描边 1.5、蓝芯）：与选中行 / 选中笔触是同一个蓝。
pub fn current_color_dot(palette: &Palette, size: f32) -> Div {
    let p = procreate(palette);
    div()
        .size(px(size))
        .flex_shrink_0()
        .rounded_full()
        .border(px(1.5))
        .border_color(p.knob_core)
        .bg(p.blue)
}

// ===========================================================================
// 侧栏刻度
// ===========================================================================

/// 与画布等高的竖向刻度：轨顶灰字标最大值、轨底灰字标起点值，方钮停在当前值的 √ 高度。
pub fn scale_ruler(palette: &Palette, height: f32, max_value: u32, current: u32) -> Div {
    let p = procreate(palette);
    let top = 16.;
    let bottom = 16.;
    let track = (height - top - bottom - 12.).max(8.);
    let max_v = max_value.max(1) as f32;
    let ratio = (current as f32 / max_v).clamp(0., 1.).sqrt();
    let knob_top = top + 6. + (1. - ratio) * track - 5.;
    div()
        .relative()
        .w(px(40.))
        .h(px(height))
        .flex_shrink_0()
        .child(
            div()
                .absolute()
                .top(px(0.))
                .left_0()
                .right_0()
                .flex()
                .justify_center()
                .font_family(sans())
                .text_size(theme::font(10.))
                .line_height(relative(1.))
                .text_color(p.ink2)
                .child(tabular(div()).child(max_value.to_string())),
        )
        .child(
            div()
                .absolute()
                .bottom(px(0.))
                .left_0()
                .right_0()
                .flex()
                .justify_center()
                .font_family(sans())
                .text_size(theme::font(10.))
                .line_height(relative(1.))
                .text_color(p.ink2)
                .child(tabular(div()).child("0")),
        )
        .child(
            div()
                .absolute()
                .left(px(19.25))
                .top(px(top + 6.))
                .w(px(1.5))
                .h(px(track))
                .bg(p.scale_track),
        )
        .child(
            div()
                .absolute()
                .left(px(15.))
                .top(px(knob_top))
                .size(px(10.))
                .rounded(px(2.))
                .border(px(1.5))
                .border_color(p.blue)
                .bg(p.knob_core),
        )
}

// ===========================================================================
// 图层 / 画笔行 / 应用图标
// ===========================================================================

/// 图层缩略图类型：44×34 小黑画布（笔触片段 / 图标 / 文字 Aa / 纯色）。
#[derive(Clone, Copy)]
pub enum ThumbKind {
    Stroke,
    Icon(IconName),
    Text,
    Solid,
}

/// 44×34 图层缩略图：小块 `#050506` 黑色画布，内放对应内容（规范 §5）。
pub fn layer_thumb(palette: &Palette, kind: ThumbKind, seed: u32, selected: bool) -> Div {
    let p = procreate(palette);
    let border = if selected {
        p.on_blue.opacity(0.35)
    } else {
        p.canvas_line
    };
    let ink = if selected { p.on_blue } else { p.stroke };
    let mut thumb = div()
        .relative()
        .w(px(44.))
        .h(px(34.))
        .flex_shrink_0()
        .rounded(px(4.))
        .border_1()
        .border_color(border)
        .bg(p.void)
        .overflow_hidden();
    match kind {
        ThumbKind::Stroke => {
            thumb = thumb.child(stroke_canvas(
                &[2, 6, 4, 9, 7, 10, 5],
                if selected { p.blue } else { p.stroke },
                seed.max(1),
            ));
        }
        ThumbKind::Icon(icon) => {
            thumb = thumb.child(
                div()
                    .size_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(Icon::new(icon).size(px(16.)).text_color(if selected {
                        p.knob_core
                    } else {
                        p.ink2
                    })),
            );
        }
        ThumbKind::Text => {
            thumb = thumb.child(
                div()
                    .size_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .font_family(display())
                    .text_size(theme::font(13.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .line_height(relative(1.))
                    .text_color(ink)
                    .child("Aa"),
            );
        }
        ThumbKind::Solid => {
            thumb = thumb.child(
                div()
                    .size_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(div().size(px(14.)).rounded(px(3.)).bg(if selected {
                        p.knob_core
                    } else {
                        p.blue
                    })),
            );
        }
    }
    thumb
}

/// 图层行：左缩略图 + 名称 / 内容 + 右侧「N」与只读勾选框（对应真实段落状态）；
/// 选中行整行蓝底 + 白字（规范 §1.3、§5）。
pub fn layer_row(
    palette: &Palette,
    index: usize,
    thumb: ThumbKind,
    title: impl Into<SharedString>,
    content: impl Into<SharedString>,
    selected: bool,
) -> AnyElement {
    let p = procreate(palette);
    let fg = if selected { p.on_blue } else { p.ink };
    let fg2 = if selected {
        p.on_blue.opacity(0.78)
    } else {
        p.ink2
    };
    div()
        .w_full()
        .h(px(56.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(11.))
        .px(px(10.))
        .rounded(px(8.))
        .when(selected, |this| this.bg(p.row_selected))
        .font_family(sans())
        .child(layer_thumb(palette, thumb, index as u32 + 3, selected))
        .child(
            div()
                .min_w_0()
                .flex_1()
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(
                    div()
                        .min_w_0()
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .text_size(theme::font(15.))
                        .font_weight(FontWeight::MEDIUM)
                        .line_height(relative(1.2))
                        .text_color(fg)
                        .child(title.into()),
                )
                .child(
                    div()
                        .min_w_0()
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .text_size(theme::font(12.))
                        .line_height(relative(1.25))
                        .text_color(fg2)
                        .child(content.into()),
                ),
        )
        .child(
            div()
                .flex_shrink_0()
                .font_family(sans())
                .text_size(theme::font(11.))
                .text_color(if selected {
                    p.on_blue.opacity(0.7)
                } else {
                    p.ink3
                })
                .child(format!("{}", index + 1)),
        )
        .child(
            div()
                .size(px(16.))
                .flex_shrink_0()
                .rounded(px(palette.shape.checkbox_radius))
                .border(px(1.5))
                .border_color(if selected { p.on_blue } else { p.ink3 })
                .when(selected, |this| this.bg(p.on_blue))
                .flex()
                .items_center()
                .justify_center()
                .child(
                    Icon::new(IconName::Check)
                        .size(px(10.))
                        .text_color(if selected { p.row_selected } else { p.ink2 }),
                ),
        )
        .into_any_element()
}

/// 34×34 深色 App 图标块（圆角 8pa）：在蓝选中行上仍是黑色小画布（规范 §5 笔刷行）。
pub fn app_tile(palette: &Palette, icon: IconName, size: f32, selected: bool) -> Div {
    let p = procreate(palette);
    div()
        .size(px(size))
        .flex_shrink_0()
        .rounded(px(palette.shape.row_icon_radius))
        .border_1()
        .border_color(if selected {
            p.on_blue.opacity(0.4)
        } else {
            p.canvas_line
        })
        .bg(p.void)
        .flex()
        .items_center()
        .justify_center()
        .child(
            Icon::new(icon)
                .size(px(size * 0.48))
                .text_color(if selected { p.knob_core } else { p.ink2 }),
        )
}

/// 笔刷预览：用一颗按 sqrt 笔压缩放的圆印表示该仓库的「笔压大小」，白 = 未选、蓝 = 当前。
pub fn brush_preview(values: &[u32], color: Hsla, seed: u32) -> AnyElement {
    let values = values.to_vec();
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let width = f32::from(bounds.size.width);
            let height = f32::from(bounds.size.height);
            let left = f32::from(bounds.left());
            let top = f32::from(bounds.top());
            let dabs = stroke_dabs(&values, width, height, seed);
            for dab in dabs {
                let d = (dab.radius * 2.).max(0.8);
                window.paint_quad(
                    fill(
                        Bounds::new(
                            point(px(left + dab.x - dab.radius), px(top + dab.y - dab.radius)),
                            size(px(d), px(d)),
                        ),
                        color.opacity(dab.alpha.clamp(0., 1.)),
                    )
                    .corner_radii(px(dab.radius)),
                );
            }
        },
    )
    .w(px(84.))
    .h(px(24.))
    .flex_shrink_0()
    .into_any_element()
}

// ===========================================================================
// 页头 / 状态 / 浮出面板头
// ===========================================================================

/// 图库页头：小眉标（含日期）+ 22 Semibold 页名 + 计数 / 副标，右侧动作组。
pub fn page_header(
    palette: &Palette,
    eyebrow: &str,
    title: impl Into<SharedString>,
    count: Option<usize>,
    meta: impl Into<SharedString>,
    actions: impl IntoElement,
) -> AnyElement {
    let p = procreate(palette);
    let meta: SharedString = meta.into();
    div()
        .flex_shrink_0()
        .flex()
        .flex_col()
        .gap(px(3.))
        .pb(px(10.))
        .font_family(sans())
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .text_size(theme::font(12.))
                .line_height(relative(1.2))
                .text_color(p.ink2)
                .child(
                    div()
                        .font_weight(FontWeight::MEDIUM)
                        .child(eyebrow.to_owned()),
                )
                .child(div().text_color(p.ink3).child("·"))
                .child(div().text_color(p.ink3).child(today())),
        )
        .child(
            div()
                .flex()
                .items_end()
                .gap(px(10.))
                .child(
                    div()
                        .flex_shrink_0()
                        .whitespace_nowrap()
                        .font_family(display())
                        .text_size(theme::font(palette.typography.page_title_size))
                        .font_weight(palette.weight(palette.typography.page_title_weight))
                        .line_height(relative(1.15))
                        .text_color(p.ink)
                        .child(title.into()),
                )
                .when_some(count, |this, count| {
                    this.child(
                        div()
                            .mb(px(3.))
                            .font_family(sans())
                            .text_size(theme::font(12.))
                            .text_color(p.ink2)
                            .child(tabular(div()).child(format!("({count})"))),
                    )
                })
                .when(!meta.is_empty(), |this| {
                    this.child(
                        div()
                            .mb(px(3.))
                            .min_w_0()
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_ellipsis()
                            .font_family(sans())
                            .text_size(theme::font(12.))
                            .text_color(p.ink2)
                            .child(meta),
                    )
                })
                .child(div().flex_1())
                .child(div().flex_shrink_0().pb(px(1.)).child(actions)),
        )
        .into_any_element()
}

/// 浮出面板顶部居中标题（规范 §5：顶部居中小标题）。
pub fn panel_title(palette: &Palette, title: impl Into<SharedString>) -> Div {
    let p = procreate(palette);
    div()
        .w_full()
        .h(px(40.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .border_b_1()
        .border_color(p.hair)
        .font_family(sans())
        .text_size(theme::font(15.))
        .font_weight(FontWeight::SEMIBOLD)
        .line_height(relative(1.2))
        .text_color(p.ink)
        .child(title.into())
}

/// 空态 / 加载态：深色小画布图标 + 16 Semibold 标题 + 12pt 说明 + 动作。
pub fn state(
    palette: &Palette,
    leading: Option<IconName>,
    title: impl Into<SharedString>,
    hint: impl Into<SharedString>,
    action: Option<AnyElement>,
    loading: bool,
) -> AnyElement {
    let p = procreate(palette);
    div()
        .size_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(9.))
        .p(px(24.))
        .text_center()
        .font_family(sans())
        .child(if loading {
            widgets_spinner(palette, "procreate-loading")
        } else {
            div()
                .size(px(52.))
                .rounded(px(10.))
                .border_1()
                .border_color(p.canvas_line)
                .bg(p.void)
                .flex()
                .items_center()
                .justify_center()
                .child(
                    Icon::new(leading.unwrap_or(IconName::Inbox))
                        .size(px(22.))
                        .text_color(p.stroke),
                )
                .into_any_element()
        })
        .child(
            div()
                .font_family(display())
                .text_size(theme::font(palette.typography.empty_title_size))
                .font_weight(palette.weight(palette.typography.empty_title_weight))
                .line_height(relative(1.25))
                .text_color(p.ink)
                .child(title.into()),
        )
        .child(
            div()
                .max_w(px(340.))
                .text_size(theme::font(12.5))
                .line_height(relative(1.5))
                .text_color(p.ink2)
                .child(hint.into()),
        )
        .when_some(action, |this, action| {
            this.child(div().mt(px(4.)).child(action))
        })
        .into_any_element()
}

fn widgets_spinner(palette: &Palette, id: &'static str) -> AnyElement {
    crate::ui::widgets::loading_spinner(id, 24., palette.ink2)
}

#[cfg(test)]
mod tests {
    use super::{StrokeDab, pressure_radius, stroke_dabs};

    fn max_diameter() -> f32 {
        40.
    }

    #[test]
    fn pressure_radius_uses_sqrt_and_never_drops_below_quarter_diameter() {
        let max_d = max_diameter();
        // 低值 0 时直径仍有最大直径的 25%（半径 = 最大半径的 25%）。
        assert!((pressure_radius(0, 100, max_d) - max_d * 0.125).abs() < 0.001);
        // sqrt 尺度：1/100 的数值不是 1%，而是约 10% 的笔压增量。
        let low = pressure_radius(1, 100, max_d);
        let linear = max_d * 0.5 * (0.25 + 0.75 * 0.01);
        assert!(low > linear);
        // 满分值 = 最大直径。
        assert!((pressure_radius(100, 100, max_d) - max_d * 0.5).abs() < 0.001);
        // 单调递增。
        assert!(pressure_radius(20, 100, max_d) > pressure_radius(10, 100, max_d));
    }

    #[test]
    fn stroke_dabs_are_deterministic_with_grain_within_spec() {
        let values = [3, 0, 12, 6, 31, 18, 9, 24];
        let a = stroke_dabs(&values, 420., 180., 7);
        let b = stroke_dabs(&values, 420., 180., 7);
        let c = stroke_dabs(&values, 420., 180., 8);
        assert!(!a.is_empty());
        assert_eq!(a, b, "同一固定种子每次画出同一笔");
        assert_ne!(a, c, "不同种子产生不同颗粒抖动");

        let max_r = 180. * 0.32 * 0.5;
        // 颗粒透明度始终在 0.10–0.42（淡入阶段只会更低），且不全挤在同一档。
        assert!(
            a.iter()
                .all(|d: &StrokeDab| d.alpha > 0.0 && d.alpha <= 0.421)
        );
        let body: Vec<_> = a
            .iter()
            .filter(|d| d.progress > 0.09 && d.progress < 0.93)
            .collect();
        let min = body.iter().map(|d| d.alpha).fold(f32::INFINITY, f32::min);
        let max = body.iter().map(|d| d.alpha).fold(0f32, f32::max);
        assert!(min >= 0.099 && max <= 0.421 && max - min > 0.15);
        // 直径抖动后半径不超过 +12% 且不低于低值下限的 88%。
        assert!(a.iter().all(|d| d.radius <= max_r * 1.13));
        assert!(a.iter().any(|d| d.radius < max_r * 0.5));
    }

    #[test]
    fn stroke_fades_in_first_eight_percent_and_tapers_last_six_percent() {
        let values = [10; 8];
        let dabs = stroke_dabs(&values, 400., 180., 3);
        let max_r = 180. * 0.32 * 0.5;
        let early = dabs.iter().find(|d| d.progress < 0.03).expect("early dabs");
        assert!(early.alpha < 0.42 * 0.5, "起笔 8% 淡入");
        let last = dabs.last().expect("last dab");
        assert!(last.progress > 0.99);
        // 收笔最后 6% 收到 20%（含 ±12% 直径抖动后仍明显细于笔身）。
        assert!(last.radius <= max_r * 0.32);
        let body_max = dabs
            .iter()
            .filter(|d| d.progress > 0.3 && d.progress < 0.8)
            .map(|d| d.radius)
            .fold(0f32, f32::max);
        assert!(last.radius < body_max * 0.4);
        assert!(dabs.iter().any(|d| d.radius > max_r * 0.9));
    }

    #[test]
    fn single_value_and_empty_series_are_handled_gracefully() {
        assert!(stroke_dabs(&[], 320., 160., 1).is_empty());
        let one = stroke_dabs(&[9], 320., 160., 1);
        assert!(!one.is_empty());
        assert!(one.iter().all(|d| d.y > 0. && d.y < 160.));
    }
}
