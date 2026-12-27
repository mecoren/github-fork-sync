//! IKEA 皮肤的原生视觉组件：黄价签、黑框吊牌、穿绳孔、装配说明书、购物清单横线、
//! 小铅笔与纸卷尺。
//!
//! 只借鉴 IKEA 设计语言的色彩、字体、圆角与排版语言，不使用其商标、Logo 或业务素材；
//! 文案与数据均来自本应用自身。

use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use time::{Month, OffsetDateTime, Weekday};

use crate::theme::{self, Palette};
use crate::ui::widgets;

/// 页面左右边距（规范 16pt）。
pub const MARGIN: f32 = 16.;
/// 令牌页 / 设置页的居中列宽。
pub const COLUMN: f32 = 920.;

/// 价签数字、步骤号与货号使用 Verdana Bold（系统自带，中文回退到雅黑）。
pub fn numeric() -> SharedString {
    "Verdana".into()
}

/// 今日日期：返回 "12月27日 · 周日"。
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

/// 物件外框：1.5pt 印刷黑（GPUI 以 2px 近似）直角框，白纸底，无投影。
pub fn frame(palette: &Palette, body: impl IntoElement) -> Div {
    div()
        .rounded(px(0.))
        .border_2()
        .border_color(palette.ikea.map_or(palette.ink, |skin| skin.ink))
        .bg(palette.surface1)
        .child(body)
}

/// 小标签：Verdana Bold 10.5 货号式 1px 黑框（不用等宽字体）。
pub fn sku(palette: &Palette, text: impl Into<SharedString>) -> Div {
    div()
        .h(px(22.))
        .px(px(7.))
        .flex()
        .items_center()
        .flex_shrink_0()
        .rounded(px(0.))
        .border_1()
        .border_color(palette.ikea.map_or(palette.ink, |skin| skin.ink))
        .bg(palette.surface1)
        .font_family(numeric())
        .text_size(theme::font(10.5))
        .font_weight(FontWeight::BOLD)
        .line_height(relative(1.))
        .text_color(palette.ink)
        .child(text.into())
}

/// 货号使用当前皮肤文字色（暗色下为浅墨，但框线仍是墨色）。
pub fn sku_text(palette: &Palette, text: impl Into<SharedString>) -> Div {
    sku(palette, text).text_color(palette.ink)
}

/// 吊牌顶部正中穿绳孔：一小段绳（2×10 墨线）+ 直径 10 的空心圆孔。
pub fn tag_hole(palette: &Palette) -> AnyElement {
    let ink = palette.ikea.map_or(palette.ink, |skin| skin.ink);
    div()
        .flex()
        .flex_col()
        .items_center()
        .flex_shrink_0()
        .child(div().w(px(2.)).h(px(9.)).bg(ink))
        .child(
            div()
                .size(px(10.))
                .rounded_full()
                .border_2()
                .border_color(ink)
                .bg(palette.surface1),
        )
        .into_any_element()
}

/// 价格写法：数字 Verdana Bold、紧贴；单位只有数字 0.30–0.38 倍，顶端对齐大写高度。
///
/// 规范禁止 baselineOffset（会撑开行高）：这里用 HStack 顶部对齐 + padding-top
/// `(A₁ − C₁) − (A₂ − C₂)` 的近似（Segoe UI / Verdana 的 ascender−capHeight 约 0.26 em）。
pub fn price(
    _palette: &Palette,
    value: impl Into<SharedString>,
    unit: &str,
    size: f32,
    color: Hsla,
) -> Div {
    let unit_size = size * 0.34;
    let pad_top = (0.26 * (size - unit_size)).max(0.);
    let gap = (0.04 * size).max(1.);
    div()
        .flex()
        .items_start()
        .gap(px(gap))
        .text_color(color)
        .child(
            div()
                .font_family(numeric())
                .text_size(theme::font(size))
                .font_weight(FontWeight::BOLD)
                .line_height(relative(0.84))
                .child(value.into()),
        )
        .when(!unit.is_empty(), |this| {
            this.child(
                div()
                    .pt(px(pad_top))
                    .font_family(numeric())
                    .text_size(theme::font(unit_size))
                    .font_weight(FontWeight::BOLD)
                    .line_height(relative(1.))
                    .child(unit.to_owned()),
            )
        })
}

