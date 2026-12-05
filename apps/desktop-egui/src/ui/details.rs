use egui::{Id, Rect, Sense, Ui, Vec2};

use gfs_model::{RepoRow, RepoStatus, StatusKind};

use crate::{
    app::ForkSyncEguiApp,
    icon_name::Icon,
    theme::{self, Palette},
    ui::{paint, widgets},
};

pub fn render(app: &mut ForkSyncEguiApp, ui: &mut Ui, rect: Rect, palette: &Palette) {
    paint::fill(ui.painter(), rect, palette.layer, 0.);
    paint::line(
        ui.painter(),
        egui::pos2(rect.left(), rect.top()),
        egui::pos2(rect.left(), rect.bottom()),
        palette.stroke,
        1.,
    );
    let Some(row) = app.state.detail_repo().cloned() else {
        empty(app, ui, rect, palette);
        splitter(app, ui, rect, palette);
        return;
    };
    let status = app.state.status_of(row.id).cloned();
    let header_height = header(app, ui, rect, &row, palette);
    let footer_height = 56.;
    let footer_top = rect.bottom() - footer_height;
    let body_rect = Rect::from_min_max(
        egui::pos2(rect.left(), rect.top() + header_height),
        egui::pos2(rect.right(), footer_top),
    );
    body(app, ui, body_rect, &row, status.as_ref(), palette);
    footer(app, ui, rect, footer_top, &row, status.as_ref(), palette);
    splitter(app, ui, rect, palette);
}

fn header(
    app: &mut ForkSyncEguiApp,
    ui: &mut Ui,
    rect: Rect,
    row: &RepoRow,
    palette: &Palette,
) -> f32 {
    let scale = app.scale();
    let x = rect.left() + 16.;
    let width = rect.width() - 32.;
    let mut y = rect.top() + 12.;
    let title_font = theme::sans_font(scale * 14.);
    let pill_font = theme::sans_font(scale * 10.5);
    let pill_text = if row.private { "Private" } else { "Public" };
    let pill_width = paint::measure_width(ui.painter(), pill_text, pill_font.clone(), 1.4) + 14.;
    let icon_rect = Rect::from_min_size(egui::pos2(x, y), Vec2::splat(20.));
    app.icons.draw(
        ui.ctx(),
        ui.painter(),
        if row.fork { Icon::GitFork } else { Icon::Book },
        icon_rect,
        palette.accent,
        app.motion.pose(
            "details-icon",
            if row.fork { Icon::GitFork } else { Icon::Book },
        ),
    );
    paint::text_left(
        ui.painter(),
        Rect::from_min_max(
            egui::pos2(icon_rect.right() + 8., y),
            egui::pos2(rect.right() - 16. - pill_width - 8., y + 20.),
        ),
        &row.full_name,
        title_font,
        palette.ink,
        1.4,
    );
    let pill = Rect::from_min_size(
        egui::pos2(rect.right() - 16. - pill_width, y + 1.),
        Vec2::new(pill_width, 18.),
    );
    paint::fill(ui.painter(), pill, palette.hover_strong, 9.);
    paint::text_center(ui.painter(), pill, pill_text, pill_font, palette.muted, 1.4);
    y += 20. + 8.;

    let description = if row.description.is_empty() {
        "暂无描述"
    } else {
        row.description.as_ref()
    };
    let desc_font = theme::sans_font(scale * 12.);
    let desc_size = paint::measure_block(ui.painter(), description, desc_font.clone(), width, 1.4);
    paint::text_block(
        ui.painter(),
        Rect::from_min_size(egui::pos2(x, y), Vec2::new(width, desc_size.y)),
        description,
        desc_font,
        palette.muted,
        1.4,
    );
    y += desc_size.y + 8.;

    let upstream_url = row
        .parent_full_name
        .as_ref()
        .map(|name| format!("https://github.com/{name}"));
    let html_url = row.html_url.to_string();
    address_row(
        app,
        ui,
        Rect::from_min_size(egui::pos2(x, y), Vec2::new(width, 17.)),
        "上游仓库",
        upstream_url.as_deref().unwrap_or("—"),
        upstream_url.as_deref(),
        "details-upstream-url",
        palette,
    );
    y += 17. + 4.;
    address_row(
        app,
        ui,
        Rect::from_min_size(egui::pos2(x, y), Vec2::new(width, 17.)),
        "本项目",
        &html_url,
        Some(&html_url),
        "details-repo-url",
        palette,
    );
    y += 17. + 12.;
    paint::line(
        ui.painter(),
        egui::pos2(rect.left(), y),
        egui::pos2(rect.right(), y),
        palette.stroke,
        1.,
    );
    y - rect.top()
}

