//! PlayStation-inspired 皮肤的纯视觉原语与纯计算函数。
//!
//! 只借鉴色彩、字体、圆角与排版语言，不使用 PlayStation 的商标、Logo 或业务素材；
//! △ ○ × □ 以几何图形重新绘制。所有文案与数字来自本应用真实数据。

use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use time::{Month, OffsetDateTime, Weekday};

use crate::theme::{self, Palette, PlaystationSkin};

/// 页面左右留白 24pt。
pub const MARGIN: f32 = 24.;
/// 令牌 / 设置页居中列宽。
pub const COLUMN: f32 = 1040.;
/// 焦点框外扩 5pt：3pt 黑色间隙 + 2pt 白框。
pub const FOCUS_EXPAND: f32 = 5.;
pub const FOCUS_GAP: f32 = 3.;
pub const FOCUS_BORDER: f32 = 2.;
/// 首页图标横排：第一个放大 84pt，其余 56pt。
pub const HOME_FIRST: f32 = 84.;
pub const HOME_OTHER: f32 = 56.;
/// 针状序列单根宽度 4pt。
pub const NEEDLE_WIDTH: f32 = 4.;

/// 四键菱形里的几何符号。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FaceSymbol {
    Triangle,
    Circle,
    Cross,
    Square,
}

impl FaceSymbol {
    pub fn color(self, palette: &Palette) -> Hsla {
        let ps = palette.playstation.expect("playstation palette");
        match self {
            FaceSymbol::Triangle => ps.symbol_triangle,
            FaceSymbol::Circle => ps.symbol_circle,
            FaceSymbol::Cross => ps.symbol_cross,
            FaceSymbol::Square => ps.symbol_square,
        }
    }
}

pub fn display() -> SharedString {
    theme::display()
}

pub fn sans() -> SharedString {
    theme::sans()
}

/// 今日日期："12月27日 · 周日"。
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

/// 英文小标签的全大写宽字距：GPUI 文本无 tracking 属性，用细空格（U+2009）模拟 +1.5 字距。
pub fn wide_label(text: &str) -> String {
    let mut out = String::new();
    let mut previous_ascii = false;
    for ch in text.chars() {
        if ch.is_ascii_alphanumeric() {
            if previous_ascii {
                out.push('\u{2009}');
            }
            out.push(ch.to_ascii_uppercase());
            previous_ascii = true;
        } else {
            out.push(ch);
            previous_ascii = false;
        }
    }
    out
}

/// × 按键符号尺寸 = 数字字号 × 0.32。
pub fn cross_size(font_size: f32) -> f32 {
    font_size * 0.32
}

/// × 按键线宽：与 Thin 数字笔画一致（字号 × 0.04，夹在 1.4–2.4pt）。
pub fn cross_stroke(font_size: f32) -> f32 {
    (font_size * 0.04).clamp(1.4, 2.4)
}

/// 对数针高：4pt 宽度固定，高度按 log(1+v) 归一；零值保留 4pt 基线圆点。
pub fn needle_height(value: u32, max: u32, height: f32) -> f32 {
    if height <= 4. {
        return height.max(0.);
    }
    let max = max.max(1);
    let ratio = ((1. + value as f32).ln() / (1. + max as f32).ln()).clamp(0., 1.);
    4. + (height - 4.) * ratio
}

/// 奖杯式对数进度：log(1+v) / log(1+max)，用于每行底部 3pt 细条。
pub fn progress_fraction(value: u32, max: u32) -> f32 {
    if max == 0 {
        return 0.;
    }
    ((1. + value as f32).ln() / (1. + max as f32).ln()).clamp(0., 1.)
}

/// 焦点框外圆角 = 内容圆角 + 5pt。
pub fn ring_radius(content_radius: f32) -> f32 {
    content_radius + FOCUS_EXPAND
}

fn push_circle(builder: &mut PathBuilder, center: Point<Pixels>, radius: Pixels) {
    let left = point(center.x - radius, center.y);
    let right = point(center.x + radius, center.y);
    builder.move_to(left);
    builder.arc_to(point(radius, radius), px(0.), false, true, right);
    builder.arc_to(point(radius, radius), px(0.), false, true, left);
    builder.close();
}

