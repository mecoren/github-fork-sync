use dioxus_native::prelude::*;
use gfs_state::icon_name::Icon;

use crate::{
    app::AppModel,
    icons::IconView,
    ui::widgets::{Button, Tone},
};

#[component]
pub fn Details() -> Element {
    let model = use_context::<AppModel>();
    let _ = (model.revision)();
    let theme = model.theme();
    let palette = theme.palette;
    let (repo, status, busy, shown, width, dragging) = {
        let state = model.state.borrow();
        (
            state.detail_repo().cloned(),
            state.detail_id.and_then(|id| state.status_of(id).cloned()),
            state.checking || state.syncing,
            state.settings.value.details_shown,
            state.clamp_details_width(state.settings.value.details_width),
            state.details_drag.is_some(),
        )
    };
    let Some(repo) = repo else {
        return rsx! { DetailsEmpty {} };
    };
    if !shown {
        return rsx! { DetailsEmpty {} };
    }

    let border = palette.stroke.css();
    let layer = palette.layer.css();
    let ink = palette.ink.css();
    let muted = palette.muted.css();
    let faint = palette.faint.css();
    let accent = palette.accent.css();
    let hover_strong = palette.hover_strong.css();
    let danger = palette.danger.css();
    let danger_border = palette.danger.with_alpha(0.35).css();
    let danger_bg = palette.danger.with_alpha(0.08).css();
    let font = theme.font(12.0);
    let value_font = theme.font(12.5);
    let name_font = theme.font(14.0);
    let status_font = theme.font(12.5);
    let meta_font = theme.font(11.5);
    let badge_font = theme.font(10.5);
    let model_open = model.clone();
    let model_check = model.clone();
    let model_sync = model.clone();
    let mut model_drag = model.clone();
    let mut model_drag_start = model.clone();
    let mut model_end_drag = model.clone();
    let id = repo.id;
    let html_url = repo.html_url.to_string();
    let parent_url = repo
        .parent_full_name
        .as_ref()
        .map(|name| format!("https://github.com/{name}"));
    let parent_label = repo
        .parent_full_name
        .as_ref()
        .map(|name| name.to_string())
        .unwrap_or_else(|| "—".to_owned());
    let parent_display = parent_url.clone().unwrap_or_else(|| "—".to_owned());
    let html_display = html_url.clone();
    let status_kind = status.as_ref().map(|status| status.kind);
    let status_text = status
        .as_ref()
        .map(|status| status.text.to_string())
        .unwrap_or_else(|| "未检查".to_owned());
    let status_detail = status.as_ref().and_then(|status| status.detail.clone());
    let status_color = status_kind
        .map(|kind| palette.status(kind).css())
        .unwrap_or_else(|| faint.clone());
    let grip_color = if dragging {
        accent.clone()
    } else {
        palette.stroke_strong.css()
    };
    let grip_opacity = if dragging { "1" } else { "0" };
    let description = if repo.description.is_empty() {
        "暂无描述".to_owned()
    } else {
        repo.description.to_string()
    };
    let absolute_updated = repo
        .latest_commit_at
        .map(gfs_model::format::absolute_time)
        .unwrap_or_else(|| "—".to_owned());

    rsx! {
        div {
            style: "position:relative;width:{width}px;flex:0 0 {width}px;height:100%;display:flex;flex-direction:column;border-left:1px solid {border};background:{layer};min-width:0;",
            class: "g-details",
            div {
                style: "position:absolute;left:-4px;top:0;bottom:0;width:8px;cursor:col-resize;",
                onmousedown: move |event| {
                    event.stop_propagation();
                    model_drag_start.update(|app| app.begin_details_drag(event.client_coordinates().x as f32));
                },
            }
            div {
                class: "g-details-grip",
                style: "position:absolute;left:-1px;top:50%;margin-top:-16px;width:2px;height:32px;border-radius:1px;background:{grip_color};opacity:{grip_opacity};",
            }
            div {
                style: "padding:12px 16px;display:flex;align-items:center;gap:8px;border-bottom:1px solid {border};flex:0 0 auto;",
                IconView { icon: if repo.fork { Icon::GitFork } else { Icon::Book }, size: 20.0, color: accent.clone() }
                div { style: "font-size:{name_font}px;color:{ink};flex:1;min-width:0;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;", "{repo.full_name}" }
                div {
                    style: "height:18px;padding:0 7px;display:flex;align-items:center;border-radius:9px;background:{hover_strong};font-size:{badge_font}px;color:{muted};",
                    if repo.private { "Private" } else { "Public" }
                }
            }
            div { style: "padding:12px 16px 0 16px;font-size:{font}px;color:{muted};line-height:1.4;", "{description}" }
            div { style: "padding:8px 16px 0 16px;display:flex;flex-direction:column;gap:4px;",
                div { style: "display:flex;gap:8px;font-size:{meta_font}px;",
                    span { style: "width:56px;flex:0 0 56px;color:{faint};", "上游仓库" }
                    button {
                        class: "g-link",
                        style: "color:{accent};text-align:left;min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;",
                        onclick: move |_| {
                            if let Some(url) = &parent_url {
                                let _ = webbrowser::open(url);
                            }
                        },
                        "{parent_display}"
                    }
                }
                div { style: "display:flex;gap:8px;font-size:{meta_font}px;",
                    span { style: "width:56px;flex:0 0 56px;color:{faint};", "本项目" }
                    button {
                        class: "g-link",
                        style: "color:{accent};text-align:left;min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;",
                        onclick: move |_| {
                            let _ = webbrowser::open(&html_url);
                        },
                        "{html_display}"
                    }
                }
            }
            div {
                style: "flex:1;min-height:0;overflow-y:auto;overflow-x:hidden;padding:16px;display:flex;flex-direction:column;gap:12px;",
                div {
                    style: "display:flex;align-items:center;gap:7px;padding:8px 10px;border-radius:6px;",
                    div { style: "width:7px;height:7px;border-radius:50%;background:{status_color};flex:0 0 auto;" }
                    span { style: "font-size:{status_font}px;color:{ink};", "{status_text}" }
                }
                if let Some(detail) = status_detail {
                    div {
                        style: "padding:10px;border-radius:6px;border:1px solid {danger_border};background:{danger_bg};font-size:{meta_font}px;color:{ink};line-height:1.4;",
                        "{detail}"
                    }
                }
                div { style: "display:flex;flex-direction:column;gap:12px;",
                    {info_row("默认分支", repo.default_branch.to_string(), &faint, &ink, &font, &value_font)}
                    {info_row("上游仓库", parent_label.clone(), &faint, &ink, &font, &value_font)}
                    {info_row("语言", repo.language.as_deref().unwrap_or("—").to_owned(), &faint, &ink, &font, &value_font)}
                    {info_row("Stars", repo.stars.to_string(), &faint, &ink, &font, &value_font)}
                    {info_row("最新提交", absolute_updated, &faint, &ink, &font, &value_font)}
                }
                if let Some(homepage) = &repo.homepage {
                    button {
                        class: "g-link",
                        style: "font-size:{font}px;color:{accent};text-align:left;align-self:flex-start;",
                        onclick: {
                            let url = homepage.to_string();
                            move |_| { let _ = webbrowser::open(&url); }
                        },
                        "{homepage}"
                    }
                }
            }
            div {
                style: "padding:12px;display:flex;gap:8px;border-top:1px solid {border};flex:0 0 auto;",
                div { style: "flex:1;", Button { label: "打开".to_owned(), icon: Some(Icon::SquareArrowOutUpRight), stretch: true, tooltip: Some("在浏览器中打开仓库".to_owned()), onclick: move |_| { let _ = model_open.state.borrow().detail_repo().map(|repo| repo.html_url.to_string()).map(|url| webbrowser::open(&url)); } } }
                div { style: "flex:1;", Button { label: "检查".to_owned(), icon: Some(Icon::RefreshCw), stretch: true, disabled: busy, tooltip: Some("检查此仓库的上游状态".to_owned()), onclick: move |_| model_check.update(|app| app.check_single(id)) } }
                div { style: "flex:1;", Button { label: "同步".to_owned(), icon: Some(Icon::GitFork), tone: Tone::Accent, stretch: true, disabled: busy, tooltip: Some("同步此 Fork 的默认分支".to_owned()), onclick: move |_| model_sync.update(|app| app.sync_single(id)) } }
            }
            if dragging {
                div {
                    style: "position:fixed;left:0;top:0;right:0;bottom:0;cursor:col-resize;",
                    onmousemove: move |event| {
                        model_drag.update(|app| app.drag_details(event.client_coordinates().x as f32));
                    },
                    onmouseup: move |_| {
                        model_end_drag.update(|app| app.end_details_drag());
                    },
                }
            }
        }
    }
}