#[allow(clippy::too_many_arguments)]
fn address_row(
    app: &ForkSyncEguiApp,
    ui: &mut Ui,
    rect: Rect,
    label: &str,
    text: &str,
    url: Option<&str>,
    id: &str,
    palette: &Palette,
) {
    let font = theme::sans_font(app.scale() * 11.5);
    paint::text_left(
        ui.painter(),
        Rect::from_min_size(rect.min, Vec2::new(56., rect.height())),
        label,
        font.clone(),
        palette.muted,
        1.4,
    );
    let value_rect = Rect::from_min_max(egui::pos2(rect.left() + 56. + 8., rect.top()), rect.max);
    let Some(url) = url else {
        paint::text_left(ui.painter(), value_rect, text, font, palette.muted, 1.4);
        return;
    };
    let response = ui.interact(value_rect, Id::new(id), Sense::click());
    paint::text_left(
        ui.painter(),
        value_rect,
        text,
        font,
        if response.hovered() {
            palette.ink
        } else {
            palette.accent
        },
        1.4,
    );
    if response.clicked() {
        ui.ctx().open_url(egui::OpenUrl::new_tab(url.to_owned()));
    }
    response.on_hover_text(url);
}

fn body(
    app: &mut ForkSyncEguiApp,
    ui: &mut Ui,
    body: Rect,
    row: &RepoRow,
    status: Option<&RepoStatus>,
    palette: &Palette,
) {
    let scale = app.scale();
    let status_kind = status
        .map(|status| status.kind)
        .unwrap_or(StatusKind::Unknown);
    let status_text = status
        .map(|status| status.text.to_string())
        .unwrap_or_else(|| "未检查".into());
    let detail = status.and_then(|status| status.detail.clone());
    let inner_x = body.left() + 16.;
    let inner_width = body.width() - 32.;
    let font_status = theme::sans_font(scale * 12.5);
    let font_detail = theme::sans_font(scale * 11.5);
    let font_label = theme::sans_font(scale * 12.);
    let font_value = theme::sans_font(scale * 12.5);
    let status_height = 33.5;
    let detail_height = detail.as_ref().map_or(0., |detail| {
        paint::measure_block(
            ui.painter(),
            detail,
            font_detail.clone(),
            inner_width - 20.,
            1.4,
        )
        .y + 20.
    });
    let info_height = 5. * 27.5;
    let homepage_height = if row.homepage.is_some() {
        16.8 + 12.
    } else {
        0.
    };
    // GPUI 的详情正文使用 p(16) 内边距；顶部必须留出同样 16px，
    // 否则状态块与信息行会整体上移约 16px。
    let content_height = 16.
        + status_height
        + 12.
        + if detail_height > 0. {
            detail_height + 12.
        } else {
            0.
        }
        + info_height
        + homepage_height
        + 32.;
    let max = (content_height - body.height()).max(0.);
    let scroll_state = &mut app.ui_state.scroll_details;
    scroll_state.offset.y = scroll_state.offset.y.clamp(0., max);
    scroll_state.wheel(ui, body, Vec2::new(0., max));
    scroll_state.tick(std::time::Instant::now(), Vec2::new(0., max));
    if scroll_state.active() {
        ui.ctx().request_repaint();
    }
    let scroll = scroll_state.offset.y;
    let clip = Rect::from_min_max(
        egui::pos2(body.left(), body.top()),
        egui::pos2(body.right() - 10., body.bottom()),
    );
    let painter = ui.painter().with_clip_rect(clip);
    let mut y = body.top() + 16. - scroll;
    let status_rect = Rect::from_min_size(
        egui::pos2(inner_x, y),
        Vec2::new(inner_width - 10., status_height),
    );
    paint::dot(
        &painter,
        egui::pos2(status_rect.left() + 10. + 3.5, status_rect.center().y),
        7.,
        palette.status(status_kind),
    );
    paint::text_left(
        &painter,
        Rect::from_min_max(
            egui::pos2(status_rect.left() + 10. + 7. + 7., status_rect.top()),
            egui::pos2(status_rect.right() - 10., status_rect.bottom()),
        ),
        &status_text,
        font_status,
        palette.ink,
        1.4,
    );
    y += status_height + 12.;
    if let Some(detail) = detail {
        let box_rect = Rect::from_min_size(
            egui::pos2(inner_x, y),
            Vec2::new(inner_width - 10., detail_height),
        );
        paint::fill(&painter, box_rect, palette.danger.with_alpha(0.08), 6.);
        paint::border(&painter, box_rect, palette.danger.with_alpha(0.35), 6., 1.);
        paint::text_block(
            &painter,
            Rect::from_min_size(
                egui::pos2(box_rect.left() + 10., box_rect.top() + 10.),
                Vec2::new(box_rect.width() - 20., box_rect.height() - 20.),
            ),
            detail.as_ref(),
            font_detail,
            palette.ink,
            1.4,
        );
        y += detail_height + 12.;
    }
    let info = [
        ("默认分支", row.default_branch.to_string()),
        (
            "上游仓库",
            row.parent_full_name
                .as_ref()
                .map(|name| name.to_string())
                .unwrap_or_else(|| "—".into()),
        ),
        (
            "语言",
            row.language
                .as_ref()
                .map(|language| language.to_string())
                .unwrap_or_else(|| "—".into()),
        ),
        ("Stars", row.stars.to_string()),
        (
            "最新提交",
            row.latest_commit_at
                .map_or_else(|| "—".to_owned(), gfs_model::format::absolute_time),
        ),
    ];
    for (label, value) in info {
        let row_rect = Rect::from_min_size(
            egui::pos2(inner_x, y + 5.),
            Vec2::new(inner_width - 10., 17.5),
        );
        paint::text_left(
            &painter,
            Rect::from_min_size(row_rect.min, Vec2::new(76., row_rect.height())),
            label,
            font_label.clone(),
            palette.muted,
            1.4,
        );
        paint::text_left(
            &painter,
            Rect::from_min_max(
                egui::pos2(row_rect.left() + 76. + 12., row_rect.top()),
                row_rect.max,
            ),
            &value,
            font_value.clone(),
            palette.ink,
            1.4,
        );
        y += 27.5;
    }
    if let Some(homepage) = &row.homepage {
        y += 12.;
        let label =
            gfs_model::format::homepage_label(homepage).unwrap_or_else(|| homepage.to_string());
        let link_rect =
            Rect::from_min_size(egui::pos2(inner_x, y), Vec2::new(inner_width - 10., 16.8));
        let response = ui.interact(link_rect, Id::new("details-homepage"), Sense::click());
        paint::text_left(
            &painter,
            link_rect,
            &label,
            theme::sans_font(scale * 12.),
            if response.hovered() {
                palette.ink
            } else {
                palette.accent
            },
            1.4,
        );
        if response.clicked() {
            ui.ctx()
                .open_url(egui::OpenUrl::new_tab(homepage.to_string()));
        }
        y += 16.8;
    }
    let _ = y;
    let track = Rect::from_min_max(egui::pos2(body.right() - 10., body.top()), body.max);
    app.ui_state.scroll_details.vertical_bar(
        ui,
        track,
        body.height(),
        content_height.max(body.height()),
        palette,
        Id::new("details-scroll"),
    );
}

