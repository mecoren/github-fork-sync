//! Nomos 皮肤的原生视觉组件：增长表盘、日期窗、刻度尺、表背铭文与细体排版。
//!
//! 只借鉴 NOMOS Glashütte 设计语言的色彩、字体、圆角与排版语言，不使用其商标、Logo
//! 或业务素材；表盘铭文使用产品自身的 FORK SYNC / 仓库同步。

use std::time::Duration;

use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use time::{Month, OffsetDateTime, Weekday};

use crate::theme::{self, NomosSkin, Palette};
use crate::ui::widgets;

/// 页面左右边距（规范 24pt）。
pub const MARGIN: f32 = 24.;
/// 令牌页 / 设置页的居中列宽。
pub const COLUMN: f32 = 880.;

/// 表盘刻度数字的窄衬线（系统 Garamond；只用于数字、日期、编号）。
pub fn serif() -> SharedString {
    "Garamond".into()
}

/// 铭文字距：在字符间插入细空格，模拟 +2.2 的宽字距（GPUI 不含 letter-spacing）。
pub fn tracked(text: &str) -> SharedString {
    // GPUI 没有 letter-spacing：用普通空格在字符间模拟 +2.2 的宽字距，词间再宽一档。
    let mut out = String::with_capacity(text.len() * 2);
    let mut last_space = true;
    for ch in text.chars() {
        if ch == ' ' {
            out.push_str("  ");
            last_space = true;
            continue;
        }
        if !last_space {
            out.push(' ');
        }
        out.push(ch);
        last_space = false;
    }
    out.into()
}

/// 今日日期（本地时区）：返回 (日, "12月26日 · 星期六")。
pub fn today() -> (String, String) {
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
    (
        now.day().to_string(),
        format!("{month}{}日 · {weekday}", now.day()),
    )
}

/// 铭文眉题：10.5 Medium、全大写宽字距、石墨灰。
pub fn eyebrow(palette: &Palette, text: impl AsRef<str>) -> Div {
    div()
        .whitespace_nowrap()
        .font_family(theme::sans())
        .text_size(theme::font(10.5))
        .font_weight(FontWeight::MEDIUM)
        .line_height(relative(1.3))
        .text_color(palette.ink3)
        .child(tracked(text.as_ref()))
}

/// 整宽发丝线（印刷黑 18%）。
pub fn hairline(palette: &Palette) -> Div {
    div()
        .h(px(1.))
        .w_full()
        .flex_shrink_0()
        .bg(palette.nomos.map_or(palette.hairline, |nomos| nomos.rule))
}

/// 次级分隔线（印刷黑 12%）。
pub fn rule_soft(palette: &Palette) -> Div {
    div().h(px(1.)).w_full().flex_shrink_0().bg(palette
        .nomos
        .map_or(palette.hairline, |nomos| nomos.rule_soft))
}

/// 细框登记卡：1px 发丝线描边、直角（0–2pt 圆角），没有填充与阴影。
pub fn thin_frame(palette: &Palette, body: impl IntoElement) -> Div {
    let rule = palette.nomos.map_or(palette.hairline, |nomos| nomos.rule);
    div()
        .rounded(px(palette.shape.panel_radius))
        .border_1()
        .border_color(rule)
        .child(body)
}

/// 日期窗：细框小方窗 + 磨砂镀层面 + 窄衬线日期，窗框上下各一颗 3pt 日历红点。
pub fn date_window(palette: &Palette) -> AnyElement {
    let Some(nomos) = palette.nomos else {
        return div().into_any_element();
    };
    let (day, _) = today();
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(4.))
        .flex_shrink_0()
        .child(div().size(px(3.5)).rounded_full().bg(nomos.red))
        .child(
            div()
                .w(px(29.))
                .h(px(30.))
                .flex()
                .items_center()
                .justify_center()
                .border_1()
                .border_color(nomos.rule)
                .bg(nomos.frosted)
                .font_family(serif())
                .text_size(theme::font(18.))
                .font_weight(FontWeight::LIGHT)
                .line_height(relative(1.))
                .text_color(nomos.print)
                .child(day),
        )
        .child(div().size(px(3.5)).rounded_full().bg(nomos.red))
        .into_any_element()
}

