//! Playdate 皮肤的原生视觉组件：5×7 像素字、棋盘格抖动硬投影、反射屏面板、
//! 反白选中条、键帽、A/B 键、摇柄、像素柱图、Bayer 壁纸与像素挂锁。
//!
//! 只借鉴色彩、字体、圆角与排版语言，不使用 Playdate 的商标、Logo 或业务素材。
//! 屏内只用 `screen` 与 `pixel` 两色；机身上只用 `ink` 与极小面积 `shade`。

use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::*;

use gfs_model::StatusKind;
use time::{Month, OffsetDateTime};

use crate::theme::{self, Palette, PlaydateSkin};

/// 抖动密度：50% 棋盘格、25% 点阵、4×4 Bayer 有序渐变（仅锁屏）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dither {
    Half,
    Quarter,
    Bayer,
}

/// 5×7 点阵字模：返回 (列宽, 7 行位图)。位图高位在左；0 不带斜杠。
fn glyph(ch: char) -> Option<(u8, [u8; 7])> {
    let upper = ch.to_ascii_uppercase();
    let rows = match upper {
        'A' => [
            0b01110, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001,
        ],
        'B' => [
            0b11110, 0b10001, 0b10001, 0b11110, 0b10001, 0b10001, 0b11110,
        ],
        'C' => [
            0b01110, 0b10001, 0b10000, 0b10000, 0b10000, 0b10001, 0b01110,
        ],
        'D' => [
            0b11110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b11110,
        ],
        'E' => [
            0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b11111,
        ],
        'F' => [
            0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b10000,
        ],
        'G' => [
            0b01110, 0b10001, 0b10000, 0b10111, 0b10001, 0b10001, 0b01111,
        ],
        'H' => [
            0b10001, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001,
        ],
        'I' => [
            0b01110, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110,
        ],
        'J' => [
            0b00111, 0b00010, 0b00010, 0b00010, 0b00010, 0b10010, 0b01100,
        ],
        'K' => [
            0b10001, 0b10010, 0b10100, 0b11000, 0b10100, 0b10010, 0b10001,
        ],
        'L' => [
            0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b11111,
        ],
        'M' => [
            0b10001, 0b11011, 0b10101, 0b10101, 0b10001, 0b10001, 0b10001,
        ],
        'N' => [
            0b10001, 0b11001, 0b10101, 0b10011, 0b10001, 0b10001, 0b10001,
        ],
        'O' => [
            0b01110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110,
        ],
        'P' => [
            0b11110, 0b10001, 0b10001, 0b11110, 0b10000, 0b10000, 0b10000,
        ],
        'Q' => [
            0b01110, 0b10001, 0b10001, 0b10001, 0b10101, 0b10010, 0b01101,
        ],
        'R' => [
            0b11110, 0b10001, 0b10001, 0b11110, 0b10100, 0b10010, 0b10001,
        ],
        'S' => [
            0b01111, 0b10000, 0b10000, 0b01110, 0b00001, 0b00001, 0b11110,
        ],
        'T' => [
            0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100,
        ],
        'U' => [
            0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110,
        ],
        'V' => [
            0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01010, 0b00100,
        ],
        'W' => [
            0b10001, 0b10001, 0b10001, 0b10101, 0b10101, 0b10101, 0b01010,
        ],
        'X' => [
            0b10001, 0b10001, 0b01010, 0b00100, 0b01010, 0b10001, 0b10001,
        ],
        'Y' => [
            0b10001, 0b10001, 0b01010, 0b00100, 0b00100, 0b00100, 0b00100,
        ],
        'Z' => [
            0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b10000, 0b11111,
        ],
        '0' => [
            0b01110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110,
        ],
        '1' => [
            0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110,
        ],
        '2' => [
            0b01110, 0b10001, 0b00001, 0b00010, 0b00100, 0b01000, 0b11111,
        ],
        '3' => [
            0b11110, 0b00001, 0b00001, 0b01110, 0b00001, 0b00001, 0b11110,
        ],
        '4' => [
            0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010,
        ],
        '5' => [
            0b11111, 0b10000, 0b11110, 0b00001, 0b00001, 0b10001, 0b01110,
        ],
        '6' => [
            0b00110, 0b01000, 0b10000, 0b11110, 0b10001, 0b10001, 0b01110,
        ],
        '7' => [
            0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000, 0b01000,
        ],
        '8' => [
            0b01110, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110,
        ],
        '9' => [
            0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00010, 0b01100,
        ],
        '.' => [
            0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b00110, 0b00110,
        ],
        ':' => [
            0b00000, 0b00110, 0b00110, 0b00000, 0b00110, 0b00110, 0b00000,
        ],
        '/' => [
            0b00001, 0b00001, 0b00010, 0b00100, 0b01000, 0b10000, 0b10000,
        ],
        '-' => [
            0b00000, 0b00000, 0b00000, 0b01110, 0b00000, 0b00000, 0b00000,
        ],
        '+' => [
            0b00000, 0b00100, 0b00100, 0b11111, 0b00100, 0b00100, 0b00000,
        ],
        '!' => [
            0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00000, 0b00100,
        ],
        '?' => [
            0b01110, 0b10001, 0b00001, 0b00010, 0b00100, 0b00000, 0b00100,
        ],
        '#' => [
            0b01010, 0b01010, 0b11111, 0b01010, 0b11111, 0b01010, 0b01010,
        ],
        '=' => [
            0b00000, 0b00000, 0b11111, 0b00000, 0b11111, 0b00000, 0b00000,
        ],
        '%' => [
            0b11001, 0b11010, 0b00010, 0b00100, 0b01000, 0b01011, 0b10011,
        ],
        '(' => [
            0b00010, 0b00100, 0b01000, 0b01000, 0b01000, 0b00100, 0b00010,
        ],
        ')' => [
            0b01000, 0b00100, 0b00010, 0b00010, 0b00010, 0b00100, 0b01000,
        ],
        '×' => [
            0b00000, 0b10001, 0b01010, 0b00100, 0b01010, 0b10001, 0b00000,
        ],
        _ => return None,
    };
    Some((5, rows))
}

