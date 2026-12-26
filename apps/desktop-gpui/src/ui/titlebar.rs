use gpui_kit::assets::IconName;
use gpui_kit::component::{Icon, Sizable, input::Input};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use gfs_settings::{Page, ThemePref};

use crate::{
    app::ForkSyncApp,
    theme::{self, Palette},
    ui::{icon_motion, widgets},
};

/// 窗口按钮尺寸：46 × 32，贴窗口右上角。
const CAPTION_WIDTH: f32 = 46.;
const CAPTION_HEIGHT: f32 = 32.;

pub fn render(app: &ForkSyncApp, window: &mut Window, cx: &mut Context<ForkSyncApp>) -> AnyElement {
    let palette = Palette::current(cx);
    if palette.glass_effect {
        return glass_titlebar(app, &palette, window, cx);
    }
    if palette.nomos.is_some() {
        return nomos_titlebar(app, &palette, window, cx);
    }
    if palette.figma.is_some() {
        return figma_titlebar(app, &palette, window, cx);
    }
    if palette.framework.is_some() {
        return framework_titlebar(app, &palette, window, cx);
    }
    if palette.feishu.is_some() {
        return feishu_titlebar(app, &palette, window, cx);
    }
    if palette.teenage.is_some() {
        return teenage_titlebar(app, &palette, window, cx);
    }
    let mut center = div().flex_1().min_w_0().h_full().flex().items_center();
    if app.page == Page::Repos {
        center = center
            .child(
                div()
                    .flex_1()
                    .h_full()
                    .window_control_area(WindowControlArea::Drag),
            )
            .child(search_box(app, &palette, window, cx))
            .child(
                div()
                    .flex_1()
                    .h_full()
                    .window_control_area(WindowControlArea::Drag),
            );
    } else {
        center = center.child(
            div()
                .flex_1()
                .h_full()
                .window_control_area(WindowControlArea::Drag),
        );
    }
    div()
        .id("title-bar")
        .h(px(theme::TITLEBAR_HEIGHT))
        .flex_shrink_0()
        .flex()
        .items_center()
        .when(palette.shape.flat, |this| {
            this.border_b_1().border_color(palette.hairline)
        })
        .child(
            div()
                .h_full()
                .flex_shrink_0()
                .flex()
                .items_center()
                .gap(px(9.))
                .pl(px(14.))
                .pr(px(6.))
                .window_control_area(WindowControlArea::Drag)
                .child(
                    div()
                        .size(px(26.))
                        .flex_shrink_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(palette.shape.row_icon_radius))
                        .border_1()
                        .border_color(palette.hairline)
                        .bg(palette.surface2)
                        .child(
                            Icon::new(IconName::GitFork)
                                .size(px(14.))
                                .text_color(palette.ink),
                        ),
                )
                .child(
                    div()
                        .whitespace_nowrap()
                        .text_size(theme::font(13.5))
                        .font_weight(theme::LABEL_WEIGHT)
                        .text_color(palette.ink)
                        .child("GitHub Fork 同步"),
                ),
        )
        .child(center)
        .child(caption_cluster(&palette, window, cx))
        .into_any_element()
}

/// 标题栏命令式搜索框：32px 高、8px 圆角，surface-1 底 + hairline 描边；
/// 聚焦时 accent-ink 描边与细焦点环。空态显示 13px ink-3 占位与 Ctrl F 键帽。
fn search_box(
    app: &ForkSyncApp,
    palette: &Palette,
    window: &Window,
    cx: &mut Context<ForkSyncApp>,
) -> impl IntoElement {
    let width = (window.viewport_size().width * 0.3).clamp(px(180.), px(480.));
    let placeholder = "搜索仓库…";
    let filled = !app.query.trim().is_empty();
    let (empty, focused) = {
        let state = app.search_input.read(cx);
        (
            state.value().is_empty(),
            state.focus_handle(cx).is_focused(window),
        )
    };

    let fit = text_width(window, placeholder, theme::font(13.)) + 34. + 12. + 2.;
    let hint_width = text_width(window, "Ctrl F", theme::font(10.5)) + 10. + 2. + 8.;
    // 空且未聚焦、宽度足够时，在右端显示 Ctrl+F 快捷键提示。
    let hint = empty && !focused && f32::from(width) >= fit + hint_width;

    widgets::input_face(
        "toolbar-search",
        palette,
        focused,
        filled,
        empty.then_some((
            placeholder,
            px(34.),
            px(if hint { hint_width } else { 12. }),
        )),
        Input::new(&app.search_input)
            .cleanable(true)
            .appearance(false)
            .h_full()
            .pl(px(9.))
            .gap(px(9.))
            .text_size(theme::font(13.))
            .aria_label(placeholder)
            .prefix(
                Icon::new(IconName::Search)
                    .size(px(15.))
                    .text_color(if filled { palette.ink2 } else { palette.ink3 }),
            ),
    )
    .w(width)
    .when(hint, |this| {
        this.child(
            div()
                .absolute()
                .top_0()
                .bottom_0()
                .right(px(7.))
                .flex()
                .items_center()
                .child(widgets::kbd(palette, "Ctrl F")),
        )
    })
}

