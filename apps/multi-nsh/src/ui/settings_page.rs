//! The settings page: appearance, font scale, concurrency and about,
//! built from miuix preference rows inside grouped cards.

use nsh_core::prelude::*;
use nsh_miuix::*;

use gfs_settings::ThemePref;

use crate::store::Store;
use crate::theme;

pub fn render(store: Store, _palette: crate::theme::Palette) -> impl IntoElement {
    let inner_store = store.clone();
    dynamic(move || {
        inner_store.revision.get();
        inner(inner_store.clone())
    })
}

fn inner(store: Store) -> impl IntoElement {
    let (theme_pref, scale, concurrency) = {
        let state = store.state.borrow();
        (
            state.settings.value.theme,
            state.settings.value.font_scale,
            state.settings.value.concurrency,
        )
    };
    let appearance = spinner_preference()
        .title("外观")
        .summary("跟随系统或固定亮/暗主题")
        .mode(SpinnerMode::Dialog)
        .center_in_content(!store.mobile)
        .dialog_button_text("确定")
        .items(theme_items())
        .value(SharedString::from(match theme_pref {
            ThemePref::System => "system",
            ThemePref::Light => "light",
            ThemePref::Dark => "dark",
        }))
        .on_change({
            let store = store.clone();
            move |value: &SharedString| {
                store.set_theme(match value.as_str() {
                    "light" => ThemePref::Light,
                    "dark" => ThemePref::Dark,
                    _ => ThemePref::System,
                })
            }
        });
    let scale_row = spinner_preference()
        .title("字号缩放")
        .summary("调整整个界面的字号与布局比例")
        .mode(SpinnerMode::Dialog)
        .center_in_content(!store.mobile)
        .dialog_button_text("确定")
        .items(scale_items())
        .value(SharedString::from(scale_value(scale)))
        .on_change({
            let store = store.clone();
            move |value: &SharedString| {
                store.set_font_scale(value.as_str().parse::<f32>().unwrap_or(1.0))
            }
        });
    let concurrency_row = spinner_preference()
        .title("并发数")
        .summary("检查与同步时同时请求的仓库数量")
        .mode(SpinnerMode::Dialog)
        .center_in_content(!store.mobile)
        .dialog_button_text("确定")
        .items(concurrency_items())
        .value(SharedString::from(concurrency.to_string()))
        .on_change({
            let store = store.clone();
            move |value: &SharedString| {
                store.set_concurrency(value.as_str().parse::<usize>().unwrap_or(4))
            }
        });
    let docs = arrow_preference()
        .title("GitHub API 文档")
        .summary("Fork 同步接口的官方说明")
        .on_press(move || {
            std::mem::drop(open_url(
                "https://docs.github.com/en/rest/repos/repos#sync-a-fork-branch-with-the-upstream-repository",
            ));
        });
    let about = view()
        .flex()
        .flex_col()
        .gap(px(4.))
        .p(px(16.))
        .child(
            miuix_text()
                .text_type(MiuixTextType::Body1)
                .weight(MiuixTextWeight::Medium)
                .child(format!("GitHub Fork 同步 {}", env!("CARGO_PKG_VERSION"))),
        )
        .child(
            miuix_text()
                .text_type(MiuixTextType::Body2)
                .tone(MiuixTextTone::Secondary)
                .child("Rust + Native Shell · miuix 原生多端应用"),
        );
    view()
        .size_full()
        .min_h(px(0.))
        .p(px(theme::PAGE_PADDING))
        .child(
            scroll_area().mode(ScrollbarMode::Always).child(
                view()
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .pb(px(12.))
                    .child(small_title().text("外观与布局"))
                    .child(
                        card()
                            .child(appearance)
                            .child(horizontal_divider())
                            .child(scale_row)
                            .child(horizontal_divider())
                            .child(concurrency_row),
                    )
                    .child(small_title().text("关于"))
                    .child(card().child(about).child(horizontal_divider()).child(docs)),
            ),
        )
}

fn theme_items() -> Vec<SpinnerItem> {
    vec![
        item("system", "跟随系统"),
        item("light", "浅色"),
        item("dark", "深色"),
    ]
}

fn scale_items() -> Vec<SpinnerItem> {
    vec![item("1", "100%"), item("1.1", "110%"), item("1.25", "125%")]
}

fn concurrency_items() -> Vec<SpinnerItem> {
    vec![item("2", "2"), item("4", "4"), item("8", "8")]
}

fn item(value: &'static str, title: &'static str) -> SpinnerItem {
    SpinnerItem {
        value: SharedString::from(value),
        title: SharedString::from(title),
        ..SpinnerItem::default()
    }
}

fn scale_value(scale: f32) -> &'static str {
    if (scale - 1.1).abs() < 0.001 {
        "1.1"
    } else if (scale - 1.25).abs() < 0.001 {
        "1.25"
    } else {
        "1"
    }
}
