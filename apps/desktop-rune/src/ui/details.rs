//! 详情栏：26pt 内容卡片右侧的仓库信息、状态、错误详情、信息分组与悬浮玻璃操作条；
//! 左缘可拖动改宽。

use rune::{El, Phase, ScrollSpec, col, el, icon, row, text};

use gfs_model::{StatusKind, format};

use crate::{app::ForkSyncApp, icons, theme, theme::TextStyles, ui::widgets};

pub fn render(app: &ForkSyncApp, styles: &TextStyles) -> El {
    let p = styles.state.palette;
    let Some(repo) = app.state.detail_repo() else {
        return col()
            .w_full()
            .h_full()
            .border_sides([0., 0., 0., 1.], p.hair)
            .child(widgets::empty_state(
                &p,
                styles,
                &icons::INBOX,
                "选择仓库",
                "单击列表中的仓库查看详细信息、上游状态与操作。",
                None,
            ));
    };
    let status = app.state.status_of(repo.id);
    let kind = status.map_or(StatusKind::Unknown, |status| status.kind);
    let status_color = p.status(kind);
    let status_text = status
        .map(|status| status.text.to_string())
        .unwrap_or_else(|| "未检查".to_owned());
    let detail = status.and_then(|status| status.detail.as_ref().map(|d| d.to_string()));
    let id = repo.id;
    let busy_check = app.state.checking && kind == StatusKind::Checking;
    let busy_sync = app.state.syncing && app.state.sync_selected.contains(&id);
    let actions_disabled = app.state.checking || app.state.syncing;
    let html_url = repo.html_url.to_string();
    let upstream_url = repo
        .parent_full_name
        .as_ref()
        .map(|name| format!("https://github.com/{name}"));

    let header = col()
        .px(18.)
        .py(16.)
        .gap(10.)
        .border_sides([0., 0., 1., 0.], p.hair)
        .child(
            row()
                .center_y()
                .gap(10.)
                .child(widgets::icon_well(
                    &p,
                    if repo.fork {
                        &icons::GIT_FORK
                    } else {
                        &icons::BOOK
                    },
                    40.,
                    theme::TILE_RADIUS,
                    20.,
                    p.ink,
                ))
                .child(
                    text(repo.full_name.to_string())
                        .font(styles.semibold(16.))
                        .color(p.ink)
                        .help(repo.full_name.to_string())
                        .truncate()
                        .grow(1.),
                )
                .child(widgets::badge(
                    styles,
                    &p,
                    if repo.private { "Private" } else { "Public" },
                    widgets::BadgeTone::Neutral,
                )),
        )
        .child(
            text(if repo.description.is_empty() {
                "暂无描述".to_owned()
            } else {
                repo.description.to_string()
            })
            .font(styles.plain(13.))
            .color(p.muted)
            .wrap(),
        )
        .child(
            col()
                .gap(6.)
                .child(address_row(
                    styles,
                    "上游仓库",
                    upstream_url.clone().unwrap_or_else(|| "—".to_owned()),
                    upstream_url,
                    format!("details-upstream-url-{id}"),
                ))
                .child(address_row(
                    styles,
                    "本项目",
                    html_url.clone(),
                    Some(html_url.clone()),
                    format!("details-repo-url-{id}"),
                )),
        );

    let mut status_tile = row()
        .center_y()
        .gap(8.)
        .px(12.)
        .py(11.)
        .radius(theme::TILE_RADIUS)
        .continuous_corners()
        .fill(p.tile)
        .child(widgets::dot(status_color, 8.))
        .child(
            text(status_text)
                .font(styles.medium(13.))
                .color(p.ink)
                .truncate()
                .grow(1.),
        );
    if let Some(status) = status
        && status.kind == StatusKind::Checking
    {
        status_tile =
            status_tile.child(widgets::loading_spinner("details-checking", 12., p.accent));
    }

    let mut body = col()
        .grow(1.)
        .min_h(0.)
        .padding(16.)
        .gap(12.)
        .scroll(ScrollSpec::default())
        .child(status_tile);
    if let Some(detail) = detail {
        body = body.child(
            col()
                .radius(theme::TILE_RADIUS)
                .continuous_corners()
                .border(1., p.ember.alpha(0.30))
                .fill(p.ember_wash)
                .px(12.)
                .py(10.)
                .gap(4.)
                .child(text("错误详情").font(styles.medium(12.)).color(p.ember))
                .child(text(detail).font(styles.plain(12.)).color(p.ink).wrap()),
        );
    }

    let mut info = col()
        .radius(theme::TILE_RADIUS)
        .continuous_corners()
        .fill(p.tile)
        .child(widgets::info_row(
            &p,
            styles,
            "默认分支",
            text(repo.default_branch.to_string())
                .font(styles.medium(12.5))
                .color(p.ink),
        ))
        .child(el().mx(12.).h(1.).fill(p.hair))
        .child(widgets::info_row(
            &p,
            styles,
            "上游仓库",
            text(
                repo.parent_full_name
                    .as_ref()
                    .map(|name| name.to_string())
                    .unwrap_or_else(|| "—".to_owned()),
            )
            .font(styles.plain(12.5))
            .color(p.ink)
            .truncate(),
        ))
        .child(el().mx(12.).h(1.).fill(p.hair))
        .child(widgets::info_row(
            &p,
            styles,
            "语言",
            text(
                repo.language
                    .as_ref()
                    .map(|language| language.to_string())
                    .unwrap_or_else(|| "—".to_owned()),
            )
            .font(styles.plain(12.5))
            .color(p.ink),
        ))
        .child(el().mx(12.).h(1.).fill(p.hair))
        .child(widgets::info_row(
            &p,
            styles,
            "Stars",
            text(repo.stars.to_string())
                .font(styles.medium(12.5))
                .color(p.ink),
        ))
        .child(el().mx(12.).h(1.).fill(p.hair))
        .child(widgets::info_row(
            &p,
            styles,
            "最新提交",
            text(
                repo.latest_commit_at
                    .map_or_else(|| "—".to_owned(), format::absolute_time),
            )
            .font(styles.plain(12.5))
            .color(p.ink),
        ));
    if let Some(homepage) = &repo.homepage {
        let url = homepage.to_string();
        info = info.child(el().mx(12.).h(1.).fill(p.hair)).child(
            row()
                .key(format!("details-homepage-{id}"))
                .center_y()
                .gap(6.)
                .px(12.)
                .py(9.)
                .cursor(rune::Cursor::Pointer)
                .hover_fill(p.hover)
                .on_press(move |_app: &mut ForkSyncApp, tx: &mut rune::Tx| {
                    let _ = tx.open_url(&url);
                })
                .child(icon(&icons::SQUARE_ARROW_OUT_UP_RIGHT, 13.).color(p.accent))
                .child(
                    text(format::homepage_label(homepage).unwrap_or_else(|| homepage.to_string()))
                        .font(styles.medium(12.))
                        .color(p.accent)
                        .truncate()
                        .grow(1.),
                ),
        );
    }
    body = body.child(info);

    // 悬浮玻璃操作条：两枚玻璃圆钮（打开/检查）+ 主题蓝主操作胶囊（同步），
    // 窄详情栏（300px）下也不会溢出；与 GPUI 详情栏的 Primary 同步按钮同色。
    let open = widgets::icon_button(
        app,
        "details-open",
        "details-open",
        &icons::SQUARE_ARROW_OUT_UP_RIGHT,
        &p,
        widgets::Tone::Plain,
        true,
    )
    .help("在浏览器中打开仓库")
    .on_press(move |_app: &mut ForkSyncApp, tx: &mut rune::Tx| {
        let _ = tx.open_url(&html_url);
    });
    let check = if busy_check {
        widgets::button("details-check", &p, widgets::Tone::Plain, !actions_disabled)
            .w(36.)
            .h(36.)
            .px(0.)
            .gap(0.)
            .radius(18.)
            .justify_center()
            .help("检查此仓库的上游状态")
            .child(widgets::loading_spinner("details-check", 16., p.muted))
    } else {
        widgets::icon_button(
            app,
            "details-check",
            "details-check",
            &icons::REFRESH_CW,
            &p,
            widgets::Tone::Plain,
            !actions_disabled,
        )
        .help("检查此仓库的上游状态")
    };
    let check = if actions_disabled || busy_check {
        check
    } else {
        check.on_press(move |app: &mut ForkSyncApp| app.state.check_single(id))
    };
    let sync = widgets::icon_text_button(
        app,
        "details-sync",
        "details-sync",
        &icons::GIT_FORK,
        "同步",
        &p,
        styles,
        widgets::Tone::Accent,
        busy_sync,
        !actions_disabled,
    )
    .help("同步此 Fork 的默认分支");
    let sync = if actions_disabled {
        sync
    } else {
        sync.on_press(move |app: &mut ForkSyncApp| app.state.sync_single(id))
    };

    let action_bar = widgets::glass_bar(
        row()
            .gap(8.)
            .padding(6.)
            .center_y()
            .child(open)
            .child(check)
            .child(sync),
        &p,
        24.,
    );
    let footer = row().padding(12.).justify_center().child(action_bar);

    col()
        .w_full()
        .h_full()
        .border_sides([0., 0., 0., 1.], p.hair)
        .child(header)
        .child(body)
        .child(footer)
        .child(splitter(app, styles))
}