/// Nomos 标题栏：镀银表盘底 + 下缘发丝线；左侧 20px 发丝表盘标记 + 品牌铭文；
/// 中间细框胶囊搜索框；右侧日期窗、当前 Token 与系统 caption。
fn nomos_titlebar(
    app: &ForkSyncApp,
    palette: &Palette,
    window: &mut Window,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let Some(nomos) = palette.nomos else {
        return div().into_any_element();
    };
    let token = app.active_token_name().unwrap_or("未选择 Token");
    let has_token = app.active_token_name().is_some();
    let center = if app.page == Page::Repos {
        div()
            .flex_1()
            .min_w(px(0.))
            .h_full()
            .flex()
            .items_center()
            .child(
                div()
                    .flex_1()
                    .h_full()
                    .window_control_area(WindowControlArea::Drag),
            )
            .child(nomos_search_box(app, palette, window, cx))
            .child(
                div()
                    .flex_1()
                    .h_full()
                    .window_control_area(WindowControlArea::Drag),
            )
    } else {
        div()
            .flex_1()
            .min_w(px(0.))
            .h_full()
            .flex()
            .items_center()
            .child(
                div()
                    .flex_1()
                    .h_full()
                    .window_control_area(WindowControlArea::Drag),
            )
    };
    div()
        .id("title-bar")
        .h(px(theme::TITLEBAR_HEIGHT))
        .flex_shrink_0()
        .flex()
        .items_center()
        .bg(palette.canvas)
        .border_b_1()
        .border_color(nomos.rule)
        .child(
            div()
                .h_full()
                .flex_shrink_0()
                .flex()
                .items_center()
                .gap(px(9.))
                .pl(px(20.))
                .pr(px(6.))
                .window_control_area(WindowControlArea::Drag)
                .child(crate::ui::nomos::mark(palette, 20.))
                .child(crate::ui::nomos::eyebrow(palette, "GITHUB FORK SYNC")),
        )
        .child(center)
        .child(
            div()
                .h_full()
                .flex_shrink_0()
                .flex()
                .items_center()
                .gap(px(12.))
                .pr(px(6.))
                .child(crate::ui::nomos::date_window(palette))
                .child(
                    div()
                        .max_w(px(120.))
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_size(theme::font(11.5))
                        .text_color(if has_token {
                            palette.ink2
                        } else {
                            palette.ink3
                        })
                        .child(
                            div()
                                .size(px(5.))
                                .flex_shrink_0()
                                .rounded_full()
                                .bg(if has_token {
                                    palette.ink2
                                } else {
                                    palette.ink3
                                }),
                        )
                        .child(
                            div()
                                .min_w(px(0.))
                                .overflow_hidden()
                                .text_ellipsis()
                                .child(token.to_owned()),
                        ),
                ),
        )
        .child(caption_cluster(palette, window, cx))
        .into_any_element()
}

