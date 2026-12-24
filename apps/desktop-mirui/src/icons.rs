//! Lucide 线性图标：由 build.rs 生成路径，按 24 网格缩放后描边绘制。

use mirui::prelude::*;
use mirui::render::command::DrawCommand;
use mirui::render::paint::Paint;
use mirui::render::raster::{LineCap, LineJoin};
use mirui::types::Transform;

include!(concat!(env!("OUT_DIR"), "/icons_generated.rs"));

#[component]
#[derive(Clone, Copy, PartialEq)]
pub struct Glyph {
    #[property]
    pub icon: i32,
    #[property]
    pub color: ThemedColor,
    #[property]
    pub stroke: i32,
}

impl Default for Glyph {
    fn default() -> Self {
        Self {
            icon: ICON_SEARCH,
            color: ThemedColor::Token(ColorToken::OnSurface),
            stroke: 2,
        }
    }
}

#[view(component = Glyph, name = "Glyph", priority = 70)]
fn glyph_render(glyph: component!(), theme: res!(mirui::ui::Theme), paint: paint!()) {
    let rect = paint.rect();
    let size = rect.w.min(rect.h);
    if size <= Fixed::ZERO {
        return;
    }
    let scale = size / Fixed::from_int(24);
    let transform = paint
        .transform()
        .compose(&Transform::translate(rect.x, rect.y))
        .compose(&Transform::scale(scale, scale));
    let color = glyph.color.resolve_in(&theme, paint.state());
    let stroke_paint = Paint::Color(color);
    let dash: [Fixed; 0] = [];
    paint.draw(&DrawCommand::StrokePath {
        path: path(glyph.icon),
        transform,
        paint: &stroke_paint,
        width: Fixed::from_int(glyph.stroke.max(1)),
        opa: 255,
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        miter_limit: Fixed::from_int(4),
        dash: &dash,
    });
}
