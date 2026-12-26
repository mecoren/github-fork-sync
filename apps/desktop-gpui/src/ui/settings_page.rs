use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use std::cell::RefCell;

use gfs_settings::ThemePref;

use crate::{
    app::ForkSyncApp,
    theme::{self, Palette},
    ui::widgets,
};

thread_local! {
    /// 浏览器选择按钮的窗口坐标，绘制时回填，供下拉菜单贴按钮展开。
    static BROWSER_CHOICE_BOUNDS: RefCell<Option<Bounds<Pixels>>> = const { RefCell::new(None) };
    /// 皮肤选择按钮的窗口坐标，绘制时回填，供下拉菜单贴按钮展开。
    static SKIN_CHOICE_BOUNDS: RefCell<Option<Bounds<Pixels>>> = const { RefCell::new(None) };
}

const DOCS_URL: &str =
    "https://docs.github.com/en/rest/repos/repos#sync-a-fork-branch-with-the-upstream-repository";

pub fn render(app: &ForkSyncApp, window: &mut Window, cx: &mut Context<ForkSyncApp>) -> AnyElement {
    let palette = Palette::current(cx);
    if palette.framework.is_some() {
        return framework_page(app, &palette, window, cx);
    }
    if palette.figma.is_some() {
        return figma_page(app, &palette, window, cx);
    }
    div()
        .size_full()
        .min_h_0()
        .flex()
        .flex_col()
        .p(px(theme::PAGE_PADDING))
        .child(widgets::page_header(
            &palette,
            "SETTINGS",
            "设置",
            None,
            "外观、字号、并发与关于信息",
            div(),
        ))
        .child(
            div()
                .flex_1()
                .min_h_0()
                .overflow_y_scrollbar()
                .mt(px(14.))
                .flex()
                .flex_col()
                .gap(px(20.))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(10.))
                        .child(widgets::section_label(&palette, "通用"))
                        .child(settings_group(
                            &palette,
                            vec![
                                setting_row(
                                    &palette,
                                    "皮肤",
                                    "切换整套色彩、圆角与图形语言",
                                    skin_choices(app, &palette, window, cx),
                                ),
                                setting_row(
                                    &palette,
                                    "外观",
                                    "跟随系统或固定亮/暗主题",
                                    theme_choices(app, &palette, window, cx),
                                ),
                                setting_row(
                                    &palette,
                                    "字号缩放",
                                    "调整整个界面的字号与布局比例",
                                    scale_choices(app, &palette, window, cx),
                                ),
                                setting_row(
                                    &palette,
                                    "并发数",
                                    "检查与同步时同时请求的仓库数量",
                                    concurrency_choices(app, &palette, cx),
                                ),
                                setting_row(
                                    &palette,
                                    "外部链接",
                                    "仓库地址、主页与文档用哪个浏览器打开",
                                    browser_choice(app, &palette, cx),
                                ),
                            ],
                        )),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(10.))
                        .child(widgets::section_label(&palette, "关于"))
                        .child(settings_group(&palette, vec![about_row(&palette, cx)])),
                ),
        )
        .into_any_element()
}

/// 设置分组面板：surface-1 底、panel_radius 圆角、hairline 描边；行间用从文字起点开始的
/// inset hairline 分隔。Apple 皮肤通过 `Palette::card` 使用近白卡片 + 受光描边 + 柔影。
fn settings_group(palette: &Palette, rows: Vec<AnyElement>) -> AnyElement {
    let glass = palette.glass_effect;
    let mut list = div().flex().flex_col();
    for (index, row) in rows.into_iter().enumerate() {
        if index > 0 {
            list = list.child(
                div()
                    .h(px(1.))
                    .mx(px(if glass { 18. } else { 16. }))
                    .flex_shrink_0()
                    .bg(palette.hairline),
            );
        }
        list = list.child(row);
    }
    palette.card(div()).child(list).into_any_element()
}