/// 特殊宽度字形：箭头 →/← 为 6 列宽，箭头头部 2 级台阶。
fn wide_glyph(ch: char) -> Option<(u8, [u8; 7])> {
    match ch {
        '→' => Some((
            6,
            [
                0b000000, 0b000100, 0b000010, 0b111111, 0b000010, 0b000100, 0b000000,
            ],
        )),
        '←' => Some((
            6,
            [
                0b000000, 0b001000, 0b010000, 0b111111, 0b010000, 0b001000, 0b000000,
            ],
        )),
        '↑' => Some((
            5,
            [
                0b00100, 0b01110, 0b10101, 0b00100, 0b00100, 0b00100, 0b00100,
            ],
        )),
        '↓' => Some((
            5,
            [
                0b00100, 0b00100, 0b00100, 0b00100, 0b10101, 0b01110, 0b00100,
            ],
        )),
        ' ' => Some((3, [0; 7])),
        _ => None,
    }
}

fn glyph_of(ch: char) -> Option<(u8, [u8; 7])> {
    wide_glyph(ch).or_else(|| glyph(ch))
}

/// 像素字宽度：字宽 + 1 列间距，整数倍放大。
pub fn pixel_width(text: &str, scale: f32) -> f32 {
    let mut cols = 0u32;
    for ch in text.chars() {
        let width = glyph_of(ch).map_or(3, |(w, _)| w as u32);
        cols += width + 1;
    }
    cols.saturating_sub(1) as f32 * scale
}

