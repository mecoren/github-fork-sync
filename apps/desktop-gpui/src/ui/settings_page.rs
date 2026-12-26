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
    if palette.nomos.is_some() {
        return nomos_page(app, &palette, window, cx);
    }
    if palette.teenage.is_some() {
        return teenage_page(app, &palette, window, cx);
    }
    if palette.feishu.is_some() {
        return feishu_page(app, &palette, window, cx);
    }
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
    if let Some(nomos) = palette.nomos {
        // Nomos 选择器：34px 高发丝细框胶囊，磨砂底 + 墨字，聚焦式蓝钢描边只留给主按钮。
        let button = div()
            .id(id)
            .flex()
            .items_center()
            .gap(px(6.))
            .h(px(34.))
            .px(px(14.))
            .rounded(px(palette.shape.control_radius))
            .border_1()
            .border_color(nomos.rule)
            .bg(nomos.frosted)
            .text_size(theme::font(13.))
            .line_height(relative(1.))
            .text_color(palette.ink)
            .cursor_pointer()
            .hover(move |style| {
                style
                    .bg(palette.hover)
                    .border_color(palette.hairline_strong)
            })
            .active(move |style| style.bg(palette.press))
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
        return div()
            .on_children_prepainted(move |children, _, _| {
                if let Some(bounds) = children.first() {
                    bounds_key.with(|slot| *slot.borrow_mut() = Some(*bounds));
                }
            })
            .child(button)
            .into_any_element();
    }
    if let Some(teenage) = palette.teenage {
        // TE 选择器：白页上的灰键面 + 1.5pt 下沿，8pt 圆角；值与箭头同色。
        let button = div()
            .id(id)
            .flex()
            .items_center()
            .gap(px(6.))
            .h(px(widgets::control_height(palette)))
            .px(px(12.))
            .rounded(px(palette.shape.control_radius))
            .bg(teenage.key)
            .shadow(vec![widgets::teenage_key_edge(teenage.key_edge, 1.5)])
            .text_size(theme::font(13.))
            .font_weight(FontWeight::LIGHT)
            .text_color(palette.ink)
            .cursor_pointer()
            .hover(move |style| style.bg(palette.control_hover))
            .active(move |style| style.bg(palette.press))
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
        return div()
            .on_children_prepainted(move |children, _, _| {
                if let Some(bounds) = children.first() {
                    bounds_key.with(|slot| *slot.borrow_mut() = Some(*bounds));
                }
            })
            .child(button)
            .into_any_element();
    }
    let glass = palette.glass_effect;
    let figma = palette.figma.is_some();
    let framework = palette.framework.is_some();
    let feishu = palette.feishu.is_some();
    let feishu_wash = palette
        .feishu
        .map_or(palette.surface2, |skin| skin.blue_wash);
    let feishu_tint = palette.feishu.map_or(palette.press, |skin| skin.blue_tint);
    let button = div()
        .id(id)
        .flex()
        .items_center()
        .gap(px(6.))
        .h(px(if figma {
            32.
        } else if framework || feishu {
            34.
        } else {
            widgets::control_height(palette)
        }))
        .px(px(if glass || feishu { 14. } else { 10. }))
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
        .when(feishu, |this| {
            // Feishu 选择器：白底 + 主蓝描边 + 主蓝文字（消息卡片底部蓝色描边按钮同款）。
            this.bg(palette.surface1)
                .border_1()
                .border_color(palette.accent)
        })
        .when(framework, |this| {
            this.bg(palette.surface2)
                .border_1()
                .border_color(palette.hairline_strong)
        })
        .when(figma, |this| this.bg(palette.surface2))
        .when(!glass && !figma && !framework && !feishu, |this| {
            this.border_1()
                .border_color(palette.hairline_strong)
                .bg(palette.control)
        })
        .text_size(theme::font(13.))
        .when(glass, |this| this.font_weight(FontWeight::MEDIUM))
        .when(feishu, |this| {
            this.font_weight(FontWeight::MEDIUM)
                .text_color(palette.accent_ink)
        })
        .when(!feishu, |this| this.text_color(palette.ink))
        .cursor_pointer()
        .hover(move |style| {
            if framework {
                style.bg(palette.control_hover).border_color(palette.ink)
            } else if feishu {
                style.bg(feishu_wash).border_color(palette.accent)
            } else {
                style.bg(if glass {
                    palette.glass_hover
                } else {
                    palette.control_hover
                })
            }
        })
        .active(move |style| {
            style.bg(if feishu {
                feishu_tint
            } else if glass {
                palette.glass_press
            } else {
                palette.press
            })
        })
        .child(label)
        .child(
            Icon::new(IconName::ChevronDown)
                .size(px(12.))
                .text_color(if feishu {
                    palette.accent_ink
                } else {
                    palette.ink3
                }),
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

/// Feishu 设置页：晨雾光晕上的文档头 + 880px 居中列：「外观与偏好」白纸分组（彩色图标块行 +
/// 下划线分段 / 蓝描边选择器）、「关于」分组与底部蓝 / 青 / 深靛三段色条签名。
/// Nomos 设置页：24px 页边距、880px 居中列；「外观与偏好」为参数表式发丝线行（文字分段下方
/// 蓝钢短针、细框胶囊选择器）、「关于」为薄框登记卡 + 蓝钢圆箭头，页脚为 60 格刻度尺与
/// 带波纹带的表背铭文（上弧中文名、下弧正向拉丁名、圆心版本号与红点）。
fn nomos_page(
    app: &ForkSyncApp,
    palette: &Palette,
    window: &mut Window,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let rows = vec![
        nomos_setting_row(
            palette,
            "皮肤",
            "切换整套色彩、圆角与图形语言",
            skin_choices(app, palette, window, cx),
        ),
        nomos_setting_row(
            palette,
            "外观",
            "跟随系统或固定亮/暗主题",
            theme_choices(app, palette, window, cx),
        ),
        nomos_setting_row(
            palette,
            "字号缩放",
            "调整整个界面的字号与布局比例",
            scale_choices(app, palette, window, cx),
        ),
        nomos_setting_row(
            palette,
            "并发数",
            "检查与同步时同时请求的仓库数量",
            concurrency_choices(app, palette, cx),
        ),
        nomos_setting_row(
            palette,
            "外部链接",
            "仓库地址、主页与文档用哪个浏览器打开",
            browser_choice(app, palette, cx),
        ),
    ];
    let mut preferences = div()
        .flex()
        .flex_col()
        .border_t_1()
        .border_color(palette.nomos.map_or(palette.hairline, |skin| skin.rule))
        .children(rows);
    if let Some(nomos) = palette.nomos {
        preferences = preferences.border_color(nomos.rule);
    }
    let docs = div()
        .id("nomos-open-docs")
        .flex_shrink_0()
        .cursor_pointer()
        .rounded_full()
        .tooltip(widgets::text_tooltip("打开 GitHub API 文档"))
        .hover(move |style| style.bg(palette.hover))
        .on_click(cx.listener(|this, _, _, cx| this.open_url(DOCS_URL, cx)))
        .child(crate::ui::nomos::blue_circle_arrow(palette, 38.));
    div()
        .size_full()
        .min_h_0()
        .flex()
        .flex_col()
        .child(
            div()
                .flex_shrink_0()
                .px(px(24.))
                .pt(px(16.))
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
                    .max_w(px(crate::ui::nomos::COLUMN))
                    .mx_auto()
                    .px(px(24.))
                    .pt(px(0.))
                    .pb(px(12.))
                    .flex()
                    .flex_col()
                    .gap(px(12.))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(6.))
                            .child(crate::ui::nomos::eyebrow(
                                palette,
                                "外观与偏好 · PREFERENCES",
                            ))
                            .child(preferences),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(6.))
                            .child(crate::ui::nomos::eyebrow(palette, "关于 · ABOUT"))
                            .child(crate::ui::nomos::thin_frame(
                                palette,
                                div()
                                    .px(px(18.))
                                    .py(px(10.))
                                    .flex()
                                    .items_center()
                                    .gap(px(16.))
                                    .child(
                                        div()
                                            .min_w(px(0.))
                                            .flex_1()
                                            .flex()
                                            .flex_col()
                                            .gap(px(4.))
                                            .child(crate::ui::nomos::eyebrow(
                                                palette,
                                                "应用 · APPLICATION",
                                            ))
                                            .child(
                                                div()
                                                    .text_size(theme::font(22.))
                                                    .font_weight(FontWeight::LIGHT)
                                                    .line_height(relative(1.25))
                                                    .text_color(palette.ink)
                                                    .child("GitHub Fork 同步"),
                                            )
                                            .child(
                                                div()
                                                    .text_size(theme::font(12.5))
                                                    .line_height(relative(1.5))
                                                    .text_color(palette.ink2)
                                                    .child(
                                                        "Rust + GPUI Kit · Windows 原生单文件应用",
                                                    ),
                                            ),
                                    )
                                    .child(docs),
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap(px(8.))
                            .child(
                                div()
                                    .w_full()
                                    .max_w(px(440.))
                                    .child(crate::ui::nomos::minute_ruler(palette, 10.)),
                            )
                            .child(crate::ui::nomos::caseback(
                                palette,
                                130.,
                                "仓库同步",
                                "FORK SYNC",
                                format!("v{}", env!("CARGO_PKG_VERSION")),
                            )),
                    ),
            ),
        )
        .into_any_element()
}