/// 小标题：11.5 Bold、墨二色，用于说明书 / 清单区块的眉题。
pub fn eyebrow(palette: &Palette, text: impl Into<SharedString>) -> Div {
    div()
        .text_size(theme::font(11.5))
        .font_weight(FontWeight::BOLD)
        .line_height(relative(1.3))
        .text_color(palette.ink2)
        .child(text.into())
}

/// 门店大标题：日期眉题 + 大号粗体页名 + 可选黑框计数货号 + 右侧动作。
pub fn page_header(
    palette: &Palette,
    eyebrow: &str,
    title: SharedString,
    count: Option<usize>,
    meta: SharedString,
    actions: impl IntoElement,
) -> AnyElement {
    let date = today();
    div()
        .flex_shrink_0()
        .flex()
        .flex_col()
        .gap(px(4.))
        .pb(px(12.))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .text_size(theme::font(11.5))
                .line_height(relative(1.3))
                .text_color(palette.ink3)
                .child(
                    div()
                        .font_weight(FontWeight::BOLD)
                        .text_color(palette.ink2)
                        .child(date),
                )
                .child(div().child("·"))
                .child(eyebrow.to_owned())
                .child(div().child("·"))
                .child(meta),
        )
        .child(
            div()
                .flex()
                .items_end()
                .gap(px(12.))
                .child(
                    div()
                        .min_w(px(0.))
                        .flex_shrink_1()
                        .whitespace_nowrap()
                        .font_family(theme::display())
                        .text_size(theme::font(palette.typography.page_title_size))
                        .font_weight(palette.weight(palette.typography.page_title_weight))
                        .line_height(relative(1.12))
                        .text_color(palette.ink)
                        .child(title),
                )
                .when_some(count, |this, count| {
                    this.child(
                        div()
                            .mb(px(4.))
                            .child(sku_text(palette, format!("{count} 件"))),
                    )
                })
                .child(div().flex_1())
                .child(div().flex_shrink_0().pb(px(2.)).child(actions)),
        )
        .into_any_element()
}

/// 购物清单横线：按 56px 行距铺满整张纸的浅蓝横线（画在背景里，不是空行）。
pub fn ruled_lines(palette: &Palette) -> AnyElement {
    let rule = palette.ikea.map_or(palette.hairline, |skin| skin.rule);
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let width = f32::from(bounds.size.width);
            let height = f32::from(bounds.size.height);
            let left = f32::from(bounds.left());
            let top = f32::from(bounds.top());
            if width <= 1. || height <= 1. {
                return;
            }
            let mut path = PathBuilder::stroke(px(1.));
            let mut y = 56.;
            while y < height {
                path.move_to(point(px(left), px(top + y)));
                path.line_to(point(px(left + width), px(top + y)));
                y += 56.;
            }
            if let Ok(path) = path.build() {
                window.paint_path(path, rule);
            }
        },
    )
    .absolute()
    .inset_0()
    .into_any_element()
}

/// 纸卷尺刻度：顶部一排细黑刻度，每 7 格一根长刻度；底部印字不得盖住刻度。
pub fn tape_ticks(palette: &Palette, height: f32) -> AnyElement {
    let ink = palette.ikea.map_or(palette.ink, |skin| skin.ink);
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let width = f32::from(bounds.size.width);
            let left = f32::from(bounds.left());
            let top = f32::from(bounds.top());
            if width <= 1. {
                return;
            }
            let mut path = PathBuilder::stroke(px(1.));
            let step = 10.;
            let count = (width / step).floor() as i32;
            for index in 0..=count {
                let x = left + index as f32 * step;
                let tall = index % 7 == 0;
                let tick = if tall { height } else { height * 0.55 };
                path.move_to(point(px(x), px(top)));
                path.line_to(point(px(x), px(top + tick)));
            }
            if let Ok(path) = path.build() {
                window.paint_path(path, ink);
            }
        },
    )
    .w_full()
    .h(px(height))
    .into_any_element()
}