/// 5×7 像素字：逐点在 canvas 上打墨，整数倍放大、关闭抗锯齿；用于倍数、日期、计数与按键字母。
pub fn pixel_text(text: impl Into<SharedString>, scale: f32, color: Hsla) -> AnyElement {
    let text: SharedString = text.into();
    let width = pixel_width(&text, scale);
    let height = 7. * scale;
    let content = text.clone();
    div()
        .w(px(width))
        .h(px(height))
        .flex_shrink_0()
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| {
                    let left = f32::from(bounds.left());
                    let top = f32::from(bounds.top());
                    let mut x = left;
                    for ch in content.chars() {
                        if let Some((gw, rows)) = glyph_of(ch) {
                            for (row, bits) in rows.iter().enumerate() {
                                for col in 0..gw {
                                    if bits & (1 << (gw - 1 - col)) != 0 {
                                        window.paint_quad(fill(
                                            Bounds::new(
                                                point(
                                                    px(x + col as f32 * scale),
                                                    px(top + row as f32 * scale),
                                                ),
                                                size(px(scale), px(scale)),
                                            ),
                                            color,
                                        ));
                                    }
                                }
                            }
                            x += (gw as f32 + 1.) * scale;
                        } else {
                            x += 4. * scale;
                        }
                    }
                },
            )
            .size_full(),
        )
        .into_any_element()
}

/// 抖动填充画布：只画亮起的格，其余透明露出底色；整块画布内只有一种墨色。
pub fn dither_canvas(color: Hsla, mode: Dither, cell: f32) -> AnyElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let width = f32::from(bounds.size.width);
            let height = f32::from(bounds.size.height);
            if width <= 0. || height <= 0. {
                return;
            }
            let left = f32::from(bounds.left());
            let top = f32::from(bounds.top());
            let cols = (width / cell).ceil() as i32;
            let rows = (height / cell).ceil() as i32;
            const BAYER: [[u8; 4]; 4] =
                [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];
            for y in 0..rows {
                for x in 0..cols {
                    let on = match mode {
                        Dither::Half => (x + y).rem_euclid(2) == 0,
                        Dither::Quarter => x.rem_euclid(2) == 0 && y.rem_euclid(2) == 0,
                        Dither::Bayer => {
                            // 4×4 Bayer 有序抖动：底部密、顶部疏，是 1-bit 世界唯一的「渐变」。
                            let fy = (y as f32 + 0.5) / rows as f32;
                            let density = (fy * 1.15).min(1.);
                            let threshold = (BAYER[(y.rem_euclid(4)) as usize]
                                [(x.rem_euclid(4)) as usize]
                                as f32
                                + 0.5)
                                / 16.;
                            threshold < density
                        }
                    };
                    if on {
                        window.paint_quad(fill(
                            Bounds::new(
                                point(px(left + x as f32 * cell), px(top + y as f32 * cell)),
                                size(px(cell), px(cell)),
                            ),
                            color,
                        ));
                    }
                }
            }
        },
    )
    .size_full()
    .into_any_element()
}

/// 屏 / 按键右下 5pt 的 50% 棋盘格硬投影（唯一合法的「阴影」）。
pub fn backdrop(p: PlaydateSkin, radius: f32) -> AnyElement {
    div()
        .absolute()
        .top(px(5.))
        .left(px(5.))
        .right(px(-5.))
        .bottom(px(-5.))
        .rounded(px(radius))
        .overflow_hidden()
        .child(dither_canvas(p.ink, Dither::Half, 2.))
        .into_any_element()
}

/// 反射屏面：银灰底、2pt 丝印墨描边、8pt 圆角；不含投影（由外层相对容器放 `backdrop`）。
pub fn face(p: PlaydateSkin, radius: f32) -> Div {
    div()
        .relative()
        .rounded(px(radius))
        .border_2()
        .border_color(p.ink)
        .bg(p.screen)
}

/// 一块完整的「屏」：相对容器 + 抖动硬投影 + 反射屏面，内容放进屏里。
pub fn screen(palette: &Palette, body: impl IntoElement) -> Div {
    let Some(p) = palette.playdate else {
        return div().child(body);
    };
    div()
        .relative()
        .child(backdrop(p, 8.))
        .child(face(p, 8.).overflow_hidden().child(body))
}

/// 机身线稿卡片（菜单 / 弹层）：黄底平涂 + 2pt 丝印墨描边 + 8pt 圆角 + 抖动硬投影。
pub fn sheet(palette: &Palette, body: impl IntoElement) -> Div {
    let Some(p) = palette.playdate else {
        return div().child(body);
    };
    div()
        .relative()
        .child(backdrop(p, 8.))
        .child(face(p, 8.).bg(p.body).overflow_hidden().child(body))
}

