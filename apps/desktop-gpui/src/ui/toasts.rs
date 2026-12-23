use gpui_kit::assets::IconName;
use gpui_kit::component::{Icon, Sizable};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::{
    app::ForkSyncApp,
    theme::{self, Palette},
};

pub use gfs_session::{Toast, ToastKind};

pub fn render(app: &ForkSyncApp, cx: &mut Context<ForkSyncApp>) -> Option<AnyElement> {
    let toast = app.toast.as_ref()?;
    let palette = Palette::current(cx);
    let flat = palette.shape.flat;
    let background = if flat {
        palette.paper
    } else {
        palette.surface1
    };
    let foreground = if flat { palette.on_paper } else { palette.ink };
    let (icon, color) = match toast.kind {
        ToastKind::Info => (
            IconName::Info,
            if flat { foreground } else { palette.accent_ink },
        ),
        ToastKind::Success => (
            IconName::CircleCheck,
            if flat { foreground } else { palette.ok },
        ),
        ToastKind::Error => (
            IconName::CircleX,
            if flat { foreground } else { palette.urgent },
        ),
    };
    Some(
        div()
            .absolute()
            .right(px(20.))
            .bottom(px(42.))
            .w(px(360.))
            .rounded(px(palette.shape.toast_radius))
            .border_1()
            .border_color(if flat {
                palette.paper
            } else {
                palette.hairline_strong
            })
            .bg(background)
            .when(!flat, |this| this.shadow_lg())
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
                    .text_color(foreground)
                    .child(toast.text.clone()),
            )
            .into_any_element(),
    )
}
