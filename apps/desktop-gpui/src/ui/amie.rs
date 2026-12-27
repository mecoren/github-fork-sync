//! Amie-inspired 皮肤的纯日历 / 几何函数与原生视觉基元。
//!
//! 只借鉴色彩、字体、圆角与排版语言，不使用 Amie 的商标、Logo 或业务素材。
//! 色彩预算：粉彩只长在事件块、贴纸与色环头像上；chrome 保持纸白 / 白 / 墨 / 灰；
//! 珊瑚只给今天圆点、「现在」线与极小点缀。

use gpui_kit::assets::IconName;
use gpui_kit::base::Button;
use gpui_kit::component::Icon;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use time::{Date, Duration, OffsetDateTime, Weekday};

use crate::theme::{self, Palette};

pub const GUTTER_WIDTH: f32 = 44.;
pub const OVERFLOW_SLOT: f32 = 16.;
pub const EVENT_BASE_HEIGHT: f32 = 44.;
pub const EVENT_LOG_FACTOR: f32 = 18.;
pub const EDGE_BAR_WIDTH: f32 = 3.;
pub const HOLE_RADIUS: f32 = 4.5;
pub const PAPER_TOP_WHITE: f32 = 10.;
pub const PAPER_CORAL_HEIGHT: f32 = 32.;
pub const CARD_RADIUS: f32 = 16.;
pub const EVENT_RADIUS: f32 = 10.;

// ---------------------------------------------------------------------------
// 纯函数：可独立单测的时长公式、分档、真实日历序列与几何约束
// ---------------------------------------------------------------------------