/// 反白选中条：像素黑圆角 4pt 条 + 银灰字；每屏最多一个。
pub fn inverted_bar(p: PlaydateSkin, left: impl IntoElement, right: impl IntoElement) -> Div {
    div()
        .h(px(24.))
        .w_full()
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(10.))
        .px(px(10.))
        .rounded(px(4.))
        .bg(p.pixel)
        .text_color(p.screen)
        .text_size(theme::font(11.5))
        .font_weight(FontWeight::SEMIBOLD)
        .line_height(relative(1.))
        .child(left)
        .child(right)
}

/// 抖动分隔：25% 点阵、2pt 高，画在屏内。
pub fn dither_rule(p: PlaydateSkin) -> Div {
    div()
        .h(px(2.))
        .w_full()
        .flex_shrink_0()
        .child(dither_canvas(p.pixel, Dither::Quarter, 2.))
}

/// 键帽面：黄面 + 2pt 描边 + 底部 4pt 墨黑厚度；选中 = 按下去（无厚度、整颗墨黑、黄字）。
pub fn keycap_face(
    palette: &Palette,
    label: impl Into<SharedString>,
    icon: Option<IconName>,
    selected: bool,
) -> Div {
    let Some(p) = palette.playdate else {
        return div();
    };
    let label: SharedString = label.into();
    let fg = if selected { palette.canvas } else { p.ink };
    let mut face = div()
        .h(px(38.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .gap(px(6.))
        .px(px(12.))
        .rounded(px(8.))
        .border_2()
        .border_color(p.ink)
        .text_size(theme::font(13.))
        .font_weight(if selected {
            FontWeight::SEMIBOLD
        } else {
            FontWeight::MEDIUM
        })
        .whitespace_nowrap()
        .text_color(fg);
    if selected {
        face = face.bg(p.ink);
    } else {
        face = face.bg(p.body).shadow(vec![
            BoxShadow::new(px(0.), px(4.), p.ink).blur_radius(px(0.)),
        ]);
    }
    if let Some(icon) = icon {
        face = face.child(Icon::new(icon).size(px(15.)).text_color(fg));
    }
    face.child(label)
}

/// A / B 键：像素黑圆 + 银灰像素字母；字母高度 = 键直径 × 0.5。
pub fn ab_key(p: PlaydateSkin, letter: char, size: f32) -> Div {
    let scale = ((size * 0.5) / 7.).floor().max(1.);
    div()
        .size(px(size))
        .flex_shrink_0()
        .rounded_full()
        .bg(p.pixel)
        .flex()
        .items_center()
        .justify_center()
        .child(pixel_text(letter.to_string(), scale, p.screen))
}

/// 键位提示：Ⓐ 看详情 / Ⓑ 榜单。
pub fn ab_hint(palette: &Palette, letter: char, text: &'static str) -> Div {
    let Some(p) = palette.playdate else {
        return div();
    };
    div()
        .flex()
        .items_center()
        .gap(px(6.))
        .child(ab_key(p, letter, 24.))
        .child(
            div()
                .text_size(theme::font(12.5))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.ink)
                .child(text),
        )
}

/// 像素状态符号：落后 ↓、领先 ↑、最新 ·、异常 !、检查 ?、未知 ?。
pub fn status_symbol(palette: &Palette, kind: StatusKind, scale: f32) -> AnyElement {
    let Some(p) = palette.playdate else {
        return div().into_any_element();
    };
    let mark = match kind {
        StatusKind::Behind => "↓",
        StatusKind::Ahead => "↑",
        StatusKind::Latest | StatusKind::Synced => "·",
        StatusKind::Problem => "!",
        StatusKind::Checking => "?",
        StatusKind::Unknown => "?",
    };
    pixel_text(mark, scale, p.pixel)
}

/// 通用像素图形：`#` 为亮像素、其它为透空。
pub fn pixel_art(rows: &[&'static str], scale: f32, color: Hsla) -> AnyElement {
    let width = rows.iter().map(|row| row.len()).max().unwrap_or(0) as f32 * scale;
    let height = rows.len() as f32 * scale;
    let owned: Vec<String> = rows.iter().map(|row| (*row).to_owned()).collect();
    div()
        .w(px(width))
        .h(px(height))
        .flex_shrink_0()
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| {
                    let left = f32::from(bounds.left());
                    let top = f32::from(bounds.top());
                    for (y, row) in owned.iter().enumerate() {
                        for (x, ch) in row.chars().enumerate() {
                            if ch == '#' {
                                window.paint_quad(fill(
                                    Bounds::new(
                                        point(
                                            px(left + x as f32 * scale),
                                            px(top + y as f32 * scale),
                                        ),
                                        size(px(scale), px(scale)),
                                    ),
                                    color,
                                ));
                            }
                        }
                    }
                },
            )
            .size_full(),
        )
        .into_any_element()
}

