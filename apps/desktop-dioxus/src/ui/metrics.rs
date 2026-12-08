use dioxus_native::prelude::*;

use crate::{app::AppModel, theme};

#[component]
pub fn MetricsBand() -> Element {
    let model = use_context::<AppModel>();
    let _ = (model.revision)();
    let theme = model.theme();
    let palette = theme.palette;
    let state = model.state.borrow();
    let total = state.repos.len();
    let forks = state.repos.iter().filter(|row| row.fork).count();
    let behind = state.counts.behind;
    let selected = state.sync_selected.len();
    drop(state);

    let label_font = theme.font(12.0);
    let value_font = theme.font(22.0);
    let hint_font = theme.font(12.0);
    let ink = palette.ink.css();
    let muted = palette.muted.css();
    let accent = palette.accent.css();
    let warning = palette.warning.css();
    let surface = palette.surface.css();
    let stroke = palette.stroke.css();
    let display = theme::DISPLAY;

    let cell = |title: &'static str, value: usize, color: &str, hint: &'static str, dot: &str| {
        rsx! {
            div {
                style: "display:flex;flex-direction:column;justify-content:center;gap:3px;padding:0 12px;flex:1;min-width:0;border-left:1px solid {stroke};",
                div {
                    style: "display:flex;align-items:center;gap:6px;",
                    div { style: "width:6px;height:6px;border-radius:50%;background:{dot};flex:0 0 auto;" }
                    div { style: "font-size:{label_font}px;color:{muted};white-space:nowrap;", "{title}" }
                }
                div {
                    style: "font-family:{display};font-size:{value_font}px;font-weight:330;line-height:1.05;color:{color};font-variant-numeric:tabular-nums;",
                    "{value}"
                }
                div { style: "font-size:{hint_font}px;color:{muted};white-space:nowrap;overflow:hidden;text-overflow:ellipsis;", "{hint}" }
            }
        }
    };

    rsx! {
        div {
            style: "height:78px;margin:12px 0;display:flex;border:1px solid {stroke};border-radius:8px;background:{surface};overflow:hidden;flex:0 0 78px;",
            div {
                style: "display:flex;flex-direction:column;justify-content:center;gap:3px;padding:0 12px;flex:1;min-width:0;",
                div {
                    style: "display:flex;align-items:center;gap:6px;",
                    div { style: "width:6px;height:6px;border-radius:50%;background:{muted};flex:0 0 auto;" }
                    div { style: "font-size:{label_font}px;color:{muted};white-space:nowrap;", "仓库总数" }
                }
                div { style: "font-family:{display};font-size:{value_font}px;font-weight:330;line-height:1.05;color:{ink};font-variant-numeric:tabular-nums;", "{total}" }
                div { style: "font-size:{hint_font}px;color:{muted};", "已加载到本地的仓库" }
            }
            {cell("Fork 数", forks, &accent, "可检查与同步的 Fork", &accent)}
            {cell("落后上游", behind, &warning, "默认分支落后于上游", &warning)}
            {cell("已选 Fork", selected, &accent, "将参与批量同步", &accent)}
        }
    }
}

#[allow(dead_code)]
fn display_font(theme: &theme::ThemeState) -> String {
    format!("font-size:{:.2}px;", theme.font(22.0))
}
