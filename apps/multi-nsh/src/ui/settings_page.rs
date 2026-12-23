//! The settings page: appearance, font scale, concurrency and about, as
//! hairline-separated rows inside one widget, plus the choice picker modal.

use nsh_base::{button as base_button, dialog as base_dialog};
use nsh_core::prelude::*;

use gfs_settings::{SkinPref, ThemePref};

use crate::store::{SettingsPicker, Store};
use crate::theme::{self, GUTTER, Palette};
use crate::ui::icons::{IconName, icon};
use crate::ui::widgets::{
    PillVariant, body_text, eyebrow, hairline, page_header, pill_button, red_dot,
};

pub fn render(store: Store, palette: Palette) -> impl IntoElement {
    let inner_store = store.clone();
    let content = dynamic(move || {
        inner_store.revision.get();
        inner(inner_store.clone(), palette)
    });
    view()
        .size_full()
        .min_h(px(0.))
        .bg(palette.background)
        .child(
            scroll().flex_1().scrollbar(true).child(
                view()
                    .w_full()
                    .max_w(px(780.))
                    .self_center()
                    .flex()
                    .flex_col()
                    .gap(px(14.))
                    .px(px(GUTTER))
                    .pt_safe_area_plus(px(14.))
                    .pb(px(20.))
                    .child(content),
            ),
        )
}

fn inner(store: Store, p: Palette) -> impl IntoElement {
    let mobile = store.mobile;
    let (skin_pref, theme_pref, scale, concurrency) = {
        let state = store.state.borrow();
        (
            state.settings.value.skin.clone(),
            state.settings.value.theme,
            state.settings.value.font_scale,
            state.settings.value.concurrency,
        )
    };
    let skin_text = gfs_skin::find(skin_pref.as_str())
        .map(|skin| skin.name)
        .unwrap_or("默认");
    let theme_text = match theme_pref {
        ThemePref::System => "跟随系统",
        ThemePref::Light => "浅色",
        ThemePref::Dark => "深色",
    };
    let scale_text = if (scale - 1.1).abs() < 0.001 {
        "110%"
    } else if (scale - 1.25).abs() < 0.001 {
        "125%"
    } else {
        "100%"
    };
    let skin_store = store.clone();
    let theme_store = store.clone();
    let scale_store = store.clone();
    let concurrency_store = store.clone();
    let docs_store = store.clone();
    let rows = view()
        .flex()
        .flex_col()
        .child(setting_row(
            p,
            mobile,
            "setting-skin",
            IconName::Settings,
            "皮肤",
            "切换整套色彩、圆角与图形语言",
            skin_text,
            move || skin_store.open_settings_picker(SettingsPicker::Skin),
        ))
        .child(hairline(p))
        .child(setting_row(
            p,
            mobile,
            "setting-theme",
            IconName::Sun,
            "外观",
            "跟随系统或固定亮 / 暗主题",
            theme_text,
            move || theme_store.open_settings_picker(SettingsPicker::Theme),
        ))
        .child(hairline(p))
        .child(setting_row(
            p,
            mobile,
            "setting-scale",
            IconName::Columns,
            "字号缩放",
            "调整整个界面的字号与布局比例",
            scale_text,
            move || scale_store.open_settings_picker(SettingsPicker::Scale),
        ))
        .child(hairline(p))
        .child(setting_row(
            p,
            mobile,
            "setting-concurrency",
            IconName::Settings,
            "并发数",
            "检查与同步时同时请求的仓库数量",
            concurrency.to_string(),
            move || concurrency_store.open_settings_picker(SettingsPicker::Concurrency),
        ));
    let about = view()
        .flex()
        .flex_col()
        .child(
            view()
                .p(px(if mobile { 16. } else { 18. }))
                .flex()
                .items_center()
                .gap(px(12.))
                .child(
                    view()
                        .w(px(42.))
                        .h(px(42.))
                        .rounded_full()
                        .bg(p.paper)
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(icon(IconName::Fork, 19., p.on_paper)),
                )
                .child(
                    view()
                        .flex()
                        .flex_col()
                        .gap(px(2.))
                        .child(
                            text(format!("GitHub Fork 同步 {}", env!("CARGO_PKG_VERSION")))
                                .font_family(theme::DISPLAY)
                                .font_weight(FontWeight::NORMAL)
                                .text_size(p.font(16.))
                                .text_color(p.ink),
                        )
                        .child(body_text(
                            "Rust + Native Shell 0.10.1 · Nothing-inspired 设计语言",
                            11.5,
                            p.muted,
                            p,
                        )),
                ),
        )
        .child(hairline(p))
        .child(setting_row(
            p,
            mobile,
            "setting-docs",
            IconName::FileText,
            "GitHub API 文档",
            "Fork 同步接口的官方说明",
            "打开",
            move || {
                let _ = docs_store;
                std::mem::drop(open_url(
                    "https://docs.github.com/en/rest/repos/repos#sync-a-fork-branch-with-the-upstream-repository",
                ));
            },
        ));
    let plaque =
        view()
            .pt(px(16.))
            .pb(px(8.))
            .flex()
            .flex_col()
            .items_center()
            .gap(px(6.))
            .child(
                view().flex().items_center().gap(px(5.)).children(
                    (0..5).map(|_| view().w(px(4.)).h(px(4.)).rounded_full().bg(p.dot_off)),
                ),
            )
            .child(eyebrow("GITHUB FORK SYNC", p))
            .child(
                text(format!("VERSION {}", env!("CARGO_PKG_VERSION")))
                    .font_family(theme::MONO)
                    .text_size(p.font(9.5))
                    .letter_spacing(px(1.4))
                    .text_color(p.faint),
            );
    view()
        .flex()
        .flex_col()
        .gap(px(14.))
        .child(page_header(
            "SYSTEM",
            "设置",
            None,
            "外观、字号、并发与关于信息",
            p,
            mobile,
        ))
        .child(eyebrow("APPEARANCE & LAYOUT", p))
        .child(
            view()
                .rounded(px(p.shape.panel_radius))
                .bg(p.tile)
                .border(px(1.))
                .border_color(p.rule)
                .overflow_hidden()
                .child(rows),
        )
        .child(eyebrow("ABOUT", p))
        .child(
            view()
                .rounded(px(p.shape.panel_radius))
                .bg(p.tile)
                .border(px(1.))
                .border_color(p.rule)
                .overflow_hidden()
                .child(about),
        )
        .child(plaque)
}

