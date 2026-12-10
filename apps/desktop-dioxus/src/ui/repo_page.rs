use std::time::{Duration, Instant};

use dioxus_native::prelude::*;
use gfs_model::StatusFilter;
use gfs_settings::Page;
use gfs_state::icon_name::Icon;

use crate::{
    app::AppModel,
    icons::IconView,
    text_measure,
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
    pub icon: Option<Icon>,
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
    let full = table_width >= crate::theme::SEGMENT_FULL_WIDTH * scale;
    let show_counts = full;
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
            icon: Some(Icon::GitFork),
            count: None,
        },
        SegItem {
            label: "全部".to_owned(),
            icon: Some(Icon::List),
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
            icon: Some(filter_icon(*filter)),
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
                            full,
                            onselect: move |index| model_scope.update(|app| app.set_only_forks(index == 0)),
                        }
                        div { style: "width:1px;height:20px;background:{stroke};flex:0 0 1px;" }
                        Segmented {
                            options: filter_options,
                            selected: filter_selected,
                            show_counts,
                            icon_only,
                            full,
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
                                IconView { icon: Icon::PanelRight, size: 16.0, color: if details_shown { accent.clone() } else { muted.clone() }, motion: true }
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
                DetailsPane {}
            }
        }
    }
}

/// 详情栏宽度动画：显示时 0→目标、隐藏时目标→0，均 200ms；拖动与减少动态
/// 时直接落位。独立成组件，只在动画期间订阅帧时钟，表格不随每帧重绘。
#[component]
fn DetailsPane() -> Element {
    let model = use_context::<AppModel>();
    let initial_pane = {
        let state = model.state.borrow();
        if state.settings.value.details_shown {
            state.clamp_details_width(state.settings.value.details_width)
        } else {
            0.0
        }
    };
    let pane_from = use_signal(|| initial_pane);
    let pane_to = use_signal(|| initial_pane);
    let pane_started = use_signal(|| Instant::now() - Duration::from_secs(1));
    let pane_model = model.clone();
    let _ = (model.revision)();
    use_effect(move || {
        let _ = (pane_model.revision)();
        let now = Instant::now();
        let target = {
            let state = pane_model.state.borrow();
            if state.settings.value.details_shown {
                state.clamp_details_width(state.settings.value.details_width)
            } else {
                0.0
            }
        };
        let mut to = pane_to;
        if (to)() != target {
            let elapsed = now
                .saturating_duration_since((pane_started)())
                .as_secs_f32()
                / 0.2;
            let current = if elapsed >= 1.0 {
                (to)()
            } else {
                let eased = crate::theme::ease_move(elapsed);
                (pane_from)() + ((to)() - (pane_from)()) * eased
            };
            let mut from = pane_from;
            from.set(current);
            to.set(target);
            let mut started = pane_started;
            started.set(now);
            let (dragging, reduce_motion) = {
                let state = pane_model.state.borrow();
                (state.details_drag.is_some(), pane_model.reduce_motion)
            };
            if !dragging && !reduce_motion {
                // 多留一帧，保证最后落到精确目标宽度。
                pane_model.start_animation(216);
            }
        }
    });
    let pane_elapsed = Instant::now()
        .saturating_duration_since((pane_started)())
        .as_secs_f32()
        / 0.2;
    let pane_dragging = model.state.borrow().details_drag.is_some();
    if !model.reduce_motion && !pane_dragging && pane_elapsed < 1.0 {
        let _ = (model.frame)();
    }
    let width = if model.reduce_motion || pane_dragging || pane_elapsed >= 1.0 {
        (pane_to)()
    } else {
        let eased = crate::theme::ease_move(pane_elapsed);
        (pane_from)() + ((pane_to)() - (pane_from)()) * eased
    };
    if width <= 0.5 {
        return rsx! {};
    }
    rsx! {
        Details { width }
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

/// 分段项单行宽度；与 GPUI 的 padding/图标/gap 规则一致。
fn measure(text: &str, size: f32) -> f32 {
    text_measure::text_width(text, size).unwrap_or_else(|| {
        text.chars()
            .map(|ch| if ch.is_ascii() { size * 0.56 } else { size })
            .sum()
    })
}

#[component]
pub fn Segmented(
    options: Vec<SegItem>,
    selected: usize,
    show_counts: bool,
    icon_only: bool,
    full: bool,
    onselect: EventHandler<usize>,
) -> Element {
    let model = use_context::<AppModel>();
    let _ = (model.revision)();
    let theme = model.theme();
    let palette = theme.palette;
    let font = theme.font(13.0);
    let font_size = 13.0;
    let ink = palette.ink.css();
    let muted = palette.muted.css();
    let stroke = palette.stroke.css();
    let layer = palette.layer.css();
    let checked = palette.control_checked.css();
    let faint = palette.faint.css();
    let shadow = if palette.dark {
        ""
    } else {
        "box-shadow:0 1px 2px rgba(0,0,0,0.08);"
    };
    let reduce_motion = model.reduce_motion;

    let mut widths = Vec::with_capacity(options.len());
    let mut lefts = Vec::with_capacity(options.len());
    let mut cursor = 1.0;
    for option in &options {
        let width = if icon_only {
            30.0
        } else {
            let label_width = measure(&option.label, font_size);
            let icon_width = if option.icon.is_some() { 20.0 } else { 0.0 };
            let count_width = if show_counts {
                option
                    .count
                    .map(|count| measure(&count.to_string(), font_size))
                    .unwrap_or(0.0)
            } else {
                0.0
            };
            let count_gap = if count_width > 0.0 { 6.0 } else { 0.0 };
            20.0 + icon_width + label_width + count_gap + count_width
        };
        lefts.push(cursor);
        widths.push(width);
        cursor += width + 2.0;
    }
    let track_width = if options.is_empty() {
        6.0
    } else {
        cursor + 3.0
    };
    let selected = selected.min(options.len().saturating_sub(1));
    let target_left = lefts.get(selected).copied().unwrap_or(1.0);
    let target_width = widths.get(selected).map(|width| width + 2.0).unwrap_or(0.0);

    // 胶囊几何沿用 GPUI：选中项左缘外扩 1px、宽 +2、高 30、轨道内 250ms ease_move。
    let mut from_left = use_signal(|| target_left);
    let mut from_width = use_signal(|| target_width);
    let mut to_left = use_signal(|| target_left);
    let mut to_width = use_signal(|| target_width);
    let mut pill_started = use_signal(|| None::<Instant>);
    let mut pill_selected = use_signal(|| selected);
    let mut hover_play = use_signal(|| (usize::MAX, 0u64));

    let now = Instant::now();
    if !options.is_empty() {
        if (pill_selected)() != selected {
            let elapsed = (pill_started)()
                .map(|started| now.saturating_duration_since(started).as_secs_f32() / 0.25)
                .unwrap_or(1.0)
                .min(1.0);
            let eased = if elapsed >= 1.0 {
                1.0
            } else {
                crate::theme::ease_move(elapsed)
            };
            let current_left = (from_left)() + ((to_left)() - (from_left)()) * eased;
            let current_width = (from_width)() + ((to_width)() - (from_width)()) * eased;
            from_left.set(current_left);
            from_width.set(current_width);
            to_left.set(target_left);
            to_width.set(target_width);
            pill_selected.set(selected);
            if reduce_motion {
                from_left.set(target_left);
                from_width.set(target_width);
                pill_started.set(None);
            } else {
                pill_started.set(Some(now));
                // 多留一帧，保证最后一帧能算出 t>=1 并精确落到目标几何。
                model.start_animation(266);
            }
        } else {
            if (to_left)() != target_left {
                to_left.set(target_left);
            }
            if (to_width)() != target_width {
                to_width.set(target_width);
            }
            if (pill_started)().is_none() && (from_left)() != target_left {
                from_left.set(target_left);
                from_width.set(target_width);
            }
        }
    }
    let elapsed = (pill_started)()
        .map(|started| now.saturating_duration_since(started).as_secs_f32() / 0.25)
        .unwrap_or(1.0)
        .min(1.0);
    if !reduce_motion && elapsed < 1.0 {
        // 只在胶囊位移的 250ms 内订阅帧时钟，静止后不再逐帧重绘。
        let _ = (model.frame)();
    }
    let (pill_left, pill_width) = if reduce_motion || elapsed >= 1.0 {
        (target_left, target_width)
    } else {
        let eased = crate::theme::ease_move(elapsed);
        (
            (from_left)() + ((to_left)() - (from_left)()) * eased,
            (from_width)() + ((to_width)() - (from_width)()) * eased,
        )
    };

    rsx! {
        div {
            style: "position:relative;display:flex;align-items:center;gap:2px;padding:2px;height:32px;border:1px solid {stroke};border-radius:6px;background:{layer};flex:0 0 auto;width:{track_width}px;",
            if !options.is_empty() {
                div {
                    style: "position:absolute;left:{pill_left}px;top:0;width:{pill_width}px;height:30px;border-radius:5px;border:1px solid {stroke};background:{checked};{shadow}z-index:0;",
                }
            }
            for (index, option) in options.iter().enumerate() {
                {
                    let option = option.clone();
                    let is_selected = index == selected;
                    let width = widths[index];
                    let color = if is_selected { ink.clone() } else { muted.clone() };
                    let tooltip = if full {
                        None
                    } else {
                        Some(format!(
                            "{}{}",
                            option.label,
                            option
                                .count
                                .map(|count| format!(" {count}"))
                                .unwrap_or_default()
                        ))
                    };
                    let hover_model = model.clone();
                    let leave_model = model.clone();
                    let hover_tick = if (hover_play)().0 == index {
                        Some((hover_play)().1)
                    } else {
                        None
                    };
                    rsx! {
                        button {
                            key: "{index}",
                            class: if is_selected { "g-seg-option selected" } else { "g-seg-option" },
                            style: "position:relative;z-index:1;width:{width}px;height:26px;padding:0;display:flex;align-items:center;justify-content:center;gap:6px;border-radius:4px;font-size:{font}px;flex:0 0 {width}px;white-space:nowrap;",
                            onmouseenter: move |_| {
                                let (_, tick) = hover_play();
                                hover_play.set((index, tick + 1));
                                if let Some(text) = &tooltip {
                                    hover_model.set_tooltip(text.clone());
                                }
                            },
                            onmouseleave: move |_| leave_model.clear_tooltip(),
                            onclick: move |_| onselect.call(index),
                            if let Some(icon) = option.icon {
                                IconView { icon, size: 14.0, color: color.clone(), motion: true, trigger: hover_tick }
                            }
                            if !icon_only {
                                span { style: "white-space:nowrap;", "{option.label}" }
                            }
                            if show_counts && !icon_only {
                                if let Some(count) = option.count {
                                    span { style: "font-size:{font}px;color:{faint};", "{count}" }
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