/// 在当前绘制上下文里画一个几何符号（△ 上尖 / ○ 圆环 / × 交叉 / □ 方框）。
fn paint_symbol(
    window: &mut Window,
    symbol: FaceSymbol,
    center: Point<Pixels>,
    size: f32,
    color: Hsla,
) {
    let cx = f32::from(center.x);
    let cy = f32::from(center.y);
    let half = size * 0.5;
    let stroke = (size * 0.075).clamp(1.4, 2.2);
    let mut builder = PathBuilder::stroke(px(stroke));
    let at = |x: f32, y: f32| point(px(x), px(y));
    match symbol {
        FaceSymbol::Triangle => {
            let r = half * 0.9;
            builder.move_to(at(cx, cy - r));
            builder.line_to(at(cx + r * 0.94, cy + r * 0.72));
            builder.line_to(at(cx - r * 0.94, cy + r * 0.72));
            builder.close();
        }
        FaceSymbol::Circle => {
            let r = half * 0.78;
            let left = at(cx - r, cy);
            let right = at(cx + r, cy);
            builder.move_to(left);
            builder.arc_to(point(px(r), px(r)), px(0.), false, true, right);
            builder.arc_to(point(px(r), px(r)), px(0.), false, true, left);
            builder.close();
        }
        FaceSymbol::Cross => {
            let r = half * 0.74;
            builder.move_to(at(cx - r, cy - r));
            builder.line_to(at(cx + r, cy + r));
            builder.move_to(at(cx + r, cy - r));
            builder.line_to(at(cx - r, cy + r));
        }
        FaceSymbol::Square => {
            let r = half * 0.72;
            builder.move_to(at(cx - r, cy - r));
            builder.line_to(at(cx + r, cy - r));
            builder.line_to(at(cx + r, cy + r));
            builder.line_to(at(cx - r, cy + r));
            builder.close();
        }
    }
    if let Ok(path) = builder.build() {
        window.paint_path(path, color);
    }
}

/// 单个几何符号；线宽 1.5–2、透明度 90%（符号本色由皮肤令牌决定）。
pub fn face_symbol(palette: &Palette, symbol: FaceSymbol, size: f32) -> AnyElement {
    let color = symbol.color(palette).opacity(0.9);
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let center = point(
                bounds.left() + bounds.size.width * 0.5,
                bounds.top() + bounds.size.height * 0.5,
            );
            paint_symbol(window, symbol, center, size, color);
        },
    )
    .size(px(size))
    .flex_shrink_0()
    .into_any_element()
}

/// 四键菱形：△ 上、○ 右、× 下、□ 左；作为空态 / 头像徽记 / 品牌小标。
pub fn face_cluster(palette: &Palette, size: f32) -> AnyElement {
    let colors = [
        FaceSymbol::Triangle.color(palette),
        FaceSymbol::Circle.color(palette),
        FaceSymbol::Cross.color(palette),
        FaceSymbol::Square.color(palette),
    ];
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let w = f32::from(bounds.size.width);
            if w <= 4. {
                return;
            }
            let cx = f32::from(bounds.left()) + w * 0.5;
            let cy = f32::from(bounds.top()) + w * 0.5;
            let orbit = w * 0.30;
            let symbol = w * 0.25;
            let spots = [
                (FaceSymbol::Triangle, cx, cy - orbit),
                (FaceSymbol::Circle, cx + orbit, cy),
                (FaceSymbol::Cross, cx, cy + orbit),
                (FaceSymbol::Square, cx - orbit, cy),
            ];
            for (kind, x, y) in spots {
                let color = match kind {
                    FaceSymbol::Triangle => colors[0],
                    FaceSymbol::Circle => colors[1],
                    FaceSymbol::Cross => colors[2],
                    FaceSymbol::Square => colors[3],
                };
                paint_symbol(
                    window,
                    kind,
                    point(px(x), px(y)),
                    symbol,
                    color.opacity(0.9),
                );
            }
        },
    )
    .size(px(size))
    .flex_shrink_0()
    .into_any_element()
}

