use std::sync::Arc;

use egui::{
    Align2, Color32, Painter, Pos2, Rect, Stroke, StrokeKind, Vec2,
    epaint::{Galley, text::LayoutJob, text::TextFormat, text::TextWrapping},
};

use crate::theme::Color;

pub fn radius(radius: f32) -> egui::CornerRadius {
    egui::CornerRadius::same(radius.round().clamp(0., 255.) as u8)
}

pub fn fill(painter: &Painter, rect: Rect, color: Color, radius: f32) {
    if color.a <= 0. || rect.width() <= 0. || rect.height() <= 0. {
        return;
    }
    painter.rect_filled(rect, self::radius(radius), color.to_color32());
}

pub fn fill_raw(painter: &Painter, rect: Rect, color: Color32, radius: f32) {
    if rect.width() <= 0. || rect.height() <= 0. {
        return;
    }
    painter.rect_filled(rect, self::radius(radius), color);
}

pub fn border(painter: &Painter, rect: Rect, color: Color, radius: f32, width: f32) {
    if color.a <= 0. || width <= 0. {
        return;
    }
    painter.rect_stroke(
        rect,
        self::radius(radius),
        Stroke::new(width, color.to_color32()),
        StrokeKind::Inside,
    );
}

pub fn line(painter: &Painter, from: Pos2, to: Pos2, color: Color, width: f32) {
    if color.a <= 0. {
        return;
    }
    painter.line_segment([from, to], Stroke::new(width, color.to_color32()));
}

pub fn dot(painter: &Painter, center: Pos2, diameter: f32, color: Color) {
    painter.circle_filled(center, diameter / 2., color.to_color32());
}

pub fn layout_job(
    text: &str,
    font: egui::FontId,
    color: Color32,
    wrap_width: f32,
    max_rows: usize,
    line_height: Option<f32>,
    ellipsis: bool,
) -> LayoutJob {
    let format = TextFormat {
        font_id: font,
        color,
        line_height,
        ..Default::default()
    };
    let mut job = LayoutJob::single_section(text.to_owned(), format);
    job.wrap = TextWrapping {
        max_width: wrap_width.max(0.),
        max_rows,
        break_anywhere: true,
        overflow_character: ellipsis.then_some('…'),
    };
    job
}

pub fn galley(
    painter: &Painter,
    text: &str,
    font: egui::FontId,
    color: Color,
    wrap_width: f32,
    max_rows: usize,
    line_height: Option<f32>,
) -> Arc<Galley> {
    painter.layout_job(layout_job(
        text,
        font,
        color.to_color32(),
        wrap_width,
        max_rows,
        line_height,
        max_rows == 1,
    ))
}

/// 单行文本，按 rect 垂直居中；超宽省略。`align` 为 0 左、0.5 居中、1 右。
pub fn text(
    painter: &Painter,
    rect: Rect,
    align: f32,
    text: &str,
    font: egui::FontId,
    color: Color,
    line_height_factor: f32,
) -> Rect {
    let line_height = font.size * line_height_factor;
    let galley = self::galley(
        painter,
        text,
        font,
        color,
        rect.width(),
        1,
        Some(line_height),
    );
    let x = rect.left() + (rect.width() - galley.size().x) * align.clamp(0., 1.);
    let y = rect.center().y - galley.size().y / 2.;
    let pos = egui::pos2(x, y);
    let size = galley.size();
    painter.galley(pos, galley, color.to_color32());
    Rect::from_min_size(pos, size)
}

pub fn text_left(
    painter: &Painter,
    rect: Rect,
    text: &str,
    font: egui::FontId,
    color: Color,
    line_height_factor: f32,
) -> Rect {
    self::text(painter, rect, 0., text, font, color, line_height_factor)
}

pub fn text_center(
    painter: &Painter,
    rect: Rect,
    text: &str,
    font: egui::FontId,
    color: Color,
    line_height_factor: f32,
) -> Rect {
    self::text(painter, rect, 0.5, text, font, color, line_height_factor)
}

