use std::{
    fs::{self, OpenOptions},
    io::Write,
    path::PathBuf,
    sync::{Mutex, OnceLock},
    time::Instant,
};

use serde_json::json;

struct Stats {
    start: Instant,
    first_frame: bool,
    last: Instant,
    samples: Vec<f32>,
    path: PathBuf,
}

static STATS: OnceLock<Mutex<Stats>> = OnceLock::new();

pub fn init() {
    let args: Vec<String> = std::env::args().collect();
    if !args.iter().any(|arg| arg == "--stats") {
        return;
    }
    let path = std::env::var_os("GFS_STATS_PATH")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let base = std::env::var_os("LOCALAPPDATA")
                .map(PathBuf::from)
                .unwrap_or_else(std::env::temp_dir);
            base.join("github-fork-sync")
                .join("logs")
                .join("dioxus-stats.jsonl")
        });
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let now = Instant::now();
    let _ = STATS.set(Mutex::new(Stats {
        start: now,
        first_frame: true,
        last: now,
        samples: Vec::with_capacity(121),
        path,
    }));
}

pub fn frame() {
    let Some(stats) = STATS.get() else {
        return;
    };
    let mut stats = stats.lock().ok();
    let Some(stats) = stats.as_mut() else {
        return;
    };
    let now = Instant::now();
    if stats.first_frame {
        stats.first_frame = false;
        stats.last = now;
        append(
            &stats.path,
            &json!({
                "event": "first_frame",
                "startup_ms": (now - stats.start).as_secs_f64() * 1000.0,
            }),
        );
        return;
    }
    let elapsed = (now - stats.last).as_secs_f64() * 1000.0;
    stats.last = now;
    if elapsed > 250.0 {
        // 忽略空闲/失焦造成的长间隔，只统计连续渲染窗口。
        stats.samples.clear();
        return;
    }
    stats.samples.push(elapsed as f32);
    if stats.samples.len() >= 120 {
        let mut sorted = stats.samples.clone();
        sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let pick = |q: f32| {
            let index = ((sorted.len() - 1) as f32 * q).round() as usize;
            sorted[index]
        };
        append(
            &stats.path,
            &json!({
                "event": "frames",
                "count": sorted.len(),
                "p50_ms": pick(0.50),
                "p95_ms": pick(0.95),
                "max_ms": sorted[sorted.len() - 1],
            }),
        );
        stats.samples.clear();
    }
}

fn append(path: &PathBuf, value: &serde_json::Value) {
    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(file, "{value}");
    }
}