/// 事件块时长公式：`44 + 18·log10(倍数)`；0 与 1 都收敛到基准 44pt。
pub fn event_height_log(multiplier: u32) -> f32 {
    EVENT_BASE_HEIGHT + EVENT_LOG_FACTOR * (multiplier.max(1) as f32).log10()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlockTier {
    TwoLine,
    ThreeLine,
}

/// 规范分档：<72 两行，≥72 三行。
pub fn block_tier(height: f32) -> BlockTier {
    if height < 72. {
        BlockTier::TwoLine
    } else {
        BlockTier::ThreeLine
    }
}

pub const WEEKDAY_LABELS: [&str; 7] = ["一", "二", "三", "四", "五", "六", "日"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WeekDay {
    pub label: &'static str,
    pub day: u8,
    pub month: u8,
    pub is_today: bool,
    pub is_weekend: bool,
}

/// 周一 … 周日的真实本周序列，今天与周末分别标记（不硬编码日期）。
pub fn week_strip_days(today: Date) -> [WeekDay; 7] {
    let monday_offset = today.weekday().number_from_monday() as i64 - 1;
    let monday = today - Duration::days(monday_offset);
    std::array::from_fn(|i| {
        let date = monday + Duration::days(i as i64);
        let weekday = date.weekday();
        WeekDay {
            label: WEEKDAY_LABELS[i],
            day: date.day(),
            month: u8::from(date.month()),
            is_today: date == today,
            is_weekend: matches!(weekday, Weekday::Saturday | Weekday::Sunday),
        }
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MiniDay {
    pub day: u8,
    pub is_today: bool,
}

/// 14 天真实连续日期序列，以今天结尾（含今天共 14 天）。
pub fn mini_calendar_days(today: Date) -> [MiniDay; 14] {
    std::array::from_fn(|i| {
        let date = today - Duration::days(13 - i as i64);
        MiniDay {
            day: date.day(),
            is_today: i == 13,
        }
    })
}

/// 装订孔圆心位置：位于珊瑚条上方 10pt 白边内，左右对称。
pub fn binding_holes(card_width: f32) -> [(f32, f32); 2] {
    [(card_width * 0.28, 5.0), (card_width * 0.72, 5.0)]
}

/// 色深浅等级（0..=4）由真实指标分桶得到，不为 14 天编造逐日假历史。
pub fn intensity_level(value: u32) -> u8 {
    match value {
        0 => 0,
        1..=9 => 1,
        10..=49 => 2,
        50..=199 => 3,
        _ => 4,
    }
}

pub fn pastel_slot(index: usize) -> usize {
    index % 6
}

pub fn today_local() -> Date {
    OffsetDateTime::now_local()
        .unwrap_or_else(|_| OffsetDateTime::now_utc())
        .date()
}

pub fn weekday_cn(date: Date) -> &'static str {
    match date.weekday() {
        Weekday::Monday => "星期一",
        Weekday::Tuesday => "星期二",
        Weekday::Wednesday => "星期三",
        Weekday::Thursday => "星期四",
        Weekday::Friday => "星期五",
        Weekday::Saturday => "星期六",
        Weekday::Sunday => "星期日",
    }
}

pub fn month_text(date: Date) -> String {
    format!("{} 月", u8::from(date.month()))
}

pub fn today_eyebrow() -> String {
    let today = today_local();
    format!(
        "{}月{}日 · {}",
        u8::from(today.month()),
        today.day(),
        weekday_cn(today)
    )
}

// ---------------------------------------------------------------------------
// 视觉基元
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug)]
pub struct Pastel {
    pub fill: Hsla,
    pub ink: Hsla,
    pub edge: Hsla,
    /// 同色 68% 墨：副标题与贴底数据行。
    pub soft_ink: Hsla,
    /// 图标块底：fill 上叠少量 edge 的不透明同色混合，不串色。
    pub tile_bg: Hsla,
    /// 悬停底色：fill 上略加深同一色相（亮暗两色阶都向 edge 混合）。
    pub hover_fill: Hsla,
}

/// 按榜单顺序循环取事件粉彩三件套（樱、橘、柠、薄荷、天、丁香）。
pub fn pastel(palette: &Palette, index: usize) -> Pastel {
    let slot = pastel_slot(index);
    let Some(skin) = palette.amie else {
        return Pastel {
            fill: palette.surface2,
            ink: palette.ink,
            edge: palette.ink2,
            soft_ink: palette.ink2,
            tile_bg: palette.surface1,
            hover_fill: palette.surface2,
        };
    };
    let (fill, ink, edge) = (skin.fill[slot], skin.ink_on_fill[slot], skin.edge[slot]);
    Pastel {
        fill,
        ink,
        edge,
        soft_ink: ink.opacity(0.68),
        tile_bg: theme::blend_over(fill, edge.opacity(0.22)),
        hover_fill: theme::blend_over(fill, edge.opacity(0.10)),
    }
}

/// GPUI 无 letter-spacing：用 U+200A hair space 模拟 +0.6 字距（比全空格克制得多）。
pub fn tracked(text: &str) -> SharedString {
    let mut out = String::with_capacity(text.len() * 2);
    let mut prev_char = false;
    for ch in text.chars() {
        if ch == ' ' {
            out.push(' ');
            prev_char = false;
            continue;
        }
        if prev_char {
            out.push('\u{200A}');
        }
        out.push(ch);
        prev_char = true;
    }
    out.into()
}

pub fn tabular(div: Div) -> Div {
    div.font_features(theme::tabular())
        .font_family(theme::sans())
}

pub fn card_shadow(palette: &Palette) -> Vec<BoxShadow> {
    palette
        .amie
        .map_or_else(Vec::new, |skin| skin.card_shadow())
}

pub fn lift_shadow(palette: &Palette) -> Vec<BoxShadow> {
    palette
        .amie
        .map_or_else(Vec::new, |skin| skin.lift_shadow())
}

/// 浮起白纸卡：surface 底 + 1px `#EDEBE6` 发丝线 + 16 圆角 + `6% y4 r16` + `4% y1 r2`。
pub fn paper_card<D: Styled>(palette: &Palette, div: D) -> D {
    let hairline = palette.amie.map_or(palette.hairline, |skin| skin.hairline);
    div.rounded(px(CARD_RADIUS))
        .border_1()
        .border_color(hairline)
        .bg(palette.surface1)
        .shadow(card_shadow(palette))
}

/// 11 semibold 大写眉标：字距 +0.6（hair space），muted 灰。
pub fn eyebrow(palette: &Palette, text: impl AsRef<str>) -> Div {
    div()
        .whitespace_nowrap()
        .font_family(theme::sans())
        .text_size(theme::font(11.))
        .font_weight(FontWeight::SEMIBOLD)
        .line_height(relative(1.25))
        .text_color(palette.ink2)
        .child(tracked(text.as_ref()))
}

/// 胶囊按钮：主 = 墨实心白字（一屏最多一团墨），次 = 白底发丝线胶囊，选中 = 浅纸灰胶囊，
/// 幽灵 = 纯文字，危险 = 樱粉三件套胶囊（浅樱底 + 樱深墨字 + 40% 饱和竖边描边，不用大红色块）。禁用 40%。
pub fn button(
    id: impl Into<ElementId>,
    palette: &Palette,
    tone: crate::ui::widgets::Tone,
) -> Button {
    use crate::ui::widgets::Tone;
    let palette = *palette;
    let clear = palette.canvas.opacity(0.);
    let danger_pastel = palette
        .amie
        .map(|s| (s.fill[0], s.ink_on_fill[0], s.edge[0]));
    let (bg, border, fg) = match tone {
        Tone::Primary => (palette.action, clear, palette.on_action),
        Tone::Secondary => (palette.surface1, palette.hairline, palette.ink),
        Tone::Select => (palette.surface2, palette.hairline, palette.ink),
        Tone::Ghost => (clear, clear, palette.ink2),
        Tone::Danger => match danger_pastel {
            Some((fill, ink, edge)) => (fill, edge.opacity(0.42), ink),
            None => (palette.surface2, palette.hairline, palette.urgent),
        },
    };
    let face = Button::new(id)
        .relative()
        .h(px(34.))
        .px(px(match tone {
            Tone::Ghost => 10.,
            Tone::Secondary | Tone::Primary => 15.,
            _ => 13.,
        }))
        .flex_shrink_0()
        .gap(px(6.))
        .justify_center()
        .rounded(px(999.))
        .border_1()
        .border_color(border)
        .bg(bg)
        .text_color(fg)
        .text_size(theme::font(12.5))
        .font_weight(if matches!(tone, Tone::Primary) {
            FontWeight::SEMIBOLD
        } else {
            FontWeight::MEDIUM
        })
        .whitespace_nowrap()
        .styles(|styles| styles.disabled(|style| style.opacity(0.4)));
    face.hover(move |style| match tone {
        Tone::Primary => style.bg(palette.action_hover),
        Tone::Secondary => style
            .bg(palette.amie.map_or(palette.hover, |s| s.icon_bg))
            .border_color(palette.hairline),
        Tone::Select => style.bg(palette.hover),
        Tone::Ghost => style.bg(palette.hover).text_color(palette.ink),
        Tone::Danger => {
            if let Some(skin) = palette.amie {
                let hover_bg = theme::blend_over(skin.fill[0], skin.edge[0].opacity(0.16));
                style.bg(hover_bg)
            } else {
                style.bg(palette.hover)
            }
        }
    })
    .active(move |style| match tone {
        Tone::Primary => style.bg(palette.action_active),
        Tone::Ghost => style.bg(palette.press),
        _ => style.bg(palette.press.opacity(0.65)),
    })
}

/// 输入面：白底 999 胶囊 + 1px `#EDEBE6` 发丝线，聚焦转墨描边，无彩色光晕。
pub fn input_face(
    id: impl Into<ElementId>,
    palette: &Palette,
    focused: bool,
    placeholder: Option<(&str, Pixels, Pixels)>,
    input: impl IntoElement,
) -> Stateful<Div> {
    let border = if focused {
        palette.components.input_focus_border
    } else {
        palette.components.input_border
    };
    let face = div()
        .relative()
        .size_full()
        .flex()
        .items_center()
        .rounded(px(999.))
        .border_1()
        .border_color(border)
        .bg(palette.components.input_bg)
        .text_color(palette.ink)
        .when(!focused, |this| {
            this.hover(move |style| style.border_color(palette.hairline_strong))
        })
        .when_some(placeholder, |this, (text, left, right)| {
            this.child(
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
                    .text_color(palette.ink3)
                    .child(text.to_owned()),
            )
        })
        .child(input);
    div().id(id).relative().h(px(34.)).child(face)
}

/// 键帽外壳：白底、1px 发丝线、底部 1.5pt 深一档阴影边、圆角 6。
pub fn keycap(palette: &Palette, label: impl Into<SharedString>) -> Div {
    let shadow = palette.amie.map_or_else(Vec::new, |s| s.key_edge_shadow());
    tabular(
        div()
            .h(px(20.))
            .px(px(6.))
            .min_w(px(20.))
            .flex()
            .items_center()
            .justify_center()
            .flex_shrink_0()
            .rounded(px(6.))
            .border_1()
            .border_color(palette.amie.map_or(palette.hairline, |s| s.hairline))
            .bg(palette.surface1)
            .shadow(shadow)
            .text_size(theme::font(10.5))
            .font_weight(FontWeight::MEDIUM)
            .line_height(relative(1.))
            .text_color(palette.ink)
            .child(label.into()),
    )
}

/// 自绘回车键帽：用 SVG path 画 ↵ 形箭头，严禁 `↩` 字符（会被渲染成系统 emoji）。
pub fn return_keycap(palette: &Palette) -> Div {
    const RETURN_SVG: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="14" height="14" viewBox="0 0 16 16"><path d="M12.5 3.5 V7.2 C12.5 8.1 11.8 8.8 10.9 8.8 H3.2 M6.3 5.8 L3.2 8.8 L6.3 11.8" fill="none" stroke="black" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/></svg>"#;
    let shadow = palette.amie.map_or_else(Vec::new, |s| s.key_edge_shadow());
    div()
        .w(px(24.))
        .h(px(21.))
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .rounded(px(6.))
        .border_1()
        .border_color(palette.amie.map_or(palette.hairline, |s| s.hairline))
        .bg(palette.surface1)
        .shadow(shadow)
        .child(
            gpui_kit::gpui::svg()
                .data(RETURN_SVG.as_bytes())
                .size(px(13.))
                .text_color(palette.ink2),
        )
}

/// 标题栏通用「日历纸」小标记：白纸卡 + 顶部白边两孔 + 珊瑚顶条 + 一颗墨点，纯几何非任何商标。
pub fn calendar_mark(palette: &Palette, size: f32) -> Div {
    let coral = palette.amie.map_or(palette.accent, |s| s.coral);
    div()
        .w(px(size))
        .h(px(size))
        .flex_shrink_0()
        .flex()
        .flex_col()
        .overflow_hidden()
        .rounded(px(6.))
        .border_1()
        .border_color(palette.hairline_strong)
        .bg(palette.surface1)
        .child(
            div()
                .w_full()
                .h(px(size * 0.3))
                .px(px(3.))
                .flex()
                .items_center()
                .justify_between()
                .child(div().size(px(2.)).rounded_full().bg(palette.ink3))
                .child(div().size(px(2.)).rounded_full().bg(palette.ink3)),
        )
        .child(div().w_full().h(px(size * 0.22)).bg(coral))
        .child(
            div()
                .flex_1()
                .w_full()
                .flex()
                .items_center()
                .justify_center()
                .child(
                    div()
                        .w(px(size * 0.3))
                        .h(px(2.5))
                        .rounded_full()
                        .bg(palette.ink),
                ),
        )
}

/// 层叠单色内联 SVG（usvg/resvg 光栅化为 alpha 遮罩后统一染色）：所有层使用同一外框尺寸，
/// 内部 `<g transform="rotate(...)">` 用相同旋转圆心即可严格对齐且每层各自保色。
pub fn svg_layer(w: f32, h: f32, inner: &str, color: Hsla) -> AnyElement {
    let markup = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}">{inner}</svg>"#
    );
    div()
        .absolute()
        .inset_0()
        .child(
            gpui_kit::gpui::svg()
                .data(markup.as_bytes())
                .size_full()
                .text_color(color),
        )
        .into_any_element()
}