fn footer(
    app: &mut ForkSyncEguiApp,
    ui: &mut Ui,
    rect: Rect,
    top: f32,
    row: &RepoRow,
    status: Option<&RepoStatus>,
    palette: &Palette,
) {
    paint::line(
        ui.painter(),
        egui::pos2(rect.left(), top),
        egui::pos2(rect.right(), top),
        palette.stroke,
        1.,
    );
    let actions_disabled = app.state.checking || app.state.syncing;
    let busy_check =
        app.state.checking && status.is_some_and(|status| status.kind == StatusKind::Checking);
    let busy_sync = app.state.syncing && app.state.sync_selected.contains(&row.id);
    let padding = 12.;
    let gap = 8.;
    let width = (rect.width() - padding * 2. - gap * 2.) / 3.;
    let y = top + 12.;
    let html_url = row.html_url.to_string();
    let buttons: [(Icon, &str, widgets::Tone, bool, bool); 3] = [
        (
            Icon::SquareArrowOutUpRight,
            "打开",
            widgets::Tone::Plain,
            false,
            false,
        ),
        (
            Icon::RefreshCw,
            "检查",
            widgets::Tone::Plain,
            busy_check,
            actions_disabled,
        ),
        (
            Icon::GitFork,
            "同步",
            widgets::Tone::Accent,
            busy_sync,
            actions_disabled,
        ),
    ];
    let ids = ["details-open", "details-check", "details-sync"];
    for (index, (icon, label, tone, busy, disabled)) in buttons.into_iter().enumerate() {
        let button_rect = Rect::from_min_size(
            egui::pos2(rect.left() + padding + index as f32 * (width + gap), y),
            Vec2::new(width, 32.),
        );
        let response = widgets::button(
            ui,
            Id::new(ids[index]),
            button_rect,
            palette,
            app.scale(),
            tone,
            Some(icon),
            label,
            busy,
            false,
            disabled,
            &mut app.icons,
            &mut app.motion,
        );
        match index {
            0 => {
                if response.clicked() {
                    app.state
                        .effects
                        .push(crate::state::Effect::OpenUrl(html_url.clone()));
                }
                response.on_hover_text("在浏览器中打开仓库");
            }
            1 => {
                if response.clicked() {
                    app.state.check_single(row.id);
                }
                response.on_hover_text("检查此仓库的上游状态");
            }
            _ => {
                if response.clicked() {
                    app.state.sync_single(row.id);
                }
                response.on_hover_text("同步此 Fork 的默认分支");
            }
        }
    }
}

