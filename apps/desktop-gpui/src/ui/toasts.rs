use gpui_kit::assets::IconName;
use gpui_kit::component::{Icon, Sizable};
use gpui_kit::*;

use crate::{
    app::ForkSyncApp,
    theme::{self, Palette},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToastKind {
    Info,
    Success,
    Error,
}

pub struct Toast {
    pub id: u64,
    pub kind: ToastKind,
    pub text: SharedString,
}

pub fn render(app: &ForkSyncApp, cx: &mut Context<ForkSyncApp>) -> Option<AnyElement> {
    let toast = app.toast.as_ref()?;
    let palette = Palette::current(cx);
    let (icon, color) = match toast.kind {
        ToastKind::Info => (IconName::Info, palette.accent),
        ToastKind::Success => (IconName::CircleCheck, palette.success),
        ToastKind::Error => (IconName::CircleX, palette.danger),
    };
    Some(
        div()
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
            .gap_2()
            .child(Icon::new(icon).small().text_color(color))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_size(theme::font(12.))
                    .line_height(relative(1.45))
                    .text_color(palette.ink)
                    .child(toast.text.clone()),
            )
            .into_any_element(),
    )
}