/// 日历本底色环头像：纸白圆 + 墨色字 + 外圈 6 段粉彩饱和边色弧（彩色只占一圈细线）。
pub fn color_ring_avatar(palette: &Palette, label: &str, size: f32) -> AnyElement {
    let edges: [Hsla; 6] = palette.amie.map_or([palette.ink2; 6], |s| s.edge);
    let hairline = palette.amie.map_or(palette.hairline, |s| s.hairline);
    let card = palette.surface1;
    let radius = size * 0.5 - 3.;
    let ring = canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let ox = f32::from(bounds.left());
            let oy = f32::from(bounds.top());
            let cx = ox + size * 0.5;
            let cy = oy + size * 0.5;
            for (index, color) in edges.iter().enumerate() {
                // 每段 60°，段间留 8° 缺口让 6 段弧分明。
                let start_deg = -90. + index as f32 * 60. + 4.;
                let end_deg = -90. + (index as f32 + 1.) * 60. - 4.;
                let mut builder = PathBuilder::stroke(px(3.2));
                for step in 0..=10 {
                    let t = step as f32 / 10.;
                    let deg = start_deg + (end_deg - start_deg) * t;
                    let rad = deg.to_radians();
                    builder.line_or_move(
                        step == 0,
                        point(px(cx + radius * rad.cos()), px(cy + radius * rad.sin())),
                    );
                }
                if let Ok(path) = builder.build() {
                    window.paint_path(path, *color);
                }
            }
        },
    )
    .absolute()
    .inset_0();

    div()
        .relative()
        .size(px(size))
        .flex_shrink_0()
        .child(ring)
        .child(
            div()
                .absolute()
                .left(px(6.))
                .top(px(6.))
                .size(px(size - 12.))
                .rounded_full()
                .border_1()
                .border_color(hairline)
                .bg(card)
                .flex()
                .items_center()
                .justify_center()
                .text_size(theme::font(size * 0.36))
                .font_weight(FontWeight::BOLD)
                .text_color(palette.ink)
                .child(label.to_owned()),
        )
        .into_any_element()
}

