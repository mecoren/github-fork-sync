use std::{fmt, sync::Arc, time::Duration};

use serde::{Deserialize, de::DeserializeOwned};
use time::{OffsetDateTime, format_description::well_known::Rfc3339};

use crate::model::RepoRow;

const API: &str = "https://api.github.com";
const USER_AGENT: &str = "github-fork-sync/1.0";

#[derive(Clone, Debug)]
pub struct ApiError {
    pub status: Option<u16>,
    pub message: String,
    pub detail: String,
}

impl ApiError {
    pub fn network(error: &dyn fmt::Display) -> Self {
        Self {
            status: None,
            message: "网络请求失败".into(),
            detail: format!("无法连接 api.github.com：{error}"),
        }
    }

    pub fn display_text(&self) -> String {
        if self.detail.is_empty() {
            self.message.clone()
        } else {
            format!("{}\n{}", self.message, self.detail)
        }
    }
}

impl fmt::Display for ApiError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.display_text())
    }
}

impl std::error::Error for ApiError {}

#[derive(Debug, Deserialize)]
struct OwnerDto {
    login: String,
}

#[derive(Debug, Deserialize)]
struct ParentDto {
    full_name: String,
    default_branch: String,
}

#[derive(Debug, Deserialize)]
struct RepoDto {
    id: u64,
    full_name: String,
    name: String,
    owner: OwnerDto,
    #[serde(default)]
    fork: bool,
    #[serde(default)]
    description: Option<String>,
    #[serde(default)]
    homepage: Option<String>,
    #[serde(default)]
    default_branch: String,
    #[serde(default)]
    parent: Option<ParentDto>,
    #[serde(default)]
    html_url: String,
    #[serde(default)]
    private: bool,
    #[serde(default)]
    archived: bool,
    #[serde(default)]
    stargazers_count: u32,
    #[serde(default)]
    language: Option<String>,
}

impl RepoDto {
    fn into_row(self) -> RepoRow {
        let homepage = self
            .homepage
            .filter(|value| !value.trim().is_empty())
            .map(Arc::<str>::from);
        RepoRow {
            id: self.id,
            full_name: self.full_name.into(),
            owner: self.owner.login.into(),
            name: self.name.into(),
            fork: self.fork,
            description: self.description.unwrap_or_default().into(),
            homepage,
            default_branch: self.default_branch.into(),
            parent_full_name: self
                .parent
                .as_ref()
                .map(|parent| parent.full_name.clone().into()),
            parent_default_branch: self
                .parent
                .as_ref()
                .map(|parent| parent.default_branch.clone().into()),
            html_url: self.html_url.into(),
            private: self.private,
            archived: self.archived,
            stars: self.stargazers_count,
            language: self.language.map(Arc::<str>::from),
            // 最新提交时间在列表加载后由 `latest_commit_at` 并行补齐。
            latest_commit_at: None,
        }
    }
}

#[derive(Debug, Deserialize)]
struct CompareDto {
    #[serde(default)]
    behind_by: u32,
    #[serde(default)]
    ahead_by: u32,
}

#[derive(Debug, Deserialize)]
struct CommitDto {
    #[serde(default)]
    commit: CommitMetaDto,
}

#[derive(Debug, Default, Deserialize)]
struct CommitMetaDto {
    #[serde(default)]
    committer: Option<SignatureDto>,
    #[serde(default)]
    author: Option<SignatureDto>,
}

#[derive(Debug, Deserialize)]
struct SignatureDto {
    #[serde(default)]
    date: String,
}

impl CommitDto {
    /// GitHub 分支页展示的是提交时间；优先用 committer，缺失时退回 author。
    fn committed_at(&self) -> Option<OffsetDateTime> {
        let signature = self
            .commit
            .committer
            .as_ref()
            .or(self.commit.author.as_ref())?;
        OffsetDateTime::parse(&signature.date, &Rfc3339).ok()
    }
}

#[derive(Debug, Deserialize)]
struct MergeDto {
    #[serde(default)]
    merge_type: Option<String>,
}

#[derive(Debug, Deserialize)]
struct ErrorDto {
    #[serde(default)]
    message: String,
    #[serde(default)]
    documentation_url: Option<String>,
}

