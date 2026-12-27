//! reMarkable-inspired 皮肤的原生视觉组件：纸、墨、一支荧光笔。
//!
//! 只借鉴色彩、字体、圆角与排版语言，不使用 reMarkable 的商标、Logo 或原业务素材；
//! 界面文案、页码与签名均使用 GitHub Fork 同步自身的产品文字。

use std::time::Duration;

use gpui_kit::assets::IconName;
use gpui_kit::base::Button;
use gpui_kit::component::Icon;
use gpui_kit::gpui::{TextAlign, TextRun};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use gfs_session::Metrics;
use time::{Month, OffsetDateTime, Weekday};

use crate::theme::{self, Palette, RemarkableSkin};

/// 页面左右边距（规范 24pt）。
pub const MARGIN: f32 = 24.;
/// 令牌页 / 设置页的居中列宽。
pub const COLUMN: f32 = 860.;
/// 横线模板行距（规范 30pt，正文坐在横线上）。
pub const RULE_GAP: f32 = 30.;
/// 点阵模板：点径 1.2pt、间距 16pt。
pub const DOT_DIAMETER: f32 = 1.2;
pub const DOT_GAP: f32 = 16.;

/// 手写圈半轴（48×36pt，满足 ≥44×32pt）。
const CIRCLE_RX: f32 = 24.;
const CIRCLE_RY: f32 = 18.;
/// 批注折线绘图区上下留白与左侧 Y 轴读数留白（PLOT_TOP ≥ 手写圈上探 26pt + 余量）。
const PLOT_LEFT: f32 = 32.;
const PLOT_TOP: f32 = 32.;
const PLOT_BOTTOM_PAD: f32 = 24.;
/// 批注折线区固定高度（批注页内部高 168 − 顶行约 20 − 底栏页码约 22）。
const PLOT_H: f32 = 126.;
/// 终点墨点距折线区右边缘的距离，给右侧手写圈留位置。
const DOT_FROM_RIGHT: f32 = 76.;

fn skin_of(palette: &Palette) -> RemarkableSkin {
    palette
        .remarkable
        .expect("remarkable component called without remarkable palette")
}

/// 拉丁与数字大读数的衬线字体（本机 Garamond，含 Italic，厚薄对比接近 Portrait / New York 气质）。
pub fn serif() -> SharedString {
    "Garamond".into()
}

/// 中文大标题的宋体衬线字体（参考图「时令 / 树册 / 黑松」为宋体衬线）。
/// 用系统 `SimSun` 而非 Noto Serif SC VF：变量字体的 legacy 族名默认子族是 ExtraLight，
/// DirectWrite 按常规/Light 字重匹配会失败并回退无衬线；宋体常规体横画细竖画粗，自带 Light 观感。
pub fn serif_cjk() -> SharedString {
    "SimSun".into()
}

/// 今日日期短写：`12月27日 · 星期日`。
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
        Weekday::Monday => "星期一",
        Weekday::Tuesday => "星期二",
        Weekday::Wednesday => "星期三",
        Weekday::Thursday => "星期四",
        Weekday::Friday => "星期五",
        Weekday::Saturday => "星期六",
        Weekday::Sunday => "星期日",
    };
    format!("{month}{}日 · {weekday}", now.day())
}

/// 说明 / 元信息小标签：12px 常规字重、Graphite、句子式大小写（不全大写、不加大字距）。
pub fn note_label(palette: &Palette, text: impl Into<SharedString>) -> Div {
    div()
        .text_size(theme::font(12.))
        .font_weight(FontWeight::NORMAL)
        .line_height(relative(1.4))
        .text_color(palette.ink2)
        .whitespace_nowrap()
        .child(text.into())
}

/// 发丝分隔线（Ink 10%）。
pub fn hairline(palette: &Palette) -> Div {
    div()
        .h(px(1.))
        .w_full()
        .flex_shrink_0()
        .bg(palette.remarkable.map_or(palette.hairline, |s| s.hairline))
}

/// 横线分隔线（Ink 9%）。
pub fn soft_rule(palette: &Palette) -> Div {
    div()
        .h(px(1.))
        .w_full()
        .flex_shrink_0()
        .bg(palette.remarkable.map_or(palette.hairline, |s| s.rule))
}

/// 纸页容器：Sheet 底、2pt 圆角、1px 发丝描边、`0 1 0` Ink 6% 接触投影，无模糊厚阴影。
pub fn sheet(palette: &Palette, body: Div) -> Div {
    body.rounded(px(palette.shape.panel_radius))
        .border_1()
        .border_color(palette.hairline)
        .bg(skin_of(palette).sheet)
        .shadow(skin_of(palette).paper_shadow())
}

/// 纸页模板类型；模板只画在 Sheet 纸页内部，绝不铺满全局底色。
#[derive(Clone, Copy, Debug)]
pub enum Template {
    /// 点阵模板（点径 1.2pt、间距 16pt、Ink 16%）。
    Dots,
    /// 横线模板（间距 gap、首条线相对纸页顶部偏移 start_y）。
    Ruled { gap: f32, start_y: f32 },
    /// 素白纸页。
    Blank,
}

/// 带模板的纸页：底层为绝对定位模板 canvas，上层为相对定位内容。
pub fn paper_sheet(palette: &Palette, template: Template, content: impl IntoElement) -> Div {
    let page = sheet(palette, div().relative().overflow_hidden());
    let page = match template {
        Template::Blank => page,
        Template::Dots => page.child(dot_grid(palette)),
        Template::Ruled { gap, start_y } => page.child(ruled_lines(palette, gap, start_y)),
    };
    page.child(div().relative().child(content))
}

/// 点阵模板 canvas：只铺在所在纸页 `inset_0` 范围内。
fn dot_grid(palette: &Palette) -> AnyElement {
    let dot_color = skin_of(palette).dot;
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let left = f32::from(bounds.left());
            let top = f32::from(bounds.top());
            let width = f32::from(bounds.size.width);
            let height = f32::from(bounds.size.height);
            if width <= 4. || height <= 4. {
                return;
            }
            // 用极小的实心方块近似 1.2pt 墨点：一次批量化 quad 绘制，避免为上千个点构造路径。
            let d = px(DOT_DIAMETER);
            let half = DOT_DIAMETER / 2.;
            let cols = ((width - 16.) / DOT_GAP).floor() as usize;
            let rows = ((height - 12.) / DOT_GAP).floor() as usize;
            let origin_x = left + (width - (cols.saturating_sub(1)) as f32 * DOT_GAP) / 2.;
            let origin_y = top + 10.;
            for row in 0..rows {
                let y = origin_y + row as f32 * DOT_GAP - half;
                for col in 0..cols {
                    let x = origin_x + col as f32 * DOT_GAP - half;
                    window.paint_quad(fill(
                        Bounds::new(point(px(x), px(y)), size(d, d)),
                        dot_color,
                    ));
                }
            }
        },
    )
    .absolute()
    .inset_0()
    .into_any_element()
}

