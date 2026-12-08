use dioxus_native::prelude::*;
use gfs_runtime::Phase;

use crate::{app::AppModel, ui::widgets::Spinner};

#[component]
pub fn StatusBar() -> Element {
    let model = use_context::<AppModel>();
    let _ = (model.revision)();
    let theme = model.theme();
    let palette = theme.palette;
    let state = model.state.borrow();
    let token_name = state
        .active_token_name()
        .map(str::to_owned)
        .unwrap_or_else(|| "未选择 Token".to_owned());
    let has_token = state.active_token().is_some();
    let repos = state.repos.len();
    let forks = state.repos.iter().filter(|row| row.fork).count();
    let progress = state.progress;
    let selected = state.sync_selected.len();
    let concurrency = state.settings.value.concurrency;
    drop(state);

    let font = theme.font(12.0);
    // 与 GPUI 一致：高度由 12px 正文行高与上下内边距推导，随字号缩放。
    let height = gfs_state::layout::status_bar_height(theme.scale_ratio());
    let muted = palette.muted.css();
    let faint = palette.faint.css();
    let accent = palette.accent.css();
    let success = palette.success.css();
    let stroke = palette.stroke.css();
    let dot = if has_token { success } else { faint.clone() };
    let progress_ui = progress.map(|(phase, done, total)| {
        let label = match phase {
            Phase::Check => "检查",
            Phase::Sync => "同步",
        };
        let fill = if total > 0 {
            done as f32 / total as f32 * 100.0
        } else {
            0.0
        };
        (label, fill, done, total)
    });

    rsx! {
        div {
            style: "height:{height}px;flex:0 0 {height}px;display:flex;align-items:center;gap:12px;padding:6px 16px 8px 16px;font-size:{font}px;color:{faint};min-width:0;",
            div { style: "width:6px;height:6px;border-radius:50%;background:{dot};flex:0 0 auto;" }
            span { style: "color:{muted};white-space:nowrap;overflow:hidden;text-overflow:ellipsis;", "{token_name}" }
            span { "·" }
            span { style: "white-space:nowrap;", "{repos} 个仓库 / {forks} 个 Fork" }
            div { style: "flex:1;" }
            if let Some((label, fill, done, total)) = progress_ui {
                div {
                    style: "display:flex;align-items:center;gap:8px;",
                    Spinner { size: 12.0, color: accent.clone() }
                    span { style: "white-space:nowrap;", "{label} {done}/{total} {label}中" }
                    div {
                        style: "width:120px;height:3px;border-radius:1.5px;background:{stroke};overflow:hidden;",
                        div {
                            style: "height:3px;width:{fill:.2}%;background:{accent};",
                        }
                    }
                }
            }
            span { style: "white-space:nowrap;", "已选 {selected} · {concurrency} 并发" }
        }
    }
}