/// 白色 2pt 圆角焦点框：与内容之间留 3pt 黑色间隙，外扩 5pt（一屏只出现一次）。
pub fn focus_ring(palette: &Palette, radius: f32, child: impl IntoElement) -> Div {
    let ps = palette.playstation.expect("playstation palette");
    div()
        .flex_shrink_0()
        .p(px(FOCUS_GAP))
        .rounded(px(ring_radius(radius)))
        .border(px(FOCUS_BORDER))
        .border_color(ps.focus_ring)
        .bg(ps.focus_gap)
        .child(child)
}

/// 顶部径向冷光束：多圈低透明度同心圆叠加，模拟从顶部中心向四周渐隐的 Beam 光场。
pub fn beam_backdrop(palette: &Palette) -> AnyElement {
    let Some(ps) = palette.playstation else {
        return div().into_any_element();
    };
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let width = f32::from(bounds.size.width);
            let height = f32::from(bounds.size.height);
            if width <= 0. || height <= 0. {
                return;
            }
            let center = point(
                bounds.left() + px(width * 0.46),
                bounds.top() - px(height * 0.10),
            );
            let radius = width * 0.62;
            let rings = 28u32;
            // 中心累计透明度 50%，按 1-(1-a)^(1/n) 反推每圈透明度。
            let step = 1. - (0.5f32).powf(1. / rings as f32);
            for ring in 0..rings {
                let r = radius * (1. - ring as f32 / rings as f32);
                if r <= 0.5 {
                    break;
                }
                let mut path = PathBuilder::fill();
                push_circle(&mut path, center, px(r));
                if let Ok(path) = path.build() {
                    window.paint_path(path, ps.beam.opacity(step));
                }
            }
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .right_0()
    .h(px(420.))
    .into_any_element()
}

/// 四键菱形 + 背后一团 Beam 光晕（无玻璃圆盘）：令牌页「问一问」的开机画面。
pub fn hero_face(palette: &Palette, size: f32) -> AnyElement {
    let Some(ps) = palette.playstation else {
        return div().into_any_element();
    };
    let halo = size * 1.6;
    let halo_color = ps.beam;
    div()
        .relative()
        .size(px(size))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| {
                    let center = point(
                        bounds.left() + bounds.size.width * 0.5,
                        bounds.top() + bounds.size.height * 0.5,
                    );
                    let radius = f32::from(bounds.size.width) * 0.5;
                    let rings = 22u32;
                    // 中心累计透明度 40%，按 1-(1-a)^(1/n) 反推每圈透明度。
                    let step = 1. - (0.4f32).powf(1. / rings as f32);
                    for ring in 0..rings {
                        let r = radius * (1. - ring as f32 / rings as f32);
                        if r <= 0.5 {
                            break;
                        }
                        let mut path = PathBuilder::fill();
                        push_circle(&mut path, center, px(r));
                        if let Ok(path) = path.build() {
                            window.paint_path(path, halo_color.opacity(step));
                        }
                    }
                },
            )
            .absolute()
            .size(px(halo))
            .left(px(-(halo - size) * 0.5))
            .top(px(-(halo - size) * 0.5)),
        )
        .child(face_cluster(palette, size))
        .into_any_element()
}

/// 四键圆形徽记：玻璃圆盘 + 背后一团 Beam 光晕（令牌页 / 设置页的主视觉）。
pub fn face_disc(palette: &Palette, size: f32) -> AnyElement {
    let Some(ps) = palette.playstation else {
        return div().into_any_element();
    };
    let halo = size * 1.35;
    let halo_color = ps.beam;
    div()
        .relative()
        .size(px(size))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| {
                    let center = point(
                        bounds.left() + bounds.size.width * 0.5,
                        bounds.top() + bounds.size.height * 0.5,
                    );
                    let radius = f32::from(bounds.size.width) * 0.5;
                    let rings = 20u32;
                    let step = 1. - (0.34f32).powf(1. / rings as f32);
                    for ring in 0..rings {
                        let r = radius * (1. - ring as f32 / rings as f32);
                        if r <= 0.5 {
                            break;
                        }
                        let mut path = PathBuilder::fill();
                        push_circle(&mut path, center, px(r));
                        if let Ok(path) = path.build() {
                            window.paint_path(path, halo_color.opacity(step));
                        }
                    }
                },
            )
            .absolute()
            .size(px(halo))
            .left(px(-(halo - size) * 0.5))
            .top(px(-(halo - size) * 0.5)),
        )
        .child(
            div()
                .size(px(size))
                .rounded_full()
                .border_1()
                .border_color(ps.glass_rim)
                .bg(ps.glass)
                .flex()
                .items_center()
                .justify_center()
                .child(face_cluster(palette, size * 0.58)),
        )
        .into_any_element()
}

