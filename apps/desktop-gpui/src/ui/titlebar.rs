use std::sync::atomic::{AtomicBool, Ordering};

use gpui_kit::assets::IconName;
use gpui_kit::component::{Icon, input::Input};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use gfs_settings::{Page, ThemePref};

use crate::{
    app::ForkSyncApp,
    theme::{self, Palette},
    ui::{icon_motion, widgets},
};

/// 窗口按钮：32×32 圆角方钮、间距 2、距标题栏上/下/右各 8（参考 Arke 标题栏窗口按钮）。
const CAPTION_SIZE: f32 = 32.;
const CAPTION_GAP: f32 = 2.;
const CAPTION_INSET: f32 = 8.;
/// 距窗口顶边 16px 内的窗口按钮在最大化时把命中区延伸到屏幕边（Fitts 定律）。
const CAPTION_EDGE_REACH: f32 = 16.;

/// 指针停在关闭按钮外侧的最大化边缘命中区时，图标也应按悬停态反白。
static CLOSE_EDGE_HOVERED: AtomicBool = AtomicBool::new(false);

fn close_edge_hovered() -> bool {
    CLOSE_EDGE_HOVERED.load(Ordering::Relaxed)
}

pub fn render(app: &ForkSyncApp, window: &mut Window, cx: &mut Context<ForkSyncApp>) -> AnyElement {
    let palette = Palette::current(cx);
    if palette.amie.is_some() {
        return crate::ui::amie_pages::titlebar(app, &palette, window, cx);
    }
    if palette.procreate.is_some() {
        return crate::ui::procreate_shell::titlebar(app, &palette, window, cx);
    }
    if palette.tailscale.is_some() {
        return crate::ui::tailscale_shell::titlebar(app, &palette, window, cx);
    }
    if palette.playstation.is_some() {
        return crate::ui::playstation_shell::titlebar(app, &palette, window, cx);
    }
    if palette.glass_effect {
        return glass_titlebar(app, &palette, window, cx);
    }
    if palette.playdate.is_some() {
        return playdate_titlebar(app, &palette, window, cx);
    }
    if palette.ikea.is_some() {
        return ikea_titlebar(app, &palette, window, cx);
    }
    if palette.monzo.is_some() {
        return monzo_titlebar(app, &palette, window, cx);
    }
    if palette.remarkable.is_some() {
        return remarkable_titlebar(app, &palette, window, cx);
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

/// 纸墨标题栏：Paper 底 + 下缘发丝线；左侧小纸页墨标 + 句子式产品名；中间纸面搜索框；
/// 右侧日期小字、当前 Token 墨点与系统 caption（关闭按钮只用浅墨悬停）。
fn remarkable_titlebar(
    app: &ForkSyncApp,
    palette: &Palette,
    window: &mut Window,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let Some(rm) = palette.remarkable else {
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
        .border_color(rm.hairline)
        .child(
            div()
                .h_full()
                .flex_shrink_0()
                .flex()
                .items_center()
                .gap(px(10.))
                .pl(px(20.))
                .pr(px(6.))
                .window_control_area(WindowControlArea::Drag)
                .child(crate::ui::remarkable::paper_mark(palette, 20.))
                .child(
                    div()
                        .whitespace_nowrap()
                        .text_size(theme::font(14.))
                        .font_weight(FontWeight::NORMAL)
                        .text_color(rm.ink)
                        .child("GitHub Fork 同步"),
                ),
        )
        .child(center)
        .child(
            div()
                .h_full()
                .flex_shrink_0()
                .flex()
                .items_center()
                .gap(px(12.))
                .pr(px(4.))
                .child(
                    div()
                        .whitespace_nowrap()
                        .text_size(theme::font(12.))
                        .text_color(rm.graphite)
                        .child(crate::ui::remarkable::today()),
                )
                .child(
                    div()
                        .max_w(px(130.))
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_size(theme::font(12.))
                        .text_color(rm.graphite)
                        .child(
                            div()
                                .size(px(5.))
                                .flex_shrink_0()
                                .rounded_full()
                                .bg(if has_token { rm.ink } else { rm.graphite }),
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

/// IKEA 皮肤标题栏：白纸底 + 下缘墨线；左侧小吊牌标记 + 粗体品牌名；居中货架灰胶囊搜索框；
/// 右侧 Token 状态细框与日期；系统 caption 悬停只做墨色，不用红底。
fn ikea_titlebar(
    app: &ForkSyncApp,
    palette: &Palette,
    window: &mut Window,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let Some(ikea) = palette.ikea else {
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
            .child(ikea_search_box(app, palette, window, cx))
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
        .border_color(ikea.ink)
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
                        .flex()
                        .flex_col()
                        .items_center()
                        .flex_shrink_0()
                        .child(div().w(px(1.5)).h(px(4.)).bg(ikea.ink))
                        .child(
                            div()
                                .size(px(20.))
                                .rounded(px(0.))
                                .border_2()
                                .border_color(ikea.ink)
                                .bg(palette.surface1)
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(
                                    div()
                                        .size(px(5.))
                                        .rounded_full()
                                        .border_1()
                                        .border_color(ikea.ink),
                                ),
                        ),
                )
                .child(
                    div()
                        .whitespace_nowrap()
                        .font_family(crate::ui::ikea::numeric())
                        .text_size(theme::font(12.))
                        .font_weight(FontWeight::BOLD)
                        .line_height(relative(1.2))
                        .text_color(palette.ink)
                        .child("GITHUB FORK SYNC"),
                ),
        )
        .child(center)
        .child(
            div()
                .h_full()
                .flex_shrink_0()
                .flex()
                .items_center()
                .gap(px(10.))
                .pr(px(6.))
                .child(
                    div()
                        .max_w(px(140.))
                        .h(px(26.))
                        .px(px(10.))
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .overflow_hidden()
                        .rounded(px(999.))
                        .border_1()
                        .border_color(ikea.line)
                        .bg(palette.surface1)
                        .whitespace_nowrap()
                        .text_size(theme::font(11.5))
                        .text_color(if has_token { palette.ink } else { palette.ink3 })
                        .child(
                            div()
                                .size(px(6.))
                                .flex_shrink_0()
                                .rounded_full()
                                .bg(if has_token { ikea.blue } else { palette.ink3 }),
                        )
                        .child(
                            div()
                                .min_w(px(0.))
                                .overflow_hidden()
                                .text_ellipsis()
                                .child(token.to_owned()),
                        ),
                )
                .child(
                    div()
                        .whitespace_nowrap()
                        .text_size(theme::font(11.5))
                        .text_color(palette.ink3)
                        .child(crate::ui::ikea::today()),
                ),
        )
        .child(caption_cluster(palette, window, cx))
        .into_any_element()
}

/// IKEA 标题栏搜索框：货架浅灰胶囊 + 放大镜，聚焦换成白底蓝描边。
fn ikea_search_box(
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
            px(36.),
            px(if hint { hint_width } else { 14. }),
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
                    .text_color(if filled { palette.ink } else { palette.ink3 }),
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

/// Monzo 标题栏：画布色无硬下边线，深海军蓝圆标 + 白胶囊搜索与 Token 胶囊，复用系统窗口按钮。
fn monzo_titlebar(
    app: &ForkSyncApp,
    palette: &Palette,
    window: &mut Window,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let Some(monzo) = palette.monzo else {
        return div().into_any_element();
    };
    let token = app.active_token_name().unwrap_or("未选择 Token");
    let has_token = app.active_token_name().is_some();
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
            .child(monzo_search_box(app, palette, window, cx))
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
        .font_family(crate::ui::monzo::sans())
        .child(
            div()
                .h_full()
                .flex_shrink_0()
                .flex()
                .items_center()
                .gap(px(9.))
                .pl(px(16.))
                .pr(px(8.))
                .window_control_area(WindowControlArea::Drag)
                .child(
                    div()
                        .size(px(26.))
                        .rounded_full()
                        .bg(monzo.glass_pill)
                        .flex()
                        .items_center()
                        .justify_center()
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
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(palette.ink)
                        .child("Fork 同步"),
                ),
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
                .child(
                    div()
                        .id("monzo-titlebar-token")
                        .max_w(px(168.))
                        .h(px(28.))
                        .px(px(11.))
                        .flex()
                        .items_center()
                        .gap(px(7.))
                        .overflow_hidden()
                        .rounded(px(999.))
                        .bg(palette.surface1)
                        .whitespace_nowrap()
                        .cursor_pointer()
                        .text_size(theme::font(12.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(if has_token { palette.ink } else { palette.ink3 })
                        .hover(move |style| style.bg(palette.surface2))
                        .tooltip(widgets::text_tooltip("查看与管理 Token"))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.set_page(Page::Tokens, cx);
                        }))
                        .child(
                            div()
                                .size(px(6.))
                                .flex_shrink_0()
                                .rounded_full()
                                .bg(if has_token { palette.ok } else { palette.ink3 }),
                        )
                        .child(
                            div()
                                .min_w_0()
                                .overflow_hidden()
                                .text_ellipsis()
                                .child(token.to_owned()),
                        ),
                )
                .child(
                    div()
                        .whitespace_nowrap()
                        .text_size(theme::font(11.5))
                        .text_color(palette.ink2)
                        .child(crate::ui::monzo::today()),
                ),
        )
        .child(caption_cluster(palette, window, cx))
        .into_any_element()
}

/// Monzo 标题栏搜索框：白色 34px 胶囊，聚焦深海军蓝细环，无硬框。
fn monzo_search_box(
    app: &ForkSyncApp,
    palette: &Palette,
    window: &Window,
    cx: &mut Context<ForkSyncApp>,
) -> impl IntoElement {
    let width = (window.viewport_size().width * 0.3).clamp(px(200.), px(420.));
    let placeholder = "搜索仓库…";
    let filled = !app.query.trim().is_empty();
    let (empty, focused) = {
        let state = app.search_input.read(cx);
        (
            state.value().is_empty(),
            state.focus_handle(cx).is_focused(window),
        )
    };
    widgets::input_face(
        "toolbar-search",
        palette,
        focused,
        filled,
        empty.then_some((placeholder, px(36.), px(14.))),
        Input::new(&app.search_input)
            .cleanable(true)
            .appearance(false)
            .h_full()
            .pl(px(10.))
            .gap(px(8.))
            .text_size(theme::font(13.))
            .aria_label(placeholder)
            .prefix(
                Icon::new(IconName::Search)
                    .size(px(14.))
                    .text_color(if filled { palette.ink } else { palette.ink3 }),
            ),
    )
    .w(width)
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
/// 右侧 32×32 圆角系统 caption 按钮（悬停 `board`、关闭红底白图标）。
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
/// `TOKEN` 料号标签；居中 well 底搜索槽（聚焦 ink 描边）；右侧 32×32 圆角系统 caption 按钮。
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
/// 当前 Token 的浅蓝软标签；居中白底蓝焦点搜索框；右侧 32×32 圆角系统 caption 按钮。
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

/// Playdate 标题栏：明黄机身底 + 下缘 2pt 丝印墨线；左侧一小块反射屏标记（像素 FS）与产品名；
/// 仓库页中间是嵌入式小屏搜索框；右侧像素日期与系统 caption。
fn playdate_titlebar(
    app: &ForkSyncApp,
    palette: &Palette,
    window: &mut Window,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let Some(pd) = palette.playdate else {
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
            .child(playdate_search_box(app, palette, window, cx))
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
        .bg(pd.body)
        .border_b_2()
        .border_color(pd.ink)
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
                        .w(px(30.))
                        .h(px(24.))
                        .flex_shrink_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(4.))
                        .border_2()
                        .border_color(pd.ink)
                        .bg(pd.screen)
                        .child(crate::ui::playdate::pixel_text("FS", 2., pd.pixel)),
                )
                .child(
                    div()
                        .whitespace_nowrap()
                        .text_size(theme::font(14.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .line_height(relative(1.1))
                        .text_color(pd.ink)
                        .child("Fork 同步"),
                ),
        )
        .child(center)
        .child(div().flex().items_center().gap(px(10.)).pr(px(8.)).child(
            crate::ui::playdate::pixel_text(crate::ui::playdate::today_pixel(), 2., pd.ink),
        ))
        .child(caption_cluster(palette, window, cx))
        .into_any_element()
}

/// Playdate 搜索小屏：34px 高、8pt 圆角，银灰反射屏 + 2pt 丝印墨描边，像素黑输入字。
fn playdate_search_box(
    app: &ForkSyncApp,
    palette: &Palette,
    window: &Window,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let Some(pd) = palette.playdate else {
        return div().into_any_element();
    };
    let width = (window.viewport_size().width * 0.3).clamp(px(200.), px(440.));
    let placeholder = "搜索仓库…";
    let (empty, focused) = {
        let state = app.search_input.read(cx);
        (
            state.value().is_empty(),
            state.focus_handle(cx).is_focused(window),
        )
    };
    div()
        .relative()
        .w(width)
        .h(px(34.))
        .flex()
        .items_center()
        .rounded(px(8.))
        .border_2()
        .border_color(if focused { pd.pixel } else { pd.ink })
        .bg(pd.screen)
        .text_color(pd.pixel)
        .when(empty, |this| {
            this.child(
                div()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .left(px(32.))
                    .right(px(12.))
                    .flex()
                    .items_center()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_size(theme::font(13.))
                    .line_height(relative(1.))
                    .text_color(pd.pixel)
                    .child(placeholder),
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
                        .size(px(14.))
                        .text_color(pd.pixel),
                ),
        )
        .child(
            Input::new(&app.search_input)
                .cleanable(true)
                .appearance(false)
                .h_full()
                .pl(px(32.))
                .pr(px(12.))
                .gap(px(8.))
                .text_size(theme::font(13.))
                .text_color(pd.pixel)
                .aria_label("搜索仓库"),
        )
        .into_any_element()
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

/// 窗口按钮圆角：Arke 参考为 8；直角或 0–2pt 控件圆角的皮肤用自身令牌。
fn caption_radius(palette: &Palette) -> f32 {
    if palette.amie.is_some() {
        return 999.;
    }
    if palette.nomos.is_some()
        || palette.ikea.is_some()
        || palette.remarkable.is_some()
        || palette.monzo.is_some()
    {
        palette.shape.menu_item_radius
    } else {
        8.
    }
}

/// 窗口按钮外壳：32×32 圆角方钮、图标居中；悬停中性底 + ink 图标，
/// 关闭按钮悬停改为 urgent 红底白图标（Nomos / IKEA / reMarkable 例外：只用墨色悬停）。
fn caption_button_face(
    id: &'static str,
    palette: &Palette,
    icon_color: Hsla,
    radius: f32,
    close: bool,
) -> Stateful<Div> {
    let palette = *palette;
    let ink_close = palette.nomos.is_some()
        || palette.ikea.is_some()
        || palette.remarkable.is_some()
        || palette.monzo.is_some();
    let red_close = close && !ink_close;
    let hover_bg = if red_close {
        palette.urgent
    } else {
        palette.hover
    };
    let hover_icon = if red_close {
        palette.on_urgent
    } else {
        palette.ink
    };
    div()
        .id(id)
        .size(px(CAPTION_SIZE))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(radius))
        .text_color(icon_color)
        .hover(move |style| style.bg(hover_bg).text_color(hover_icon))
        .active(move |style| {
            if red_close {
                style.bg(palette.urgent)
            } else {
                style.bg(palette.press)
            }
        })
}

/// 最大化时窗口按钮的额外命中区：从窗口顶边向下到按钮下缘，向右补上按钮间距；
/// 关闭按钮贴近右边缘时再补到窗口右缘。未最大化或按钮不在标题栏顶部时返回 None。
fn caption_edge_bounds(
    button: Bounds<Pixels>,
    viewport: Size<Pixels>,
    maximized: bool,
    last: bool,
    gap: Pixels,
) -> Option<Bounds<Pixels>> {
    if !maximized || button.top() > px(CAPTION_EDGE_REACH) {
        return None;
    }
    let right = if !last {
        button.right() + gap
    } else if viewport.width - button.right() <= px(CAPTION_EDGE_REACH) {
        viewport.width
    } else {
        button.right()
    };
    Some(Bounds::from_corners(
        point(button.left(), px(0.)),
        point(right, button.bottom()),
    ))
}

/// 窗口按钮的额外命中区（覆盖整个按钮）：最大化时注册延伸到屏幕边的命中区，
/// 指针落在额外区时在按钮位置画出与悬停相同的圆角底；关闭按钮同时反白图标。
fn caption_edge_hit(
    area: WindowControlArea,
    last: bool,
    hover_bg: Hsla,
    radius: f32,
) -> impl IntoElement {
    canvas(
        move |button, window, _| {
            caption_edge_bounds(
                button,
                window.viewport_size(),
                window.is_maximized(),
                last,
                px(CAPTION_GAP),
            )
            .map(|edge| window.insert_hitbox(edge, HitboxBehavior::Normal))
        },
        move |button, hitbox, window, cx| {
            let Some(hitbox) = hitbox else {
                if last && CLOSE_EDGE_HOVERED.swap(false, Ordering::Relaxed) {
                    let view = window.current_view();
                    window.defer(cx, move |_, cx| cx.notify(view));
                }
                return;
            };
            let edge = hitbox.clone();
            let in_edge = move |window: &Window| {
                edge.is_hovered(window) && !button.contains(&window.mouse_position())
            };
            let lit = in_edge(window);
            // 关闭按钮在额外命中区也要反白图标：图标颜色在渲染时读取这个标记。
            if last && CLOSE_EDGE_HOVERED.swap(lit, Ordering::Relaxed) != lit {
                let view = window.current_view();
                window.defer(cx, move |_, cx| cx.notify(view));
            }
            if lit {
                window.paint_quad(fill(button, hover_bg).corner_radii(px(radius)));
            }
            window.insert_window_control_hitbox(area, hitbox);
            // 指针移入/移出额外命中区时重绘一次，画出或擦掉按钮位置的悬停底。
            window.on_mouse_event(move |_: &MouseMoveEvent, phase, window, _| {
                if phase == DispatchPhase::Bubble && in_edge(window) != lit {
                    window.refresh();
                }
            });
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

/// 右上角按钮组（参考 Arke 标题栏窗口按钮）：主题切换与三个窗口按钮排成一行，
/// 每个 32×32 圆角方钮、间距 2、距右/上/下各 8；未最大化时四周 8px 留白仍是拖拽区，
/// 最大化时各窗口按钮的命中区向上（关闭按钮同时向右）延伸到屏幕边，甩向角落即可关闭窗口。
pub(crate) fn caption_cluster(
    palette: &Palette,
    window: &Window,
    cx: &mut Context<ForkSyncApp>,
) -> Div {
    let figma = palette.figma.is_some() || palette.framework.is_some() || palette.ikea.is_some();
    let icon_color = if figma { palette.ink } else { palette.ink2 };
    let radius = caption_radius(palette);
    let ink_close = palette.nomos.is_some()
        || palette.ikea.is_some()
        || palette.remarkable.is_some()
        || palette.monzo.is_some();
    let toggle = caption_button_face("theme-toggle", palette, icon_color, radius, false)
        .relative()
        .cursor_pointer()
        .tooltip(widgets::text_tooltip("切换主题"))
        .child(
            div()
                .relative()
                .flex_shrink_0()
                .child(icon_motion::moving_icon(
                    "theme-toggle",
                    IconName::Contrast,
                    None,
                    Some(px(16.)),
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
    let min = caption_button_face("caption-min", palette, icon_color, radius, false)
        .window_control_area(WindowControlArea::Min)
        .child(caption_edge_hit(
            WindowControlArea::Min,
            false,
            palette.hover,
            radius,
        ))
        .child(Icon::new(IconName::WindowMinimize).size(px(16.)));
    let max = caption_button_face("caption-max", palette, icon_color, radius, false)
        .window_control_area(WindowControlArea::Max)
        .child(caption_edge_hit(
            WindowControlArea::Max,
            false,
            palette.hover,
            radius,
        ))
        .child(
            Icon::new(if maximized {
                IconName::WindowRestore
            } else {
                IconName::WindowMaximize
            })
            .size(px(16.)),
        );
    let close_hover = if ink_close {
        palette.hover
    } else {
        palette.urgent
    };
    let close_rest = if close_edge_hovered() {
        if ink_close {
            palette.ink
        } else {
            palette.on_urgent
        }
    } else {
        icon_color
    };
    let close = caption_button_face("caption-close", palette, close_rest, radius, true)
        .window_control_area(WindowControlArea::Close)
        .child(caption_edge_hit(
            WindowControlArea::Close,
            true,
            close_hover,
            radius,
        ))
        .child(Icon::new(IconName::WindowClose).size(px(16.)));
    div()
        .relative()
        .h_full()
        .flex_shrink_0()
        .flex()
        .items_center()
        .pr(px(CAPTION_INSET))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(CAPTION_GAP))
                .child(toggle)
                .child(min)
                .child(max)
                .child(close),
        )
        // 留白处在还原时仍可拖动窗口；排在按钮之后，最大化时按钮的延伸命中区优先。
        .child(
            div()
                .absolute()
                .top_0()
                .bottom_0()
                .right_0()
                .w(px(CAPTION_INSET))
                .window_control_area(WindowControlArea::Drag),
        )
        .child(
            div()
                .absolute()
                .top_0()
                .left_0()
                .right_0()
                .h(px(CAPTION_INSET))
                .window_control_area(WindowControlArea::Drag),
        )
        .child(
            div()
                .absolute()
                .bottom_0()
                .left_0()
                .right_0()
                .h(px(CAPTION_INSET))
                .window_control_area(WindowControlArea::Drag),
        )
}

#[cfg(test)]
mod tests {
    use super::{CAPTION_GAP, CAPTION_INSET, CAPTION_SIZE, caption_edge_bounds};
    use crate::theme;
    use gpui_kit::gpui::{Bounds, Pixels, Point, Size, point, px, size};

    const VIEWPORT: Size<Pixels> = Size {
        width: px(1180.),
        height: px(760.),
    };

    /// 按标题栏布局构造最小化 / 最大化 / 关闭三个窗口按钮的位置。
    fn buttons() -> [Bounds<Pixels>; 3] {
        let top = px((theme::TITLEBAR_HEIGHT - CAPTION_SIZE) / 2.);
        let close_left = VIEWPORT.width - px(CAPTION_INSET + CAPTION_SIZE);
        [2., 1., 0.].map(|n| {
            Bounds::new(
                point(close_left - px((CAPTION_SIZE + CAPTION_GAP) * n), top),
                size(px(CAPTION_SIZE), px(CAPTION_SIZE)),
            )
        })
    }

    /// 点击落在哪个窗口按钮上（0 最小化、1 最大化、2 关闭）。
    fn target(at: Point<Pixels>, maximized: bool) -> Option<usize> {
        buttons().iter().enumerate().position(|(ix, button)| {
            button.contains(&at)
                || caption_edge_bounds(*button, VIEWPORT, maximized, ix == 2, px(CAPTION_GAP))
                    .is_some_and(|edge| edge.contains(&at))
        })
    }

    #[test]
    fn maximized_corner_pixel_closes() {
        let corner = point(VIEWPORT.width - px(1.), px(0.));
        assert_eq!(target(corner, true), Some(2));
        assert_eq!(target(corner, false), None);
    }

    #[test]
    fn maximized_top_edge_above_each_button_hits_it() {
        for (ix, button) in buttons().iter().enumerate() {
            let above = point(button.center().x, px(0.));
            assert_eq!(target(above, true), Some(ix));
            assert_eq!(target(above, false), None);
            // 按钮间距的上方仍归前一个按钮，不留死像素。
            if ix < 2 {
                let gap = point(button.right() + px(CAPTION_GAP / 2.), px(0.));
                assert_eq!(target(gap, true), Some(ix));
            }
        }
        // 关闭按钮右侧的 8px 留白也算关闭。
        let right = point(VIEWPORT.width - px(1.), buttons()[2].center().y);
        assert_eq!(target(right, true), Some(2));
    }

    #[test]
    fn edge_reach_stays_near_the_caption_row() {
        let [min, ..] = buttons();
        // 按钮下方与最小化按钮左侧不延伸。
        let below = point(VIEWPORT.width - px(1.), min.bottom() + px(1.));
        assert_eq!(target(below, true), None);
        let left = point(min.left() - px(1.), px(0.));
        assert_eq!(target(left, true), None);
        // 不在顶部的按钮（例如内容区里的按钮）保持自身范围。
        let low = Bounds::new(
            point(px(100.), px(200.)),
            size(px(CAPTION_SIZE), px(CAPTION_SIZE)),
        );
        assert_eq!(
            caption_edge_bounds(low, VIEWPORT, true, true, px(CAPTION_GAP)),
            None
        );
        // 不贴右边的不算关闭按钮的右侧延伸。
        let inner = Bounds::new(
            point(px(100.), px(CAPTION_INSET)),
            size(px(CAPTION_SIZE), px(CAPTION_SIZE)),
        );
        let edge = caption_edge_bounds(inner, VIEWPORT, true, true, px(CAPTION_GAP))
            .expect("near the top");
        assert_eq!(edge.right(), inner.right());
        assert_eq!(edge.top(), px(0.));
    }
}
