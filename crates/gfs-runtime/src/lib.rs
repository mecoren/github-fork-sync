use std::{
    future::Future,
    sync::{Arc, Mutex},
    time::Duration,
};

use async_channel::{Receiver, Sender, unbounded};
use futures_util::StreamExt;

use gfs_github::{ApiError, GithubClient};
use gfs_model::{RepoRow, RepoStatus};

/// GitHub 对内容生成请求限制为 80 次/分钟；同步是批量写请求，串行且留出间隔。
const SYNC_INTERVAL: Duration = Duration::from_millis(1_100);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Check,
    Sync,
}

#[derive(Clone, Debug)]
pub enum SyncOutcome {
    Updated(String),
    Latest,
    Conflict,
    Failed(ApiError),
}

#[derive(Clone, Debug)]
pub enum AppEvent {
    Loaded {
        session: u64,
        repos: Vec<RepoRow>,
    },
    LoadFailed {
        session: u64,
        error: ApiError,
    },
    Status {
        session: u64,
        id: u64,
        status: RepoStatus,
    },
    Progress {
        session: u64,
        phase: Phase,
        done: usize,
        total: usize,
    },
    CheckFinished {
        session: u64,
        total: usize,
    },
    SyncResult {
        session: u64,
        id: u64,
        outcome: SyncOutcome,
    },
    SyncFinished {
        session: u64,
        updated: usize,
        latest: usize,
        conflict: usize,
        failed: usize,
    },
}

pub struct AppRuntime {
    runtime: tokio::runtime::Runtime,
    client: Arc<GithubClient>,
    tx: Sender<AppEvent>,
    // 刷新/切 Token 后旧会话的任务仍在发请求，只靠 session 过滤会白耗配额；
    // 保留句柄，新加载开始时取消旧任务。
    tasks: Mutex<Vec<tokio::task::JoinHandle<()>>>,
}

impl AppRuntime {
    pub fn new() -> anyhow::Result<(Self, Receiver<AppEvent>)> {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .thread_name("github-fork-sync-net")
            .build()?;
        let (tx, rx) = unbounded();
        Ok((
            Self {
                runtime,
                client: Arc::new(GithubClient::new()?),
                tx,
                tasks: Mutex::new(Vec::new()),
            },
            rx,
        ))
    }

    fn spawn_task(&self, task: impl Future<Output = ()> + Send + 'static) {
        let handle = self.runtime.spawn(task);
        self.tasks.lock().expect("task list poisoned").push(handle);
    }

    fn cancel_tasks(&self) {
        let tasks = std::mem::take(&mut *self.tasks.lock().expect("task list poisoned"));
        for task in tasks {
            task.abort();
        }
    }

    pub fn load_repos(&self, session: u64, token: String, concurrency: usize) {
        self.cancel_tasks();
        let client = self.client.clone();
        let tx = self.tx.clone();
        self.spawn_task(async move {
            let mut repos = match client.list_repos(&token).await {
                Ok(repos) => repos,
                Err(error) => {
                    let _ = tx.send(AppEvent::LoadFailed { session, error }).await;
                    return;
                }
            };
            // 列表接口只带仓库级 updated_at，Fork 快进同步不会刷新它；
            // 这里逐仓库补取默认分支最新提交时间，受并发设置限制。
            // 单个仓库读取失败时保持 None（列表显示 —），不影响整体加载。
            // 任务只持有仓库标识的拷贝，避免与后面的可变写入产生借用冲突。
            let mut tasks = Vec::with_capacity(repos.len());
            for (index, row) in repos.iter().enumerate() {
                let client = client.clone();
                let token = token.clone();
                let full_name = row.full_name.to_string();
                let branch = row.default_branch.to_string();
                tasks.push(async move {
                    let time = client
                        .latest_commit_at(&token, &full_name, &branch)
                        .await
                        .ok()
                        .flatten();
                    (index, time)
                });
            }
            let mut times = vec![None; repos.len()];
            let mut stream = futures_util::stream::iter(tasks).buffer_unordered(concurrency.max(1));
            while let Some((index, time)) = stream.next().await {
                if let Some(slot) = times.get_mut(index) {
                    *slot = time;
                }
            }
            for (row, time) in repos.iter_mut().zip(times) {
                row.latest_commit_at = time;
            }
            let _ = tx.send(AppEvent::Loaded { session, repos }).await;
        });
    }