/// 几何 × 符号：尺寸 = 字号 × 0.32、线宽与 Thin 数字笔画一致，可指定颜色（按钮圆键用白芯）。
pub fn x_glyph(font_size: f32, color: Hsla) -> AnyElement {
    let size = cross_size(font_size);
    let stroke = cross_stroke(font_size);
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let cx = f32::from(bounds.left()) + f32::from(bounds.size.width) * 0.5;
            let cy = f32::from(bounds.top()) + f32::from(bounds.size.height) * 0.5;
            let r = f32::from(bounds.size.width) * 0.36;
            let mut path = PathBuilder::stroke(px(stroke));
            path.move_to(point(px(cx - r), px(cy - r)));
            path.line_to(point(px(cx + r), px(cy + r)));
            path.move_to(point(px(cx + r), px(cy - r)));
            path.line_to(point(px(cx - r), px(cy + r)));
            if let Ok(path) = path.build() {
                window.paint_path(path, color);
            }
        },
    )
    .size(px(size))
    .flex_shrink_0()
    .into_any_element()
}

/// 乘号即按键：几何 × 符号（蓝 #7FA8FF，尺寸 = 字号 × 0.32，竖直居中于数字 x 高）。
pub fn x_key(palette: &Palette, font_size: f32) -> AnyElement {
    let color = palette
        .playstation
        .map_or(palette.ink, |ps| ps.symbol_cross)
        .opacity(0.9);
    div()
        .flex_shrink_0()
        // 数字 line-height 1.1 时，x 高中心比行盒中心略低约 0.04em。
        .mt(px(font_size * 0.04))
        .child(x_glyph(font_size, color))
        .into_any_element()
}

/// 控制台胶囊按钮：PS Blue 实心（主行动）/ 玻璃面（次行动），可带一个几何符号；禁用 40% 不透明度。
/// 不用内置 Button，方便把几何 × / △ / □ 直接作为按键提示排在文字前。
pub fn console_button(
    id: &'static str,
    palette: &Palette,
    primary: bool,
    symbol: Option<FaceSymbol>,
    label: impl Into<SharedString>,
    disabled: bool,
) -> Stateful<Div> {
    let Some(ps) = palette.playstation else {
        return div().id(id);
    };
    let label: SharedString = label.into();
    let fg = if primary { palette.on_action } else { ps.white };
    div()
        .id(id)
        .h(px(36.))
        .px(px(16.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .gap(px(7.))
        .rounded(px(999.))
        .border_1()
        .border_color(if primary {
            palette.action
        } else {
            ps.glass_rim
        })
        .bg(if primary { palette.action } else { ps.glass })
        .font_family(sans())
        .text_size(theme::font(12.5))
        .font_weight(if primary {
            FontWeight::MEDIUM
        } else {
            FontWeight::NORMAL
        })
        .line_height(relative(1.))
        .text_color(fg)
        .whitespace_nowrap()
        .when(disabled, |this| this.opacity(0.4))
        .when_some(symbol, |this, symbol| {
            let color = if primary {
                fg.opacity(0.92)
            } else {
                symbol.color(palette).opacity(0.9)
            };
            this.child(face_symbol_tinted(symbol, 13., color))
        })
        .child(label)
}

/// 带自定义颜色的几何符号（按钮内符号用 92% 白或本色）。
fn face_symbol_tinted(symbol: FaceSymbol, size: f32, color: Hsla) -> AnyElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let center = point(
                bounds.left() + bounds.size.width * 0.5,
                bounds.top() + bounds.size.height * 0.5,
            );
            paint_symbol(window, symbol, center, size, color);
        },
    )
    .size(px(size))
    .flex_shrink_0()
    .into_any_element()
}