/// 像素挂锁（9×11）：实心锁体 + 锁孔（上 2 行 3 格圆孔 + 下 2 行 1 格竖槽，绝不画成十字）。
const PADLOCK: [&str; 11] = [
    "..#####..",
    ".#.....#.",
    ".#.....#.",
    ".#.....#.",
    "#########",
    "#########",
    "###...###",
    "###...###",
    "####.####",
    "####.####",
    "#########",
];

pub fn padlock(palette: &Palette, scale: f32) -> AnyElement {
    let Some(p) = palette.playdate else {
        return div().into_any_element();
    };
    pixel_art(&PADLOCK, scale, p.pixel)
}

const KEY_ART: [&str; 9] = [
    "...###...",
    "..#...#..",
    "..#...#..",
    "..#####..",
    "..#...#..",
    "..#...#..",
    "..#......",
    "..#...#..",
    "..#......",
];

const INBOX_ART: [&str; 9] = [
    "#########",
    "#.......#",
    "#.......#",
    "#.......#",
    "#########",
    "#.......#",
    "#...#...#",
    "#..###..#",
    "#########",
];

fn state_art(icon: Option<IconName>, loading: bool) -> Vec<&'static str> {
    if loading {
        return vec![
            "..###....",
            "..#......",
            "..#......",
            "..###....",
            ".....#...",
            ".....#...",
            "..###....",
        ];
    }
    match icon {
        Some(IconName::KeyRound) => KEY_ART.to_vec(),
        Some(IconName::Inbox) | None => INBOX_ART.to_vec(),
        _ => INBOX_ART.to_vec(),
    }
}

/// 空态 / 加载态（画在屏内）：像素图形 + 像素黑 Semibold 标题 + 说明 + 可选键帽动作。
pub fn state(
    palette: &Palette,
    icon: Option<IconName>,
    title: SharedString,
    hint: SharedString,
    action: Option<AnyElement>,
    loading: bool,
) -> AnyElement {
    let Some(p) = palette.playdate else {
        return div().into_any_element();
    };
    let art = state_art(icon, loading);
    let mut column = div()
        .w_full()
        .h_full()
        .min_h(px(200.))
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(10.))
        .px(px(24.))
        .py(px(24.))
        .text_color(p.pixel);
    if loading {
        column = column.child(
            div()
                .flex()
                .items_center()
                .gap(px(10.))
                .child(pixel_text("LOADING", 2., p.pixel)),
        );
    } else {
        column = column.child(pixel_art(&art, 4., p.pixel));
    }
    column = column
        .child(
            div()
                .text_size(theme::font(palette.typography.empty_title_size))
                .font_weight(FontWeight::SEMIBOLD)
                .line_height(relative(1.2))
                .text_color(p.pixel)
                .child(title),
        )
        .child(
            div()
                .max_w(px(320.))
                .text_center()
                .text_size(theme::font(12.5))
                .line_height(relative(1.55))
                .text_color(p.pixel)
                .child(hint),
        );
    if let Some(action) = action {
        column = column.child(action);
    }
    column.into_any_element()
}

