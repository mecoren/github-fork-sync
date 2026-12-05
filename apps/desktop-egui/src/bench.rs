use std::{
    fs::OpenOptions,
    io::Write,
    path::PathBuf,
    time::{Duration, Instant},
};

use serde_json::json;

/// `--stats` 下的轻量性能记录：启动里程碑、首帧、帧耗时 p50/p95。
/// 默认关闭，日常运行无额外开销。
pub struct Stats {
    pub enabled: bool,
    path: PathBuf,
    started: Instant,
    frames: Vec<f32>,
    window_start: Instant,
    first_frame: bool,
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
                        .join("egui-stats.jsonl")
                })
            })
            .unwrap_or_else(|| PathBuf::from("egui-stats.jsonl"));
        let stats = Self {
            enabled,
            path,
            started,
            frames: Vec::new(),
            window_start: Instant::now(),
            first_frame: true,
        };
        if enabled {
            stats.write(json!({
                "app": "egui",
                "event": "process_start",
                "ms": started.elapsed().as_secs_f64() * 1000.
            }));
        }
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

    pub fn frame(&mut self) {
        if !self.enabled {
            return;
        }
        if self.first_frame {
            self.first_frame = false;
            self.write(json!({
                "app": "egui",
                "event": "first_frame",
                "ms": self.started.elapsed().as_secs_f64() * 1000.
            }));
        }
        let now = Instant::now();
        let frame_ms = now
            .saturating_duration_since(self.window_start)
            .as_secs_f64()
            * 1000.;
        self.frames.push(frame_ms as f32);
        self.window_start = now;
        if self.frames.len() >= 120 {
            let mut sorted = self.frames.clone();
            sorted.sort_by(f32::total_cmp);
            let p50 = sorted[sorted.len() / 2];
            let p95 = sorted[((sorted.len() as f32 * 0.95) as usize).min(sorted.len() - 1)];
            self.write(json!({
                "app": "egui",
                "event": "frames",
                "count": sorted.len(),
                "p50_ms": p50,
                "p95_ms": p95,
                "max_ms": sorted[sorted.len() - 1],
            }));
            self.frames.clear();
        }
    }

    pub fn mark(&self, event: &str, duration: Duration) {
        self.write(json!({
            "app": "egui",
            "event": event,
            "ms": duration.as_secs_f64() * 1000.
        }));
    }
}
