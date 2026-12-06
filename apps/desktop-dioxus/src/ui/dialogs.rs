use dioxus_native::prelude::*;
use gfs_app_core::{icon_name::Icon, state::DialogKind};

use crate::{
    app::AppModel,
    icons::IconView,
    ui::widgets::{Button, Tone},
};

#[component]
pub fn Dialogs() -> Element {
    let model = use_context::<AppModel>();
    let _ = (model.revision)();
    let theme = model.theme();
    let palette = theme.palette;
    let Some((kind, count)) = ({
        let state = model.state.borrow();
        state
            .dialog
            .as_ref()
            .map(|dialog| (dialog.kind.clone(), dialog.count))
    }) else {
        return rsx! {};
    };
    let (icon, icon_color, title, body, confirm_label, tone) = match &kind {
        DialogKind::SyncConfirm => (
            Icon::GitFork,
            palette.accent,
            "同步选中的 Fork".to_owned(),
            format!(
                "确定同步 {count} 个 Fork？\n\n将把它们的默认分支更新到上游最新；如果 Fork 有本地改动，可能产生合并提交或冲突。"
            ),
            "开始同步".to_owned(),
            Tone::Accent,
        ),
        DialogKind::DeleteToken { name, .. } => (
            Icon::TriangleAlert,
            palette.danger,
            "删除 Token".to_owned(),
            format!("确定删除「{name}」？此操作无法撤销。"),
            "删除".to_owned(),
            Tone::Danger,
        ),
    };
    let flyout = palette.flyout_opaque().css();
    let stroke = palette.stroke.css();
    let ink = palette.ink.css();
    let muted = palette.muted.css();
    let title_font = theme.font(15.0);
    let body_font = theme.font(12.5);
    let mut model_cancel = model.clone();
    let mut model_confirm = model.clone();

    rsx! {
        div {
            style: "position:fixed;left:0;top:0;right:0;bottom:0;display:flex;align-items:center;justify-content:center;",
            onclick: move |event: MouseEvent| event.stop_propagation(),
            div {
                style: "position:absolute;left:0;top:0;right:0;bottom:0;background:#000000;opacity:0.28;",
            }
            div {
                style: "position:relative;width:440px;padding:20px;border-radius:8px;border:1px solid {stroke};background:{flyout};display:flex;flex-direction:column;gap:16px;",
                onclick: move |event: MouseEvent| event.stop_propagation(),
                div { style: "display:flex;align-items:center;gap:8px;",
                    IconView { icon, size: 20.0, color: icon_color.css() }
                    div { style: "font-size:{title_font};color:{ink};", "{title}" }
                }
                div { style: "font-size:{body_font};line-height:1.6;color:{muted};white-space:pre-wrap;", "{body}" }
                div { style: "display:flex;justify-content:flex-end;gap:8px;",
                    Button {
                        label: "取消".to_owned(),
                        onclick: move |_| model_cancel.update(|app| app.close_dialog()),
                    }
                    Button {
                        label: confirm_label,
                        tone,
                        onclick: move |_| model_confirm.update(|app| app.confirm_dialog()),
                    }
                }
            }
        }
    }
}