/// Nomos 标题栏搜索框：34px 高细框胶囊（磨砂镀层面），聚焦换成蓝钢细框。
fn nomos_search_box(
    app: &ForkSyncApp,
    palette: &Palette,
    window: &Window,
    cx: &mut Context<ForkSyncApp>,
) -> impl IntoElement {
    let width = (window.viewport_size().width * 0.3).clamp(px(190.), px(440.));
    let placeholder = "搜索仓库…";
    let filled = !app.query.trim().is_empty();
    let (empty, focused) = {
        let state = app.search_input.read(cx);
        (
            state.value().is_empty(),
            state.focus_handle(cx).is_focused(window),
        )
    };
    let fit = text_width(window, placeholder, theme::font(13.)) + 34. + 12. + 2.;
    let hint_width = text_width(window, "Ctrl F", theme::font(10.)) + 10. + 2. + 8.;
    let hint = empty && !focused && f32::from(width) >= fit + hint_width;
    widgets::input_face(
        "toolbar-search",
        palette,
        focused,
        filled,
        empty.then_some((
            placeholder,
            px(34.),
            px(if hint { hint_width } else { 12. }),
        )),
        Input::new(&app.search_input)
            .cleanable(true)
            .appearance(false)
            .h_full()
            .pl(px(9.))
            .gap(px(9.))
            .text_size(theme::font(13.))
            .aria_label(placeholder)
            .prefix(
                Icon::new(IconName::Search)
                    .size(px(14.))
                    .text_color(if filled { palette.ink2 } else { palette.ink3 }),
            ),
    )
    .w(width)
    .when(hint, |this| {
        this.child(
            div()
                .absolute()
                .top_0()
                .bottom_0()
                .right(px(8.))
                .flex()
                .items_center()
                .child(widgets::kbd(palette, "Ctrl F")),
        )
    })
}

