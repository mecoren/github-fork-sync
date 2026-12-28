//! PlayStation 令牌页（问一问的转译）：
//! 多行 Light 大标题（不截断）→ 中部四键菱形 132pt + Beam 光晕（开机画面）→
//! 无底色建议行（左侧符号当按键提示）→ **输入台持有本屏唯一焦点框**（右侧蓝色 × 圆键）→ 已保存令牌玻璃列表。

use gpui_kit::assets::IconName;
use gpui_kit::component::{Icon, input::Input, scroll::ScrollableElement as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use gfs_model::format;
use gfs_settings::Page;

use crate::{
    app::ForkSyncApp,
    theme::{self, Palette},
    ui::{
        playstation::{self, FaceSymbol},
        widgets,
    },
};

use super::glass_panel;

pub fn render(
    app: &ForkSyncApp,
    palette: &Palette,
    window: &Window,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let Some(ps) = palette.playstation else {
        return div().into_any_element();
    };
    let count = app.vault.tokens.len();
    let active_name = app
        .active_token_name()
        .map(|name| name.to_owned())
        .unwrap_or_else(|| "还没有生效的令牌".to_owned());
    let editing = app.editing_token.is_some();

    // 标题区：眉标 + 真实日期；大标题多行 Light，绝不截断。
    let heading = div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(8.))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .font_family(playstation::sans())
                .text_size(theme::font(10.5))
                .font_weight(FontWeight::MEDIUM)
                .line_height(relative(1.3))
                .text_color(ps.mist)
                .child(playstation::wide_label("TOKENS"))
                .child(div().text_color(ps.mist.opacity(0.6)).child("·"))
                .child(playstation::today()),
        )
        .child(
            div()
                .font_family(playstation::display())
                .text_size(theme::font(34.))
                .font_weight(FontWeight::LIGHT)
                .line_height(relative(1.16))
                .text_color(ps.white)
                .child("把 GitHub 令牌\n交给这台电脑。"),
        )
        .child(
            div()
                .max_w(px(560.))
                .font_family(playstation::sans())
                .text_size(theme::font(13.5))
                .line_height(relative(1.55))
                .text_color(ps.mist)
                .child(
                    "令牌以当前 Windows 用户的 DPAPI 加密保存在本机，请求只发送给 api.github.com。",
                ),
        );

    // 中部空白交给四键菱形（约 132pt，背后一团 Beam 光晕）——本页的开机画面。
    let hero = div()
        .w_full()
        .flex()
        .justify_center()
        .py(px(2.))
        .child(playstation::hero_face(palette, 120.));

    // 建议行：无底色，左侧符号当按键提示；只有可点击行带箭头与悬停亮字。
    let to_settings = suggestion_row(
        palette,
        FaceSymbol::Square,
        "外观与皮肤",
        "在设置页切换皮肤、明暗、字号与并发数。",
        true,
    )
    .on_click(cx.listener(|this, _, _, cx| this.set_page(Page::Settings, cx)));
    let to_repos = suggestion_row(
        palette,
        FaceSymbol::Triangle,
        "回到仓库",
        "令牌就绪后，回主机首页查看落后与同步。",
        true,
    )
    .on_click(cx.listener(|this, _, _, cx| this.set_page(Page::Repos, cx)));
    let active_row = suggestion_row(palette, FaceSymbol::Circle, "当前生效", &active_name, false);
    let suggestions = div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(2.))
        .child(active_row)
        .child(to_repos)
        .child(to_settings);

    let (name_empty, name_focused, token_empty, token_focused) = {
        let name = app.token_name_input.read(cx);
        let token = app.token_value_input.read(cx);
        (
            name.value().trim().is_empty(),
            name.focus_handle(cx).is_focused(window),
            token.value().trim().is_empty(),
            token.focus_handle(cx).is_focused(window),
        )
    };
    let ready = !name_empty && !token_empty;

    let name_field = widgets::input_face(
        "token-name-field",
        palette,
        name_focused,
        !name_empty,
        name_empty.then_some(("名称", px(12.), px(8.))),
        Input::new(&app.token_name_input)
            .appearance(false)
            .cleanable(true)
            .h_full()
            .pl(px(11.))
            .pr(px(8.))
            .text_size(theme::font(13.5))
            .aria_label("名称"),
    )
    .w(px(196.));
    let value_field = widgets::input_face(
        "token-value-field",
        palette,
        token_focused,
        !token_empty,
        token_empty.then_some(("Token（ghp_…）", px(12.), px(10.))),
        Input::new(&app.token_value_input)
            .appearance(false)
            .mask_toggle()
            .cleanable(true)
            .h_full()
            .pl(px(11.))
            .pr(px(8.))
            .gap(px(6.))
            .text_size(theme::font(13.5))
            .aria_label("Token"),
    )
    .flex_1()
    .min_w(px(0.));

    // 蓝色 × 圆键：控制台输入台的提交键；未就绪降到 40% 仍可点击得到校验提示。
    let send = playstation::round_x_button("save-token", palette, 40., !ready)
        .tooltip(widgets::text_tooltip(if editing {
            "保存修改"
        } else {
            "保存令牌"
        }))
        .on_click(cx.listener(|this, _, window, cx| {
            this.save_token(window, cx);
        }));

    let cancel_edit = widgets::button("cancel-token-edit", palette, widgets::Tone::Secondary)
        .child("取消编辑")
        .on_click(cx.listener(|this, _, window, cx| {
            this.cancel_edit_token(window, cx);
        }));

    let console_inner = glass_panel(palette)
        .w_full()
        .flex()
        .flex_col()
        .child(
            div()
                .px(px(16.))
                .pt(px(12.))
                .pb(px(10.))
                .flex()
                .items_center()
                .justify_between()
                .gap(px(10.))
                .font_family(playstation::sans())
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .child(
                            div()
                                .text_size(theme::font(10.5))
                                .font_weight(FontWeight::MEDIUM)
                                .line_height(relative(1.3))
                                .text_color(ps.mist)
                                .child(playstation::wide_label("NEW TOKEN")),
                        )
                        .when(editing, |this| {
                            this.child(
                                div()
                                    .text_size(theme::font(11.5))
                                    .text_color(ps.mist)
                                    .child("正在编辑 · 保存后将覆盖原值"),
                            )
                        }),
                )
                .child(
                    div()
                        .min_w(px(0.))
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .text_size(theme::font(11.5))
                        .text_color(ps.mist)
                        .child(format!("当前：{active_name}")),
                ),
        )
        .when(editing, |this| {
            this.child(
                div()
                    .px(px(16.))
                    .pb(px(8.))
                    .flex()
                    .items_center()
                    .justify_end()
                    .child(cancel_edit),
            )
        })
        .child(
            div()
                .px(px(16.))
                .pb(px(14.))
                .flex()
                .items_center()
                .gap(px(10.))
                .child(name_field)
                .child(value_field)
                .child(send),
        );
    // 一屏一框：焦点框只属于输入台（这一屏按 × 会发生的那件事）。
    let console = playstation::focus_ring(palette, palette.shape.panel_radius, console_inner);

    let rows: Vec<AnyElement> = app
        .vault
        .tokens
        .iter()
        .map(|token| token_row(app, palette, token, cx))
        .collect::<Vec<_>>();

    let list_card = glass_panel(palette)
        .w_full()
        .flex()
        .flex_col()
        .overflow_hidden()
        .child(
            div()
                .px(px(16.))
                .py(px(12.))
                .flex()
                .items_center()
                .justify_between()
                .font_family(playstation::sans())
                .child(
                    div()
                        .flex()
                        .items_baseline()
                        .gap(px(8.))
                        .child(
                            div()
                                .font_family(playstation::display())
                                .text_size(theme::font(18.))
                                .font_weight(FontWeight::LIGHT)
                                .line_height(relative(1.2))
                                .text_color(ps.white)
                                .child("已保存的令牌"),
                        )
                        .child(
                            div()
                                .text_size(theme::font(11.))
                                .text_color(ps.mist)
                                .child(count.to_string()),
                        ),
                )
                .child(
                    div()
                        .text_size(theme::font(10.5))
                        .font_weight(FontWeight::MEDIUM)
                        .line_height(relative(1.3))
                        .text_color(ps.mist)
                        .child(playstation::wide_label("TOKENS")),
                ),
        )
        .when(app.vault.tokens.is_empty(), |this| {
            this.child(
                div()
                    .py(px(30.))
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(8.))
                    .font_family(playstation::sans())
                    .child(playstation::face_cluster(palette, 64.))
                    .child(
                        div()
                            .text_size(theme::font(14.))
                            .font_weight(FontWeight::NORMAL)
                            .text_color(ps.white)
                            .child("还没有保存任何令牌"),
                    )
                    .child(
                        div()
                            .text_size(theme::font(12.))
                            .text_color(ps.mist)
                            .child("在上方输入名称与 Token，点击右侧蓝色 × 圆键保存。"),
                    ),
            )
        })
        .children(rows);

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
                .pt(px(12.))
                .pb(px(14.))
                .child(
                    div()
                        .w_full()
                        .max_w(px(playstation::COLUMN))
                        .mx_auto()
                        .flex()
                        .flex_col()
                        .gap(px(12.))
                        .child(heading)
                        .child(hero)
                        .child(suggestions)
                        .child(console)
                        .child(list_card),
                ),
        )
        .into_any_element()
}