fn empty(app: &mut ForkSyncEguiApp, ui: &mut Ui, rect: Rect, palette: &Palette) {
    let center = rect.center();
    let icon_rect = Rect::from_center_size(egui::pos2(center.x, center.y - 28.), Vec2::splat(40.));
    app.icons.draw(
        ui.ctx(),
        ui.painter(),
        Icon::Inbox,
        icon_rect,
        palette.faint,
        app.motion.pose("details-empty", Icon::Inbox),
    );
    paint::text_center(
        ui.painter(),
        Rect::from_min_size(
            egui::pos2(rect.left(), icon_rect.bottom() + 10.),
            Vec2::new(rect.width(), 20.),
        ),
        "选择仓库",
        theme::sans_font(app.scale() * 13.5),
        palette.ink,
        1.4,
    );
    paint::text_center(
        ui.painter(),
        Rect::from_min_size(
            egui::pos2(
                rect.left() + rect.width() / 2. - 160.,
                icon_rect.bottom() + 36.,
            ),
            Vec2::new(320., 20.),
        ),
        "单击列表中的仓库查看详细信息、上游状态与操作。",
        theme::sans_font(app.scale() * 12.5),
        palette.muted,
        1.4,
    );
}

fn splitter(app: &mut ForkSyncEguiApp, ui: &mut Ui, rect: Rect, palette: &Palette) {
    let band = Rect::from_min_max(
        egui::pos2(rect.left() - 1., rect.top()),
        egui::pos2(rect.left() + 7., rect.bottom()),
    );
    let response = ui.interact(band, Id::new("details-splitter"), Sense::click_and_drag());
    let hovering = response.hovered() || app.state.details_drag.is_some();
    if hovering {
        ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
    }
    let dragging = app.state.details_drag.is_some();
    if hovering {
        paint::fill(
            ui.painter(),
            Rect::from_min_size(
                egui::pos2(band.left() + 3., rect.center().y - 16.),
                Vec2::new(2., 32.),
            ),
            if dragging {
                palette.accent
            } else {
                palette.stroke_strong
            },
            1.,
        );
    }
    if response.double_clicked() {
        app.state.reset_details_width();
        return;
    }
    if response.is_pointer_button_down_on()
        && app.state.details_drag.is_none()
        && let Some(pos) = response.interact_pointer_pos()
    {
        app.state.begin_details_drag(pos.x);
    }
}
