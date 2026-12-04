use std::collections::HashMap;

use time::{Duration, OffsetDateTime};

use crate::model::{RepoRow, RepoStatus};

/// Deterministic sample repositories for UI and performance checks when no
/// GitHub token is available (`--fixture`).
pub fn rows(count: usize) -> Vec<RepoRow> {
    let now = OffsetDateTime::now_utc();
    let owners = [
        "octocat",
        "rust-lang",
        "zed-industries",
        "longbridge",
        "microsoft",
    ];
    let languages = ["Rust", "TypeScript", "C++", "Go", "Python"];
    (0..count)
        .map(|index| {
            let owner = owners[index % owners.len()];
            let name = format!("sample-repo-{index:03}");
            let fork = index % 6 != 0;
            let homepage =
                (index % 4 == 0).then(|| format!("https://github.com/{owner}/{name}").into());
            let parent_full_name = fork.then(|| format!("upstream/{name}").into());
            let html_url = format!("https://github.com/{owner}/{name}").into();
            RepoRow {
                id: 10_000 + index as u64,
                full_name: format!("{owner}/{name}").into(),
                owner: owner.into(),
                name: name.into(),
                fork,
                description: if index % 9 == 0 {
                    "".into()
                } else {
                    format!("A sample repository for the ArkUI/GPUI fork sync list, item {index}.")
                        .into()
                },
                homepage,
                default_branch: "main".into(),
                parent_full_name,
                parent_default_branch: fork.then(|| "main".into()),
                html_url,
                private: index % 11 == 0,
                archived: false,
                stars: (index * 7 % 400) as u32,
                language: Some(languages[index % languages.len()].into()),
                latest_commit_at: Some(now - Duration::hours(index as i64 % 240)),
            }
        })
        .collect()
}

pub fn statuses(rows: &[RepoRow]) -> HashMap<u64, RepoStatus> {
    rows.iter()
        .enumerate()
        .filter_map(|(index, row)| {
            let status = match index % 7 {
                0 => RepoStatus::problem(
                    "检查失败",
                    "示例错误：无法读取上游仓库信息（fixture 模式）。",
                ),
                1 | 4 => RepoStatus::behind((index % 12 + 1) as u32, 0),
                2 => RepoStatus::ahead((index % 5 + 1) as u32),
                3 | 6 => RepoStatus::latest(),
                _ => return None,
            };
            Some((row.id, status))
        })
        .collect()
}

pub fn sample_status(index: usize) -> RepoStatus {
    match index % 6 {
        0 => RepoStatus::behind((index % 9 + 1) as u32, 0),
        1 => RepoStatus::ahead((index % 4 + 1) as u32),
        2 => RepoStatus::latest(),
        3 => RepoStatus::synced("已同步"),
        4 => RepoStatus::problem("冲突，需手动处理", "示例冲突：该 Fork 与上游存在合并冲突。"),
        _ => RepoStatus::latest(),
    }
}
