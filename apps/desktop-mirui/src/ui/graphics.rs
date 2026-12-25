//! 皮肤专属图形：Nothing 点阵数字/圆盘与 Apple 空气渐变背景。

use std::borrow::Cow;

use gfs_skin::dot::{DiscCell, disc_cell, glyph as dot_glyph};
use mirui::prelude::*;
use mirui::render::command::DrawCommand;
use mirui::render::paint::{GradientStop, GradientUnits, LinearGradient, Paint, SpreadMode};
use mirui::render::raster::FillRule;
use mirui::types::Transform;
use mirui::ui::Theme;
use mirui::ui::theme::ColorToken;

use crate::theme;

static UNIT_RECT: Path = path!(M 0 0 L 1 0 L 1 1 L 0 1 Z);

fn resolve(theme: &Theme, token: ColorToken) -> Color {
    theme.resolve(token)
}

#[component]
#[derive(Clone, Copy, Default)]
pub struct DotNumber {
    #[property]
    pub value: i32,
    #[property]
    pub inverted: bool,
}

#[view(component = DotNumber, name = "DotNumber", priority = 70)]
fn dot_number_render(component: component!(), theme: res!(mirui::ui::Theme), paint: paint!()) {
    let rect = paint.rect();
    let text = component.value.max(0).to_string();
    let glyphs: Option<Vec<[u8; 7]>> = text.chars().map(dot_glyph).collect();
    let Some(glyphs) = glyphs else {
        return;
    };
    if glyphs.is_empty() {
        return;
    }
    let (dot, gap) = if glyphs.len() <= 4 {
        (3, 1)
    } else if glyphs.len() <= 6 {
        (2, 1)
    } else {
        return;
    };
    let dot_f = Fixed::from_int(dot);
    let gap_f = Fixed::from_int(gap);
    let glyph_w = dot_f * Fixed::from_int(5) + gap_f * Fixed::from_int(4);
    let cell_gap = gap_f * Fixed::from_int(2);
    let count = glyphs.len() as i32;
    let total_w = glyph_w * Fixed::from_int(count) + cell_gap * Fixed::from_int(count - 1);
    let total_h = dot_f * Fixed::from_int(7) + gap_f * Fixed::from_int(6);
    let x0 = rect.x + ((rect.w - total_w) / Fixed::from_int(2)).max(Fixed::ZERO);
    let y0 = rect.y + ((rect.h - total_h) / Fixed::from_int(2)).max(Fixed::ZERO);
    let (on, off) = if component.inverted {
        (
            resolve(&theme, theme::ON_PAPER),
            resolve(&theme, theme::PAPER_DOT_OFF),
        )
    } else {
        (resolve(&theme, theme::INK), resolve(&theme, theme::DOT_OFF))
    };
    let radius = dot_f / Fixed::from_int(2);
    let transform = paint.transform();
    for (index, bits) in glyphs.iter().enumerate() {
        let gx = x0 + (glyph_w + cell_gap) * Fixed::from_int(index as i32);
        for (row, row_bits) in bits.iter().enumerate() {
            for col in 0..5 {
                let lit = row_bits & (1 << (4 - col)) != 0;
                let area = Rect {
                    x: gx + (dot_f + gap_f) * Fixed::from_int(col),
                    y: y0 + (dot_f + gap_f) * Fixed::from_int(row as i32),
                    w: dot_f,
                    h: dot_f,
                };
                paint.draw(&DrawCommand::Fill {
                    area,
                    transform,
                    quad: None,
                    color: if lit { on } else { off },
                    radius,
                    opa: 255,
                });
            }
        }
    }
}

#[component]
#[derive(Clone, Copy, Default)]
pub struct DotDisc;

