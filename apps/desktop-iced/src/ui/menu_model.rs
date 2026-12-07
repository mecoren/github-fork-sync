//! 菜单的视觉尺寸与定位；菜单内容与动作由 `gfs-state` 生成。

pub use gfs_state::{TableMenuAction, TableMenuItem};

pub type TableMenu = gfs_state::TableMenuState;

/// 与 Argus 菜单一致的尺寸：行高、左右内边距、图标、箭头与面板内边距。
pub const MENU_ROW: f32 = 30.;
pub const MENU_GAP: f32 = 10.;
pub const MENU_ICON: f32 = 16.;
pub const MENU_CHEVRON: f32 = 12.;
pub const MENU_INSET: f32 = 4.;
pub const MENU_WIDTH: f32 = 250.;
pub const MENU_SUB_GAP: f32 = 4.;

pub fn menu_height(items: &[TableMenuItem]) -> f32 {
    MENU_INSET * 2.
        + items
            .iter()
            .map(|item| {
                if item.separator {
                    1. + MENU_INSET * 2.
                } else {
                    MENU_ROW
                }
            })
            .sum::<f32>()
}

pub fn item_top(items: &[TableMenuItem], index: usize) -> f32 {
    MENU_INSET
        + items
            .iter()
            .take(index)
            .map(|item| {
                if item.separator {
                    1. + MENU_INSET * 2.
                } else {
                    MENU_ROW
                }
            })
            .sum::<f32>()
}

/// 菜单在窗口内的位置：与 GPUI 端相同的 4px 边距与方向选择。
pub fn menu_origin(menu: &TableMenu, viewport: iced::Size) -> (f32, f32) {
    let height = menu_height(&menu.items);
    let x = menu
        .position
        .0
        .clamp(4., (viewport.width - MENU_WIDTH - 4.).max(4.));
    let y = menu
        .position
        .1
        .clamp(4., (viewport.height - height - 4.).max(4.));
    (x, y)
}

pub fn submenu_origin(menu: &TableMenu, index: usize, viewport: iced::Size) -> Option<(f32, f32)> {
    let parent = menu.items.get(index)?;
    if parent.children.is_empty() {
        return None;
    }
    let (x, y) = menu_origin(menu, viewport);
    let sub_height = menu_height(&parent.children);
    let sub_x = if x + MENU_WIDTH + MENU_SUB_GAP + MENU_WIDTH <= viewport.width {
        x + MENU_WIDTH + MENU_SUB_GAP
    } else {
        (x - MENU_WIDTH - MENU_SUB_GAP).max(4.)
    };
    let sub_y =
        (y + item_top(&menu.items, index)).clamp(4., (viewport.height - sub_height - 4.).max(4.));
    Some((sub_x, sub_y))
}