/// 横线模板 canvas：1px 横线，色为 Ink 9%。
fn ruled_lines(palette: &Palette, gap: f32, start_y: f32) -> AnyElement {
    let rule_color = skin_of(palette).rule;
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let left = f32::from(bounds.left());
            let right = f32::from(bounds.right());
            let top = f32::from(bounds.top());
            let height = f32::from(bounds.size.height);
            if right - left <= 1. || gap <= 1. {
                return;
            }
            let mut lines = PathBuilder::stroke(px(1.));
            let mut y = top + start_y;
            while y <= top + height - 2. {
                lines.move_to(point(px(left + 12.), px(y)));
                lines.line_to(point(px(right - 12.), px(y)));
                y += gap;
            }
            if let Ok(path) = lines.build() {
                window.paint_path(path, rule_color);
            }
        },
    )
    .absolute()
    .inset_0()
    .into_any_element()
}

/// 逐段笔压：第 i 段线宽严格落在规范 1.4–2.0pt 区间，随位置起伏；同 seed 完全确定，不随帧抖动。
pub fn ink_pressures(segments: usize, seed: u32) -> Vec<f32> {
    (0..segments)
        .map(|i| {
            let phase = seed as f32 * 0.73 + i as f32 * 1.37;
            1.4 + 0.6 * (0.5 + 0.5 * phase.sin())
        })
        .collect()
}

fn push_circle(builder: &mut PathBuilder, cx: f32, cy: f32, r: f32) {
    builder.move_to(point(px(cx - r), px(cy)));
    builder.arc_to(
        point(px(r), px(r)),
        px(0.),
        false,
        true,
        point(px(cx + r), px(cy)),
    );
    builder.arc_to(
        point(px(r), px(r)),
        px(0.),
        false,
        true,
        point(px(cx - r), px(cy)),
    );
    builder.close();
}

/// 在 canvas 内画一段手写墨线折线：直线段连接（不平滑、不填色面积）、逐段压力、
/// 每个关节补同半径圆点消除 lyon Butt 线帽方角；`end_dot` 时终点落直径 3.5pt 墨点。
fn paint_ink_polyline(
    window: &mut Window,
    pts: &[(f32, f32)],
    widths: &[f32],
    color: Hsla,
    scale: f32,
    end_dot: bool,
) {
    if pts.len() < 2 {
        return;
    }
    for (i, pair) in pts.windows(2).enumerate() {
        let w = widths.get(i).copied().unwrap_or(1.6) * scale;
        let mut stroke = PathBuilder::stroke(px(w));
        stroke.move_to(point(px(pair[0].0), px(pair[0].1)));
        stroke.line_to(point(px(pair[1].0), px(pair[1].1)));
        if let Ok(path) = stroke.build() {
            window.paint_path(path, color);
        }
    }
    // 所有圆头 / 关节圆放在同一个 fill path 中同向绕绕，一次 paint_path 填实且互不抵消。
    let mut joints = PathBuilder::fill();
    for i in 0..pts.len() {
        let r = if i == pts.len() - 1 && end_dot {
            1.75 * scale
        } else {
            widths
                .get(i.saturating_sub(1).min(widths.len().saturating_sub(1)))
                .copied()
                .unwrap_or(1.6)
                * scale
                * 0.5
        };
        push_circle(&mut joints, pts[i].0, pts[i].1, r);
    }
    if let Ok(path) = joints.build() {
        window.paint_path(path, color);
    }
}

/// 手绘墨线下划线（分类 Tab / 侧栏选中标记）：约 1.5pt 逐段微起伏、圆头、无终点大墨点。
pub fn ink_underline(palette: &Palette) -> AnyElement {
    let ink = skin_of(palette).ink;
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let left = f32::from(bounds.left()) + 1.;
            let right = f32::from(bounds.right()) - 1.;
            let mid = f32::from(bounds.top()) + f32::from(bounds.size.height) * 0.5;
            let segments = 7;
            if right - left < 4. {
                return;
            }
            let mut pts = Vec::with_capacity(segments + 1);
            for i in 0..=segments {
                let x = left + (right - left) * i as f32 / segments as f32;
                // 起笔略轻略高、中段沉稳、收笔微提，模拟一笔划过去的墨线。
                let y = mid + ((i as f32) * 1.9).sin() * 0.45 - if i == 0 { 0.5 } else { 0. };
                pts.push((x, y));
            }
            let widths = ink_pressures(segments, 23);
            paint_ink_polyline(window, &pts, &widths, ink, 0.88, false);
        },
    )
    .w_full()
    .h(px(5.))
    .into_any_element()
}

/// 荧光笔色带位置（按精确文字基线与字面大写高计算）：盖字下 40% 并略托住基线下笔锋。
pub fn highlight_band_for_baseline(baseline_y: f32, cap_h: f32) -> (f32, f32) {
    let band_h = cap_h * 0.40 + 2.5;
    let band_top = baseline_y - cap_h * 0.40;
    (band_top, band_h)
}

/// 荧光笔斜切多边形：左右各出头 3pt（≤3pt），两端斜切不齐；相对坐标与画布局部原点对应。
pub fn highlighter_geometry(
    text_left: f32,
    text_right: f32,
    band_top: f32,
    band_h: f32,
) -> [(f32, f32); 4] {
    let x0 = text_left - 3.;
    let x1 = text_right + 3.;
    let y0 = band_top;
    let y1 = band_top + band_h;
    [
        (x0, y0 + 2.4),
        (x1, y0 - 1.4),
        (x1 - 1.2, y1 - 0.4),
        (x0 + 0.9, y1 - 2.2),
    ]
}

/// 荧光笔细条切片：把单个斜切四边形按 x 等分为 `count` 个互不重叠的竖条，
/// 每条返回 `(x, y_top, height, progress)`；`progress` 从 0 单调到 1 对应笔触 alpha 0.58→0.82。
/// 用互不重叠的细条做连续透明度插值：既保留斜切不齐的两端与一笔渐深，又物理上零叠色（不会叠出深色砖块）。
pub fn highlighter_strips(
    text_left: f32,
    text_right: f32,
    band_top: f32,
    band_h: f32,
    count: usize,
) -> Vec<(f32, f32, f32, f32)> {
    let count = count.max(2);
    let poly = highlighter_geometry(text_left, text_right, band_top, band_h);
    // 四边形顶点顺序：左上 (x0,y00)、右上 (x1,y10)、右下 (x1',y11)、左下 (x0',y01)。
    // 取左边缘 x = poly[0].0（与 poly[3].0 相差 <1px 斜切）、右边缘 x = poly[1].0 作为包络区间。
    let x_left = poly[0].0.min(poly[3].0);
    let x_right = poly[1].0.max(poly[2].0);
    let span = (x_right - x_left).max(1.);
    let top_at = |x: f32| -> f32 {
        let t = ((x - poly[0].0) / (poly[1].0 - poly[0].0)).clamp(0., 1.);
        poly[0].1 + (poly[1].1 - poly[0].1) * t
    };
    let bot_at = |x: f32| -> f32 {
        let t = ((x - poly[3].0) / (poly[2].0 - poly[3].0)).clamp(0., 1.);
        poly[3].1 + (poly[2].1 - poly[3].1) * t
    };
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        let sx0 = x_left + span * i as f32 / count as f32;
        let sx1 = x_left + span * (i + 1) as f32 / count as f32;
        // 细条顶部取两端上沿较高者、底部取两端下沿较低者，保证整条严格落在多边形内部。
        let yt = top_at(sx0).max(top_at(sx1));
        let yb = bot_at(sx0).min(bot_at(sx1));
        let h = (yb - yt).max(1.);
        out.push((sx0, yt, h, i as f32 / (count - 1) as f32));
    }
    out
}

