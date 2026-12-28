//! Tailscale 设置页（me 的转译）：登录拓扑画布（这台电脑 ⋯ offline / active ⋯ GitHub）+ 蓝色动作 →
//! 偏好设置白卡（复用全部业务选择器，单行列表密度）→ 近黑终端块（每屏唯一锚点）→ 页脚。

use gpui_kit::assets::IconName;
use gpui_kit::component::{Icon, scroll::ScrollableElement as _};
use gpui_kit::*;

use gfs_settings::Page;

use crate::{
    app::ForkSyncApp,
    theme::{self, Palette},
    ui::{settings_page, tailscale, widgets},
};

use super::{DOCS_URL, icon_tile, panel_card};

pub fn render(
    app: &ForkSyncApp,
    palette: &Palette,
    window: &mut Window,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let Some(ts) = palette.tailscale else {
        return div().into_any_element();
    };
    let version = env!("CARGO_PKG_VERSION");
    let online = app.vault.active().is_some();
    let token_name = app.active_token_name().unwrap_or("未选择 Token");
    let has_token = app.active_token_name().is_some();

    let header = tailscale::page_header(
        palette,
        "SETTINGS",
        "这台设备".into(),
        None,
        "登录拓扑、外观偏好与终端状态。".into(),
        tailscale::tag_capsule(palette, "dpapi / local", false),
    );

    // 登录拓扑画布：这台电脑 ⋯ 虚线 offline ⋯ GitHub；在线时链路变蓝并标 active。
    let login_card = panel_card(palette)
        .w_full()
        .flex()
        .flex_col()
        .child(
            div()
                .px(px(14.))
                .pt(px(9.))
                .pb(px(2.))
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .font_family(tailscale::mono())
                        .text_size(theme::font(10.))
                        .text_color(palette.ink2)
                        .child("LOGIN"),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .child(
                            div()
                                .size(px(6.))
                                .rounded_full()
                                .bg(if online { ts.green } else { palette.ink3 }),
                        )
                        .child(
                            div()
                                .font_family(tailscale::mono())
                                .text_size(theme::font(10.))
                                .text_color(palette.ink2)
                                .child(if online { "online" } else { "offline" }),
                        ),
                ),
        )
        .child(
            div().px(px(14.)).child(tailscale::login_topology(
                palette,
                online,
                "这台电脑",
                "DPAPI / local",
                "GitHub",
                "api.github.com",
                170.,
                720.,
            )),
        )
        .child(
            div()
                .px(px(14.))
                .pt(px(6.))
                .pb(px(10.))
                .flex()
                .items_center()
                .justify_between()
                .gap(px(12.))
                .font_family(tailscale::sans())
                .child(
                    div()
                        .min_w(px(0.))
                        .text_size(theme::font(13.))
                        .line_height(relative(1.45))
                        .text_color(palette.ink)
                        .child(if has_token {
                            format!("当前 Token：{token_name}。请求只发送给 api.github.com。")
                        } else {
                            "还没有连接 Token。添加一个 GitHub Personal Access Token，把这台电脑接入 GitHub。"
                                .to_owned()
                        }),
                )
                .child(
                    widgets::button(
                        "tailscale-settings-tokens",
                        palette,
                        widgets::Tone::Primary,
                    )
                    .child(
                        Icon::new(IconName::KeyRound)
                            .size(px(14.))
                            .text_color(palette.on_action),
                    )
                    .child(if has_token { "管理 Token" } else { "添加 Token" })
                    .on_click(cx.listener(|this, _, _, cx| this.set_page(Page::Tokens, cx))),
                ),
        );

    // 单行设置项：左侧标题 + 暖灰说明同行，右侧真实业务控件（同一套选择器）。
    let setting_row = |title: &'static str, hint: &'static str, control: AnyElement| {
        div()
            .w_full()
            .min_h(px(48.))
            .px(px(16.))
            .py(px(6.))
            .flex()
            .items_center()
            .justify_between()
            .gap(px(16.))
            .font_family(tailscale::sans())
            .child(
                div()
                    .min_w(px(0.))
                    .flex()
                    .items_baseline()
                    .gap(px(10.))
                    .child(
                        div()
                            .flex_shrink_0()
                            .whitespace_nowrap()
                            .text_size(theme::font(14.5))
                            .font_weight(FontWeight::MEDIUM)
                            .line_height(relative(1.25))
                            .text_color(ts.ink0)
                            .child(title),
                    )
                    .child(
                        div()
                            .min_w(px(0.))
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_ellipsis()
                            .text_size(theme::font(12.))
                            .line_height(relative(1.3))
                            .text_color(palette.ink2)
                            .child(hint),
                    ),
            )
            .child(div().flex_shrink_0().child(control))
    };
    let row_sep = || div().h(px(1.)).mx(px(16.)).bg(palette.hairline);

    let preferences = panel_card(palette)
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
                .px(px(16.))
                .py(px(6.))
                .flex()
                .items_center()
                .justify_between()
                .gap(px(12.))
                .font_family(tailscale::sans())
                .child(
                    div()
                        .min_w(px(0.))
                        .flex()
                        .items_center()
                        .gap(px(10.))
                        .child(icon_tile(palette, IconName::GitFork, 30., false))
                        .child(
                            div()
                                .min_w(px(0.))
                                .flex()
                                .flex_col()
                                .gap(px(1.))
                                .child(
                                    div()
                                        .text_size(theme::font(13.5))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(ts.ink0)
                                        .child(format!("GitHub Fork 同步 {version}")),
                                )
                                .child(
                                    div()
                                        .text_size(theme::font(11.5))
                                        .text_color(palette.ink2)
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

    // 近黑终端块：全屏唯一锚点；三行等宽设备状态（repos / behind / auth）。
    let status = app.statusbar();
    let behind = app.metrics().behind;
    let terminal = tailscale::terminal_block(
        palette,
        "fork-sync status",
        vec![
            tailscale::TerminalLine {
                key: "repos".into(),
                value: format!("{} tracked / {} forks", status.repos, status.forks).into(),
                green: status.repos > 0,
            },
            tailscale::TerminalLine {
                key: "behind".into(),
                value: format!("{behind} to sync").into(),
                green: behind == 0,
            },
            tailscale::TerminalLine {
                key: "auth".into(),
                value: if has_token {
                    "dpapi / token ready".into()
                } else {
                    "no token".into()
                },
                green: has_token,
            },
        ],
    );

    div()
        .size_full()
        .min_h_0()
        .flex()
        .flex_col()
        .font_family(tailscale::sans())
        .child(
            div()
                .flex_1()
                .min_h_0()
                .overflow_y_scrollbar()
                .px(px(tailscale::MARGIN))
                .pt(px(10.))
                .pb(px(8.))
                .child(
                    div()
                        .w_full()
                        .max_w(px(tailscale::COLUMN))
                        .mx_auto()
                        .flex()
                        .flex_col()
                        .gap(px(10.))
                        .child(header)
                        .child(login_card)
                        .child(preferences)
                        .child(terminal)
                        .child(
                            div()
                                .pb(px(2.))
                                .text_center()
                                .font_family(tailscale::sans())
                                .text_size(theme::font(11.5))
                                .line_height(relative(1.45))
                                .text_color(palette.ink3)
                                .child(format!(
                                    "FORK SYNC {version} · {} · 只借鉴通用网络控制台设计语言，不使用任何第三方商标、Logo 或业务素材。",
                                    tailscale::today_cn()
                                )),
                        ),
                ),
        )
        .into_any_element()
}
