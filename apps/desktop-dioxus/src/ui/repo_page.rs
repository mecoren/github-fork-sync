use dioxus_native::prelude::*;
use gfs_model::StatusFilter;
use gfs_settings::Page;
use gfs_state::icon_name::Icon;

use crate::{
    app::AppModel,
    icons::IconView,
    ui::{
        details::Details,
        metrics::MetricsBand,
        table::RepoTable,
        widgets::{Button, EmptyState, PageHeader, Spinner, Tone},
    },
};

const FILTERS: [StatusFilter; 5] = [
    StatusFilter::All,
    StatusFilter::Behind,
    StatusFilter::Ahead,
    StatusFilter::Latest,
    StatusFilter::Problem,
];

#[derive(Clone, PartialEq)]
pub struct SegItem {
    pub label: String,
    pub icon: Icon,
    pub count: Option<usize>,
}

#[component]
pub fn RepoPage() -> Element {
    let model = use_context::<AppModel>();
    let _ = (model.revision)();
    let theme = model.theme();
    let palette = theme.palette;
    let (
        has_token,
        loading,
        checking,
        syncing,
        reps,
        forks,
        behind,
        selected,
        only_forks,
        filter,
        details_shown,
        table_width,
        view_empty,
        fixture,
    ) = {
        let state = model.state.borrow();
        (
            state.active_token().is_some(),
            state.loading,
            state.checking,
            state.syncing,
            state.repos.len(),
            state.repos.iter().filter(|row| row.fork).count(),
            state.counts.behind,
            state.sync_selected.len(),
            state.only_forks,
            state.filter,
            state.settings.value.details_shown,
            state.table_width,
            state.view.is_empty(),
            state.fixture,
        )
    };
    let scale = theme.scale_ratio();
    let compact = table_width < 980.0 * scale;
    let show_counts = table_width >= crate::theme::SEGMENT_FULL_WIDTH * scale;
    let icon_only = table_width < crate::theme::SEGMENT_WITHOUT_COUNTS_WIDTH * scale;

    let muted = palette.muted.css();
    let faint = palette.faint.css();
    let accent = palette.accent.css();
    let stroke = palette.stroke.css();
    let layer = palette.layer.css();
    let ink = palette.ink.css();
    let surface = palette.surface.css();

    let model_reload = model.clone();
    let model_scope = model.clone();
    let model_filter = model.clone();
    let model_check = model.clone();
    let model_sync = model.clone();
    let model_details = model.clone();
    let model_add_token = model.clone();

    let scope_options = vec![
        SegItem {
            label: "Fork".to_owned(),
            icon: Icon::GitFork,
            count: None,
        },
        SegItem {
            label: "全部".to_owned(),
            icon: Icon::List,
            count: None,
        },
    ];
    let filter_counts = {
        let state = model.state.borrow();
        (
            state.counts.all,
            state.counts.behind,
            state.counts.ahead,
            state.counts.latest,
            state.counts.problem,
        )
    };
    let filter_options: Vec<SegItem> = FILTERS
        .iter()
        .zip([
            filter_counts.0,
            filter_counts.1,
            filter_counts.2,
            filter_counts.3,
            filter_counts.4,
        ])
        .map(|(filter, count)| SegItem {
            label: filter.label().to_owned(),
            icon: filter_icon(*filter),
            count: Some(count),
        })
        .collect();
    let scope_selected = usize::from(!only_forks);
    let filter_selected = FILTERS.iter().position(|item| *item == filter).unwrap_or(0);

    let check_disabled = loading || checking || syncing || reps == 0;
    let sync_disabled = checking || syncing || selected == 0;

    rsx! {
        div {
            style: "flex:1;min-width:0;min-height:0;display:flex;flex-direction:column;padding:12px;gap:0;",
            PageHeader {
                title: "仓库".to_owned(),
                subtitle: "批量同步 Fork 到上游默认分支".to_owned(),
                Button {
                    label: "重新加载仓库".to_owned(),
                    icon: Some(Icon::RefreshCw),
                    busy: loading,
                    tooltip: Some("从 GitHub 重新拉取仓库列表".to_owned()),
                    disabled: loading,
                    onclick: move |_| model_reload.update(|app| app.load_repos()),
                }
            }
            MetricsBand {}
            div {
                style: "flex:1;min-height:0;display:flex;border:1px solid {stroke};border-radius:8px;background:{layer};overflow:hidden;",
                div {
                    style: "flex:1;min-width:0;min-height:0;display:flex;flex-direction:column;",
                    div {
                        style: "height:48px;flex:0 0 48px;display:flex;align-items:center;gap:12px;min-width:0;padding:0 12px;",
                        Segmented {
                            options: scope_options,
                            selected: scope_selected,
                            show_counts: false,
                            icon_only,
                            onselect: move |index| model_scope.update(|app| app.set_only_forks(index == 0)),
                        }
                        div { style: "width:1px;height:20px;background:{stroke};flex:0 0 1px;" }
                        Segmented {
                            options: filter_options,
                            selected: filter_selected,
                            show_counts,
                            icon_only,
                            onselect: move |index| {
                                if let Some(filter) = FILTERS.get(index) {
                                    model_filter.update(|app| app.set_filter(*filter));
                                }
                            },
                        }
                        div { style: "flex:1;" }
                        div {
                            style: "display:flex;align-items:center;gap:8px;flex:0 0 auto;",
                            Button {
                                label: "检查状态".to_owned(),
                                icon: Some(Icon::RefreshCw),
                                busy: checking,
                                tooltip: Some("检查选中 Fork 的上游状态".to_owned()),
                                disabled: check_disabled,
                                icon_only: compact,
                                onclick: move |_| model_check.update(|app| app.check_status()),
                            }
                            Button {
                                label: format!("同步选中 ({selected})"),
                                icon: Some(Icon::GitFork),
                                tone: Tone::Accent,
                                tooltip: Some("把选中的 Fork 同步到上游".to_owned()),
                                busy: syncing,
                                disabled: sync_disabled,
                                icon_only: compact,
                                onclick: move |_| model_sync.update(|app| app.request_sync()),
                            }
                            button {
                                class: "g-icon-btn",
                                style: "width:32px;height:32px;display:flex;align-items:center;justify-content:center;border-radius:4px;flex:0 0 auto;",
                                title: "显示或隐藏详情栏",
                                onclick: move |_| model_details.update(|app| app.toggle_details()),
                                IconView { icon: Icon::PanelRight, size: 16.0, color: if details_shown { accent.clone() } else { muted.clone() } }
                            }
                        }
                    }
                    div {
                        style: "flex:1;min-width:0;min-height:0;display:flex;",
                        if !has_token && !fixture {
                            EmptyState {
                                icon: Icon::KeyRound,
                                title: "还没有可用的 Token".to_owned(),
                                hint: "先添加一个 GitHub Personal Access Token，再加载仓库。".to_owned(),
                                Button {
                                    label: "添加 Token".to_owned(),
                                    tone: Tone::Accent,
                                    onclick: move |_| model_add_token.update(|app| app.set_page(Page::Tokens)),
                                }
                            }
                        } else if loading {
                            LoadingState {}
                        } else {
                            RepoTable {}
                        }
                    }
                }
                if details_shown {
                    Details {}
                }
            }
        }
    }
}

