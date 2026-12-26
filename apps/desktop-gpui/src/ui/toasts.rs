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
    if let Some(nomos) = palette.nomos {
        // Nomos Toast：磨砂镀层面 + 发丝细框、2px 直角、无投影；状态只落在一颗 5pt 圆点
        // （错误用日历红，其余为墨 / 石墨灰），不写红字。
        let color = match toast.kind {
            ToastKind::Info => palette.ink2,
            ToastKind::Success => palette.ink,
            ToastKind::Error => nomos.red,
        };
        return Some(
            div()
                .absolute()
                .right(px(24.))
                .bottom(px(44.))
                .w(px(360.))
                .rounded(px(palette.shape.toast_radius))
                .border_1()
                .border_color(nomos.rule)
                .bg(nomos.frosted)
                .px(px(14.))
                .py(px(12.))
                .flex()
                .items_start()
                .gap(px(9.))
                .child(div().pt(px(6.)).child(crate::ui::widgets::dot(color, 5.)))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .text_size(theme::font(12.5))
                        .line_height(relative(1.55))
                        .text_color(palette.ink)
                        .child(toast.text.clone()),
                )
                .into_any_element(),
        );
    }
    if let Some(teenage) = palette.teenage {
        // TE Toast：白纸 + 发丝线 + 10pt 圆角，无投影；语义只落在一颗 6pt 圆点上。
        let color = match toast.kind {
            ToastKind::Info => palette.ink2,
            ToastKind::Success => teenage.green,
            ToastKind::Error => teenage.red,
        };
        return Some(
            div()
                .absolute()
                .right(px(20.))
                .bottom(px(42.))
                .w(px(360.))
                .rounded(px(palette.shape.toast_radius))
                .border_1()
                .border_color(teenage.rule)
                .bg(palette.flyout)
                .px(px(14.))
                .py(px(12.))
                .flex()
                .items_start()
                .gap(px(8.))
                .child(div().pt(px(6.)).child(crate::ui::widgets::dot(color, 6.)))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .text_size(theme::font(12.5))
                        .font_weight(FontWeight::LIGHT)
                        .line_height(relative(1.5))
                        .text_color(palette.ink)
                        .child(toast.text.clone()),
                )
                .into_any_element(),
        );
    }
    if let Some(feishu) = palette.feishu {
        let (icon, color) = match toast.kind {
            ToastKind::Info => (IconName::Info, feishu.primary),
            ToastKind::Success => (IconName::CircleCheck, feishu.teal_ink),
            ToastKind::Error => (IconName::CircleX, feishu.red_ink),
        };
        return Some(
            div()
                .absolute()
                .right(px(20.))
                .bottom(px(42.))
                .w(px(360.))
                .rounded(px(palette.shape.toast_radius))
                .border_1()
                .border_color(feishu.card_border)
                .bg(palette.components.toast_bg)
                .shadow(feishu.float_shadow())
                .px(px(14.))
                .py(px(12.))
                .flex()
                .items_start()
                .gap(px(8.))
                .child(Icon::new(icon).small().text_color(color))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .text_size(theme::font(12.5))
                        .line_height(relative(1.5))
                        .text_color(palette.components.toast_fg)
                        .child(toast.text.clone()),
                )
                .into_any_element(),
        );
    }
    if let Some(framework) = palette.framework {
        let (icon, color) = match toast.kind {
            ToastKind::Info => (IconName::Info, palette.ink),
            ToastKind::Success => (IconName::CircleCheck, framework.ok),
            ToastKind::Error => (IconName::CircleX, palette.ink),
        };
        return Some(
            div()
                .absolute()
                .right(px(20.))
                .bottom(px(42.))
                .w(px(360.))
                .rounded(px(palette.shape.toast_radius))
                .border_1()
                .border_color(palette.components.toast_border)
                .bg(palette.components.toast_bg)
                .shadow(framework.contact_shadow())
                .px(px(14.))
                .py(px(12.))
                .flex()
                .items_start()
                .gap(px(8.))
                .child(Icon::new(icon).small().text_color(color))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .text_size(theme::font(12.5))
                        .line_height(relative(1.5))
                        .text_color(palette.components.toast_fg)
                        .child(toast.text.clone()),
                )
                .into_any_element(),
        );
    }
    if let Some(figma) = palette.figma {
        let (icon, color) = match toast.kind {
            ToastKind::Info => (IconName::Info, palette.ink),
            ToastKind::Success => (IconName::CircleCheck, palette.ok),
            ToastKind::Error => (IconName::CircleX, palette.urgent),
        };
        return Some(
            div()
                .absolute()
                .right(px(20.))
                .bottom(px(42.))
                .w(px(360.))
                .rounded(px(palette.shape.toast_radius))
                .border_1()
                .border_color(palette.components.toast_border)
                .bg(palette.components.toast_bg)
                .shadow(figma.float_shadow())
                .px(px(14.))
                .py(px(12.))
                .flex()
                .items_start()
                .gap(px(8.))
                .child(Icon::new(icon).small().text_color(color))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .text_size(theme::font(12.5))
                        .line_height(relative(1.45))
                        .text_color(palette.components.toast_fg)
                        .child(toast.text.clone()),
                )
                .into_any_element(),
        );
    }
    if palette.glass_effect {
        let (icon, color) = match toast.kind {
            ToastKind::Info => (IconName::Info, palette.ink),
            ToastKind::Success => (IconName::CircleCheck, palette.jade),
            ToastKind::Error => (IconName::CircleX, palette.ember),
        };
        return Some(
            div()
                .absolute()
                .right(px(20.))
                .bottom(px(42.))
                .w(px(360.))
                .rounded(px(palette.shape.toast_radius))
                .border_1()
                .border_color(palette.components.toast_border)
                .bg(palette.components.toast_bg)
                .shadow(vec![
                    BoxShadow::new(px(0.), px(8.), palette.shadow_strong).blur_radius(px(24.)),
                    BoxShadow {
                        color: palette.glass_rim_top,
                        offset: point(px(0.), px(1.)),
                        blur_radius: px(0.),
                        spread_radius: px(0.),
                        inset: true,
                    },
                ])
                .px(px(16.))
                .py(px(12.))
                .flex()
                .items_start()
                .gap(px(10.))
                .child(Icon::new(icon).size(px(16.)).text_color(color))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .text_size(theme::font(13.))
                        .line_height(relative(1.5))
                        .text_color(palette.components.toast_fg)
                        .child(toast.text.clone()),
                )
                .into_any_element(),
        );
    }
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
