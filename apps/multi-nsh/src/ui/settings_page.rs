//! The settings page: appearance, font scale, concurrency and about.

use nsh_core::prelude::*;

use gfs_settings::ThemePref;

use crate::icons;
use crate::store::Store;
use crate::theme::{self, Palette};
use crate::ui::icon_motion::Motion;
use crate::ui::widgets;

pub fn render(store: Store, palette: Palette) -> impl IntoElement {
    let inner_store = store.clone();
    dynamic(move || {
        inner_store.revision.get();
        inner(inner_store.clone(), palette)
    })
}

fn inner(store: Store, palette: Palette) -> View {
    let (theme, scale, concurrency) = {
        let state = store.state.borrow();
        (
            state.settings.value.theme,
            state.settings.value.font_scale,
            state.settings.value.concurrency,
        )
    };
    let theme_store = store.clone();
    let theme_choices = widgets::segmented(
        &palette,
        widgets::SegmentStyle::Full,
        vec![
            widgets::Segment::new("跟随系统", theme == ThemePref::System)
                .icon(icons::monitor())
                .on_click({
                    let store = theme_store.clone();
                    move || store.set_theme(ThemePref::System)
                }),
            widgets::Segment::new("亮", theme == ThemePref::Light)
                .icon(icons::sun())
                .on_click({
                    let store = theme_store.clone();
                    move || store.set_theme(ThemePref::Light)
                }),
            widgets::Segment::new("暗", theme == ThemePref::Dark)
                .icon(icons::moon())
                .on_click(move || theme_store.set_theme(ThemePref::Dark)),
        ],
    );
    let scale_store = store.clone();
    let scale_choices = widgets::segmented(
        &palette,
        widgets::SegmentStyle::Full,
        [1.0_f32, 1.1, 1.25]
            .into_iter()
            .map(|value| {
                let store = scale_store.clone();
                let label = format!("{}%", (value * 100.).round() as i32);
                widgets::Segment::new(label, (scale - value).abs() < 0.001)
                    .on_click(move || store.set_font_scale(value))
            })
            .collect(),
    );
    let concurrency_store = store.clone();
    let concurrency_choices = widgets::segmented(
        &palette,
        widgets::SegmentStyle::Full,
        [2_usize, 4, 8]
            .into_iter()
            .map(|value| {
                let store = concurrency_store.clone();
                widgets::Segment::new(value.to_string(), concurrency == value)
                    .on_click(move || store.set_concurrency(value))
            })
            .collect(),
    );
    view()
        .size_full()
        .min_h(px(0.))
        .flex()
        .flex_col()
        .p(px(theme::PAGE_PADDING))
        .child(widgets::page_header(
            &palette,
            "设置",
            "外观、字号、并发与关于信息",
            view(),
        ))
        .child(
            scroll()
                .flex_1()
                .min_h(px(0.))
                .scrollbar(true)
                .mt(px(12.))
                .flex()
                .flex_col()
                .gap(px(12.))
                .child(setting_card(
                    &palette,
                    "外观",
                    "跟随系统或固定亮/暗主题",
                    theme_choices,
                    store.mobile,
                ))
                .child(setting_card(
                    &palette,
                    "字号缩放",
                    "调整整个界面的字号与布局比例",
                    scale_choices,
                    store.mobile,
                ))
                .child(setting_card(
                    &palette,
                    "并发数",
                    "检查与同步时同时请求的仓库数量",
                    concurrency_choices,
                    store.mobile,
                ))
                .child(about_card(&palette, store.mobile)),
        )
}

fn about_card(palette: &Palette, mobile: bool) -> View {
    let info = view()
        .flex()
        .flex_col()
        .gap(px(4.))
        .child(
            text(format!("GitHub Fork 同步 {}", env!("CARGO_PKG_VERSION")))
                .text_size(palette.font(13.))
                .font_weight(FontWeight::NORMAL),
        )
        .child(
            text("Rust + Native Shell · 原生多端应用")
                .text_size(palette.font(12.))
                .text_color(palette.muted),
        );
    let docs = widgets::icon_text_button(
        palette,
        widgets::Tone::Plain,
        ("api-docs", Motion::Nudge(1.5, -1.5)),
        icons::square_arrow_out_up_right(),
        "GitHub API 文档",
        false,
        true,
    )
    .on_press(move |_: &PressEvent| {
        std::mem::drop(open_url(
            "https://docs.github.com/en/rest/repos/repos#sync-a-fork-branch-with-the-upstream-repository",
        ));
    });
    let card = view()
        .px(px(16.))
        .py(px(12.))
        .rounded(px(6.))
        .border_1()
        .border_color(palette.stroke)
        .bg(palette.layer)
        .child(icons::icon(icons::info(), 20., palette.accent));
    if mobile {
        card.flex()
            .flex_col()
            .items_start()
            .gap(px(10.))
            .child(info)
            .child(docs.w_full())
    } else {
        card.flex()
            .items_center()
            .gap(px(12.))
            .child(info)
            .child(view().flex_1())
            .child(docs)
    }
}

fn setting_card(
    palette: &Palette,
    title: &str,
    hint: &str,
    control: impl IntoElement,
    mobile: bool,
) -> View {
    let label = view()
        .flex()
        .flex_col()
        .gap(px(4.))
        .child(
            text(title.to_owned())
                .text_size(palette.font(13.))
                .font_weight(FontWeight::NORMAL),
        )
        .child(
            text(hint.to_owned())
                .text_size(palette.font(12.))
                .text_color(palette.muted),
        );
    let card = view()
        .px(px(16.))
        .py(px(12.))
        .rounded(px(6.))
        .border_1()
        .border_color(palette.stroke)
        .bg(palette.layer);
    if mobile {
        card.flex()
            .flex_col()
            .items_start()
            .gap(px(8.))
            .child(label.w_full())
            .child(control)
    } else {
        card.flex()
            .items_center()
            .gap(px(16.))
            .child(label.w(px(220.)).flex_shrink_0())
            .child(view().flex_1().flex().justify_end().child(control))
    }
}