/// Marked Figure：衬线大读数 + 下半身一道荧光笔（垫在墨字下方）。
/// 同一斜切多边形内用 `linear_gradient` 一笔完成透明度渐深，无任何分段叠色。
pub fn marked_figure(palette: &Palette, text: impl Into<SharedString>, font_px: f32) -> AnyElement {
    let skin = skin_of(palette);
    let text: SharedString = text.into();
    let text_h = (font_px * 1.14).round();
    // 外框只决定相邻说明文字的排布间距；荧光条宽度在 canvas 内用 shape_line 实测精确字宽计算。
    let box_w = (text.chars().count() as f32 * font_px * 0.46 + 8.).round();
    let hl = skin.highlighter;
    div()
        .relative()
        .w(theme::font(box_w))
        .h(theme::font(text_h))
        .flex_shrink_0()
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, cx| {
                    let left = f32::from(bounds.left());
                    let top = f32::from(bounds.top());
                    let box_w_px = f32::from(bounds.size.width);
                    let box_h_px = f32::from(bounds.size.height);
                    let font_size = theme::font(font_px);
                    let lh = f32::from(font_size);
                    let mut font = gpui_kit::font(serif());
                    font.weight = FontWeight::NORMAL;
                    font.fallbacks = Some(FontFallbacks::from_fonts(vec!["Segoe UI".to_owned()]));
                    let run = TextRun {
                        len: text.len(),
                        font,
                        color: skin.ink,
                        background_color: None,
                        underline: None,
                        strikethrough: None,
                    };
                    let line =
                        window
                            .text_system()
                            .shape_line(text.clone(), font_size, &[run], None);
                    let line_w = f32::from(line.width);
                    let line_box_top_local = (box_h_px - lh) / 2.;
                    // 与 ShapedLine::paint 内部基线公式严格一致，保证荧光条盖的就是字下 40%。
                    let baseline_screen_y = top
                        + line_box_top_local
                        + (lh - f32::from(line.ascent) - f32::from(line.descent)) / 2.
                        + f32::from(line.ascent);
                    let cap_h = f32::from(line.ascent) * 0.68;
                    let text_left = left + (box_w_px - line_w) / 2.;
                    let text_right = text_left + line_w;
                    let (band_top, band_h) = highlight_band_for_baseline(baseline_screen_y, cap_h);
                    // 先画荧光笔细条（互不重叠、连续渐深，左右精确出头 3pt），再在同一 canvas 画墨字。
                    let strips = highlighter_strips(text_left, text_right, band_top, band_h, 40);
                    let strip_w = (line_w + 6.) / 40.;
                    for (sx, yt, sh, t) in strips {
                        let alpha =
                            skin.hl_alpha_start + (skin.hl_alpha_end - skin.hl_alpha_start) * t;
                        window.paint_quad(fill(
                            Bounds::new(point(px(sx), px(yt)), size(px(strip_w + 0.02), px(sh))),
                            hl.opacity(alpha),
                        ));
                    }
                    let _ = line.paint(
                        point(px(text_left), px(top + line_box_top_local)),
                        px(lh),
                        TextAlign::Left,
                        None,
                        window,
                        cx,
                    );
                },
            )
            .size_full(),
        )
        .into_any_element()
}

/// 手写圈参数：从左上起笔、绕 1.1 圈不闭合，圆心相对墨点向右上偏，墨点落在圈左下部。
#[derive(Clone, Copy, Debug)]
pub struct CircleSpec {
    pub center_x: f32,
    pub center_y: f32,
    pub rx: f32,
    pub ry: f32,
    pub start_rad: f32,
    pub end_rad: f32,
}

pub fn circle_geometry(dot_x: f32, dot_y: f32) -> CircleSpec {
    CircleSpec {
        center_x: dot_x + 4.,
        center_y: dot_y - 8.,
        rx: CIRCLE_RX,
        ry: CIRCLE_RY,
        start_rad: 225f32.to_radians(),
        // 1.1 圈 = 396°，终点在 261°（正上方偏左），与 225° 起笔之间留出自然缺口不闭合。
        end_rad: (225f32 + 396.).to_radians(),
    }
}

/// 一笔画椭圆圈：48 段直线段连接（不平滑），1.3pt 墨色，起笔处补圆头。
fn paint_hand_circle_at(window: &mut Window, left: f32, top: f32, spec: &CircleSpec, color: Hsla) {
    let steps = 48;
    let mut path = PathBuilder::stroke(px(1.3));
    for step in 0..=steps {
        let t = step as f32 / steps as f32;
        let angle = spec.start_rad + (spec.end_rad - spec.start_rad) * t;
        let x = left + spec.center_x + spec.rx * angle.cos();
        let y = top + spec.center_y + spec.ry * angle.sin();
        if step == 0 {
            path.move_to(point(px(x), px(y)));
        } else {
            path.line_to(point(px(x), px(y)));
        }
    }
    if let Ok(built) = path.build() {
        window.paint_path(built, color);
    }
}

/// 批注折线坐标（画布局部坐标）：按真实落后数映射，末端停在右侧墨点处；
/// 全为 0 时画真实的零基线而不虚构波动，单点自动补足为两点。
pub fn plot_points(values: &[u32], plot_w: f32, plot_h: f32) -> Vec<(f32, f32)> {
    if values.is_empty() {
        return vec![
            (PLOT_LEFT, plot_h * 0.62),
            (
                (plot_w - DOT_FROM_RIGHT).max(PLOT_LEFT + 20.),
                plot_h * 0.62,
            ),
        ];
    }
    let x_start = PLOT_LEFT;
    let x_end = (plot_w - DOT_FROM_RIGHT).max(x_start + 24.);
    let max_v = values.iter().copied().max().unwrap_or(0);
    let y_for = |v: u32| {
        if max_v == 0 {
            plot_h * 0.62
        } else {
            let ratio = v as f32 / max_v.max(4) as f32;
            let y = PLOT_TOP + (1. - ratio) * (plot_h - PLOT_TOP - PLOT_BOTTOM_PAD);
            y.clamp(PLOT_TOP, plot_h - PLOT_BOTTOM_PAD)
        }
    };
    if values.len() == 1 {
        let y = y_for(values[0]);
        return vec![(x_start, y), (x_end, y)];
    }
    let last = values.len() - 1;
    values
        .iter()
        .enumerate()
        .map(|(i, &v)| {
            let x = x_start + (x_end - x_start) * i as f32 / last as f32;
            (x, y_for(v))
        })
        .collect()
}

