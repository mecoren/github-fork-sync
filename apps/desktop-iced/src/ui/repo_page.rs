use iced::{Border, Element, Length, Padding, alignment};

use gfs_model::StatusFilter;
use gfs_settings::Page;

use crate::{
    app::{App, Message},
    icons::Icon,
    theme::{self, Palette},
    ui::{
        details,
        table::RepoTable,
        widgets::{self, SegmentOption, Segmented, Tone},
    },
};

pub fn render<'a>(app: &'a App, palette: Palette) -> Element<'a, Message> {
    let reload = widgets::with_tooltip(
        widgets::icon_text_button(
            "reload-repos",
            Icon::RefreshCw,
            "重新加载仓库",
            Tone::Plain,
            app.state.loading,
            app.state.loading,
            palette,
            app.hovered_control.as_deref() == Some("reload-repos"),
            Message::LoadRepos,
        ),
        "重新加载仓库",
        palette,
    );
    let header = widgets::page_header(palette, "仓库", "批量同步 Fork 到上游默认分支", reload);
    let pane_width = app.details_width();
    let table_area = iced::widget::container(table_card(app, palette))
        .width(Length::Fill)
        .height(Length::Fill);
    let content = if pane_width > 0.5 {
        iced::widget::container(
            iced::widget::row![
                table_area,
                rule(palette),
                iced::widget::container(details::render(app, palette, (pane_width - 1.).max(0.)))
                    .width(Length::Fixed((pane_width - 1.).max(0.)))
                    .height(Length::Fill),
            ]
            .height(Length::Fill)
            .width(Length::Fill),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .clip(true)
        .style(move |_| iced::widget::container::Style {
            background: Some(palette.layer.into()),
            border: Border {
                color: palette.stroke,
                width: 1.,
                radius: theme::CARD_RADIUS.into(),
            },
            ..Default::default()
        })
    } else {
        iced::widget::container(table_area)
            .width(Length::Fill)
            .height(Length::Fill)
            .clip(true)
            .style(move |_| iced::widget::container::Style {
                background: Some(palette.layer.into()),
                border: Border {
                    color: palette.stroke,
                    width: 1.,
                    radius: theme::CARD_RADIUS.into(),
                },
                ..Default::default()
            })
    };

    iced::widget::container(
        iced::widget::column![
            header,
            iced::widget::container(crate::ui::widgets::space(Length::Fill, Length::Fixed(12.)))
                .width(Length::Fill)
                .height(Length::Fixed(12.)),
            crate::ui::metrics::render(app, palette),
            iced::widget::container(crate::ui::widgets::space(Length::Fill, Length::Fixed(12.)))
                .width(Length::Fill)
                .height(Length::Fixed(12.)),
            content,
        ]
        .width(Length::Fill)
        .height(Length::Fill),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .padding(theme::PAGE_PADDING)
    .into()
}

fn rule<'a>(palette: Palette) -> Element<'a, Message> {
    iced::widget::container(crate::ui::widgets::space(Length::Fixed(1.), Length::Fill))
        .width(Length::Fixed(1.))
        .height(Length::Fill)
        .style(move |_| iced::widget::container::Style {
            background: Some(palette.stroke.into()),
            ..Default::default()
        })
        .into()
}

fn table_card<'a>(app: &'a App, palette: Palette) -> Element<'a, Message> {
    let style = widgets::segment_style(app.state.table_width);
    let compact_actions = app.state.table_width < 980. * (theme::font(13.) / 13.);
    let scope: Element<'a, Message> = Segmented::new(
        "repo-scope",
        style,
        vec![
            SegmentOption::new("Fork", app.state.only_forks, Message::SetOnlyForks(true))
                .icon(Icon::GitFork),
            SegmentOption::new("全部", !app.state.only_forks, Message::SetOnlyForks(false))
                .icon(Icon::List),
        ],
        palette,
        app.reduce_motion,
    )
    .into();
    let filter = Segmented::new(
        "repo-filter",
        style,
        vec![
            SegmentOption::new(
                "全部",
                app.state.filter == StatusFilter::All,
                Message::SetFilter(StatusFilter::All),
            )
            .icon(Icon::List)
            .count(app.state.counts.get(StatusFilter::All)),
            SegmentOption::new(
                "落后",
                app.state.filter == StatusFilter::Behind,
                Message::SetFilter(StatusFilter::Behind),
            )
            .icon(Icon::ArrowDown)
            .count(app.state.counts.get(StatusFilter::Behind)),
            SegmentOption::new(
                "领先",
                app.state.filter == StatusFilter::Ahead,
                Message::SetFilter(StatusFilter::Ahead),
            )
            .icon(Icon::ArrowUp)
            .count(app.state.counts.get(StatusFilter::Ahead)),
            SegmentOption::new(
                "最新",
                app.state.filter == StatusFilter::Latest,
                Message::SetFilter(StatusFilter::Latest),
            )
            .icon(Icon::Check)
            .count(app.state.counts.get(StatusFilter::Latest)),
            SegmentOption::new(
                "异常",
                app.state.filter == StatusFilter::Problem,
                Message::SetFilter(StatusFilter::Problem),
            )
            .icon(Icon::CircleAlert)
            .count(app.state.counts.get(StatusFilter::Problem)),
        ],
        palette,
        app.reduce_motion,
    );
    let filter: Element<'a, Message> = filter.into();
    let toolbar = iced::widget::row![
        scope,
        iced::widget::container(crate::ui::widgets::space(
            Length::Fixed(1.),
            Length::Fixed(20.)
        ))
        .width(Length::Fixed(1.))
        .height(Length::Fixed(20.))
        .style(move |_| iced::widget::container::Style {
            background: Some(palette.stroke.into()),
            ..Default::default()
        }),
        filter,
        iced::widget::space::horizontal(),
        list_actions(app, palette, compact_actions),
        widgets::with_tooltip(
            widgets::tool_button(
                "toggle-details",
                Icon::PanelRight,
                false,
                app.state.settings.value.details_shown,
                false,
                palette,
                app.hovered_control.as_deref() == Some("toggle-details"),
                Message::ToggleDetails,
            ),
            "显示或隐藏详情栏",
            palette,
        ),
    ]
    .spacing(12.)
    .height(Length::Fixed(48.))
    .padding(Padding {
        top: 0.,
        right: 12.,
        bottom: 0.,
        left: 12.,
    })
    .align_y(alignment::Vertical::Center);

    let body: Element<'a, Message> = if app.state.vault.active().is_none() && !app.state.fixture {
        widgets::empty_state(
            palette,
            Icon::KeyRound,
            "还没有可用的 Token",
            "先添加一个 GitHub Personal Access Token，再加载仓库。",
            Some(widgets::text_button(
                "go-tokens",
                "添加 Token",
                Tone::Accent,
                false,
                &palette,
                Message::SetPage(Page::Tokens),
            )),
        )
    } else if app.state.loading {
        widgets::loading_state(
            palette,
            "正在加载仓库…",
            "正在从 api.github.com 读取仓库列表与默认分支最新提交。",
            app.reduce_motion,
        )
    } else {
        let columns = crate::table_model::build_columns(
            &app.state.settings.value.repo_table,
            app.state.table_name_width(),
        );
        RepoTable {
            data: app.state.table.clone(),
            columns,
            sort: app.state.sort,
            detail_id: app.state.detail_id,
            sync_selected: &app.state.sync_selected,
            palette,
            epoch: std::sync::Arc::as_ptr(&app.state.table) as usize as u64,
            scroll_to: app
                .table_scroll_to
                .map(|index| (app.table_scroll_gen, index)),
            all_selected: app.all_visible_selected(),
            selected_visible: app.selected_visible_count(),
            shift: app.shift_down,
            on_event: Message::Table,
        }
        .into()
    };

    iced::widget::container(
        iced::widget::column![toolbar, iced::widget::container(body).height(Length::Fill)]
            .height(Length::Fill)
            .width(Length::Fill),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .clip(true)
    .into()
}

