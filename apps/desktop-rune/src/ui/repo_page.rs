//! 仓库页：页头、指标带、工具栏、表格与详情栏。

use std::time::Instant;

use rune::{El, col, el, row, text};

use gfs_model::StatusFilter;
use gfs_settings::Page;

use crate::{
    app::ForkSyncApp,
    icons,
    theme::{self, TextStyles},
    ui::{details, metrics, repo_table, widgets},
};

pub fn render(app: &ForkSyncApp, styles: &TextStyles) -> El {
    let p = styles.state.palette;
    let now = Instant::now();
    let viewport = app.window_size.get()[0];
    let nav = if app.state.nav_expanded {
        theme::NAV_WIDTH
    } else {
        theme::NAV_RAIL
    };
    // 动画中的宽度不能再次收口：收起时目标为 0，再 clamp 会让详情栏停在 300px。
    let pane = app.details_width(now);
    let table_width = (viewport - nav - 2. * theme::PAGE_PADDING - pane).max(0.);
    let compact_actions = table_width < 980. * (styles.state.font(13.) / 13.);

    let reload = widgets::icon_text_button(
        app,
        "reload-repos",
        "reload-repos",
        &icons::REFRESH_CW,
        "重新加载仓库",
        &p,
        styles,
        widgets::Tone::Plain,
        app.state.loading,
        !app.state.loading,
    )
    .on_press(|app: &mut ForkSyncApp| app.state.load_repos());

    let mut content = row()
        .grow(1.)
        .min_h(0.)
        .clip_soft(theme::CARD_RADIUS)
        .radius(theme::CARD_RADIUS)
        .border(1., p.stroke)
        .fill(p.layer)
        .child(table_card(app, styles, table_width, compact_actions));
    if pane > 0.5 {
        content = content.child(
            el().w(pane)
                .h_full()
                .min_w(0.)
                .clip_soft(0.)
                .child(details::render(app, styles)),
        );
    }

    col()
        .w_full()
        .h_full()
        .min_h(0.)
        .padding(theme::PAGE_PADDING)
        .child(widgets::page_header(
            &p,
            styles,
            "仓库",
            "批量同步 Fork 到上游默认分支",
            reload,
        ))
        .child(metrics::render(app, styles))
        .child(content)
}