#[derive(Clone)]
pub struct GithubClient {
    http: reqwest::Client,
}

impl GithubClient {
    pub fn new() -> anyhow::Result<Self> {
        let http = reqwest::Client::builder()
            .user_agent(USER_AGENT)
            .connect_timeout(Duration::from_secs(10))
            .timeout(Duration::from_secs(30))
            .build()?;
        Ok(Self { http })
    }

    fn request(&self, token: &str, method: reqwest::Method, path: &str) -> reqwest::RequestBuilder {
        self.http
            .request(method, format!("{API}{path}"))
            .header("Accept", "application/vnd.github+json")
            .header("X-GitHub-Api-Version", "2022-11-28")
            .header("Authorization", format!("Bearer {token}"))
    }

    async fn decode<T: DeserializeOwned>(
        &self,
        response: reqwest::Response,
    ) -> Result<T, ApiError> {
        let status = response.status();
        let headers = response.headers().clone();
        let bytes = response
            .bytes()
            .await
            .map_err(|error| ApiError::network(&error))?;
        if !status.is_success() {
            return Err(error_from_response(status, &headers, &bytes));
        }
        serde_json::from_slice(&bytes).map_err(|error| ApiError {
            status: Some(status.as_u16()),
            message: "GitHub 返回了无法解析的数据".into(),
            detail: error.to_string(),
        })
    }

    pub async fn list_repos(&self, token: &str) -> Result<Vec<RepoRow>, ApiError> {
        let mut all = Vec::new();
        let mut page = 1u32;
        loop {
            let response = self
                .request(token, reqwest::Method::GET, "/user/repos")
                .query(&[
                    ("affiliation", "owner"),
                    ("sort", "updated"),
                    ("per_page", "100"),
                    ("page", &page.to_string()),
                ])
                .send()
                .await
                .map_err(|error| ApiError::network(&error))?;
            let repos: Vec<RepoDto> = self.decode(response).await?;
            let count = repos.len();
            all.extend(repos.into_iter().map(RepoDto::into_row));
            if count < 100 {
                break;
            }
            page += 1;
            if page > 100 {
                break;
            }
        }
        Ok(all)
    }

    /// 默认分支最新一次提交的时间。空仓库没有提交，返回 `None`。
    pub async fn latest_commit_at(
        &self,
        token: &str,
        full_name: &str,
        branch: &str,
    ) -> Result<Option<OffsetDateTime>, ApiError> {
        let mut query = vec![("per_page", "1")];
        if !branch.is_empty() {
            query.push(("sha", branch));
        }
        let response = self
            .request(
                token,
                reqwest::Method::GET,
                &format!("/repos/{full_name}/commits"),
            )
            .query(&query)
            .send()
            .await
            .map_err(|error| ApiError::network(&error))?;
        let commits: Vec<CommitDto> = self.decode(response).await?;
        Ok(commits.first().and_then(CommitDto::committed_at))
    }

    pub async fn parent_of(
        &self,
        token: &str,
        full_name: &str,
    ) -> Result<Option<(String, String)>, ApiError> {
        let response = self
            .request(token, reqwest::Method::GET, &format!("/repos/{full_name}"))
            .send()
            .await
            .map_err(|error| ApiError::network(&error))?;
        let repo: RepoDto = self.decode(response).await?;
        Ok(repo
            .parent
            .map(|parent| (parent.full_name, parent.default_branch)))
    }

    pub async fn compare(
        &self,
        token: &str,
        parent: &str,
        parent_branch: &str,
        owner: &str,
        branch: &str,
    ) -> Result<(u32, u32), ApiError> {
        let path = format!("/repos/{parent}/compare/{parent_branch}...{owner}:{branch}");
        let response = self
            .request(token, reqwest::Method::GET, &path)
            .send()
            .await
            .map_err(|error| ApiError::network(&error))?;
        let compare: CompareDto = self.decode(response).await?;
        Ok((compare.behind_by, compare.ahead_by))
    }

    pub async fn merge_upstream(
        &self,
        token: &str,
        full_name: &str,
        branch: &str,
    ) -> Result<Option<String>, ApiError> {
        let response = self
            .request(
                token,
                reqwest::Method::POST,
                &format!("/repos/{full_name}/merge-upstream"),
            )
            .json(&serde_json::json!({ "branch": branch }))
            .send()
            .await
            .map_err(|error| ApiError::network(&error))?;
        let merge: MergeDto = self.decode(response).await?;
        Ok(merge.merge_type)
    }
}

