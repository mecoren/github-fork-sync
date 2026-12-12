//! The transient toast as a miuix snackbar.

use nsh_core::prelude::*;
use nsh_miuix::*;

use crate::store::Store;
use crate::theme::Palette;

pub fn render(store: Store, _palette: Palette) -> impl IntoElement {
    let Some((kind, message)) = ({
        let state = store.state.borrow();
        state
            .toast
            .as_ref()
            .map(|toast| (toast.kind, toast.text.clone()))
    }) else {
        return view().into_element();
    };
    let variant = match kind {
        gfs_state::ToastKind::Info => SnackbarVariant::Default,
        gfs_state::ToastKind::Success => SnackbarVariant::Success,
        gfs_state::ToastKind::Error => SnackbarVariant::Error,
    };
    snackbar()
        .open(true)
        .message(SharedString::from(message))
        .variant(variant)
        .position(SnackbarPosition::Bottom)
        .duration_ms(0)
        .into_element()
}
