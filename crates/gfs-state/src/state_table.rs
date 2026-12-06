use std::{collections::HashMap, sync::Arc};

use gfs_model::{RepoRow, RepoStatus, SortKey, StatusKind, format};
use gfs_settings::{REPO_COLUMN_KEYS, TableLayout};
use time::OffsetDateTime;

use crate::{
    icon_name::Icon,
    layout::{CELL_PADDING, DEFAULT_NAME_WIDTH, NAME_MAX_WIDTH, NAME_MIN_WIDTH, SELECT_WIDTH},
};

pub const STATUS_DEFAULT_WIDTH: f32 = 130.;
pub const UPDATED_DEFAULT_WIDTH: f32 = 110.;
pub const DESCRIPTION_DEFAULT_WIDTH: f32 = 240.;
pub const HOMEPAGE_DEFAULT_WIDTH: f32 = 110.;

pub fn default_width(key: &str) -> f32 {
    match key {
        "name" => DEFAULT_NAME_WIDTH,
        "status" => STATUS_DEFAULT_WIDTH,
        "updated" => UPDATED_DEFAULT_WIDTH,
        "description" => DESCRIPTION_DEFAULT_WIDTH,
        "homepage" => HOMEPAGE_DEFAULT_WIDTH,
        _ => 100.,
    }
}

pub fn min_width(key: &str) -> f32 {
    match key {
        "name" => NAME_MIN_WIDTH,
        "status" => 90.,
        "updated" => 86.,
        "description" => 120.,
        "homepage" => 70.,
        _ => 60.,
    }
}

pub fn max_width(key: &str) -> f32 {
    match key {
        "name" => NAME_MAX_WIDTH,
        "status" => 320.,
        "updated" => 240.,
        "description" => 800.,
        "homepage" => 360.,
        _ => 900.,
    }
}

pub fn column_label(key: &str) -> &'static str {
    match key {
        "name" => "名称",
        "status" => "状态",
        "updated" => "最新提交",
        "description" => "描述",
        "homepage" => "主页",
        _ => "",
    }
}

pub fn column_description(key: &str) -> &'static str {
    match key {
        "name" => "仓库名称；次级文字显示所属用户。",
        "status" => "仓库与上游最新提交的比较结果。",
        "updated" => "仓库默认分支最新一次提交的时间；无法获取时显示 —。",
        "description" => "仓库简介；未填写时显示 —。",
        "homepage" => "仓库的主页地址；未设置时显示 —。",
        _ => "",
    }
}

pub fn sort_key_for(key: &str) -> Option<SortKey> {
    match key {
        "name" => Some(SortKey::Name),
        "status" => Some(SortKey::Status),
        "updated" => Some(SortKey::Updated),
        "description" => Some(SortKey::Description),
        "homepage" => Some(SortKey::Homepage),
        _ => None,
    }
}

pub struct RowCells {
    pub id: u64,
    pub fork: bool,
    pub name: Arc<str>,
    pub owner: Arc<str>,
    pub description: Option<Arc<str>>,
    pub status_text: Arc<str>,
    pub status_kind: StatusKind,
    pub updated: Arc<str>,
    pub homepage: Option<(Arc<str>, Arc<str>)>,
}

pub struct TableData {
    pub rows: Arc<Vec<RepoRow>>,
    pub view: Arc<Vec<u32>>,
    pub statuses: Arc<HashMap<u64, RepoStatus>>,
    pub now: OffsetDateTime,
    pub cells: Arc<Vec<RowCells>>,
    pub name_summary: Arc<str>,
    pub behind_summary: Arc<str>,
    pub updated_summary: Arc<str>,
}