fn point_to_segment_distance(px_: f32, py_: f32, ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    let dx = bx - ax;
    let dy = by - ay;
    let len_sq = dx * dx + dy * dy;
    let t = if len_sq <= 1e-6 {
        0.
    } else {
        (((px_ - ax) * dx + (py_ - ay) * dy) / len_sq).clamp(0., 1.)
    };
    let cx = ax + t * dx;
    let cy = ay + t * dy;
    ((px_ - cx).powi(2) + (py_ - cy).powi(2)).sqrt()
}

/// 线段是否与轴对齐矩形相交（Liang-Barsky 参数区间判交，拒绝表示不相交而非无穷远）。
fn segment_intersects_rect(
    ax: f32,
    ay: f32,
    bx: f32,
    by: f32,
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
) -> bool {
    let dx = bx - ax;
    let dy = by - ay;
    let (mut t0, mut t1) = (0f32, 1f32);
    for (p, q) in [(-dx, ax - x0), (dx, x1 - ax), (-dy, ay - y0), (dy, y1 - ay)] {
        if p.abs() < 1e-6 {
            if q < 0. {
                return false;
            }
        } else {
            let r = q / p;
            if p < 0. {
                if r > t1 {
                    return false;
                }
                if r > t0 {
                    t0 = r;
                }
            } else {
                if r < t0 {
                    return false;
                }
                if r < t1 {
                    t1 = r;
                }
            }
        }
    }
    t0 <= t1
}

/// 线段与轴对齐矩形的精确最短距离（相交为 0，不相交为最近角点到线段与端点到矩形距离的较小值）。
fn segment_rect_distance(
    ax: f32,
    ay: f32,
    bx: f32,
    by: f32,
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
) -> f32 {
    if segment_intersects_rect(ax, ay, bx, by, x0, y0, x1, y1) {
        return 0.;
    }
    let corners = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)];
    let mut best = f32::MAX;
    for (cx, cy) in corners {
        best = best.min(point_to_segment_distance(cx, cy, ax, ay, bx, by));
    }
    for (ex, ey) in [(ax, ay), (bx, by)] {
        let ox = (x0 - ex).max(ex - x1).max(0.);
        let oy = (y0 - ey).max(ey - y1).max(0.);
        best = best.min((ox * ox + oy * oy).sqrt());
    }
    best
}

/// 圈左外标注位置：在圈左缘外 10pt 的整列竖向区间里按 2pt 网格搜索最大最小净距位置
/// （同净距时优先靠近圈心高度），严格保证在圈左外且不压圈，并尽量远离所有墨线段。
fn pick_label_pos(
    local_pts: &[(f32, f32)],
    label_w: f32,
    label_h: f32,
    spec_local: &CircleSpec,
    axis_y: f32,
) -> (f32, f32) {
    let right = spec_local.center_x - spec_local.rx - 10.;
    let x = (right - label_w).max(0.);
    let ideal_y = spec_local.center_y - label_h * 0.5;
    let max_y = (axis_y - label_h - 5.).max(2.);
    let mut best_y = ideal_y.clamp(2., max_y);
    let mut best_score = (0f32, f32::MAX);
    let steps = ((max_y - 2.) / 2.).ceil() as usize;
    for step in 0..=steps {
        let y = (2. + step as f32 * 2.).min(max_y);
        let mut min_clear = f32::MAX;
        for pair in local_pts.windows(2) {
            let (ax, ay) = pair[0];
            let (bx, by) = pair[1];
            min_clear = min_clear.min(segment_rect_distance(
                ax,
                ay,
                bx,
                by,
                x,
                y,
                x + label_w,
                y + label_h,
            ));
        }
        // 净距达到 30pt 后不再追求更远，转而贴近圈心高度，避免标注漂得太远失去指向性。
        let score = (min_clear.min(30.), -((y - ideal_y).abs()));
        if score.0 > best_score.0 + 1e-4
            || ((score.0 - best_score.0).abs() <= 1e-4 && score.1 > best_score.1)
        {
            best_score = score;
            best_y = y;
        }
    }
    (x, best_y)
}

