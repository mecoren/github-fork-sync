//! 表头/行右键菜单：250px 面板、34px 行高、18pt 连续圆角，子菜单左右翻转并夹在窗口内。

use rune::{El, col, el, icon, row, text};

use crate::{app::ForkSyncApp, icons, theme::TextStyles};

const ROW: f32 = 34.;
const GAP: f32 = 10.;
const ICON: f32 = 16.;
const CHEVRON: f32 = 12.;
const INSET: f32 = 6.;
const WIDTH: f32 = 250.;
const SUB_GAP: f32 = 6.;

pub fn render(app: &ForkSyncApp, styles: &TextStyles) -> Option<El> {
    let menu = app.state.table_menu.as_ref()?;
    let viewport = app.window_size.get();
    let height = menu_height(&menu.items);
    let x = menu
        .position
        .0
        .clamp(4., (viewport[0] - WIDTH - 4.).max(4.));
    let y = menu
        .position
        .1
        .clamp(4., (viewport[1] - height - 4.).max(4.));

    let mut layer = el()
        .key("table-menu-layer")
        .pin(Some(0.), Some(0.), Some(0.), Some(0.))
        .on_press(|app: &mut ForkSyncApp| app.state.close_table_menu());
    layer = layer.child(surface(styles, &menu.items, x, y, false));

    if let Some(index) = menu.open_sub
        && let Some(parent) = menu.items.get(index)
        && !parent.children.is_empty()
    {
        let sub_height = menu_height(&parent.children);
        let sub_x = if x + WIDTH + SUB_GAP + WIDTH <= viewport[0] {
            x + WIDTH + SUB_GAP
        } else {
            (x - WIDTH - SUB_GAP).max(4.)
        };
        let sub_y =
            (y + item_top(&menu.items, index)).clamp(4., (viewport[1] - sub_height - 4.).max(4.));
        layer = layer.child(surface(styles, &parent.children, sub_x, sub_y, true));
    }
    Some(layer)
}

fn surface(
    styles: &TextStyles,
    items: &[gfs_state::TableMenuItem],
    x: f32,
    y: f32,
    sub: bool,
) -> El {
    let p = styles.state.palette;
    let mut panel = col()
        .key(if sub { "table-submenu" } else { "table-menu" })
        .pin(Some(x), Some(y), None, None)
        .w(WIDTH)
        .padding(INSET)
        .border(1., p.stroke)
        .radius(18.)
        .continuous_corners()
        .fill(p.flyout_opaque())
        .shadow(10., 32., p.shadow_strong);
    for (index, item) in items.iter().enumerate() {
        panel = panel.child(menu_row(styles, index, item, sub));
    }
    panel
}

fn menu_row(styles: &TextStyles, index: usize, item: &gfs_state::TableMenuItem, sub: bool) -> El {
    let p = styles.state.palette;
    if item.separator {
        return el()
            .key(format!("menu-sep:{sub}:{index}"))
            .h(1.)
            .mx(-INSET)
            .my(4.)
            .fill(p.hair);
    }
    let color = if item.disabled { p.faint } else { p.ink };
    let glyph = if item.checked {
        Some(&icons::CHECK)
    } else {
        item.icon.map(icons::from_menu_icon)
    };
    let has_children = !item.children.is_empty();
    let mut item_row = row()
        .key(format!("menu-row:{sub}:{index}"))
        .h(ROW)
        .px(GAP)
        .gap(GAP)
        .center_y()
        .radius(10.)
        .continuous_corners()
        .on_hover(move |app: &mut ForkSyncApp| app.state.table_menu_hover(index, sub))
        .on_press(move |app: &mut ForkSyncApp| app.state.table_menu_click(index, sub))
        .child(
            // 图标列保持 16px 宽，没有图标时也占位。
            el().w(ICON).h(ICON).child(match glyph {
                Some(glyph) => icon(glyph, ICON).color(if item.checked { p.ink } else { color }),
                None => el(),
            }),
        )
        .child(
            text(item.label.clone())
                .font(styles.medium(13.))
                .color(color),
        );
    if item.hint.is_some() || has_children {
        item_row = item_row.child(el().grow(1.));
    }
    if let Some(hint) = &item.hint {
        item_row = item_row.child(text(hint.clone()).font(styles.plain(12.)).color(p.faint));
    }
    if has_children {
        item_row = item_row.child(icon(&icons::CHEVRON_RIGHT, CHEVRON).color(p.faint));
    }
    if !item.disabled {
        item_row = item_row.cursor(rune::Cursor::Pointer).hover_fill(p.hover);
    }
    item_row
}

pub fn menu_height(items: &[gfs_state::TableMenuItem]) -> f32 {
    INSET * 2.
        + items
            .iter()
            .map(|item| if item.separator { 1. + 8. } else { ROW })
            .sum::<f32>()
}

pub fn item_top(items: &[gfs_state::TableMenuItem], index: usize) -> f32 {
    INSET
        + items
            .iter()
            .take(index)
            .map(|item| if item.separator { 1. + 8. } else { ROW })
            .sum::<f32>()
}