/// 迷你月历 / 14 天日期锚点：真实连续日期，格子写日期数字，色深浅只由当前真实指标分桶，
/// 今天珊瑚描边并在格内写今日真实数值；外框用单色中性色阶，不把粉彩铺到事件块之外。
pub fn mini_calendar_strip(palette: &Palette, metric: u32) -> AnyElement {
    let today = today_local();
    let days = mini_calendar_days(today);
    let level = intensity_level(metric);
    let ink = palette.ink;
    let alpha = 0.04 + level as f32 * 0.035;
    let cell_bg = theme::blend_over(palette.surface1, ink.opacity(alpha));
    let coral = palette.amie.map_or(palette.accent, |s| s.coral);
    let coral_ink = palette.amie.map_or(palette.accent_ink, |s| s.coral_ink);

    div()
        .flex()
        .items_center()
        .gap(px(3.))
        .children(days.into_iter().map(|d| {
            let label = if d.is_today {
                metric.to_string()
            } else {
                d.day.to_string()
            };
            let mut cell = tabular(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .h(px(30.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(6.))
                    .text_size(theme::font(if d.is_today { 9.5 } else { 10.5 }))
                    .line_height(relative(1.)),
            )
            .bg(cell_bg)
            .text_color(if d.is_today { coral_ink } else { ink })
            .font_weight(if d.is_today {
                FontWeight::BOLD
            } else {
                FontWeight::MEDIUM
            })
            .child(label);
            if d.is_today {
                cell = cell.border(px(1.5)).border_color(coral);
            } else {
                cell = cell.border_1().border_color(palette.hairline.opacity(0.6));
            }
            cell
        }))
        .into_any_element()
}

/// 事件详情行：左槽 44pt 放 15pt 灰色图标，只写值（不写重复字段名），值后可跟灰色小注释。
pub fn detail_value_row(
    palette: &Palette,
    icon: IconName,
    value: String,
    note: Option<String>,
) -> Div {
    div()
        .min_h(px(32.))
        .py(px(4.))
        .flex()
        .items_center()
        .gap(px(8.))
        .child(
            div()
                .w(px(36.))
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .child(Icon::new(icon).size(px(15.)).text_color(palette.ink2)),
        )
        .child(
            div()
                .min_w(px(0.))
                .flex_1()
                .flex()
                .items_baseline()
                .gap(px(6.))
                .flex_wrap()
                .child(
                    div()
                        .min_w(px(0.))
                        .text_size(theme::font(13.))
                        .font_weight(FontWeight::MEDIUM)
                        .line_height(relative(1.4))
                        .text_color(palette.ink)
                        .child(value),
                )
                .when_some(note, |this, note| {
                    this.child(
                        div()
                            .min_w(px(0.))
                            .text_size(theme::font(11.5))
                            .line_height(relative(1.3))
                            .text_color(palette.ink2)
                            .child(note),
                    )
                }),
        )
}

/// Agenda 页头：11 Semibold 眉标 + 30 Bold 页名 + 15 Regular 灰副标题 + 右侧动作。
pub fn page_header(
    palette: &Palette,
    eyebrow_text: &str,
    title: impl Into<SharedString>,
    count: Option<usize>,
    meta: impl Into<SharedString>,
    actions: impl IntoElement,
) -> AnyElement {
    let title: SharedString = title.into();
    let meta: SharedString = meta.into();
    div()
        .flex_shrink_0()
        .flex()
        .items_end()
        .gap(px(16.))
        .pb(px(10.))
        .child(
            div()
                .min_w_0()
                .flex_1()
                .flex()
                .flex_col()
                .gap(px(4.))
                .child(eyebrow(palette, eyebrow_text))
                .child(
                    div()
                        .min_w_0()
                        .flex()
                        .items_baseline()
                        .gap(px(10.))
                        .child(
                            div()
                                .flex_shrink_0()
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
                                tabular(
                                    div()
                                        .text_size(theme::font(15.))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .line_height(relative(1.))
                                        .text_color(palette.ink2),
                                )
                                .child(count.to_string()),
                            )
                        }),
                )
                .child(
                    div()
                        .min_w_0()
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .text_size(theme::font(13.5))
                        .line_height(relative(1.3))
                        .text_color(palette.ink2)
                        .child(meta),
                ),
        )
        .child(div().flex_shrink_0().child(actions))
        .into_any_element()
}