fn paint_canvas_label(
    window: &mut Window,
    cx: &mut App,
    text: &str,
    x: f32,
    y: f32,
    font_size: f32,
    family: SharedString,
    color: Hsla,
) -> f32 {
    if text.is_empty() {
        return 0.;
    }
    let mut font = gpui_kit::font(family);
    font.weight = FontWeight::NORMAL;
    font.fallbacks = Some(FontFallbacks::from_fonts(vec![
        "Microsoft YaHei UI".to_owned(),
        "Segoe UI".to_owned(),
    ]));
    let run = TextRun {
        len: text.len(),
        font,
        color,
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    let line = window.text_system().shape_line(
        SharedString::from(text.to_owned()),
        px(font_size),
        &[run],
        None,
    );
    let width = f32::from(line.width);
    let _ = line.paint(
        point(px(x), px(y)),
        px(font_size * 1.3),
        TextAlign::Left,
        None,
        window,
        cx,
    );
    width
}

/// 批注页指标带（仓库页唯一一块批注纸）：点阵纸 = 页内读数 + Marked Figure（全屏唯一荧光笔）
/// + 真实仓库落后数墨线折线 + 手写圈与圈旁批注 + 右下角页码。
pub fn annotated_metrics(
    palette: &Palette,
    metrics: Metrics,
    series: Vec<(String, u32)>,
) -> AnyElement {
    let skin = skin_of(palette);
    let repos = metrics.repos;
    let behind = metrics.behind;
    let forks = metrics.forks;
    let selected = metrics.selected;
    let pct = if repos > 0 {
        (behind * 100 + repos / 2) / repos
    } else {
        0
    };
    // 横轴取当前视图前 12 个仓库的真实落后提交数；无仓库时用两点零基线撑起纸面墨线。
    let sample: Vec<(String, u32)> = series.into_iter().take(12).collect();
    let mut values: Vec<u32> = sample.iter().map(|(_, v)| *v).collect();
    if values.is_empty() {
        values = vec![0, 0];
    } else if values.len() == 1 {
        values.push(values[0]);
    }
    let max_v = values.iter().copied().max().unwrap_or(0);
    let last_v = values.last().copied().unwrap_or(0);
    let all_zero = max_v == 0;
    let header_note: SharedString = if all_zero {
        "当前列表落后提交数均为 0，纸面记一条平线".into()
    } else {
        format!("当前列表前 {} 个仓库的落后提交数（次）", sample.len()).into()
    };
    let annotation = if all_zero {
        "平稳，无落后".to_owned()
    } else {
        format!("末笔落后 {last_v} 次")
    };
    let page_count = (repos.max(1) + 49) / 50;
    let axis_ink = skin.ink;
    let axis_soft = skin.hairline;
    let graphite = skin.graphite;
    let circle_ink = skin.ink.opacity(0.92);
    let label_size = f32::from(theme::font(11.5));
    let numeral_size = f32::from(theme::font(11.));

    let plot = div().relative().h(px(PLOT_H)).w_full().mt(px(6.)).child(
        canvas(
            |_, _, _| (),
            move |bounds, _, window, cx| {
                let left = f32::from(bounds.left());
                let top = f32::from(bounds.top());
                let width = f32::from(bounds.size.width);
                let height = f32::from(bounds.size.height);
                if width <= PLOT_LEFT + 120. {
                    return;
                }
                let base_y = height - 14.;
                // 细横轴与节点刻度：像笔记本页脚画的一条数据轴，不是 UI 面板边框。
                let mut axis = PathBuilder::stroke(px(1.));
                axis.move_to(point(px(left + PLOT_LEFT - 6.), px(top + base_y)));
                axis.line_to(point(px(left + width - 10.), px(top + base_y)));
                if let Ok(path) = axis.build() {
                    window.paint_path(path, axis_soft);
                }
                let local = plot_points(&values, width, height);
                let pts: Vec<(f32, f32)> = local.iter().map(|(x, y)| (left + x, top + y)).collect();
                let mut ticks = PathBuilder::stroke(px(1.));
                for (x, _) in &pts {
                    ticks.move_to(point(px(*x), px(top + base_y)));
                    ticks.line_to(point(px(*x), px(top + base_y - 4.)));
                }
                if let Ok(path) = ticks.build() {
                    window.paint_path(path, axis_soft);
                }
                // 主轴墨线 + 终点 3.5pt 墨点。
                let widths = ink_pressures(pts.len() - 1, 31);
                paint_ink_polyline(window, &pts, &widths, axis_ink, 1., true);
                // 终点偏心手写圈（1.1 圈不闭合）：圈参数用局部坐标，绘制时统一加画布原点。
                let (dot_x, dot_y) = *local.last().unwrap_or(&(PLOT_LEFT, height * 0.62));
                let spec = circle_geometry(dot_x, dot_y);
                paint_hand_circle_at(window, left, top, &spec, circle_ink);

                // 圈左外标注：与墨线同一 canvas 内按实测字宽和精确线段距离选位。
                let mut font = gpui_kit::font(theme::sans());
                font.weight = FontWeight::NORMAL;
                font.fallbacks = Some(FontFallbacks::from_fonts(vec![
                    "Microsoft YaHei UI".to_owned(),
                    "Segoe UI".to_owned(),
                ]));
                let measure_run = TextRun {
                    len: annotation.len(),
                    font,
                    color: graphite,
                    background_color: None,
                    underline: None,
                    strikethrough: None,
                };
                let measured = window.text_system().shape_line(
                    SharedString::from(annotation.clone()),
                    px(label_size),
                    &[measure_run],
                    None,
                );
                let (lx, ly) = pick_label_pos(
                    &local,
                    f32::from(measured.width),
                    label_size * 1.3,
                    &spec,
                    base_y,
                );
                paint_canvas_label(
                    window,
                    cx,
                    &annotation,
                    left + lx,
                    top + ly,
                    label_size,
                    theme::sans(),
                    graphite,
                );
                // 左侧 Y 轴最高值与 0、底轴序号范围，用衬线小数字印出。
                if max_v > 0 {
                    paint_canvas_label(
                        window,
                        cx,
                        &max_v.to_string(),
                        left + 2.,
                        top + PLOT_TOP - 6.,
                        numeral_size,
                        serif(),
                        graphite,
                    );
                }
                paint_canvas_label(
                    window,
                    cx,
                    "0",
                    left + 2.,
                    top + height - PLOT_BOTTOM_PAD - 4.,
                    numeral_size,
                    serif(),
                    graphite,
                );
                paint_canvas_label(
                    window,
                    cx,
                    &format!("01 – {:02}", values.len()),
                    left + PLOT_LEFT,
                    top + base_y + 2.,
                    numeral_size,
                    serif(),
                    graphite,
                );
            },
        )
        .size_full(),
    );

    let content = div()
        .flex()
        .size_full()
        .px(px(20.))
        .py(px(14.))
        .child(
            // 左栏：左上角页内读数 + Marked Figure 荧光读数 + 已选说明。
            div()
                .w(px(268.))
                .flex_shrink_0()
                .flex()
                .flex_col()
                .justify_between()
                .child(
                    div()
                        .text_size(theme::font(12.5))
                        .line_height(relative(1.4))
                        .text_color(skin.ink)
                        .child(format!("{forks} 个 Fork · {behind} 个落后上游")),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .child(marked_figure(palette, behind.to_string(), 54.))
                        .child(
                            div()
                                .pl(px(12.))
                                .flex()
                                .flex_col()
                                .gap(px(3.))
                                .child(
                                    div()
                                        .text_size(theme::font(12.5))
                                        .line_height(relative(1.35))
                                        .text_color(skin.graphite)
                                        .child("个仓库落后上游"),
                                )
                                .child(
                                    div()
                                        .text_size(theme::font(12.))
                                        .line_height(relative(1.35))
                                        .text_color(skin.graphite)
                                        .child(format!("占全部仓库 {pct}%")),
                                ),
                        ),
                )
                .child(
                    div()
                        .text_size(theme::font(12.))
                        .line_height(relative(1.4))
                        .text_color(skin.graphite)
                        .child(format!("已选 {selected} 个 Fork 待同步")),
                ),
        )
        .child(
            div()
                .w(px(1.))
                .my(px(4.))
                .mr(px(20.))
                .ml(px(18.))
                .flex_shrink_0()
                .bg(skin.hairline),
        )
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .relative()
                .flex()
                .flex_col()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(note_label(palette, header_note))
                        .child(
                            div()
                                .font_family(serif())
                                .text_size(theme::font(12.))
                                .text_color(skin.graphite)
                                .child(format!("共 {repos} 仓")),
                        ),
                )
                .child(plot)
                .child(div().flex_1())
                .child(
                    // 页右下角页码：当前第 1 页 / 按桌面每 50 仓折算的总页数。
                    div()
                        .flex()
                        .justify_end()
                        .pr(px(2.))
                        .font_family(serif())
                        .text_size(theme::font(12.5))
                        .line_height(relative(1.2))
                        .text_color(skin.graphite)
                        .child(format!("1 / {page_count}")),
                ),
        );

    div()
        .h(px(palette.shape.metrics_height))
        .flex_shrink_0()
        .my(px(12.))
        .child(paper_sheet(palette, Template::Dots, content))
        .into_any_element()
}

