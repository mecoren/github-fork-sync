//! PlayStation 设置页（我的的转译）：
//! 居中资料页（眉标居中）→ 120pt 玻璃圆盘 + 四键菱形头像徽记（背后 Beam 光晕）→
//! **登录台持有本屏唯一焦点框**（右侧蓝色 × 圆键）→ 偏好设置玻璃列表（复用全部业务选择器）→
//! 页尾按键提示 + footer 贴底。

use gpui_kit::assets::IconName;
use gpui_kit::component::{Icon, scroll::ScrollableElement as _};
use gpui_kit::*;

use gfs_settings::{Page, ThemePref};

use crate::{
    app::ForkSyncApp,
    theme::{self, Palette},
    ui::{
        playstation::{self, FaceSymbol},
        settings_page, widgets,
    },
};

use super::{glass_panel, hint_item};

const DOCS_URL: &str =
    "https://docs.github.com/en/rest/repos/repos#sync-a-fork-branch-with-the-upstream-repository";

pub fn render(
    app: &ForkSyncApp,
    palette: &Palette,
    window: &mut Window,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let Some(ps) = palette.playstation else {
        return div().into_any_element();
    };
    let version = env!("CARGO_PKG_VERSION");
    let has_token = app.vault.active().is_some();
    let token_name = app
        .active_token_name()
        .map(|name| name.to_owned())
        .unwrap_or_else(|| "还没有连接令牌".to_owned());

    // 居中页面的眉标也居中（iter3 定稿：避免左眉标与居中徽记轴线打架）。
    let heading = div()
        .w_full()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(4.))
        .font_family(playstation::sans())
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .text_size(theme::font(10.5))
                .font_weight(FontWeight::MEDIUM)
                .line_height(relative(1.3))
                .text_color(ps.mist)
                .child(playstation::wide_label("PROFILE"))
                .child(div().text_color(ps.mist.opacity(0.6)).child("·"))
                .child(playstation::today()),
        )
        .child(playstation::face_disc(palette, 120.))
        .child(
            div()
                .mt(px(2.))
                .font_family(playstation::display())
                .text_size(theme::font(30.))
                .font_weight(FontWeight::LIGHT)
                .line_height(relative(1.15))
                .text_color(ps.white)
                .child("这台电脑"),
        );

    // 登录台：整块玻璃控制台持有本屏唯一焦点框，右侧蓝色 × 圆键进入令牌页。
    let login_inner = glass_panel(palette)
        .w_full()
        .flex()
        .items_center()
        .gap(px(14.))
        .px(px(18.))
        .py(px(12.))
        .font_family(playstation::sans())
        .child(
            div()
                .size(px(44.))
                .flex_shrink_0()
                .rounded_full()
                .border_1()
                .border_color(ps.glass_rim)
                .bg(ps.glass_strong)
                .flex()
                .items_center()
                .justify_center()
                .child(
                    Icon::new(IconName::KeyRound)
                        .size(px(20.))
                        .text_color(if has_token { ps.white } else { ps.mist }),
                ),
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
                        .text_size(theme::font(10.5))
                        .font_weight(FontWeight::MEDIUM)
                        .line_height(relative(1.3))
                        .text_color(ps.mist)
                        .child(playstation::wide_label("LOGIN")),
                )
                .child(
                    div()
                        .min_w(px(0.))
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .text_size(theme::font(16.))
                        .font_weight(FontWeight::NORMAL)
                        .line_height(relative(1.25))
                        .text_color(ps.white)
                        .child(token_name),
                )
                .child(
                    div()
                        .text_size(theme::font(12.))
                        .line_height(relative(1.4))
                        .text_color(ps.mist)
                        .child(if has_token {
                            "DPAPI 加密保存在本机 · 同一时间只有一枚令牌生效"
                        } else {
                            "添加 GitHub Personal Access Token，把这台电脑接入 GitHub。"
                        }),
                ),
        )
        .child(
            playstation::round_x_button("settings-tokens", palette, 42., false)
                .tooltip(widgets::text_tooltip("管理令牌"))
                .on_click(cx.listener(|this, _, _, cx| this.set_page(Page::Tokens, cx))),
        );
    let login_console = div()
        .w_full()
        .flex()
        .justify_center()
        .child(playstation::focus_ring(
            palette,
            palette.shape.panel_radius,
            login_inner,
        ));

    // 偏好设置列表：复用全部业务选择器；52px 行高、玻璃面板、发丝线分行。
    let setting_row = |title: &'static str, hint: &'static str, control: AnyElement| {
        div()
            .w_full()
            .min_h(px(48.))
            .px(px(18.))
            .py(px(6.))
            .flex()
            .items_center()
            .justify_between()
            .gap(px(16.))
            .font_family(playstation::sans())
            .child(
                div()
                    .min_w(px(0.))
                    .flex()
                    .flex_col()
                    .gap(px(1.))
                    .child(
                        div()
                            .whitespace_nowrap()
                            .text_size(theme::font(14.5))
                            .font_weight(FontWeight::NORMAL)
                            .line_height(relative(1.3))
                            .text_color(ps.white)
                            .child(title),
                    )
                    .child(
                        div()
                            .min_w(px(0.))
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_ellipsis()
                            .text_size(theme::font(11.5))
                            .line_height(relative(1.3))
                            .text_color(ps.mist)
                            .child(hint),
                    ),
            )
            .child(div().flex_shrink_0().child(control))
    };
    let row_sep = || div().h(px(1.)).mx(px(18.)).bg(ps.glass_rim.opacity(0.6));

    let preferences = glass_panel(palette)
        .w_full()
        .flex()
        .flex_col()
        .overflow_hidden()
        .child(setting_row(
            "皮肤",
            "切换整套色彩、圆角与排版语言",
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
        ))
        .child(row_sep())
        .child(
            div()
                .w_full()
                .min_h(px(48.))
                .px(px(18.))
                .py(px(6.))
                .flex()
                .items_center()
                .justify_between()
                .gap(px(12.))
                .font_family(playstation::sans())
                .child(
                    div()
                        .min_w(px(0.))
                        .flex()
                        .items_center()
                        .gap(px(10.))
                        .child(playstation::repo_tile(palette, IconName::GitFork, 36.))
                        .child(
                            div()
                                .min_w(px(0.))
                                .flex()
                                .flex_col()
                                .gap(px(1.))
                                .child(
                                    div()
                                        .text_size(theme::font(13.5))
                                        .font_weight(FontWeight::NORMAL)
                                        .text_color(ps.white)
                                        .child(format!("GitHub Fork 同步 {version}")),
                                )
                                .child(
                                    div()
                                        .text_size(theme::font(11.5))
                                        .text_color(ps.mist)
                                        .child("Rust + GPUI Kit · Windows 原生桌面应用"),
                                ),
                        ),
                )
                .child(
                    widgets::button("open-docs", palette, widgets::Tone::Secondary)
                        .child("打开文档")
                        .on_click(cx.listener(|this, _, _, cx| this.open_url(DOCS_URL, cx))),
                ),
        );

    // 页尾按键提示：与桌面操作一一对应（× 管理令牌 / ○ 返回仓库 / △ 打开文档 / □ 切换明暗）。
    let dark_now = palette.dark;
    let hints = div()
        .w_full()
        .flex()
        .items_center()
        .justify_center()
        .gap(px(20.))
        .pt(px(2.))
        .child(
            hint_item(
                "ps-settings-tokens",
                palette,
                FaceSymbol::Cross,
                "管理令牌",
                false,
            )
            .on_click(cx.listener(|this, _, _, cx| this.set_page(Page::Tokens, cx))),
        )
        .child(
            hint_item(
                "ps-settings-back",
                palette,
                FaceSymbol::Circle,
                "返回仓库",
                false,
            )
            .on_click(cx.listener(|this, _, _, cx| this.set_page(Page::Repos, cx))),
        )
        .child(
            hint_item(
                "ps-settings-docs",
                palette,
                FaceSymbol::Triangle,
                "打开文档",
                false,
            )
            .on_click(cx.listener(|this, _, _, cx| this.open_url(DOCS_URL, cx))),
        )
        .child(
            hint_item(
                "ps-settings-theme",
                palette,
                FaceSymbol::Square,
                if dark_now {
                    "切换亮色"
                } else {
                    "切换暗色"
                },
                false,
            )
            .on_click(cx.listener(move |this, _, window, cx| {
                let target = if dark_now {
                    ThemePref::Light
                } else {
                    ThemePref::Dark
                };
                this.set_theme(target, window, cx);
            })),
        );

    let footer = div()
        .w_full()
        .pt(px(2.))
        .pb(px(4.))
        .text_center()
        .font_family(playstation::sans())
        .text_size(theme::font(11.5))
        .line_height(relative(1.45))
        .text_color(ps.mist.opacity(0.82))
        .child(format!(
            "FORK SYNC {version} · {} · 只借鉴主机待机界面的设计语言，不使用任何第三方商标、Logo 或业务素材。",
            playstation::today()
        ));

    div()
        .size_full()
        .min_h_0()
        .flex()
        .flex_col()
        .font_family(playstation::sans())
        .child(
            div()
                .flex_1()
                .min_h_0()
                .overflow_y_scrollbar()
                .px(px(playstation::MARGIN))
                .pt(px(10.))
                .pb(px(8.))
                .child(
                    div()
                        .w_full()
                        .max_w(px(760.))
                        .mx_auto()
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap(px(10.))
                        .child(heading)
                        .child(login_console)
                        .child(preferences)
                        .child(hints)
                        .child(footer),
                ),
        )
        .into_any_element()
}