/// 分钟刻度尺：60 格等距发丝竖刻，每 5 格加长加深，作为分隔与仪式。
pub fn minute_ruler(palette: &Palette, height: f32) -> AnyElement {
    let Some(nomos) = palette.nomos else {
        return div().into_any_element();
    };
    let minor = nomos.rule;
    let major = nomos.graphite.opacity(0.72);
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let width = f32::from(bounds.size.width);
            let height = f32::from(bounds.size.height);
            let left = f32::from(bounds.left());
            let top = f32::from(bounds.top());
            if width <= 1. {
                return;
            }
            // 两套刻度分开描边：细刻 0.75pt，五格主刻 1.1pt 且更高。
            let mut faint = PathBuilder::stroke(px(0.75));
            let mut strong = PathBuilder::stroke(px(1.1));
            for index in 0..60 {
                let x = left + width * index as f32 / 59.;
                let is_major = index % 5 == 0;
                let tick_height = if is_major { height } else { height * 0.5 };
                let builder = if is_major { &mut strong } else { &mut faint };
                builder.move_to(point(px(x), px(top + height - tick_height)));
                builder.line_to(point(px(x), px(top + height)));
            }
            if let Ok(path) = faint.build() {
                window.paint_path(path, minor);
            }
            if let Ok(path) = strong.build() {
                window.paint_path(path, major);
            }
        },
    )
    .w_full()
    .h(px(height))
    .into_any_element()
}

/// 对数刻度映射：10 点位 = 1，12 点位 = 10，2 点位 = 100，4 点位 = 1000（每十倍 60°）。
pub fn dial_angle(value: f32) -> f32 {
    let decades = value.max(1.).log10().clamp(0., 3.);
    (300. + 60. * decades).to_radians()
}