impl TableData {
    pub fn new(
        rows: Arc<Vec<RepoRow>>,
        view: Arc<Vec<u32>>,
        statuses: Arc<HashMap<u64, RepoStatus>>,
        now: OffsetDateTime,
    ) -> Self {
        let mut cells = Vec::with_capacity(view.len());
        let mut behind = 0;
        let mut newest: Option<OffsetDateTime> = None;
        for &index in view.iter() {
            let Some(row) = rows.get(index as usize) else {
                continue;
            };
            let status = statuses.get(&row.id);
            let kind = status.map_or(StatusKind::Unknown, |status| status.kind);
            if kind == StatusKind::Behind {
                behind += 1;
            }
            if let Some(time) = row.latest_commit_at {
                newest = Some(newest.map_or(time, |current| current.max(time)));
            }
            let homepage = row.homepage.as_ref().map(|homepage| {
                let label =
                    format::homepage_label(homepage).unwrap_or_else(|| homepage.to_string());
                (Arc::<str>::from(label), Arc::<str>::from(homepage.as_ref()))
            });
            cells.push(RowCells {
                id: row.id,
                fork: row.fork,
                name: row.name.clone(),
                owner: row.owner.clone(),
                description: (!row.description.is_empty()).then(|| row.description.clone()),
                status_text: Arc::from(
                    status.map_or_else(|| "未检查".to_owned(), |status| status.text.to_string()),
                ),
                status_kind: kind,
                updated: Arc::from(
                    row.latest_commit_at
                        .map_or_else(|| "—".to_owned(), |time| format::relative_time(time, now)),
                ),
                homepage,
            });
        }
        let updated_summary = newest
            .map(|time| format::relative_time(time, now))
            .unwrap_or_else(|| "—".to_owned());
        Self {
            name_summary: Arc::from(format!("{} 个仓库", view.len())),
            behind_summary: Arc::from(format!("{behind} 落后")),
            updated_summary: Arc::from(updated_summary),
            cells: Arc::new(cells),
            rows,
            view,
            statuses,
            now,
        }
    }

    pub fn len(&self) -> usize {
        self.view.len()
    }

    pub fn is_empty(&self) -> bool {
        self.view.is_empty()
    }

    pub fn row(&self, index: usize) -> Option<&RepoRow> {
        let index = *self.view.get(index)? as usize;
        self.rows.get(index)
    }
}

#[derive(Clone, Debug)]
pub struct ColumnSpec {
    pub key: String,
    pub label: &'static str,
    pub width: f32,
    pub min_width: f32,
    pub max_width: f32,
    pub fixed_left: bool,
    pub movable: bool,
}

impl ColumnSpec {
    pub fn is_select(&self) -> bool {
        self.key == "select"
    }
}

pub fn visible_keys(layout: &TableLayout) -> Vec<String> {
    let mut keys = Vec::with_capacity(layout.order.len());
    keys.push("name".to_owned());
    for key in &layout.order {
        if key != "name" && !layout.is_hidden(key) {
            keys.push(key.clone());
        }
    }
    keys
}

/// 把可见列的当前顺序写回完整列顺序；隐藏列保留原来的相对位置。
pub fn reordered_order(layout: &TableLayout, visible_movable: &[String]) -> Vec<String> {
    let mut order = Vec::with_capacity(layout.order.len());
    order.push("name".to_owned());
    let mut visible = visible_movable.iter().cloned();
    for key in &layout.order {
        if key == "name" {
            continue;
        }
        if layout.is_hidden(key) {
            order.push(key.clone());
        } else if let Some(next) = visible.next() {
            order.push(next);
        } else {
            order.push(key.clone());
        }
    }
    order
}

pub fn build_columns(layout: &TableLayout, name_width: f32) -> Vec<ColumnSpec> {
    let mut columns = vec![ColumnSpec {
        key: "select".into(),
        label: "",
        width: SELECT_WIDTH,
        min_width: SELECT_WIDTH,
        max_width: SELECT_WIDTH,
        fixed_left: true,
        movable: false,
    }];
    for key in visible_keys(layout) {
        let width = if key == "name" {
            name_width.clamp(NAME_MIN_WIDTH, NAME_MAX_WIDTH)
        } else {
            layout.width(&key).unwrap_or_else(|| default_width(&key))
        };
        columns.push(ColumnSpec {
            label: column_label(&key),
            min_width: min_width(&key),
            max_width: max_width(&key),
            fixed_left: key == "name",
            movable: key != "name",
            key,
            width,
        });
    }
    columns
}

pub fn cell_padding() -> f32 {
    CELL_PADDING
}

pub fn cell_text(
    row: &RepoRow,
    key: &str,
    now: OffsetDateTime,
    status: Option<&RepoStatus>,
) -> Option<(String, String)> {
    match key {
        "name" => Some(("名称".to_owned(), row.full_name.to_string())),
        "status" => Some((
            "状态".to_owned(),
            status
                .map(|status| status.text.to_string())
                .unwrap_or_else(|| "未检查".to_owned()),
        )),
        "updated" => Some((
            "最新提交".to_owned(),
            row.latest_commit_at
                .map_or_else(|| "—".to_owned(), |time| format::relative_time(time, now)),
        )),
        "description" => Some(("描述".to_owned(), row.description.to_string())),
        "homepage" => row
            .homepage
            .as_ref()
            .map(|homepage| ("主页".to_owned(), homepage.to_string())),
        _ => None,
    }
}

