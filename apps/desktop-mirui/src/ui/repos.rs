//! 仓库页：页头、指标带与表格/详情布局。

use mirui::prelude::*;
use mirui::ui::widgets::{ParagraphStyle, TextOverflow};

use crate::app::MiruiApp;
use crate::icons;
use crate::icons::Glyph;
use crate::theme;
use crate::ui::table::table_with_details;
use crate::ui::widgets::{BUTTON, fs};

#[compose]
pub fn repos_page(app: model!(MiruiApp)) -> Entity {
    ui! {
        Column (
            frame: Dimension::FULL,
            min_height: 0,
            padding: 12,
            clip_children: true,
            enter: mirui::anim::Transition::tween(160, &mirui::anim::ease::OUT_CUBIC).slide_px(0, 6).fade()
        ) {
            Row (shrink: 0, align: AlignItems::FlexStart, gap: 12) {
                Column (grow: 1, min_width: 0, gap: 2) {
                    Text (
                        "REPOSITORIES",
                        font_size: ${ fs(app.font_scale(), 10.5) },
                        text_color: theme::INK3,
                        paragraph: ParagraphStyle::label_start()
                    )
                    Row (align: AlignItems::Center, gap: 8) {
                        Text (
                            "仓库",
                            font_size: ${ fs(app.font_scale(), 20.0) },
                            text_color: theme::INK,
                            paragraph: ParagraphStyle::label_start()
                        )
                        View (
                            height: 20,
                            padding: (7, 0),
                            border_radius: 999,
                            bg_color: theme::SURFACE2,
                            border: (theme::HAIRLINE, 1),
                            align: AlignItems::Center
                        ) {
                            Text (
                                text: ${ { app.rev(); format!("{}", app.repos_len()) } },
                                font_size: ${ fs(app.font_scale(), 11.0) },
                                text_color: theme::INK2,
                                paragraph: ParagraphStyle::label()
                            )
                        }
                    }
                    Text (
                        "批量同步 Fork 到上游默认分支",
                        font_size: ${ fs(app.font_scale(), 12.0) },
                        text_color: theme::INK3,
                        paragraph: ParagraphStyle::label_start()
                    )
                }
                page_actions(app)
            }
            metrics(app)
            table_with_details(app)
        }
    }
}

#[compose]
fn page_actions(app: model!(MiruiApp)) -> Entity {
    ui! {
        Row (align: AlignItems::Center, gap: 8, shrink: 0) {
            Button (
                style: BUTTON,
                border_radius: ${ app.control_radius() },
                normal_color: theme::CONTROL,
                pressed_color: theme::PRESS,
                text_color: ${ app.pick_color(app.rev(), if app.loading() { theme::INK3 } else { theme::INK }) },
                gap: 6,
                font_size: ${ fs(app.font_scale(), 13.0) }
            ) {
                Glyph (frame: 13, icon: icons::ICON_REFRESH_CW, text_color: ${ app.pick_color(app.rev(), if app.loading() { theme::INK3 } else { theme::INK2 }) })
                Text ("重新加载", paragraph: ParagraphStyle::label())
            } on Tap { if !app.loading() { app.load_repos(); } }
            Button (
                style: BUTTON,
                border_radius: ${ app.control_radius() },
                normal_color: theme::CONTROL,
                pressed_color: theme::PRESS,
                text_color: ${ app.pick_color(app.rev(), if app.loading() || app.checking() || app.syncing() || app.repos_len() == 0 { theme::INK3 } else { theme::INK }) },
                gap: 6,
                font_size: ${ fs(app.font_scale(), 13.0) }
            ) {
                Glyph (frame: 13, icon: icons::ICON_LIST_CHECK, text_color: ${ app.pick_color(app.rev(), if app.loading() || app.checking() || app.syncing() || app.repos_len() == 0 { theme::INK3 } else { theme::INK2 }) })
                Text ("检查状态", paragraph: ParagraphStyle::label())
            } on Tap {
                if !app.loading() && !app.checking() && !app.syncing() && app.repos_len() > 0 {
                    app.check_status();
                }
            }
            Button (
                style: BUTTON,
                border_radius: ${ app.control_radius() },
                normal_color: ${ app.pick_color(app.rev(), if app.checking() || app.syncing() || app.selected_count() == 0 { theme::CONTROL } else { theme::ACTION }) },
                pressed_color: theme::PRESS,
                text_color: ${ app.pick_color(app.rev(), if app.checking() || app.syncing() || app.selected_count() == 0 { theme::INK3 } else { theme::ON_ACTION }) },
                gap: 6,
                font_size: ${ fs(app.font_scale(), 13.0) }
            ) {
                Glyph (frame: 13, icon: icons::ICON_GIT_FORK, text_color: ${ app.pick_color(app.rev(), if app.checking() || app.syncing() || app.selected_count() == 0 { theme::INK3 } else { theme::ON_ACTION }) })
                Text (
                    text: ${ { app.rev(); format!("同步选中 ({})", app.selected_count()) } },
                    paragraph: ParagraphStyle::label()
                )
            } on Tap {
                if !app.checking() && !app.syncing() && app.selected_count() > 0 {
                    app.request_sync();
                }
            }
        }
    }
}

#[compose]
fn metrics(app: model!(MiruiApp)) -> Entity {
    ui! {
        Row (
            height: 78,
            shrink: 0,
            padding: 0,
            column_gap: ${ if app.glass() { Dimension::px(8) } else { Dimension::px(0) } },
            align: AlignItems::Stretch,
            bg_color: theme::SURFACE1,
            border: (theme::HAIRLINE, 1),
            border_radius: ${ app.panel_radius() }
        ) {
            metric_cell(app, "仓库总数", ${ { app.rev(); format!("{}", app.metrics().0) } }, "已加载到本地的仓库", theme::INK3, ${ app.glass() })
            metric_cell(app, "Fork 数", ${ { app.rev(); format!("{}", app.metrics().1) } }, "可检查与同步的 Fork", theme::INK2, ${ app.glass() })
            metric_cell(app, "落后上游", ${ { app.rev(); format!("{}", app.metrics().2) } }, "默认分支落后于上游", theme::WARN, ${ app.glass() })
            metric_cell(app, "已选 Fork", ${ { app.rev(); format!("{}", app.metrics().3) } }, "将参与批量同步", theme::ACCENT_INK, ${ app.glass() })
        }
    }
}

#[compose]
fn metric_cell(
    app: model!(MiruiApp),
    label: &'static str,
    value: prop!(String),
    hint: &'static str,
    value_color: ColorToken,
    glass: prop!(bool),
) -> Entity {
    ui! {
        Column (
            grow: 1,
            min_width: 0,
            padding: (14, 8),
            gap: 2,
            justify: JustifyContent::Center,
            bg_color: ${ app.pick_color(app.rev(), if glass.get() { theme::SURFACE2 } else { theme::SURFACE1 }) },
            border_radius: ${ app.control_radius() }
        ) {
            Text (
                label,
                font_size: 12,
                text_color: theme::INK3,
                paragraph: ParagraphStyle::label_start()
            )
            Text (
                text: ${ value },
                font_size: ${ fs(app.font_scale(), 20.0) },
                text_color: value_color,
                paragraph: ParagraphStyle::label_start()
            )
            Text (
                hint,
                overflow: TextOverflow::Ellipsis,
                font_size: 11,
                text_color: theme::INK3,
                paragraph: ParagraphStyle::label_start()
            )
        }
    }
}

// 确保 CLEAR 在仓库页的按钮共享样式中可用。