/// 增长表盘：60 格分钟刻度（5 的倍数加长）、1/10/100/1000 对数刻度数字、
/// 时针（前值 / 已选）≤ 0.40R、分针（今值 / 落后）带表盘色描边避让、6 点位副表盘与 12 点位铭文。
pub fn dial(
    palette: &Palette,
    size: f32,
    hour_value: u32,
    minute_value: u32,
    sub_value: String,
    sub_label: &'static str,
    inscription: &'static str,
) -> AnyElement {
    let Some(nomos) = palette.nomos else {
        return div().into_any_element();
    };
    let r = size / 2.;
    let center = r;
    let tick_rule = nomos.rule;
    let tick_major = nomos.graphite.opacity(0.85);
    let ring = nomos.rule;
    let print = nomos.print;
    let graphite = nomos.graphite;
    let blue = nomos.blue;
    let silver = nomos.silver;
    let hour_angle = dial_angle(hour_value as f32);
    let minute_angle = dial_angle(minute_value as f32);

    // 底层：外圈发丝圆、60 格分钟刻度、6 点位副表盘圆环。
    let face = canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let c = bounds.center();
            let w = f32::from(bounds.size.width.min(bounds.size.height));
            let radius = w / 2.;
            let cx = f32::from(c.x);
            let cy = f32::from(c.y);
            let polar = |radius: f32, angle: f32| -> Point<Pixels> {
                point(px(cx + radius * angle.sin()), px(cy - radius * angle.cos()))
            };
            // 外圈发丝线。
            let mut outer = PathBuilder::stroke(px(1.));
            outer.move_to(point(px(cx - (radius - 1.)), px(cy)));
            outer.arc_to(
                point(px(radius - 1.), px(radius - 1.)),
                px(0.),
                false,
                true,
                point(px(cx + (radius - 1.)), px(cy)),
            );
            outer.arc_to(
                point(px(radius - 1.), px(radius - 1.)),
                px(0.),
                false,
                true,
                point(px(cx - (radius - 1.)), px(cy)),
            );
            outer.close();
            if let Ok(path) = outer.build() {
                window.paint_path(path, ring);
            }
            // 60 格分钟刻度：每 5 格（整点）加长，宽度略粗。
            let mut minor = PathBuilder::stroke(px(0.75));
            let mut major = PathBuilder::stroke(px(1.15));
            for index in 0..60 {
                let angle = (index as f32) * std::f32::consts::TAU / 60.;
                let is_major = index % 5 == 0;
                let inner = radius - if is_major { 11. } else { 7.5 };
                let outer_r = radius - 4.;
                let builder = if is_major { &mut major } else { &mut minor };
                builder.move_to(polar(inner, angle));
                builder.line_to(polar(outer_r, angle));
            }
            if let Ok(path) = minor.build() {
                window.paint_path(path, tick_rule);
            }
            if let Ok(path) = major.build() {
                window.paint_path(path, tick_major);
            }
            // 6 点位副表盘外圈（半径 0.19R，圆心在 0.52R）。
            let sub_center = polar(radius * 0.52, std::f32::consts::PI);
            let sub_r = radius * 0.20;
            let mut sub = PathBuilder::stroke(px(1.));
            sub.move_to(point(sub_center.x - px(sub_r), sub_center.y));
            sub.arc_to(
                point(px(sub_r), px(sub_r)),
                px(0.),
                false,
                true,
                point(sub_center.x + px(sub_r), sub_center.y),
            );
            sub.arc_to(
                point(px(sub_r), px(sub_r)),
                px(0.),
                false,
                true,
                point(sub_center.x - px(sub_r), sub_center.y),
            );
            sub.close();
            if let Ok(path) = sub.build() {
                window.paint_path(path, ring);
            }
        },
    )
    .absolute()
    .inset_0();

    // 中层：印刷层——1/10/100/1000 对数刻度数字、12 点位铭文与副表盘读数。
    let numeral_size = (size * 0.052).clamp(9.5, 11.5);
    let numeral_offset = r * 0.705;
    let numeral = |text: &'static str, angle_deg: f32| -> AnyElement {
        let angle = angle_deg.to_radians();
        let x = center + numeral_offset * angle.sin();
        let y = center - numeral_offset * angle.cos();
        div()
            .absolute()
            .left(px(x - 18.))
            .top(px(y - 8.))
            .w(px(36.))
            .flex()
            .justify_center()
            .font_family(serif())
            .text_size(theme::font(numeral_size))
            .line_height(relative(1.))
            .text_color(graphite)
            .child(text)
            .into_any_element()
    };
    let sub_center_y = center + r * 0.52;
    let sub_r = r * 0.20;
    let printed = div()
        .absolute()
        .inset_0()
        .child(numeral("1", 300.))
        .child(numeral("10", 0.))
        .child(numeral("100", 60.))
        .child(numeral("1000", 120.))
        .child(
            div()
                .absolute()
                .left_0()
                .right_0()
                .top(px(center - r * 0.5 - 4.))
                .flex()
                .justify_center()
                .font_family(theme::sans())
                .text_size(theme::font(8.))
                .font_weight(FontWeight::MEDIUM)
                .line_height(relative(1.))
                .text_color(graphite)
                .child(tracked(inscription)),
        )
        .child(
            div()
                .absolute()
                .left(px(center - sub_r))
                .top(px(sub_center_y - sub_r))
                .w(px(sub_r * 2.))
                .h(px(sub_r * 2.))
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(1.))
                .child(
                    div()
                        .font_family(theme::display())
                        .text_size(theme::font(14.))
                        .font_weight(FontWeight::LIGHT)
                        .line_height(relative(1.))
                        .text_color(print)
                        .child(sub_value),
                )
                .child(
                    div()
                        .text_size(theme::font(7.5))
                        .line_height(relative(1.))
                        .text_color(graphite)
                        .child(sub_label),
                ),
        );

    // 顶层：蓝钢双针（时针 ≤ 0.40R；分针先画表盘色 1.5pt 描边再叠蓝钢针，避免压字）。
    let hour_len = r * 0.38;
    let minute_len = r * 0.66;
    let hour_width = (r * 0.03).clamp(1.8, 3.);
    let minute_width = (r * 0.02).clamp(1.3, 2.2);
    let hands = canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let c = bounds.center();
            let cx = f32::from(c.x);
            let cy = f32::from(c.y);
            let polar = |radius: f32, angle: f32| -> Point<Pixels> {
                point(px(cx + radius * angle.sin()), px(cy - radius * angle.cos()))
            };
            // 表盘色描边：分针与时针下方留出 1.5pt 间隙，像真指针浮在印刷层上方。
            let mut halo = |angle: f32, len: f32, width: f32, color: Hsla| {
                let half = width / 2. + 1.5;
                let perp = angle + std::f32::consts::FRAC_PI_2;
                let tip = polar(len + 1.2, angle);
                let left = point(px(cx + half * perp.sin()), px(cy - half * perp.cos()));
                let right = point(px(cx - half * perp.sin()), px(cy + half * perp.cos()));
                let mut fill = PathBuilder::fill();
                fill.move_to(left);
                fill.line_to(tip);
                fill.line_to(right);
                fill.close();
                if let Ok(path) = fill.build() {
                    window.paint_path(path, color);
                }
            };
            halo(minute_angle, minute_len, minute_width, silver);
            halo(hour_angle, hour_len, hour_width, silver);
            let mut needle = |angle: f32, len: f32, width: f32, color: Hsla| {
                let half = width / 2.;
                let perp = angle + std::f32::consts::FRAC_PI_2;
                let tip = polar(len, angle);
                let left = point(px(cx + half * perp.sin()), px(cy - half * perp.cos()));
                let right = point(px(cx - half * perp.sin()), px(cy + half * perp.cos()));
                // 短锥针尖：针身从中心收窄到尖端。
                let mut fill = PathBuilder::fill();
                fill.move_to(left);
                fill.line_to(tip);
                fill.line_to(right);
                fill.close();
                if let Ok(path) = fill.build() {
                    window.paint_path(path, color);
                }
                let mut tail = PathBuilder::fill();
                let back = polar(-len * 0.12, angle);
                tail.move_to(left);
                tail.line_to(back);
                tail.line_to(right);
                tail.close();
                if let Ok(path) = tail.build() {
                    window.paint_path(path, color);
                }
            };
            needle(hour_angle, hour_len, hour_width, blue);
            needle(minute_angle, minute_len, minute_width, blue);
            // 中心轴：蓝钢圆帽 + 表盘色细环。
            let hub = polar(0., 0.);
            let mut hub_fill = PathBuilder::fill();
            let hub_r = 3.6;
            hub_fill.move_to(point(hub.x - px(hub_r), hub.y));
            hub_fill.arc_to(
                point(px(hub_r), px(hub_r)),
                px(0.),
                false,
                true,
                point(hub.x + px(hub_r), hub.y),
            );
            hub_fill.arc_to(
                point(px(hub_r), px(hub_r)),
                px(0.),
                false,
                true,
                point(hub.x - px(hub_r), hub.y),
            );
            hub_fill.close();
            if let Ok(path) = hub_fill.build() {
                window.paint_path(path, blue);
            }
            let mut hub_dot = PathBuilder::fill();
            hub_dot.move_to(point(hub.x - px(1.1), hub.y));
            hub_dot.arc_to(
                point(px(1.1), px(1.1)),
                px(0.),
                false,
                true,
                point(hub.x + px(1.1), hub.y),
            );
            hub_dot.arc_to(
                point(px(1.1), px(1.1)),
                px(0.),
                false,
                true,
                point(hub.x - px(1.1), hub.y),
            );
            hub_dot.close();
            if let Ok(path) = hub_dot.build() {
                window.paint_path(path, silver);
            }
        },
    )
    .absolute()
    .inset_0();

    div()
        .relative()
        .size(px(size))
        .flex_shrink_0()
        .child(face)
        .child(printed)
        .child(hands)
        .into_any_element()
}

