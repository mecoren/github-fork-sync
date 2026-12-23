//! 设置页：26pt 内容卡片分组（外观、字号缩放、并发数）与关于信息。

use rune::{El, ScrollSpec, col, el, row, text};

use gfs_settings::{SkinPref, ThemePref};

use crate::{
    app::ForkSyncApp,
    icons,
    theme::{self, TextStyles},
    ui::widgets,
};

pub fn render(app: &ForkSyncApp, styles: &TextStyles) -> El {
    let p = styles.state.palette;
    let current_skin = app.state.settings.value.skin.clone();
    let mut skin_segments = Vec::new();
    for spec in gfs_skin::skins() {
        let preference = SkinPref::new(spec.id);
        let selected = current_skin == preference;
        skin_segments.push(
            widgets::Segment::new(format!("skin-seg-{}", spec.id), spec.name, selected)
                .on(move |app: &mut ForkSyncApp| app.set_skin(preference.clone())),
        );
    }
    let current_theme = app.theme_override.unwrap_or(app.state.settings.value.theme);
    let mut theme_segments = Vec::new();
    for (preference, label, glyph) in [
        (ThemePref::System, "跟随系统", &icons::MONITOR),
        (ThemePref::Light, "亮", &icons::SUN),
        (ThemePref::Dark, "暗", &icons::MOON),
    ] {
        theme_segments.push(
            widgets::Segment::new(
                format!("theme-seg-{label}"),
                label,
                current_theme == preference,
            )
            .icon(glyph)
            .on(move |app: &mut ForkSyncApp| app.set_theme(preference)),
        );
    }
    let current_scale = app.state.settings.value.font_scale;
    let mut scale_segments = Vec::new();
    for scale in [1.0_f32, 1.1, 1.25] {
        let label = format!("{}%", (scale * 100.).round() as i32);
        scale_segments.push(
            widgets::Segment::new(
                format!("scale-seg-{label}"),
                label,
                (current_scale - scale).abs() < 0.001,
            )
            .on(move |app: &mut ForkSyncApp| app.set_font_scale(scale)),
        );
    }
    let current_concurrency = app.state.settings.value.concurrency;
    let mut concurrency_segments = Vec::new();
    for amount in [2_usize, 4, 8] {
        concurrency_segments.push(
            widgets::Segment::new(
                format!("concurrency-seg-{amount}"),
                amount.to_string(),
                current_concurrency == amount,
            )
            .on(move |app: &mut ForkSyncApp| app.set_concurrency(amount)),
        );
    }

    let docs_button = widgets::icon_text_button(
        app,
        "open-docs",
        "open-docs",
        &icons::SQUARE_ARROW_OUT_UP_RIGHT,
        "GitHub API 文档",
        &p,
        styles,
        widgets::Tone::Plain,
        false,
        true,
    )
    .on_press(|_app: &mut ForkSyncApp, tx: &mut rune::Tx| {
        let _ = tx.open_url(
            "https://docs.github.com/en/rest/repos/repos#sync-a-fork-branch-with-the-upstream-repository",
        );
    });

    let about = widgets::card(
        row()
            .padding(20.)
            .gap(14.)
            .center_y()
            .child(widgets::icon_well(&p, &icons::INFO, 36., 10., 18., p.ink))
            .child(
                col()
                    .min_w(0.)
                    .gap(3.)
                    .child(
                        text(format!("GitHub Fork 同步 {}", env!("CARGO_PKG_VERSION")))
                            .font(styles.semibold(14.))
                            .color(p.ink),
                    )
                    .child(
                        text("Rust + Rune · Windows 原生单文件应用")
                            .font(styles.plain(12.5))
                            .color(p.muted),
                    ),
            )
            .child(el().grow(1.))
            .child(docs_button),
        &p,
    );

    col()
        .w_full()
        .h_full()
        .min_h(0.)
        .padding(theme::PAGE_PADDING)
        .gap(12.)
        .child(widgets::page_header(
            &p,
            styles,
            "设置",
            "外观、字号、并发与关于信息",
            el(),
        ))
        .child(
            col()
                .grow(1.)
                .min_h(0.)
                .scroll(ScrollSpec::default())
                .pt(4.)
                .gap(12.)
                .child(setting_card(
                    app,
                    styles,
                    "皮肤",
                    "切换整套色彩、圆角与图形语言",
                    widgets::segmented(
                        app,
                        &p,
                        styles,
                        "skin-choice",
                        widgets::SegmentStyle::Full,
                        skin_segments,
                    ),
                ))
                .child(setting_card(
                    app,
                    styles,
                    "外观",
                    "跟随系统或固定亮/暗主题",
                    widgets::segmented(
                        app,
                        &p,
                        styles,
                        "theme-choice",
                        widgets::SegmentStyle::Full,
                        theme_segments,
                    ),
                ))
                .child(setting_card(
                    app,
                    styles,
                    "字号缩放",
                    "调整整个界面的字号与布局比例",
                    widgets::segmented(
                        app,
                        &p,
                        styles,
                        "font-scale",
                        widgets::SegmentStyle::Full,
                        scale_segments,
                    ),
                ))
                .child(setting_card(
                    app,
                    styles,
                    "并发数",
                    "检查与同步时同时请求的仓库数量",
                    widgets::segmented(
                        app,
                        &p,
                        styles,
                        "concurrency",
                        widgets::SegmentStyle::Full,
                        concurrency_segments,
                    ),
                ))
                .child(about),
        )
}

fn setting_card(
    app: &ForkSyncApp,
    styles: &TextStyles,
    title: &str,
    hint: &str,
    control: El,
) -> El {
    let _ = app;
    let p = styles.state.palette;
    widgets::card(
        row()
            .padding(20.)
            .gap(16.)
            .center_y()
            .child(
                col()
                    .min_w(0.)
                    .w(240.)
                    .gap(3.)
                    .child(
                        text(title.to_owned())
                            .font(styles.semibold(14.))
                            .color(p.ink),
                    )
                    .child(
                        text(hint.to_owned())
                            .font(styles.plain(12.5))
                            .color(p.muted),
                    ),
            )
            .child(el().grow(1.))
            .child(control),
        &p,
    )
}
