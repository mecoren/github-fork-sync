use egui::{Rect, Vec2};

/// 纵向堆叠：按 GPUI 的固定高度 + 间距逐行分配矩形，避免 egui 自动布局的
/// 隐式 spacing 让两版出现像素级偏差。
pub struct Stack {
    pub rect: Rect,
    pub y: f32,
}

impl Stack {
    pub fn new(rect: Rect) -> Self {
        Self {
            rect,
            y: rect.top(),
        }
    }

    pub fn row(&mut self, height: f32) -> Rect {
        let rect = Rect::from_min_size(
            egui::pos2(self.rect.left(), self.y),
            Vec2::new(self.rect.width(), height),
        );
        self.y += height;
        rect
    }

    pub fn gap(&mut self, gap: f32) {
        self.y += gap;
    }

    pub fn remaining(&self) -> Rect {
        Rect::from_min_max(egui::pos2(self.rect.left(), self.y), self.rect.max)
    }

    pub fn used(&self) -> f32 {
        self.y - self.rect.top()
    }
}

/// 横向排列：从左向右取固定宽度控件。
pub struct Row {
    pub rect: Rect,
    pub x: f32,
}

impl Row {
    pub fn new(rect: Rect) -> Self {
        Self {
            rect,
            x: rect.left(),
        }
    }

    pub fn take(&mut self, width: f32) -> Rect {
        let width = width.min((self.rect.right() - self.x).max(0.));
        let rect = Rect::from_min_size(
            egui::pos2(self.x, self.rect.top()),
            Vec2::new(width, self.rect.height()),
        );
        self.x += width;
        rect
    }

    pub fn gap(&mut self, gap: f32) {
        self.x += gap;
    }

    pub fn remaining(&self) -> Rect {
        Rect::from_min_max(egui::pos2(self.x, self.rect.top()), self.rect.max)
    }
}

pub fn split_equal(rect: Rect, count: usize, gap: f32) -> Vec<Rect> {
    if count == 0 {
        return Vec::new();
    }
    let total_gap = gap * (count.saturating_sub(1)) as f32;
    let width = ((rect.width() - total_gap) / count as f32).max(0.);
    (0..count)
        .map(|index| {
            Rect::from_min_size(
                egui::pos2(rect.left() + index as f32 * (width + gap), rect.top()),
                Vec2::new(width, rect.height()),
            )
        })
        .collect()
}

pub fn inset(rect: Rect, left: f32, top: f32, right: f32, bottom: f32) -> Rect {
    Rect::from_min_max(
        egui::pos2(rect.left() + left, rect.top() + top),
        egui::pos2(rect.right() - right, rect.bottom() - bottom),
    )
}

pub fn center_x(rect: Rect) -> f32 {
    rect.left() + rect.width() / 2.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stack_allocates_exact_rows() {
        let rect = Rect::from_min_size(egui::pos2(10., 20.), Vec2::new(100., 200.));
        let mut stack = Stack::new(rect);
        assert_eq!(stack.row(30.).bottom(), 50.);
        stack.gap(4.);
        let next = stack.row(36.);
        assert_eq!(next.top(), 54.);
        assert_eq!(next.bottom(), 90.);
    }

    #[test]
    fn split_equal_leaves_exact_gaps() {
        let rect = Rect::from_min_size(egui::pos2(0., 0.), Vec2::new(310., 10.));
        let parts = split_equal(rect, 3, 5.);
        assert!((parts[0].width() - 100.).abs() < 1e-4);
        assert!((parts[1].left() - 105.).abs() < 1e-4);
        assert!((parts[2].right() - 310.).abs() < 1e-4);
    }
}