/// 表背铭文：外圈发丝圆、内圈平行波纹带（4pt 明暗交替、微斜 20°、≤5% 不透明度）、
/// 上弧中文名、下弧正向可读拉丁名、圆心版本号与圆心上方的日历红点。
pub fn caseback(
    palette: &Palette,
    size: f32,
    top_chinese: &'static str,
    bottom_latin: &'static str,
    center_text: String,
) -> AnyElement {
    let Some(nomos) = palette.nomos else {
        return div().into_any_element();
    };
    let stripe = nomos.stripe;
    let rule = nomos.rule;
    let rule_soft = nomos.rule_soft;
    let ink = nomos.print;
    let graphite = nomos.graphite;
    let red = nomos.red;
    let ring = canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let c = bounds.center();
            let cx = f32::from(c.x);
            let cy = f32::from(c.y);
            let radius = f32::from(bounds.size.width.min(bounds.size.height)) / 2.;
            let mut draw_ring = |radius: f32, color: Hsla| {
                let mut path = PathBuilder::stroke(px(1.));
                path.move_to(point(px(cx - radius), px(cy)));
                path.arc_to(
                    point(px(radius), px(radius)),
                    px(0.),
                    false,
                    true,
                    point(px(cx + radius), px(cy)),
                );
                path.arc_to(
                    point(px(radius), px(radius)),
                    px(0.),
                    false,
                    true,
                    point(px(cx - radius), px(cy)),
                );
                path.close();
                if let Ok(path) = path.build() {
                    window.paint_path(path, color);
                }
            };
            draw_ring(radius - 1., rule);
            let inner = radius * 0.80;
            draw_ring(inner, rule_soft);
            // 格拉苏蒂条纹：4pt 宽明暗交替带，整体倾斜 20°，只画在铭文内圈以内。
            let stripes_r = radius * 0.76;
            let tilt = 20f32.to_radians();
            let (sin, cos) = (tilt.sin(), tilt.cos());
            let mut offset = -stripes_r;
            while offset < stripes_r {
                let v0 = offset;
                let v1 = offset + 4.;
                if v1 <= stripes_r {
                    let u0 = (stripes_r * stripes_r - v0 * v0).max(0.).sqrt();
                    let u1 = (stripes_r * stripes_r - v1 * v1).max(0.).sqrt();
                    let to_dial = |u: f32, v: f32| -> Point<Pixels> {
                        point(px(cx + u * cos - v * sin), px(cy + u * sin + v * cos))
                    };
                    let mut band = PathBuilder::fill();
                    band.move_to(to_dial(u0, v0));
                    band.line_to(to_dial(u1, v1));
                    band.line_to(to_dial(-u1, v1));
                    band.line_to(to_dial(-u0, v0));
                    band.close();
                    if let Ok(path) = band.build() {
                        window.paint_path(path, stripe);
                    }
                }
                offset += 8.;
            }
        },
    )
    .absolute()
    .inset_0();

    // 上弧中文名（顺弧排布）、下弧拉丁名（正向可读，逐字放在下半圆上）。
    let r_text = size / 2. * 0.88;
    let char_box = 16.;
    let mut arc_chars = Vec::new();
    let count = top_chinese.chars().count().max(1);
    let top_step = if count > 1 { 26. } else { 0. };
    for (index, ch) in top_chinese.chars().enumerate() {
        let angle = (-(count as f32 - 1.) / 2. + index as f32) * top_step;
        let rad = angle.to_radians();
        arc_chars.push(
            div()
                .absolute()
                .left(px(center_of(size) + r_text * rad.sin() - char_box / 2.))
                .top(px(center_of(size) - r_text * rad.cos() - char_box / 2.))
                .w(px(char_box))
                .h(px(char_box))
                .flex()
                .items_center()
                .justify_center()
                .text_size(theme::font(11.))
                .font_weight(FontWeight::NORMAL)
                .line_height(relative(1.))
                .text_color(ink)
                .child(ch.to_string()),
        );
    }
    let latin: Vec<char> = bottom_latin.chars().collect();
    let latin_count = latin.len().max(1) as f32;
    let bottom_span = 112f32;
    for (index, ch) in latin.iter().enumerate() {
        if *ch == ' ' {
            continue;
        }
        // 下弧从左到右：以 6 点位（180°）为中心，左侧 180°+span/2 递减到右侧 180°-span/2；
        // 逐字保持正向，符合真表背「下弧字正读」的刻法。
        let fraction = if latin_count > 1. {
            index as f32 / (latin_count - 1.)
        } else {
            0.5
        };
        let start = 180. + bottom_span / 2.;
        let end = 180. - bottom_span / 2.;
        let theta = (start + (end - start) * fraction).to_radians();
        let x = center_of(size) + r_text * theta.sin();
        let y = center_of(size) - r_text * theta.cos();
        arc_chars.push(
            div()
                .absolute()
                .left(px(x - char_box / 2.))
                .top(px(y - char_box / 2.))
                .w(px(char_box))
                .h(px(char_box))
                .flex()
                .items_center()
                .justify_center()
                .font_family(theme::sans())
                .text_size(theme::font(9.5))
                .font_weight(FontWeight::MEDIUM)
                .line_height(relative(1.))
                .text_color(graphite)
                .child(ch.to_string()),
        );
    }

    let center = center_of(size);
    div()
        .relative()
        .size(px(size))
        .flex_shrink_0()
        .child(ring)
        .children(arc_chars)
        .child(
            div()
                .absolute()
                .left(px(center - 2.))
                .top(px(center - 22.))
                .size(px(4.))
                .rounded_full()
                .bg(red),
        )
        .child(
            div()
                .absolute()
                .left_0()
                .right_0()
                .top(px(center - 8.))
                .flex()
                .justify_center()
                .font_family(theme::display())
                .text_size(theme::font(13.))
                .font_weight(FontWeight::LIGHT)
                .line_height(relative(1.))
                .text_color(graphite)
                .child(center_text),
        )
        .into_any_element()
}