/// 蓝色 × 圆键：控制台输入台右侧的提交键（PS Blue 正圆 + 白芯 × 符号），禁用 40%。
pub fn round_x_button(
    id: &'static str,
    palette: &Palette,
    size: f32,
    disabled: bool,
) -> Stateful<Div> {
    let Some(_ps) = palette.playstation else {
        return div().id(id);
    };
    div()
        .id(id)
        .size(px(size))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .bg(palette.action)
        .text_color(palette.on_action)
        .cursor_pointer()
        .when(disabled, |this| this.opacity(0.4))
        .hover(move |style| style.bg(palette.action_hover))
        .active(move |style| style.bg(palette.action_active))
        .child(x_glyph(size * 0.46, palette.on_action))
}

/// 信息卡标题：几何符号（四色各归其位）+ 17 Regular 白字 + 可选右侧 Mist 小字。
pub fn card_title(
    palette: &Palette,
    symbol: FaceSymbol,
    title: impl Into<SharedString>,
    meta: Option<SharedString>,
) -> Div {
    let Some(ps) = palette.playstation else {
        return div();
    };
    let title: SharedString = title.into();
    div()
        .w_full()
        .flex()
        .items_center()
        .gap(px(8.))
        .child(face_symbol(palette, symbol, 13.))
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .font_family(sans())
                .text_size(theme::font(15.))
                .font_weight(FontWeight::NORMAL)
                .line_height(relative(1.2))
                .text_color(ps.white)
                .child(title),
        )
        .when_some(meta, |this, meta| {
            this.child(
                div()
                    .flex_shrink_0()
                    .font_family(sans())
                    .text_size(theme::font(10.5))
                    .font_weight(FontWeight::MEDIUM)
                    .line_height(relative(1.3))
                    .text_color(ps.mist)
                    .child(meta),
            )
        })
}

/// × 按键 + 细体大数字 + 可选单位（单位 0.36 倍字号，坐在数字基线上，绝不用粗体）。
pub fn key_number(
    palette: &Palette,
    value: impl Into<SharedString>,
    unit: Option<&str>,
    size: f32,
    color: Hsla,
) -> Div {
    let value: SharedString = value.into();
    div()
        .flex()
        .items_start()
        .gap(px((size * 0.10).max(4.)))
        .child(x_key(palette, size))
        .child(
            div()
                .text_size(theme::font(size))
                .font_weight(FontWeight::THIN)
                .line_height(relative(1.1))
                .text_color(color)
                .child(value),
        )
        .when_some(unit, |this, unit| {
            this.child(
                div()
                    .pt(px(size * 0.56))
                    .font_family(sans())
                    .text_size(theme::font((size * 0.30).max(11.)))
                    .font_weight(FontWeight::LIGHT)
                    .line_height(relative(1.))
                    .text_color(palette.playstation.map_or(palette.ink2, |ps| ps.mist))
                    .child(unit.to_owned()),
            )
        })
}

/// 针状序列：每根 4pt 宽、圆头；非末根 PS Blue 55%，最后一根白色 100%（= 今天 / 当前选中）。
pub fn needles(palette: &Palette, values: &[u32], width: f32, height: f32) -> Div {
    let Some(ps) = palette.playstation else {
        return div();
    };
    let max = values.iter().copied().max().unwrap_or(0);
    let count = values.len().max(1);
    div()
        .w(px(width))
        .h(px(height))
        .flex()
        .items_end()
        .justify_between()
        .px(px(6.))
        .children(values.iter().enumerate().map(|(index, &value)| {
            let active = index + 1 == count;
            div()
                .w(px(NEEDLE_WIDTH))
                .h(px(needle_height(value, max, height)))
                .rounded_full()
                .bg(if active { ps.white } else { ps.needle_dim })
        }))
}

