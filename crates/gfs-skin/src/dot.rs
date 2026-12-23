//! 5×7 点阵字模与点阵圆盘的纯数据；绘制由各端原生完成。

/// 5×7 字模，每行 5 位（最高位是最左列）。
pub fn glyph(ch: char) -> Option<[u8; 7]> {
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

/// 是否全部字符都能用点阵字模渲染。
pub fn supports(value: &str) -> bool {
    !value.is_empty() && value.chars().all(|ch| glyph(ch).is_some())
}

/// 点阵读数在给定点径与点距下的逻辑尺寸。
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiscCell {
    Empty,
    Off,
    Red,
}

/// 9×9 点阵圆盘掩码：圆内为点，中心为红点。
pub fn disc_cell(x: i32, y: i32) -> DiscCell {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn glyphs_cover_digits_and_instrument_symbols() {
        for ch in "0123456789×:-.".chars() {
            assert!(glyph(ch).is_some(), "missing glyph {ch}");
        }
        assert!(supports("500"));
        assert!(!supports("五百"));
        assert!(!supports("1,000"));
    }

    #[test]
    fn zero_is_an_ellipse_without_a_slash() {
        let zero = glyph('0').unwrap();
        assert_eq!(zero[3], 0b10001);
    }

    #[test]
    fn dot_number_size_grows_with_digits() {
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
    }
}