pub fn text_right(
    painter: &Painter,
    rect: Rect,
    text: &str,
    font: egui::FontId,
    color: Color,
    line_height_factor: f32,
) -> Rect {
    self::text(painter, rect, 1., text, font, color, line_height_factor)
}

pub fn text_right_or_left(
    painter: &Painter,
    rect: Rect,
    right: bool,
    text: &str,
    font: egui::FontId,
    color: Color,
    line_height_factor: f32,
) -> Rect {
    self::text(
        painter,
        rect,
        if right { 1. } else { 0. },
        text,
        font,
        color,
        line_height_factor,
    )
}

/// 顶部对齐的单行文本（用于表头两行布局）。
pub fn text_top_left(
    painter: &Painter,
    pos: Pos2,
    text: &str,
    font: egui::FontId,
    color: Color,
    line_height_factor: f32,
) -> Rect {
    let line_height = font.size * line_height_factor;
    let galley = self::galley(
        painter,
        text,
        font,
        color,
        f32::INFINITY,
        1,
        Some(line_height),
    );
    let size = galley.size();
    painter.galley(pos, galley, color.to_color32());
    Rect::from_min_size(pos, size)
}

pub fn text_block(
    painter: &Painter,
    rect: Rect,
    text: &str,
    font: egui::FontId,
    color: Color,
    line_height_factor: f32,
) -> Rect {
    let line_height = font.size * line_height_factor;
    let galley = self::galley(
        painter,
        text,
        font,
        color,
        rect.width(),
        usize::MAX,
        Some(line_height),
    );
    let size = galley.size();
    painter.galley(rect.min, galley, color.to_color32());
    Rect::from_min_size(rect.min, size)
}

pub fn measure(painter: &Painter, text: &str, font: egui::FontId, line_height_factor: f32) -> Vec2 {
    let line_height = font.size * line_height_factor;
    let galley = self::galley(
        painter,
        text,
        font,
        Color::TRANSPARENT,
        f32::INFINITY,
        1,
        Some(line_height),
    );
    galley.size()
}

pub fn measure_width(
    painter: &Painter,
    text: &str,
    font: egui::FontId,
    line_height_factor: f32,
) -> f32 {
    self::measure(painter, text, font, line_height_factor).x
}

pub fn measure_block(
    painter: &Painter,
    text: &str,
    font: egui::FontId,
    wrap_width: f32,
    line_height_factor: f32,
) -> Vec2 {
    let line_height = font.size * line_height_factor;
    self::galley(
        painter,
        text,
        font,
        Color::TRANSPARENT,
        wrap_width,
        usize::MAX,
        Some(line_height),
    )
    .size()
}

/// egui 没有内建阴影；用多层递减 alpha 的圆角矩形近似 GPUI 的 BoxShadow。
pub fn shadow(
    painter: &Painter,
    rect: Rect,
    corner_radius: f32,
    offset: Vec2,
    blur: f32,
    spread: f32,
    color: Color,
) {
    if color.a <= 0. {
        return;
    }
    let layers = 8;
    let base = rect.translate(offset).expand(spread);
    for layer in 0..layers {
        let t = layer as f32 / layers as f32;
        let expand = blur * (1. - t) * 0.5;
        let alpha = color.a * (1. - t).powf(2.) * 0.22;
        painter.rect_filled(
            base.expand(expand),
            self::radius(corner_radius + expand),
            color.with_alpha(alpha).to_color32(),
        );
    }
}

pub fn circle(painter: &Painter, center: Pos2, radius: f32, color: Color) {
    painter.circle_filled(center, radius, color.to_color32());
}

pub fn stroke_circle(painter: &Painter, center: Pos2, radius: f32, color: Color, width: f32) {
    painter.circle_stroke(center, radius, Stroke::new(width, color.to_color32()));
}

pub fn aline(
    painter: &Painter,
    pos: Pos2,
    align: Align2,
    text: &str,
    font: egui::FontId,
    color: Color,
) {
    painter.text(pos, align, text, font, color.to_color32());
}
