//! 应用外壳：标题栏、搜索框、侧边导航、状态栏与 Token 下拉菜单。

use gfs_settings::Page;
use mirui::prelude::*;
use mirui::ui::IgnoreHitTest;
use mirui::ui::widgets::{ParagraphStyle, Placeholder, TextEditing, TextOverflow};

use crate::app::{FocusTarget, MiruiApp, TITLEBAR_HEIGHT, token_hover_event};
use crate::icons;
use crate::icons::Glyph;
use crate::theme;
use crate::ui::graphics::AirBackdrop;
use crate::ui::overlays::{dialog_overlay, link_menu_overlay, menu_overlay, toast_overlay};
use crate::ui::repos::repos_page;
use crate::ui::settings::settings_page;
use crate::ui::tokens::tokens_page;
use crate::ui::widgets::{CLEAR, ICON_BUTTON, NAV_RAIL, NAV_WIDTH, fs, glyph, kbd_box, pad};

#[compose]
pub fn app_view(app: model!(MiruiApp)) -> Entity {
    ui! {
        Stack (frame: Dimension::FULL) {
            if ${ app.glass() } {
                View (
                    position: Position::Absolute,
                    left: 0,
                    top: 0,
                    frame: Dimension::FULL
                ) [IgnoreHitTest] {
                    AirBackdrop (frame: Dimension::FULL)
                }
            }
            app_root(app)
            overlays(app)
        }
    }
}

#[compose]
pub fn app_root(app: model!(MiruiApp)) -> Entity {
    ui! {
        Column (
            id: "app-root",
            frame: Dimension::FULL,
            bg_color: ${ app.pick_color(app.rev(), if app.glass() { theme::CLEAR } else { theme::CANVAS }) },
            text_color: theme::INK,
            font_size: ${ fs(app.font_scale(), 13.0) },
            clip_children: true
        ) {
            titlebar(app)
            Row (grow: 1, min_height: 0) {
                nav(app)
                Column (grow: 1, min_width: 0, min_height: 0) {
                    Stack (grow: 1, min_height: 0, clip_children: true) {
                        match ${ app.page() } {
                            Page::Repos => {
                                repos_page(app)
                            }
                            Page::Tokens => {
                                tokens_page(app)
                            }
                            Page::Settings => {
                                settings_page(app)
                            }
                        }
                    }
                    statusbar(app)
                }
            }
        } on SizeChanged {
            app.on_root_resized(event.new.width.to_f32(), event.new.height.to_f32());
        }
    }
}

#[compose]
pub fn overlays(app: model!(MiruiApp)) -> Entity {
    ui! {
        Stack (frame: Dimension::FULL) {
            if ${ { app.rev(); app.dialog().is_some() } } {
                dialog_overlay(app)
            }
            if ${ { app.rev(); app.menu().is_some() } } {
                menu_overlay(app)
            }
            if ${ { app.rev(); app.link_menu().is_some() } } {
                link_menu_overlay(app)
            }
            if ${ { app.rev(); app.token_menu_open() } } {
                token_menu_overlay(app)
            }
            if ${ { app.rev(); app.toast().is_some() } } {
                toast_overlay(app)
            }
        }
    }
}

