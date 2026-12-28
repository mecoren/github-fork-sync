//! PlayStation-inspired 皮肤的专属页面：详情（主机游戏主页）、令牌（问一问）与设置（我的）。
//!
//! 只借鉴色彩、字体、圆角与排版语言，不使用 PlayStation 的商标、Logo 或业务素材；
//! △ ○ × □ 以几何图形重新绘制。业务数据、元素 id、右键菜单与快捷键与 GPUI 基准一致。

use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::{
    app::ForkSyncApp,
    theme::{self, Palette},
    ui::{playstation, widgets},
};

mod details;
mod settings;
mod tokens;

pub use details::render as details_page;
pub use settings::render as settings_page;
pub use tokens::render as tokens_page;

/// 玻璃面板：20pt 圆角 + 受光细边 + Glass 半透明底，无卡片投影（靠光束与玻璃分层）。
pub(crate) fn glass_panel(palette: &Palette) -> Div {
    palette.card(div())
}

/// 详情栏左缘拖拽带：悬停显示一根白色短握把，拖动改宽度，双击恢复默认。
pub(crate) fn details_splitter(
    palette: &Palette,
    dragging: bool,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let Some(ps) = palette.playstation else {
        return div().into_any_element();
    };
    let grip = div()
        .absolute()
        .top(relative(0.5))
        .mt(px(-16.))
        .left(px(7.))
        .w(px(3.))
        .h(px(32.))
        .rounded_full()
        .bg(if dragging {
            ps.focus_ring
        } else {
            ps.glass_rim
        })
        .when(!dragging, |grip| {
            grip.opacity(0.)
                .group_hover("details-splitter", |style| style.opacity(1.))
        });
    div()
        .id("details-splitter")
        .group("details-splitter")
        .absolute()
        .top_0()
        .bottom_0()
        .left(px(-14.))
        .w(px(16.))
        .cursor_col_resize()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, event: &MouseDownEvent, window, cx| {
                if event.click_count >= 2 {
                    this.reset_details_width(window, cx);
                } else {
                    this.begin_details_drag(f32::from(event.position.x), cx);
                }
                cx.stop_propagation();
            }),
        )
        .child(grip)
        .into_any_element()
}

/// 信息卡里的键值行：左 Mist 标签，右白字值。
pub(crate) fn kv_row(palette: &Palette, label: &'static str, value: SharedString) -> Div {
    let Some(ps) = palette.playstation else {
        return div();
    };
    div()
        .w_full()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(10.))
        .child(
            div()
                .flex_shrink_0()
                .font_family(playstation::sans())
                .text_size(theme::font(11.5))
                .text_color(ps.mist)
                .child(label),
        )
        .child(
            div()
                .min_w(px(0.))
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .font_family(playstation::sans())
                .text_size(theme::font(12.5))
                .text_color(ps.white)
                .child(value),
        )
}

/// 详情链接行：左 Mist 标签，右可点击地址（PS Blue 亮字），右键选择浏览器。
pub(crate) fn link_row(
    palette: &Palette,
    label: &'static str,
    text: String,
    url: Option<String>,
    element_id: String,
    cx: &mut Context<ForkSyncApp>,
) -> Div {
    let Some(ps) = palette.playstation else {
        return div();
    };
    let value = div()
        .id(SharedString::from(element_id))
        .min_w(px(0.))
        .flex_1()
        .flex()
        .items_center()
        .justify_end()
        .gap(px(5.))
        .overflow_hidden()
        .whitespace_nowrap()
        .font_family(playstation::sans())
        .text_size(theme::font(12.5));
    let value = match url {
        Some(url) => {
            let open = url.clone();
            let menu = url.clone();
            value
                .text_color(ps.glow)
                .cursor_pointer()
                .tooltip(widgets::text_tooltip(url))
                .hover(move |style| style.opacity(0.78))
                .on_click(cx.listener(move |this, _, _, cx| this.open_url(&open, cx)))
                .on_mouse_down(
                    MouseButton::Right,
                    cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                        cx.stop_propagation();
                        this.open_link_menu(Some(menu.clone()), event.position, cx);
                    }),
                )
                .child(
                    div()
                        .min_w(px(0.))
                        .overflow_hidden()
                        .text_ellipsis()
                        .child(text),
                )
                .child(
                    Icon::new(IconName::SquareArrowOutUpRight)
                        .size(px(12.))
                        .flex_shrink_0()
                        .text_color(ps.mist),
                )
        }
        None => value.text_color(ps.mist).child(
            div()
                .min_w(px(0.))
                .overflow_hidden()
                .text_ellipsis()
                .child(text),
        ),
    };
    div()
        .w_full()
        .flex()
        .items_center()
        .gap(px(10.))
        .child(
            div()
                .w(px(62.))
                .flex_shrink_0()
                .font_family(playstation::sans())
                .text_size(theme::font(11.5))
                .text_color(ps.mist)
                .child(label),
        )
        .child(value)
}

/// 页脚按键提示项：几何符号（本色）+ Mist 文字；可点击项由调用方挂 `.on_click`，悬停转白。
pub(crate) fn hint_item(
    id: &'static str,
    palette: &Palette,
    symbol: playstation::FaceSymbol,
    label: &'static str,
    disabled: bool,
) -> Stateful<Div> {
    let Some(ps) = palette.playstation else {
        return div().id(id);
    };
    let item = div()
        .id(id)
        .flex()
        .items_center()
        .gap(px(5.))
        .font_family(playstation::sans())
        .text_size(theme::font(11.5))
        .text_color(ps.mist)
        .child(playstation::face_symbol(palette, symbol, 11.))
        .child(label);
    if disabled {
        item.opacity(0.4)
    } else {
        item.cursor_pointer()
            .hover(move |style| style.text_color(ps.white))
    }
}