fn setting_row(palette: &Palette, title: &str, hint: &str, control: AnyElement) -> AnyElement {
    let glass = palette.glass_effect;
    div()
        .px(px(if glass { 18. } else { 16. }))
        .py(px(if glass { 14. } else { 12. }))
        .flex()
        .items_center()
        .gap(px(16.))
        .child(
            div()
                .w(px(240.))
                .flex_shrink_0()
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(
                    div()
                        .text_size(theme::font(if glass { 14.5 } else { 13.5 }))
                        .font_weight(if glass {
                            FontWeight::MEDIUM
                        } else {
                            theme::LABEL_WEIGHT
                        })
                        .text_color(palette.ink)
                        .child(title.to_owned()),
                )
                .child(
                    div()
                        .text_size(theme::font(if glass { 12.5 } else { 12. }))
                        .text_color(if glass { palette.ink2 } else { palette.ink3 })
                        .child(hint.to_owned()),
                ),
        )
        .child(div().flex_1().flex().justify_end().child(control))
        .into_any_element()
}

fn about_row(palette: &Palette, cx: &mut Context<ForkSyncApp>) -> AnyElement {
    let glass = palette.glass_effect;
    div()
        .px(px(if glass { 18. } else { 16. }))
        .py(px(if glass { 14. } else { 12. }))
        .flex()
        .items_center()
        .gap(px(12.))
        .child(widgets::row_icon(
            palette,
            IconName::GitFork,
            if glass { 36. } else { 30. },
            if glass { palette.ink } else { palette.ink2 },
        ))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(
                    div()
                        .text_size(theme::font(if glass { 14.5 } else { 13.5 }))
                        .font_weight(if glass {
                            FontWeight::MEDIUM
                        } else {
                            theme::LABEL_WEIGHT
                        })
                        .text_color(palette.ink)
                        .child(format!("GitHub Fork 同步 {}", env!("CARGO_PKG_VERSION"))),
                )
                .child(
                    div()
                        .text_size(theme::font(if glass { 12.5 } else { 12. }))
                        .text_color(if glass { palette.ink2 } else { palette.ink3 })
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
                palette,
                widgets::Tone::Secondary,
                false,
            )
            .on_click(cx.listener(|this, _, _, cx| this.open_url(DOCS_URL, cx))),
            "open-docs",
        ))
        .into_any_element()
}

fn skin_choices(
    app: &ForkSyncApp,
    palette: &Palette,
    _window: &mut Window,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let label = gfs_skin::find(app.settings.value.skin.as_str())
        .map(|spec| spec.name.to_owned())
        .unwrap_or_else(|| "默认".to_owned());
    picker_button(
        "skin-choice",
        label,
        palette,
        &SKIN_CHOICE_BOUNDS,
        cx,
        |this, position, _window, cx| {
            let anchor = SKIN_CHOICE_BOUNDS.with(|slot| *slot.borrow());
            this.open_skin_menu(anchor, position, cx);
        },
    )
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

/// 设置页下拉按钮：与次级按钮同款外观，右对齐；点击后在按钮位置弹出对应菜单。
fn picker_button(
    id: &'static str,
    label: String,
    palette: &Palette,
    bounds_key: &'static std::thread::LocalKey<RefCell<Option<Bounds<Pixels>>>>,
    cx: &mut Context<ForkSyncApp>,
    on_press: impl Fn(&mut ForkSyncApp, Point<Pixels>, &mut Window, &mut Context<ForkSyncApp>) + 'static,
) -> AnyElement {
    let glass = palette.glass_effect;
    let figma = palette.figma.is_some();
    let framework = palette.framework.is_some();
    let button = div()
        .id(id)
        .flex()
        .items_center()
        .gap(px(6.))
        .h(px(if figma {
            32.
        } else if framework {
            34.
        } else {
            widgets::control_height(palette)
        }))
        .px(px(if glass { 14. } else { 10. }))
        .rounded(px(if let Some(skin) = palette.figma {
            skin.field_radius
        } else if framework {
            palette.shape.segment_track_radius
        } else {
            palette.shape.control_radius
        }))
        .when(glass, |this| {
            this.bg(palette.glass)
                .border_1()
                .border_color(palette.glass_rim_bottom)
                .shadow(vec![BoxShadow {
                    color: palette.glass_rim_top,
                    offset: point(px(0.), px(1.)),
                    blur_radius: px(0.),
                    spread_radius: px(0.),
                    inset: true,
                }])
        })
        .when(framework, |this| {
            this.bg(palette.surface2)
                .border_1()
                .border_color(palette.hairline_strong)
        })
        .when(figma, |this| this.bg(palette.surface2))
        .when(!glass && !figma && !framework, |this| {
            this.border_1()
                .border_color(palette.hairline_strong)
                .bg(palette.control)
        })
        .text_size(theme::font(13.))
        .when(glass, |this| this.font_weight(FontWeight::MEDIUM))
        .text_color(palette.ink)
        .cursor_pointer()
        .hover(move |style| {
            if framework {
                style.bg(palette.control_hover).border_color(palette.ink)
            } else {
                style.bg(if glass {
                    palette.glass_hover
                } else {
                    palette.control_hover
                })
            }
        })
        .active(move |style| {
            style.bg(if glass {
                palette.glass_press
            } else {
                palette.press
            })
        })
        .child(label)
        .child(
            Icon::new(IconName::ChevronDown)
                .size(px(12.))
                .text_color(palette.ink3),
        )
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, event: &MouseDownEvent, window, cx| {
                cx.stop_propagation();
                on_press(this, event.position, window, cx);
            }),
        );
    div()
        .on_children_prepainted(move |children, _, _| {
            if let Some(bounds) = children.first() {
                bounds_key.with(|slot| *slot.borrow_mut() = Some(*bounds));
            }
        })
        .child(button)
        .into_any_element()
}

