//! 仓库表格的视图数据与几何算法。
//!
//! 这些类型原先位于 GPUI 客户端的 `ui/repo_table.rs`。为了让 Tauri 端复用同一份
//! 单元格文案、排序键、列宽与名称列填满算法，这里只依赖 `gfs_model` / `gfs_settings`，
//! 不依赖任何 UI 框架；渲染层只负责把已格式化的文本画出来。

use std::{collections::HashMap, sync::Arc};

use gfs_model::{RepoRow, RepoStatus, SortKey, StatusKind, format};
use gfs_settings::TableLayout;
// 布局常量统一由 `gfs-state::layout` 提供，避免 GPUI/Tauri/多端各存一份。
pub use gfs_state::layout::{
    CELL_PADDING, DEFAULT_NAME_WIDTH, DETAILS_MAX_WIDTH, DETAILS_MIN_WIDTH, DETAILS_WIDTH,
    NAME_MAX_WIDTH, NAME_MIN_WIDTH, NAV_RAIL, NAV_WIDTH, PAGE_PADDING, SEGMENT_FULL_WIDTH,
    SEGMENT_WITHOUT_COUNTS_WIDTH, SELECT_WIDTH,
};
use time::OffsetDateTime;

pub fn nav_width(expanded: bool) -> f32 {
    if expanded { NAV_WIDTH } else { NAV_RAIL }
}

/// 未手动设置宽度时每列的默认宽度。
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

/// 表头 tooltip 的列说明，写法与 Argus 的 `processes.column.*.title` 一致：
/// 说明列的取值含义，而不是操作提示。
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

