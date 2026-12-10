//! 详情栏：仓库信息、状态、错误详情、信息行与操作按钮；左缘可拖动改宽。

use rune::{El, Phase, ScrollSpec, col, el, icon, row, text};

use gfs_model::{StatusKind, format};

use crate::{app::ForkSyncApp, icons, theme::TextStyles, ui::widgets};

pub fn render(app: &ForkSyncApp, styles: &TextStyles) -> El {
    let p = styles.state.palette;
    let Some(repo) = app.state.detail_repo() else {
        return col()
            .w_full()
            .h_full()
            .border_sides([0., 0., 0., 1.], p.stroke)
            .fill(p.layer)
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
        .px(16.)
        .py(12.)
        .gap(8.)
        .border_sides([0., 0., 1., 0.], p.stroke)
        .child(
            row()
                .center_y()
                .gap(8.)
                .child(
                    icon(
                        if repo.fork {
                            &icons::GIT_FORK
                        } else {
                            &icons::BOOK
                        },
                        20.,
                    )
                    .color(p.accent),
                )
                .child(
                    text(repo.full_name.to_string())
                        .font(styles.label(14.))
                        .color(p.ink)
                        .truncate()
                        .grow(1.),
                )
                .child(
                    el().px(7.)
                        .h(18.)
                        .center_y()
                        .radius(9.)
                        .fill(p.hover_strong)
                        .child(
                            text(if repo.private { "Private" } else { "Public" })
                                .font(styles.plain(10.5))
                                .color(p.muted),
                        ),
                ),
        )
        .child(
            text(if repo.description.is_empty() {
                "暂无描述".to_owned()
            } else {
                repo.description.to_string()
            })
            .font(styles.plain(12.))
            .color(p.muted)
            .wrap(),
        )
        .child(
            col()
                .gap(4.)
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

    let mut body = col()
        .grow(1.)
        .min_h(0.)
        .padding(16.)
        .gap(12.)
        .scroll(ScrollSpec::default())
        .child(
            row()
                .center_y()
                .gap(7.)
                .px(10.)
                .py(8.)
                .radius(6.)
                .child(widgets::dot(status_color, 7.))
                .child(text(status_text).font(styles.plain(12.5)).color(p.ink)),
        );
    if let Some(detail) = detail {
        body = body.child(
            col()
                .radius(6.)
                .border(1., p.danger.alpha(0.35))
                .fill(p.danger.alpha(0.08))
                .padding(10.)
                .child(text(detail).font(styles.plain(11.5)).color(p.ink).wrap()),
        );
    }
    body = body.child(
        col()
            .child(widgets::info_row(
                &p,
                styles,
                "默认分支",
                text(repo.default_branch.to_string())
                    .font(styles.plain(12.5))
                    .color(p.ink),
            ))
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
                .color(p.ink),
            ))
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
            .child(widgets::info_row(
                &p,
                styles,
                "Stars",
                text(repo.stars.to_string())
                    .font(styles.plain(12.5))
                    .color(p.ink),
            ))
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
            )),
    );
    if let Some(homepage) = &repo.homepage {
        let url = homepage.to_string();
        body = body.child(
            el().key(format!("details-homepage-{id}"))
                .cursor(rune::Cursor::Pointer)
                .on_press(move |_app: &mut ForkSyncApp, tx: &mut rune::Tx| {
                    let _ = tx.open_url(&url);
                })
                .child(
                    text(format::homepage_label(homepage).unwrap_or_else(|| homepage.to_string()))
                        .font(styles.plain(12.))
                        .color(p.accent),
                ),
        );
    }

    let open = widgets::icon_text_button(
        app,
        "details-open",
        "details-open",
        &icons::SQUARE_ARROW_OUT_UP_RIGHT,
        "打开",
        &p,
        styles,
        widgets::Tone::Plain,
        false,
        true,
    )
    .w_full()
    .help("在浏览器中打开仓库")
    .on_press(move |_app: &mut ForkSyncApp, tx: &mut rune::Tx| {
        let _ = tx.open_url(&html_url);
    });
    let check = widgets::icon_text_button(
        app,
        "details-check",
        "details-check",
        &icons::REFRESH_CW,
        "检查",
        &p,
        styles,
        widgets::Tone::Plain,
        busy_check,
        !actions_disabled,
    )
    .w_full()
    .help("检查此仓库的上游状态");
    let check = if actions_disabled {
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
    .w_full()
    .help("同步此 Fork 的默认分支");
    let sync = if actions_disabled {
        sync
    } else {
        sync.on_press(move |app: &mut ForkSyncApp| app.state.sync_single(id))
    };

    let footer = row()
        .padding(12.)
        .gap(8.)
        .center_y()
        .border_sides([1., 0., 0., 0.], p.stroke)
        .child(el().grow(1.).min_w(0.).child(open))
        .child(el().grow(1.).min_w(0.).child(check))
        .child(el().grow(1.).min_w(0.).child(sync));

    col()
        .w_full()
        .h_full()
        .border_sides([0., 0., 0., 1.], p.stroke)
        .fill(p.layer)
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
        .font(styles.plain(11.5))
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
        .child(text(label).font(styles.plain(11.5)).color(p.muted).w(56.))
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