#[allow(clippy::too_many_arguments)]
fn setting_row(
    p: Palette,
    mobile: bool,
    test_id: &'static str,
    icon_name: IconName,
    title: &'static str,
    summary: &'static str,
    value: impl IntoReactive<SharedString>,
    on_press: impl Fn() + 'static,
) -> impl IntoElement {
    base_button()
        .test_id(test_id)
        .on_press(on_press)
        .w_full()
        .h(px(if mobile { 78. } else { 68. }))
        .px(px(if mobile { 16. } else { 18. }))
        .flex()
        .items_center()
        .gap(px(12.))
        .hover(move |s| s.bg(p.hover))
        .active(move |s| s.opacity(0.72))
        .child(
            view()
                .w(px(34.))
                .h(px(34.))
                .flex_shrink_0()
                .rounded_full()
                .bg(p.tile2)
                .flex()
                .items_center()
                .justify_center()
                .child(icon(icon_name, 16., p.ink)),
        )
        .child(
            view()
                .flex_1()
                .min_w(px(0.))
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(
                    text(title)
                        .font_family(theme::SANS)
                        .text_size(p.font(14.))
                        .text_color(p.ink),
                )
                .child(
                    text(summary)
                        .font_family(theme::SANS)
                        .text_size(p.font(11.5))
                        .text_color(p.faint),
                ),
        )
        .child(
            text(value)
                .font_family(theme::MONO)
                .text_size(p.font(11.5))
                .text_color(p.muted)
                .whitespace_nowrap(),
        )
        .child(icon(IconName::ChevronRight, 15., p.faint))
}

