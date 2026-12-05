use std::time::Duration;

use egui::{Rect, Ui, Vec2};

use gfs_model::StatusFilter;

use crate::{
    app::ForkSyncEguiApp,
    icon_name::Icon,
    theme::{self, Palette},
    ui::{details, layout, metrics, paint, table, widgets, widgets::SegmentItem},
};

pub fn render(app: &mut ForkSyncEguiApp, ui: &mut Ui, rect: Rect, palette: &crate::theme::Palette) {
    let page = layout::inset(
        rect,
        theme::PAGE_PADDING,
        theme::PAGE_PADDING,
        theme::PAGE_PADDING,
        theme::PAGE_PADDING,
    );
    let header = Rect::from_min_size(page.min, Vec2::new(page.width(), 32.));
    let title_font = theme::display_font(app.scale() * 20.);
    let subtitle_font = theme::sans_font(app.scale() * 12.);
    let title = "仓库";
    let subtitle = "批量同步 Fork 到上游默认分支";
    let title_w = paint::measure_width(ui.painter(), title, title_font.clone(), 1.4);
    paint::text_left(
        ui.painter(),
        Rect::from_min_size(header.min, Vec2::new(title_w, header.height())),
        title,
        title_font,
        palette.ink,
        1.4,
    );
    paint::text_left(
        ui.painter(),
        Rect::from_min_size(
            egui::pos2(header.left() + title_w + 8., header.top()),
            Vec2::new(header.width() - title_w - 8., header.height()),
        ),
        subtitle,
        subtitle_font,
        palette.muted,
        1.4,
    );
    let button_w =
        widgets::button_width(ui, "重新加载仓库", app.scale() * 13., Some(Icon::RefreshCw));
    let action = Rect::from_min_size(
        egui::pos2(header.right() - button_w, header.top()),
        Vec2::new(button_w, 32.),
    );
    let response = widgets::button(
        ui,
        egui::Id::new("reload-repos"),
        action,
        palette,
        app.scale(),
        widgets::Tone::Plain,
        Some(Icon::RefreshCw),
        "重新加载仓库",
        app.state.loading,
        false,
        app.state.loading,
        &mut app.icons,
        &mut app.motion,
    );
    if response.clicked() {
        app.state.load_repos();
    }

    let metrics_rect = Rect::from_min_size(
        egui::pos2(page.left(), header.bottom() + 12.),
        Vec2::new(page.width(), theme::METRICS_HEIGHT),
    );
    metrics::render(app, ui, metrics_rect);

    let content = Rect::from_min_max(
        egui::pos2(page.left(), metrics_rect.bottom() + 12.),
        page.max,
    );
    paint::fill(ui.painter(), content, palette.layer, theme::CARD_RADIUS);
    paint::border(
        ui.painter(),
        content,
        palette.stroke,
        theme::CARD_RADIUS,
        1.,
    );

    // 详情栏宽度：开关时 200ms 过渡，拖动时立即跟手。
    if let Some(pos) = ui.ctx().input(|input| input.pointer.interact_pos())
        && app.state.details_drag.is_some()
    {
        app.state.drag_details(pos.x);
    }
    if app.state.details_drag.is_some() && !ui.ctx().input(|input| input.pointer.primary_down()) {
        app.state.end_details_drag();
    }
    let target = if app.state.settings.value.details_shown {
        app.state
            .clamp_details_width(app.state.settings.value.details_width)
    } else {
        0.
    };
    let duration = if app.state.details_drag.is_some() {
        Duration::ZERO
    } else {
        Duration::from_millis(200)
    };
    app.ui_state.details.set_target(target, duration);
    let pane_width = app.ui_state.details.advance();
    if app.ui_state.details.active() {
        ui.ctx().request_repaint();
    }
    let table_width = (content.width() - pane_width).max(0.);
    let table_rect = Rect::from_min_max(
        content.min,
        egui::pos2(content.left() + table_width, content.bottom()),
    );
    let details_rect = Rect::from_min_max(
        egui::pos2(content.left() + table_width, content.top()),
        content.max,
    );

    let toolbar_rect = Rect::from_min_size(
        table_rect.min,
        Vec2::new(table_rect.width(), theme::TOOLBAR_HEIGHT),
    );
    toolbar(app, ui, toolbar_rect, table_width, palette);
    let body_rect = Rect::from_min_max(
        egui::pos2(table_rect.left(), toolbar_rect.bottom()),
        table_rect.max,
    );
    let no_token = app.state.vault.active().is_none() && !app.state.fixture;
    if no_token {
        no_token_state(app, ui, body_rect, palette);
    } else if app.state.loading {
        loading_state(app, ui, body_rect, palette);
    } else {
        table::render(app, ui, body_rect, palette);
    }
    if pane_width > 0.5 {
        details::render(app, ui, details_rect, palette);
    }
}