/// 小铅笔：浅木色三段六棱身 + 削尖木面 + 石墨尖，纯几何绘制，斜放在纸上。
pub fn pencil(palette: &Palette, width: f32, height: f32) -> AnyElement {
    let Some(ikea) = palette.ikea else {
        return div().into_any_element();
    };
    let wood = ikea.pencil_wood;
    let tip = ikea.pencil_tip;
    let lead = ikea.pencil_lead;
    let ink = ikea.ink;
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let w = f32::from(bounds.size.width);
            let h = f32::from(bounds.size.height);
            let left = f32::from(bounds.left());
            let top = f32::from(bounds.top());
            if w <= 4. || h <= 4. {
                return;
            }
            // 铅笔沿 -24° 斜放，尾端在左下，笔尖在右上。
            let angle: f32 = -0.42;
            let (sin, cos) = angle.sin_cos();
            let length = (w * 0.82).min(h * 2.6);
            let thickness = 11.;
            let cx = left + w * 0.5;
            let cy = top + h * 0.62;
            let at = |along: f32, across: f32| {
                point(
                    px(cx + cos * along - sin * across),
                    px(cy + sin * along + cos * across),
                )
            };
            let half = thickness / 2.;
            let tail = -length * 0.5;
            let shoulder = length * 0.22;
            let point_x = length * 0.5;
            // 三段六棱木身：上/中/下三条色带。
            let bands = [
                (-half, -half * 0.34, tip),
                (-half * 0.34, half * 0.34, wood),
                (half * 0.34, half, theme::mix(wood, ink, 0.16)),
            ];
            for (a, b, color) in bands {
                let mut path = PathBuilder::fill();
                path.move_to(at(tail, a));
                path.line_to(at(shoulder, a));
                path.line_to(at(shoulder, b));
                path.line_to(at(tail, b));
                path.close();
                if let Ok(path) = path.build() {
                    window.paint_path(path, color);
                }
            }
            // 削尖木面：从肩部收束到笔尖。
            let mut cone = PathBuilder::fill();
            cone.move_to(at(shoulder, -half));
            cone.line_to(at(point_x, 0.));
            cone.line_to(at(shoulder, half));
            cone.close();
            if let Ok(path) = cone.build() {
                window.paint_path(path, tip);
            }
            // 石墨尖。
            let lead_len = length * 0.055;
            let lead_w = half * 0.34;
            let mut graphite = PathBuilder::fill();
            graphite.move_to(at(point_x - lead_len, -lead_w));
            graphite.line_to(at(point_x, 0.));
            graphite.line_to(at(point_x - lead_len, lead_w));
            graphite.close();
            if let Ok(path) = graphite.build() {
                window.paint_path(path, lead);
            }
        },
    )
    .w(px(width))
    .h(px(height))
    .flex_shrink_0()
    .into_any_element()
}

/// 说明书式空态 / 加载态：1.5pt 黑框页 + 步骤号 + 细线图标 + 粗体标题 + 蓝胶囊动作。
pub fn state(
    palette: &Palette,
    leading: Option<IconName>,
    title: SharedString,
    hint: SharedString,
    action: Option<AnyElement>,
    loading: bool,
) -> AnyElement {
    let glyph: AnyElement = if loading {
        div()
            .size(px(34.))
            .flex()
            .items_center()
            .justify_center()
            .child(widgets::loading_spinner(
                "page-loading",
                26.,
                palette.ikea.map_or(palette.ink, |skin| skin.blue),
            ))
            .into_any_element()
    } else if let Some(icon) = leading {
        div()
            .size(px(54.))
            .flex()
            .items_center()
            .justify_center()
            .child(Icon::new(icon).size(px(34.)).text_color(palette.ink))
            .into_any_element()
    } else {
        div().into_any_element()
    };
    div()
        .size_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(12.))
        .child(frame(
            palette,
            div()
                .w(px(264.))
                .flex()
                .items_center()
                .justify_between()
                .px(px(18.))
                .py(px(14.))
                .child(
                    div()
                        .font_family(numeric())
                        .text_size(theme::font(44.))
                        .font_weight(FontWeight::BOLD)
                        .line_height(relative(0.9))
                        .text_color(palette.ink)
                        .child(if loading { "…" } else { "1" }),
                )
                .child(glyph),
        ))
        .child(
            div()
                .font_family(theme::display())
                .text_size(theme::font(palette.typography.empty_title_size))
                .font_weight(palette.weight(palette.typography.empty_title_weight))
                .line_height(relative(1.2))
                .text_color(palette.ink)
                .child(title),
        )
        .child(
            div()
                .max_w(px(380.))
                .text_center()
                .text_size(theme::font(13.))
                .line_height(relative(1.55))
                .text_color(palette.ink2)
                .child(hint),
        )
        .when_some(action, |this, action| {
            this.child(div().mt(px(4.)).child(action))
        })
        .into_any_element()
}
