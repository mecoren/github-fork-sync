use std::{collections::HashMap, sync::Arc};

use iced::advanced::text::{Paragraph, Text as ParagraphText, Wrapping};
use iced::{Font, Size as TextSize};
use time::OffsetDateTime;

use gfs_model::{RepoRow, RepoStatus, SortKey, StatusKind, format};
use gfs_settings::TableLayout;

/// 固定在最左的选择列宽度。
pub const SELECT_WIDTH: f32 = 36.;
pub const DEFAULT_NAME_WIDTH: f32 = 280.;
pub const NAME_MIN_WIDTH: f32 = 180.;
pub const NAME_MAX_WIDTH: f32 = 900.;

/// 单元格与表头的左右内边距，与 Argus 的 10px 一致。
pub const CELL_PADDING: f32 = 10.;

pub fn default_width(key: &str) -> f32 {
    match key {
        "name" => DEFAULT_NAME_WIDTH,
        "status" => 130.,
        "updated" => 110.,
        "description" => 240.,
        "homepage" => 110.,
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

/// 表头 tooltip 的列说明，与 GPUI 端一致。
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

#[derive(Clone)]
pub struct RowCells {
    pub id: u64,
    pub fork: bool,
    pub name: Arc<str>,
    pub owner: Arc<str>,
    /// `None` 表示描述为空，显示占位符“—”。
    pub description: Option<Arc<str>>,
    pub status_text: Arc<str>,
    pub status_kind: StatusKind,
    pub updated: Arc<str>,
    /// (显示文本, 链接)
    pub homepage: Option<(Arc<str>, Arc<str>)>,
}

pub struct TableData {
    pub rows: Arc<Vec<RepoRow>>,
    pub view: Arc<Vec<u32>>,
    #[allow(dead_code)]
    pub statuses: Arc<HashMap<u64, RepoStatus>>,
    pub now: OffsetDateTime,
    /// 与 `view` 一一对应，滚动帧直接复用。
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
        let updated_summary: Arc<str> = Arc::from(
            newest
                .map(|time| format::relative_time(time, now))
                .unwrap_or_else(|| "—".to_owned()),
        );
        Self {
            name_summary: Arc::from(format!("{} 个仓库", view.len())),
            behind_summary: Arc::from(format!("{behind} 落后")),
            updated_summary,
            cells: Arc::new(cells),
            rows,
            view,
            statuses,
            now,
        }
    }

    pub fn row(&self, index: usize) -> Option<&RepoRow> {
        let index = *self.view.get(index)? as usize;
        self.rows.get(index)
    }

    pub fn len(&self) -> usize {
        self.view.len()
    }

    pub fn is_empty(&self) -> bool {
        self.view.is_empty()
    }
}

#[derive(Clone, Debug)]
pub struct ColumnSpec {
    pub key: String,
    pub label: &'static str,
    pub width: f32,
    pub min_width: f32,
    pub max_width: f32,
    pub sort: Option<SortKey>,
    pub right: bool,
    pub fixed: bool,
}

/// 选择列之外、当前实际显示的列键。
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

/// 名称列固定左侧，其余列按布局顺序排在选择列与名称列之后。
pub fn build_columns(layout: &TableLayout, name_width: f32) -> Vec<ColumnSpec> {
    let name_width = name_width.clamp(NAME_MIN_WIDTH, NAME_MAX_WIDTH);
    visible_keys(layout)
        .into_iter()
        .map(|key| {
            let width = if key == "name" {
                name_width
            } else {
                layout.width(&key).unwrap_or_else(|| default_width(&key))
            };
            ColumnSpec {
                sort: sort_key_for(&key),
                right: matches!(key.as_str(), "status" | "updated"),
                fixed: key == "name",
                min_width: min_width(&key),
                max_width: max_width(&key),
                label: column_label(&key),
                key,
                width,
            }
        })
        .collect()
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

/// 名称列在 `table_width` 下的宽度：未手动拖过且开启“填满”时吸收剩余空间。
pub fn table_name_width_for(table_width: f32, layout: &TableLayout) -> f32 {
    let base = layout.width("name").unwrap_or(DEFAULT_NAME_WIDTH);
    if !layout.auto_width || layout.width("name").is_some() || !layout.full_width {
        return base.clamp(NAME_MIN_WIDTH, NAME_MAX_WIDTH);
    }
    let others = SELECT_WIDTH
        + layout
            .order
            .iter()
            .filter(|key| key.as_str() != "name" && !layout.is_hidden(key))
            .map(|key| layout.width(key).unwrap_or_else(|| default_width(key)))
            .sum::<f32>();
    (table_width - others)
        .max(base)
        .clamp(NAME_MIN_WIDTH, NAME_MAX_WIDTH)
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

/// 行菜单“复制全部信息”的文本。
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

/// 用界面字体测量一行文字宽度；与 GPUI 端使用同一套字体与回退。
pub fn measure_text(text: &str, font: Font, size: f32) -> f32 {
    if text.is_empty() {
        return 0.;
    }
    type ParagraphOf = <iced::Renderer as iced::advanced::text::Renderer>::Paragraph;
    let paragraph = <ParagraphOf as Paragraph>::with_text(ParagraphText {
        content: text,
        bounds: TextSize::new(f32::INFINITY, f32::INFINITY),
        size: iced::Pixels(size),
        line_height: iced::advanced::text::LineHeight::Relative(1.4),
        font,
        align_x: iced::advanced::text::Alignment::Left,
        align_y: iced::alignment::Vertical::Top,
        shaping: iced::advanced::text::Shaping::Advanced,
        wrapping: Wrapping::None,
    });
    paragraph.min_width().ceil()
}

/// 按可用宽度截断并追加省略号（GPUI 端 `text_ellipsis` 的等价实现）。
pub fn ellipsize(text: &str, font: Font, size: f32, max_width: f32) -> String {
    if max_width <= 0. {
        return String::new();
    }
    if measure_text(text, font, size) <= max_width {
        return text.to_owned();
    }
    let mut low = 0usize;
    let mut high = text.chars().count();
    while low < high {
        let mid = (low + high).div_ceil(2);
        let truncated: String = text.chars().take(mid).collect();
        let candidate = format!("{truncated}…");
        if measure_text(&candidate, font, size) <= max_width {
            low = mid;
        } else {
            high = mid - 1;
        }
    }
    let truncated: String = text.chars().take(low).collect();
    format!("{truncated}…")
}

#[cfg(test)]
mod tests {
    use super::*;
    use time::OffsetDateTime;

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
    fn every_data_column_is_sortable_and_described() {
        for key in gfs_settings::REPO_COLUMN_KEYS {
            assert!(sort_key_for(key).is_some(), "column {key} should sort");
            assert!(
                !column_description(key).is_empty(),
                "column {key} should have a tooltip"
            );
        }
        assert_eq!(sort_key_for("select"), None);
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

    #[test]
    fn visible_columns_keep_the_name_first_and_skip_hidden() {
        let mut layout = TableLayout::default();
        layout.hidden.push("description".to_owned());
        assert_eq!(
            visible_keys(&layout),
            vec!["name", "status", "updated", "homepage"]
        );
    }

    #[test]
    fn name_column_fills_the_remaining_width() {
        let layout = TableLayout {
            full_width: true,
            ..TableLayout::default()
        };
        // 其它列默认宽度：status 130 + updated 110 + description 240 + homepage 110。
        let width = table_name_width_for(1000., &layout);
        assert_eq!(width, NAME_MAX_WIDTH.min(1000. - 36. - 590.));
    }
}