pub fn repo_details_text(row: &RepoRow, status: Option<&RepoStatus>) -> String {
    let mut lines = vec![
        format!("完整名称：{}", row.full_name),
        format!("所属用户：{}", row.owner),
        format!("默认分支：{}", row.default_branch),
        format!(
            "上游仓库：{}",
            row.parent_full_name.as_deref().unwrap_or("—")
        ),
        format!(
            "状态：{}",
            status
                .map(|status| status.text.to_string())
                .unwrap_or_else(|| "未检查".to_owned())
        ),
        format!(
            "最新提交：{}",
            row.latest_commit_at
                .map_or_else(|| "—".to_owned(), format::absolute_time)
        ),
    ];
    if !row.description.is_empty() {
        lines.push(format!("描述：{}", row.description));
    }
    if let Some(homepage) = &row.homepage {
        lines.push(format!("主页：{homepage}"));
    }
    lines.push(format!("地址：{}", row.html_url));
    lines.join("\n")
}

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

pub fn header_items(layout: &TableLayout, key: &str) -> Vec<TableMenuItem> {
    use TableMenuAction::*;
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
    items.push(
        TableMenuItem::group("选择列...")
            .icon(Icon::Columns3)
            .children(
                REPO_COLUMN_KEYS
                    .iter()
                    .map(|column| {
                        TableMenuItem::action(
                            column_label(column),
                            ToggleColumn((*column).to_owned()),
                        )
                        .checked(!layout.is_hidden(column))
                        .disabled(*column == "name")
                    })
                    .collect(),
            ),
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

pub fn copy_item(label: impl Into<String>, text: String) -> TableMenuItem {
    TableMenuItem::action(label, TableMenuAction::Copy(text))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_row() -> RepoRow {
        RepoRow {
            id: 7,
            full_name: "owner/sample".into(),
            owner: "owner".into(),
            name: "sample".into(),
            fork: true,
            description: "描述".into(),
            homepage: Some("https://example.com".into()),
            default_branch: "main".into(),
            parent_full_name: Some("upstream/sample".into()),
            parent_default_branch: Some("main".into()),
            html_url: "https://github.com/owner/sample".into(),
            private: false,
            archived: false,
            stars: 1,
            language: Some("Rust".into()),
            latest_commit_at: Some(OffsetDateTime::from_unix_timestamp(1_700_000_000).unwrap()),
        }
    }

    #[test]
    fn reordering_keeps_hidden_columns_in_their_slot() {
        let mut layout = TableLayout::default();
        layout.hidden.push("description".to_owned());
        let order = reordered_order(
            &layout,
            &[
                "homepage".to_owned(),
                "status".to_owned(),
                "updated".to_owned(),
            ],
        );
        assert_eq!(
            order,
            vec!["name", "homepage", "status", "description", "updated"]
        );
    }

    #[test]
    fn details_text_lists_the_repository_fields() {
        let row = sample_row();
        let text = repo_details_text(&row, Some(&RepoStatus::behind(2, 1)));
        assert!(text.contains("完整名称：owner/sample"));
        assert!(text.contains("上游仓库：upstream/sample"));
        assert!(text.contains("状态：落后 2 个提交"));
        assert!(text.contains("地址：https://github.com/owner/sample"));
    }

    #[test]
    fn visible_columns_keep_name_first_and_skip_hidden() {
        let mut layout = TableLayout::default();
        layout.hidden.push("description".to_owned());
        assert_eq!(
            visible_keys(&layout),
            vec!["name", "status", "updated", "homepage"]
        );
    }

    #[test]
    fn every_data_column_is_sortable_and_documented() {
        for key in REPO_COLUMN_KEYS {
            assert!(sort_key_for(key).is_some(), "column {key}");
            assert!(!column_description(key).is_empty(), "column {key}");
        }
        assert_eq!(sort_key_for("select"), None);
    }

    #[test]
    fn cell_text_copies_the_clicked_column() {
        let row = sample_row();
        let status = RepoStatus::latest();
        assert_eq!(
            cell_text(&row, "status", OffsetDateTime::UNIX_EPOCH, Some(&status)),
            Some(("状态".to_owned(), "已是最新".to_owned()))
        );
        assert_eq!(
            cell_text(&row, "name", OffsetDateTime::UNIX_EPOCH, None),
            Some(("名称".to_owned(), "owner/sample".to_owned()))
        );
    }
}