    pub fn check_status(
        &self,
        session: u64,
        token: String,
        rows: Vec<RepoRow>,
        concurrency: usize,
    ) {
        let client = self.client.clone();
        let tx = self.tx.clone();
        self.spawn_task(async move {
            let total = rows.len();
            let tasks = rows.into_iter().map(|row| {
                let client = client.clone();
                let token = token.clone();
                let tx = tx.clone();
                async move {
                    let status = check_one(&client, &token, &row).await;
                    let _ = tx
                        .send(AppEvent::Status {
                            session,
                            id: row.id,
                            status,
                        })
                        .await;
                }
            });
            let mut done = 0;
            let mut stream = futures_util::stream::iter(tasks).buffer_unordered(concurrency.max(1));
            while stream.next().await.is_some() {
                done += 1;
                let _ = tx
                    .send(AppEvent::Progress {
                        session,
                        phase: Phase::Check,
                        done,
                        total,
                    })
                    .await;
            }
            let _ = tx.send(AppEvent::CheckFinished { session, total }).await;
        });
    }

    pub fn sync(&self, session: u64, token: String, rows: Vec<RepoRow>, _concurrency: usize) {
        let client = self.client.clone();
        let tx = self.tx.clone();
        self.spawn_task(async move {
            let total = rows.len();
            for (index, row) in rows.into_iter().enumerate() {
                // GitHub 的内容生成请求限制为 80 次/分钟，merge-upstream 是写请求；
                // 这里忽略并发设置串行执行，并给相邻请求留出间隔，避免触发次级限流。
                if index > 0 {
                    tokio::time::sleep(SYNC_INTERVAL).await;
                }
                let outcome = match client
                    .merge_upstream(&token, &row.full_name, &row.default_branch)
                    .await
                {
                    Ok(Some(kind)) if kind == "none" => SyncOutcome::Latest,
                    Ok(Some(kind)) if kind == "merge" => {
                        SyncOutcome::Updated("已同步（合并提交）".into())
                    }
                    Ok(_) => SyncOutcome::Updated("已同步".into()),
                    Err(error) if error.status == Some(409) => SyncOutcome::Conflict,
                    Err(error) => SyncOutcome::Failed(error),
                };
                let _ = tx
                    .send(AppEvent::SyncResult {
                        session,
                        id: row.id,
                        outcome,
                    })
                    .await;
                let _ = tx
                    .send(AppEvent::Progress {
                        session,
                        phase: Phase::Sync,
                        done: index + 1,
                        total,
                    })
                    .await;
            }
            // The per-row outcomes are counted on the UI side; this final
            // event only releases the busy state and shows the summary.
            let _ = tx
                .send(AppEvent::SyncFinished {
                    session,
                    updated: 0,
                    latest: 0,
                    conflict: 0,
                    failed: 0,
                })
                .await;
        });
    }
}

async fn check_one(client: &GithubClient, token: &str, row: &RepoRow) -> RepoStatus {
    let parent = match (&row.parent_full_name, &row.parent_default_branch) {
        (Some(full_name), Some(branch)) => Some((full_name.to_string(), branch.to_string())),
        _ => match client.parent_of(token, &row.full_name).await {
            Ok(parent) => parent,
            Err(error) if error.status == Some(404) => {
                return RepoStatus::problem(
                    "父仓库不可用",
                    "无法获取上游父仓库信息。可能上游仓库已被删除、已转为私有，或当前 Token 没有访问权限。",
                );
            }
            Err(error) => return RepoStatus::problem("检查失败", error.display_text()),
        },
    };
    let Some((parent_full_name, parent_branch)) = parent else {
        return RepoStatus::problem(
            "父仓库不可用",
            "该仓库不是 Fork，或 GitHub 没有返回上游父仓库信息。",
        );
    };
    match client
        .compare(
            token,
            &parent_full_name,
            &parent_branch,
            &row.owner,
            &row.default_branch,
        )
        .await
    {
        Ok((behind, ahead)) if behind > 0 => RepoStatus::behind(behind, ahead),
        Ok((_, ahead)) if ahead > 0 => RepoStatus::ahead(ahead),
        Ok(_) => RepoStatus::latest(),
        Err(error) => RepoStatus::problem("检查失败", error.display_text()),
    }
}
