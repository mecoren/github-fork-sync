//! `--stats` 下的轻量性能记录：启动里程碑、首帧、帧间隔分位。
//! 事件格式与 egui 端的 bench.rs 一致（app 字段为 "slint"），
//! 供 scripts/measure-performance.ps1 采集；默认关闭，日常运行无额外开销。

use std::{
    fs::OpenOptions,
    io::Write,
    path::PathBuf,
    time::{Duration, Instant},
};

use serde_json::json;

/// 超过这个间隔的两次渲染之间界面是空闲的，不计入帧间隔统计。
const ACTIVE_GAP: Duration = Duration::from_millis(250);

pub struct Stats {
    enabled: bool,
    path: PathBuf,
    started: Instant,
    intervals: Vec<f32>,
    last_frame: Option<Instant>,
    idle_gaps: usize,
}

impl Stats {
    pub fn new(started: Instant) -> Self {
        let enabled = std::env::args().any(|arg| arg == "--stats");
        let path = std::env::var_os("GFS_STATS_PATH")
            .map(PathBuf::from)
            .or_else(|| {
                std::env::var_os("LOCALAPPDATA").map(|root| {
                    PathBuf::from(root)
                        .join("github-fork-sync")
                        .join("logs")
                        .join("slint-stats.jsonl")
                })
            })
            .unwrap_or_else(|| PathBuf::from("slint-stats.jsonl"));
        let stats = Self {
            enabled,
            path,
            started,
            intervals: Vec::new(),
            last_frame: None,
            idle_gaps: 0,
        };
        stats.write(json!({
            "app": "slint",
            "event": "process_start",
            "ms": started.elapsed().as_secs_f64() * 1000.,
        }));
        stats
    }

    fn write(&self, value: serde_json::Value) {
        if !self.enabled {
            return;
        }
        if let Some(parent) = self.path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(mut file) = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)
        {
            let _ = writeln!(file, "{value}");
        }
    }

    /// 每次开始渲染一帧时调用。
    pub fn frame(&mut self) {
        if !self.enabled {
            return;
        }
        let now = Instant::now();
        match self.last_frame {
            None => self.write(json!({
                "app": "slint",
                "event": "first_frame",
                "ms": self.started.elapsed().as_secs_f64() * 1000.,
            })),
            Some(last) => {
                let gap = now.saturating_duration_since(last);
                if gap <= ACTIVE_GAP {
                    self.intervals.push(gap.as_secs_f64() as f32 * 1000.);
                } else {
                    self.idle_gaps += 1;
                }
            }
        }
        self.last_frame = Some(now);
        if self.intervals.len() >= 120 {
            let mut sorted = self.intervals.clone();
            sorted.sort_by(f32::total_cmp);
            let p50 = sorted[sorted.len() / 2];
            let p95 = sorted[((sorted.len() as f32 * 0.95) as usize).min(sorted.len() - 1)];
            self.write(json!({
                "app": "slint",
                "event": "frames",
                "count": sorted.len(),
                "p50_ms": p50,
                "p95_ms": p95,
                "max_ms": sorted[sorted.len() - 1],
                "idle_gaps": self.idle_gaps,
            }));
            self.intervals.clear();
            self.idle_gaps = 0;
        }
    }
}
