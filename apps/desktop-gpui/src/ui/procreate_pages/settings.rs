//! Procreate 设置页（me）：铺了 24pt 绘图参考线的空画布（中央 +、凭据状态与全页唯一蓝色实心按钮）
//! → 浮出面板式偏好设置（居中标题 + 发丝线分隔 + 真实业务控件）→ 关于 → 紧贴页脚。

use gpui_kit::assets::IconName;
use gpui_kit::component::{Icon, scroll::ScrollableElement as _};
use gpui_kit::*;

use gfs_settings::Page;

use crate::{
    app::ForkSyncApp,
    theme::{self, Palette},
    ui::{procreate, settings_page, widgets},
};

use super::{DOCS_URL, panel_card};

pub fn render(
    app: &ForkSyncApp,
    palette: &Palette,
    window: &mut Window,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let Some(p) = palette.procreate else {
        return div().into_any_element();
    };
    let version = env!("CARGO_PKG_VERSION");
    let token_name = app.active_token_name().unwrap_or("未选择 Token");
    let has_token = app.active_token_name().is_some();

    // 一张铺了绘图参考线的空画布：中央 +、凭据状态与全页唯一蓝色实心按钮。
    let canvas = procreate::canvas_surface(palette, 184.)
        .child(procreate::drawing_grid(palette))
        .child(
            div()
                .absolute()
                .top(px(12.))
                .left(px(16.))
                .flex()
                .items_center()
                .gap(px(7.))
                .font_family(procreate::sans())
                .text_size(theme::font(11.))
                .text_color(p.canvas_ink2)
                .child("我的画布 · 设置")
                .child(div().text_color(p.canvas_ink2.opacity(0.6)).child("·"))
                .child(procreate::today()),
        )
        .child(
            div()
                .size_full()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(6.))
                .pt(px(6.))
                .font_family(procreate::sans())
                .child(
                    Icon::new(if has_token {
                        IconName::ShieldCheck
                    } else {
                        IconName::Plus
                    })
                    .size(px(28.))
                    .text_color(p.canvas_ink2),
                )
                .child(
                    div()
                        .font_family(procreate::display())
                        .text_size(theme::font(17.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .line_height(relative(1.25))
                        .text_color(p.stroke)
                        .child(if has_token {
                            format!("当前凭据 · {token_name}")
                        } else {
                            "还没有连接 Token".to_owned()
                        }),
                )
                .child(
                    div()
                        .text_size(theme::font(12.))
                        .line_height(relative(1.4))
                        .text_color(p.canvas_ink2)
                        .child("DPAPI 加密 · 只保存在这台电脑"),
                )
                .child(
                    div()
                        .id("procreate-settings-tokens")
                        .mt(px(6.))
                        .h(px(34.))
                        .px(px(16.))
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .rounded(px(palette.shape.control_radius))
                        .bg(p.blue)
                        .cursor_pointer()
                        .text_size(theme::font(13.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(p.on_blue)
                        .hover(move |style| style.bg(theme::mix(p.blue, p.ink, 0.08)))
                        .active(move |style| style.bg(theme::mix(p.blue, p.void, 0.12)))
                        .on_click(cx.listener(|this, _, _, cx| this.set_page(Page::Tokens, cx)))
                        .child(
                            Icon::new(IconName::KeyRound)
                                .size(px(14.))
                                .text_color(p.on_blue),
                        )
                        .child(if has_token {
                            "管理 Token"
                        } else {
                            "添加 Token"
                        }),
                ),
        );

    let setting_row = |title: &'static str, hint: &'static str, control: AnyElement| {
        div()
            .w_full()
            .min_h(px(54.))
            .px(px(16.))
            .py(px(7.))
            .flex()
            .items_center()
            .justify_between()
            .gap(px(16.))
            .font_family(procreate::sans())
            .child(
                div()
                    .min_w(px(0.))
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(
                        div()
                            .text_size(theme::font(15.))
                            .font_weight(FontWeight::MEDIUM)
                            .line_height(relative(1.25))
                            .text_color(p.ink)
                            .child(title),
                    )
                    .child(
                        div()
                            .text_size(theme::font(12.))
                            .line_height(relative(1.3))
                            .text_color(p.ink2)
                            .child(hint),
                    ),
            )
            .child(div().flex_shrink_0().child(control))
    };
    let row_sep = || div().h(px(1.)).mx(px(16.)).bg(p.hair);

    let preferences = panel_card(palette)
        .w_full()
        .flex()
        .flex_col()
        .overflow_hidden()
        .child(procreate::panel_title(palette, "偏好设置"))
        .child(setting_row(
            "皮肤",
            "切换整套色彩、圆角与图形语言",
            settings_page::skin_choices(app, palette, window, cx),
        ))
        .child(row_sep())
        .child(setting_row(
            "外观",
            "跟随系统或固定亮 / 暗主题",
            settings_page::theme_choices(app, palette, window, cx),
        ))
        .child(row_sep())
        .child(setting_row(
            "字号缩放",
            "调整整个界面的字号与布局比例",
            settings_page::scale_choices(app, palette, window, cx),
        ))
        .child(row_sep())
        .child(setting_row(
            "并发数",
            "检查与同步时同时请求的仓库数量",
            settings_page::concurrency_choices(app, palette, cx),
        ))
        .child(row_sep())
        .child(setting_row(
            "外部链接",
            "仓库地址、主页与文档用哪个浏览器打开",
            settings_page::browser_choice(app, palette, cx),
        ));

    let about = panel_card(palette)
        .w_full()
        .flex()
        .flex_col()
        .overflow_hidden()
        .child(procreate::panel_title(palette, "关于"))
        .child(
            div()
                .px(px(16.))
                .py(px(14.))
                .flex()
                .items_center()
                .gap(px(12.))
                .font_family(procreate::sans())
                .child(procreate::app_tile(palette, IconName::GitFork, 34., false))
                .child(
                    div()
                        .min_w(px(0.))
                        .flex_1()
                        .flex()
                        .flex_col()
                        .gap(px(2.))
                        .child(
                            div()
                                .text_size(theme::font(14.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(p.ink)
                                .child(format!("GitHub Fork 同步 {version}")),
                        )
                        .child(
                            div()
                                .text_size(theme::font(12.))
                                .text_color(p.ink2)
                                .child("Rust + GPUI Kit · Windows 原生桌面应用"),
                        ),
                )
                .child(
                    widgets::button("open-docs", palette, widgets::Tone::Secondary)
                        .child("打开文档")
                        .on_click(cx.listener(|this, _, _, cx| this.open_url(DOCS_URL, cx))),
                ),
        );

    div()
        .size_full()
        .min_h_0()
        .flex()
        .flex_col()
        .font_family(procreate::sans())
        .child(
            div()
                .flex_1()
                .min_h_0()
                .overflow_y_scrollbar()
                .px(px(procreate::MARGIN))
                .pt(px(10.))
                .pb(px(10.))
                .child(
                    div()
                        .w_full()
                        .max_w(px(procreate::COLUMN))
                        .mx_auto()
                        .flex()
                        .flex_col()
                        .gap(px(12.))
                        .child(canvas)
                        .child(preferences)
                        .child(about)
                        .child(
                            div()
                                .pb(px(4.))
                                .text_center()
                                .text_size(theme::font(11.5))
                                .line_height(relative(1.45))
                                .text_color(p.ink3)
                                .child("只借鉴通用绘画软件的界面语法与排版语言；不使用任何第三方商标、Logo 或业务素材。"),
                        ),
                ),
        )
        .into_any_element()
}
