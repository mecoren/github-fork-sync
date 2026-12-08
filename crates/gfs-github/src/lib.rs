use std::{
    collections::HashMap,
    fmt,
    sync::{Arc, Mutex},
    time::Duration,
};

use serde::{Deserialize, de::DeserializeOwned};
use time::{OffsetDateTime, format_description::well_known::Rfc3339};

use gfs_model::RepoRow;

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
    // 提交时间按「仓库 + 分支」缓存 ETag 与结果：刷新时命中 304 不消耗主配额。
    commit_cache: Arc<Mutex<HashMap<(String, String), CachedCommit>>>,
}

#[derive(Clone)]
struct CachedCommit {
    etag: String,
    committed_at: Option<OffsetDateTime>,
}

impl GithubClient {
    pub fn new() -> anyhow::Result<Self> {
        let http = reqwest::Client::builder()
            .user_agent(USER_AGENT)
            .connect_timeout(Duration::from_secs(10))
            .timeout(Duration::from_secs(30))
            .build()?;
        Ok(Self {
            http,
            commit_cache: Arc::new(Mutex::new(HashMap::new())),
        })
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
        let key = (full_name.to_owned(), branch.to_owned());
        let cached = self
            .commit_cache
            .lock()
            .expect("commit cache poisoned")
            .get(&key)
            .cloned();
        let mut query = vec![("per_page", "1")];
        if !branch.is_empty() {
            query.push(("sha", branch));
        }
        let mut request = self
            .request(
                token,
                reqwest::Method::GET,
                &format!("/repos/{full_name}/commits"),
            )
            .query(&query);
        if let Some(cached) = &cached {
            request = request.header(reqwest::header::IF_NONE_MATCH, cached.etag.clone());
        }
        let response = request
            .send()
            .await
            .map_err(|error| ApiError::network(&error))?;
        if response.status() == reqwest::StatusCode::NOT_MODIFIED {
            return Ok(cached.and_then(|cached| cached.committed_at));
        }
        let etag = response
            .headers()
            .get(reqwest::header::ETAG)
            .and_then(|value| value.to_str().ok())
            .map(str::to_owned);
        let commits: Vec<CommitDto> = self.decode(response).await?;
        let committed_at = commits.first().and_then(CommitDto::committed_at);
        if let Some(etag) = etag {
            self.commit_cache
                .lock()
                .expect("commit cache poisoned")
                .insert(key, CachedCommit { etag, committed_at });
        }
        Ok(committed_at)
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

fn header_text<'a>(headers: &'a reqwest::header::HeaderMap, name: &str) -> Option<&'a str> {
    headers.get(name).and_then(|value| value.to_str().ok())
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
    let raw_message = error.message;
    let lower_message = raw_message.to_ascii_lowercase();
    let remaining = header_text(headers, "x-ratelimit-remaining")
        .and_then(|value| value.trim().parse::<u64>().ok());
    let reset = header_text(headers, "x-ratelimit-reset")
        .and_then(|value| value.trim().parse::<i64>().ok())
        .and_then(|seconds| OffsetDateTime::from_unix_timestamp(seconds).ok());
    let retry_after =
        header_text(headers, "retry-after").and_then(|value| value.trim().parse::<u64>().ok());

    // 主限流看 remaining=0；仓库级 403 的文案比 retry-after 更明确，优先判为拦截；
    // 其余才看次级限流。不能因为状态码同为 403 就展示配额信息。
    let primary = remaining == Some(0) || lower_message.contains("api rate limit exceeded");
    let blocked = !primary
        && (lower_message.contains("repository access blocked")
            || status == reqwest::StatusCode::UNAVAILABLE_FOR_LEGAL_REASONS);
    let secondary = !primary
        && !blocked
        && (retry_after.is_some()
            || lower_message.contains("secondary rate limit")
            || status == reqwest::StatusCode::TOO_MANY_REQUESTS);

    let mut detail = String::new();
    if let Some(url) = error.documentation_url {
        detail.push_str(&format!("文档：{url}\n"));
    }