fn error_from_response(
    status: reqwest::StatusCode,
    headers: &reqwest::header::HeaderMap,
    bytes: &[u8],
) -> ApiError {
    let error = serde_json::from_slice::<ErrorDto>(bytes).unwrap_or(ErrorDto {
        message: String::new(),
        documentation_url: None,
    });
    let message = if error.message.is_empty() {
        match status.as_u16() {
            401 => "Token 无效或已过期".into(),
            403 => "没有权限或触发限流".into(),
            404 => "仓库不存在或不可访问".into(),
            409 => "与上游存在合并冲突".into(),
            code => format!("GitHub 请求失败（HTTP {code}）"),
        }
    } else {
        error.message
    };
    let mut detail = String::new();
    if let Some(url) = error.documentation_url {
        detail.push_str(&format!("文档：{url}\n"));
    }
    if status.as_u16() == 403
        && let Some(remaining) = headers.get("x-ratelimit-remaining")
    {
        detail.push_str(&format!(
            "剩余 API 额度：{}\n",
            remaining.to_str().unwrap_or("?")
        ));
    }
    if status.as_u16() == 403
        && let Some(reset) = headers.get("x-ratelimit-reset")
        && let Ok(seconds) = reset.to_str().unwrap_or("0").parse::<i64>()
        && let Ok(time) = time::OffsetDateTime::from_unix_timestamp(seconds)
    {
        let local =
            time.to_offset(time::UtcOffset::current_local_offset().unwrap_or(time::UtcOffset::UTC));
        detail.push_str(&format!("额度重置：{}", local));
    }
    ApiError {
        status: Some(status.as_u16()),
        message,
        detail: detail.trim().to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use time::format_description::well_known::Rfc3339;

    #[test]
    fn repo_dto_builds_a_shared_row() {
        let json = r#"{
            "id": 42,
            "full_name": "owner/repo",
            "name": "repo",
            "owner": {"login": "owner"},
            "fork": true,
            "description": "desc",
            "homepage": "",
            "default_branch": "main",
            "parent": {"full_name": "up/repo", "default_branch": "trunk"},
            "html_url": "https://github.com/owner/repo",
            "private": false,
            "archived": false,
            "stargazers_count": 7,
            "language": "Rust"
        }"#;
        let dto: RepoDto = serde_json::from_str(json).unwrap();
        let row = dto.into_row();
        assert_eq!(row.id, 42);
        assert_eq!(&*row.full_name, "owner/repo");
        assert!(row.fork);
        assert_eq!(row.homepage, None);
        assert_eq!(row.parent_full_name.as_deref(), Some("up/repo"));
        assert_eq!(row.stars, 7);
        // 最新提交时间由加载后的补取填上，DTO 转换阶段保持未知。
        assert_eq!(row.latest_commit_at, None);
    }

    #[test]
    fn commit_dto_prefers_the_committer_date() {
        let json = r#"[{
            "commit": {
                "author": {"date": "2026-12-01T10:00:00Z"},
                "committer": {"date": "2026-12-02T10:00:00Z"}
            }
        }]"#;
        let commits: Vec<CommitDto> = serde_json::from_str(json).unwrap();
        assert_eq!(
            commits.first().and_then(CommitDto::committed_at),
            Some(time::OffsetDateTime::parse("2026-12-02T10:00:00Z", &Rfc3339).unwrap())
        );
    }

    #[test]
    fn commit_dto_falls_back_to_the_author_date() {
        let json = r#"[{
            "commit": {"author": {"date": "2026-12-01T10:00:00Z"}}
        }]"#;
        let commits: Vec<CommitDto> = serde_json::from_str(json).unwrap();
        assert_eq!(
            commits.first().and_then(CommitDto::committed_at),
            Some(time::OffsetDateTime::parse("2026-12-01T10:00:00Z", &Rfc3339).unwrap())
        );
    }

    #[test]
    fn rfc3339_times_parse() {
        assert!(time::OffsetDateTime::parse("2026-12-01T10:00:00Z", &Rfc3339).is_ok());
    }
}
