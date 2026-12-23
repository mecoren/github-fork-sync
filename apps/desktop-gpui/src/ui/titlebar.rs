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

/// 右上角按钮组：第一行是主题切换与三个窗口按钮（46 × 32，贴顶），
/// 下面留出拖动窗口的空白。
fn caption_cluster(palette: &Palette, window: &Window, cx: &mut Context<ForkSyncApp>) -> Div {
    let toggle = div()
        .id("theme-toggle")
        .relative()
        .w(px(CAPTION_WIDTH))
        .h(px(CAPTION_HEIGHT))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .text_color(palette.ink2)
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
        .text_color(palette.ink2)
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
        .text_color(palette.ink2)
        .hover(move |style| style.bg(palette.urgent).text_color(palette.on_urgent))
        .active(move |style| style.bg(palette.urgent).text_color(palette.on_urgent))
        .window_control_area(WindowControlArea::Close)
        .child(Icon::new(IconName::WindowClose).small())
}