fn list_actions<'a>(app: &'a App, palette: Palette, compact: bool) -> Element<'a, Message> {
    let check_disabled =
        app.state.loading || app.state.checking || app.state.syncing || app.state.repos.is_empty();
    let sync_label = format!("同步选中 ({})", app.state.sync_selected.len());
    let check: Element<'a, Message> = if compact {
        widgets::with_tooltip(
            widgets::tool_button(
                "check-status",
                Icon::RefreshCw,
                app.state.checking,
                false,
                check_disabled,
                palette,
                app.hovered_control.as_deref() == Some("check-status"),
                Message::CheckStatus,
            ),
            "检查状态",
            palette,
        )
    } else {
        widgets::icon_text_button(
            "check-status",
            Icon::RefreshCw,
            "检查状态",
            Tone::Plain,
            app.state.checking,
            check_disabled,
            palette,
            app.hovered_control.as_deref() == Some("check-status"),
            Message::CheckStatus,
        )
    };
    let sync_disabled =
        app.state.checking || app.state.syncing || app.state.sync_selected.is_empty();
    let sync: Element<'a, Message> = if compact {
        widgets::with_tooltip(
            widgets::tool_button(
                "sync-selected",
                Icon::GitFork,
                app.state.syncing,
                false,
                sync_disabled,
                palette,
                app.hovered_control.as_deref() == Some("sync-selected"),
                Message::RequestSync,
            ),
            // 动态文本无法作为 'static 传入 tooltip，紧凑模式使用固定说明。
            "同步选中的 Fork",
            palette,
        )
    } else {
        widgets::icon_text_button(
            "sync-selected",
            Icon::GitFork,
            sync_label,
            Tone::Accent,
            app.state.syncing,
            sync_disabled,
            palette,
            app.hovered_control.as_deref() == Some("sync-selected"),
            Message::RequestSync,
        )
    };
    iced::widget::row![check, sync]
        .spacing(8.)
        .width(Length::Shrink)
        .align_y(alignment::Vertical::Center)
        .into()
}
