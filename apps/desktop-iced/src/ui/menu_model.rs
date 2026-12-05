use iced::Point;
use time::OffsetDateTime;

use gfs_model::{RepoRow, RepoStatus, SortKey};
use gfs_settings::REPO_COLUMN_KEYS;

use crate::{
    app::App,
    icons::Icon,
    table_model::{cell_text, column_label, repo_details_text, sort_key_for},
};

/// 与 Argus 菜单一致的尺寸：行高、左右内边距、图标、箭头与面板内边距。
pub const MENU_ROW: f32 = 30.;
pub const MENU_GAP: f32 = 10.;
pub const MENU_ICON: f32 = 16.;
pub const MENU_CHEVRON: f32 = 12.;
pub const MENU_INSET: f32 = 4.;
pub const MENU_WIDTH: f32 = 250.;
pub const MENU_SUB_GAP: f32 = 4.;

#[derive(Clone, Debug, PartialEq)]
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

#[derive(Clone, Debug)]
pub struct TableMenuItem {
    pub label: String,
    pub icon: Option<Icon>,
    pub checked: bool,
    pub disabled: bool,
    pub separator: bool,
    pub hint: Option<String>,
    pub children: Vec<TableMenuItem>,
    pub action: Option<TableMenuAction>,
}

impl TableMenuItem {
    pub fn action(label: impl Into<String>, action: TableMenuAction) -> Self {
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

    pub fn group(label: impl Into<String>) -> Self {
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
            label: String::new(),
            icon: None,
            checked: false,
            disabled: false,
            separator: true,
            hint: None,
            children: Vec::new(),
            action: None,
        }
    }

    pub fn icon(mut self, icon: Icon) -> Self {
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

#[derive(Clone, Debug)]
pub struct TableMenu {
    pub items: Vec<TableMenuItem>,
    pub position: Point,
    pub open_sub: Option<usize>,
}

/// 表头右键菜单：排序、隐藏、列宽自适应、选择列、自动宽度、全宽与重置。
pub fn header_items(app: &App, key: &str) -> Vec<TableMenuItem> {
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
            .icon(Icon::SortAscending),
        );
        items.push(
            TableMenuItem::action(
                "降序排列",
                Sort {
                    key: sort,
                    descending: true,
                },
            )
            .icon(Icon::SortDescending),
        );
        items.push(TableMenuItem::separator());
    }
    items.push(
        TableMenuItem::action(
            format!("隐藏“{}”列", column_label(key)),
            ToggleColumn(key.to_owned()),
        )
        .icon(Icon::EyeOff)
        .disabled(key == "name"),
    );
    items.push(
        TableMenuItem::action("自动调整此列宽度", FitColumn(key.to_owned()))
            .icon(Icon::MoveHorizontal),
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
            .icon(Icon::Columns3)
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
    items.push(TableMenuItem::action("恢复默认列", ResetColumns).icon(Icon::RotateCcw));
    items
}

/// 行右键菜单：详情、打开、复制子菜单、检查、同步与批量勾选。
pub fn row_items(
    app: &App,
    row: &RepoRow,
    column: Option<&str>,
    status: Option<&RepoStatus>,
) -> Vec<TableMenuItem> {
    use TableMenuAction::*;
    let id = row.id;
    let sync_selected = app.is_sync_selected(id);
    let mut items = vec![
        TableMenuItem::action("查看详情", ShowDetail(id))
            .icon(Icon::PanelRight)
            .checked(app.detail_id == Some(id)),
        TableMenuItem::action("在浏览器中打开", OpenUrl(row.html_url.to_string()))
            .icon(Icon::SquareArrowOutUpRight),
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
            .icon(Icon::Copy)
            .children(copies),
    );
    items.push(TableMenuItem::separator());

    items.push(
        TableMenuItem::action("检查状态", Check(id))
            .icon(Icon::RefreshCw)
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
        .icon(Icon::Check)
        .checked(sync_selected)
        .disabled(!row.fork),
    );
    items.push(
        TableMenuItem::action("同步此仓库", Sync(id))
            .icon(Icon::GitFork)
            .disabled(!row.fork || app.checking || app.syncing),
    );
    items.push(TableMenuItem::separator());
    let all_selected = app.all_visible_selected();
    items.push(
        TableMenuItem::action("全选当前结果", SelectAll(!all_selected))
            .icon(Icon::CheckCheck)
            .checked(all_selected)
            .disabled(app.view.is_empty()),
    );
    items.push(
        TableMenuItem::action("清除当前结果的勾选", SelectAll(false))
            .icon(Icon::CheckCheck)
            .disabled(app.sync_selected.is_empty()),
    );
    items
}

fn copy_item(label: impl Into<String>, text: String) -> TableMenuItem {
    TableMenuItem::action(label, TableMenuAction::Copy(text))
}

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
        .x
        .clamp(4., (viewport.width - MENU_WIDTH - 4.).max(4.));
    let y = menu
        .position
        .y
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