fn center_of(size: f32) -> f32 {
    size / 2.
}

/// 参数表行（Caliber Sheet）：左列小号石墨灰标签、右列正文、行间发丝线。
pub fn caliber_row(palette: &Palette, label: &'static str, value: impl IntoElement) -> Div {
    div()
        .min_h(px(40.))
        .py(px(8.))
        .flex()
        .items_center()
        .gap(px(12.))
        .border_b_1()
        .border_color(
            palette
                .nomos
                .map_or(palette.hairline, |nomos| nomos.rule_soft),
        )
        .child(
            div()
                .w(px(84.))
                .flex_shrink_0()
                .text_size(theme::font(12.))
                .line_height(relative(1.35))
                .text_color(palette.ink3)
                .child(label),
        )
        .child(
            div()
                .min_w(px(0.))
                .flex_1()
                .text_size(theme::font(13.))
                .line_height(relative(1.45))
                .text_color(palette.ink)
                .child(value),
        )
}

/// 登记卡右侧的蓝钢圆箭头：1px 蓝钢细圆 + 箭头，无填充。
pub fn blue_circle_arrow(palette: &Palette, size: f32) -> Div {
    let blue = palette.nomos.map_or(palette.accent, |nomos| nomos.blue);
    div()
        .size(px(size))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .border_1()
        .border_color(blue)
        .text_color(blue)
        .child(Icon::new(IconName::ArrowRight).size(px(size * 0.42)))
}