/// 无底色建议行：左侧几何符号 + 白字标题 + Mist 说明；可点击行悬停时标题转 PS Blue 亮字。
fn suggestion_row(
    palette: &Palette,
    symbol: FaceSymbol,
    title: &'static str,
    hint: &str,
    clickable: bool,
) -> Stateful<Div> {
    let Some(ps) = palette.playstation else {
        return div().id(title);
    };
    let hint: SharedString = hint.to_owned().into();
    let row = div()
        .id(SharedString::from(format!("ps-suggestion-{title}")))
        .w_full()
        .min_h(px(36.))
        .py(px(5.))
        .flex()
        .items_center()
        .gap(px(10.))
        .font_family(playstation::sans())
        .child(playstation::face_symbol(palette, symbol, 13.))
        .child(
            div()
                .flex_shrink_0()
                .text_size(theme::font(13.5))
                .font_weight(FontWeight::NORMAL)
                .line_height(relative(1.3))
                .text_color(ps.white)
                .child(title),
        )
        .child(
            div()
                .min_w(px(0.))
                .flex_1()
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .text_size(theme::font(12.5))
                .line_height(relative(1.35))
                .text_color(ps.mist)
                .child(hint),
        );
    if clickable {
        row.cursor_pointer()
            .hover(move |style| style.text_color(ps.glow))
            .child(
                Icon::new(IconName::ChevronRight)
                    .size(px(13.))
                    .text_color(ps.mist),
            )
    } else {
        row
    }
}

