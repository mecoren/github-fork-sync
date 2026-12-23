//! 单色皮肤的 GPUI 图形绘制：5×7 点阵数字、点阵圆盘与加载点。
//!
//! 字模与圆盘掩码来自 `gfs-skin::dot`；这里只负责用 GPUI 元素绘制。

use gpui_kit::*;

use gfs_skin::dot::{DiscCell, disc_cell, dot_number_size, glyph};

use crate::theme::Palette;

pub use gfs_skin::dot::supports;

/// 5×7 点阵数字：逐字符按字模排成点阵，未亮点点亮 `off`，不支持时返回 `None`。
pub fn dot_number(value: &str, dot: f32, gap: f32, on: Hsla, off: Hsla) -> Option<AnyElement> {
    let glyphs = value.chars().map(glyph).collect::<Option<Vec<_>>>()?;
    if glyphs.is_empty() {
        return None;
    }
    let mut rows = Vec::with_capacity(7);
    for row in 0..7 {
        let mut line = div().flex().items_center().gap(px(gap * 2.));
        for bits in &glyphs {
            let mut glyph_row = div().flex().items_center().gap(px(gap)).flex_shrink_0();
            for col in 0..5 {
                let lit = bits[row] & (1 << (4 - col)) != 0;
                glyph_row = glyph_row.child(
                    div()
                        .size(px(dot))
                        .flex_shrink_0()
                        .rounded_full()
                        .bg(if lit { on } else { off }),
                );
            }
            line = line.child(glyph_row);
        }
        rows.push(line.into_any_element());
    }
    let (width, height) = dot_number_size(value, dot, gap)?;
    Some(
        div()
            .w(px(width))
            .h(px(height))
            .flex_shrink_0()
            .flex()
            .flex_col()
            .gap(px(gap))
            .children(rows)
            .into_any_element(),
    )
}

/// 全暗点阵圆盘：空态的唯一插画，中心红点是该屏唯一红色。
pub fn dot_disc(palette: &Palette, scale: f32) -> AnyElement {
    let led = 4. * scale;
    let gap = 2. * scale;
    let clear = palette.canvas.opacity(0.);
    let mut grid = div().flex().flex_col().gap(px(gap)).flex_shrink_0();
    for y in 0..9 {
        let mut row = div().flex().gap(px(gap)).flex_shrink_0();
        for x in 0..9 {
            let color = match disc_cell(x, y) {
                DiscCell::Red => palette.red,
                DiscCell::Off => palette.dot_off,
                DiscCell::Empty => clear,
            };
            row = row.child(div().size(px(led)).flex_shrink_0().rounded_full().bg(color));
        }
        grid = grid.child(row);
    }
    grid.into_any_element()
}

/// 三点加载指示：单色皮肤的轻量加载态，替代旋转环。
pub fn loading_dots(palette: &Palette) -> AnyElement {
    let mut row = div().flex().items_center().gap(px(5.));
    for alpha in [1.0_f32, 0.55, 0.25] {
        row = row.child(
            div()
                .size(px(5.))
                .rounded_full()
                .bg(palette.ink.opacity(alpha)),
        );
    }
    row.into_any_element()
}