/// 细长的秒针式加载指示器：发丝圆轨 + 蓝钢指针匀速绕行；减少动态效果时停在初始姿态。
pub fn spinner(palette: &Palette, size: f32) -> AnyElement {
    let Some(nomos) = palette.nomos else {
        return div().into_any_element();
    };
    let rule = nomos.rule;
    let blue = nomos.blue;
    div()
        .size(px(size))
        .flex_shrink_0()
        .with_animation(
            ElementId::Name(SharedString::from("nomos-spinner")),
            Animation::new(Duration::from_millis(1500)).repeat(),
            move |this, delta| {
                this.child(
                    canvas(
                        |_, _, _| (),
                        move |bounds, _, window, _| {
                            let c = bounds.center();
                            let cx = f32::from(c.x);
                            let cy = f32::from(c.y);
                            let radius =
                                f32::from(bounds.size.width.min(bounds.size.height)) / 2. - 1.;
                            let mut track = PathBuilder::stroke(px(1.));
                            track.move_to(point(px(cx - radius), px(cy)));
                            track.arc_to(
                                point(px(radius), px(radius)),
                                px(0.),
                                false,
                                true,
                                point(px(cx + radius), px(cy)),
                            );
                            track.arc_to(
                                point(px(radius), px(radius)),
                                px(0.),
                                false,
                                true,
                                point(px(cx - radius), px(cy)),
                            );
                            track.close();
                            if let Ok(path) = track.build() {
                                window.paint_path(path, rule);
                            }
                            let angle = delta * std::f32::consts::TAU;
                            let tip = point(
                                px(cx + radius * 0.72 * angle.sin()),
                                px(cy - radius * 0.72 * angle.cos()),
                            );
                            let mut hand = PathBuilder::stroke(px(1.8));
                            hand.move_to(point(px(cx), px(cy)));
                            hand.line_to(tip);
                            if let Ok(path) = hand.build() {
                                window.paint_path(path, blue);
                            }
                            let mut hub = PathBuilder::fill();
                            let hub_r = 2.2;
                            hub.move_to(point(px(cx - hub_r), px(cy)));
                            hub.arc_to(
                                point(px(hub_r), px(hub_r)),
                                px(0.),
                                false,
                                true,
                                point(px(cx + hub_r), px(cy)),
                            );
                            hub.arc_to(
                                point(px(hub_r), px(hub_r)),
                                px(0.),
                                false,
                                true,
                                point(px(cx - hub_r), px(cy)),
                            );
                            hub.close();
                            if let Ok(path) = hub.build() {
                                window.paint_path(path, blue);
                            }
                        },
                    )
                    .size_full(),
                )
            },
        )
        .into_any_element()
}