    let message = if primary {
        if let Some(remaining) = remaining {
            detail.push_str(&format!("剩余 API 额度：{remaining}\n"));
        }
        if let Some(reset) = reset {
            let local = reset
                .to_offset(time::UtcOffset::current_local_offset().unwrap_or(time::UtcOffset::UTC));
            detail.push_str(&format!("额度重置：{local}\n"));
        } else {
            detail.push_str("请等待配额窗口重置后重试。\n");
        }
        "API 配额已用尽".into()
    } else if secondary {
        detail.push_str("GitHub 次级限流（请求过于频繁），与剩余额度无关。\n");
        if let Some(seconds) = retry_after {
            detail.push_str(&format!("请等待 {seconds} 秒后重试。\n"));
        } else {
            detail.push_str("请至少等待 1 分钟后重试。\n");
        }
        "请求过于频繁".into()
    } else if blocked {
        detail.push_str("GitHub 返回：Repository access blocked\n");
        detail.push_str("该仓库或其上游仓库被限制访问，也可能是组织限制了第三方应用。\n");
        detail.push_str("这不是 API 额度问题，等待额度重置不会恢复；请在浏览器打开该仓库确认。\n");
        "仓库访问被 GitHub 拦截".into()
    } else if raw_message.is_empty() {
        match status.as_u16() {
            401 => "Token 无效或已过期".into(),
            403 => "没有权限访问该资源".into(),
            404 => "仓库不存在或不可访问".into(),
            409 => "与上游存在合并冲突".into(),
            code => format!("GitHub 请求失败（HTTP {code}）"),
        }
    } else {
        raw_message
    };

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

    fn header_map(pairs: &[(&str, &str)]) -> reqwest::header::HeaderMap {
        let mut headers = reqwest::header::HeaderMap::new();
        for (name, value) in pairs {
            headers.insert(
                reqwest::header::HeaderName::from_bytes(name.as_bytes()).unwrap(),
                reqwest::header::HeaderValue::from_str(value).unwrap(),
            );
        }
        headers
    }

    #[test]
    fn blocked_repository_is_not_reported_as_a_rate_limit() {
        // 配额充足但仓库被拦截：不能展示“剩余额度/重置时间”，否则会误导成限流。
        let headers = header_map(&[
            ("x-ratelimit-remaining", "4772"),
            ("x-ratelimit-reset", "1700000000"),
            // 即使 403 同时带了 retry-after，仓库拦截的文案也比限流信号更明确。
            ("retry-after", "30"),
        ]);
        let error = error_from_response(
            reqwest::StatusCode::FORBIDDEN,
            &headers,
            br#"{"message":"Repository access blocked"}"#,
        );
        assert_eq!(error.status, Some(403));
        assert!(error.message.contains("拦截"));
        assert!(error.detail.contains("Repository access blocked"));
        assert!(!error.detail.contains("剩余 API 额度"));
        assert!(!error.detail.contains("额度重置："));
    }

    #[test]
    fn legal_block_uses_the_same_message() {
        let error = error_from_response(
            reqwest::StatusCode::UNAVAILABLE_FOR_LEGAL_REASONS,
            &reqwest::header::HeaderMap::new(),
            br#"{"message":"Repository access blocked"}"#,
        );
        assert!(error.message.contains("拦截"));
    }

    #[test]
    fn primary_rate_limit_reports_the_reset() {
        let headers = header_map(&[
            ("x-ratelimit-remaining", "0"),
            ("x-ratelimit-reset", "1700000000"),
        ]);
        let error = error_from_response(
            reqwest::StatusCode::FORBIDDEN,
            &headers,
            br#"{"message":"API rate limit exceeded for user ID 1."}"#,
        );
        assert_eq!(error.message, "API 配额已用尽");
        assert!(error.detail.contains("剩余 API 额度：0"));
        assert!(error.detail.contains("额度重置："));
    }

    #[test]
    fn secondary_rate_limit_uses_retry_after() {
        let headers = header_map(&[("x-ratelimit-remaining", "4772"), ("retry-after", "30")]);
        let error = error_from_response(
            reqwest::StatusCode::FORBIDDEN,
            &headers,
            br#"{"message":"You have exceeded a secondary rate limit."}"#,
        );
        assert_eq!(error.message, "请求过于频繁");
        assert!(error.detail.contains("请等待 30 秒后重试"));
        assert!(!error.detail.contains("剩余 API 额度"));
    }

    #[test]
    fn unknown_403_keeps_the_github_message() {
        let error = error_from_response(
            reqwest::StatusCode::FORBIDDEN,
            &reqwest::header::HeaderMap::new(),
            br#"{"message":"Resource not accessible by integration"}"#,
        );
        assert_eq!(error.message, "Resource not accessible by integration");
    }
}
