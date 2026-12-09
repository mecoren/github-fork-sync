//! The single toast at the lower right.

use nsh_core::prelude::*;

use crate::icons;
use crate::store::Store;
use crate::theme::Palette;

pub fn render(store: Store, palette: Palette) -> View {
    let Some((kind, message)) = ({
        let state = store.state.borrow();
        state
            .toast
            .as_ref()
            .map(|toast| (toast.kind, toast.text.clone()))
    }) else {
        return view();
    };
    let (icon, color) = match kind {
        gfs_state::ToastKind::Info => (icons::info(), palette.accent),
        gfs_state::ToastKind::Success => (icons::circle_check(), palette.success),
        gfs_state::ToastKind::Error => (icons::circle_x(), palette.danger),
    };
    view()
        .absolute()
        .right(px(20.))
        .bottom(px(42.))
        .w(px(360.))
        .rounded(px(8.))
        .border_1()
        .border_color(palette.stroke)
        .bg(palette.tip)
        .shadow_lg()
        .p(px(12.))
        .flex()
        .items_start()
        .gap(px(8.))
        .child(icons::icon(icon, 16., color))
        .child(
            text(message)
                .flex_1()
                .min_w(px(0.))
                .text_size(palette.font(12.))
                .line_height(px(palette.font(12.).0 * 1.45))
                .text_color(palette.ink),
        )
}