/// 空态 / 加载态：72px 发丝分钟刻度圆（空态带静止双针，加载态为秒针转环）+ 细体标题 + 石墨灰说明。
pub fn state(
    palette: &Palette,
    icon: Option<IconName>,
    title: SharedString,
    hint: SharedString,
    action: Option<AnyElement>,
    loading: bool,
) -> AnyElement {
    let Some(nomos) = palette.nomos else {
        return div().into_any_element();
    };
    let leading: AnyElement = if loading {
        spinner(palette, 72.)
    } else {
        let rule = nomos.rule;
        let major_color = nomos.graphite.opacity(0.8);
        let blue = nomos.blue;
        let ring = canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                let c = bounds.center();
                let cx = f32::from(c.x);
                let cy = f32::from(c.y);
                let radius = f32::from(bounds.size.width.min(bounds.size.height)) / 2.;
                let polar = |r: f32, angle: f32| -> Point<Pixels> {
                    point(px(cx + r * angle.sin()), px(cy - r * angle.cos()))
                };
                let mut minor = PathBuilder::stroke(px(0.75));
                let mut major = PathBuilder::stroke(px(1.1));
                for index in 0..60 {
                    let angle = (index as f32) * std::f32::consts::TAU / 60.;
                    let is_major = index % 5 == 0;
                    let inner = radius - if is_major { 9. } else { 6. };
                    let builder = if is_major { &mut major } else { &mut minor };
                    builder.move_to(polar(inner, angle));
                    builder.line_to(polar(radius - 1.5, angle));
                }
                if let Ok(path) = minor.build() {
                    window.paint_path(path, rule);
                }
                if let Ok(path) = major.build() {
                    window.paint_path(path, major_color);
                }
                // 静止双针：时针 10 点位（值 1）、分针 2 点位（值 100），只是表盘语言，不虚构读数。
                let mut hour = PathBuilder::stroke(px(1.8));
                hour.move_to(point(px(cx), px(cy)));
                hour.line_to(polar(radius * 0.34, 300f32.to_radians()));
                if let Ok(path) = hour.build() {
                    window.paint_path(path, blue);
                }
                let mut minute = PathBuilder::stroke(px(1.4));
                minute.move_to(point(px(cx), px(cy)));
                minute.line_to(polar(radius * 0.58, 60f32.to_radians()));
                if let Ok(path) = minute.build() {
                    window.paint_path(path, blue);
                }
            },
        )
        .size_full();
        div()
            .relative()
            .size(px(72.))
            .flex_shrink_0()
            .child(ring)
            .when_some(icon, |this, icon| {
                this.child(
                    div()
                        .absolute()
                        .left(px(28.))
                        .top(px(28.))
                        .child(Icon::new(icon).size(px(16.)).text_color(nomos.graphite)),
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
                .text_size(theme::font(18.))
                .font_weight(FontWeight::LIGHT)
                .line_height(relative(1.35))
                .text_color(palette.ink)
                .child(title),
        )
        .child(
            div()
                .max_w(px(320.))
                .text_center()
                .text_size(theme::font(13.))
                .line_height(relative(1.55))
                .text_color(palette.ink2)
                .child(hint),
        );
    if let Some(action) = action {
        body = body.child(div().pt(px(4.)).child(action));
    }
    body.into_any_element()
}

/// Nomos 页头：上排品牌铭文 + 页面代号，下排 34 Light 细体页名 + 日期/计数元信息与动作组。
pub fn page_header(
    palette: &Palette,
    eyebrow_text: &str,
    title: SharedString,
    count: Option<usize>,
    meta: SharedString,
    actions: impl IntoElement,
) -> AnyElement {
    let code = match eyebrow_text {
        "REPOSITORIES" => "REPOSITORIES",
        "TOKENS" => "TOKENS",
        "SETTINGS" => "SETTINGS",
        other => other,
    };
    let (_, date) = today();
    let mut meta_row = div()
        .flex()
        .items_center()
        .gap(px(8.))
        .text_size(theme::font(12.5))
        .line_height(relative(1.4))
        .child(div().text_color(palette.ink2).child(date))
        .child(div().text_color(palette.ink3).child("·"))
        .child(
            div()
                .text_size(theme::font(12.5))
                .text_color(palette.ink2)
                .child(meta),
        );
    if let Some(count) = count {
        meta_row = meta_row
            .child(div().text_color(palette.ink3).child("·"))
            .child(
                div()
                    .font_family(theme::display())
                    .text_size(theme::font(13.))
                    .font_weight(FontWeight::LIGHT)
                    .text_color(palette.ink)
                    .child(format!("共 {count} 项")),
            );
    }
    div()
        .flex_shrink_0()
        .flex()
        .flex_col()
        .gap(px(8.))
        .pb(px(14.))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(eyebrow(palette, "GITHUB FORK SYNC"))
                .child(eyebrow(palette, code)),
        )
        .child(
            div()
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
                                .text_size(theme::font(palette.typography.page_title_size))
                                .font_weight(palette.weight(palette.typography.page_title_weight))
                                .line_height(relative(1.12))
                                .text_color(palette.ink)
                                .child(title),
                        )
                        .child(meta_row),
                )
                .child(div().flex_1())
                .child(div().flex_shrink_0().pb(px(2.)).child(actions)),
        )
        .into_any_element()
}

