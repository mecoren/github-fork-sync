use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::*;

use gfs_settings::ThemePref;

use crate::{
    app::ForkSyncApp,
    theme::{self, Palette},
    ui::widgets,
};

const DOCS_URL: &str =
    "https://docs.github.com/en/rest/repos/repos#sync-a-fork-branch-with-the-upstream-repository";

pub fn render(app: &ForkSyncApp, window: &mut Window, cx: &mut Context<ForkSyncApp>) -> AnyElement {
    let palette = Palette::current(cx);
    div()
        .size_full()
        .min_h_0()
        .flex()
        .flex_col()
        .p(px(theme::PAGE_PADDING))
        .child(widgets::page_header(
            &palette,
            "设置",
            "外观、字号、并发与关于信息",
            div(),
        ))
        .child(
            div()
                .flex_1()
                .min_h_0()
                .overflow_y_scrollbar()
                .mt(px(12.))
                .flex()
                .flex_col()
                .gap_3()
                .child(setting_card(
                    &palette,
                    "外观",
                    "跟随系统或固定亮/暗主题",
                    theme_choices(app, &palette, window, cx),
                ))
                .child(setting_card(
                    &palette,
                    "字号缩放",
                    "调整整个界面的字号与布局比例",
                    scale_choices(app, &palette, window, cx),
                ))
                .child(setting_card(
                    &palette,
                    "并发数",
                    "检查与同步时同时请求的仓库数量",
                    concurrency_choices(app, &palette, cx),
                ))
                .child(setting_card(
                    &palette,
                    "外部链接",
                    "仓库地址、主页与文档用哪个浏览器打开",
                    browser_choice(app, &palette, cx),
                ))
                .child(
                    div()
                        .px(px(16.))
                        .py(px(12.))
                        .rounded(px(6.))
                        .border_1()
                        .border_color(palette.stroke)
                        .bg(palette.layer)
                        .flex()
                        .items_center()
                        .gap_3()
                        .child(
                            Icon::new(IconName::Info)
                                .size(px(20.))
                                .text_color(palette.accent),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap_1()
                                .child(
                                    div()
                                        .text_size(theme::font(13.))
                                        .font_weight(theme::LABEL_WEIGHT)
                                        .child(format!(
                                            "GitHub Fork 同步 {}",
                                            env!("CARGO_PKG_VERSION")
                                        )),
                                )
                                .child(
                                    div()
                                        .text_size(theme::font(12.))
                                        .text_color(palette.muted)
                                        .child("Rust + GPUI Kit · Windows 原生单文件应用"),
                                ),
                        )
                        .child(div().flex_1())
                        .child(widgets::with_icon_probe(
                            widgets::icon_text_button(
                                "open-docs",
                                "open-docs",
                                IconName::SquareArrowOutUpRight,
                                "GitHub API 文档",
                                &palette,
                                widgets::Tone::Plain,
                                false,
                            )
                            .on_click(cx.listener(|this, _, _, cx| this.open_url(DOCS_URL, cx))),
                            "open-docs",
                        )),
                ),
        )
        .into_any_element()
}

fn setting_card(palette: &Palette, title: &str, hint: &str, control: AnyElement) -> AnyElement {
    div()
        .px(px(16.))
        .py(px(12.))
        .rounded(px(6.))
        .border_1()
        .border_color(palette.stroke)
        .bg(palette.layer)
        .flex()
        .items_center()
        .gap_4()
        .child(
            div()
                .w(px(220.))
                .flex_shrink_0()
                .flex()
                .flex_col()
                .gap_1()
                .child(
                    div()
                        .text_size(theme::font(13.))
                        .font_weight(theme::LABEL_WEIGHT)
                        .child(title.to_owned()),
                )
                .child(
                    div()
                        .text_size(theme::font(12.))
                        .text_color(palette.muted)
                        .child(hint.to_owned()),
                ),
        )
        .child(div().flex_1().flex().justify_end().child(control))
        .into_any_element()
}

fn theme_choices(
    app: &ForkSyncApp,
    palette: &Palette,
    _window: &mut Window,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let current = app.settings.value.theme;
    let segments = [
        (ThemePref::System, "跟随系统", IconName::Monitor),
        (ThemePref::Light, "亮", IconName::Sun),
        (ThemePref::Dark, "暗", IconName::Moon),
    ]
    .into_iter()
    .map(|(preference, label, icon)| {
        widgets::Segment::new(
            SharedString::from(format!("theme-seg-{label}")),
            label,
            current == preference,
        )
        .icon(icon)
        .on_click(cx.listener(move |this, _, window, cx| this.set_theme(preference, window, cx)))
    })
    .collect();
    widgets::segmented(
        "theme-choice",
        palette,
        widgets::SegmentStyle::Full,
        segments,
    )
}

fn scale_choices(
    app: &ForkSyncApp,
    palette: &Palette,
    _window: &mut Window,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let current = app.settings.value.font_scale;
    let segments = [1.0_f32, 1.1, 1.25]
        .into_iter()
        .map(|scale| {
            let label = format!("{}%", (scale * 100.).round() as i32);
            widgets::Segment::new(
                SharedString::from(format!("scale-seg-{label}")),
                label,
                (current - scale).abs() < 0.001,
            )
            .on_click(
                cx.listener(move |this, _, window, cx| this.set_font_scale(scale, window, cx)),
            )
        })
        .collect();
    widgets::segmented("font-scale", palette, widgets::SegmentStyle::Full, segments)
}

fn concurrency_choices(
    app: &ForkSyncApp,
    palette: &Palette,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let current = app.settings.value.concurrency;
    let segments = [2_usize, 4, 8]
        .into_iter()
        .map(|amount| {
            widgets::Segment::new(
                SharedString::from(format!("concurrency-seg-{amount}")),
                amount.to_string(),
                current == amount,
            )
            .on_click(cx.listener(move |this, _, _, cx| this.set_concurrency(amount, cx)))
        })
        .collect();
    widgets::segmented(
        "concurrency",
        palette,
        widgets::SegmentStyle::Full,
        segments,
    )
}

/// 默认浏览器：按钮显示当前选择，点击后在按钮位置弹出浏览器列表。
fn browser_choice(
    app: &ForkSyncApp,
    palette: &Palette,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let configured = app.settings.value.open_browser.as_deref();
    let label = configured
        .and_then(|exe| {
            app.browsers
                .iter()
                .find(|browser| browser.exe == exe)
                .map(|browser| browser.name.clone())
        })
        .unwrap_or_else(|| "系统默认浏览器".into());
    div()
        .id("browser-choice")
        .flex()
        .items_center()
        .gap_2()
        .h(px(30.))
        .px(px(10.))
        .rounded(px(6.))
        .border_1()
        .border_color(palette.stroke)
        .bg(palette.layer)
        .text_size(theme::font(12.5))
        .cursor_pointer()
        .hover(move |style| style.bg(palette.hover))
        .child(label)
        .child(
            Icon::new(IconName::ChevronDown)
                .size(px(12.))
                .text_color(palette.faint),
        )
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, event: &MouseDownEvent, _, cx| {
                cx.stop_propagation();
                this.open_link_menu(None, event.position, cx);
            }),
        )
        .into_any_element()
}
