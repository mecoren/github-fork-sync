pub mod format;

use std::{collections::HashMap, sync::Arc};

use time::OffsetDateTime;

/// One repository row, built once from the GitHub response and shared by the
/// table, the details pane and the metrics band.
#[derive(Clone, Debug)]
pub struct RepoRow {
    pub id: u64,
    pub full_name: Arc<str>,
    pub owner: Arc<str>,
    pub name: Arc<str>,
    pub fork: bool,
    pub description: Arc<str>,
    pub homepage: Option<Arc<str>>,
    pub default_branch: Arc<str>,
    pub parent_full_name: Option<Arc<str>>,
    pub parent_default_branch: Option<Arc<str>>,
    pub html_url: Arc<str>,
    pub private: bool,
    pub archived: bool,
    pub stars: u32,
    pub language: Option<Arc<str>>,
    /// 默认分支最新一次提交的时间；空仓库或读取失败时为 None。
    ///
    /// GitHub 的仓库对象只有仓库级 updated_at，Fork 快进同步不会刷新它，
    /// 因此「更新」列改用分支最新提交时间，口径与 GitHub 分支页一致。
    pub latest_commit_at: Option<OffsetDateTime>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StatusKind {
    #[default]
    Unknown,
    Checking,
    Behind,
    Ahead,
    Latest,
    Synced,
    Problem,
}

#[derive(Clone, Debug)]
pub struct RepoStatus {
    pub kind: StatusKind,
    pub behind: u32,
    pub ahead: u32,
    pub text: Arc<str>,
    pub detail: Option<Arc<str>>,
}

impl RepoStatus {
    pub fn checking() -> Self {
        Self {
            kind: StatusKind::Checking,
            behind: 0,
            ahead: 0,
            text: "检查中…".into(),
            detail: None,
        }
    }

    pub fn syncing() -> Self {
        Self {
            kind: StatusKind::Checking,
            behind: 0,
            ahead: 0,
            text: "同步中…".into(),
            detail: None,
        }
    }

    pub fn behind(behind: u32, ahead: u32) -> Self {
        let text = if ahead > 0 {
            format!("落后 {behind} 个提交 · 领先 {ahead}").into()
        } else {
            format!("落后 {behind} 个提交").into()
        };
        Self {
            kind: StatusKind::Behind,
            behind,
            ahead,
            text,
            detail: None,
        }
    }

    pub fn ahead(ahead: u32) -> Self {
        Self {
            kind: StatusKind::Ahead,
            behind: 0,
            ahead,
            text: format!("领先 {ahead} 个提交").into(),
            detail: None,
        }
    }

    pub fn latest() -> Self {
        Self {
            kind: StatusKind::Latest,
            behind: 0,
            ahead: 0,
            text: "已是最新".into(),
            detail: None,
        }
    }

    pub fn synced(text: impl Into<Arc<str>>) -> Self {
        Self {
            kind: StatusKind::Synced,
            behind: 0,
            ahead: 0,
            text: text.into(),
            detail: None,
        }
    }

