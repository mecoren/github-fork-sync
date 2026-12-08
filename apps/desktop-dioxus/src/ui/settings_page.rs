use dioxus_native::prelude::*;
use gfs_settings::ThemePref;
use gfs_state::icon_name::Icon;

use crate::{
    app::AppModel,
    icons::IconView,
    ui::{
        repo_page::{SegItem, Segmented},
        widgets::{Button, PageHeader},
    },
};

#[component]
pub fn SettingsPage() -> Element {
    let model = use_context::<AppModel>();
    let _ = (model.revision)();
    let theme = model.theme();
    let palette = theme.palette;
    let state = model.state.borrow();
    let theme_pref = state.settings.value.theme;
    let font_scale = state.settings.value.font_scale;
    let concurrency = state.settings.value.concurrency;
    drop(state);

    let ink = palette.ink.css();
    let muted = palette.muted.css();
    let faint = palette.faint.css();
    let accent = palette.accent.css();
    let stroke = palette.stroke.css();
    let layer = palette.layer.css();
    let font = theme.font(13.0);
    let hint = theme.font(12.0);
    let version = env!("CARGO_PKG_VERSION");

    let model_theme = model.clone();
    let model_font = model.clone();
    let model_concurrency = model.clone();

    rsx! {
        div {
            style: "flex:1;min-width:0;min-height:0;display:flex;flex-direction:column;padding:12px;",
            PageHeader { title: "设置".to_owned(), subtitle: "外观、字号、并发与关于信息".to_owned(), div {} }
            div {
                style: "flex:1;min-height:0;display:flex;flex-direction:column;gap:12px;margin-top:12px;overflow-y:auto;overflow-x:hidden;",
                SettingCard {
                    title: "外观".to_owned(),
                    hint: "跟随系统或固定亮/暗主题".to_owned(),
                    {
                        let prefs = [ThemePref::System, ThemePref::Light, ThemePref::Dark];
                        let options = vec![
                            SegItem { label: "跟随系统".to_owned(), icon: Some(Icon::Monitor), count: None },
                            SegItem { label: "亮".to_owned(), icon: Some(Icon::Sun), count: None },
                            SegItem { label: "暗".to_owned(), icon: Some(Icon::Moon), count: None },
                        ];
                        let selected = prefs.iter().position(|pref| *pref == theme_pref).unwrap_or(0);
                        let model = model_theme.clone();
                        rsx! {
                            Segmented {
                                options,
                                selected,
                                show_counts: false,
                                icon_only: false,
                                full: true,
                                onselect: move |index| model.update(|app| app.set_theme(prefs[index])),
                            }
                        }
                    }
                }
                SettingCard {
                    title: "字号缩放".to_owned(),
                    hint: "调整整个界面的字号与布局比例".to_owned(),
                    {
                        let values = [1.0f32, 1.1, 1.25];
                        let options: Vec<SegItem> = values
                            .iter()
                            .map(|value| SegItem {
                                label: format!("{}%", (value * 100.0).round() as i32),
                                icon: None,
                                count: None,
                            })
                            .collect();
                        let selected = values
                            .iter()
                            .position(|value| (font_scale - *value).abs() < 0.001)
                            .unwrap_or(0);
                        let model = model_font.clone();
                        rsx! {
                            Segmented {
                                options,
                                selected,
                                show_counts: false,
                                icon_only: false,
                                full: true,
                                onselect: move |index| model.update(|app| app.set_font_scale(values[index])),
                            }
                        }
                    }
                }
                SettingCard {
                    title: "并发数".to_owned(),
                    hint: "检查与同步时同时请求的仓库数量".to_owned(),
                    {
                        let values = [2usize, 4, 8];
                        let options: Vec<SegItem> = values
                            .iter()
                            .map(|value| SegItem {
                                label: value.to_string(),
                                icon: None,
                                count: None,
                            })
                            .collect();
                        let selected = values
                            .iter()
                            .position(|value| concurrency == *value)
                            .unwrap_or(0);
                        let model = model_concurrency.clone();
                        rsx! {
                            Segmented {
                                options,
                                selected,
                                show_counts: false,
                                icon_only: false,
                                full: true,
                                onselect: move |index| model.update(|app| app.set_concurrency(values[index])),
                            }
                        }
                    }
                }
                div {
                    style: "padding:12px 16px;border-radius:6px;border:1px solid {stroke};background:{layer};display:flex;align-items:center;gap:12px;",
                    IconView { icon: Icon::Info, size: 20.0, color: accent.clone() }
                    div { style: "flex:1;min-width:0;display:flex;flex-direction:column;gap:3px;",
                        div { style: "font-size:{font}px;color:{ink};", "GitHub Fork 同步 {version}" }
                        div { style: "font-size:{hint}px;color:{muted};", "Rust + Dioxus Native / Blitz · Windows 原生单文件应用" }
                    }
                    Button {
                        label: "GitHub API 文档".to_owned(),
                        icon: Some(Icon::SquareArrowOutUpRight),
                        onclick: move |_| {
                            let _ = webbrowser::open("https://docs.github.com/en/rest/repos/repos#sync-a-fork-branch-with-the-upstream-repository");
                        },
                    }
                }
            }
        }
    }
}

#[component]
fn SettingCard(title: String, hint: String, children: Element) -> Element {
    let model = use_context::<AppModel>();
    let _ = (model.revision)();
    let theme = model.theme();
    let palette = theme.palette;
    let ink = palette.ink.css();
    let muted = palette.muted.css();
    let stroke = palette.stroke.css();
    let layer = palette.layer.css();
    let font = theme.font(13.0);
    let hint_font = theme.font(12.0);
    rsx! {
        div {
            style: "padding:12px 16px;border-radius:6px;border:1px solid {stroke};background:{layer};display:flex;align-items:center;gap:16px;",
            div {
                style: "width:220px;flex:0 0 220px;display:flex;flex-direction:column;gap:4px;",
                div { style: "font-size:{font}px;color:{ink};", "{title}" }
                div { style: "font-size:{hint_font}px;color:{muted};", "{hint}" }
            }
            div { style: "flex:1;display:flex;justify-content:flex-end;", {children} }
        }
    }
}