fn address_row(
    styles: &TextStyles,
    label: &'static str,
    value: String,
    url: Option<String>,
    key: String,
) -> El {
    let p = styles.state.palette;
    let mut value_el = text(value.clone())
        .font(styles.plain(12.))
        .truncate()
        .grow(1.)
        .min_w(0.);
    match url {
        Some(url) => {
            value_el = value_el
                .color(p.accent)
                .help(value)
                .cursor(rune::Cursor::Pointer)
                .on_press(move |_app: &mut ForkSyncApp, tx: &mut rune::Tx| {
                    let _ = tx.open_url(&url);
                });
        }
        None => value_el = value_el.color(p.muted),
    }
    row()
        .key(key)
        .center_y()
        .gap(8.)
        .child(text(label).font(styles.medium(12.)).color(p.muted).w(56.))
        .child(value_el)
}

fn splitter(app: &ForkSyncApp, styles: &TextStyles) -> El {
    let p = styles.state.palette;
    let dragging = app.state.details_drag.is_some();
    let grip =
        col()
            .w(2.)
            .h(32.)
            .radius(1.)
            .fill(if dragging { p.accent } else { p.stroke_strong });
    let grip = if dragging {
        grip
    } else {
        grip.group_opacity(0., 1.)
    };
    col()
        .key("details-splitter")
        .pin(Some(-1.), Some(0.), None, Some(0.))
        .w(8.)
        .cursor(rune::Cursor::ResizeColumn)
        .hover_group()
        .on_double_press(|app: &mut ForkSyncApp| app.state.reset_details_width())
        .on_drag(|app: &mut ForkSyncApp, drag, _tx| match drag.phase {
            Phase::Down => {
                app.details_anim = None;
                // 分隔条本身随详情栏移动，用窗口位移而不是局部坐标。
                app.state.begin_details_drag(drag.window_point()[0]);
            }
            Phase::Move => app.state.drag_details(drag.window_point()[0]),
            Phase::Up => app.state.end_details_drag(),
        })
        .child(
            col()
                .w_full()
                .h_full()
                .items_center()
                .justify_center()
                .child(grip),
        )
}
