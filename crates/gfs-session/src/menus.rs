//! 表头/行右键菜单的模型与文案。
//!
//! 菜单项的文字、勾选/禁用状态与可用动作都在这里生成，两个前端只负责按
//! `TableMenuItem` 画出来并把点击回传给 `Session::table_menu_click`。图标用
//! `MenuIcon` 表达，由各端映射到自己的图标集，避免把 UI 资源下沉到后端。

use gfs_model::{RepoRow, RepoStatus, SortKey};
use gfs_settings::REPO_COLUMN_KEYS;
use time::OffsetDateTime;

use crate::Session;
use crate::table::{cell_text, column_label, repo_details_text, sort_key_for};

/// 菜单行使用的图标（由前端映射到具体图标资源）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuIcon {
    SortAscending,
    SortDescending,
    EyeOff,
    MoveHorizontal,
    Columns3,
    RotateCcw,
    PanelRight,
    SquareArrowOutUpRight,
    Copy,
    RefreshCw,
    Check,
    CheckCheck,
    GitFork,
}

#[derive(Clone, Debug)]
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
    pub icon: Option<MenuIcon>,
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

    /// 只作为子菜单入口的分组项。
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

    pub fn icon(mut self, icon: MenuIcon) -> Self {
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
    pub position: (f32, f32),
    pub open_sub: Option<usize>,
}

/// 表头右键菜单：排序、隐藏、列宽自适应、选择列、自动宽度、全宽与重置。
pub fn header_items(session: &Session, key: &str) -> Vec<TableMenuItem> {
    use TableMenuAction::*;
    let layout = &session.settings.value.repo_table;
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
            .icon(MenuIcon::SortAscending),
        );
        items.push(
            TableMenuItem::action(
                "降序排列",
                Sort {
                    key: sort,
                    descending: true,
                },
            )
            .icon(MenuIcon::SortDescending),
        );
        items.push(TableMenuItem::separator());
    }
    items.push(
        TableMenuItem::action(
            format!("隐藏“{}”列", column_label(key)),
            ToggleColumn(key.to_owned()),
        )
        .icon(MenuIcon::EyeOff)
        .disabled(key == "name"),
    );
    items.push(
        TableMenuItem::action("自动调整此列宽度", FitColumn(key.to_owned()))
            .icon(MenuIcon::MoveHorizontal),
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
            .icon(MenuIcon::Columns3)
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
    items.push(TableMenuItem::action("恢复默认列", ResetColumns).icon(MenuIcon::RotateCcw));
    items
}

/// 行右键菜单：详情、打开、复制子菜单、检查、同步与批量勾选。
pub fn row_items(
    session: &Session,
    row: &RepoRow,
    column: Option<&str>,
    status: Option<&RepoStatus>,
) -> Vec<TableMenuItem> {
    use TableMenuAction::*;
    let id = row.id;
    let sync_selected = session.is_sync_selected(id);
    let mut items = vec![
        TableMenuItem::action("查看详情", ShowDetail(id))
            .icon(MenuIcon::PanelRight)
            .checked(session.detail_id == Some(id)),
        TableMenuItem::action("在浏览器中打开", OpenUrl(row.html_url.to_string()))
            .icon(MenuIcon::SquareArrowOutUpRight),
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
            .icon(MenuIcon::Copy)
            .children(copies),
    );
    items.push(TableMenuItem::separator());

    items.push(
        TableMenuItem::action("检查状态", Check(id))
            .icon(MenuIcon::RefreshCw)
            .disabled(session.checking || session.syncing),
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
        .icon(MenuIcon::Check)
        .checked(sync_selected)
        .disabled(!row.fork),
    );
    items.push(
        TableMenuItem::action("同步此仓库", Sync(id))
            .icon(MenuIcon::GitFork)
            .disabled(!row.fork || session.checking || session.syncing),
    );
    items.push(TableMenuItem::separator());
    let all_selected = session.all_visible_selected();
    items.push(
        TableMenuItem::action("全选当前结果", SelectAll(!all_selected))
            .icon(MenuIcon::CheckCheck)
            .checked(all_selected)
            .disabled(session.view.is_empty()),
    );
    items.push(
        TableMenuItem::action("清除当前结果的勾选", SelectAll(false))
            .icon(MenuIcon::CheckCheck)
            .disabled(session.sync_selected.is_empty()),
    );
    items
}

fn copy_item(label: impl Into<String>, text: String) -> TableMenuItem {
    TableMenuItem::action(label, TableMenuAction::Copy(text))
}

/// 菜单高度：4px 内边距 + 每项 30px（分隔项 1px + 上下各 4px 外边距）。
pub fn menu_height(items: &[TableMenuItem]) -> f32 {
    const ROW: f32 = 30.;
    const INSET: f32 = 4.;
    INSET * 2.
        + items
            .iter()
            .map(|item| if item.separator { 1. + INSET * 2. } else { ROW })
            .sum::<f32>()
}

/// 菜单项相对面板顶部的位置（供子菜单定位）。
pub fn item_top(items: &[TableMenuItem], index: usize) -> f32 {
    const ROW: f32 = 30.;
    const INSET: f32 = 4.;
    INSET
        + items
            .iter()
            .take(index)
            .map(|item| if item.separator { 1. + INSET * 2. } else { ROW })
            .sum::<f32>()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn header_menu_hides_name_and_lists_every_column() {
        let session = crate::Session::for_tests();
        let items = header_items(&session, "name");
        // 排序两项 + 分隔 + 隐藏 + 自适应 + 分隔 + 选择列 + 自动宽度 + 全宽 + 重置
        assert_eq!(items.len(), 10);
        assert!(items[3].disabled, "name column cannot be hidden");
        let columns = &items[6].children;
        assert_eq!(columns.len(), REPO_COLUMN_KEYS.len());
        assert!(columns[0].checked && columns[0].disabled);
    }

    #[test]
    fn menu_geometry_uses_thirty_pixel_rows() {
        let items = vec![
            TableMenuItem::action("a", TableMenuAction::SelectAll(true)),
            TableMenuItem::separator(),
            TableMenuItem::action("b", TableMenuAction::SelectAll(false)),
        ];
        assert_eq!(menu_height(&items), 4. + 30. + 9. + 30. + 4.);
        assert_eq!(item_top(&items, 2), 4. + 30. + 9.);
    }
}