/// 页缩略图墨线小图的 4 个归一化纵坐标（0 = 顶、1 = 底）：只表达该仓库当前相对状态，不虚构历史。
pub fn page_thumb_points(behind: u32, ahead: u32, seed: u64) -> [f32; 4] {
    if behind == 0 {
        // 无落后：在纸面下半部画平缓微起伏，不假装有增长或暴跌。
        let phase = (seed % 101) as f32 * 0.41;
        return [
            0.74 + 0.03 * phase.sin(),
            0.70 + 0.03 * (phase + 1.3).sin(),
            0.72 + 0.03 * (phase + 2.6).sin(),
            0.68 + 0.03 * (phase + 3.9).cos(),
        ]
        .map(|v| v.clamp(0.2, 0.85));
    }
    let lift = (behind as f32).min(12.) / 12.;
    let arch = ((ahead as f32).min(8.) / 8.) * 0.08;
    [
        0.80,
        (0.76 - arch).clamp(0.2, 0.85),
        (0.74 - 0.30 * lift).clamp(0.2, 0.85),
        (0.68 - 0.40 * lift).clamp(0.2, 0.85),
    ]
}

/// 3:4 页缩略图（Page Row）：小纸页上只有淡横线、墨线小图与终点小墨点——**缩略图里不画圈**。
pub fn page_thumb(
    palette: &Palette,
    width: f32,
    height: f32,
    behind: u32,
    ahead: u32,
    seed: u64,
) -> AnyElement {
    let skin = skin_of(palette);
    let values = page_thumb_points(behind, ahead, seed);
    div()
        .relative()
        .w(px(width))
        .h(px(height))
        .flex_shrink_0()
        .rounded(px(1.))
        .border_1()
        .border_color(palette.hairline)
        .bg(skin.sheet)
        .overflow_hidden()
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| {
                    let left = f32::from(bounds.left());
                    let top = f32::from(bounds.top());
                    let w = f32::from(bounds.size.width);
                    let h = f32::from(bounds.size.height);
                    if w <= 2. || h <= 2. {
                        return;
                    }
                    // 小页顶部一行极淡标题线与三条纸纹，墨线小图落在下方纸上。
                    let mut lines = PathBuilder::stroke(px(1.));
                    for frac in [0.22, 0.36, 0.50, 0.64, 0.78] {
                        let y = top + (h * frac).round();
                        lines.move_to(point(px(left + 4.), px(y)));
                        lines.line_to(point(px(left + w - 4.), px(y)));
                    }
                    if let Ok(path) = lines.build() {
                        window.paint_path(path, skin.rule);
                    }
                    let xs = [0.18, 0.38, 0.58, 0.80];
                    let pts: Vec<(f32, f32)> = xs
                        .iter()
                        .zip(values.iter())
                        .map(|(fx, v)| {
                            (left + w * fx, top + h * 0.20 + h * 0.64 * (*v - 0.2) / 0.65)
                        })
                        .collect();
                    let widths = ink_pressures(3, (seed % 97) as u32 + 7);
                    paint_ink_polyline(window, &pts, &widths, skin.ink, 0.62, true);
                },
            )
            .absolute()
            .inset_0(),
        )
        .into_any_element()
}

/// Folio 布面封面背景：两向细纹经纬交织 + 左侧书脊折痕；全 App 只在设置页用这一次。
pub fn folio_weave(palette: &Palette) -> AnyElement {
    let skin = skin_of(palette);
    let weave = skin.weave;
    let crease_dark = skin.ink.opacity(0.18);
    let crease_light = skin.sheet.opacity(0.85);
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let left = f32::from(bounds.left());
            let top = f32::from(bounds.top());
            let w = f32::from(bounds.size.width);
            let h = f32::from(bounds.size.height);
            if w <= 4. || h <= 4. {
                return;
            }
            // 布面经纬：横向与纵向细线分两组 move_to 独立成段，各自一次 build & paint，
            // 交叉处自然叠深形成织纹；若把横竖线首尾相连画成折线会出现多余斜线。
            let spacing = 3.2;
            let mut horizontal = PathBuilder::stroke(px(0.8));
            let mut y = top;
            while y < top + h {
                horizontal.move_to(point(px(left), px(y)));
                horizontal.line_to(point(px(left + w), px(y)));
                y += spacing;
            }
            if let Ok(path) = horizontal.build() {
                window.paint_path(path, weave);
            }
            let mut vertical = PathBuilder::stroke(px(0.8));
            let mut x = left;
            while x < left + w {
                vertical.move_to(point(px(x), px(top)));
                vertical.line_to(point(px(x), px(top + h)));
                x += spacing;
            }
            if let Ok(path) = vertical.build() {
                window.paint_path(path, weave);
            }
            // 左侧书脊压痕：一道暗槽线加一道纸色受光线，模拟布面折进去的书脊棱。
            window.paint_quad(fill(
                Bounds::new(point(px(left + 14.), px(top)), size(px(2.), px(h))),
                crease_dark,
            ));
            window.paint_quad(fill(
                Bounds::new(point(px(left + 16.5), px(top)), size(px(1.), px(h))),
                crease_light,
            ));
        },
    )
    .absolute()
    .inset_0()
    .into_any_element()
}

/// 标题栏标记：3:4 墨线小纸页 + 页上两道墨线（纯几何，不是任何品牌 Logo）。
pub fn paper_mark(palette: &Palette, size: f32) -> AnyElement {
    let ink = skin_of(palette).ink;
    let w = size * 0.76;
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let cx = f32::from(bounds.center().x);
            let cy = f32::from(bounds.center().y);
            let left = cx - w / 2.;
            let top = cy - size / 2.;
            let mut frame = PathBuilder::stroke(px(1.2));
            frame.move_to(point(px(left), px(top)));
            frame.line_to(point(px(left + w), px(top)));
            frame.line_to(point(px(left + w), px(top + size)));
            frame.line_to(point(px(left), px(top + size)));
            frame.close();
            frame.move_to(point(px(left + 3.), px(top + size * 0.34)));
            frame.line_to(point(px(left + w - 3.), px(top + size * 0.34)));
            frame.move_to(point(px(left + 3.), px(top + size * 0.58)));
            frame.line_to(point(px(left + w - 3.), px(top + size * 0.58)));
            if let Ok(path) = frame.build() {
                window.paint_path(path, ink);
            }
        },
    )
    .size(px(size))
    .flex_shrink_0()
    .into_any_element()
}

/// 书写页右下角的墨色小圆发送键（规范 §4.5）：34pt 正圆墨色底 + 纸色图标，禁用 40%。
pub fn ink_circle_button(id: impl Into<ElementId>, palette: &Palette) -> Button {
    let base = palette.action;
    let fg = palette.on_action;
    Button::new(id)
        .w(px(34.))
        .h(px(34.))
        .px(px(0.))
        .flex_shrink_0()
        .justify_center()
        .rounded_full()
        .border_1()
        .border_color(base)
        .bg(base)
        .text_color(fg)
        .styles(|styles| styles.disabled(|style| style.opacity(0.4)))
        .hover(move |style| style.bg(palette.action_hover))
        .active(move |style| style.bg(palette.action_active))
}