#[view(component = DotDisc, name = "DotDisc", priority = 70)]
fn dot_disc_render(theme: res!(mirui::ui::Theme), paint: paint!()) {
    let rect = paint.rect();
    let min = rect.w.min(rect.h);
    if min <= Fixed::ZERO {
        return;
    }
    // 9 个点 + 8 个半宽间隔 = 13 个单位；中心对齐。
    let led = min / Fixed::from_int(13);
    if led <= Fixed::ZERO {
        return;
    }
    let gap = led / Fixed::from_int(2);
    let total = led * Fixed::from_int(9) + gap * Fixed::from_int(8);
    let x0 = rect.x + (rect.w - total) / Fixed::from_int(2);
    let y0 = rect.y + (rect.h - total) / Fixed::from_int(2);
    let off = resolve(&theme, theme::DOT_OFF);
    let red = resolve(&theme, theme::RED);
    let radius = led / Fixed::from_int(2);
    let transform = paint.transform();
    for y in 0..9 {
        for x in 0..9 {
            let color = match disc_cell(x, y) {
                DiscCell::Empty => continue,
                DiscCell::Off => off,
                DiscCell::Red => red,
            };
            let area = Rect {
                x: x0 + (led + gap) * Fixed::from_int(x),
                y: y0 + (led + gap) * Fixed::from_int(y),
                w: led,
                h: led,
            };
            paint.draw(&DrawCommand::Fill {
                area,
                transform,
                quad: None,
                color,
                radius,
                opa: 255,
            });
        }
    }
}

#[component]
#[derive(Clone, Copy, Default)]
pub struct AirBackdrop;

#[view(component = AirBackdrop, name = "AirBackdrop", priority = 5)]
fn air_backdrop_render(theme: res!(mirui::ui::Theme), paint: paint!()) {
    let rect = paint.rect();
    if rect.w <= Fixed::ZERO || rect.h <= Fixed::ZERO {
        return;
    }
    let canvas = resolve(&theme, theme::CANVAS);
    let ice = resolve(&theme, theme::AIR_ICE);
    let silver = resolve(&theme, theme::AIR_SILVER);
    let mint = resolve(&theme, theme::AIR_MINT);
    let ink = resolve(&theme, theme::INK);
    let transform = paint.transform();

    // 空气底：斜向冰蓝 → 银灰 → 薄荷渐变（仅 Apple 皮肤与画布不同）。
    if ice != canvas || mint != canvas {
        let gradient = Paint::LinearGradient(LinearGradient {
            start: Point::new(Fixed::ZERO, Fixed::ZERO),
            end: Point::new(Fixed::ONE, Fixed::ONE),
            stops: Cow::Owned(vec![
                GradientStop::new(Fixed::ZERO, ice),
                GradientStop::new(Fixed::from_ratio(1, 2), silver),
                GradientStop::new(Fixed::ONE, mint),
            ]),
            spread: SpreadMode::Pad,
            units: GradientUnits::ObjectBoundingBox,
            transform: Transform::IDENTITY,
        });
        let path_transform = transform
            .compose(&Transform::translate(rect.x, rect.y))
            .compose(&Transform::scale(rect.w, rect.h));
        paint.draw(&DrawCommand::FillPath {
            path: &UNIT_RECT,
            transform: path_transform,
            paint: &gradient,
            opa: 255,
            fill_rule: FillRule::NonZero,
        });

        // 细空气网格：亮底用淡墨、暗底用淡白；透明度随明暗自适应。
        let alpha = if u16::from(ink.r) + u16::from(ink.g) + u16::from(ink.b) > 380 {
            10
        } else {
            13
        };
        let grid = Color::rgba(ink.r, ink.g, ink.b, alpha);
        let step = Fixed::from_int(28);
        let mut x = rect.x + step;
        while x < rect.x + rect.w {
            paint.draw(&DrawCommand::Line {
                p1: Point::new(x, rect.y),
                p2: Point::new(x, rect.y + rect.h),
                transform,
                color: grid,
                width: Fixed::ONE,
                opa: 255,
            });
            x += step;
        }
        let mut y = rect.y + step;
        while y < rect.y + rect.h {
            paint.draw(&DrawCommand::Line {
                p1: Point::new(rect.x, y),
                p2: Point::new(rect.x + rect.w, y),
                transform,
                color: grid,
                width: Fixed::ONE,
                opa: 255,
            });
            y += step;
        }
    }
}

pub use air_backdrop_render::view as air_backdrop_view;
pub use dot_disc_render::view as dot_disc_view;
pub use dot_number_render::view as dot_number_view;