/// 3pt 细条进度：轨道白 10%，填充 PS Blue，长度 = 对数进度。
pub fn progress_bar(palette: &Palette, value: u32, max: u32, width: f32) -> Div {
    let Some(ps) = palette.playstation else {
        return div();
    };
    let fraction = progress_fraction(value, max);
    div()
        .w(px(width))
        .h(px(3.))
        .rounded_full()
        .bg(ps.bar_track)
        .overflow_hidden()
        .child(
            div()
                .h_full()
                .w(relative(fraction))
                .rounded_full()
                .bg(if value > 0 { ps.ps_blue } else { ps.bar_track }),
        )
}

/// 首页图标横排的方形玻璃块：圆角 18 / 初始字母细体 + 内置蓝色微光。
pub fn app_tile(palette: &Palette, initial: &str, size: f32, dimmed: bool) -> Div {
    let Some(ps) = palette.playstation else {
        return div();
    };
    let radius = size * 0.22;
    div()
        .size(px(size))
        .flex_shrink_0()
        .rounded(px(radius))
        .border_1()
        .border_color(ps.tile_rim)
        .bg(linear_gradient(
            145.,
            linear_color_stop(ps.ps_blue.opacity(if dimmed { 0.20 } else { 0.42 }), 0.),
            linear_color_stop(
                ps.glass_strong.opacity(if dimmed { 0.65 } else { 0.92 }),
                1.,
            ),
        ))
        .flex()
        .items_center()
        .justify_center()
        .when(dimmed, |this| this.opacity(0.75))
        .child(
            div()
                .font_family(display())
                .text_size(theme::font(size * 0.42))
                .font_weight(FontWeight::LIGHT)
                .line_height(relative(1.))
                .text_color(ps.white)
                .child(
                    initial
                        .chars()
                        .next()
                        .unwrap_or('R')
                        .to_uppercase()
                        .to_string(),
                ),
        )
}

/// 仓库图标块：12pt 圆角玻璃底 + 通用 Lucide 图标（Fork / Book）。
pub fn repo_tile(palette: &Palette, icon: IconName, size: f32) -> Div {
    let Some(ps) = palette.playstation else {
        return div();
    };
    div()
        .size(px(size))
        .flex_shrink_0()
        .rounded(px(palette.shape.row_icon_radius))
        .border_1()
        .border_color(ps.tile_rim)
        .bg(ps.tile)
        .flex()
        .items_center()
        .justify_center()
        .child(Icon::new(icon).size(px(size * 0.44)).text_color(ps.white))
}

/// 页头：全大写宽字距眉标 + 32 Light 大标题 + 玻璃计数胶囊 + 右侧动作组。
pub fn page_header(
    palette: &Palette,
    eyebrow: &str,
    title: SharedString,
    count: Option<usize>,
    meta: SharedString,
    actions: impl IntoElement,
) -> AnyElement {
    let Some(ps) = palette.playstation else {
        return div().into_any_element();
    };
    div()
        .flex_shrink_0()
        .flex()
        .items_end()
        .gap(px(16.))
        .pb(px(12.))
        .child(
            div()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(3.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .text_size(theme::font(10.5))
                        .font_weight(FontWeight::MEDIUM)
                        .line_height(relative(1.3))
                        .text_color(ps.mist)
                        .child(wide_label(eyebrow))
                        .child(div().text_color(ps.mist.opacity(0.6)).child("·"))
                        .child(today()),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(12.))
                        .child(
                            div()
                                .whitespace_nowrap()
                                .font_family(display())
                                .text_size(theme::font(palette.typography.page_title_size))
                                .font_weight(palette.weight(palette.typography.page_title_weight))
                                .line_height(relative(1.1))
                                .text_color(ps.white)
                                .child(title),
                        )
                        .when_some(count, |this, count| {
                            this.child(
                                div()
                                    .h(px(24.))
                                    .px(px(10.))
                                    .flex()
                                    .items_center()
                                    .rounded(px(999.))
                                    .border_1()
                                    .border_color(ps.glass_rim)
                                    .bg(ps.glass)
                                    .font_family(sans())
                                    .text_size(theme::font(11.5))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(ps.white)
                                    .child(count.to_string()),
                            )
                        })
                        .when(!meta.is_empty(), |this| {
                            this.child(
                                div()
                                    .min_w_0()
                                    .overflow_hidden()
                                    .whitespace_nowrap()
                                    .text_ellipsis()
                                    .text_size(theme::font(12.5))
                                    .text_color(ps.mist)
                                    .child(meta),
                            )
                        }),
                ),
        )
        .child(div().flex_1())
        .child(div().flex_shrink_0().pb(px(2.)).child(actions))
        .into_any_element()
}