fn table_card(app: &ForkSyncApp, styles: &TextStyles, table_width: f32, compact: bool) -> El {
    let p = styles.state.palette;
    let filter_style =
        widgets::SegmentStyle::for_width(table_width, app.state.settings.value.font_scale);
    let mut scope_segments = Vec::new();
    for (only_forks, label, glyph) in [
        (true, "Fork", &icons::GIT_FORK),
        (false, "全部", &icons::LIST),
    ] {
        scope_segments.push(
            widgets::Segment::new(
                if only_forks {
                    "scope-forks"
                } else {
                    "scope-all"
                },
                label,
                app.state.only_forks == only_forks,
            )
            .icon(glyph)
            .on(move |app: &mut ForkSyncApp| app.state.set_only_forks(only_forks)),
        );
    }
    let mut filter_segments = Vec::new();
    for (filter, label, glyph) in [
        (StatusFilter::All, "全部", &icons::LIST),
        (StatusFilter::Behind, "落后", &icons::ARROW_DOWN),
        (StatusFilter::Ahead, "领先", &icons::ARROW_UP),
        (StatusFilter::Latest, "最新", &icons::CHECK),
        (StatusFilter::Problem, "异常", &icons::CIRCLE_ALERT),
    ] {
        filter_segments.push(
            widgets::Segment::new(
                format!("chip-{}", filter.label()),
                label,
                app.state.filter == filter,
            )
            .icon(glyph)
            .count(app.state.counts.get(filter))
            .on(move |app: &mut ForkSyncApp| app.state.set_filter(filter)),
        );
    }

    let check_disabled =
        app.state.loading || app.state.checking || app.state.syncing || app.state.repos.is_empty();
    let sync_disabled =
        app.state.checking || app.state.syncing || app.state.sync_selected.is_empty();
    let sync_label = format!("同步选中 ({})", app.state.sync_selected.len());

    let mut actions = row().center_y().gap(8.);
    if compact {
        let check = widgets::icon_button(
            app,
            "check-status",
            "check-status",
            &icons::REFRESH_CW,
            &p,
            widgets::Tone::Plain,
            !check_disabled,
        )
        .help("检查状态");
        let check = if check_disabled {
            check
        } else {
            check.on_press(|app: &mut ForkSyncApp| app.state.check_status())
        };
        let sync = widgets::icon_button(
            app,
            "sync-selected",
            "sync-selected",
            &icons::GIT_FORK,
            &p,
            widgets::Tone::Plain,
            !sync_disabled,
        )
        .help(sync_label);
        let sync = if sync_disabled {
            sync
        } else {
            sync.on_press(|app: &mut ForkSyncApp| app.state.request_sync())
        };
        actions = actions.child(check).child(sync);
    } else {
        let check = widgets::icon_text_button(
            app,
            "check-status",
            "check-status",
            &icons::REFRESH_CW,
            "检查状态",
            &p,
            styles,
            widgets::Tone::Plain,
            app.state.checking,
            !check_disabled,
        );
        let check = if check_disabled {
            check
        } else {
            check.on_press(|app: &mut ForkSyncApp| app.state.check_status())
        };
        let sync = widgets::icon_text_button(
            app,
            "sync-selected",
            "sync-selected",
            &icons::GIT_FORK,
            sync_label,
            &p,
            styles,
            widgets::Tone::Accent,
            app.state.syncing,
            !sync_disabled,
        );
        let sync = if sync_disabled {
            sync
        } else {
            sync.on_press(|app: &mut ForkSyncApp| app.state.request_sync())
        };
        actions = actions.child(check).child(sync);
    }

    let toolbar = row()
        .h(48.)
        .w_full()
        .gap(12.)
        .px(12.)
        .center_y()
        .child(widgets::segmented(
            app,
            &p,
            styles,
            "repo-scope",
            filter_style,
            scope_segments,
        ))
        .child(el().w(1.).h(20.).fill(p.stroke))
        .child(widgets::segmented(
            app,
            &p,
            styles,
            "repo-filter",
            filter_style,
            filter_segments,
        ))
        .child(el().grow(1.))
        .child(actions)
        .child(
            widgets::icon_button_tinted(
                app,
                "toggle-details",
                "toggle-details",
                &icons::PANEL_RIGHT,
                &p,
                widgets::Tone::Plain,
                true,
                Some(if app.state.settings.value.details_shown {
                    p.accent
                } else {
                    p.ink
                }),
            )
            .help("显示或隐藏详情栏")
            .on_press(|app: &mut ForkSyncApp| app.toggle_details()),
        );

    let body = if app.state.vault.active().is_none() && !app.state.fixture {
        widgets::empty_state(
            &p,
            styles,
            &icons::KEY_ROUND,
            "还没有可用的 Token",
            "先添加一个 GitHub Personal Access Token，再加载仓库。",
            Some(
                widgets::button("go-tokens", &p, widgets::Tone::Accent, true)
                    .on_press(|app: &mut ForkSyncApp| app.set_page(Page::Tokens))
                    .child(
                        text("添加 Token")
                            .font(styles.label(13.))
                            .color(p.on_accent),
                    ),
            ),
        )
    } else if app.state.loading {
        widgets::loading_state(
            &p,
            styles,
            "正在加载仓库…",
            "正在从 api.github.com 读取仓库列表与默认分支最新提交。",
        )
    } else {
        repo_table::render(app, styles, table_width)
    };

    col()
        .grow(1.)
        .min_w(0.)
        .min_h(0.)
        .clip_soft(0.)
        .child(toolbar)
        .child(col().grow(1.).min_w(0.).min_h(0.).child(body))
}

/// 详情栏宽度上下限：与 GPUI 相同的固定列与最小名称列预留。
pub fn clamp_details(viewport: f32, nav_expanded: bool, width: f32) -> f32 {
    let nav = if nav_expanded {
        theme::NAV_WIDTH
    } else {
        theme::NAV_RAIL
    };
    let fixed_columns = 36. + 140. + 100.;
    let room = viewport - nav - 2. * theme::PAGE_PADDING - fixed_columns - 200.;
    width.clamp(300., 560.).min(room.max(280.))
}
