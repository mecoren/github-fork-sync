use gpui_kit::assets::IconName;
use gpui_kit::component::{Icon, Sizable};
use gpui_kit::*;

use crate::{
    app::ForkSyncApp,
    theme::{self, Palette},
};

pub use gfs_session::{Toast, ToastKind};

pub fn render(app: &ForkSyncApp, cx: &mut Context<ForkSyncApp>) -> Option<AnyElement> {
    let toast = app.toast.as_ref()?;
    let palette = Palette::current(cx);
    let (icon, color) = match toast.kind {
        ToastKind::Info => (IconName::Info, palette.accent_ink),
        ToastKind::Success => (IconName::CircleCheck, palette.ok),
        ToastKind::Error => (IconName::CircleX, palette.urgent),
    };
    Some(
        div()
            .absolute()
            .right(px(20.))
            .bottom(px(42.))
            .w(px(360.))
            .rounded(px(12.))
            .border_1()
            .border_color(palette.hairline_strong)
            .bg(palette.surface1)
            .shadow_lg()
            .p(px(12.))
            .flex()
            .items_start()
            .gap(px(8.))
            .child(Icon::new(icon).small().text_color(color))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_size(theme::font(12.5))
                    .line_height(relative(1.5))
                    .text_color(palette.ink)
                    .child(toast.text.clone()),
            )
            .into_any_element(),
    )
}