/// 空态 / 加载态：四键菱形（约 112pt）+ 光晕 + Light 标题 + Mist 说明 + PS Blue 主按钮。
pub fn state(
    palette: &Palette,
    leading: Option<IconName>,
    title: SharedString,
    hint: SharedString,
    action: Option<AnyElement>,
    loading: bool,
) -> AnyElement {
    let Some(ps) = palette.playstation else {
        return div().into_any_element();
    };
    let _ = leading;
    div()
        .size_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(10.))
        .p(px(24.))
        .text_center()
        .child(if loading {
            crate::ui::widgets::loading_spinner("playstation-loading", 28., ps.white)
        } else {
            face_disc(palette, 112.)
        })
        .child(
            div()
                .font_family(display())
                .text_size(theme::font(palette.typography.empty_title_size))
                .font_weight(palette.weight(palette.typography.empty_title_weight))
                .line_height(relative(1.25))
                .text_color(ps.white)
                .child(title),
        )
        .child(
            div()
                .max_w(px(380.))
                .font_family(sans())
                .text_size(theme::font(13.))
                .line_height(relative(1.55))
                .text_color(ps.mist)
                .child(hint),
        )
        .when_some(action, |this, action| {
            this.child(div().mt(px(6.)).child(action))
        })
        .into_any_element()
}

/// 玻璃小标签：`○ 本机加密` 一类；符号带本色，文字 Mist。
pub fn hint_chip(
    palette: &Palette,
    symbol: FaceSymbol,
    text: impl Into<SharedString>,
) -> AnyElement {
    let Some(ps) = palette.playstation else {
        return div().into_any_element();
    };
    div()
        .h(px(26.))
        .px(px(10.))
        .flex()
        .items_center()
        .gap(px(6.))
        .rounded(px(999.))
        .border_1()
        .border_color(ps.glass_rim)
        .bg(ps.glass)
        .font_family(sans())
        .text_size(theme::font(11.))
        .font_weight(FontWeight::MEDIUM)
        .line_height(relative(1.3))
        .text_color(ps.mist)
        .child(face_symbol(palette, symbol, 12.))
        .child(text.into())
        .into_any_element()
}

/// 按键提示栏：四色符号 + Mist 文字，放在页尾 / 设置页底部。
pub fn key_hints(palette: &Palette, hints: &[(FaceSymbol, &str)]) -> AnyElement {
    let Some(ps) = palette.playstation else {
        return div().into_any_element();
    };
    div()
        .flex()
        .items_center()
        .justify_center()
        .gap(px(18.))
        .font_family(sans())
        .text_size(theme::font(11.5))
        .text_color(ps.mist)
        .children(hints.iter().map(|&(symbol, label)| {
            div()
                .flex()
                .items_center()
                .gap(px(5.))
                .child(face_symbol(palette, symbol, 11.))
                .child(label.to_owned())
        }))
        .into_any_element()
}

/// 设置 / 令牌页的玻璃圆键：56pt 玻璃圆 + 几何符号或图标，下方 Mist 标签。
pub fn round_action(
    palette: &Palette,
    id: &'static str,
    symbol: FaceSymbol,
    label: &'static str,
    cx: &mut Context<crate::app::ForkSyncApp>,
    on_click: impl Fn(&mut crate::app::ForkSyncApp, &mut Window, &mut Context<crate::app::ForkSyncApp>)
    + 'static,
) -> AnyElement {
    let Some(ps) = palette.playstation else {
        return div().into_any_element();
    };
    div()
        .id(id)
        .flex()
        .flex_col()
        .items_center()
        .gap(px(7.))
        .cursor_pointer()
        .font_family(sans())
        .child(
            div()
                .size(px(52.))
                .rounded_full()
                .border_1()
                .border_color(ps.glass_rim)
                .bg(ps.glass)
                .flex()
                .items_center()
                .justify_center()
                .hover(move |style| style.bg(ps.glass_strong))
                .child(face_symbol(palette, symbol, 22.)),
        )
        .child(
            div()
                .text_size(theme::font(12.))
                .text_color(ps.mist)
                .child(label),
        )
        .on_click(cx.listener(move |this, _, window, cx| on_click(this, window, cx)))
        .into_any_element()
}