    pub fn problem(text: impl Into<Arc<str>>, detail: impl Into<Arc<str>>) -> Self {
        Self {
            kind: StatusKind::Problem,
            behind: 0,
            ahead: 0,
            text: text.into(),
            detail: Some(detail.into()),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StatusFilter {
    #[default]
    All,
    Behind,
    Ahead,
    Latest,
    Problem,
}

impl StatusFilter {
    pub fn matches(self, status: Option<&RepoStatus>) -> bool {
        match self {
            Self::All => true,
            Self::Behind => status.is_some_and(|status| status.kind == StatusKind::Behind),
            Self::Ahead => status.is_some_and(|status| status.kind == StatusKind::Ahead),
            Self::Latest => status.is_some_and(|status| {
                matches!(status.kind, StatusKind::Latest | StatusKind::Synced)
            }),
            Self::Problem => status.is_some_and(|status| status.kind == StatusKind::Problem),
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::All => "全部",
            Self::Behind => "落后",
            Self::Ahead => "领先",
            Self::Latest => "最新",
            Self::Problem => "异常",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StatusCounts {
    pub all: usize,
    pub behind: usize,
    pub ahead: usize,
    pub latest: usize,
    pub problem: usize,
}

impl StatusCounts {
    pub fn get(self, filter: StatusFilter) -> usize {
        match filter {
            StatusFilter::All => self.all,
            StatusFilter::Behind => self.behind,
            StatusFilter::Ahead => self.ahead,
            StatusFilter::Latest => self.latest,
            StatusFilter::Problem => self.problem,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SortKey {
    Name,
    Status,
    Updated,
    Description,
    Homepage,
}

#[derive(Clone, Copy, Debug)]
pub struct SortOrder {
    pub key: SortKey,
    pub descending: bool,
}

impl Default for SortOrder {
    fn default() -> Self {
        Self {
            key: SortKey::Updated,
            descending: true,
        }
    }
}

fn status_rank(status: Option<&RepoStatus>) -> u8 {
    match status.map(|status| status.kind).unwrap_or_default() {
        StatusKind::Problem => 0,
        StatusKind::Checking => 1,
        StatusKind::Behind => 2,
        StatusKind::Ahead => 3,
        StatusKind::Synced => 4,
        StatusKind::Latest => 5,
        StatusKind::Unknown => 6,
    }
}

fn homepage_text(row: &RepoRow) -> String {
    row.homepage.as_deref().unwrap_or_default().to_lowercase()
}

/// 文本列排序键（小写）；状态/时间列不需要预计算。
fn lowercase_sort_keys(rows: &[RepoRow], key: SortKey) -> Vec<String> {
    match key {
        SortKey::Name => rows
            .iter()
            .map(|row| row.full_name.to_lowercase())
            .collect(),
        SortKey::Description => rows
            .iter()
            .map(|row| row.description.to_lowercase())
            .collect(),
        SortKey::Homepage => rows.iter().map(homepage_text).collect(),
        SortKey::Status | SortKey::Updated => Vec::new(),
    }
}

/// The rows shown by the table: search, fork-only and status filters first,
/// then the chosen order. Returns indices into `rows`, never clones rows.
pub fn visible_indices(
    rows: &[RepoRow],
    statuses: &HashMap<u64, RepoStatus>,
    query: &str,
    only_forks: bool,
    filter: StatusFilter,
    sort: SortOrder,
) -> Vec<u32> {
    let query = query.trim().to_lowercase();
    let mut indices: Vec<u32> = rows
        .iter()
        .enumerate()
        .filter(|(_, row)| {
            (!only_forks || row.fork)
                && (query.is_empty()
                    || row.full_name.to_lowercase().contains(&query)
                    || row.description.to_lowercase().contains(&query))
                && filter.matches(statuses.get(&row.id))
        })
        .map(|(index, _)| index as u32)
        .collect();

    // 文本列的大小写归一化每行只做一次，避免比较阶段反复分配字符串。
    let lowered = lowercase_sort_keys(rows, sort.key);
    indices.sort_by(|&a, &b| {
        let (ai, bi) = (a as usize, b as usize);
        let ordering = match sort.key {
            SortKey::Name | SortKey::Description | SortKey::Homepage => {
                lowered[ai].cmp(&lowered[bi])
            }
            SortKey::Status => status_rank(statuses.get(&rows[ai].id))
                .cmp(&status_rank(statuses.get(&rows[bi].id))),
            SortKey::Updated => rows[ai].latest_commit_at.cmp(&rows[bi].latest_commit_at),
        };
        if sort.descending {
            ordering.reverse()
        } else {
            ordering
        }
        .then_with(|| rows[ai].id.cmp(&rows[bi].id))
    });
    indices
}

pub fn status_counts(
    rows: &[RepoRow],
    statuses: &HashMap<u64, RepoStatus>,
    query: &str,
    only_forks: bool,
) -> StatusCounts {
    let query = query.trim().to_lowercase();
    let mut counts = StatusCounts::default();
    for row in rows {
        if only_forks && !row.fork {
            continue;
        }
        if !query.is_empty()
            && !row.full_name.to_lowercase().contains(&query)
            && !row.description.to_lowercase().contains(&query)
        {
            continue;
        }
        counts.all += 1;
        let Some(status) = statuses.get(&row.id) else {
            continue;
        };
        match status.kind {
            StatusKind::Behind => counts.behind += 1,
            StatusKind::Ahead => counts.ahead += 1,
            StatusKind::Latest | StatusKind::Synced => counts.latest += 1,
            StatusKind::Problem => counts.problem += 1,
            _ => {}
        }
    }
    counts
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    fn row(id: u64, name: &str, fork: bool, latest: i64) -> RepoRow {
        RepoRow {
            id,
            full_name: name.into(),
            owner: "owner".into(),
            name: name.into(),
            fork,
            description: "".into(),
            homepage: None,
            default_branch: "main".into(),
            parent_full_name: None,
            parent_default_branch: None,
            html_url: "".into(),
            private: false,
            archived: false,
            stars: 0,
            language: None,
            latest_commit_at: Some(OffsetDateTime::from_unix_timestamp(latest).unwrap()),
        }
    }

    #[test]
    fn filters_by_search_fork_and_status() {
        let rows = vec![
            row(1, "alpha/fork", true, 10),
            row(2, "beta/plain", false, 20),
            row(3, "gamma/tool", true, 30),
        ];
        let mut statuses = HashMap::new();
        statuses.insert(1, RepoStatus::behind(3, 0));
        statuses.insert(3, RepoStatus::latest());

        assert_eq!(
            visible_indices(
                &rows,
                &statuses,
                "",
                true,
                StatusFilter::All,
                SortOrder::default()
            ),
            vec![2, 0]
        );
        assert_eq!(
            visible_indices(
                &rows,
                &statuses,
                "gam",
                true,
                StatusFilter::All,
                SortOrder::default()
            ),
            vec![2]
        );
        assert_eq!(
            visible_indices(
                &rows,
                &statuses,
                "",
                true,
                StatusFilter::Behind,
                SortOrder::default()
            ),
            vec![0]
        );
        assert_eq!(
            visible_indices(
                &rows,
                &statuses,
                "",
                true,
                StatusFilter::Latest,
                SortOrder::default()
            ),
            vec![2]
        );
    }

    #[test]
    fn sorts_by_name_and_status() {
        let rows = vec![row(1, "b", true, 10), row(2, "a", true, 20)];
        let mut statuses = HashMap::new();
        statuses.insert(1, RepoStatus::latest());
        statuses.insert(2, RepoStatus::behind(1, 0));
        let name_order = visible_indices(
            &rows,
            &statuses,
            "",
            true,
            StatusFilter::All,
            SortOrder {
                key: SortKey::Name,
                descending: false,
            },
        );
        assert_eq!(name_order, vec![1, 0]);
        let status_order = visible_indices(
            &rows,
            &statuses,
            "",
            true,
            StatusFilter::All,
            SortOrder {
                key: SortKey::Status,
                descending: false,
            },
        );
        assert_eq!(status_order, vec![1, 0]);
    }

    #[test]
    fn sorts_by_description_and_homepage() {
        // 与 Argus 一样，文本列不区分大小写；空值在升序时排在最前。
        let mut rows = vec![
            row(1, "b", true, 10),
            row(2, "a", true, 20),
            row(3, "c", true, 30),
        ];
        rows[0].description = "Zeta".into();
        rows[1].description = "alpha".into();
        rows[0].homepage = Some("https://zeta.dev".into());
        rows[1].homepage = Some("https://alpha.dev".into());
        let statuses = HashMap::new();
        let ordered = |key: SortKey, descending: bool| {
            visible_indices(
                &rows,
                &statuses,
                "",
                false,
                StatusFilter::All,
                SortOrder { key, descending },
            )
        };
        assert_eq!(ordered(SortKey::Description, false), vec![2, 1, 0]);
        assert_eq!(ordered(SortKey::Description, true), vec![0, 1, 2]);
        assert_eq!(ordered(SortKey::Homepage, false), vec![2, 1, 0]);
        assert_eq!(ordered(SortKey::Homepage, true), vec![0, 1, 2]);
    }

    #[test]
    fn counts_only_rows_matching_the_search() {
        let rows = vec![row(1, "a/fork", true, 10), row(2, "b/fork", true, 20)];
        let mut statuses = HashMap::new();
        statuses.insert(1, RepoStatus::behind(2, 0));
        statuses.insert(2, RepoStatus::problem("失败", "detail"));
        let counts = status_counts(&rows, &statuses, "a/", true);
        assert_eq!(counts.all, 1);
        assert_eq!(counts.behind, 1);
        assert_eq!(counts.problem, 0);
    }

    #[test]
    fn arc_fields_are_shared_without_cloning() {
        let value: Arc<str> = "owner/name".into();
        let pointer = value.as_ptr();
        let cloned = value.clone();
        assert_eq!(cloned.as_ptr(), pointer);
    }
}