#[component]
fn LoadingState() -> Element {
    let model = use_context::<AppModel>();
    let _ = (model.revision)();
    let theme = model.theme();
    let palette = theme.palette;
    let title = theme.font(13.5);
    let hint = theme.font(12.5);
    let ink = palette.ink.css();
    let muted = palette.muted.css();
    rsx! {
        div {
            style: "display:flex;flex:1;flex-direction:column;align-items:center;justify-content:center;gap:12px;padding:24px;text-align:center;",
            Spinner { size: 40.0, color: palette.accent.css() }
            div { style: "font-size:{title}px;color:{ink};", "正在加载仓库…" }
            div { style: "font-size:{hint}px;color:{muted};max-width:420px;line-height:1.5;", "正在从 api.github.com 读取仓库列表与默认分支最新提交。" }
        }
    }
}

#[component]
fn Segmented(
    options: Vec<SegItem>,
    selected: usize,
    show_counts: bool,
    icon_only: bool,
    onselect: EventHandler<usize>,
) -> Element {
    let model = use_context::<AppModel>();
    let _ = (model.revision)();
    let theme = model.theme();
    let palette = theme.palette;
    let font = theme.font(13.0);
    let count_font = theme.font(11.0);
    let ink = palette.ink.css();
    let muted = palette.muted.css();
    let stroke = palette.stroke.css();
    let layer = palette.layer.css();
    let checked = palette.control_checked.css();
    let accent = palette.accent.css();
    let shadow = if !palette.dark {
        "box-shadow:0 1px 2px rgba(0,0,0,0.08);"
    } else {
        ""
    };
    rsx! {
        div {
            style: "display:flex;align-items:center;gap:2px;padding:2px;height:32px;border:1px solid {stroke};border-radius:6px;background:{layer};flex:0 0 auto;",
            for (index, option) in options.iter().enumerate() {
                {
                    let option = option.clone();
                    let is_selected = index == selected;
                    let color = if is_selected { ink.clone() } else { muted.clone() };
                    let background = if is_selected { checked.clone() } else { "transparent".to_owned() };
                    let padding = if icon_only { "0 8px" } else { "0 10px" };
                    let count_color = if is_selected { accent.clone() } else { muted.clone() };
                    rsx! {
                        button {
                            key: "{index}",
                            class: "g-seg-option",
                            style: "height:26px;padding:{padding};display:flex;align-items:center;gap:6px;border-radius:4px;background:{background};color:{color};font-size:{font}px;{shadow}",
                            onclick: move |_| onselect.call(index),
                            IconView { icon: option.icon, size: 14.0, color: color.clone() }
                            if !icon_only {
                                span { style: "white-space:nowrap;", "{option.label}" }
                            }
                            if show_counts && !icon_only {
                                if let Some(count) = option.count {
                                    span { style: "font-size:{count_font}px;color:{count_color};", "{count}" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

fn filter_icon(filter: StatusFilter) -> Icon {
    match filter {
        StatusFilter::All => Icon::List,
        StatusFilter::Behind => Icon::ArrowDown,
        StatusFilter::Ahead => Icon::ArrowUp,
        StatusFilter::Latest => Icon::Check,
        StatusFilter::Problem => Icon::CircleAlert,
    }
}
