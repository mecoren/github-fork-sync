//! 单色皮肤的图形语言：5×7 点阵数字、点阵圆盘与加载点。
//!
//! 字模与圆盘掩码沿用 `apps/multi-nsh` 已落地的 Nothing-inspired 基准：
//! 只画点，不用字体或图片；未点亮保留在点阵里，让读数像一块透出 LED 的面板。

use gpui_kit::*;

use crate::theme::Palette;

/// 5×7 字模，每行 5 位（最高位是最左列）。
fn glyph(ch: char) -> Option<[u8; 7]> {
    let rows = match ch {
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
        '×' | 'x' | 'X' => [
            0b00000, 0b10001, 0b01010, 0b00100, 0b01010, 0b10001, 0b00000,
        ],
        ':' => [
            0b00000, 0b00100, 0b00000, 0b00000, 0b00000, 0b00100, 0b00000,
        ],
        '-' => [
            0b00000, 0b00000, 0b00000, 0b11111, 0b00000, 0b00000, 0b00000,
        ],
        '.' => [
            0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b00100,
        ],
        _ => return None,
    };
    Some(rows)
}

/// 是否全部字符都能用点阵字模渲染；不支持的字符由调用方回退到文本。
pub fn supports(value: &str) -> bool {
    !value.is_empty() && value.chars().all(|ch| glyph(ch).is_some())
}

/// 点阵读数在给定点径与点距下的逻辑尺寸；调用方可用它选择档位或回退文本。
pub fn dot_number_size(value: &str, dot: f32, gap: f32) -> Option<(f32, f32)> {
    if !supports(value) {
        return None;
    }
    let count = value.chars().count() as f32;
    let glyph_width = 5. * dot + 4. * gap;
    let width = count * glyph_width + (count - 1.) * gap * 2.;
    let height = 7. * dot + 6. * gap;
    Some((width, height))
}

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DiscCell {
    Empty,
    Off,
    Red,
}

/// 9×9 圆盘掩码：只在圆内画未亮点，中心一颗红点。
fn disc_cell(x: i32, y: i32) -> DiscCell {
    let dx = x - 4;
    let dy = y - 4;
    if dx * dx + dy * dy > 18 {
        DiscCell::Empty
    } else if dx == 0 && dy == 0 {
        DiscCell::Red
    } else {
        DiscCell::Off
    }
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

#[cfg(test)]
mod tests {
    use super::{DiscCell, disc_cell, dot_number_size, glyph, supports};

    #[test]
    fn glyphs_cover_digits_and_instrument_symbols() {
        for ch in "0123456789×:-.".chars() {
            assert!(glyph(ch).is_some(), "missing glyph {ch}");
        }
        assert!(supports("500"));
        assert!(supports("3×8"));
        assert!(!supports("五百"));
        assert!(!supports("1,000"));
    }

    #[test]
    fn zero_is_an_ellipse_without_a_slash() {
        let zero = glyph('0').unwrap();
        assert_eq!(zero[3], 0b10001);
        for row in zero {
            assert!(row <= 0b11111);
        }
    }

    #[test]
    fn dot_number_size_grows_with_digits_and_returns_none_for_unsupported() {
        let one = dot_number_size("1", 4., 1.5).unwrap();
        let three = dot_number_size("123", 4., 1.5).unwrap();
        assert!(three.0 > one.0);
        assert_eq!(three.1, one.1);
        assert!(dot_number_size("1,000", 4., 1.5).is_none());
    }

    #[test]
    fn disc_mask_has_sixty_one_lit_cells_and_a_red_center() {
        let mut lit = 0;
        for y in 0..9 {
            for x in 0..9 {
                if disc_cell(x, y) != DiscCell::Empty {
                    lit += 1;
                }
            }
        }
        assert_eq!(lit, 61);
        assert_eq!(disc_cell(4, 4), DiscCell::Red);
        assert_eq!(disc_cell(0, 0), DiscCell::Empty);
        assert_eq!(disc_cell(4, 2), DiscCell::Off);
    }
}
