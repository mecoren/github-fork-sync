use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use gfs_session::menus::{MenuIcon, item_top, menu_height};

use crate::{
    app::ForkSyncApp,
    theme::{self, Palette},
};

pub use gfs_session::{TableMenu, TableMenuItem};

/// 与 Argus 菜单一致的尺寸：行高、左右内边距、图标、箭头与面板内边距。
const ROW: f32 = 30.;
const GAP: f32 = 10.;
const ICON: f32 = 16.;
const CHEVRON: f32 = 12.;
const INSET: f32 = 4.;
const WIDTH: f32 = 250.;
const SUB_GAP: f32 = 4.;

/// 打开状态的菜单层与子菜单；Argus 的 .menu 外观：4px 内边距、1px 描边、
/// 8px 圆角、不透明面板、13px 文字、30px 行高、10px 内边距与间距。
pub fn render(
    app: &ForkSyncApp,
    window: &mut Window,
    cx: &mut Context<ForkSyncApp>,
) -> Option<AnyElement> {
    let menu = app.table_menu.as_ref()?;
    let palette = Palette::current(cx);
    let viewport = window.viewport_size();
    let height = menu_height(&menu.items);
    let x = menu
        .position
        .0
        .clamp(4., (f32::from(viewport.width) - WIDTH - 4.).max(4.));
    let y = menu
        .position
        .1
        .clamp(4., (f32::from(viewport.height) - height - 4.).max(4.));

    let mut surfaces = vec![surface(&menu.items, x, y, false, &palette, cx)];
    if let Some(index) = menu.open_sub
        && let Some(parent) = menu.items.get(index)
        && !parent.children.is_empty()
    {
        let sub_height = menu_height(&parent.children);
        let sub_x = if x + WIDTH + SUB_GAP + WIDTH <= f32::from(viewport.width) {
            x + WIDTH + SUB_GAP
        } else {
            (x - WIDTH - SUB_GAP).max(4.)
        };
        let sub_y = (y + item_top(&menu.items, index))
            .clamp(4., (f32::from(viewport.height) - sub_height - 4.).max(4.));
        surfaces.push(surface(&parent.children, sub_x, sub_y, true, &palette, cx));
    }

    let layer = div()
        .id("table-menu-layer")
        .absolute()
        .left_0()
        .top_0()
        .w(viewport.width)
        .h(viewport.height)
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _, _, cx| {
                cx.stop_propagation();
                this.close_table_menu(cx);
            }),
        )
        .on_mouse_down(
            MouseButton::Right,
            cx.listener(|this, _, _, cx| {
                cx.stop_propagation();
                this.close_table_menu(cx);
            }),
        )
        .children(surfaces);
    Some(
        deferred(anchored().position(point(px(0.), px(0.))).child(layer))
            // 高于 tooltip（200）：右键后指针仍停在表头时，菜单要盖住提示层。
            .with_priority(gpui_kit::base::POPUP_PRIORITY + 200)
            .into_any_element(),
    )
}

fn surface(
    items: &[TableMenuItem],
    x: f32,
    y: f32,
    sub: bool,
    palette: &Palette,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    div()
        .id(if sub { "table-submenu" } else { "table-menu" })
        .absolute()
        .left(px(x))
        .top(px(y))
        .w(px(WIDTH))
        .flex()
        .flex_col()
        .p(px(INSET))
        .border_1()
        .border_color(palette.stroke_strong)
        .rounded(px(8.))
        .bg(Hsla {
            a: 1.,
            ..palette.flyout
        })
        .text_size(theme::font(13.))
        .line_height(relative(1.4))
        .whitespace_nowrap()
        .occlude()
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_mouse_down(MouseButton::Right, |_, _, cx| cx.stop_propagation())
        .children(
            items
                .iter()
                .enumerate()
                .map(|(index, item)| row(index, item, sub, palette, cx)),
        )
        .into_any_element()
}

fn row(
    index: usize,
    item: &TableMenuItem,
    sub: bool,
    palette: &Palette,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    if item.separator {
        return div()
            .h(px(1.))
            .mx(px(-INSET))
            .my(px(INSET))
            .flex_shrink_0()
            .bg(palette.stroke)
            .into_any_element();
    }
    let color = if item.disabled {
        palette.faint
    } else {
        palette.ink
    };
    let glyph = if item.checked {
        Some(IconName::Check)
    } else {
        item.icon.map(icon_name)
    };
    let has_children = !item.children.is_empty();
    let mut row = div()
        .id(("table-menu-row", if sub { 1000 + index } else { index }))
        .flex()
        .flex_shrink_0()
        .items_center()
        .h(px(ROW))
        .px(px(GAP))
        .gap(px(GAP))
        .rounded(px(4.))
        .text_color(color)
        .when(!item.disabled, |d| {
            d.cursor_pointer()
                .hover(move |style| style.bg(palette.hover))
        })
        .child(
            div()
                .flex()
                .flex_shrink_0()
                .size(px(ICON))
                .when_some(glyph, |d, glyph| {
                    d.child(Icon::new(glyph).size(px(ICON)).text_color(color))
                }),
        )
        .child(item.label.clone())
        .when_some(item.hint.clone(), |d, hint| {
            d.child(
                div()
                    .ml_auto()
                    .text_size(theme::font(12.))
                    .text_color(palette.faint)
                    .child(hint),
            )
        })
        .when(has_children, |d| {
            d.child(
                div().ml_auto().flex_shrink_0().child(
                    Icon::new(IconName::ChevronRight)
                        .size(px(CHEVRON))
                        .text_color(palette.faint),
                ),
            )
        });
    if !item.disabled {
        row = row
            .on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
                if *hovered {
                    this.table_menu_hover(index, sub, cx);
                }
            }))
            .on_click(cx.listener(move |this, _, window, cx| {
                this.table_menu_click(index, sub, window, cx);
            }));
    }
    row.into_any_element()
}

fn icon_name(icon: MenuIcon) -> IconName {
    match icon {
        MenuIcon::SortAscending => IconName::SortAscending,
        MenuIcon::SortDescending => IconName::SortDescending,
        MenuIcon::EyeOff => IconName::EyeOff,
        MenuIcon::MoveHorizontal => IconName::MoveHorizontal,
        MenuIcon::Columns3 => IconName::Columns3,
        MenuIcon::RotateCcw => IconName::RotateCcw,
        MenuIcon::PanelRight => IconName::PanelRight,
        MenuIcon::SquareArrowOutUpRight => IconName::SquareArrowOutUpRight,
        MenuIcon::Copy => IconName::Copy,
        MenuIcon::RefreshCw => IconName::RefreshCw,
        MenuIcon::Check => IconName::Check,
        MenuIcon::CheckCheck => IconName::CheckCheck,
        MenuIcon::GitFork => IconName::GitFork,
    }
}
