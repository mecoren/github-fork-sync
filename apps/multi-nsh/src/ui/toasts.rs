//! Transient feedback as a high-contrast paper capsule above the content.

use nsh_core::prelude::*;

use crate::store::Store;
use crate::theme::{self, Palette};
use crate::ui::icons::{IconName, icon};

pub fn render(store: Store, palette: Palette) -> impl IntoElement {
    let Some((kind, message)) = ({
        let state = store.state.borrow();
        state
            .toast
            .as_ref()
            .map(|toast| (toast.kind, toast.text.clone()))
    }) else {
        return view().into_element();
    };
    let p = palette;
    let icon_name = match kind {
        gfs_state::ToastKind::Info => IconName::Info,
        gfs_state::ToastKind::Success => IconName::Check,
        gfs_state::ToastKind::Error => IconName::Alert,
    };
    view()
        .absolute()
        .left(px(0.))
        .right(px(0.))
        .bottom(px(14.))
        .flex()
        .justify_center()
        .pointer_events(PointerEvents::BoxNone)
        .child(
            view()
                .pointer_events(PointerEvents::Auto)
                .max_w(px(420.))
                .mx(px(16.))
                .min_h(px(42.))
                .px(px(16.))
                .py(px(9.))
                .rounded(px(p.shape.toast_radius))
                .bg(p.components.toast_bg)
                .border(px(1.))
                .border_color(p.components.toast_border)
                .flex()
                .items_center()
                .gap(px(8.))
                .child(icon(icon_name, 15., p.components.toast_fg))
                .child(
                    text(message)
                        .font_family(theme::SANS)
                        .text_size(p.font(12.))
                        .line_height(px(p.font(12.).0 * 1.4))
                        .text_color(p.components.toast_fg),
                ),
        )
        .into_element()
}
