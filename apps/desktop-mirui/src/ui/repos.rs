//! 仓库页：页头、指标带与表格/详情布局。

use mirui::prelude::*;
use mirui::ui::widgets::{ParagraphStyle, TextOverflow};

use crate::app::MiruiApp;
use crate::icons;
use crate::icons::Glyph;
use crate::theme;
use crate::ui::graphics::DotNumber;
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
                            font_size: ${ app.page_title_px() },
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
                border_color: ${ app.pick_color(app.rev(), if app.glass() { theme::GLASS_RIM_BOTTOM } else { theme::CLEAR }) },
                border_width: 1,
                border_radius: ${ app.control_radius() },
                normal_color: ${ app.pick_color(app.rev(), if app.glass() { theme::SURFACE2 } else { theme::CONTROL }) },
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
                border_color: ${ app.pick_color(app.rev(), if app.glass() { theme::GLASS_RIM_BOTTOM } else { theme::CLEAR }) },
                border_width: 1,
                border_radius: ${ app.control_radius() },
                normal_color: ${ app.pick_color(app.rev(), if app.glass() { theme::SURFACE2 } else { theme::CONTROL }) },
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
            height: ${ fs(app.font_scale(), 78.0) },
            shrink: 0,
            padding: 0,
            column_gap: ${ if app.glass() || app.flat() { Dimension::px(8) } else { Dimension::px(0) } },
            align: AlignItems::Stretch,
            bg_color: ${ app.pick_color(app.rev(), if app.flat() { theme::CLEAR } else { theme::SURFACE1 }) },
            border_color: ${ app.pick_color(app.rev(), if app.flat() { theme::CLEAR } else { theme::HAIRLINE }) },
            border_width: 1,
            border_radius: ${ app.panel_radius() }
        ) {
            metric_cell(app, 0, "仓库总数", ${ { app.rev(); format!("{}", app.metrics().0) } }, ${ { app.rev(); app.metrics().0 as i32 } }, "已加载到本地的仓库", theme::INK, ${ app.glass() })
            metric_cell(app, 1, "Fork 数", ${ { app.rev(); format!("{}", app.metrics().1) } }, ${ { app.rev(); app.metrics().1 as i32 } }, "可检查与同步的 Fork", theme::INK, ${ app.glass() })
            metric_cell(app, 2, "落后上游", ${ { app.rev(); format!("{}", app.metrics().2) } }, ${ { app.rev(); app.metrics().2 as i32 } }, "默认分支落后于上游", theme::WARN, ${ app.glass() })
            metric_cell(app, 3, "已选 Fork", ${ { app.rev(); format!("{}", app.metrics().3) } }, ${ { app.rev(); app.metrics().3 as i32 } }, "将参与批量同步", theme::ACCENT_INK, ${ app.glass() })
        }
    }
}

#[compose]
#[allow(clippy::too_many_arguments)]
fn metric_cell(
    app: model!(MiruiApp),
    index: i32,
    label: &'static str,
    value: prop!(String),
    value_num: prop!(i32),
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
            bg_color: ${ app.pick_color(app.rev(), if app.dot_matrix() && index == 2 { theme::PAPER } else if glass.get() { theme::SURFACE2 } else { theme::SURFACE1 }) },
            border_radius: ${ app.metric_radius() }
        ) {
            Row (align: AlignItems::Center, gap: 6) {
                if ${ { app.rev(); !app.dot_matrix() } } {
                    View (
                        frame: 5,
                        border_radius: 999,
                        bg_color: ${ app.pick_color(app.rev(), if index == 1 { theme::INK2 } else if index == 2 { theme::WARN } else if index == 3 { theme::ACCENT_INK } else { theme::INK3 }) }
                    )
                }
                Text (
                    label,
                    grow: 1,
                    overflow: TextOverflow::Ellipsis,
                    font_size: ${ fs(app.font_scale(), 12.0) },
                    text_color: ${ app.pick_color(app.rev(), if app.dot_matrix() && index == 2 { theme::ON_PAPER } else if app.glass() { theme::INK2 } else { theme::INK3 }) },
                    paragraph: ParagraphStyle::label_start()
                )
                if ${ { app.rev(); app.dot_matrix() && index == 2 } } {
                    View (frame: 6, border_radius: 999, bg_color: theme::RED)
                }
            }
            if ${ app.dot_matrix() } {
                DotNumber (
                    width: Dimension::FULL,
                    height: 27,
                    value: ${ value_num.get() },
                    inverted: ${ app.dot_matrix() && index == 2 }
                )
            } else {
                Text (
                    text: ${ value },
                    font_size: ${ fs(app.font_scale(), if app.glass() { 22.0 } else { 20.0 }) },
                    text_color: ${ app.pick_color(app.rev(), if app.dot_matrix() && index == 2 { theme::ON_PAPER } else { value_color }) },
                    paragraph: ParagraphStyle::label_start()
                )
            }
            Text (
                hint,
                overflow: TextOverflow::Ellipsis,
                font_size: ${ fs(app.font_scale(), 11.0) },
                text_color: ${ app.pick_color(app.rev(), if app.dot_matrix() && index == 2 { theme::ON_PAPER } else { theme::INK3 }) },
                paragraph: ParagraphStyle::label_start()
            )
        }
    }
}