/// 单色空态 / 加载态：暖灰圆角图标块 + 17 Semibold 墨标题 + muted 说明，不铺粉彩、不加多余珊瑚。
pub fn state_view(
    palette: &Palette,
    icon: Option<IconName>,
    title: SharedString,
    hint: SharedString,
    action: Option<AnyElement>,
    loading: bool,
) -> AnyElement {
    let icon_bg = palette.amie.map_or(palette.surface2, |s| s.icon_bg);
    let leading = if loading {
        div()
            .size(px(56.))
            .flex()
            .items_center()
            .justify_center()
            .rounded_full()
            .bg(icon_bg)
            .child(crate::ui::widgets::loading_spinner(
                "amie-loading",
                24.,
                palette.ink2,
            ))
            .into_any_element()
    } else {
        div()
            .size(px(56.))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(16.))
            .bg(icon_bg)
            .child(
                Icon::new(icon.unwrap_or(IconName::Inbox))
                    .size(px(24.))
                    .text_color(palette.ink2),
            )
            .into_any_element()
    };
    div()
        .size_full()
        .min_h(px(180.))
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(8.))
        .px(px(24.))
        .child(leading)
        .child(
            div()
                .pt(px(4.))
                .text_size(theme::font(17.))
                .font_weight(FontWeight::SEMIBOLD)
                .line_height(relative(1.3))
                .text_color(palette.ink)
                .child(title),
        )
        .child(
            div()
                .max_w(px(340.))
                .text_center()
                .text_size(theme::font(13.))
                .line_height(relative(1.5))
                .text_color(palette.ink2)
                .child(hint),
        )
        .when_some(action, |this, action| {
            this.child(div().pt(px(8.)).child(action))
        })
        .into_any_element()
}

// ---------------------------------------------------------------------------
// 撕页日历纸（全 App 唯一一次的玩具，仅令牌页调用）
// ---------------------------------------------------------------------------

/// 局部坐标圆角矩形（中心在原点），供 `PathBuilder::rotate` + `translate` 旋转摆放。
fn rounded_rect_local(w: f32, h: f32, r: f32) -> PathBuilder {
    let hw = w * 0.5;
    let hh = h * 0.5;
    let r = r.min(hw.min(hh));
    let k = 0.552_284_8 * r;
    let p = |x: f32, y: f32| point(px(x), px(y));
    let mut b = PathBuilder::fill();
    b.move_to(p(-hw + r, -hh));
    b.line_to(p(hw - r, -hh));
    b.cubic_bezier_to(p(hw, -hh + r), p(hw - r + k, -hh), p(hw, -hh + r - k));
    b.line_to(p(hw, hh - r));
    b.cubic_bezier_to(p(hw - r, hh), p(hw, hh - r + k), p(hw - r + k, hh));
    b.line_to(p(-hw + r, hh));
    b.cubic_bezier_to(p(-hw, hh - r), p(-hw + r - k, hh), p(-hw, hh - r + k));
    b.line_to(p(-hw, -hh + r));
    b.cubic_bezier_to(p(-hw + r, -hh), p(-hw, -hh + r - k), p(-hw + r - k, -hh));
    b.close();
    b
}