/// 默认浏览器：次级按钮显示当前选择，点击后在按钮位置弹出浏览器列表。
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
    picker_button(
        "browser-choice",
        label,
        palette,
        &BROWSER_CHOICE_BOUNDS,
        cx,
        |this, position, _window, cx| {
            let anchor = BROWSER_CHOICE_BOUNDS.with(|slot| *slot.borrow());
            match anchor {
                Some(anchor) => this.open_browser_menu(anchor, cx),
                None => this.open_link_menu(None, position, cx),
            }
        },
    )
}

/// Framework 设置页：工程纸底 + 20px 页边距，880px 居中列：「首选项 05」分组
/// （01–05 槽位代号行 + 分段/输入槽选择器）、「关于 01」分组与等宽版本行。
fn framework_page(
    app: &ForkSyncApp,
    palette: &Palette,
    window: &mut Window,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let rows = vec![
        framework_setting_row(
            palette,
            "01",
            "皮肤",
            "切换整套色彩、圆角与图形语言",
            skin_choices(app, palette, window, cx),
        ),
        framework_setting_row(
            palette,
            "02",
            "外观",
            "跟随系统或固定亮/暗主题",
            theme_choices(app, palette, window, cx),
        ),
        framework_setting_row(
            palette,
            "03",
            "字号缩放",
            "调整整个界面的字号与布局比例",
            scale_choices(app, palette, window, cx),
        ),
        framework_setting_row(
            palette,
            "04",
            "并发数",
            "检查与同步时同时请求的仓库数量",
            concurrency_choices(app, palette, cx),
        ),
        framework_setting_row(
            palette,
            "05",
            "外部链接",
            "仓库地址、主页与文档用哪个浏览器打开",
            browser_choice(app, palette, cx),
        ),
    ];
    let mut preferences = div().flex().flex_col();
    for (index, row) in rows.into_iter().enumerate() {
        if index > 0 {
            preferences = preferences.child(div().h(px(1.)).flex_shrink_0().bg(palette.hairline));
        }
        preferences = preferences.child(row);
    }
    div()
        .size_full()
        .min_h_0()
        .flex()
        .flex_col()
        .child(
            div()
                .flex_shrink_0()
                .px(px(20.))
                .pt(px(14.))
                .child(widgets::page_header(
                    palette,
                    "SETTINGS",
                    "设置",
                    None,
                    "外观、字号、并发与关于信息",
                    div(),
                )),
        )
        .child(
            div().flex_1().min_h_0().overflow_y_scrollbar().child(
                div()
                    .w_full()
                    .max_w(px(880.))
                    .mx_auto()
                    .px(px(20.))
                    .pt(px(12.))
                    .pb(px(24.))
                    .flex()
                    .flex_col()
                    .gap(px(24.))
                    .child(framework_group(palette, "首选项", "05", preferences))
                    .child(framework_group(
                        palette,
                        "关于",
                        "01",
                        framework_about_row(palette, cx),
                    ))
                    .child(
                        div()
                            .pt(px(4.))
                            .text_center()
                            .font_family(theme::mono())
                            .text_size(theme::font(9.5))
                            .text_color(palette.ink3)
                            .child(format!(
                                "GITHUB FORK SYNC · GPUI · VERSION {}",
                                env!("CARGO_PKG_VERSION")
                            )),
                    ),
            ),
        )
        .into_any_element()
}