/// Modal choice picker for appearance, scale and concurrency.
pub fn render_picker(store: Store, p: Palette, picker: Option<SettingsPicker>) -> impl IntoElement {
    let Some(picker) = picker else {
        return view().into_element();
    };
    let (title, summary, current) = {
        let state = store.state.borrow();
        match picker {
            SettingsPicker::Skin => (
                "皮肤",
                "选择整套色彩、圆角与图形语言，立即生效",
                state.settings.value.skin.as_str().to_owned(),
            ),
            SettingsPicker::Theme => (
                "外观",
                "选择主题模式，立即生效",
                match state.settings.value.theme {
                    ThemePref::System => "system".to_owned(),
                    ThemePref::Light => "light".to_owned(),
                    ThemePref::Dark => "dark".to_owned(),
                },
            ),
            SettingsPicker::Scale => (
                "字号缩放",
                "调整整个界面的字号与布局比例",
                if (state.settings.value.font_scale - 1.1).abs() < 0.001 {
                    "1.1".to_owned()
                } else if (state.settings.value.font_scale - 1.25).abs() < 0.001 {
                    "1.25".to_owned()
                } else {
                    "1".to_owned()
                },
            ),
            SettingsPicker::Concurrency => {
                let value = state.settings.value.concurrency.to_string();
                ("并发数", "检查与同步时同时请求的仓库数量", value)
            }
        }
    };
    let options: Vec<(String, String)> = match picker {
        SettingsPicker::Skin => gfs_skin::skins()
            .iter()
            .map(|skin| (skin.id.to_owned(), skin.name.to_owned()))
            .collect(),
        SettingsPicker::Theme => vec![
            ("system".into(), "跟随系统".into()),
            ("light".into(), "浅色".into()),
            ("dark".into(), "深色".into()),
        ],
        SettingsPicker::Scale => vec![
            ("1".into(), "100%".into()),
            ("1.1".into(), "110%".into()),
            ("1.25".into(), "125%".into()),
        ],
        SettingsPicker::Concurrency => {
            vec![
                ("2".into(), "2".into()),
                ("4".into(), "4".into()),
                ("8".into(), "8".into()),
            ]
        }
    };
    let close_store = store.clone();
    let cancel_store = store.clone();
    let list_store = store.clone();
    let list = dynamic(move || {
        let store = list_store.clone();
        let mut list = view().flex().flex_col().gap(px(6.)).w_full();
        for (index, (value, label)) in options.iter().enumerate() {
            let value = value.clone();
            let label = label.clone();
            let selected = current == value;
            let option_id = format!("picker-option-{value}");
            let pick_store = store.clone();
            let pick = move || {
                match picker {
                    SettingsPicker::Skin => pick_store.set_skin(SkinPref::new(value.clone())),
                    SettingsPicker::Theme => pick_store.set_theme(match value.as_str() {
                        "light" => ThemePref::Light,
                        "dark" => ThemePref::Dark,
                        _ => ThemePref::System,
                    }),
                    SettingsPicker::Scale => {
                        pick_store.set_font_scale(value.parse::<f32>().unwrap_or(1.0))
                    }
                    SettingsPicker::Concurrency => {
                        pick_store.set_concurrency(value.parse::<usize>().unwrap_or(4))
                    }
                }
                pick_store.close_settings_picker();
            };
            let option = base_button()
                .test_id(&option_id)
                .on_press(pick)
                .w_full()
                .h(px(50.))
                .px(px(16.))
                .flex()
                .items_center()
                .gap(px(12.))
                .rounded(px(p.shape.menu_radius))
                .bg(if selected {
                    p.components.choice_pill
                } else {
                    p.components.choice_track
                })
                .hover(move |s| s.opacity(0.88))
                .active(move |s| s.opacity(0.72))
                .child(
                    text(format!("( {} )", index + 1))
                        .font_family(theme::MONO)
                        .text_size(p.font(10.))
                        .letter_spacing(px(0.6))
                        .text_color(if selected {
                            p.components.choice_pill_text.opacity(0.72)
                        } else {
                            p.faint
                        }),
                )
                .child(
                    text(label)
                        .flex_1()
                        .font_family(theme::SANS)
                        .text_size(p.font(14.))
                        .text_color(if selected {
                            p.components.choice_pill_text
                        } else {
                            p.ink
                        }),
                )
                .child(if selected {
                    icon(IconName::Check, 16., p.components.choice_pill_text).into_element()
                } else {
                    view().into_element()
                });
            list = list.child(option);
        }
        list
    });
    let card = view()
        .relative()
        .w_full()
        .max_w(px(420.))
        .mx(px(16.))
        .p(px(22.))
        .rounded(px(p.shape.panel_radius))
        .bg(p.tile)
        .border(px(1.))
        .border_color(p.rule)
        .flex()
        .flex_col()
        .gap(px(12.))
        .when(p.header_is_labeled(), |this| {
            this.child(
                view()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(eyebrow("SETTINGS", p))
                    .child(red_dot(p, 5.)),
            )
        })
        .child(
            text(title)
                .font_family(if p.header_is_labeled() {
                    theme::DISPLAY
                } else {
                    theme::SANS
                })
                .font_weight(p.weight(p.typography.dialog_title_weight))
                .text_size(p.font(p.typography.dialog_title_size))
                .text_color(p.ink),
        )
        .child(body_text(summary, 12., p.muted, p))
        .child(list)
        .child(view().flex().justify_end().pt(px(4.)).child(pill_button(
            "完成",
            PillVariant::Secondary,
            false,
            false,
            false,
            p,
            move || cancel_store.close_settings_picker(),
        )));
    let backdrop_store = store.clone();
    base_dialog()
        .label(SharedString::from(title))
        .on_cancel(move || close_store.close_settings_picker())
        .child(
            overlay()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
                .child(
                    view()
                        .absolute()
                        .inset(px(0.))
                        .bg(p.scrim)
                        .on_press(move || backdrop_store.close_settings_picker()),
                )
                .child(card),
        )
        .into_element()
}