/// 撕页日历纸：168×150 白纸（顶部 10pt 白边内装订孔，绝不压字；32pt 珊瑚条 `M 月 · 星期X`；
/// 64pt 粗体日号；下方真实令牌计数灰字），整体 -4°；纸角贴 6 枚粉彩小贴纸（白边 3pt、各自小角度、柔影）。
pub fn tear_off_calendar(palette: &Palette, token_count: usize) -> AnyElement {
    let today = today_local();
    let coral = palette.amie.map_or(palette.accent, |s| s.coral);
    // 物理撕页纸材质：与 Playdate 反射屏 / IKEA 黄价签同理，暗色下仍是一张白纸 + 墨字。
    let paper = gpui_kit::gpui::white();
    let hole_bg = palette.surface1;
    let ink: Hsla = gpui_kit::gpui::rgb(0x1e1d1b).into();
    let muted: Hsla = gpui_kit::gpui::rgb(0x8f8c86).into();
    let fills: [Hsla; 6] = palette.amie.map_or([palette.surface2; 6], |s| s.fill);
    let inks: [Hsla; 6] = palette.amie.map_or([palette.ink; 6], |s| s.ink_on_fill);

    // 画布逻辑尺寸 224×196：纸 168×150 居中于 (112, 98)，四周留出 -4° 旋转与贴纸余量。
    let cw = 224.;
    let ch = 196.;
    let cx = 112.;
    let cy = 98.;

    // 外层圆角投影底（柔影与 -4° 近似对称，视觉与真实旋转阴影一致）。
    let shadow_base = div()
        .absolute()
        .left(px(cx - 80.))
        .top(px(cy - 69.))
        .w(px(160.))
        .h(px(138.))
        .rounded(px(10.))
        .shadow(palette.amie.map_or_else(Vec::new, |s| {
            vec![
                BoxShadow::new(px(0.), px(12.), s.lift_shadow_color.opacity(0.55))
                    .blur_radius(px(22.)),
                BoxShadow::new(px(0.), px(3.), s.card_shadow_color).blur_radius(px(8.)),
            ]
        }))
        .bg(paper);

    // 主纸与贴纸矢量层：canvas 直接多色绘制，所有形状共享 -4° 纸张变换。
    let paper_shapes = canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let ox = f32::from(bounds.left());
            let oy = f32::from(bounds.top());
            // 1. 白纸主体（-4°）：168×150，局部 y=-75 是纸顶边。
            paint_rotated(
                window,
                (ox, oy),
                rounded_rect_local(168., 150., 10.),
                -4.,
                cx,
                cy,
                paper,
            );

            // 2. 珊瑚条：纸顶留 10pt 白边（局部 y=-75..-65，恰为 10pt 圆角收直位置），
            //    珊瑚条 y=-65..-33（高 32pt），左右与纸直边齐平不越界。
            paint_rotated(
                window,
                (ox, oy),
                rounded_rect_local(168., 32., 0.5),
                -4.,
                cx,
                cy - 49.,
                coral,
            );

            // 3. 装订孔：放在珊瑚条上方的白边里（孔心 y=5、r=4.5 → 底 9.5 < 10），颜色用纸底原色。
            for (hx, hy) in binding_holes(168.) {
                // 局部坐标以纸中心为原点：x' = hx - 84，y' = hy - 75（孔心距纸顶 5pt，位于白边内）。
                let lx = hx - 84.;
                let ly = hy - 75.;
                // 将局部偏移旋转 -4° 后平移到纸心：
                let rad = -4_f32.to_radians();
                let rx = lx * rad.cos() - ly * rad.sin();
                let ry = lx * rad.sin() + ly * rad.cos();
                let hole_x = cx + rx;
                let hole_y = cy + ry;
                let mut hole = PathBuilder::fill();
                let steps = 24;
                for step in 0..steps {
                    let a = step as f32 / steps as f32 * std::f32::consts::TAU;
                    let px_ = ox + hole_x + HOLE_RADIUS * a.cos();
                    let py_ = oy + hole_y + HOLE_RADIUS * a.sin();
                    if step == 0 {
                        hole.move_to(point(px(px_), px(py_)));
                    } else {
                        hole.line_to(point(px(px_), px(py_)));
                    }
                }
                hole.close();
                if let Ok(path) = hole.build() {
                    window.paint_path(path, hole_bg);
                }
            }

            // 4. 纸角 6 枚粉彩贴纸：白底圆角外框（白边 3pt）+ 粉彩内块 + 深墨小符号。
            //    贴纸中心围绕纸右下角与右缘排布（局部偏移相对纸心）。
            let sticker_offsets: [(f32, f32, f32); 6] = [
                (54., 52., -12.),
                (68., 26., 9.),
                (58., -2., -7.),
                (36., 62., 14.),
                (12., 64., -9.),
                (72., -28., 6.),
            ];
            let shadow_tint = gpui_kit::gpui::black().opacity(0.13);
            let paper_rad = -4_f32.to_radians();
            for (i, (lx, ly, own_angle)) in sticker_offsets.into_iter().enumerate() {
                let gx = lx * paper_rad.cos() - ly * paper_rad.sin();
                let gy = lx * paper_rad.sin() + ly * paper_rad.cos();
                let scx = cx + gx;
                let scy = cy + gy;
                let total_deg = -4. + own_angle;
                // 贴纸轻投影（在贴纸下层垫一个偏移 2pt 的淡黑块）。
                paint_rotated(
                    window,
                    (ox, oy),
                    rounded_rect_local(28., 28., 8.),
                    total_deg,
                    scx + 1.,
                    scy + 2.5,
                    shadow_tint,
                );
                paint_rotated(
                    window,
                    (ox, oy),
                    rounded_rect_local(28., 28., 8.),
                    total_deg,
                    scx,
                    scy,
                    gpui_kit::gpui::white(),
                );
                paint_rotated(
                    window,
                    (ox, oy),
                    rounded_rect_local(22., 22., 5.5),
                    total_deg,
                    scx,
                    scy,
                    fills[i],
                );
                // 贴纸内小符号：交替用横杠与斜杠几何图形（深墨 ink_on_fill，无图标素材）。
                paint_rotated(
                    window,
                    (ox, oy),
                    rounded_rect_local(9., 3.2, 1.6),
                    total_deg + if i % 2 == 0 { 0. } else { -45. },
                    scx,
                    scy,
                    inks[i],
                );
            }
        },
    )
    .absolute()
    .inset_0();

    // 文字层：与 canvas 使用同一外框 (224×196) 与同一旋转圆心 (112, 98)，-4° 同步旋转。
    let coral_label = format!("{} · {}", month_text(today), weekday_cn(today));
    let day_number = today.day().to_string();
    let white_text = format!(
        r#"<g transform="rotate(-4 {cx} {cy})"><text x="{cx}" y="{y}" text-anchor="middle" font-family="Segoe UI Variable Text, Microsoft YaHei UI, sans-serif" font-size="13" font-weight="600" fill="black">{coral_label}</text></g>"#,
        y = cy - 44.,
    );
    let day_text = format!(
        r#"<g transform="rotate(-4 {cx} {cy})"><text x="{cx}" y="{y}" text-anchor="middle" font-family="Segoe UI Variable Display, Segoe UI, sans-serif" font-size="62" font-weight="700" fill="black">{day_number}</text></g>"#,
        y = cy + 26.,
    );
    let caption = format!(
        r#"<g transform="rotate(-4 {cx} {cy})"><text x="{cx}" y="{y}" text-anchor="middle" font-family="Segoe UI Variable Text, Microsoft YaHei UI, sans-serif" font-size="12" font-weight="500" fill="black">共 {token_count} 枚令牌</text></g>"#,
        y = cy + 53.,
    );

    div()
        .relative()
        .w(px(cw))
        .h(px(ch))
        .flex_shrink_0()
        .child(shadow_base)
        .child(paper_shapes)
        .child(svg_layer(cw, ch, &white_text, gpui_kit::gpui::white()))
        .child(svg_layer(cw, ch, &day_text, ink))
        .child(svg_layer(cw, ch, &caption, muted))
        .into_any_element()
}

