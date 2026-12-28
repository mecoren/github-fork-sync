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

/// 菜单尺寸：行高、左右内边距、图标、箭头与面板内边距。
const ROW: f32 = 30.;
const GAP: f32 = 10.;
const ICON: f32 = 16.;
const CHEVRON: f32 = 12.;
const INSET: f32 = 4.;
const WIDTH: f32 = 250.;
const SUB_GAP: f32 = 4.;

/// 下拉菜单的来源：链接“打开方式”或设置页皮肤选择。
pub enum LinkMenuMode {
    /// `Some(url)` 表示右键打开链接；`None` 表示在设置页选默认浏览器。
    Browser(Option<String>),
    /// 在设置页切换皮肤。
    Skin,
}

/// 下拉菜单：位置与要打开的内容。
pub struct LinkMenu {
    pub mode: LinkMenuMode,
    pub position: (f32, f32),
    /// 下拉选择器触发按钮的窗口坐标；有值时菜单贴按钮展开而不是贴指针。
    pub anchor: Option<Bounds<Pixels>>,
}

/// 同一个面板样式承担三种菜单：表格右键菜单、链接“打开方式”与皮肤列表。
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Table,
    Link,
    Skin,
}

/// 打开状态的菜单层与子菜单：surface-1 不透明面板、hairline 描边、
/// 12px 圆角、30px 行高、6px 行圆角、13px 文字。
pub fn render(
    app: &ForkSyncApp,
    window: &mut Window,
    cx: &mut Context<ForkSyncApp>,
) -> Option<AnyElement> {
    let palette = Palette::current(cx);
    let size = window.viewport_size();
    let viewport = (f32::from(size.width), f32::from(size.height));
    // 两个菜单互斥：同时存在时链接菜单优先，它总是最后打开的那个。
    let (surfaces, layer_id) = match (app.link_menu.as_ref(), app.table_menu.as_ref()) {
        (Some(menu), _) => {
            let (items, kind, layer_id) = match &menu.mode {
                LinkMenuMode::Browser(_) => (browser_items(app), Kind::Link, "link-menu-layer"),
                LinkMenuMode::Skin => (skin_items(app), Kind::Skin, "skin-menu-layer"),
            };
            let height = menu_height(&items);
            let (x, y) = match menu.anchor {
                Some(bounds) => place_below(bounds, height, viewport),
                None => place(menu.position, height, viewport),
            };
            (
                vec![surface(&items, x, y, false, kind, &palette, cx)],
                layer_id,
            )
        }
        (None, Some(menu)) => {
            let (x, y) = place(menu.position, menu_height(&menu.items), viewport);
            let mut surfaces = vec![surface(&menu.items, x, y, false, Kind::Table, &palette, cx)];
            if let Some(index) = menu.open_sub
                && let Some(parent) = menu.items.get(index)
                && !parent.children.is_empty()
            {
                let sub_height = menu_height(&parent.children);
                let sub_x = if x + WIDTH + SUB_GAP + WIDTH <= viewport.0 {
                    x + WIDTH + SUB_GAP
                } else {
                    (x - WIDTH - SUB_GAP).max(4.)
                };
                let sub_y = (y + item_top(&menu.items, index))
                    .clamp(4., (viewport.1 - sub_height - 4.).max(4.));
                surfaces.push(surface(
                    &parent.children,
                    sub_x,
                    sub_y,
                    true,
                    Kind::Table,
                    &palette,
                    cx,
                ));
            }
            (surfaces, "table-menu-layer")
        }
        (None, None) => return None,
    };

    let layer = div()
        .id(layer_id)
        .absolute()
        .left_0()
        .top_0()
        .w(px(viewport.0))
        .h(px(viewport.1))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _, _, cx| {
                cx.stop_propagation();
                this.close_menus(cx);
            }),
        )
        .on_mouse_down(
            MouseButton::Right,
            cx.listener(|this, _, _, cx| {
                cx.stop_propagation();
                this.close_menus(cx);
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

/// 菜单面板贴边：默认在指针右侧展开，放不下时向上/向左收。
fn place(position: (f32, f32), height: f32, viewport: (f32, f32)) -> (f32, f32) {
    let x = position.0.clamp(4., (viewport.0 - WIDTH - 4.).max(4.));
    let y = position.1.clamp(4., (viewport.1 - height - 4.).max(4.));
    (x, y)
}

/// 下拉菜单：右缘与触发按钮对齐，默认贴在按钮下方展开；下方放不下时翻到按钮上方。
fn place_below(bounds: Bounds<Pixels>, height: f32, viewport: (f32, f32)) -> (f32, f32) {
    const GAP: f32 = 4.;
    let x = (f32::from(bounds.right()) - WIDTH).clamp(4., (viewport.0 - WIDTH - 4.).max(4.));
    let below = f32::from(bounds.bottom()) + GAP;
    let y = if below + height <= viewport.1 - 4. {
        below
    } else {
        (f32::from(bounds.top()) - GAP - height).max(4.)
    };
    (x, y)
}

/// 浏览器菜单：第一项是系统默认，其后按探测顺序列出已安装浏览器。
fn browser_items(app: &ForkSyncApp) -> Vec<TableMenuItem> {
    let configured = app.settings.value.open_browser.as_deref();
    let mut items = vec![checked_item(
        "系统默认浏览器".to_owned(),
        configured.is_none(),
    )];
    items.extend(app.browsers.iter().map(|browser| {
        checked_item(
            browser.name.clone(),
            configured == Some(browser.exe.as_str()),
        )
    }));
    items
}

/// 皮肤菜单：按共享注册表顺序列出皮肤，当前皮肤打勾。
fn skin_items(app: &ForkSyncApp) -> Vec<TableMenuItem> {
    let current = app.settings.value.skin.as_str();
    gfs_skin::skins()
        .iter()
        .map(|spec| checked_item(spec.name.to_owned(), spec.id == current))
        .collect()
}

/// 勾选菜单的纯展示行：点击后由 `ForkSyncApp` 按索引处理。
fn checked_item(label: String, checked: bool) -> TableMenuItem {
    TableMenuItem {
        label,
        icon: None,
        checked,
        disabled: false,
        separator: false,
        hint: None,
        children: Vec::new(),
        action: None,
    }
}

fn surface(
    items: &[TableMenuItem],
    x: f32,
    y: f32,
    sub: bool,
    kind: Kind,
    palette: &Palette,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let id = match (sub, kind) {
        (true, _) => "table-submenu",
        (false, Kind::Table) => "table-menu",
        (false, Kind::Link) => "link-menu",
        (false, Kind::Skin) => "skin-menu",
    };
    let glass = palette.glass_effect;
    let figma_skin = palette.figma;
    let figma = figma_skin.is_some();
    let framework = palette.framework.is_some();
    let feishu = palette.feishu;
    let teenage = palette.teenage.is_some();
    let nomos = palette.nomos;
    let ikea = palette.ikea;
    let monzo = palette.monzo;
    let surface = if let Some(p) = palette.procreate {
        p.panel
    } else if palette.tailscale.is_some() {
        palette.surface1
    } else if palette.amie.is_some() {
        palette.components.menu_bg
    } else if let Some(rm) = palette.remarkable {
        rm.sheet
    } else if glass
        || figma
        || framework
        || feishu.is_some()
        || teenage
        || nomos.is_some()
        || ikea.is_some()
        || monzo.is_some()
        || palette.playdate.is_some()
    {
        if let Some(skin) = nomos {
            skin.frosted
        } else {
            palette.components.menu_bg
        }
    } else if palette.shape.flat {
        palette.flyout
    } else {
        palette.surface1
    };
    let border_color = if let Some(p) = palette.procreate {
        p.hair
    } else if let Some(ts) = palette.tailscale {
        ts.edge
    } else if palette.amie.is_some() {
        palette.hairline
    } else if palette.monzo.is_some() {
        palette.canvas.opacity(0.)
    } else if palette.remarkable.is_some() {
        palette.hairline
    } else if glass {
        palette.glass_rim_bottom
    } else if let Some(skin) = feishu {
        skin.card_border
    } else if let Some(skin) = nomos {
        skin.rule
    } else if let Some(skin) = ikea {
        skin.ink
    } else if figma || framework || teenage || palette.playdate.is_some() {
        palette.hairline
    } else {
        palette.hairline_strong
    };
    let mut panel = div()
        .id(id)
        .absolute()
        .left(px(x))
        .top(px(y))
        .w(px(WIDTH))
        .flex()
        .flex_col()
        .p(px(INSET))
        .border_1()
        .border_color(border_color)
        .when(ikea.is_some(), |this| this.border_2())
        .when(palette.playdate.is_some(), |this| this.border_2())
        .rounded(px(palette.shape.menu_radius))
        .bg(surface)
        .when_some(palette.procreate, |this, skin| {
            this.shadow(skin.float_shadow())
        })
        .when_some(palette.tailscale, |this, skin| {
            this.shadow(skin.float_shadow())
        })
        .when_some(monzo, |this, skin| this.shadow(skin.float_shadow()))
        .when(palette.remarkable.is_some(), |this| {
            this.shadow(palette.remarkable.expect("remarkable menu").paper_shadow())
        })
        .when(palette.amie.is_some(), |this| {
            this.shadow(crate::ui::amie::card_shadow(palette))
        })
        .when_some(feishu, |this, skin| this.shadow(skin.float_shadow()))
        .when(figma, |this| {
            this.shadow(figma_skin.expect("figma menu").float_shadow())
        })
        .when(framework, |this| {
            this.shadow(palette.framework.expect("framework menu").contact_shadow())
        })
        .when(
            !palette.shape.flat
                && !figma
                && !framework
                && feishu.is_none()
                && palette.amie.is_none()
                && palette.procreate.is_none()
                && palette.tailscale.is_none(),
            |this| this.shadow_lg(),
        )
        .when(palette.procreate.is_some(), |this| {
            this.font_family(crate::ui::procreate::sans())
        })
        .text_size(theme::font(13.))
        .line_height(relative(1.4))
        .whitespace_nowrap()
        .occlude()
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_mouse_down(MouseButton::Right, |_, _, cx| cx.stop_propagation());
    if glass {
        panel = panel.border_color(palette.glass_rim_bottom).shadow(vec![
            BoxShadow::new(px(0.), px(8.), palette.shadow_strong).blur_radius(px(24.)),
            BoxShadow {
                color: palette.glass_rim_top,
                offset: point(px(0.), px(1.)),
                blur_radius: px(0.),
                spread_radius: px(0.),
                inset: true,
            },
        ]);
    }
    panel
        .children(
            items
                .iter()
                .enumerate()
                .map(|(index, item)| row(index, item, sub, kind, palette, cx)),
        )
        .into_any_element()
}

fn row(
    index: usize,
    item: &TableMenuItem,
    sub: bool,
    kind: Kind,
    palette: &Palette,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    if item.separator {
        return div()
            .h(px(1.))
            .mx(px(-INSET))
            .my(px(4.))
            .flex_shrink_0()
            .bg(palette.hairline)
            .into_any_element();
    }
    let figma = palette.figma.is_some();
    let framework = palette.framework.is_some();
    let feishu = palette.feishu.is_some();
    let teenage = palette.teenage.is_some();
    let nomos = palette.nomos;
    let nomos_checked = nomos.is_some() && item.checked;
    let remarkable_checked = palette.remarkable.is_some() && item.checked;
    let ikea = palette.ikea;
    let monzo = palette.monzo;
    let procreate = palette.procreate;
    let tailscale = palette.tailscale;
    let color = if palette.amie.is_some() {
        palette.ink
    } else if item.disabled {
        palette.ink3
    } else if figma
        || framework
        || feishu
        || teenage
        || nomos.is_some()
        || ikea.is_some()
        || monzo.is_some()
        || palette.remarkable.is_some()
        || palette.playdate.is_some()
        || tailscale.is_some()
    {
        palette.ink
    } else {
        palette.ink2
    };
    let color = if procreate.is_some() && item.checked {
        palette.components.nav_selected_fg
    } else if let Some(ts) = tailscale
        && item.checked
    {
        ts.blue_ink
    } else {
        color
    };
    let glyph = if item.checked && !nomos_checked && !remarkable_checked {
        Some(IconName::Check)
    } else {
        item.icon.map(icon_name)
    };
    let has_children = !item.children.is_empty();
    let row_id = match kind {
        Kind::Link => "link-menu-row",
        Kind::Skin => "skin-menu-row",
        Kind::Table => "table-menu-row",
    };
    let hover_bg = if palette.amie.is_some()
        || palette.glass_effect
        || figma
        || framework
        || feishu
        || teenage
        || ikea.is_some()
        || monzo.is_some()
        || palette.remarkable.is_some()
        || palette.playdate.is_some()
        || procreate.is_some()
        || tailscale.is_some()
    {
        palette.components.menu_hover
    } else if palette.shape.flat {
        palette.surface1
    } else {
        palette.surface2
    };
    let mut row = div()
        .id((row_id, if sub { 1000 + index } else { index }))
        .flex()
        .flex_shrink_0()
        .items_center()
        .h(px(ROW))
        .px(px(8.))
        .gap(px(GAP))
        .rounded(px(palette.shape.menu_item_radius))
        .text_color(color)
        .when(procreate.is_some() && item.checked, |this| {
            this.bg(palette.components.nav_selected_bg)
        })
        .when(tailscale.is_some() && item.checked, |this| {
            this.bg(palette.components.nav_selected_bg)
        })
        .when(
            palette.glass_effect || procreate.is_some() || tailscale.is_some(),
            |this| {
                this.font_weight(
                    if palette.glass_effect
                        || ((procreate.is_some() || tailscale.is_some()) && item.checked)
                    {
                        FontWeight::MEDIUM
                    } else {
                        FontWeight::NORMAL
                    },
                )
            },
        )
        .when(!item.disabled, |d| {
            let d = d.cursor_pointer();
            if (procreate.is_some() || tailscale.is_some()) && item.checked {
                d
            } else {
                d.hover(move |style| style.bg(hover_bg).text_color(palette.ink))
            }
        })
        .child(
            div()
                .flex()
                .flex_shrink_0()
                .size(px(ICON))
                .when(remarkable_checked, |d| {
                    // 纸墨当前项：一颗小墨点代替勾选图标。
                    d.flex()
                        .items_center()
                        .justify_center()
                        .child(div().size(px(5.)).rounded_full().bg(palette.ink))
                })
                .when(nomos_checked, |d| {
                    // Nomos 当前项：用 2pt × 12 蓝钢短针代替勾选图标。
                    d.flex().items_center().child(
                        div()
                            .w(px(2.))
                            .h(px(12.))
                            .bg(nomos.map_or(palette.accent, |skin| skin.blue)),
                    )
                })
                .when_some(glyph, |d, glyph| {
                    let glyph_color = if feishu && item.checked {
                        palette.accent_ink
                    } else if (monzo.is_some() || procreate.is_some()) && item.checked {
                        palette.components.nav_selected_fg
                    } else if let Some(ts) = tailscale
                        && item.checked
                    {
                        ts.blue_ink
                    } else if ikea.is_some() && item.checked {
                        ikea.map_or(palette.accent_ink, |skin| skin.blue)
                    } else {
                        color
                    };
                    d.child(Icon::new(glyph).size(px(ICON)).text_color(glyph_color))
                }),
        )
        .child(item.label.clone())
        .when_some(item.hint.clone(), |d, hint| {
            d.child(
                div()
                    .ml_auto()
                    .when(figma || framework, |this| {
                        this.font_family(theme::mono()).text_size(theme::font(11.))
                    })
                    .when(!figma && !framework, |this| {
                        this.text_size(theme::font(12.))
                    })
                    .text_color(palette.ink3)
                    .child(hint),
            )
        })
        .when(has_children, |d| {
            d.child(
                div().ml_auto().flex_shrink_0().child(
                    Icon::new(IconName::ChevronRight)
                        .size(px(CHEVRON))
                        .text_color(palette.ink3),
                ),
            )
        });
    if !item.disabled {
        // 链接菜单是平铺列表，没有子菜单，不需要悬停展开。
        if kind == Kind::Table {
            row = row.on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
                if *hovered {
                    this.table_menu_hover(index, sub, cx);
                }
            }));
        }
        row = row.on_click(cx.listener(move |this, _, window, cx| match kind {
            Kind::Table => this.table_menu_click(index, sub, window, cx),
            Kind::Link => this.browser_menu_click(index, cx),
            Kind::Skin => this.skin_menu_click(index, window, cx),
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