fn toolbar(
    app: &mut ForkSyncEguiApp,
    ui: &mut Ui,
    rect: Rect,
    table_width: f32,
    palette: &Palette,
) {
    let scale = app.scale();
    let style = widgets::segment_style(table_width, scale);
    let compact_actions = table_width < 980. * scale;
    let scope_items = vec![
        SegmentItem::new("scope-forks", "Fork", app.state.only_forks).icon(Icon::GitFork),
        SegmentItem::new("scope-all", "全部", !app.state.only_forks).icon(Icon::List),
    ];
    let filters = [
        (StatusFilter::All, "全部", Icon::List),
        (StatusFilter::Behind, "落后", Icon::ArrowDown),
        (StatusFilter::Ahead, "领先", Icon::ArrowUp),
        (StatusFilter::Latest, "最新", Icon::Check),
        (StatusFilter::Problem, "异常", Icon::CircleAlert),
    ];
    let filter_items: Vec<SegmentItem> = filters
        .iter()
        .map(|(filter, label, icon)| {
            SegmentItem::new(
                format!("chip-{}", filter.label()),
                *label,
                app.state.filter == *filter,
            )
            .icon(*icon)
            .count(app.state.counts.get(*filter))
        })
        .collect();
    let scope_width = widgets::segmented_width(ui, &scope_items, style, scale);
    let filter_width = widgets::segmented_width(ui, &filter_items, style, scale);
    let mut x = rect.left() + 12.;
    let y = rect.center().y - 16.;
    let scope_rect = Rect::from_min_size(egui::pos2(x, y), Vec2::new(scope_width, 32.));
    if let Some(index) = widgets::segmented(
        ui,
        scope_rect,
        "repo-scope",
        palette,
        scale,
        style,
        &scope_items,
        &mut app.ui_state.segments,
        &mut app.icons,
        &mut app.motion,
    ) {
        app.state.set_only_forks(index == 0);
    }
    x += scope_width + 12.;
    paint::fill(
        ui.painter(),
        Rect::from_min_size(egui::pos2(x, rect.center().y - 10.), Vec2::new(1., 20.)),
        palette.stroke,
        0.,
    );
    x += 1. + 12.;
    let filter_rect = Rect::from_min_size(egui::pos2(x, y), Vec2::new(filter_width, 32.));
    if let Some(index) = widgets::segmented(
        ui,
        filter_rect,
        "repo-filter",
        palette,
        scale,
        style,
        &filter_items,
        &mut app.ui_state.segments,
        &mut app.icons,
        &mut app.motion,
    ) {
        app.state.set_filter(filters[index].0);
    }

    let details_w = 32.;
    let details_rect = Rect::from_min_size(
        egui::pos2(rect.right() - 12. - details_w, y),
        Vec2::new(details_w, 32.),
    );
    let details_response = widgets::button(
        ui,
        egui::Id::new("toggle-details"),
        details_rect,
        palette,
        scale,
        widgets::Tone::Plain,
        Some(Icon::PanelRight),
        "",
        false,
        app.state.settings.value.details_shown,
        false,
        &mut app.icons,
        &mut app.motion,
    );
    let details_clicked = details_response.clicked();
    details_response.on_hover_text("显示或隐藏详情栏");
    if details_clicked {
        app.state.toggle_details();
    }

    let sync_label = format!("同步选中 ({})", app.state.sync_selected.len());
    let sync_width = if compact_actions {
        32.
    } else {
        widgets::button_width(ui, &sync_label, scale * 13., Some(Icon::GitFork))
    };
    let sync_rect = Rect::from_min_size(
        egui::pos2(details_rect.left() - 8. - sync_width, y),
        Vec2::new(sync_width, 32.),
    );
    let sync_response = widgets::button(
        ui,
        egui::Id::new("sync-selected"),
        sync_rect,
        palette,
        scale,
        if compact_actions {
            widgets::Tone::Plain
        } else {
            widgets::Tone::Accent
        },
        Some(Icon::GitFork),
        if compact_actions { "" } else { &sync_label },
        app.state.syncing,
        false,
        app.state.checking || app.state.syncing || app.state.sync_selected.is_empty(),
        &mut app.icons,
        &mut app.motion,
    );
    // 紧凑模式使用 tool_button（Plain）样式；只有完整模式才用 accent 按钮，
    // 与 GPUI 的 list_actions 保持一致。
    let sync_clicked = sync_response.clicked();
    if compact_actions {
        sync_response.on_hover_text(&sync_label);
    }
    if sync_clicked {
        app.state.request_sync();
    }

    let check_label = "检查状态";
    let check_width = if compact_actions {
        32.
    } else {
        widgets::button_width(ui, check_label, scale * 13., Some(Icon::RefreshCw))
    };
    let check_rect = Rect::from_min_size(
        egui::pos2(sync_rect.left() - 8. - check_width, y),
        Vec2::new(check_width, 32.),
    );
    let check_response = widgets::button(
        ui,
        egui::Id::new("check-status"),
        check_rect,
        palette,
        scale,
        widgets::Tone::Plain,
        Some(Icon::RefreshCw),
        if compact_actions { "" } else { check_label },
        app.state.checking,
        false,
        app.state.loading || app.state.checking || app.state.syncing || app.state.repos.is_empty(),
        &mut app.icons,
        &mut app.motion,
    );
    let check_clicked = check_response.clicked();
    if compact_actions {
        check_response.on_hover_text(check_label);
    }
    if check_clicked {
        app.state.check_status();
    }
}

