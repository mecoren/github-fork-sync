//! 表格的文本测量、截断与 iced 侧列视图。
//!
//! 列布局、行数据、复制文本与菜单动作全部由 `gfs-state` 提供；这里只保留
//! iced 渲染需要的 `ColumnSpec` 形状（排序箭头、右对齐、固定列）与字体测量。

use iced::advanced::text::{Paragraph, Text as ParagraphText, Wrapping};
use iced::{Font, Size as TextSize};

use gfs_model::SortKey;
use gfs_settings::TableLayout;

pub use gfs_state::layout::{CELL_PADDING, SELECT_WIDTH};
pub use gfs_state::{
    RowCells, TableData, cell_text, column_description, column_label, default_width, max_width,
    min_width, reordered_order, repo_details_text, sort_key_for, visible_keys,
};

/// iced 渲染所需的列视图：在共享列布局上补充排序箭头与右对齐信息。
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

/// 把共享列布局转换成 iced 渲染需要的列视图；`name` 列始终在最左。
pub fn build_columns(layout: &TableLayout, name_width: f32) -> Vec<ColumnSpec> {
    gfs_state::build_columns(layout, name_width)
        .into_iter()
        .filter(|column| !column.is_select())
        .map(|column| ColumnSpec {
            sort: sort_key_for(&column.key),
            right: matches!(column.key.as_str(), "status" | "updated"),
            fixed: column.fixed_left,
            min_width: column.min_width,
            max_width: column.max_width,
            label: column.label,
            key: column.key,
            width: column.width,
        })
        .collect()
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
    use gfs_model::{RepoRow, RepoStatus};
    use time::OffsetDateTime;

    #[test]
    fn columns_start_with_name_and_skip_the_select_column() {
        let columns = build_columns(&TableLayout::default(), 280.);
        assert_eq!(
            columns.first().map(|column| column.key.as_str()),
            Some("name")
        );
        assert!(columns.iter().all(|column| !column.key.is_empty()));
        assert!(columns.first().is_some_and(|column| column.fixed));
    }

    #[test]
    fn shared_cell_text_copies_the_clicked_column() {
        let row = RepoRow {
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
        };
        assert_eq!(
            cell_text(
                &row,
                "status",
                OffsetDateTime::UNIX_EPOCH,
                Some(&RepoStatus::latest())
            ),
            Some(("状态".to_owned(), "已是最新".to_owned()))
        );
        assert!(
            repo_details_text(&row, None).contains("完整名称：owner/sample"),
            "shared details text should list repository fields"
        );
    }
}