/// Nomos 参数表式设置行：左列 14 号标题 + 12 号说明，右列控件，行间发丝线。
fn nomos_setting_row(
    palette: &Palette,
    title: &'static str,
    hint: &'static str,
    control: AnyElement,
) -> AnyElement {
    div()
        .min_h(px(52.))
        .py(px(6.))
        .flex()
        .items_center()
        .gap(px(16.))
        .border_b_1()
        .border_color(
            palette
                .nomos
                .map_or(palette.hairline, |skin| skin.rule_soft),
        )
        .child(
            div()
                .min_w(px(0.))
                .flex_1()
                .flex()
                .flex_col()
                .gap(px(3.))
                .child(
                    div()
                        .text_size(theme::font(14.))
                        .font_weight(FontWeight::NORMAL)
                        .line_height(relative(1.35))
                        .text_color(palette.ink)
                        .child(title),
                )
                .child(
                    div()
                        .text_size(theme::font(12.))
                        .line_height(relative(1.4))
                        .text_color(palette.ink2)
                        .child(hint),
                ),
        )
        .child(div().flex_shrink_0().flex().justify_end().child(control))
        .into_any_element()
}

fn feishu_page(
    app: &ForkSyncApp,
    palette: &Palette,
    window: &mut Window,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let rows = vec![
        feishu_setting_row(
            palette,
            IconName::Palette,
            0,
            "皮肤",
            "切换整套色彩、圆角与图形语言",
            skin_choices(app, palette, window, cx),
        ),
        feishu_setting_row(
            palette,
            IconName::Contrast,
            1,
            "外观",
            "跟随系统或固定亮/暗主题",
            theme_choices(app, palette, window, cx),
        ),
        feishu_setting_row(
            palette,
            IconName::ALargeSmall,
            2,
            "字号缩放",
            "调整整个界面的字号与布局比例",
            scale_choices(app, palette, window, cx),
        ),
        feishu_setting_row(
            palette,
            IconName::Gauge,
            3,
            "并发数",
            "检查与同步时同时请求的仓库数量",
            concurrency_choices(app, palette, cx),
        ),
        feishu_setting_row(
            palette,
            IconName::Globe,
            4,
            "外部链接",
            "仓库地址、主页与文档用哪个浏览器打开",
            browser_choice(app, palette, cx),
        ),
    ];
    let mut preferences = div().flex().flex_col();
    for (index, row) in rows.into_iter().enumerate() {
        if index > 0 {
            preferences = preferences.child(
                div().h(px(1.)).mx(px(14.)).flex_shrink_0().bg(palette
                    .feishu
                    .map_or(palette.hairline, |skin| skin.line_soft)),
            );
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
                .px(px(18.))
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
                    .px(px(18.))
                    .pt(px(4.))
                    .pb(px(24.))
                    .flex()
                    .flex_col()
                    .gap(px(18.))
                    .child(feishu_group(palette, "外观与偏好", preferences))
                    .child(feishu_group(palette, "关于", feishu_about_row(palette, cx)))
                    .child(
                        div()
                            .pt(px(4.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .gap(px(8.))
                            .child(widgets::feishu_brand_bar(palette))
                            .child(
                                div()
                                    .text_size(theme::font(12.))
                                    .text_color(palette.ink3)
                                    .child(format!(
                                        "GitHub Fork Sync · GPUI · v{}",
                                        env!("CARGO_PKG_VERSION")
                                    )),
                            ),
                    ),
            ),
        )
        .into_any_element()
}

fn feishu_group(palette: &Palette, label: &'static str, body: impl IntoElement) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap(px(8.))
        .child(
            div()
                .px(px(2.))
                .child(widgets::section_label(palette, label)),
        )
        .child(
            palette
                .card(div().flex().flex_col().overflow_hidden())
                .child(body),
        )
        .into_any_element()
}

/// Feishu 设置行：32px 彩色圆角图标块 + 240px 标签块（14 Medium 标题 + 12 说明）+ 右对齐控件。
fn feishu_setting_row(
    palette: &Palette,
    icon: IconName,
    tile_index: usize,
    title: &'static str,
    hint: &'static str,
    control: AnyElement,
) -> AnyElement {
    div()
        .px(px(14.))
        .py(px(12.))
        .flex()
        .items_center()
        .gap(px(12.))
        .child(widgets::feishu_tile(palette, tile_index, icon, 32.))
        .child(
            div()
                .w(px(240.))
                .flex_shrink_0()
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(
                    div()
                        .text_size(theme::font(14.))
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

fn feishu_about_row(palette: &Palette, cx: &mut Context<ForkSyncApp>) -> AnyElement {
    div()
        .px(px(14.))
        .py(px(14.))
        .flex()
        .items_center()
        .gap(px(12.))
        .child(
            div()
                .size(px(40.))
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(11.))
                .bg(palette.accent)
                .child(
                    Icon::new(IconName::GitFork)
                        .size(px(20.))
                        .text_color(palette.on_accent),
                ),
        )
        .child(
            div()
                .min_w(px(0.))
                .flex()
                .flex_col()
                .gap(px(3.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .child(
                            div()
                                .text_size(theme::font(14.5))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(palette.ink)
                                .child(format!("GitHub Fork 同步 {}", env!("CARGO_PKG_VERSION"))),
                        )
                        .child(widgets::feishu_tag(
                            palette,
                            widgets::FeishuTag::Blue,
                            format!("v{}", env!("CARGO_PKG_VERSION")),
                        )),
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

/// TE 设置页：白页 + 20px 边距、880px 居中列；`((1))` 规格表行（行首四色编码器圆点 +
/// 细体标题 + 右对齐分段 / 灰键选择器）、`((2))` 关于规格表与底部四色刻字。
fn teenage_page(
    app: &ForkSyncApp,
    palette: &Palette,
    window: &mut Window,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let rows = vec![
        teenage_setting_row(
            palette,
            0,
            "皮肤",
            "切换整套色彩、圆角与图形语言",
            skin_choices(app, palette, window, cx),
        ),
        teenage_setting_row(
            palette,
            1,
            "外观",
            "跟随系统或固定亮/暗主题",
            theme_choices(app, palette, window, cx),
        ),
        teenage_setting_row(
            palette,
            2,
            "字号缩放",
            "调整整个界面的字号与布局比例",
            scale_choices(app, palette, window, cx),
        ),
        teenage_setting_row(
            palette,
            3,
            "并发数",
            "检查与同步时同时请求的仓库数量",
            concurrency_choices(app, palette, cx),
        ),
        teenage_setting_row(
            palette,
            4,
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
        .px(px(20.))
        .pt(px(14.))
        .child(widgets::page_header(
            palette,
            "SETTINGS",
            "设置",
            None,
            "外观、字号、并发与关于信息",
            div(),
        ))
        .child(
            div().flex_1().min_h_0().overflow_y_scrollbar().child(
                div()
                    .w_full()
                    .max_w(px(880.))
                    .mx_auto()
                    .pt(px(16.))
                    .pb(px(24.))
                    .flex()
                    .flex_col()
                    .gap(px(22.))
                    .child(teenage_group(palette, 1, "preferences", preferences))
                    .child(teenage_group(
                        palette,
                        2,
                        "about",
                        teenage_about_row(palette, cx),
                    ))
                    .child(
                        div()
                            .pt(px(4.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .gap(px(8.))
                            .child(
                                div()
                                    .text_size(theme::font(11.))
                                    .font_weight(FontWeight::LIGHT)
                                    .text_color(palette.ink3)
                                    .child(format!(
                                        "github fork sync · ST–1 · v{}",
                                        env!("CARGO_PKG_VERSION")
                                    )),
                            )
                            .child(teenage_encoder_dots(palette)),
                    ),
            ),
        )
        .into_any_element()
}

fn teenage_encoder_dots(palette: &Palette) -> Div {
    let Some(teenage) = palette.teenage else {
        return div();
    };
    let mark = |color: Hsla, ring: bool| {
        let mut d = div().size(px(5.)).flex_shrink_0().rounded_full().bg(color);
        if ring {
            d = d.border_1().border_color(palette.hairline_strong);
        }
        d
    };
    div()
        .flex()
        .items_center()
        .gap(px(3.))
        .child(mark(teenage.blue, false))
        .child(mark(teenage.green, false))
        .child(mark(teenage.screen_ink, true))
        .child(mark(teenage.orange, false))
}

fn teenage_group(
    palette: &Palette,
    number: usize,
    label: &'static str,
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
                .gap(px(6.))
                .px(px(2.))
                .child(
                    div()
                        .text_size(theme::font(10.5))
                        .font_weight(FontWeight::LIGHT)
                        .text_color(palette.ink3)
                        .child(format!("(({number}))")),
                )
                .child(
                    div()
                        .text_size(theme::font(12.5))
                        .font_weight(FontWeight::LIGHT)
                        .text_color(palette.ink2)
                        .child(label),
                ),
        )
        .child(
            palette
                .card(div().flex().flex_col().overflow_hidden())
                .child(body),
        )
        .into_any_element()
}

/// TE 设置行：行首 6pt 四色编码器圆点（白点补发丝环），细体标题 + 说明，右对齐控件。
fn teenage_setting_row(
    palette: &Palette,
    encoder: usize,
    title: &'static str,
    hint: &'static str,
    control: AnyElement,
) -> AnyElement {
    let Some(teenage) = palette.teenage else {
        return div().into_any_element();
    };
    let colors = [
        teenage.blue,
        teenage.green,
        teenage.screen_ink,
        teenage.orange,
    ];
    let dot = div()
        .size(px(6.))
        .flex_shrink_0()
        .rounded_full()
        .bg(colors[encoder % 4]);
    let dot = if encoder % 4 == 2 {
        dot.border_1().border_color(palette.hairline_strong)
    } else {
        dot
    };
    div()
        .px(px(14.))
        .py(px(12.))
        .flex()
        .items_center()
        .gap(px(11.))
        .child(dot)
        .child(
            div()
                .w(px(240.))
                .flex_shrink_0()
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(
                    div()
                        .text_size(theme::font(13.5))
                        .font_weight(FontWeight::LIGHT)
                        .line_height(relative(1.25))
                        .text_color(palette.ink)
                        .child(title),
                )
                .child(
                    div()
                        .text_size(theme::font(12.))
                        .font_weight(FontWeight::LIGHT)
                        .line_height(relative(1.3))
                        .text_color(palette.ink2)
                        .child(hint),
                ),
        )
        .child(div().flex_1().flex().justify_end().child(control))
        .into_any_element()
}

fn teenage_about_row(palette: &Palette, cx: &mut Context<ForkSyncApp>) -> AnyElement {
    div()
        .px(px(14.))
        .py(px(14.))
        .flex()
        .items_center()
        .gap(px(12.))
        .child(widgets::row_icon(
            palette,
            IconName::GitFork,
            34.,
            palette.ink2,
        ))
        .child(
            div()
                .min_w(px(0.))
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(
                    div()
                        .text_size(theme::font(15.))
                        .font_weight(FontWeight::LIGHT)
                        .text_color(palette.ink)
                        .child(format!("GitHub Fork 同步 {}", env!("CARGO_PKG_VERSION"))),
                )
                .child(
                    div()
                        .text_size(theme::font(12.))
                        .font_weight(FontWeight::LIGHT)
                        .text_color(palette.ink2)
                        .child(
                            "github fork sync · ST–1 · Rust + GPUI Kit · windows 原生单文件应用",
                        ),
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