#[compose]
fn titlebar(app: model!(MiruiApp)) -> Entity {
    ui! {
        Row (
            height: TITLEBAR_HEIGHT,
            shrink: 0,
            align: AlignItems::Center,
            padding: (14, 0),
            gap: 10
        ) {
            Row (align: AlignItems::Center, gap: 9, shrink: 0) {
                View (
                    frame: 26,
                    border_radius: ${ app.icon_radius() },
                    border_color: ${ app.pick_color(app.rev(), if app.glass() { theme::GLASS_RIM_TOP } else { theme::HAIRLINE }) },
                    border_width: 1,
                    bg_color: ${ app.pick_color(app.rev(), if app.glass() { theme::GLASS } else { theme::SURFACE2 }) },
                    align: AlignItems::Center,
                    justify: JustifyContent::Center
                ) {
                    glyph(icons::ICON_GIT_FORK, theme::INK, 14)
                }
                Text (
                    "GitHub Fork 同步",
                    font_size: ${ fs(app.font_scale(), 13.5) },
                    text_color: theme::INK,
                    paragraph: ParagraphStyle::label_start()
                )
                if ${ app.glass() } {
                    View (frame: 3, border_radius: 2, bg_color: theme::INK3)
                    Text (
                        text: ${ { app.rev(); app.active_token_name() } },
                        max_width: 170,
                        overflow: TextOverflow::Ellipsis,
                        font_size: ${ fs(app.font_scale(), 12.0) },
                        text_color: theme::INK2,
                        paragraph: ParagraphStyle::label_start()
                    )
                }
            }
            if ${ app.page() == Page::Repos } {
                Row (grow: 1, min_width: 0, justify: JustifyContent::Center, align: AlignItems::Center) {
                    search_box(app)
                }
            } else {
                Spacer ()
            }
            Button (
                style: ICON_BUTTON,
                height: 30,
                width: 30,
                normal_color: ${ app.pick_color(app.rev(), if app.glass() { theme::GLASS } else { theme::CLEAR }) },
                pressed_color: theme::PRESS,
                text_color: theme::INK2,
                border_color: ${ app.pick_color(app.rev(), if app.glass() { theme::GLASS_RIM_BOTTOM } else { theme::CLEAR }) },
                border_width: 1,
                border_radius: ${ app.control_radius() }
            ) {
                glyph(icons::ICON_CONTRAST, theme::INK2, 16)
            } on Tap { app.toggle_theme(); }
        }
    }
}

#[compose]
fn search_box(app: model!(MiruiApp)) -> Entity {
    ui! {
        Stack (
            width: ${ Dimension::px((app.viewport_width() as f32 * 0.3).clamp(180., 480.) as i32) },
            height: 32
        ) {
            TextInput (
                id: "toolbar-search",
                width: Dimension::FULL,
                height: 32,
                bg_color: ${ app.pick_color(app.rev(), if app.glass() { theme::GLASS } else { theme::INPUT_BG }) },
                border_color: ${ app.pick_color(app.rev(), if app.glass() { theme::GLASS_RIM_TOP } else { theme::INPUT_BORDER }) },
                border_width: 1,
                focus_border_color: theme::INPUT_FOCUS_BORDER,
                border_radius: ${ app.control_radius() },
                font_size: ${ fs(app.font_scale(), 13.0) },
                text_color: theme::INK,
                placeholder_color: theme::INK3,
                cursor_color: theme::INK,
                padding: pad(32, 66, 0, 0)
            ) [
                TextEditing::new(app.search()),
                Placeholder::new("搜索仓库…"),
            ] on TextEditing::Changed { app.sync_query_from_search(); }
              on FocusChanged { app.set_focus(FocusTarget::Search, event.focused); }
            Row (
                position: Position::Absolute,
                left: 11,
                top: 0,
                height: 32,
                align: AlignItems::Center
            ) [IgnoreHitTest] {
                glyph(icons::ICON_SEARCH, theme::INK3, 15)
            }
            if ${ { app.rev(); !app.query().is_empty() } } {
                Button (
                    position: Position::Absolute,
                    left: ${ Dimension::px((app.viewport_width() as f32 * 0.3).clamp(180., 480.) as i32 - 28) },
                    top: 5,
                    frame: 22,
                    padding: 0,
                    normal_color: CLEAR,
                    pressed_color: theme::PRESS,
                    border_radius: ${ app.control_radius() },
                    text_color: theme::INK3
                ) {
                    glyph(icons::ICON_X, theme::INK3, 13)
                } on Tap { app.clear_search(); }
            }
            if ${ { app.rev(); app.query().is_empty() && (app.focus_mask() & 1) == 0 } } {
                Row (
                    position: Position::Absolute,
                    left: ${ Dimension::px((app.viewport_width() as f32 * 0.3).clamp(180., 480.) as i32 - 51) },
                    top: 0,
                    height: 32,
                    align: AlignItems::Center
                ) [IgnoreHitTest] {
                    kbd_box("Ctrl F")
                }
            }
        }
    }
}