/// 空态 / 加载态：3:4 横线小纸页 + 纸上墨线小图（加载态为墨点沿横线运笔）+ 20 Light 标题 + 13 说明。
pub fn state(
    palette: &Palette,
    icon: Option<IconName>,
    title: SharedString,
    hint: SharedString,
    action: Option<AnyElement>,
    loading: bool,
) -> AnyElement {
    let skin = skin_of(palette);
    let leading: AnyElement = if loading {
        div()
            .relative()
            .w(px(58.))
            .h(px(78.))
            .flex_shrink_0()
            .child(div().size_full().with_animation(
                ElementId::Name(SharedString::from("remarkable-ink-pen")),
                Animation::new(Duration::from_millis(1700)).repeat(),
                move |this, delta| {
                    this.child(
                        canvas(
                            |_, _, _| (),
                            move |bounds, _, window, _| {
                                let left = f32::from(bounds.left());
                                let top = f32::from(bounds.top());
                                let w = f32::from(bounds.size.width);
                                let h = f32::from(bounds.size.height);
                                let mut lines = PathBuilder::stroke(px(1.));
                                for i in 1..=5 {
                                    let y = top + h * (i as f32 / 6.);
                                    lines.move_to(point(px(left + 7.), px(y)));
                                    lines.line_to(point(px(left + w - 7.), px(y)));
                                }
                                if let Ok(path) = lines.build() {
                                    window.paint_path(path, skin.rule);
                                }
                                // 墨点沿第三条横线从左写到右再停笔回淡，像一笔一笔写字。
                                let y = top + h * 0.5;
                                let progress = if delta < 0.82 {
                                    theme::ease_out(delta / 0.82)
                                } else {
                                    1.
                                };
                                let x0 = left + 10.;
                                let x1 = left + w - 10.;
                                let head = x0 + (x1 - x0) * progress;
                                let mut drawn = PathBuilder::stroke(px(1.5));
                                drawn.move_to(point(px(x0), px(y)));
                                drawn.line_to(point(px(head), px(y)));
                                if let Ok(path) = drawn.build() {
                                    window.paint_path(path, skin.ink);
                                }
                                let mut tip = PathBuilder::fill();
                                push_circle(&mut tip, head, y, 1.75);
                                if let Ok(path) = tip.build() {
                                    window.paint_path(path, skin.ink);
                                }
                            },
                        )
                        .size_full(),
                    )
                },
            ))
            .into_any_element()
    } else {
        let inner = canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                let left = f32::from(bounds.left());
                let top = f32::from(bounds.top());
                let w = f32::from(bounds.size.width);
                let h = f32::from(bounds.size.height);
                let mut lines = PathBuilder::stroke(px(1.));
                for i in 1..=5 {
                    let y = top + h * (i as f32 / 6.);
                    lines.move_to(point(px(left + 7.), px(y)));
                    lines.line_to(point(px(left + w - 7.), px(y)));
                }
                if let Ok(path) = lines.build() {
                    window.paint_path(path, skin.rule);
                }
                let pts = vec![
                    (left + 11., top + h * 0.56),
                    (left + w * 0.36, top + h * 0.50),
                    (left + w * 0.62, top + h * 0.62),
                    (left + w - 11., top + h * 0.44),
                ];
                let widths = ink_pressures(3, 19);
                paint_ink_polyline(window, &pts, &widths, skin.ink, 0.75, true);
            },
        )
        .size_full();
        div()
            .relative()
            .w(px(58.))
            .h(px(78.))
            .flex_shrink_0()
            .child(paper_sheet(
                palette,
                Template::Blank,
                div().size_full().child(inner),
            ))
            .when_some(icon, |this, icon| {
                this.child(
                    div()
                        .absolute()
                        .top(px(5.))
                        .left_0()
                        .right_0()
                        .flex()
                        .justify_center()
                        .child(Icon::new(icon).size(px(11.)).text_color(skin.graphite)),
                )
            })
            .into_any_element()
    };
    let mut body = div()
        .size_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(10.))
        .px(px(24.))
        .child(leading)
        .child(
            div()
                .text_size(theme::font(palette.typography.empty_title_size))
                .font_weight(FontWeight::LIGHT)
                .line_height(relative(1.35))
                .text_color(skin.ink)
                .child(title),
        )
        .child(
            div()
                .max_w(px(340.))
                .text_center()
                .text_size(theme::font(13.))
                .line_height(relative(1.6))
                .text_color(skin.graphite)
                .child(hint),
        );
    if let Some(action) = action {
        body = body.child(div().pt(px(4.)).child(action));
    }
    body.into_any_element()
}

/// 笔记本页眉：抬头只有一行小字（左产品名，右日期与计数），下方单独占位的 Light 衬线大标题 + Graphite 说明。
pub fn page_header(
    palette: &Palette,
    _eyebrow: &str,
    title: SharedString,
    count: Option<usize>,
    meta: SharedString,
    actions: impl IntoElement,
) -> AnyElement {
    let skin = skin_of(palette);
    let date = today();
    let mut meta_row = div()
        .flex()
        .items_center()
        .gap(px(6.))
        .text_size(theme::font(12.5))
        .line_height(relative(1.4))
        .text_color(skin.graphite)
        .child(date);
    if let Some(count) = count {
        meta_row = meta_row.child(format!(" · 共 {count} 项"));
    }
    div()
        .flex_shrink_0()
        .flex()
        .flex_col()
        .pb(px(4.))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_size(theme::font(12.5))
                        .line_height(relative(1.4))
                        .text_color(skin.graphite)
                        .child("GitHub Fork 同步"),
                )
                .child(meta_row),
        )
        .child(
            div()
                .mt(px(4.))
                .flex()
                .items_end()
                .gap(px(16.))
                .child(
                    div()
                        .min_w(px(0.))
                        .flex()
                        .flex_col()
                        .gap(px(4.))
                        .child(
                            div()
                                .whitespace_nowrap()
                                .font_family(serif_cjk())
                                .text_size(theme::font(palette.typography.page_title_size))
                                .font_weight(FontWeight::NORMAL)
                                .line_height(relative(1.2))
                                .text_color(skin.ink)
                                .child(title),
                        )
                        .child(
                            div()
                                .text_size(theme::font(13.))
                                .line_height(relative(1.5))
                                .text_color(skin.graphite)
                                .child(meta),
                        ),
                )
                .child(div().flex_1())
                .child(div().flex_shrink_0().pb(px(2.)).child(actions)),
        )
        .into_any_element()
}

/// 纸标签上的衬线斜体副标题样式辅助（供设置页 Folio 标签复用）。
pub fn serif_italic(size: f32, color: Hsla, text: impl Into<SharedString>) -> Div {
    div()
        .font_family(serif())
        .italic()
        .text_size(theme::font(size))
        .font_weight(FontWeight::NORMAL)
        .text_color(color)
        .child(text.into())
}

