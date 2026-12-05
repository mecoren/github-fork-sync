use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use time::OffsetDateTime;

use gfs_model::{RepoRow, RepoStatus, SortKey};
use gfs_settings::REPO_COLUMN_KEYS;

use crate::{
    app::ForkSyncApp,
    theme::{self, Palette},
    ui::repo_table::{cell_text, column_label, repo_details_text, sort_key_for},
};

/// 与 Argus 菜单一致的尺寸：行高、左右内边距、图标、箭头与面板内边距。
const ROW: f32 = 30.;
const GAP: f32 = 10.;
const ICON: f32 = 16.;
const CHEVRON: f32 = 12.;
const INSET: f32 = 4.;
const WIDTH: f32 = 250.;
const SUB_GAP: f32 = 4.;

#[derive(Clone)]
pub enum TableMenuAction {
    ShowDetail(u64),
    OpenUrl(String),
    Copy(String),
    Check(u64),
    ToggleSync { id: u64, checked: bool },
    Sync(u64),
    SelectAll(bool),
    Sort { key: SortKey, descending: bool },
    ToggleColumn(String),
    FitColumn(String),
    SetAutoWidth(bool),
    ToggleFullWidth,
    ResetColumns,
}

#[derive(Clone)]
pub struct TableMenuItem {
    pub label: SharedString,
    pub icon: Option<IconName>,
    pub checked: bool,
    pub disabled: bool,
    pub separator: bool,
    pub hint: Option<SharedString>,
    pub children: Vec<TableMenuItem>,
    pub action: Option<TableMenuAction>,
}

impl TableMenuItem {
    pub fn action(label: impl Into<SharedString>, action: TableMenuAction) -> Self {
        Self {
            label: label.into(),
            icon: None,
            checked: false,
            disabled: false,
            separator: false,
            hint: None,
            children: Vec::new(),
            action: Some(action),
        }
    }

    /// 只作为子菜单入口的分组项。
    pub fn group(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            icon: None,
            checked: false,
            disabled: false,
            separator: false,
            hint: None,
            children: Vec::new(),
            action: None,
        }
    }

    pub fn separator() -> Self {
        Self {
            label: SharedString::default(),
            icon: None,
            checked: false,
            disabled: false,
            separator: true,
            hint: None,
            children: Vec::new(),
            action: None,
        }
    }

    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn children(mut self, children: Vec<Self>) -> Self {
        self.children = children;
        self
    }
}

pub struct TableMenu {
    pub items: Vec<TableMenuItem>,
    pub position: Point<Pixels>,
    pub open_sub: Option<usize>,
}

/// 表头右键菜单：排序、隐藏、列宽自适应、选择列、自动宽度、全宽与重置。
pub fn header_items(app: &ForkSyncApp, key: &str) -> Vec<TableMenuItem> {
    use TableMenuAction::*;
    let layout = &app.settings.value.repo_table;
    let mut items = Vec::new();
    if let Some(sort) = sort_key_for(key) {
        items.push(
            TableMenuItem::action(
                "升序排列",
                Sort {
                    key: sort,
                    descending: false,
                },
            )
            .icon(IconName::SortAscending),
        );
        items.push(
            TableMenuItem::action(
                "降序排列",
                Sort {
                    key: sort,
                    descending: true,
                },
            )
            .icon(IconName::SortDescending),
        );
        items.push(TableMenuItem::separator());
    }
    items.push(
        TableMenuItem::action(
            format!("隐藏“{}”列", column_label(key)),
            ToggleColumn(key.to_owned()),
        )
        .icon(IconName::EyeOff)
        .disabled(key == "name"),
    );
    items.push(
        TableMenuItem::action("自动调整此列宽度", FitColumn(key.to_owned()))
            .icon(IconName::MoveHorizontal),
    );
    items.push(TableMenuItem::separator());

    let columns = REPO_COLUMN_KEYS
        .iter()
        .map(|column| {
            TableMenuItem::action(column_label(column), ToggleColumn((*column).to_owned()))
                .checked(!layout.is_hidden(column))
                .disabled(*column == "name")
        })
        .collect();
    items.push(
        TableMenuItem::group("选择列...")
            .icon(IconName::Columns3)
            .children(columns),
    );
    items.push(
        TableMenuItem::action("自动宽度", SetAutoWidth(!layout.auto_width))
            .checked(layout.auto_width),
    );
    items.push(
        TableMenuItem::action("全宽", ToggleFullWidth)
            .checked(layout.full_width)
            .disabled(!layout.auto_width),
    );
    items.push(TableMenuItem::action("恢复默认列", ResetColumns).icon(IconName::RotateCcw));
    items
}