#[compose]
fn nav(app: model!(MiruiApp)) -> Entity {
    ui! {
        Column (
            width: ${ Dimension::px(if app.nav_expanded() { NAV_WIDTH } else { NAV_RAIL }) },
            height: Dimension::FULL,
            shrink: 0
        ) {
            if ${ app.glass() } {
                Column (
                    frame: Dimension::FULL,
                    padding: 8
                ) {
                    Column (
                        frame: Dimension::FULL,
                        padding: pad(6, 6, 6, 6),
                        gap: 2,
                        bg_color: theme::GLASS,
                        border_color: theme::GLASS_RIM_TOP,
                        border_width: 1,
                        border_radius: ${ app.panel_radius() }
                    ) {
                        nav_content(app)
                    }
                }
            } else {
                Column (
                    frame: Dimension::FULL,
                    padding: pad(8, 8, 4, 4),
                    gap: 2
                ) {
                    nav_content(app)
                }
            }
        }
    }
}

#[compose]
fn nav_content(app: model!(MiruiApp)) -> Entity {
    ui! {
        Column (frame: Dimension::FULL, min_height: 0, gap: 2) {
            nav_header(app)
            nav_item(app, Page::Repos, "仓库", icons::ICON_GIT_FORK)
            nav_item(app, Page::Tokens, "令牌", icons::ICON_KEY_ROUND)
            nav_item(app, Page::Settings, "设置", icons::ICON_SETTINGS)
            Spacer ()
            token_footer(app)
        }
    }
}

#[compose]
fn nav_header(app: model!(MiruiApp)) -> Entity {
    ui! {
        Column () {
        if ${ app.nav_expanded() } {
            Row (height: 28, align: AlignItems::Center, padding: (8, 0), gap: 4) {
                Text (
                    "工作区",
                    grow: 1,
                    font_size: ${ fs(app.font_scale(), 11.5) },
                    text_color: theme::INK3,
                    paragraph: ParagraphStyle::label_start()
                )
                Button (
                    frame: 24,
                    padding: 0,
                    normal_color: CLEAR,
                    pressed_color: theme::PRESS,
                    border_radius: ${ app.control_radius() }
                ) {
                    glyph(icons::ICON_MENU, theme::INK3, 14)
                } on Tap { app.toggle_nav(); }
            }
        } else {
            Row (height: 28, align: AlignItems::Center, justify: JustifyContent::Center) {
                Button (
                    frame: 24,
                    padding: 0,
                    normal_color: CLEAR,
                    pressed_color: theme::PRESS,
                    border_radius: ${ app.control_radius() }
                ) {
                    glyph(icons::ICON_MENU, theme::INK3, 14)
                } on Tap { app.toggle_nav(); }
            }
        }
        }
    }
}

#[compose]
fn nav_item(app: model!(MiruiApp), page: Page, label: &'static str, icon: i32) -> Entity {
    ui! {
        Column () {
        if ${ app.nav_expanded() } {
            Button (
                width: Dimension::FULL,
                height: 32,
                shrink: 0,
                padding: (8, 0),
                gap: 9,
                justify: JustifyContent::FlexStart,
                border_color: ${ app.pick_color(app.rev(), if app.page() == page { theme::NAV_SELECTED_BORDER } else if app.glass() { theme::CLEAR } else { theme::CANVAS }) },
                border_width: 1,
                border_radius: ${ app.control_radius() },
                normal_color: ${ app.pick_color(app.rev(), if app.page() == page { theme::NAV_SELECTED_BG } else if app.glass() { theme::CLEAR } else { theme::CANVAS }) },
                pressed_color: theme::PRESS,
                text_color: ${ app.pick_color(app.rev(), if app.page() == page { theme::NAV_SELECTED_FG } else { theme::INK2 }) },
                font_size: ${ fs(app.font_scale(), 13.0) }
            ) {
                Glyph (frame: 15, icon: icon, text_color: ${ app.pick_color(app.rev(), if app.page() == page { theme::NAV_SELECTED_FG } else { theme::INK2 }) })
                Text (
                    label,
                    font_size: ${ fs(app.font_scale(), 13.0) },
                    paragraph: ParagraphStyle::label_start()
                )
            } on Tap { app.set_page(page); }
        } else {
            Button (
                width: Dimension::FULL,
                height: 32,
                shrink: 0,
                padding: 0,
                justify: JustifyContent::Center,
                border_color: ${ app.pick_color(app.rev(), if app.page() == page { theme::NAV_SELECTED_BORDER } else if app.glass() { theme::CLEAR } else { theme::CANVAS }) },
                border_width: 1,
                border_radius: ${ app.control_radius() },
                normal_color: ${ app.pick_color(app.rev(), if app.page() == page { theme::NAV_SELECTED_BG } else if app.glass() { theme::CLEAR } else { theme::CANVAS }) },
                pressed_color: theme::PRESS,
                text_color: ${ app.pick_color(app.rev(), if app.page() == page { theme::NAV_SELECTED_FG } else { theme::INK2 }) },
                font_size: ${ fs(app.font_scale(), 13.0) }
            ) {
                Glyph (frame: 15, icon: icon, text_color: ${ app.pick_color(app.rev(), if app.page() == page { theme::NAV_SELECTED_FG } else { theme::INK2 }) })
            } on Tap { app.set_page(page); }
        }
        }
    }
}

