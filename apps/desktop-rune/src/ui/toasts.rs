//! 单槽 Toast：右下 360px，5 秒自动消失，无动画。

use rune::{El, col, icon, row, text};

use crate::{app::ForkSyncApp, icons, theme::TextStyles};

pub fn render(app: &ForkSyncApp, styles: &TextStyles) -> Option<El> {
    let toast = app.state.toast.as_ref()?;
    let p = styles.state.palette;
    let (glyph, color) = match toast.kind {
        gfs_state::ToastKind::Info => (&icons::INFO, p.accent),
        gfs_state::ToastKind::Success => (&icons::CIRCLE_CHECK, p.success),
        gfs_state::ToastKind::Error => (&icons::CIRCLE_X, p.danger),
    };
    Some(
        col()
            .key(format!("toast:{}", toast.id))
            .pin(None, None, Some(20.), Some(42.))
            .w(360.)
            .radius(8.)
            .border(1., p.stroke)
            .fill(p.tip_opaque())
            .shadow(8., 16., rune::Color::BLACK.alpha(0.28))
            .padding(12.)
            .child(
                row()
                    .items_start()
                    .gap(8.)
                    .child(icon(glyph, 16.).color(color))
                    .child(
                        text(toast.text.clone())
                            .font(styles.plain(12.))
                            .color(p.ink)
                            .wrap()
                            .grow(1.)
                            .min_w(0.),
                    ),
            ),
    )
}

pub fn toast_kind_label(_kind: gfs_state::ToastKind) -> &'static str {
    ""
}

pub fn _unused(_el: El, _e: El) {}