/// 分组标注（左中文丝印 + 右等宽计数）+ sheet 面板。
fn framework_group(
    palette: &Palette,
    label: &'static str,
    count: &'static str,
    body: impl IntoElement,
) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap(px(8.))
        .child(
            div()
                .flex()
                .items_baseline()
                .justify_between()
                .px(px(2.))
                .child(
                    div()
                        .text_size(theme::font(11.5))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(palette.ink3)
                        .child(label),
                )
                .child(
                    div()
                        .font_family(theme::mono())
                        .text_size(theme::font(10.))
                        .text_color(palette.ink3)
                        .child(count),
                ),
        )
        .child(
            palette
                .card(div().flex().flex_col().overflow_hidden())
                .child(body),
        )
        .into_any_element()
}

/// 设置行：槽位代号方块 + 220px 标签块（14.5 Medium 标题 + 12 说明）+ 右对齐控件。
fn framework_setting_row(
    palette: &Palette,
    code: &'static str,
    title: &'static str,
    hint: &'static str,
    control: AnyElement,
) -> AnyElement {
    div()
        .px(px(16.))
        .py(px(13.))
        .flex()
        .items_center()
        .gap(px(14.))
        .child(
            div()
                .h(px(22.))
                .w(px(28.))
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(palette.shape.chip_radius))
                .border_1()
                .border_color(palette.hairline_strong)
                .bg(palette.surface2)
                .font_family(theme::mono())
                .text_size(theme::font(10.))
                .line_height(relative(1.))
                .text_color(palette.ink2)
                .child(code),
        )
        .child(
            div()
                .w(px(220.))
                .flex_shrink_0()
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(
                    div()
                        .text_size(theme::font(14.5))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(palette.ink)
                        .child(title),
                )
                .child(
                    div()
                        .text_size(theme::font(12.))
                        .text_color(palette.ink2)
                        .child(hint),
                ),
        )
        .child(div().flex_1().flex().justify_end().child(control))
        .into_any_element()
}

fn framework_about_row(palette: &Palette, cx: &mut Context<ForkSyncApp>) -> AnyElement {
    div()
        .px(px(16.))
        .py(px(14.))
        .flex()
        .items_center()
        .gap(px(14.))
        .child(widgets::row_icon(
            palette,
            IconName::GitFork,
            30.,
            palette.ink,
        ))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(3.))
                .child(
                    div()
                        .flex()
                        .items_baseline()
                        .gap(px(8.))
                        .child(
                            div()
                                .text_size(theme::font(14.5))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(palette.ink)
                                .child(format!("GitHub Fork 同步 {}", env!("CARGO_PKG_VERSION"))),
                        )
                        .child(
                            div()
                                .font_family(theme::mono())
                                .text_size(theme::font(10.))
                                .text_color(palette.ink3)
                                .child(format!("GFS-GPUI-{}", env!("CARGO_PKG_VERSION"))),
                        ),
                )
                .child(
                    div()
                        .text_size(theme::font(12.))
                        .text_color(palette.ink2)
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
                palette,
                widgets::Tone::Secondary,
                false,
            )
            .on_click(cx.listener(|this, _, _, cx| this.open_url(DOCS_URL, cx))),
            "open-docs",
        ))
        .into_any_element()
}