#[compose]
fn token_footer(app: model!(MiruiApp)) -> Entity {
    ui! {
        Column () {
        if ${ app.nav_expanded() } {
            Button (
                width: Dimension::FULL,
                height: 34,
                shrink: 0,
                padding: (8, 0),
                gap: 7,
                justify: JustifyContent::FlexStart,
                border_color: ${ app.pick_color(app.rev(), if app.glass() { theme::GLASS_RIM_BOTTOM } else { theme::HAIRLINE }) },
                border_width: 1,
                border_radius: ${ app.control_radius() },
                normal_color: ${ app.pick_color(app.rev(), if app.glass() { theme::GLASS_STRONG } else { theme::SURFACE1 }) },
                pressed_color: theme::PRESS,
                text_color: theme::INK2,
                font_size: ${ fs(app.font_scale(), 12.0) }
            ) {
                glyph(icons::ICON_KEY_ROUND, theme::INK3, 14)
                Text (
                    text: ${ { app.rev(); app.active_token_name() } },
                    grow: 1,
                    overflow: TextOverflow::Ellipsis,
                    font_size: ${ fs(app.font_scale(), 12.0) },
                    text_color: theme::INK2,
                    paragraph: ParagraphStyle::label_start()
                )
                glyph(icons::ICON_CHEVRON_UP, theme::INK3, 12)
            } on Tap { app.toggle_token_menu(); }
        } else {
            Button (
                width: Dimension::FULL,
                height: 34,
                shrink: 0,
                padding: 0,
                justify: JustifyContent::Center,
                border_color: ${ app.pick_color(app.rev(), if app.glass() { theme::GLASS_RIM_BOTTOM } else { theme::HAIRLINE }) },
                border_width: 1,
                border_radius: ${ app.control_radius() },
                normal_color: ${ app.pick_color(app.rev(), if app.glass() { theme::GLASS_STRONG } else { theme::SURFACE1 }) },
                pressed_color: theme::PRESS,
                text_color: theme::INK2
            ) {
                glyph(icons::ICON_KEY_ROUND, theme::INK3, 14)
            } on Tap { app.toggle_token_menu(); }
        }
        }
    }
}

#[compose]
fn statusbar(app: model!(MiruiApp)) -> Entity {
    ui! {
        Row (
            height: 31,
            shrink: 0,
            align: AlignItems::Center,
            padding: (16, 0),
            gap: 10
        ) {
            View (
                frame: 6,
                border_radius: 999,
                bg_color: ${ { app.rev(); if app.active_token() { theme::OK } else { theme::INK3 } } }
            )
            Text (
                text: ${ { app.rev(); app.active_token_name() } },
                font_size: ${ fs(app.font_scale(), 12.0) },
                text_color: theme::INK3,
                paragraph: ParagraphStyle::label_start()
            )
            Text (
                "·",
                font_size: ${ fs(app.font_scale(), 12.0) },
                text_color: theme::INK3,
                paragraph: ParagraphStyle::label_start()
            )
            Text (
                text: ${ { app.rev(); format!("{} 个仓库 / {} 个 Fork", app.metrics().0, app.metrics().1) } },
                font_size: ${ fs(app.font_scale(), 12.0) },
                text_color: theme::INK3,
                paragraph: ParagraphStyle::label_start()
            )
            Spacer ()
            if ${ { app.rev(); app.progress().is_some() } } {
                Row (align: AlignItems::Center, gap: 8) {
                    glyph(icons::ICON_LOADER_CIRCLE, theme::INK2, 12)
                    Text (
                        text: ${ { app.rev(); app.progress().map(|(label, _)| label).unwrap_or_default() } },
                        font_size: ${ fs(app.font_scale(), 12.0) },
                        text_color: theme::INK3,
                        paragraph: ParagraphStyle::label_start()
                    )
                    ProgressBar (
                        width: 120,
                        height: 3,
                        border_radius: 2,
                        value: ${ { app.rev(); Fixed::from_f32(app.progress().map(|(_, share)| share).unwrap_or(0.0)) } },
                        track_color: theme::CONTROL,
                        fill_color: theme::ACTION
                    )
                }
            }
            Text (
                text: ${ format_args!("已选 {} · {} 并发", app.selected_count(), app.concurrency()) },
                font_size: ${ fs(app.font_scale(), 12.0) },
                text_color: theme::INK3,
                paragraph: ParagraphStyle::label_end()
            )
        }
    }
}