/// 光束 / 玻璃面柔影（浮层专用）。
pub fn float_shadow(ps: &PlaystationSkin) -> Vec<BoxShadow> {
    ps.float_shadow()
}

/// 状态语义色：蓝色系落后（Glow）、三角绿已同步、圆红异常。
pub fn status_color(palette: &Palette, kind: gfs_model::StatusKind) -> Hsla {
    let Some(ps) = palette.playstation else {
        return palette.status(kind);
    };
    use gfs_model::StatusKind::*;
    match kind {
        Behind => ps.glow,
        Ahead => ps.mist,
        Latest | Synced => ps.symbol_triangle,
        Problem => ps.symbol_circle,
        Checking => ps.symbol_cross,
        Unknown => ps.mist,
    }
}

#[cfg(test)]
mod tests {
    // 显式导入测试项：不用 `use super::*`，避免 gpui_kit 同名宏遮蔽内置 #[test]。
    use super::{
        FOCUS_BORDER, FOCUS_EXPAND, FOCUS_GAP, cross_size, cross_stroke, needle_height,
        progress_fraction, ring_radius, wide_label,
    };

    #[test]
    fn cross_key_is_32_percent_of_number_size_and_centered_on_x_height() {
        assert!((cross_size(72.) - 23.04).abs() < 1e-4);
        assert!((cross_size(40.) - 12.8).abs() < 1e-4);
        assert!(cross_stroke(72.) >= 1.4 && cross_stroke(72.) <= 2.4);
        assert!(cross_stroke(20.) >= 1.4);
    }

    #[test]
    fn focus_ring_expands_five_points_with_three_point_gap() {
        assert!((ring_radius(18.) - 23.).abs() < 1e-6);
        assert_eq!(FOCUS_BORDER + FOCUS_GAP, FOCUS_EXPAND);
        assert_eq!(FOCUS_GAP, 3.);
        assert_eq!(FOCUS_BORDER, 2.);
    }

    #[test]
    fn needles_use_log_height_and_keep_four_point_baseline() {
        assert_eq!(needle_height(0, 100, 80.), 4.);
        assert!((needle_height(100, 100, 80.) - 80.).abs() < 1e-4);
        let mid = needle_height(10, 100, 80.);
        let high = needle_height(50, 100, 80.);
        assert!(mid > 4. && mid < high && high < 80.);
        // 对数：10/100 的高度大于线性 10%。
        assert!(mid > 4. + 76. * 0.15);
        // 每根 4pt 宽，针高不会超过画布。
        assert!(needle_height(u32::MAX, 100, 80.) <= 80.);
    }

    #[test]
    fn trophy_progress_uses_log_ratio_and_clamps() {
        assert_eq!(progress_fraction(0, 0), 0.);
        assert_eq!(progress_fraction(12, 0), 0.);
        assert!((progress_fraction(100, 100) - 1.).abs() < 1e-6);
        assert!((progress_fraction(0, 100) - 0.).abs() < 1e-6);
        let frac = progress_fraction(10, 100);
        assert!(frac > 0.15 && frac < 0.75);
        assert_eq!(progress_fraction(200, 100), 1.);
    }

    #[test]
    fn wide_label_tracks_only_ascii_alphanumerics() {
        assert_eq!(wide_label("HOME"), "H\u{2009}O\u{2009}M\u{2009}E");
        assert_eq!(
            wide_label("FORK SYNC"),
            "F\u{2009}O\u{2009}R\u{2009}K S\u{2009}Y\u{2009}N\u{2009}C"
        );
        assert_eq!(wide_label("仓库"), "仓库");
    }
}