#[cfg(test)]
mod tests {
    // 显式导入测试项：不用 `use super::*`，避免 gpui_kit 同名宏遮蔽内置 #[test]。
    use super::{
        PLOT_BOTTOM_PAD, PLOT_H, PLOT_TOP, circle_geometry, highlight_band_for_baseline,
        highlighter_geometry, highlighter_strips, ink_pressures, page_thumb_points, pick_label_pos,
        plot_points, segment_rect_distance,
    };
    use crate::theme::Palette;
    use crate::ui::widgets::{self, Tone};
    use gfs_settings::SkinPref;

    #[test]
    fn remarkable_buttons_use_paper_and_ink_without_highlighter_text() {
        let light = Palette::resolve(SkinPref::new("remarkable"), false);
        assert_eq!(widgets::control_height(&light), 34.);
        for tone in [
            Tone::Primary,
            Tone::Secondary,
            Tone::Select,
            Tone::Ghost,
            Tone::Danger,
        ] {
            assert_eq!(widgets::button_radius(&light, tone), 4.);
            let _button = widgets::button("test-remarkable-tone", &light, tone);
            assert_ne!(light.ink, light.remarkable.unwrap().highlighter);
        }
        assert_eq!(widgets::button_radius(&light, Tone::Primary), 4.);
        assert_ne!(light.accent_ink, light.remarkable.unwrap().highlighter);
        assert_ne!(light.action, light.remarkable.unwrap().highlighter);
    }

    #[test]
    fn ink_pressures_stay_within_spec_and_vary() {
        let widths = ink_pressures(12, 31);
        assert_eq!(widths.len(), 12);
        for &w in &widths {
            assert!((1.4..=2.0).contains(&w), "pressure {w} out of [1.4, 2.0]");
        }
        assert_ne!(widths[0], widths[1]);
        assert_eq!(ink_pressures(12, 31), widths);
    }

    #[test]
    fn highlighter_stays_within_3pt_overhang_and_bottom_40pct() {
        let cap_h = 36.;
        let baseline_y = 50.;
        let (band_top, band_h) = highlight_band_for_baseline(baseline_y, cap_h);
        assert!(
            band_top >= baseline_y - cap_h * 0.41,
            "band starts above bottom 40%"
        );
        assert!(band_top < baseline_y, "band overlaps lower body of digits");
        assert!(band_h <= cap_h * 0.40 + 3.0);
        let poly = highlighter_geometry(20., 90., band_top, band_h);
        assert!((poly[0].0 - 17.).abs() < 1e-4, "left overhang must be ≤3pt");
        assert!(
            (poly[1].0 - 93.).abs() < 1e-4,
            "right overhang must be ≤3pt"
        );
        // 两端斜切：左右边缘高度不同。
        let left_h = poly[3].1 - poly[0].1;
        let right_h = poly[2].1 - poly[1].1;
        assert!((left_h - right_h).abs() > 0.5);
    }

    #[test]
    fn highlighter_strips_do_not_overlap_and_monotonically_darken() {
        let strips = highlighter_strips(20., 100., 10., 18., 40);
        assert_eq!(strips.len(), 40);
        assert!((strips[0].3 - 0.).abs() < 1e-6);
        assert!((strips[39].3 - 1.).abs() < 1e-6);
        for w in strips.windows(2) {
            assert!((w[1].3 - w[0].3) > 0., "progress must strictly increase");
            let strip_w = (100. - 20. + 6.) / 40.;
            assert!(
                (w[1].0 - w[0].0 - strip_w).abs() < 1e-4,
                "strips must be adjacent equal-width intervals"
            );
            assert!(w[0].2 > 10., "strip height positive");
        }
    }

    #[test]
    fn circle_is_eccentric_and_open_one_point_one_turns() {
        let dot = (200., 90.);
        let c = circle_geometry(dot.0, dot.1);
        assert!(c.rx * 2. >= 44. && c.ry * 2. >= 32.);
        assert!(c.center_x > dot.0 && c.center_y < dot.1);
        let span = c.end_rad - c.start_rad;
        assert!(span > std::f32::consts::TAU && span < std::f32::consts::TAU * 1.2);
        let dx = (dot.0 - c.center_x) / c.rx;
        let dy = (dot.1 - c.center_y) / c.ry;
        assert!(dy > 0., "ink dot must sit below center");
        assert!(
            dx * dx + dy * dy < 0.6,
            "ink dot stays inside lower-left of circle"
        );
    }

    #[test]
    fn page_thumb_values_are_normalized_and_circle_free() {
        let flat = page_thumb_points(0, 0, 42);
        for v in flat {
            assert!((0.5..1.0).contains(&v));
        }
        let steep = page_thumb_points(12, 2, 42);
        assert!(steep[3] < steep[0], "high behind lifts the ink line upward");
        assert!(steep[3] < flat[3]);
        // page_thumb 组件没有 circle 参数，几何上只画模板线 + 墨线 + 终点墨点。
    }

    #[test]
    fn plot_points_handles_empty_single_and_zero_series() {
        assert_eq!(plot_points(&[], 400., PLOT_H).len(), 2);
        assert_eq!(plot_points(&[3], 400., PLOT_H).len(), 2);
        let flat = plot_points(&[0, 0, 0], 400., PLOT_H);
        assert!(flat.windows(2).all(|w| (w[0].1 - w[1].1).abs() < 1e-4));
        let varied = plot_points(&[0, 4, 2], 400., PLOT_H);
        for (_, y) in &varied {
            assert!(*y >= PLOT_TOP - 1e-4 && *y <= PLOT_H - PLOT_BOTTOM_PAD + 1e-4);
        }
        assert!(varied[1].1 < varied[0].1);
    }

    #[test]
    fn annotation_label_stays_outside_circle_and_clear_of_ink_lines() {
        for values in [
            vec![0, 0, 0, 0, 0],
            vec![20, 20, 20, 20, 20],
            vec![2, 4, 6, 8, 20],
            vec![20, 14, 10, 6, 0],
            vec![20, 1, 18, 2, 15],
            vec![1, 19, 2, 18, 1],
            vec![0, 0, 0, 0, 12],
            vec![12, 0, 0, 0, 0],
            vec![5, 5, 20, 5, 5],
            vec![5, 20, 5, 5, 5],
        ] {
            let local = plot_points(&values, 460., PLOT_H);
            let (dx, dy) = *local.last().unwrap();
            let spec = circle_geometry(dx, dy);
            let label_w = 96.;
            let label_h = 15.;
            let (lx, ly) = pick_label_pos(&local, label_w, label_h, &spec, PLOT_H - 14.);
            // 标注整体在圈左缘之外（≥8pt）。
            assert!(lx + label_w <= spec.center_x - spec.rx - 8. + 1e-3);
            // 标注不越出上下轴框。
            assert!(ly >= 1.9 && ly + label_h <= PLOT_H - 14. - 3.);
            for pair in local.windows(2) {
                let d = segment_rect_distance(
                    pair[0].0,
                    pair[0].1,
                    pair[1].0,
                    pair[1].1,
                    lx,
                    ly,
                    lx + label_w,
                    ly + label_h,
                );
                assert!(d >= 8., "label too close to ink line: {d}");
            }
        }
    }
}