#[compose]
fn token_menu_overlay(app: model!(MiruiApp)) -> Entity {
    ui! {
        View (
            position: Position::Absolute,
            left: 0,
            top: 0,
            frame: Dimension::FULL
        ) on Tap { app.close_token_menu(); } {
            Column (
                position: Position::Absolute,
                left: 8,
                top: ${ app.token_menu_y() },
                width: 220,
                height: ${ app.token_menu_height() },
                padding: 6,
                gap: 2,
                enter: mirui::anim::Transition::tween(120, &mirui::anim::ease::OUT_CUBIC).slide_px(0, 4).fade(),
                bg_color: theme::MENU_BG,
                border: (theme::HAIRLINE_STRONG, 1),
                border_radius: ${ app.panel_radius() }
            ) on Tap { } {
                Text (
                    "TOKEN",
                    height: 22,
                    padding: (8, 0),
                    font_size: 10,
                    text_color: theme::INK3,
                    paragraph: ParagraphStyle::label_start()
                )
                walk ${ { app.rev(); app.tokens() } } with token by token.key {
                    Row (
                        height: 32,
                        padding: (8, 0),
                        gap: 8,
                        align: AlignItems::Center,
                        border_radius: ${ app.menu_item_radius() },
                        bg_color: ${ app.pick_color(app.rev(), if token.active { if app.flat() { theme::ACTION } else { theme::SURFACE2 } } else if app.token_hover_index() == token.index { theme::MENU_HOVER } else { CLEAR }) }
                    ) {
                        View (
                            frame: 6,
                            border_radius: 999,
                            bg_color: ${ if token.active { if app.dot_matrix() { theme::RED } else { theme::OK } } else { theme::DOT_OFF } }
                        )
                        Text (
                            text: token.name,
                            grow: 1,
                            overflow: TextOverflow::Ellipsis,
                            font_size: 12,
                            text_color: ${ app.pick_color(app.rev(), if token.active && app.flat() { theme::ON_ACTION } else { theme::INK }) },
                            paragraph: ParagraphStyle::label_start()
                        )
                        if token.active {
                            Glyph (frame: 12, icon: icons::ICON_CHECK, text_color: ${ app.pick_color(app.rev(), if app.flat() { theme::ON_ACTION } else { theme::INK2 }) })
                        }
                    } on Tap {
                        app.activate_token(&token.id);
                    } on HoverChanged(token_hover_event::callback(app.clone(), token.index))
                }
                if ${ { app.rev(); app.tokens().is_empty() } } {
                    Text (
                        "还没有保存 Token",
                        height: 30,
                        padding: (8, 0),
                        font_size: 12,
                        text_color: theme::INK3,
                        paragraph: ParagraphStyle::label_start()
                    )
                }
                View (height: 1, bg_color: theme::HAIRLINE)
                Row (
                    height: 32,
                    padding: (8, 0),
                    gap: 8,
                    align: AlignItems::Center,
                    border_radius: ${ app.menu_item_radius() }
                ) on Tap {
                    app.close_token_menu();
                    app.set_page(Page::Tokens);
                } {
                    glyph(icons::ICON_KEY_ROUND, theme::INK2, 14)
                    Text (
                        "管理 Token",
                        font_size: 12,
                        text_color: theme::INK,
                        paragraph: ParagraphStyle::label_start()
                    )
                }
            }
        }
    }
}