/// Figma 皮肤标题栏：白底 + 下缘发丝线；左侧 24px 黑色圆角品牌图标块 +
/// 14px Medium 应用名 + 发丝线分隔的当前 Token；居中 `board` 填充搜索框（圆角 5、聚焦蓝描边）；
/// 右侧 46×32 系统 caption 按钮（悬停 `board`、关闭红底白图标）。
fn figma_titlebar(
    app: &ForkSyncApp,
    palette: &Palette,
    window: &mut Window,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let token = app.active_token_name().unwrap_or("未选择 Token");
    let center = if app.page == Page::Repos {
        div()
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .items_center()
            .child(
                div()
                    .flex_1()
                    .h_full()
                    .window_control_area(WindowControlArea::Drag),
            )
            .child(search_box(app, palette, window, cx))
            .child(
                div()
                    .flex_1()
                    .h_full()
                    .window_control_area(WindowControlArea::Drag),
            )
    } else {
        div()
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .items_center()
            .child(
                div()
                    .flex_1()
                    .h_full()
                    .window_control_area(WindowControlArea::Drag),
            )
    };
    div()
        .id("title-bar")
        .h(px(theme::TITLEBAR_HEIGHT))
        .flex_shrink_0()
        .flex()
        .items_center()
        .bg(palette.canvas)
        .border_b_1()
        .border_color(palette.hairline)
        .child(
            div()
                .h_full()
                .flex_shrink_0()
                .flex()
                .items_center()
                .gap(px(10.))
                .pl(px(14.))
                .pr(px(6.))
                .window_control_area(WindowControlArea::Drag)
                .child(
                    div()
                        .size(px(24.))
                        .flex_shrink_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(6.))
                        .bg(palette.action)
                        .child(
                            Icon::new(IconName::GitFork)
                                .size(px(13.))
                                .text_color(palette.on_action),
                        ),
                )
                .child(
                    div()
                        .whitespace_nowrap()
                        .text_size(theme::font(14.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(palette.ink)
                        .child("GitHub Fork 同步"),
                )
                .child(
                    div()
                        .max_w(px(180.))
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .border_l_1()
                        .border_color(palette.hairline)
                        .pl(px(10.))
                        .text_size(theme::font(12.))
                        .text_color(palette.ink2)
                        .child(token.to_owned()),
                ),
        )
        .child(center)
        .child(caption_cluster(palette, window, cx))
        .into_any_element()
}

/// Framework 皮肤标题栏：工程纸底 + 下缘发丝线；左侧 24px 模块卡品牌块 + 应用名 +
/// `TOKEN` 料号标签；居中 well 底搜索槽（聚焦 ink 描边）；右侧 46×32 系统 caption 按钮。
fn framework_titlebar(
    app: &ForkSyncApp,
    palette: &Palette,
    window: &mut Window,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let token = app.active_token_name().unwrap_or("未选择 Token");
    let center = if app.page == Page::Repos {
        div()
            .flex_1()
            .min_w(px(0.))
            .h_full()
            .flex()
            .items_center()
            .child(
                div()
                    .flex_1()
                    .h_full()
                    .window_control_area(WindowControlArea::Drag),
            )
            .child(search_box(app, palette, window, cx))
            .child(
                div()
                    .flex_1()
                    .h_full()
                    .window_control_area(WindowControlArea::Drag),
            )
    } else {
        div()
            .flex_1()
            .min_w(px(0.))
            .h_full()
            .flex()
            .items_center()
            .child(
                div()
                    .flex_1()
                    .h_full()
                    .window_control_area(WindowControlArea::Drag),
            )
    };
    div()
        .id("title-bar")
        .h(px(theme::TITLEBAR_HEIGHT))
        .flex_shrink_0()
        .flex()
        .items_center()
        .bg(palette.canvas)
        .border_b_1()
        .border_color(palette.hairline)
        .child(
            div()
                .h_full()
                .flex_shrink_0()
                .flex()
                .items_center()
                .gap(px(10.))
                .pl(px(14.))
                .pr(px(6.))
                .window_control_area(WindowControlArea::Drag)
                .child(
                    div()
                        .size(px(24.))
                        .flex_shrink_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(palette.shape.row_icon_radius))
                        .border_1()
                        .border_color(palette.ink)
                        .bg(palette.surface1)
                        .child(
                            Icon::new(IconName::GitFork)
                                .size(px(13.))
                                .text_color(palette.ink),
                        ),
                )
                .child(
                    div()
                        .whitespace_nowrap()
                        .text_size(theme::font(14.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(palette.ink)
                        .child("GitHub Fork 同步"),
                )
                .child(
                    div()
                        .min_w(px(0.))
                        .max_w(px(190.))
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .border_l_1()
                        .border_color(palette.hairline)
                        .pl(px(10.))
                        .child(
                            div()
                                .flex_shrink_0()
                                .font_family(theme::mono())
                                .text_size(theme::font(9.5))
                                .line_height(relative(1.))
                                .text_color(palette.ink3)
                                .child("TOKEN"),
                        )
                        .child(
                            div()
                                .min_w(px(0.))
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .text_ellipsis()
                                .text_size(theme::font(12.))
                                .text_color(palette.ink2)
                                .child(token.to_owned()),
                        ),
                ),
        )
        .child(center)
        .child(caption_cluster(palette, window, cx))
        .into_any_element()
}

/// Feishu 皮肤标题栏：白纸底 + 下缘发丝线；左侧主蓝圆角品牌块 + 应用名 +
/// 当前 Token 的浅蓝软标签；居中白底蓝焦点搜索框；右侧 46×32 系统 caption 按钮。
fn feishu_titlebar(
    app: &ForkSyncApp,
    palette: &Palette,
    window: &mut Window,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let token = app.active_token_name().unwrap_or("未选择 Token");
    let center = if app.page == Page::Repos {
        div()
            .flex_1()
            .min_w(px(0.))
            .h_full()
            .flex()
            .items_center()
            .child(
                div()
                    .flex_1()
                    .h_full()
                    .window_control_area(WindowControlArea::Drag),
            )
            .child(search_box(app, palette, window, cx))
            .child(
                div()
                    .flex_1()
                    .h_full()
                    .window_control_area(WindowControlArea::Drag),
            )
    } else {
        div()
            .flex_1()
            .min_w(px(0.))
            .h_full()
            .flex()
            .items_center()
            .child(
                div()
                    .flex_1()
                    .h_full()
                    .window_control_area(WindowControlArea::Drag),
            )
    };
    div()
        .id("title-bar")
        .h(px(theme::TITLEBAR_HEIGHT))
        .flex_shrink_0()
        .flex()
        .items_center()
        .bg(palette.surface1)
        .border_b_1()
        .border_color(palette.hairline)
        .child(
            div()
                .h_full()
                .flex_shrink_0()
                .flex()
                .items_center()
                .gap(px(10.))
                .pl(px(14.))
                .pr(px(6.))
                .window_control_area(WindowControlArea::Drag)
                .child(
                    div()
                        .size(px(26.))
                        .flex_shrink_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(8.))
                        .bg(palette.accent)
                        .child(
                            Icon::new(IconName::GitFork)
                                .size(px(14.))
                                .text_color(palette.on_accent),
                        ),
                )
                .child(
                    div()
                        .whitespace_nowrap()
                        .text_size(theme::font(14.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(palette.ink)
                        .child("GitHub Fork 同步"),
                )
                .child(
                    div()
                        .min_w(px(0.))
                        .max_w(px(190.))
                        .flex()
                        .items_center()
                        .child(widgets::feishu_tag_inner(
                            palette,
                            widgets::FeishuTag::Blue,
                            Some(IconName::KeyRound),
                            SharedString::from(token.to_owned()),
                        )),
                ),
        )
        .child(center)
        .child(caption_cluster(palette, window, cx))
        .into_any_element()
}

/// TE 标题栏：白铝壳底 + 下缘发丝线；左侧 `ST–1 fork sync` 型号字与机身灰图标框；
/// 仓库页中间的搜索框是一块嵌入式黑色小屏（等宽字 + 橙 / 白光标感），右侧系统 caption。
fn teenage_titlebar(
    app: &ForkSyncApp,
    palette: &Palette,
    window: &mut Window,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let Some(teenage) = palette.teenage else {
        return div().into_any_element();
    };
    let center = if app.page == Page::Repos {
        div()
            .flex_1()
            .min_w(px(0.))
            .h_full()
            .flex()
            .items_center()
            .child(
                div()
                    .flex_1()
                    .h_full()
                    .window_control_area(WindowControlArea::Drag),
            )
            .child(teenage_search_box(app, palette, window, cx))
            .child(
                div()
                    .flex_1()
                    .h_full()
                    .window_control_area(WindowControlArea::Drag),
            )
    } else {
        div()
            .flex_1()
            .min_w(px(0.))
            .h_full()
            .flex()
            .items_center()
            .child(
                div()
                    .flex_1()
                    .h_full()
                    .window_control_area(WindowControlArea::Drag),
            )
    };
    div()
        .id("title-bar")
        .h(px(theme::TITLEBAR_HEIGHT))
        .flex_shrink_0()
        .flex()
        .items_center()
        .bg(palette.canvas)
        .border_b_1()
        .border_color(palette.hairline)
        .child(
            div()
                .h_full()
                .flex_shrink_0()
                .flex()
                .items_center()
                .gap(px(9.))
                .pl(px(14.))
                .pr(px(6.))
                .window_control_area(WindowControlArea::Drag)
                .child(
                    div()
                        .size(px(26.))
                        .flex_shrink_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(8.))
                        .border_1()
                        .border_color(teenage.rule)
                        .bg(teenage.body)
                        .child(
                            Icon::new(IconName::GitFork)
                                .size(px(14.))
                                .text_color(palette.ink),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .items_baseline()
                        .gap(px(6.))
                        .child(
                            div()
                                .whitespace_nowrap()
                                .text_size(theme::font(12.))
                                .font_weight(FontWeight::NORMAL)
                                .line_height(relative(1.1))
                                .text_color(palette.ink)
                                .child("ST–1"),
                        )
                        .child(
                            div()
                                .whitespace_nowrap()
                                .text_size(theme::font(11.))
                                .font_weight(FontWeight::LIGHT)
                                .line_height(relative(1.1))
                                .text_color(palette.ink2)
                                .child("fork sync"),
                        ),
                ),
        )
        .child(center)
        .child(caption_cluster(palette, window, cx))
        .into_any_element()
}

/// TE 搜索小屏：34px 高、10pt 圆角黑屏，等宽输入字与下划线光标；聚焦时屏幕亮边。
fn teenage_search_box(
    app: &ForkSyncApp,
    palette: &Palette,
    window: &Window,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let Some(teenage) = palette.teenage else {
        return div().into_any_element();
    };
    let width = (window.viewport_size().width * 0.3).clamp(px(210.), px(460.));
    let placeholder = "search repos…";
    let filled = !app.query.trim().is_empty();
    let (empty, focused) = {
        let state = app.search_input.read(cx);
        (
            state.value().is_empty(),
            state.focus_handle(cx).is_focused(window),
        )
    };
    let fit = text_width(window, placeholder, theme::font(12.)) + 34. + 12. + 2.;
    let hint = empty && !focused && f32::from(width) >= fit + 34.;
    let icon_color = if filled || focused {
        teenage.screen_ink
    } else {
        teenage.screen_dim
    };
    let face = div()
        .relative()
        .w(width)
        .h(px(34.))
        .flex()
        .items_center()
        .rounded(px(10.))
        .border_1()
        .border_color(if focused {
            teenage.screen_ink.opacity(0.55)
        } else {
            teenage.screen_off
        })
        .bg(teenage.screen)
        .text_color(teenage.screen_ink)
        .when(empty, |this| {
            this.child(
                div()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .left(px(30.))
                    .right(px(if hint { 42. } else { 10. }))
                    .flex()
                    .items_center()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .font_family(theme::mono())
                    .text_size(theme::font(12.))
                    .line_height(relative(1.))
                    .text_color(teenage.screen_dim)
                    .child(placeholder),
            )
        })
        .when(hint, |this| {
            this.child(
                div()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .right(px(10.))
                    .flex()
                    .items_center()
                    .font_family(theme::mono())
                    .text_size(theme::font(9.5))
                    .line_height(relative(1.))
                    .text_color(teenage.screen_dim)
                    .child("ctrl f"),
            )
        })
        .child(
            div()
                .absolute()
                .top_0()
                .bottom_0()
                .left(px(10.))
                .flex()
                .items_center()
                .child(
                    Icon::new(IconName::Search)
                        .size(px(13.))
                        .text_color(icon_color),
                ),
        )
        .child(
            Input::new(&app.search_input)
                .cleanable(true)
                .appearance(false)
                .h_full()
                .pl(px(30.))
                .pr(px(if hint { 42. } else { 10. }))
                .gap(px(8.))
                .font_family(theme::mono())
                .text_size(theme::font(12.))
                .text_color(teenage.screen_ink)
                .aria_label("搜索仓库"),
        );
    face.into_any_element()
}

/// 用界面字体测量一行文字宽度，供占位文字与 Ctrl+F 提示判断宽度。
fn text_width(window: &Window, text: &str, size: Pixels) -> f32 {
    if text.is_empty() {
        return 0.;
    }
    let mut font = gpui_kit::font(theme::sans());
    font.weight = FontWeight::NORMAL;
    font.fallbacks = Some(FontFallbacks::from_fonts(vec![
        "Microsoft YaHei UI".to_owned(),
        "Segoe UI Symbol".to_owned(),
    ]));
    let run = TextRun {
        len: text.len(),
        font,
        color: Hsla::default(),
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    f32::from(
        window
            .text_system()
            .layout_line(text, size, &[run], None)
            .width,
    )
    .ceil()
}

/// Apple 皮肤标题栏：透明底浮在空气网格上，左侧应用标识与当前 Token，
/// 中间 36px 玻璃搜索胶囊，右侧 36px 玻璃圆钮（主题切换 + 窗口控制）。
fn glass_titlebar(
    app: &ForkSyncApp,
    palette: &Palette,
    window: &mut Window,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let token = app.active_token_name().unwrap_or("未选择 Token");
    let center = if app.page == Page::Repos {
        div()
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .items_center()
            .child(
                div()
                    .flex_1()
                    .h_full()
                    .window_control_area(WindowControlArea::Drag),
            )
            .child(glass_search_box(app, palette, window, cx))
            .child(
                div()
                    .flex_1()
                    .h_full()
                    .window_control_area(WindowControlArea::Drag),
            )
    } else {
        div()
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .items_center()
            .child(
                div()
                    .flex_1()
                    .h_full()
                    .window_control_area(WindowControlArea::Drag),
            )
    };
    div()
        .id("title-bar")
        .h(px(theme::TITLEBAR_HEIGHT))
        .flex_shrink_0()
        .flex()
        .items_center()
        .child(
            div()
                .h_full()
                .flex_shrink_0()
                .flex()
                .items_center()
                .gap(px(10.))
                .pl(px(16.))
                .pr(px(6.))
                .window_control_area(WindowControlArea::Drag)
                .child(
                    div()
                        .size(px(30.))
                        .flex_shrink_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(9.))
                        .border_1()
                        .border_color(palette.hairline)
                        .bg(palette.surface2)
                        .child(
                            Icon::new(IconName::GitFork)
                                .size(px(15.))
                                .text_color(palette.ink),
                        ),
                )
                .child(
                    div()
                        .whitespace_nowrap()
                        .font_family(theme::display())
                        .text_size(theme::font(15.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(palette.ink)
                        .child("GitHub Fork 同步"),
                )
                .child(widgets::dot(palette.ink3, 3.))
                .child(
                    div()
                        .max_w(px(170.))
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .text_size(theme::font(12.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(palette.ink2)
                        .child(token.to_owned()),
                ),
        )
        .child(center)
        .child(glass_caption_cluster(palette, window, cx))
        .into_any_element()
}

/// Apple 标题栏搜索框：36px 玻璃胶囊，左侧钛色放大镜，空态显示 13px 占位与键帽提示。
fn glass_search_box(
    app: &ForkSyncApp,
    palette: &Palette,
    window: &Window,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let width = (window.viewport_size().width * 0.32).clamp(px(220.), px(480.));
    let placeholder = "搜索仓库…";
    let filled = !app.query.trim().is_empty();
    let (empty, focused) = {
        let state = app.search_input.read(cx);
        (
            state.value().is_empty(),
            state.focus_handle(cx).is_focused(window),
        )
    };
    let fit = text_width(window, placeholder, theme::font(13.)) + 36. + 14. + 2.;
    let hint_width = text_width(window, "Ctrl F", theme::font(10.5)) + 14. + 2. + 8.;
    let hint = empty && !focused && f32::from(width) >= fit + hint_width;
    widgets::input_face(
        "toolbar-search",
        palette,
        focused,
        filled,
        empty.then_some((
            placeholder,
            px(36.),
            px(if hint { hint_width } else { 14. }),
        )),
        Input::new(&app.search_input)
            .cleanable(true)
            .appearance(false)
            .h_full()
            .pl(px(12.))
            .gap(px(9.))
            .text_size(theme::font(13.))
            .aria_label(placeholder)
            .prefix(
                Icon::new(IconName::Search)
                    .size(px(15.))
                    .text_color(if filled || focused {
                        palette.ink
                    } else {
                        palette.ink2
                    }),
            ),
    )
    .w(width)
    .when(hint, |this| {
        this.child(
            div()
                .absolute()
                .top_0()
                .bottom_0()
                .right(px(8.))
                .flex()
                .items_center()
                .child(widgets::kbd(palette, "Ctrl F")),
        )
    })
    .into_any_element()
}

/// 36px 玻璃圆钮外壳：半透明浅面 + 顶部受光描边。
fn glass_circle(palette: &Palette) -> Div {
    palette.glass_control(
        div()
            .size(px(36.))
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center(),
        999.,
    )
}

fn glass_caption_cluster(palette: &Palette, window: &Window, cx: &mut Context<ForkSyncApp>) -> Div {
    let toggle = glass_circle(palette)
        .id("theme-toggle")
        .relative()
        .cursor_pointer()
        .text_color(palette.ink)
        .tooltip(widgets::text_tooltip("切换主题"))
        .hover({
            let palette = *palette;
            move |style| style.bg(palette.glass_hover)
        })
        .active({
            let palette = *palette;
            move |style| style.bg(palette.glass_press)
        })
        .on_click(cx.listener(|this, _, window, cx| {
            let next = if this.settings.value.theme == ThemePref::Dark {
                ThemePref::Light
            } else {
                ThemePref::Dark
            };
            this.set_theme(next, window, cx);
        }))
        .child(
            div()
                .relative()
                .flex_shrink_0()
                .child(icon_motion::moving_icon(
                    "theme-toggle",
                    IconName::Contrast,
                    None,
                    Some(px(17.)),
                )),
        )
        .child(icon_motion::icon_probe("theme-toggle"));
    let maximized = window.is_maximized();
    let minimize = glass_circle(palette)
        .id("caption-min")
        .cursor_pointer()
        .text_color(palette.ink)
        .hover({
            let palette = *palette;
            move |style| style.bg(palette.glass_hover)
        })
        .active({
            let palette = *palette;
            move |style| style.bg(palette.glass_press)
        })
        .window_control_area(WindowControlArea::Min)
        .child(Icon::new(IconName::WindowMinimize).size(px(15.)));
    let maximize = glass_circle(palette)
        .id("caption-max")
        .cursor_pointer()
        .text_color(palette.ink)
        .hover({
            let palette = *palette;
            move |style| style.bg(palette.glass_hover)
        })
        .active({
            let palette = *palette;
            move |style| style.bg(palette.glass_press)
        })
        .window_control_area(WindowControlArea::Max)
        .child(
            Icon::new(if maximized {
                IconName::WindowRestore
            } else {
                IconName::WindowMaximize
            })
            .size(px(15.)),
        );
    let close = glass_circle(palette)
        .id("caption-close")
        .cursor_pointer()
        .text_color(palette.ink)
        .hover({
            let palette = *palette;
            move |style| style.bg(palette.ember).text_color(palette.on_urgent)
        })
        .active({
            let palette = *palette;
            move |style| style.bg(palette.ember).text_color(palette.on_urgent)
        })
        .window_control_area(WindowControlArea::Close)
        .child(Icon::new(IconName::WindowClose).size(px(15.)));
    div()
        .h_full()
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(10.))
        .pr(px(12.))
        .child(toggle)
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .child(minimize)
                .child(maximize)
                .child(close),
        )
}

/// 右上角按钮组：第一行是主题切换与三个窗口按钮（46 × 32，贴顶），
/// 下面留出拖动窗口的空白。
fn caption_cluster(palette: &Palette, window: &Window, cx: &mut Context<ForkSyncApp>) -> Div {
    let figma = palette.figma.is_some() || palette.framework.is_some();
    let icon_color = if figma { palette.ink } else { palette.ink2 };
    let toggle = div()
        .id("theme-toggle")
        .relative()
        .w(px(CAPTION_WIDTH))
        .h(px(CAPTION_HEIGHT))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .text_color(icon_color)
        .cursor_pointer()
        .tooltip(widgets::text_tooltip("切换主题"))
        .hover({
            let palette = *palette;
            move |style| style.bg(palette.hover).text_color(palette.ink)
        })
        .active({
            let palette = *palette;
            move |style| style.bg(palette.press)
        })
        .child(
            div()
                .relative()
                .flex_shrink_0()
                .child(icon_motion::moving_icon(
                    "theme-toggle",
                    IconName::Contrast,
                    None,
                    None,
                )),
        )
        .child(icon_motion::icon_probe("theme-toggle"))
        .on_click(cx.listener(|this, _, window, cx| {
            let next = if this.settings.value.theme == ThemePref::Dark {
                ThemePref::Light
            } else {
                ThemePref::Dark
            };
            this.set_theme(next, window, cx);
        }));
    let maximized = window.is_maximized();
    div()
        .h_full()
        .flex_shrink_0()
        .flex()
        .flex_col()
        .child(
            div()
                .flex()
                .h(px(CAPTION_HEIGHT))
                .child(toggle)
                .child(caption_button(
                    "caption-min",
                    IconName::WindowMinimize,
                    WindowControlArea::Min,
                    palette,
                ))
                .child(caption_button(
                    "caption-max",
                    if maximized {
                        IconName::WindowRestore
                    } else {
                        IconName::WindowMaximize
                    },
                    WindowControlArea::Max,
                    palette,
                ))
                .child(close_button(palette)),
        )
        .child(
            div()
                .w_full()
                .flex_grow(1.)
                .window_control_area(WindowControlArea::Drag),
        )
}

fn caption_button(
    id: &'static str,
    icon: IconName,
    area: WindowControlArea,
    palette: &Palette,
) -> impl IntoElement {
    let palette = *palette;
    div()
        .id(id)
        .w(px(CAPTION_WIDTH))
        .h(px(CAPTION_HEIGHT))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .text_color(if palette.figma.is_some() || palette.framework.is_some() {
            palette.ink
        } else {
            palette.ink2
        })
        .hover(move |style| style.bg(palette.hover).text_color(palette.ink))
        .active(move |style| style.bg(palette.press))
        .window_control_area(area)
        .child(Icon::new(icon).small())
}

fn close_button(palette: &Palette) -> impl IntoElement {
    let palette = *palette;
    div()
        .id("caption-close")
        .w(px(CAPTION_WIDTH))
        .h(px(CAPTION_HEIGHT))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .text_color(if palette.figma.is_some() || palette.framework.is_some() {
            palette.ink
        } else {
            palette.ink2
        })
        .when(palette.nomos.is_some(), |this| {
            // Nomos：关闭按钮不用红色填充（红永远是点），只做墨色悬停。
            this.hover(move |style| style.bg(palette.hover).text_color(palette.ink))
                .active(move |style| style.bg(palette.press).text_color(palette.ink))
        })
        .when(!palette.nomos.is_some(), |this| {
            this.hover(move |style| style.bg(palette.urgent).text_color(palette.on_urgent))
                .active(move |style| style.bg(palette.urgent).text_color(palette.on_urgent))
        })
        .window_control_area(WindowControlArea::Close)
        .child(Icon::new(IconName::WindowClose).small())
}