fn info_row(
    label: &'static str,
    value: String,
    faint: &str,
    ink: &str,
    label_font: &f32,
    value_font: &f32,
) -> Element {
    rsx! {
        div { style: "display:flex;gap:12px;align-items:baseline;",
            span { style: "width:76px;flex:0 0 76px;font-size:{label_font}px;color:{faint};", "{label}" }
            span { style: "font-size:{value_font}px;color:{ink};min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;", "{value}" }
        }
    }
}

#[component]
fn DetailsEmpty() -> Element {
    let model = use_context::<AppModel>();
    let _ = (model.revision)();
    let theme = model.theme();
    let palette = theme.palette;
    let width = {
        let state = model.state.borrow();
        state.clamp_details_width(state.settings.value.details_width)
    };
    let border = palette.stroke.css();
    let layer = palette.layer.css();
    let title = theme.font(13.5);
    let hint = theme.font(12.5);
    let ink = palette.ink.css();
    let muted = palette.muted.css();
    rsx! {
        div {
            style: "width:{width}px;flex:0 0 {width}px;height:100%;display:flex;flex-direction:column;align-items:center;justify-content:center;gap:10px;padding:24px;border-left:1px solid {border};background:{layer};text-align:center;",
            IconView { icon: Icon::Inbox, size: 40.0, color: palette.faint.css() }
            div { style: "font-size:{title}px;color:{ink};", "选择仓库" }
            div { style: "font-size:{hint}px;color:{muted};line-height:1.5;", "单击列表中的仓库查看详细信息、上游状态与操作。" }
        }
    }
}