/// Figma 设置页：白页头（SETTINGS 眉题 + 34px Light 标题）→ 铺满点阵画布，
/// 居中 844px 堆栈：「首选项」画框（32px 产品图标块行 + 分段/下拉）、
/// 「关于本应用」画框与底部等宽版本铭牌。
fn figma_page(
    app: &ForkSyncApp,
    palette: &Palette,
    window: &mut Window,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let rows = vec![
        figma_setting_row(
            palette,
            5,
            IconName::Contrast,
            "皮肤",
            "切换整套色彩、圆角与图形语言",
            skin_choices(app, palette, window, cx),
        ),
        figma_setting_row(
            palette,
            0,
            IconName::Monitor,
            "外观",
            "跟随系统或固定亮/暗主题",
            theme_choices(app, palette, window, cx),
        ),
        figma_setting_row(
            palette,
            1,
            IconName::List,
            "字号缩放",
            "调整整个界面的字号与布局比例",
            scale_choices(app, palette, window, cx),
        ),
        figma_setting_row(
            palette,
            3,
            IconName::GitFork,
            "并发数",
            "检查与同步时同时请求的仓库数量",
            concurrency_choices(app, palette, cx),
        ),
        figma_setting_row(
            palette,
            4,
            IconName::SquareArrowOutUpRight,
            "外部链接",
            "仓库地址、主页与文档用哪个浏览器打开",
            browser_choice(app, palette, cx),
        ),
    ];
    let mut preferences = div().flex().flex_col();
    for (index, row) in rows.into_iter().enumerate() {
        if index > 0 {
            preferences = preferences.child(
                div()
                    .h(px(1.))
                    .mx(px(20.))
                    .flex_shrink_0()
                    .bg(palette.hairline),
            );
        }
        preferences = preferences.child(row);
    }
    let preferences = widgets::figma_frame(palette, "首选项", preferences);
    let about = widgets::figma_frame(palette, "关于本应用", figma_about_row(palette, cx));
    div()
        .size_full()
        .min_h_0()
        .flex()
        .flex_col()
        .child(
            div()
                .flex_shrink_0()
                .px(px(theme::PAGE_PADDING))
                .pt(px(14.))
                .child(widgets::page_header(
                    palette,
                    "SETTINGS",
                    "设置",
                    None,
                    "外观、字号、并发与关于信息",
                    div(),
                )),
        )
        .child(
            div()
                .relative()
                .flex_1()
                .min_h_0()
                .mt(px(14.))
                .bg(palette.surface2)
                .child(widgets::figma_dots(palette))
                .child(
                    div().relative().size_full().overflow_y_scrollbar().child(
                        div()
                            .w_full()
                            .max_w(px(844.))
                            .mx_auto()
                            .px(px(theme::PAGE_PADDING))
                            .pt(px(16.))
                            .pb(px(24.))
                            .flex()
                            .flex_col()
                            .gap(px(24.))
                            .child(preferences)
                            .child(about)
                            .child(
                                div()
                                    .pt(px(8.))
                                    .text_center()
                                    .font_family(theme::mono())
                                    .text_size(theme::font(11.))
                                    .text_color(palette.ink3)
                                    .child(format!(
                                        "GITHUB FORK SYNC · VERSION {}",
                                        env!("CARGO_PKG_VERSION")
                                    )),
                            ),
                    ),
                ),
        )
        .into_any_element()
}

/// 设置行：32px 产品图标块 + 220px 标签块（13 Medium 标题 + 12 说明）+ 右对齐控件。
fn figma_setting_row(
    palette: &Palette,
    tile: usize,
    icon: IconName,
    title: &'static str,
    hint: &'static str,
    control: AnyElement,
) -> AnyElement {
    div()
        .px(px(20.))
        .py(px(14.))
        .flex()
        .items_center()
        .gap(px(14.))
        .child(widgets::tile_icon(palette, tile, icon, 32.))
        .child(
            div()
                .w(px(220.))
                .flex_shrink_0()
                .flex()
                .flex_col()
                .gap(px(3.))
                .child(
                    div()
                        .text_size(theme::font(13.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(palette.ink)
                        .child(title),
                )
                .child(
                    div()
                        .text_size(theme::font(12.))
                        .text_color(palette.ink2)
                        .child(hint),
                ),
        )
        .child(div().flex_1().flex().justify_end().child(control))
        .into_any_element()
}

fn figma_about_row(palette: &Palette, cx: &mut Context<ForkSyncApp>) -> AnyElement {
    div()
        .px(px(20.))
        .py(px(16.))
        .flex()
        .items_center()
        .gap(px(14.))
        .child(widgets::tile_icon(palette, 6, IconName::GitFork, 32.))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(3.))
                .child(
                    div()
                        .text_size(theme::font(13.5))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(palette.ink)
                        .child(format!("GitHub Fork 同步 {}", env!("CARGO_PKG_VERSION"))),
                )
                .child(
                    div()
                        .text_size(theme::font(12.))
                        .text_color(palette.ink2)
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
                palette,
                widgets::Tone::Secondary,
                false,
            )
            .on_click(cx.listener(|this, _, _, cx| this.open_url(DOCS_URL, cx))),
            "open-docs",
        ))
        .into_any_element()
}