/// 表格一行会显示的全部文本。
///
/// 滚动时表格每帧都会重建可见行；若每帧再格式化时间、状态并克隆仓库信息，
/// 就会产生大量分配。这里在数据安装（数据/筛选/排序/状态变化）时一次算好，
/// 滚动帧只克隆 `Arc<str>`（引用计数）。
pub struct RowCells {
    pub id: u64,
    pub row_id: Arc<str>,
    pub checkbox_id: Arc<str>,
    pub homepage_id: Option<Arc<str>>,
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
                (
                    Arc::<str>::from(label),
                    Arc::<str>::from(homepage.to_string()),
                )
            });
            cells.push(RowCells {
                id: row.id,
                row_id: Arc::from(format!("repo-row-{}", row.id).as_str()),
                checkbox_id: Arc::from(format!("sync-box-{}", row.id).as_str()),
                homepage_id: homepage
                    .as_ref()
                    .map(|_| Arc::<str>::from(format!("homepage-{}", row.id).as_str())),
                fork: row.fork,
                name: Arc::from(row.name.as_ref()),
                owner: Arc::from(row.owner.as_ref()),
                description: (!row.description.is_empty())
                    .then(|| Arc::<str>::from(row.description.as_ref())),
                status_text: Arc::from(
                    status.map_or_else(|| "未检查".to_owned(), |status| status.text.to_string()),
                ),
                status_kind: kind,
                updated: row.latest_commit_at.map_or_else(
                    || Arc::from("—"),
                    |time| Arc::from(format::relative_time(time, now).as_str()),
                ),
                homepage,
            });
        }
        let updated_summary = newest
            .map(|time| format::relative_time(time, now))
            .unwrap_or_else(|| "—".to_owned());
        Self {
            name_summary: Arc::from(format!("{} 个仓库", view.len()).as_str()),
            behind_summary: Arc::from(format!("{behind} 落后").as_str()),
            updated_summary: Arc::from(updated_summary.as_str()),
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

/// 把可见列的当前顺序写回完整列顺序；隐藏列保留原来的相对位置，
/// 重新显示时不会被挤到末尾。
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

/// 右键按下所在列的文字，供“复制当前列”使用。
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

/// 详情栏宽度的上下限：不低于 300px，同时给表格至少保留固定列与最小名称列。
pub fn clamp_details_width(viewport_width: f32, nav_expanded: bool, width: f32) -> f32 {
    let fixed_columns = 36. + 140. + 100.;
    let room = viewport_width - nav_width(nav_expanded) - 2. * PAGE_PADDING - fixed_columns - 200.;
    width
        .clamp(DETAILS_MIN_WIDTH, DETAILS_MAX_WIDTH)
        .min(room.max(280.))
}

/// 表格卡片可用的宽度：窗口减去导航、页面内边距与详情栏。
pub fn table_area_width(
    viewport_width: f32,
    nav_expanded: bool,
    details_shown: bool,
    details_width: f32,
) -> f32 {
    let details = if details_shown {
        clamp_details_width(viewport_width, nav_expanded, details_width)
    } else {
        0.
    };
    (viewport_width - nav_width(nav_expanded) - 2. * PAGE_PADDING - details).max(0.)
}

/// 名称列在 `table_width` 下的宽度：未手动拖过且开启“填满”时吸收其余列
/// 之外的剩余空间，否则使用手动宽度或默认宽度。
pub fn table_name_width_for(layout: &TableLayout, table_width: f32) -> f32 {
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

/// 分段控件的紧凑层级：宽度不足时逐级省略计数与文字，避免控件被裁切。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SegmentStyle {
    /// 图标 + 文字 + 计数（宽表格）。
    Full,
    /// 图标 + 文字（隐藏计数）。
    WithoutCounts,
    /// 仅图标，名称放进 tooltip（窄表格，对应 Argus 的紧凑层级）。
    Icons,
}

impl SegmentStyle {
    pub fn shows_label(self) -> bool {
        !matches!(self, Self::Icons)
    }

    pub fn shows_count(self) -> bool {
        matches!(self, Self::Full)
    }

    /// 按表格可用宽度选择紧凑层级；阈值随字号缩放。
    pub fn for_width(table_width: f32, font_scale: f32) -> Self {
        let scale = font_scale.max(0.01);
        if table_width >= SEGMENT_FULL_WIDTH * scale {
            Self::Full
        } else if table_width >= SEGMENT_WITHOUT_COUNTS_WIDTH * scale {
            Self::WithoutCounts
        } else {
            Self::Icons
        }
    }
}

/// 键盘在过滤结果内移动详情行：当前行上下偏移并夹在两端；没有当前行时，
/// 向上从末尾开始、向下从首行开始。
pub fn step_index(current: Option<usize>, len: usize, delta: isize) -> Option<usize> {
    if len == 0 {
        return None;
    }
    Some(match current.filter(|index| *index < len) {
        Some(index) => (index as isize + delta).clamp(0, len as isize - 1) as usize,
        None if delta < 0 => len - 1,
        None => 0,
    })
}

/// 行点击后的详情状态：详情栏展开时再次点击同一行则取消选择并收起；
/// 其余情况都选中该行并展开详情栏。
pub fn toggled_detail(current: Option<u64>, shown: bool, clicked: u64) -> (Option<u64>, bool) {
    if shown && current == Some(clicked) {
        (None, false)
    } else {
        (Some(clicked), true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// GPUI/Tauri 使用本 crate 的列规格，其它端使用 `gfs-state` 的同名函数；
    /// 两份规格一旦漂移，表格列宽会静默不一致。
    #[test]
    fn column_specs_match_ui_agnostic_crate() {
        for key in [
            "name",
            "status",
            "updated",
            "description",
            "homepage",
            "unknown",
        ] {
            assert_eq!(
                default_width(key),
                gfs_state::state_table::default_width(key),
                "{key}"
            );
            assert_eq!(
                min_width(key),
                gfs_state::state_table::min_width(key),
                "{key}"
            );
            assert_eq!(
                max_width(key),
                gfs_state::state_table::max_width(key),
                "{key}"
            );
            assert_eq!(
                column_label(key),
                gfs_state::state_table::column_label(key),
                "{key}"
            );
        }
    }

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
    fn every_data_column_is_sortable() {
        for key in gfs_settings::REPO_COLUMN_KEYS {
            assert!(sort_key_for(key).is_some(), "column {key} should sort");
        }
        assert_eq!(sort_key_for("select"), None);
    }

    #[test]
    fn every_data_column_has_a_description() {
        for key in gfs_settings::REPO_COLUMN_KEYS {
            assert!(
                !column_description(key).is_empty(),
                "column {key} should have a tooltip"
            );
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
        assert_eq!(
            cell_text(&row, "updated", OffsetDateTime::UNIX_EPOCH, None),
            Some(("最新提交".to_owned(), "刚刚".to_owned()))
        );
        let mut row = row;
        row.latest_commit_at = None;
        assert_eq!(
            cell_text(&row, "updated", OffsetDateTime::UNIX_EPOCH, None),
            Some(("最新提交".to_owned(), "—".to_owned()))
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
    fn segmented_style_steps_down_as_the_table_narrows() {
        assert_eq!(SegmentStyle::for_width(1000., 1.), SegmentStyle::Full);
        assert_eq!(
            SegmentStyle::for_width(800., 1.),
            SegmentStyle::WithoutCounts
        );
        assert_eq!(SegmentStyle::for_width(520., 1.), SegmentStyle::Icons);
    }

    #[test]
    fn keyboard_moves_the_detail_row_within_the_view() {
        assert_eq!(step_index(Some(2), 5, 1), Some(3));
        assert_eq!(step_index(Some(2), 5, -1), Some(1));
        assert_eq!(step_index(Some(0), 5, -1), Some(0));
        assert_eq!(step_index(Some(4), 5, 1), Some(4));
        assert_eq!(step_index(None, 5, 1), Some(0));
        assert_eq!(step_index(None, 5, -1), Some(4));
        assert_eq!(step_index(None, 0, 1), None);
        assert_eq!(step_index(Some(9), 5, 1), Some(0));
    }

    #[test]
    fn clicking_a_row_selects_it_and_opens_the_pane() {
        assert_eq!(toggled_detail(None, false, 7), (Some(7), true));
        assert_eq!(toggled_detail(Some(3), false, 7), (Some(7), true));
        assert_eq!(toggled_detail(Some(7), true, 7), (None, false));
    }

    #[test]
    fn name_column_absorbs_remaining_width_only_when_enabled() {
        let mut layout = TableLayout::default();
        // 默认 full_width=false：名称列使用默认宽度。
        assert_eq!(table_name_width_for(&layout, 1200.), DEFAULT_NAME_WIDTH);
        layout.full_width = true;
        assert_eq!(
            table_name_width_for(&layout, 1200.),
            (1200. - SELECT_WIDTH - (130. + 110. + 240. + 110.))
                .clamp(NAME_MIN_WIDTH, NAME_MAX_WIDTH)
        );
        layout.widths.insert("name".into(), 300.);
        assert_eq!(table_name_width_for(&layout, 1200.), 300.);
    }
}