/// 行右键菜单：详情、打开、复制子菜单、检查、同步与批量勾选。
pub fn row_items(
    app: &ForkSyncApp,
    row: &RepoRow,
    column: Option<&str>,
    status: Option<&RepoStatus>,
) -> Vec<TableMenuItem> {
    use TableMenuAction::*;
    let id = row.id;
    let sync_selected = app.is_sync_selected(id);
    let mut items = vec![
        TableMenuItem::action("查看详情", ShowDetail(id))
            .icon(IconName::PanelRight)
            .checked(app.detail_id == Some(id)),
        TableMenuItem::action("在浏览器中打开", OpenUrl(row.html_url.to_string()))
            .icon(IconName::SquareArrowOutUpRight),
        TableMenuItem::separator(),
    ];

    let mut copies = vec![
        copy_item("仓库名称", row.name.to_string()),
        copy_item("完整名称", row.full_name.to_string()),
        copy_item("仓库地址", row.html_url.to_string()),
    ];
    if !row.description.is_empty() {
        copies.push(copy_item("描述", row.description.to_string()));
    }
    if let Some(homepage) = &row.homepage {
        copies.push(copy_item("主页", homepage.to_string()));
    }
    if let Some((label, text)) =
        column.and_then(|key| cell_text(row, key, OffsetDateTime::now_utc(), status))
        && !text.is_empty()
    {
        copies.push(copy_item(format!("当前列（{label}）"), text));
    }
    copies.push(TableMenuItem::separator());
    copies.push(copy_item("全部信息", repo_details_text(row, status)));
    items.push(
        TableMenuItem::group("复制")
            .icon(IconName::Copy)
            .children(copies),
    );
    items.push(TableMenuItem::separator());

    items.push(
        TableMenuItem::action("检查状态", Check(id))
            .icon(IconName::RefreshCw)
            .disabled(app.checking || app.syncing),
    );
    items.push(
        TableMenuItem::action(
            if sync_selected {
                "移出同步选择"
            } else {
                "加入同步选择"
            },
            ToggleSync {
                id,
                checked: !sync_selected,
            },
        )
        .icon(IconName::Check)
        .checked(sync_selected)
        .disabled(!row.fork),
    );
    items.push(
        TableMenuItem::action("同步此仓库", Sync(id))
            .icon(IconName::GitFork)
            .disabled(!row.fork || app.checking || app.syncing),
    );
    items.push(TableMenuItem::separator());
    let all_selected = app.all_visible_selected();
    items.push(
        TableMenuItem::action("全选当前结果", SelectAll(!all_selected))
            .icon(IconName::CheckCheck)
            .checked(all_selected)
            .disabled(app.view.is_empty()),
    );
    items.push(
        TableMenuItem::action("清除当前结果的勾选", SelectAll(false))
            .icon(IconName::CheckCheck)
            .disabled(app.sync_selected.is_empty()),
    );
    items
}

fn copy_item(label: impl Into<SharedString>, text: String) -> TableMenuItem {
    let label: SharedString = label.into();
    TableMenuItem::action(label, TableMenuAction::Copy(text))
}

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
    let x = f32::from(menu.position.x).clamp(4., (f32::from(viewport.width) - WIDTH - 4.).max(4.));
    let y =
        f32::from(menu.position.y).clamp(4., (f32::from(viewport.height) - height - 4.).max(4.));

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

fn menu_height(items: &[TableMenuItem]) -> f32 {
    INSET * 2.
        + items
            .iter()
            .map(|item| if item.separator { 1. + INSET * 2. } else { ROW })
            .sum::<f32>()
}

fn item_top(items: &[TableMenuItem], index: usize) -> f32 {
    INSET
        + items
            .iter()
            .take(index)
            .map(|item| if item.separator { 1. + INSET * 2. } else { ROW })
            .sum::<f32>()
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
        item.icon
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
