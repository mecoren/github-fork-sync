use dioxus_native::prelude::*;
use gfs_app_core::{icon_name::Icon, state::ToastKind};

use crate::{app::AppModel, icons::IconView};

#[component]
pub fn Toasts() -> Element {
    let model = use_context::<AppModel>();
    let _ = (model.revision)();
    let theme = model.theme();
    let palette = theme.palette;
    let toast = {
        let state = model.state.borrow();
        state
            .toast
            .as_ref()
            .map(|toast| (toast.kind, toast.text.to_string()))
    };
    let Some((kind, text)) = toast else {
        return rsx! {};
    };
    let (icon, color) = match kind {
        ToastKind::Info => (Icon::Info, palette.accent),
        ToastKind::Success => (Icon::CircleCheck, palette.success),
        ToastKind::Error => (Icon::CircleX, palette.danger),
    };
    let tip = palette.tip_opaque().css();
    let stroke = palette.stroke.css();
    let ink = palette.ink.css();
    let font = theme.font(12.0);
    rsx! {
        div {
            style: "position:fixed;right:20px;bottom:42px;width:360px;padding:12px;display:flex;align-items:flex-start;gap:8px;border:1px solid {stroke};border-radius:8px;background:{tip};box-shadow:0 12px 24px -4px rgba(0,0,0,0.18);",
            IconView { icon, size: 14.0, color: color.css() }
            div { style: "font-size:{font};line-height:1.45;color:{ink};white-space:pre-wrap;word-break:break-word;", "{text}" }
        }
    }
}
