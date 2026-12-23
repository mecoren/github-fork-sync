//! 单槽 Toast：右下 360px，20pt 圆角浮层，5 秒自动消失，无动画。

use rune::{BackdropBlur, El, col, icon, row, text};

use crate::{app::ForkSyncApp, icons, theme::TextStyles};

pub fn render(app: &ForkSyncApp, styles: &TextStyles) -> Option<El> {
    let toast = app.state.toast.as_ref()?;
    let p = styles.state.palette;
    let (glyph, color) = match toast.kind {
        gfs_state::ToastKind::Info => (&icons::INFO, p.accent),
        gfs_state::ToastKind::Success => (&icons::CIRCLE_CHECK, p.jade),
        gfs_state::ToastKind::Error => (&icons::CIRCLE_X, p.ember),
    };
    Some(
        col()
            .key(format!("toast:{}", toast.id))
            .pin(None, None, Some(20.), Some(42.))
            .w(360.)
            .radius(20.)
            .continuous_corners()
            .backdrop_blur(BackdropBlur::new(16.).saturate(1.4).brightness(if p.dark {
                1.06
            } else {
                1.02
            }))
            .fill(p.tip_opaque())
            .border_gradient(0.75, p.glass_rim_top, p.glass_rim_bottom)
            .shadow(12., 36., p.shadow_strong)
            .px(14.)
            .py(12.)
            .child(
                row()
                    .items_start()
                    .gap(10.)
                    .child(icon(glyph, 16.).color(color))
                    .child(
                        text(toast.text.clone())
                            .font(styles.plain(13.))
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