/// 今日日期（像素字用）：`MM.DD`。
pub fn today_pixel() -> String {
    let now = OffsetDateTime::now_local().unwrap_or_else(|_| OffsetDateTime::now_utc());
    let month = match now.month() {
        Month::January => "01",
        Month::February => "02",
        Month::March => "03",
        Month::April => "04",
        Month::May => "05",
        Month::June => "06",
        Month::July => "07",
        Month::August => "08",
        Month::September => "09",
        Month::October => "10",
        Month::November => "11",
        Month::December => "12",
    };
    format!("{month}.{:02}", now.day())
}

/// 机身页头：大号中文 Semibold 页名 + 像素计数 + 像素日期 + 右侧动作组 + 说明文字。
pub fn page_header(
    palette: &Palette,
    eyebrow: &str,
    title: SharedString,
    count: Option<usize>,
    meta: SharedString,
    actions: impl IntoElement,
) -> AnyElement {
    let Some(p) = palette.playdate else {
        return div().into_any_element();
    };
    let _ = eyebrow;
    let mut title_row = div().flex().items_center().gap(px(12.)).child(
        div()
            .flex_shrink_0()
            .whitespace_nowrap()
            .font_family(theme::display())
            .text_size(theme::font(palette.typography.page_title_size))
            .font_weight(palette.weight(palette.typography.page_title_weight))
            .line_height(relative(1.05))
            .text_color(p.ink)
            .child(title),
    );
    if let Some(count) = count {
        title_row = title_row.child(pixel_text(format!("×{count}"), 2., p.ink));
    }
    div()
        .flex_shrink_0()
        .flex()
        .flex_col()
        .gap(px(3.))
        .pb(px(10.))
        .child(
            title_row
                .child(div().flex_1())
                .child(pixel_text(today_pixel(), 2., p.ink))
                .child(actions),
        )
        .child(
            div()
                .min_w(px(0.))
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .text_size(theme::font(12.5))
                .line_height(relative(1.4))
                .text_color(p.ink)
                .child(meta),
        )
        .into_any_element()
}

/// 摇柄（v3 定稿）：转轴圆（r10、中心墨点）骑在屏右边框上，12pt 柄臂向下斜出，
/// 末端 22×40 竖向胶囊握把（圆角 11、中间 2pt 横纹），2pt 墨描边 + 黄平涂，
/// 握把下方 4pt 抖动硬投影。画布 56×136，放在相对容器 `right(-30)` 处，延伸进
/// 右侧 30pt 让位区，绝不压在内容上。
pub fn crank(palette: &Palette) -> AnyElement {
    let Some(p) = palette.playdate else {
        return div().into_any_element();
    };
    let body = p.body;
    let ink = p.ink;
    div()
        .w(px(56.))
        .h(px(136.))
        .flex_shrink_0()
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| {
                    let left = f32::from(bounds.left());
                    let top = f32::from(bounds.top());
                    let at = |x: f32, y: f32| point(px(left + x), px(top + y));
                    // 握把与投影几何：转轴中心 (26, 16)；柄臂向下略偏右；握把中心 (40, 105)。
                    let pivot = (26., 16.);
                    let handle_x = 40. - 11.;
                    let handle_y = 105. - 20.;
                    // 4pt 抖动硬投影（握把右下偏移 4px 的 50% 棋盘格）。
                    let sx = handle_x + 4.;
                    let sy = handle_y + 4.;
                    let cell = 2.;
                    let mut cy = 0usize;
                    let mut y = 0.;
                    while y < 40. {
                        let mut cx = 0usize;
                        let mut x = 0.;
                        while x < 22. {
                            if (cx + cy) % 2 == 0 {
                                window.paint_quad(fill(
                                    Bounds::new(at(sx + x, sy + y), size(px(cell), px(cell))),
                                    ink,
                                ));
                            }
                            x += cell;
                            cx += 1;
                        }
                        y += cell;
                        cy += 1;
                    }
                    // 柄臂：先 16pt 墨描边，再 12pt 机身黄内芯；末端各补圆头。
                    for (width, color) in [(16., ink), (12., body)] {
                        let mut arm = PathBuilder::stroke(px(width));
                        arm.move_to(at(pivot.0, pivot.1));
                        arm.line_to(at(handle_x + 11., handle_y + 4.));
                        if let Ok(path) = arm.build() {
                            window.paint_path(path, color);
                        }
                    }
                    let dot = |window: &mut Window, x: f32, y: f32, r: f32, color: Hsla| {
                        let mut circle = PathBuilder::fill();
                        circle.move_to(at(x - r, y));
                        circle.arc_to(at(r, r), px(0.), false, true, at(x + r, y));
                        circle.arc_to(at(r, r), px(0.), false, true, at(x - r, y));
                        circle.close();
                        if let Ok(path) = circle.build() {
                            window.paint_path(path, color);
                        }
                    };
                    dot(window, pivot.0, pivot.1, 8., ink);
                    dot(window, pivot.0, pivot.1, 5.8, body);
                    dot(window, pivot.0, pivot.1, 3., ink);
                    // 握把：外层墨色胶囊 22×40 r11，内层黄 18×36 r9，中间 2pt 横纹。
                    // 竖向胶囊 = 上下两个圆 + 中间矩形，比圆角路径更稳，像素边也更干净。
                    let quad = |window: &mut Window, x: f32, y: f32, w: f32, h: f32, color: Hsla| {
                        window.paint_quad(fill(
                            Bounds::new(at(x, y), size(px(w), px(h))),
                            color,
                        ));
                    };
                    let capsule = |window: &mut Window,
                                   x: f32,
                                   y: f32,
                                   w: f32,
                                   h: f32,
                                   color: Hsla| {
                        let r = w / 2.;
                        dot(window, x + r, y + r, r, color);
                        dot(window, x + r, y + h - r, r, color);
                        quad(window, x, y + r, w, h - w, color);
                    };
                    capsule(window, handle_x, handle_y, 22., 40., ink);
                    capsule(window, handle_x + 2., handle_y + 2., 18., 36., body);
                    quad(window, handle_x + 2., handle_y + 19., 18., 2., ink);
                },
            )
            .size_full(),
        )
        .into_any_element()
}