fn paint_rotated(
    window: &mut Window,
    origin: (f32, f32),
    mut b: PathBuilder,
    deg: f32,
    x: f32,
    y: f32,
    color: Hsla,
) {
    b.rotate(deg);
    b.translate(point(px(origin.0 + x), px(origin.1 + y)));
    if let Ok(path) = b.build() {
        window.paint_path(path, color);
    }
}

/// `PathBuilder` 小扩展：首点 `move_to`、后续 `line_to`。
trait PolylineBuilder {
    fn line_or_move(&mut self, first: bool, p: Point<Pixels>);
}

impl PolylineBuilder for PathBuilder {
    fn line_or_move(&mut self, first: bool, p: Point<Pixels>) {
        if first {
            self.move_to(p);
        } else {
            self.line_to(p);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{
        BlockTier, EVENT_BASE_HEIGHT, EVENT_LOG_FACTOR, HOLE_RADIUS, PAPER_TOP_WHITE,
        binding_holes, block_tier, event_height_log, intensity_level, mini_calendar_days,
        month_text, pastel_slot, tracked, week_strip_days, weekday_cn,
    };
    use time::{Date, Month};

    fn date(y: i32, m: Month, d: u8) -> Date {
        Date::from_calendar_date(y, m, d).unwrap()
    }

    #[test]
    fn event_height_follows_logarithmic_duration_formula() {
        assert!((event_height_log(1) - 44.).abs() < 0.01);
        // 规范示例：×5.5≈57、×489≈92。
        assert!((event_height_log(5) - 56.59).abs() < 0.05);
        let h55 = EVENT_BASE_HEIGHT + EVENT_LOG_FACTOR * 5.5_f32.log10();
        assert!((h55 - 57.3).abs() < 0.1);
        let h489 = event_height_log(489);
        assert!((h489 - 92.408).abs() < 0.01);
        assert_eq!(h55.round() as u32, 57);
        assert_eq!(h489.round() as u32, 92);
        assert_eq!(event_height_log(0), event_height_log(1));
        assert!(event_height_log(1000) > event_height_log(100));
    }

    #[test]
    fn block_tier_splits_at_72_points() {
        assert_eq!(block_tier(57.3), BlockTier::TwoLine);
        assert_eq!(block_tier(58.), BlockTier::TwoLine);
        assert_eq!(block_tier(71.99), BlockTier::TwoLine);
        assert_eq!(block_tier(72.), BlockTier::ThreeLine);
        assert_eq!(block_tier(92.3), BlockTier::ThreeLine);
    }

    #[test]
    fn week_strip_starts_monday_ends_sunday_and_marks_today_and_weekend() {
        // 规范日历事实：2026-11-25 是星期三，所在周 23–29。
        let days = week_strip_days(date(2026, Month::November, 25));
        assert_eq!(days.map(|d| d.day), [23, 24, 25, 26, 27, 28, 29]);
        assert_eq!(
            days.map(|d| d.label),
            ["一", "二", "三", "四", "五", "六", "日"]
        );
        let today_flags: Vec<bool> = days.iter().map(|d| d.is_today).collect();
        assert_eq!(
            today_flags,
            vec![false, false, true, false, false, false, false]
        );
        assert!(!days[4].is_weekend);
        assert!(days[5].is_weekend && days[6].is_weekend);

        // 周日作为今天时排在一周最后一位（2026-12-27 是周日）。
        let sunday = week_strip_days(date(2026, Month::December, 27));
        assert_eq!(sunday.map(|d| d.day), [21, 22, 23, 24, 25, 26, 27]);
        assert!(sunday[6].is_today && sunday[6].is_weekend);
        assert!(sunday[5].is_weekend && !sunday[5].is_today);
    }

    #[test]
    fn mini_calendar_is_14_real_days_ending_today() {
        // 规范事实：14 天序列以 11-25（周三）结尾，即 11-12（周四）起。
        let days = mini_calendar_days(date(2026, Month::November, 25));
        assert_eq!(days[0].day, 12);
        assert_eq!(days[13].day, 25);
        assert!(!days[0].is_today);
        assert!(days[13].is_today);
        assert_eq!(days.iter().filter(|d| d.is_today).count(), 1);

        // 跨月连续日期：3 月 3 日起始为 2 月 18 日（2026 非闰年）。
        let cross = mini_calendar_days(date(2026, Month::March, 3));
        assert_eq!(cross[0].day, 18);
        assert_eq!(cross[10].day, 28);
        assert_eq!(cross[11].day, 1);
        assert_eq!(cross[12].day, 2);
        assert_eq!(cross[13].day, 3);
    }

    #[test]
    fn binding_holes_stay_inside_white_margin_above_coral_strip() {
        let holes = binding_holes(168.);
        assert_eq!(holes.len(), 2);
        for (x, y) in holes {
            assert!(x > 20. && x < 148.);
            assert!(y > HOLE_RADIUS);
            assert!(y + HOLE_RADIUS <= PAPER_TOP_WHITE - 0.5);
        }
        assert!(holes[1].0 > holes[0].0 + 2. * HOLE_RADIUS + 10.);
    }

    #[test]
    fn intensity_level_buckets_real_metric_without_inventing_history() {
        assert_eq!(intensity_level(0), 0);
        assert_eq!(intensity_level(1), 1);
        assert_eq!(intensity_level(9), 1);
        assert_eq!(intensity_level(10), 2);
        assert_eq!(intensity_level(49), 2);
        assert_eq!(intensity_level(50), 3);
        assert_eq!(intensity_level(199), 3);
        assert_eq!(intensity_level(200), 4);
        assert_eq!(intensity_level(5000), 4);
    }

    #[test]
    fn date_labels_match_chinese_calendar_facts() {
        let d = date(2026, Month::November, 25);
        assert_eq!(weekday_cn(d), "星期三");
        assert_eq!(month_text(d), "11 月");
        assert_eq!(pastel_slot(0), 0);
        assert_eq!(pastel_slot(5), 5);
        assert_eq!(pastel_slot(6), 0);
        assert_eq!(pastel_slot(11), 5);
        // 第 5 位（序号 5 → index 4）为天蓝槽位。
        assert_eq!(pastel_slot(4), 4);
    }

    #[test]
    fn tracked_uses_hair_space_not_wide_ascii_space() {
        assert_eq!(tracked("AB").as_ref(), "A\u{200A}B");
        assert_eq!(tracked("A B").as_ref(), "A B");
    }
}