fn no_token_state(app: &mut ForkSyncEguiApp, ui: &mut Ui, rect: Rect, palette: &Palette) {
    let center = rect.center();
    let icon_rect = Rect::from_center_size(egui::pos2(center.x, center.y - 48.), Vec2::splat(40.));
    app.icons.draw(
        ui.ctx(),
        ui.painter(),
        Icon::KeyRound,
        icon_rect,
        palette.faint,
        app.motion.pose("no-token", Icon::KeyRound),
    );
    paint::text_center(
        ui.painter(),
        Rect::from_min_size(
            egui::pos2(rect.left(), icon_rect.bottom() + 10.),
            Vec2::new(rect.width(), 20.),
        ),
        "还没有可用的 Token",
        theme::sans_font(app.scale() * 13.5),
        palette.ink,
        1.4,
    );
    paint::text_center(
        ui.painter(),
        Rect::from_min_size(
            egui::pos2(
                rect.left() + rect.width() / 2. - 180.,
                icon_rect.bottom() + 36.,
            ),
            Vec2::new(360., 20.),
        ),
        "先添加一个 GitHub Personal Access Token，再加载仓库。",
        theme::sans_font(app.scale() * 12.5),
        palette.muted,
        1.4,
    );
    let width = widgets::button_width(ui, "添加 Token", app.scale() * 13., None);
    let button_rect = Rect::from_min_size(
        egui::pos2(center.x - width / 2., icon_rect.bottom() + 66.),
        Vec2::new(width, 32.),
    );
    let response = widgets::button(
        ui,
        egui::Id::new("go-tokens"),
        button_rect,
        palette,
        app.scale(),
        widgets::Tone::Accent,
        None,
        "添加 Token",
        false,
        false,
        false,
        &mut app.icons,
        &mut app.motion,
    );
    if response.clicked() {
        app.state.set_page(gfs_settings::Page::Tokens);
        app.ui_state.page_changed(gfs_settings::Page::Tokens);
    }
}

fn loading_state(app: &mut ForkSyncEguiApp, ui: &mut Ui, rect: Rect, palette: &Palette) {
    let center = rect.center();
    widgets::spinner(ui, egui::pos2(center.x, center.y - 38.), 40., palette.faint);
    paint::text_center(
        ui.painter(),
        Rect::from_min_size(
            egui::pos2(rect.left(), center.y - 8.),
            Vec2::new(rect.width(), 20.),
        ),
        "正在加载仓库…",
        theme::sans_font(app.scale() * 13.5),
        palette.ink,
        1.4,
    );
    paint::text_center(
        ui.painter(),
        Rect::from_min_size(
            egui::pos2(rect.left() + rect.width() / 2. - 180., center.y + 18.),
            Vec2::new(360., 20.),
        ),
        "正在从 api.github.com 读取仓库列表与默认分支最新提交。",
        theme::sans_font(app.scale() * 12.5),
        palette.muted,
        1.4,
    );
}