/// 柱状图的一根柱：`value` 为真实数值；`solid` 为「今天」（实心），其余为「过去」（50% 抖动 + 2pt 实顶）。
pub struct Bar {
    pub label: String,
    pub value: u32,
    pub solid: bool,
    pub show_value: bool,
}

/// 像素柱图：高度弹性，吃掉屏里多余高度；起点与今天的柱顶用像素字标数值。
pub fn pixel_bars(palette: &Palette, bars: &[Bar], height: f32) -> AnyElement {
    let Some(p) = palette.playdate else {
        return div().into_any_element();
    };
    let max = bars.iter().map(|bar| bar.value).max().unwrap_or(0).max(1);
    let chart_h = (height - 42.).max(20.);
    div()
        .w_full()
        .h(px(height))
        .flex_shrink_0()
        .flex()
        .items_end()
        .gap(px(8.))
        .children(bars.iter().map(|bar| {
            let bar_h = if bar.value == 0 {
                4.
            } else {
                ((bar.value as f32 / max as f32) * chart_h).max(6.)
            };
            let mut column = div()
                .min_w(px(0.))
                .flex_1()
                .h_full()
                .flex()
                .flex_col()
                .justify_end()
                .items_center()
                .gap(px(4.));
            if bar.show_value {
                column = column.child(pixel_text(bar.value.to_string(), 2., p.pixel));
            } else {
                column = column.child(div().h(px(14.)).flex_shrink_0());
            }
            let mut fill_bar = div()
                .relative()
                .w(px(18.))
                .max_w_full()
                .h(px(bar_h))
                .flex_shrink_0()
                .overflow_hidden();
            if bar.solid {
                fill_bar = fill_bar.bg(p.pixel);
            } else {
                fill_bar = fill_bar.border_t_2().border_color(p.pixel).child(
                    div()
                        .absolute()
                        .top(px(2.))
                        .left_0()
                        .right_0()
                        .bottom_0()
                        .child(dither_canvas(p.pixel, Dither::Half, 2.)),
                );
            }
            column.child(fill_bar).child(
                div()
                    .w_full()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .text_center()
                    .text_size(theme::font(11.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .line_height(relative(1.2))
                    .text_color(p.pixel)
                    .child(bar.label.clone()),
            )
        }))
        .into_any_element()
}

/// Bayer 壁纸：4×4 有序抖动渐变（底部密 → 顶部疏），3px 格；只用在锁屏，每 App 最多一处。
pub fn bayer(palette: &Palette, height: f32) -> AnyElement {
    let Some(p) = palette.playdate else {
        return div().into_any_element();
    };
    div()
        .w_full()
        .h(px(height))
        .flex_shrink_0()
        .child(dither_canvas(p.pixel, Dither::Bayer, 3.))
        .into_any_element()
}

/// 屏内小标题条：左像素字 / 中文标签，右像素字或小字。
pub fn section_title(p: PlaydateSkin, label: &'static str) -> Div {
    div()
        .flex_shrink_0()
        .text_size(theme::font(12.))
        .font_weight(FontWeight::SEMIBOLD)
        .line_height(relative(1.3))
        .text_color(p.pixel)
        .child(label)
}

/// 屏内小按钮（用于对话框 / 令牌页动作之外的屏内操作）：反白小方块。
pub fn screen_button(
    id: impl Into<ElementId>,
    p: PlaydateSkin,
    label: impl Into<SharedString>,
) -> Stateful<Div> {
    screen_key(id, p, label, false)
}

/// 反白行上的小按钮：银灰底 + 像素黑字（在像素黑选中条上保持可读）。
pub fn screen_button_alt(
    id: impl Into<ElementId>,
    p: PlaydateSkin,
    label: impl Into<SharedString>,
) -> Stateful<Div> {
    screen_key(id, p, label, true)
}

/// 线框小按钮：透明底 + 2pt 像素黑描边 + 像素黑字（屏内次级动作）。
pub fn screen_button_outline(
    id: impl Into<ElementId>,
    p: PlaydateSkin,
    label: impl Into<SharedString>,
) -> Stateful<Div> {
    let label: SharedString = label.into();
    div()
        .id(id)
        .h(px(28.))
        .px(px(10.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(4.))
        .border_2()
        .border_color(p.pixel)
        .text_color(p.pixel)
        .text_size(theme::font(12.))
        .font_weight(FontWeight::SEMIBOLD)
        .whitespace_nowrap()
        .cursor_pointer()
        .hover(move |style| style.opacity(0.7))
        .child(label)
}

fn screen_key(
    id: impl Into<ElementId>,
    p: PlaydateSkin,
    label: impl Into<SharedString>,
    on_ink: bool,
) -> Stateful<Div> {
    let label: SharedString = label.into();
    let (bg, fg) = if on_ink {
        (p.screen, p.pixel)
    } else {
        (p.pixel, p.screen)
    };
    div()
        .id(id)
        .h(px(28.))
        .px(px(10.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(4.))
        .bg(bg)
        .text_color(fg)
        .text_size(theme::font(12.))
        .font_weight(FontWeight::SEMIBOLD)
        .whitespace_nowrap()
        .cursor_pointer()
        .hover(move |style| style.opacity(0.82))
        .child(label)
}

#[cfg(test)]
mod tests {
    use super::{PADLOCK, glyph, pixel_width, wide_glyph};

    #[test]
    fn pixel_font_covers_numbers_and_six_column_arrows() {
        assert_eq!(glyph('0').unwrap().1[0], 0b01110);
        // 0 不带斜杠：中行两侧亮、中间暗。
        assert_eq!(glyph('0').unwrap().1[3], 0b10001);
        assert_eq!(wide_glyph('→').unwrap().0, 6);
        assert_eq!(wide_glyph('←').unwrap().0, 6);
        assert_eq!(pixel_width("12", 2.), 22.);
        assert_eq!(pixel_width("A B", 1.), 5. + 1. + 3. + 1. + 5.);
    }

    #[test]
    fn padlock_keyhole_is_three_wide_hole_then_one_wide_slot() {
        // 锁孔上 2 行 3 格宽，下 2 行 1 格宽，不是十字。
        assert_eq!(PADLOCK[6], "###...###");
        assert_eq!(PADLOCK[7], "###...###");
        assert_eq!(PADLOCK[8], "####.####");
        assert_eq!(PADLOCK[9], "####.####");
    }
}