fn token_row(
    app: &ForkSyncApp,
    palette: &Palette,
    token: &gfs_vault::TokenEntry,
    cx: &mut Context<ForkSyncApp>,
) -> AnyElement {
    let Some(ps) = palette.playstation else {
        return div().into_any_element();
    };
    let active = app.vault.active_id.as_deref() == Some(token.id.as_str());
    let revealed = app.revealed_token.as_deref() == Some(token.id.as_str());
    let shown = if revealed {
        token.value.clone()
    } else {
        format::mask_token(&token.value)
    };
    let id = token.id.clone();
    let id_edit = token.id.clone();
    let id_delete = token.id.clone();
    let id_reveal = token.id.clone();

    div()
        .relative()
        .min_h(px(58.))
        .w_full()
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(12.))
        .px(px(16.))
        .py(px(8.))
        .border_t_1()
        .border_color(ps.glass_rim.opacity(0.55))
        .font_family(playstation::sans())
        .when(active, |this| this.bg(ps.row_selected))
        .when(active, |this| {
            // 当前令牌：左侧 3pt PS Blue 短针指位（与主机列表选中针同源）。
            this.child(
                div()
                    .absolute()
                    .left(px(0.))
                    .top(px(14.))
                    .bottom(px(14.))
                    .w(px(3.))
                    .rounded_full()
                    .bg(ps.ps_blue),
            )
        })
        .when(!active, |this| {
            this.hover(move |style| style.bg(ps.row_selected))
        })
        .child(playstation::repo_tile(palette, IconName::KeyRound, 40.))
        .child(
            div()
                .min_w(px(0.))
                .flex_1()
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(
                    div()
                        .min_w(px(0.))
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .text_size(theme::font(15.5))
                        .font_weight(FontWeight::NORMAL)
                        .line_height(relative(1.25))
                        .text_color(ps.white)
                        .child(token.name.clone()),
                )
                .child(
                    div()
                        .min_w(px(0.))
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .text_size(theme::font(11.5))
                        .line_height(relative(1.25))
                        .text_color(ps.mist)
                        .child(shown),
                ),
        )
        .when(active, |this| {
            this.child(
                div()
                    .h(px(24.))
                    .px(px(10.))
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .gap(px(5.))
                    .rounded_full()
                    .border_1()
                    .border_color(ps.ps_blue.opacity(0.55))
                    .bg(ps.ps_blue.opacity(0.18))
                    .text_size(theme::font(11.))
                    .font_weight(FontWeight::MEDIUM)
                    .line_height(relative(1.))
                    .text_color(ps.glow)
                    .child(playstation::face_symbol(palette, FaceSymbol::Triangle, 10.))
                    .child("当前"),
            )
        })
        .when(!active, |this| {
            this.child(
                widgets::button(
                    SharedString::from(format!("use-{id}")),
                    palette,
                    widgets::Tone::Secondary,
                )
                .h(px(30.))
                .child("使用")
                .on_click(cx.listener(move |this, _, _, cx| this.activate_token(&id, cx))),
            )
        })
        .child(row_action(
            palette,
            SharedString::from(format!("reveal-{id_reveal}")),
            if revealed {
                IconName::EyeOff
            } else {
                IconName::Eye
            },
            if revealed {
                "隐藏令牌"
            } else {
                "显示令牌"
            },
            cx.listener(move |this, _, _, cx| {
                this.toggle_revealed_token(&id_reveal, cx);
            }),
        ))
        .child(row_action(
            palette,
            SharedString::from(format!("edit-{id_edit}")),
            IconName::Pencil,
            "编辑",
            cx.listener(move |this, _, window, cx| {
                this.edit_token(&id_edit, window, cx);
            }),
        ))
        .child(row_action(
            palette,
            SharedString::from(format!("delete-{id_delete}")),
            IconName::Trash,
            "删除",
            cx.listener(move |this, _, _, cx| {
                this.open_delete_token(&id_delete, cx);
            }),
        ))
        .into_any_element()
}

fn row_action(
    palette: &Palette,
    id: SharedString,
    icon: IconName,
    tip: &'static str,
    handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let Some(ps) = palette.playstation else {
        return div().into_any_element();
    };
    div()
        .id(id)
        .size(px(30.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .cursor_pointer()
        .text_color(ps.mist)
        .hover(move |style| style.bg(ps.glass_strong).text_color(ps.white))
        .tooltip(widgets::text_tooltip(tip))
        .on_click(handler)
        .child(Icon::new(icon).size(px(15.)).text_color(ps.mist))
        .into_any_element()
}