/// 供表盘带使用的 Nomos 色板；其他皮肤返回 None。
pub fn tokens(palette: &Palette) -> Option<NomosSkin> {
    palette.nomos
}

/// 应用标记：20px 发丝表盘 + 两根蓝钢短针（只借用表盘语言，不使用任何品牌 Logo）。
pub fn mark(palette: &Palette, size: f32) -> AnyElement {
    let Some(nomos) = palette.nomos else {
        return div().into_any_element();
    };
    let rule = nomos.rule;
    let blue = nomos.blue;
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let c = bounds.center();
            let cx = f32::from(c.x);
            let cy = f32::from(c.y);
            let radius = f32::from(bounds.size.width.min(bounds.size.height)) / 2. - 1.;
            let mut ring = PathBuilder::stroke(px(1.));
            ring.move_to(point(px(cx - radius), px(cy)));
            ring.arc_to(
                point(px(radius), px(radius)),
                px(0.),
                false,
                true,
                point(px(cx + radius), px(cy)),
            );
            ring.arc_to(
                point(px(radius), px(radius)),
                px(0.),
                false,
                true,
                point(px(cx - radius), px(cy)),
            );
            ring.close();
            if let Ok(path) = ring.build() {
                window.paint_path(path, rule);
            }
            let mut hand = |angle: f32, len: f32, width: f32| {
                let tip = point(
                    px(cx + radius * len * angle.sin()),
                    px(cy - radius * len * angle.cos()),
                );
                let mut path = PathBuilder::stroke(px(width));
                path.move_to(point(px(cx), px(cy)));
                path.line_to(tip);
                if let Ok(path) = path.build() {
                    window.paint_path(path, blue);
                }
            };
            hand(300f32.to_radians(), 0.62, 1.2);
            hand(60f32.to_radians(), 0.84, 1.);
        },
    )
    .size(px(size))
    .flex_shrink_0()
    .into_any_element()
}

/// 小圆点（日历红点 / 状态点复用）。
pub fn dot(color: Hsla, size: f32) -> Div {
    widgets::dot(color, size)
}

#[cfg(test)]
mod tests {
    use super::{dial_angle, tracked};

    #[test]
    fn dial_angle_places_decades_at_clock_positions() {
        // 1 在 10 点位（-60°），10 在 12 点位（0°），100 在 2 点位（60°），1000 在 4 点位（120°）。
        let deg = |value: f32| dial_angle(value).to_degrees();
        assert!((deg(1.) - 300.).abs() < 0.01);
        assert!((deg(10.) - 360.).abs() < 0.01);
        assert!((deg(100.) - 420.).abs() < 0.01);
        assert!((deg(1000.) - 480.).abs() < 0.01);
        // 0 与 1 都停在 10 点位；超过 1000 被夹在 4 点位。
        assert!((deg(0.) - 300.).abs() < 0.01);
        assert!((deg(5000.) - 480.).abs() < 0.01);
    }

    #[test]
    fn tracked_inserts_thin_spaces_between_glyphs() {
        assert_eq!(tracked("FORK").as_ref(), "F O R K");
        assert_eq!(tracked("A B").as_ref(), "A  B");
    }
}
