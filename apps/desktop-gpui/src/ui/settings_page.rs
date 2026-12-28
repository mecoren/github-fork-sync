use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use std::cell::RefCell;

use gfs_settings::{Page, ThemePref};

use crate::{
    app::ForkSyncApp,
    theme::{self, Palette},
    ui::{ikea, widgets},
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
    if palette.amie.is_some() {
        return crate::ui::amie_pages::settings_page(app, &palette, window, cx);
    }
    if palette.playdate.is_some() {
        return playdate_page(app, &palette, window, cx);
    }
    if palette.remarkable.is_some() {
        return remarkable_settings_page(app, &palette, window, cx);
    }
    if palette.ikea.is_some() {
        return ikea_page(app, &palette, window, cx);
    }
    if palette.monzo.is_some() {
        return monzo_page(app, &palette, window, cx);
    }
    if palette.procreate.is_some() {
        return crate::ui::procreate_pages::settings_page(app, &palette, window, cx);
    }
    if palette.tailscale.is_some() {
        return crate::ui::tailscale_pages::settings_page(app, &palette, window, cx);
    }
    if palette.playstation.is_some() {
        return crate::ui::playstation_pages::settings_page(app, &palette, window, cx);
    }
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

/// Monzo 设置页（§5 me + §7.6 + §9）：
/// 一张珊瑚会员卡（本页唯一整面珊瑚）→ 三个 56pt 白色圆键 RoundActions（真实导航 / 切明暗）→
/// StreakCard 连续活跃天数卡（7×4 点阵，今天一颗珊瑚点）→ 设置账本组（复用全部业务选择器）→ 关于卡。
fn monzo_page(
    app: &ForkSyncApp,
    palette: &Palette,
    window: &mut Window,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    use crate::ui::monzo;

    let monzo = palette.monzo.expect("monzo palette");
    let tokens_len = app.vault.tokens.len();
    let active_name = app
        .active_token_name()
        .map(|name| name.to_owned())
        .unwrap_or_else(|| "本机未选择凭据".to_owned());
    let metrics = app.metrics();
    let mut past: Vec<u32> = app
        .repos
        .iter()
        .map(|row| app.status_of(row.id).map_or(0, |status| status.behind))
        .collect();
    past.sort_unstable_by(|a, b| b.cmp(a));
    past.truncate(13);

    let now = time::OffsetDateTime::now_local().unwrap_or_else(|_| time::OffsetDateTime::now_utc());
    let active_days =
        monzo::activity_window(app.repos.iter().filter_map(|row| row.latest_commit_at), now);
    let streak = monzo::consecutive_streak(&active_days);
    let dots = monzo::streak_dots(&active_days);

    let membership_card = monzo::coral_card(
        palette,
        monzo::CoralCardData {
            eyebrow: "本机账本卡 · FORK LEDGER".into(),
            value: tokens_len as u32,
            unit: "枚 Token".into(),
            name: active_name.into(),
            serial: format!("{} → {}", metrics.repos, metrics.forks).into(),
            past,
        },
        monzo::CARD_HEIGHT * monzo::CORAL_RATIO,
        monzo::CARD_HEIGHT,
    );

    let next_theme = if palette.dark {
        ThemePref::Light
    } else {
        ThemePref::Dark
    };
    let actions_row = div()
        .w_full()
        .flex()
        .items_start()
        .justify_center()
        .gap(px(34.))
        .pt(px(6.))
        .child(monzo_round_action(
            palette,
            "monzo-action-repos",
            IconName::GitFork,
            "仓库",
            cx,
            |this, _, cx| this.set_page(Page::Repos, cx),
        ))
        .child(monzo_round_action(
            palette,
            "monzo-action-tokens",
            IconName::KeyRound,
            "令牌",
            cx,
            |this, _, cx| this.set_page(Page::Tokens, cx),
        ))
        .child(monzo_round_action(
            palette,
            "monzo-action-theme",
            if palette.dark {
                IconName::Sun
            } else {
                IconName::Moon
            },
            if palette.dark { "亮色" } else { "暗色" },
            cx,
            move |this, window, cx| this.set_theme(next_theme, window, cx),
        ));

    let right_col = div()
        .flex_1()
        .min_w_0()
        .h(px(monzo::CARD_HEIGHT))
        .flex()
        .flex_col()
        .justify_between()
        .child(actions_row)
        .child(monzo::streak_card(palette, streak, dots))
        .child(
            div()
                .w_full()
                .px(px(4.))
                .flex()
                .items_center()
                .justify_between()
                .font_family(monzo::sans())
                .text_size(theme::font(12.))
                .text_color(palette.ink2)
                .child("点阵按近 28 天提交日期统计，珊瑚点为今天。")
                .child(monzo::today()),
        );

    let hero = div()
        .w_full()
        .flex()
        .items_center()
        .gap(px(24.))
        .child(membership_card)
        .child(right_col);

    let rows = vec![
        monzo_setting_row(
            palette,
            "皮肤",
            "切换整套色彩、圆角与图形语言",
            skin_choices(app, palette, window, cx),
            true,
        ),
        monzo_setting_row(
            palette,
            "外观",
            "跟随系统或固定亮 / 暗主题",
            theme_choices(app, palette, window, cx),
            true,
        ),
        monzo_setting_row(
            palette,
            "字号缩放",
            "调整整个界面的字号与布局比例",
            scale_choices(app, palette, window, cx),
            true,
        ),
        monzo_setting_row(
            palette,
            "并发数",
            "检查与同步时同时请求的仓库数量",
            concurrency_choices(app, palette, cx),
            true,
        ),
        monzo_setting_row(
            palette,
            "外部链接",
            "仓库地址、主页与文档用哪个浏览器打开",
            browser_choice(app, palette, cx),
            false,
        ),
    ];
    let preferences_card = palette
        .card(div().w_full().px(px(16.)).py(px(6.)).flex().flex_col())
        .children(rows);
    let preferences = div()
        .flex()
        .flex_col()
        .child(
            div()
                .px(px(4.))
                .pb(px(8.))
                .font_family(monzo::sans())
                .text_size(theme::font(13.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(palette.ink2)
                .child("偏好设置 · 外观与同步"),
        )
        .child(preferences_card);

    let about_card = palette
        .card(
            div()
                .w_full()
                .px(px(18.))
                .py(px(16.))
                .flex()
                .items_center()
                .justify_between()
                .gap(px(16.)),
        )
        .child(
            div()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(4.))
                .font_family(monzo::sans())
                .child(
                    div()
                        .text_size(theme::font(13.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(palette.ink2)
                        .child("关于"),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(10.))
                        .child(
                            div()
                                .font_family(monzo::display())
                                .text_size(theme::font(20.))
                                .font_weight(FontWeight::BOLD)
                                .text_color(palette.ink)
                                .child("GitHub Fork 同步"),
                        )
                        .child(
                            div()
                                .h(px(22.))
                                .px(px(9.))
                                .flex()
                                .items_center()
                                .rounded(px(999.))
                                .bg(monzo.glass_pill)
                                .font_family(monzo::sans())
                                .text_size(theme::font(11.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(palette.components.nav_selected_fg)
                                .child(format!("v{}", env!("CARGO_PKG_VERSION"))),
                        ),
                )
                .child(
                    div()
                        .text_size(theme::font(12.5))
                        .text_color(palette.ink2)
                        .child("Rust + GPUI Kit · Windows 原生桌面应用"),
                ),
        )
        .child(
            widgets::button("monzo-open-docs", palette, widgets::Tone::Primary)
                .tooltip(widgets::text_tooltip("打开 GitHub API 文档"))
                .on_click(cx.listener(|this, _, _, cx| this.open_url(DOCS_URL, cx)))
                .child("打开文档"),
        );

    div()
        .size_full()
        .min_h_0()
        .flex()
        .flex_col()
        .px(px(monzo::MARGIN))
        .pt(px(10.))
        .font_family(monzo::sans())
        .child(
            widgets::page_header(
                palette,
                "SETTINGS · 偏好",
                "设置",
                None,
                "凭据、外观与本机偏好",
                div(),
            )
            .into_any_element(),
        )
        .child(
            div().flex_1().min_h_0().overflow_y_scrollbar().child(
                div()
                    .w_full()
                    .max_w(px(monzo::COLUMN))
                    .mx_auto()
                    .pb(px(20.))
                    .flex()
                    .flex_col()
                    .gap(px(18.))
                    .child(hero)
                    .child(preferences)
                    .child(about_card)
                    .child(
                        div()
                            .pt(px(2.))
                            .pb(px(6.))
                            .text_center()
                            .text_size(theme::font(11.5))
                            .text_color(palette.ink3)
                            .child("仅借鉴 Monzo 设计语言的色彩、字体、圆角与排版；不使用其商标、Logo 或业务素材。"),
                    ),
            ),
        )
        .into_any_element()
}

fn monzo_round_action(
    palette: &Palette,
    id: &'static str,
    icon: IconName,
    label: &'static str,
    cx: &mut Context<ForkSyncApp>,
    on_click: impl Fn(&mut ForkSyncApp, &mut Window, &mut Context<ForkSyncApp>) + 'static,
) -> AnyElement {
    let monzo = palette.monzo.expect("monzo palette");
    div()
        .id(id)
        .flex()
        .flex_col()
        .items_center()
        .gap(px(8.))
        .cursor_pointer()
        .font_family(crate::ui::monzo::sans())
        .child(
            div()
                .size(px(56.))
                .rounded_full()
                .bg(monzo.on_coral)
                .flex()
                .items_center()
                .justify_center()
                .hover(move |style| style.bg(theme::mix(monzo.on_coral, monzo.navy, 0.06)))
                .child(Icon::new(icon).size(px(22.)).text_color(monzo.navy)),
        )
        .child(
            div()
                .text_size(theme::font(12.5))
                .font_weight(FontWeight::MEDIUM)
                .text_color(palette.ink)
                .child(label),
        )
        .on_click(cx.listener(move |this, _, window, cx| on_click(this, window, cx)))
        .into_any_element()
}

fn monzo_setting_row(
    palette: &Palette,
    title: &'static str,
    hint: &'static str,
    control: AnyElement,
    divider: bool,
) -> AnyElement {
    div()
        .relative()
        .w_full()
        .px(px(4.))
        .py(px(11.))
        .min_h(px(62.))
        .flex()
        .items_center()
        .justify_between()
        .gap(px(16.))
        .font_family(crate::ui::monzo::sans())
        .child(
            div()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(3.))
                .child(
                    div()
                        .text_size(theme::font(15.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(palette.ink)
                        .child(title),
                )
                .child(
                    div()
                        .text_size(theme::font(12.5))
                        .text_color(palette.ink2)
                        .child(hint),
                ),
        )
        .child(div().flex_shrink_0().child(control))
        .when(divider, |this| {
            this.child(
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .bottom_0()
                    .h(px(1.))
                    .bg(palette.hairline),
            )
        })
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

pub(crate) fn skin_choices(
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

pub(crate) fn theme_choices(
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

pub(crate) fn scale_choices(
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

pub(crate) fn concurrency_choices(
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
    if let Some(_skin) = palette.amie {
        // Amie 选择器：34px 高白底发丝线胶囊，墨字与灰色下箭头，悬停浅纸灰。
        let button = div()
            .id(id)
            .flex()
            .items_center()
            .gap(px(7.))
            .h(px(34.))
            .px(px(14.))
            .rounded(px(999.))
            .border_1()
            .border_color(palette.hairline)
            .bg(palette.surface1)
            .text_size(theme::font(12.5))
            .font_weight(FontWeight::MEDIUM)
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
                    .text_color(palette.ink2),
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
    if let Some(ps) = palette.playstation {
        // PlayStation 选择器：玻璃胶囊 + 受光细边 + 白字（与次按钮同款）；悬停提亮玻璃面。
        let button = div()
            .id(id)
            .flex()
            .items_center()
            .gap(px(6.))
            .h(px(widgets::control_height(palette)))
            .px(px(14.))
            .rounded(px(palette.shape.control_radius))
            .border_1()
            .border_color(ps.glass_rim)
            .bg(ps.glass)
            .font_family(crate::ui::playstation::sans())
            .text_size(theme::font(12.5))
            .line_height(relative(1.))
            .text_color(ps.white)
            .cursor_pointer()
            .hover(move |style| style.bg(ps.glass_strong))
            .active(move |style| style.bg(palette.press))
            .child(label)
            .child(
                Icon::new(IconName::ChevronDown)
                    .size(px(12.))
                    .text_color(ps.mist),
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
    if let Some(pd) = palette.playdate {
        // Playdate 选择器：屏内 2pt 像素黑描边小框 + 像素黑字与下箭头，悬停只降不透明度。
        let button = div()
            .id(id)
            .flex()
            .items_center()
            .gap(px(8.))
            .h(px(32.))
            .px(px(11.))
            .rounded(px(4.))
            .border_2()
            .border_color(pd.pixel)
            .bg(pd.screen)
            .text_size(theme::font(12.5))
            .font_weight(FontWeight::SEMIBOLD)
            .line_height(relative(1.))
            .text_color(pd.pixel)
            .cursor_pointer()
            .hover(move |style| style.opacity(0.75))
            .child(label)
            .child(
                Icon::new(IconName::ChevronDown)
                    .size(px(12.))
                    .text_color(pd.pixel),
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
    if let Some(ikea) = palette.ikea {
        // IKEA 选择器：34px 高白底胶囊 + 1.5pt 墨框，粗体墨字与下箭头，悬停货架浅灰。
        let button = div()
            .id(id)
            .flex()
            .items_center()
            .gap(px(6.))
            .h(px(34.))
            .px(px(14.))
            .rounded(px(palette.shape.control_radius))
            .border(px(1.5))
            .border_color(ikea.ink)
            .bg(palette.surface1)
            .text_size(theme::font(13.))
            .font_weight(FontWeight::BOLD)
            .line_height(relative(1.))
            .text_color(palette.ink)
            .cursor_pointer()
            .hover(move |style| style.bg(ikea.shelf))
            .active(move |style| style.bg(palette.press))
            .child(label)
            .child(
                Icon::new(IconName::ChevronDown)
                    .size(px(12.))
                    .text_color(palette.ink),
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
    if let Some(p) = palette.procreate {
        // Procreate 选择器：34px 高、浮出面板灰底 + 发丝线 + 8pt 圆角，悬停浅灰，下箭头次级灰。
        let button = div()
            .id(id)
            .flex()
            .items_center()
            .gap(px(7.))
            .h(px(34.))
            .px(px(12.))
            .rounded(px(palette.shape.control_radius))
            .border_1()
            .border_color(p.hair)
            .bg(p.chrome)
            .font_family(crate::ui::procreate::sans())
            .text_size(theme::font(13.))
            .font_weight(FontWeight::MEDIUM)
            .line_height(relative(1.))
            .text_color(p.ink)
            .cursor_pointer()
            .hover(move |style| style.bg(p.row_hover).border_color(p.ink3))
            .active(move |style| style.bg(p.panel))
            .child(label)
            .child(
                Icon::new(IconName::ChevronDown)
                    .size(px(12.))
                    .text_color(p.ink2),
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
    if palette.monzo.is_some() {
        // Monzo 选择器：34px 胶囊、软灰底无硬框、深海军蓝 Medium 字与下箭头。
        let button = div()
            .id(id)
            .flex()
            .items_center()
            .gap(px(7.))
            .h(px(34.))
            .px(px(14.))
            .rounded(px(palette.shape.control_radius))
            .bg(palette.surface2)
            .text_size(theme::font(13.))
            .font_weight(FontWeight::MEDIUM)
            .line_height(relative(1.))
            .text_color(palette.ink)
            .cursor_pointer()
            .hover(move |style| style.bg(palette.press))
            .active(move |style| style.bg(palette.hairline))
            .child(label)
            .child(
                Icon::new(IconName::ChevronDown)
                    .size(px(12.))
                    .text_color(palette.ink2),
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
    if let Some(rm) = palette.remarkable {
        // 纸墨选择器：34px 高、Sheet 纸底、4px 圆角细墨框、墨字与 Graphite 小箭头。
        let button = div()
            .id(id)
            .flex()
            .items_center()
            .gap(px(8.))
            .h(px(34.))
            .px(px(13.))
            .rounded(px(palette.shape.control_radius))
            .border_1()
            .border_color(palette.hairline_strong.opacity(0.5))
            .bg(rm.sheet)
            .text_size(theme::font(13.))
            .font_weight(FontWeight::NORMAL)
            .line_height(relative(1.))
            .text_color(palette.ink)
            .cursor_pointer()
            .hover(move |style| style.bg(palette.hover).border_color(rm.ink))
            .active(move |style| style.bg(palette.press))
            .child(label)
            .child(
                Icon::new(IconName::ChevronDown)
                    .size(px(12.))
                    .text_color(rm.graphite),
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
pub(crate) fn browser_choice(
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
type PdClick = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// Playdate 屏内分段：选中 = 像素黑反白条（圆角 4）+ 银灰字，未选 = 像素黑字；只落在两色里。
fn pd_segment_group(
    palette: &Palette,
    options: Vec<(SharedString, SharedString, bool, PdClick)>,
) -> AnyElement {
    let Some(pd) = palette.playdate else {
        return div().into_any_element();
    };
    div()
        .flex()
        .items_center()
        .gap(px(4.))
        .flex_shrink_0()
        .children(options.into_iter().map(|(id, label, selected, handler)| {
            div()
                .id(id)
                .h(px(30.))
                .px(px(10.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(4.))
                .cursor_pointer()
                .whitespace_nowrap()
                .text_size(theme::font(12.5))
                .font_weight(if selected {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::NORMAL
                })
                .text_color(if selected { pd.screen } else { pd.pixel })
                .when(selected, |this| this.bg(pd.pixel))
                .when(!selected, |this| {
                    this.hover(move |style| style.opacity(0.7))
                })
                .on_click(move |event, window, cx| handler(event, window, cx))
                .child(label)
        }))
        .into_any_element()
}

/// Playdate 设置页：机身上大号中文页名 → 一块反射屏：反白状态条 → 锁区（像素挂锁 + 当前凭据 +
/// Bayer 壁纸地平线）→ 抖动分隔 → 偏好菜单行（皮肤 / 外观 / 字号缩放 / 并发数 / 外部链接）→
/// 关于行 → 屏下像素刻字。Bayer 壁纸全 App 只在这里出现一次。
fn playdate_page(
    app: &ForkSyncApp,
    palette: &Palette,
    window: &mut Window,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let Some(pd) = palette.playdate else {
        return div().into_any_element();
    };
    let version = env!("CARGO_PKG_VERSION");
    let token_name = app.active_token_name().unwrap_or("未选择 Token");

    let theme_options: Vec<_> = [
        (ThemePref::System, "跟随系统"),
        (ThemePref::Light, "亮"),
        (ThemePref::Dark, "暗"),
    ]
    .into_iter()
    .map(|(preference, label)| {
        let current = app.settings.value.theme;
        (
            SharedString::from(format!("theme-seg-{label}")),
            SharedString::from(label),
            current == preference,
            Box::new(cx.listener(move |this: &mut ForkSyncApp, _, window, cx| {
                this.set_theme(preference, window, cx)
            })) as PdClick,
        )
    })
    .collect();
    let scale_options: Vec<_> = [1.0_f32, 1.1, 1.25]
        .into_iter()
        .map(|scale| {
            let current = app.settings.value.font_scale;
            let label = format!("{}%", (scale * 100.).round() as i32);
            (
                SharedString::from(format!("scale-seg-{label}")),
                SharedString::from(label),
                (current - scale).abs() < 0.001,
                Box::new(cx.listener(move |this: &mut ForkSyncApp, _, window, cx| {
                    this.set_font_scale(scale, window, cx)
                })) as PdClick,
            )
        })
        .collect();
    let concurrency_options: Vec<_> = [2_usize, 4, 8]
        .into_iter()
        .map(|amount| {
            let current = app.settings.value.concurrency;
            (
                SharedString::from(format!("concurrency-seg-{amount}")),
                SharedString::from(amount.to_string()),
                current == amount,
                Box::new(cx.listener(move |this: &mut ForkSyncApp, _, _, cx| {
                    this.set_concurrency(amount, cx)
                })) as PdClick,
            )
        })
        .collect();

    let row = |title: &'static str, hint: &'static str, control: AnyElement| {
        div()
            .px(px(14.))
            .py(px(10.))
            .flex()
            .items_center()
            .gap(px(12.))
            .child(
                div()
                    .w(px(230.))
                    .flex_shrink_0()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(
                        div()
                            .text_size(theme::font(13.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .line_height(relative(1.25))
                            .text_color(pd.pixel)
                            .child(title),
                    )
                    .child(
                        div()
                            .text_size(theme::font(11.5))
                            .font_weight(FontWeight::NORMAL)
                            .line_height(relative(1.3))
                            .text_color(pd.pixel)
                            .child(hint),
                    ),
            )
            .child(div().flex_1().flex().justify_end().child(control))
    };

    let preferences = div()
        .flex()
        .flex_col()
        .child(row(
            "皮肤",
            "切换整套色彩、圆角与图形语言",
            skin_choices(app, palette, window, cx),
        ))
        .child(crate::ui::playdate::dither_rule(pd))
        .child(row(
            "外观",
            "跟随系统或固定亮/暗主题",
            pd_segment_group(palette, theme_options),
        ))
        .child(crate::ui::playdate::dither_rule(pd))
        .child(row(
            "字号缩放",
            "调整整个界面的字号与布局比例",
            pd_segment_group(palette, scale_options),
        ))
        .child(crate::ui::playdate::dither_rule(pd))
        .child(row(
            "并发数",
            "检查与同步时同时请求的仓库数量",
            pd_segment_group(palette, concurrency_options),
        ))
        .child(crate::ui::playdate::dither_rule(pd))
        .child(row(
            "外部链接",
            "仓库地址、主页与文档用哪个浏览器打开",
            browser_choice(app, palette, cx),
        ));

    let about = div()
        .px(px(14.))
        .py(px(12.))
        .flex()
        .items_center()
        .gap(px(10.))
        .child(
            div()
                .size(px(34.))
                .flex_shrink_0()
                .rounded(px(4.))
                .border_2()
                .border_color(pd.pixel)
                .flex()
                .items_center()
                .justify_center()
                .child(
                    Icon::new(IconName::GitFork)
                        .size(px(16.))
                        .text_color(pd.pixel),
                ),
        )
        .child(
            div()
                .min_w(px(0.))
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(
                    div()
                        .text_size(theme::font(14.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(pd.pixel)
                        .child(format!("GitHub Fork 同步 {version}")),
                )
                .child(
                    div()
                        .text_size(theme::font(11.5))
                        .font_weight(FontWeight::NORMAL)
                        .text_color(pd.pixel)
                        .child("Rust + GPUI Kit · Windows 原生单文件应用"),
                ),
        )
        .child(div().flex_1())
        .child(
            crate::ui::playdate::screen_button("open-docs", pd, "GitHub API 文档")
                .on_click(cx.listener(|this, _, _, cx| this.open_url(DOCS_URL, cx))),
        );

    let s = pd.screen;
    let lock = div()
        .px(px(14.))
        .pt(px(12.))
        .pb(px(10.))
        .flex()
        .items_center()
        .gap(px(12.))
        .child(crate::ui::playdate::padlock(palette, 4.))
        .child(
            div()
                .min_w(px(0.))
                .flex_1()
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(
                    div()
                        .text_size(theme::font(14.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(pd.pixel)
                        .child("本机凭据"),
                )
                .child(
                    div()
                        .min_w(px(0.))
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .text_size(theme::font(12.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(pd.pixel)
                        .child(token_name.to_owned()),
                )
                .child(
                    div()
                        .text_size(theme::font(11.5))
                        .font_weight(FontWeight::NORMAL)
                        .text_color(pd.pixel)
                        .child("Windows DPAPI 加密 · 只保存在本机"),
                ),
        )
        .child(
            crate::ui::playdate::screen_button("pd-go-tokens", pd, "令牌页")
                .on_click(cx.listener(|this, _, _, cx| this.set_page(Page::Tokens, cx))),
        );

    let screen_content = div()
        .flex()
        .flex_col()
        .child(crate::ui::playdate::inverted_bar(
            pd,
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .child("设置")
                .child("·")
                .child("github fork sync"),
            crate::ui::playdate::pixel_text(format!("v{version}"), 2., s),
        ))
        .child(lock)
        .child(
            div().px(px(14.)).pb(px(12.)).child(
                div()
                    .rounded(px(4.))
                    .overflow_hidden()
                    .child(crate::ui::playdate::bayer(palette, 56.)),
            ),
        )
        .child(crate::ui::playdate::dither_rule(pd))
        .child(preferences)
        .child(crate::ui::playdate::dither_rule(pd))
        .child(about);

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
                    .pt(px(12.))
                    .pb(px(24.))
                    .pr(px(6.))
                    .flex()
                    .flex_col()
                    .gap(px(14.))
                    .child(crate::ui::playdate::screen(palette, screen_content))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .pt(px(2.))
                            .child(crate::ui::playdate::pixel_text("FORK SYNC", 2., pd.ink))
                            .child(crate::ui::playdate::pixel_text("·", 2., pd.ink))
                            .child(crate::ui::playdate::pixel_text(
                                format!("v{version}"),
                                2.,
                                pd.ink,
                            )),
                    ),
            ),
        )
        .into_any_element()
}

fn ikea_page(
    app: &ForkSyncApp,
    palette: &Palette,
    window: &mut Window,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let rows = vec![
        ikea_setting_row(
            palette,
            "皮肤",
            "切换整套色彩、圆角与图形语言",
            skin_choices(app, palette, window, cx),
        ),
        ikea_setting_row(
            palette,
            "外观",
            "跟随系统或固定亮/暗主题",
            theme_choices(app, palette, window, cx),
        ),
        ikea_setting_row(
            palette,
            "字号缩放",
            "调整整个界面的字号与布局比例",
            scale_choices(app, palette, window, cx),
        ),
        ikea_setting_row(
            palette,
            "并发数",
            "检查与同步时同时请求的仓库数量",
            concurrency_choices(app, palette, cx),
        ),
        ikea_setting_row(
            palette,
            "外部链接",
            "仓库地址、主页与文档用哪个浏览器打开",
            browser_choice(app, palette, cx),
        ),
    ];
    let preferences = div()
        .relative()
        .flex()
        .flex_col()
        .child(ikea::ruled_lines(palette))
        .child(
            div()
                .relative()
                .h(px(56.))
                .px(px(16.))
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_size(theme::font(18.))
                        .font_weight(FontWeight::BOLD)
                        .text_color(palette.ink)
                        .child("清单"),
                )
                .child(
                    div()
                        .text_size(theme::font(12.))
                        .text_color(palette.ink2)
                        .child(ikea::today()),
                ),
        )
        .children(rows)
        .child(
            div().relative().h(px(78.)).w_full().child(
                div()
                    .absolute()
                    .right(px(18.))
                    .bottom(px(8.))
                    .child(ikea::pencil(palette, 150., 54.)),
            ),
        );
    let about = ikea::frame(
        palette,
        div()
            .px(px(16.))
            .py(px(14.))
            .flex()
            .items_center()
            .gap(px(16.))
            .child(
                div()
                    .min_w(px(0.))
                    .flex_1()
                    .flex()
                    .flex_col()
                    .gap(px(3.))
                    .child(ikea::eyebrow(palette, "关于 · ABOUT"))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .child(
                                div()
                                    .font_family(theme::display())
                                    .text_size(theme::font(22.))
                                    .font_weight(FontWeight::BOLD)
                                    .line_height(relative(1.2))
                                    .text_color(palette.ink)
                                    .child("GitHub Fork 同步"),
                            )
                            .child(ikea::sku_text(
                                palette,
                                format!("v{}", env!("CARGO_PKG_VERSION")),
                            )),
                    )
                    .child(
                        div()
                            .text_size(theme::font(12.5))
                            .line_height(relative(1.5))
                            .text_color(palette.ink2)
                            .child("Rust + GPUI Kit · Windows 原生单文件应用"),
                    ),
            )
            .child(
                widgets::button("ikea-open-docs", palette, widgets::Tone::Primary)
                    .tooltip(widgets::text_tooltip("打开 GitHub API 文档"))
                    .on_click(cx.listener(|this, _, _, cx| this.open_url(DOCS_URL, cx)))
                    .child("打开文档"),
            ),
    );
    div()
        .size_full()
        .min_h_0()
        .flex()
        .flex_col()
        .child(
            div()
                .flex_shrink_0()
                .px(px(ikea::MARGIN))
                .pt(px(14.))
                .child(widgets::page_header(
                    palette,
                    "SETTINGS · 偏好",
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
                    .max_w(px(ikea::COLUMN))
                    .mx_auto()
                    .px(px(ikea::MARGIN))
                    .pt(px(4.))
                    .pb(px(24.))
                    .flex()
                    .flex_col()
                    .gap(px(18.))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(6.))
                            .child(ikea::eyebrow(palette, "外观与偏好 · PREFERENCES"))
                            .child(ikea::frame(palette, preferences)),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(6.))
                            .child(ikea::eyebrow(palette, "关于 · ABOUT"))
                            .child(about),
                    ),
            ),
        )
        .into_any_element()
}

/// IKEA 设置行：购物清单式 56px 行——小圆点（不是勾选框）+ 粗体标题 + 说明 + 右侧控件；
/// 横线由背景里的 56px 行距浅蓝横线绘制。
fn ikea_setting_row(
    palette: &Palette,
    title: &'static str,
    hint: &'static str,
    control: AnyElement,
) -> AnyElement {
    if palette.ikea.is_none() {
        return div().into_any_element();
    }
    div()
        .relative()
        .h(px(56.))
        .px(px(16.))
        .flex()
        .items_center()
        .gap(px(10.))
        .child(
            div()
                .size(px(6.))
                .flex_shrink_0()
                .rounded_full()
                .bg(palette.ink),
        )
        .child(
            div()
                .min_w(px(0.))
                .flex_1()
                .flex()
                .flex_col()
                .gap(px(1.))
                .child(
                    div()
                        .text_size(theme::font(14.))
                        .font_weight(FontWeight::BOLD)
                        .line_height(relative(1.3))
                        .text_color(palette.ink)
                        .child(title),
                )
                .child(
                    div()
                        .text_size(theme::font(12.))
                        .line_height(relative(1.35))
                        .text_color(palette.ink2)
                        .child(hint),
                ),
        )
        .child(div().flex_shrink_0().flex().justify_end().child(control))
        .into_any_element()
}

/// 设置页（me 蓝图）：Notebook 页眉 → Folio 布面封面（纸标签内含凭据行）→ 52px 参数设置行 → 页脚紧跟列表。
fn remarkable_settings_page(
    app: &ForkSyncApp,
    palette: &Palette,
    window: &mut Window,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let rows = vec![
        remarkable_setting_row(
            palette,
            "皮肤",
            "切换整套色彩、圆角与图形语言",
            skin_choices(app, palette, window, cx),
        ),
        remarkable_setting_row(
            palette,
            "外观",
            "跟随系统或固定亮/暗主题",
            theme_choices(app, palette, window, cx),
        ),
        remarkable_setting_row(
            palette,
            "字号缩放",
            "调整整个界面的字号与布局比例",
            scale_choices(app, palette, window, cx),
        ),
        remarkable_setting_row(
            palette,
            "并发数",
            "检查与同步时同时请求的仓库数量",
            concurrency_choices(app, palette, cx),
        ),
        remarkable_setting_row(
            palette,
            "外部链接",
            "仓库地址、主页与文档用哪个浏览器打开",
            browser_choice(app, palette, cx),
        ),
    ];
    let preferences = div()
        .flex()
        .flex_col()
        .border_t_1()
        .border_color(palette.hairline)
        .border_b_1()
        .border_color(palette.hairline)
        .children(rows);
    let folio = remarkable_folio_cover(app, palette, cx);
    div()
        .size_full()
        .min_h_0()
        .flex()
        .flex_col()
        .child(
            div()
                .flex_shrink_0()
                .px(px(24.))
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
                    .max_w(px(crate::ui::remarkable::COLUMN))
                    .mx_auto()
                    .px(px(24.))
                    .pt(px(6.))
                    .pb(px(20.))
                    .flex()
                    .flex_col()
                    .gap(px(24.))
                    .child(folio)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(8.))
                            .child(crate::ui::remarkable::note_label(palette, "外观与偏好"))
                            .child(preferences),
                    )
                    .child(
                        // 关于页脚紧跟设置列表，剩余空白留在底部纸面。
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap(px(12.))
                            .child(
                                div()
                                    .text_size(theme::font(12.))
                                    .line_height(relative(1.5))
                                    .text_color(palette.ink2)
                                    .child(format!(
                                        "GitHub Fork 同步 v{} · Rust + GPUI Kit · Windows 原生应用",
                                        env!("CARGO_PKG_VERSION")
                                    )),
                            )
                            .child(
                                div()
                                    .id("remarkable-open-docs")
                                    .flex_shrink_0()
                                    .cursor_pointer()
                                    .text_size(theme::font(12.5))
                                    .text_color(palette.ink)
                                    .underline()
                                    .hover(move |style| style.text_color(palette.ink2))
                                    .tooltip(widgets::text_tooltip("打开 GitHub API 文档"))
                                    .on_click(
                                        cx.listener(|this, _, _, cx| this.open_url(DOCS_URL, cx)),
                                    )
                                    .child("GitHub API 文档"),
                            ),
                    ),
            ),
        )
        .into_any_element()
}

/// Folio 封面：一块编织纹理的灰色布面封面 + 左侧书脊折痕（全 App 唯一一次编织材质）；
/// 上面贴一张纸标签：App 名 Light + Garamond Italic 产品拉丁名 + 横线下的凭据行（只出现一次）。
fn remarkable_folio_cover(
    app: &ForkSyncApp,
    palette: &Palette,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let Some(rm) = palette.remarkable else {
        return div().into_any_element();
    };
    let token = app.active_token_name();
    let cred_text = match token {
        Some(name) => format!("当前凭据：{name}（点击更换）"),
        None => "尚未选择凭据 · 点击前往令牌页".to_owned(),
    };
    let label = crate::ui::remarkable::sheet(
        palette,
        div().px(px(18.)).py(px(12.)).flex().flex_col().gap(px(4.)),
    )
    .w(px(340.))
    .child(
        div()
            .flex()
            .items_baseline()
            .justify_between()
            .gap(px(12.))
            .child(
                div()
                    .text_size(theme::font(20.))
                    .font_weight(FontWeight::LIGHT)
                    .line_height(relative(1.2))
                    .text_color(rm.ink)
                    .child("GitHub Fork 同步"),
            )
            .child(crate::ui::remarkable::serif_italic(
                15.,
                rm.graphite,
                "Fork Sync",
            )),
    )
    .child(div().my(px(4.)).h(px(1.)).w_full().bg(palette.hairline))
    .child(
        div()
            .id("remarkable-folio-credential")
            .cursor_pointer()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(8.))
            .hover(move |style| style.bg(palette.hover))
            .on_click(cx.listener(|this, _, _, cx| this.set_page(Page::Tokens, cx)))
            .child(
                div()
                    .min_w(px(0.))
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .text_size(theme::font(12.))
                    .text_color(if token.is_some() { rm.ink } else { rm.graphite })
                    .child(cred_text),
            )
            .child(
                div()
                    .flex_shrink_0()
                    .font_family(crate::ui::remarkable::serif())
                    .text_size(theme::font(12.5))
                    .text_color(rm.graphite)
                    .child(format!("v{}", env!("CARGO_PKG_VERSION"))),
            ),
    );

    div()
        .relative()
        .w_full()
        .h(px(132.))
        .flex_shrink_0()
        .rounded(px(palette.shape.panel_radius))
        .border_1()
        .border_color(palette.hairline)
        .bg(rm.folio)
        .overflow_hidden()
        .child(crate::ui::remarkable::folio_weave(palette))
        .child(div().absolute().left(px(38.)).top(px(16.)).child(label))
        .into_any_element()
}

/// 纸面设置参数行：52px 高，左标题 Regular + Graphite 说明，右控件，行间 Ink 9% 横线。
fn remarkable_setting_row(
    palette: &Palette,
    title: &'static str,
    hint: &'static str,
    control: AnyElement,
) -> AnyElement {
    div()
        .min_h(px(52.))
        .py(px(7.))
        .flex()
        .items_center()
        .gap(px(16.))
        .border_b_1()
        .border_color(
            palette
                .remarkable
                .map_or(palette.hairline, |skin| skin.rule),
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
