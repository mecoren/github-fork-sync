//! 令牌页：新增/编辑 Token 面板与已保存列表。

use mirui::input::event::scroll::{ScrollAxis, ScrollConfig, ScrollOffset};
use mirui::prelude::*;
use mirui::ui::IgnoreHitTest;
use mirui::ui::widgets::{ParagraphStyle, Placeholder, TextEditing, TextOverflow};

use crate::app::{FocusTarget, MiruiApp, TokenView, token_field_resized};
use crate::icons;
use crate::theme;
use crate::ui::widgets::{BUTTON, CLEAR, ICON_BUTTON, empty_leading, fs, glyph, pad};

#[compose]
pub fn tokens_page(app: model!(MiruiApp)) -> Entity {
    ui! {
        Column (
            frame: Dimension::FULL,
            min_height: 0,
            padding: 12,
            clip_children: true,
            enter: mirui::anim::Transition::tween(160, &mirui::anim::ease::OUT_CUBIC).slide_px(0, 6).fade()
        ) {
            Row (shrink: 0, align: AlignItems::FlexStart) {
                Column (grow: 1, gap: 2) {
                    Text (
                        "TOKENS",
                        font_size: ${ fs(app.font_scale(), 10.5) },
                        text_color: theme::INK3,
                        paragraph: ParagraphStyle::label_start()
                    )
                    Row (align: AlignItems::Center, gap: 8) {
                        Text (
                            "令牌",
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
                                text: ${ { app.rev(); format!("{}", app.token_count()) } },
                                font_size: ${ fs(app.font_scale(), 11.0) },
                                text_color: theme::INK2,
                                paragraph: ParagraphStyle::label()
                            )
                        }
                    }
                    Text (
                        "Token 使用当前 Windows 用户的 DPAPI 加密保存在本机",
                        font_size: ${ fs(app.font_scale(), 12.0) },
                        text_color: theme::INK3,
                        paragraph: ParagraphStyle::label_start()
                    )
                }
            }
            View (
                grow: 1,
                min_height: 0,
                clip_children: true
            ) [
                ScrollOffset { x: Fixed::ZERO, y: Fixed::ZERO },
                ScrollConfig {
                    direction: ScrollAxis::Vertical,
                    elastic: false,
                    content_height: Fixed::ZERO,
                    content_width: Fixed::ZERO,
                    transition: None,
                },
            ] {
                Column (padding: (0, 14), gap: 20) {
                    add_panel(app)
                    Column (gap: 10) {
                        Row (align: AlignItems::Center, gap: 6) {
                            Text ("已保存的 Token", font_size: 12, text_color: theme::INK3, paragraph: ParagraphStyle::label_start())
                            Text (
                                text: ${ { app.rev(); format!("{}", app.token_count()) } },
                                font_size: 12,
                                text_color: theme::INK3,
                                paragraph: ParagraphStyle::label_start()
                            )
                        }
                        Column (
                            padding: 4,
                            bg_color: theme::SURFACE1,
                            border: (theme::HAIRLINE, 1),
                            border_radius: ${ app.panel_radius() }
                        ) {
                            if ${ { app.rev(); app.tokens().is_empty() } } {
                                Column (
                                    height: 180,
                                    align: AlignItems::Center,
                                    justify: JustifyContent::Center,
                                    gap: 8
                                ) {
                                    empty_leading(app, icons::ICON_KEY_ROUND, 40)
                                    Text ("还没有保存任何 Token", font_size: ${ app.empty_title_px() }, text_color: theme::INK, paragraph: ParagraphStyle::label())
                                    Text ("在上方添加一个 Token，开始加载与同步仓库。", font_size: 12, text_color: theme::INK3, paragraph: ParagraphStyle::label())
                                }
                            }
                            walk ${ { app.rev(); app.tokens() } } with token {
                                token_row(app, token)
                            }
                        }
                    }
                    Row (align: AlignItems::FlexStart, gap: 7) {
                        glyph(icons::ICON_INFO, theme::INK3, 14)
                        Text (
                            "Token 仅以密文保存在 %APPDATA%\\github-fork-sync\\tokens.dat，所有请求只发送给 api.github.com。",
                            grow: 1,
                            font_size: 12,
                            line_height: 18,
                            text_color: theme::INK3,
                            paragraph: ParagraphStyle::new()
                        )
                    }
                }
            }
        }
    }
}

#[compose]
fn add_panel(app: model!(MiruiApp)) -> Entity {
    ui! {
        Column (
            padding: (16, 14),
            gap: 12,
            bg_color: theme::SURFACE1,
            border_color: ${ app.pick_color(app.rev(), if app.editing_token() { theme::ACCENT_INK } else { theme::HAIRLINE }) },
            border_width: 1,
            border_radius: ${ app.panel_radius() }
        ) {
            Row (align: AlignItems::Center, gap: 10) {
                View (
                    frame: 28,
                    border_radius: ${ app.icon_radius() },
                    border: (theme::HAIRLINE, 1),
                    bg_color: theme::SURFACE2,
                    align: AlignItems::Center,
                    justify: JustifyContent::Center
                ) {
                    glyph(icons::ICON_KEY_ROUND, theme::INK2, 14)
                }
                Text (
                    text: ${ { app.rev(); if app.editing_token() { "编辑 Token" } else { "添加 Token" } } },
                    font_size: ${ fs(app.font_scale(), 15.0) },
                    text_color: theme::INK,
                    paragraph: ParagraphStyle::label_start()
                )
                if ${ { app.rev(); app.editing_token() } } {
                    View (
                        height: 20,
                        padding: (6, 0),
                        border_radius: ${ app.chip_radius() },
                        border: (theme::HAIRLINE, 1),
                        bg_color: theme::SURFACE2,
                        align: AlignItems::Center
                    ) {
                        Text ("编辑中", font_size: 11, text_color: theme::INK2, paragraph: ParagraphStyle::label())
                    }
                }
            }
            Row (align: AlignItems::FlexStart, gap: 12) {
                Column (width: 240, shrink: 0, gap: 6) {
                    Text ("名称", font_size: 12, text_color: theme::INK2, paragraph: ParagraphStyle::label_start())
                    Stack (width: Dimension::FULL, height: 32) {
                        TextInput (
                            id: "token-name-field",
                            width: Dimension::FULL,
                            height: 32,
                            bg_color: ${ app.pick_color(app.rev(), if app.glass() { theme::GLASS } else { theme::INPUT_BG }) },
                            border: (theme::INPUT_BORDER, 1),
                            focus_border_color: theme::INPUT_FOCUS_BORDER,
                            border_radius: ${ app.control_radius() },
                            font_size: ${ fs(app.font_scale(), 13.0) },
                            text_color: theme::INK,
                            placeholder_color: theme::INK3,
                            cursor_color: theme::INK,
                            padding: pad(10, 30, 0, 0)
                        ) [
                            TextEditing::new(app.token_name()),
                            Placeholder::new("名称"),
                        ] on TextEditing::Changed { app.sync_token_fields(); }
                          on FocusChanged { app.set_focus(FocusTarget::TokenName, event.focused); }
                          on SizeChanged(token_field_resized::callback(app.clone(), 0))
                        if ${ { app.rev(); app.token_name_len() > 0 } } {
                            Button (
                                id: "token-clear-name",
                                position: Position::Absolute,
                                left: ${ app.token_name_button_left() },
                                top: 5,
                                frame: 22,
                                padding: 0,
                                normal_color: CLEAR,
                                pressed_color: theme::PRESS,
                                border_radius: ${ app.control_radius() }
                            ) {
                                glyph(icons::ICON_X, theme::INK3, 12)
                            } on Tap { app.clear_token_name(); }
                        }
                    }
                }
                Column (grow: 1, min_width: 0, gap: 6) {
                    Text ("Token", font_size: 12, text_color: theme::INK2, paragraph: ParagraphStyle::label_start())
                    Stack (width: Dimension::FULL, height: 32) {
                        TextInput (
                            id: "token-value-field",
                            width: Dimension::FULL,
                            height: 32,
                            bg_color: ${ app.pick_color(app.rev(), if app.glass() { theme::GLASS } else { theme::INPUT_BG }) },
                            border: (theme::INPUT_BORDER, 1),
                            focus_border_color: theme::INPUT_FOCUS_BORDER,
                            border_radius: ${ app.control_radius() },
                            font_size: ${ fs(app.font_scale(), 13.0) },
                            text_color: theme::INK,
                            placeholder_color: theme::INK3,
                            cursor_color: theme::INK,
                            padding: pad(10, 66, 0, 0)
                        ) [
                            TextEditing::new(app.token_value()),
                            Placeholder::new("Token（ghp_…）"),
                        ] on TextEditing::Changed { app.sync_token_fields(); }
                          on FocusChanged { app.set_focus(FocusTarget::TokenValue, event.focused); }
                          on SizeChanged(token_field_resized::callback(app.clone(), 1))
                        if ${ { app.rev(); app.token_value_masked() } } {
                            Row (
                                position: Position::Absolute,
                                left: 1,
                                top: 1,
                                width: ${ Dimension::px((app.token_value_field_w() - 2).max(1)) },
                                height: 30,
                                padding: pad(9, 68, 0, 0),
                                bg_color: theme::INPUT_BG,
                                align: AlignItems::Center
                            ) [IgnoreHitTest] {
                                Text (
                                    text: ${ { app.rev(); app.token_mask_text() } },
                                    width: Dimension::FULL,
                                    overflow: TextOverflow::Ellipsis,
                                    font_size: ${ fs(app.font_scale(), 13.0) },
                                    text_color: theme::INK,
                                    paragraph: ParagraphStyle::label_start()
                                )
                            }
                        }
                        Button (
                            id: "token-reveal-input",
                            position: Position::Absolute,
                            left: ${ { app.rev(); app.token_value_toggle_left(app.token_value_len() > 0) } },
                            top: 5,
                            frame: 22,
                            padding: 0,
                            normal_color: CLEAR,
                            pressed_color: theme::PRESS,
                            border_radius: ${ app.control_radius() }
                        ) {
                            if ${ { app.rev(); app.token_input_revealed() } } {
                                glyph(icons::ICON_EYE_OFF, theme::INK2, 14)
                            } else {
                                glyph(icons::ICON_EYE, theme::INK2, 14)
                            }
                        } on Tap { app.toggle_token_input_reveal(); }
                        if ${ { app.rev(); app.token_value_len() > 0 } } {
                            Button (
                                id: "token-clear-value",
                                position: Position::Absolute,
                                left: ${ app.token_value_button_left(true) },
                                top: 5,
                                frame: 22,
                                padding: 0,
                                normal_color: CLEAR,
                                pressed_color: theme::PRESS,
                                border_radius: ${ app.control_radius() }
                            ) {
                                glyph(icons::ICON_X, theme::INK3, 12)
                            } on Tap { app.clear_token_value(); }
                        }
                    }
                }
            }
            Row (align: AlignItems::Center, gap: 12) {
                Text (
                    "建议使用仅授予 repo、workflow 权限的 fine-grained 或 classic token。",
                    grow: 1,
                    min_width: 0,
                    font_size: 12,
                    line_height: 18,
                    text_color: theme::INK3,
                    paragraph: ParagraphStyle::new()
                )
                if ${ { app.rev(); app.editing_token() } } {
                    Button (
                        id: "token-cancel",
                        border_color: ${ app.pick_color(app.rev(), if app.glass() { theme::GLASS_RIM_BOTTOM } else { theme::CLEAR }) },
                        border_width: 1,
                        style: BUTTON,
                        border_radius: ${ app.control_radius() },
                        normal_color: ${ app.pick_color(app.rev(), if app.glass() { theme::SURFACE2 } else { theme::CONTROL }) },
                        pressed_color: theme::PRESS,
                        text_color: theme::INK,
                        font_size: ${ fs(app.font_scale(), 13.0) }
                    ) {
                        Text ("取消", paragraph: ParagraphStyle::label())
                    } on Tap { app.cancel_edit_token(); }
                }
                Button (
                    id: "token-save",
                    style: BUTTON,
                    border_radius: ${ app.control_radius() },
                    normal_color: theme::ACTION,
                    pressed_color: theme::ACTION_HOVER,
                    text_color: theme::ON_ACTION,
                    gap: 6,
                    font_size: ${ fs(app.font_scale(), 13.0) }
                ) {
                    glyph(icons::ICON_CHECK, theme::ON_ACTION, 13)
                    Text (
                        text: ${ { app.rev(); if app.editing_token() { "保存修改" } else { "保存 Token" } } },
                        paragraph: ParagraphStyle::label()
                    )
                } on Tap { app.save_token_from_fields(); }
            }
        }
    }
}

#[compose]
fn token_row(app: model!(MiruiApp), token: TokenView) -> Entity {
    let id_use = token.id.clone();
    let id_reveal = token.id.clone();
    let id_edit = token.id.clone();
    let id_delete = token.id.clone();
    let id_hover = token.id.clone();
    ui! {
        Row (
            height: 48,
            shrink: 0,
            padding: (12, 0),
            gap: 10,
            align: AlignItems::Center,
            bg_color: ${ app.pick_color(app.rev(), if app.hover_token_id().as_deref() == Some(token.id.as_str()) { theme::HOVER } else { theme::CLEAR }) },
            border_radius: ${ app.inner_radius() }
        ) on HoverChanged {
            app.set_hover_token(id_hover.clone(), event.hovered);
        } {
            View (
                frame: 6,
                border_radius: 999,
                bg_color: ${ if token.active { if app.dot_matrix() { theme::RED } else { theme::OK } } else { theme::DOT_OFF } }
            )
            View (
                frame: 26,
                border_radius: ${ app.icon_radius() },
                border: (theme::HAIRLINE, 1),
                bg_color: theme::SURFACE2,
                align: AlignItems::Center,
                justify: JustifyContent::Center
            ) {
                glyph(icons::ICON_KEY_ROUND, theme::INK3, 13)
            }
            Text (
                text: token.name,
                width: 160,
                shrink: 0,
                overflow: TextOverflow::Ellipsis,
                font_size: ${ fs(app.font_scale(), 13.5) },
                text_color: theme::INK,
                paragraph: ParagraphStyle::label_start()
            )
            Text (
                text: token.shown,
                grow: 1,
                min_width: 0,
                overflow: TextOverflow::Ellipsis,
                font_size: 12,
                text_color: ${ app.pick_color(app.rev(), if token.revealed { theme::INK2 } else { theme::INK3 }) },
                paragraph: ParagraphStyle::label_start()
            )
            if token.active {
                View (
                    height: 22,
                    padding: (7, 0),
                    border_radius: ${ app.chip_radius() },
                    border: (theme::HAIRLINE, 1),
                    bg_color: ${ app.pick_color(app.rev(), if app.dot_matrix() { theme::PAPER } else { theme::SURFACE2 }) },
                    align: AlignItems::Center,
                    gap: 5
                ) {
                    if !app.dot_matrix() {
                        View (frame: 5, border_radius: 999, bg_color: theme::OK)
                    }
                    Text (
                        "当前",
                        font_size: 11,
                        text_color: ${ app.pick_color(app.rev(), if app.dot_matrix() { theme::ON_PAPER } else { theme::INK2 }) },
                        paragraph: ParagraphStyle::label()
                    )
                }
            } else {
                Button (
                    style: BUTTON,
                    border_radius: ${ app.control_radius() },
                    normal_color: theme::CONTROL,
                    pressed_color: theme::PRESS,
                    text_color: theme::INK,
                    font_size: 12
                ) {
                    Text ("设为当前", paragraph: ParagraphStyle::label())
                } on Tap { app.activate_token(&id_use); }
            }
            Button (
                style: ICON_BUTTON,
                normal_color: CLEAR,
                pressed_color: theme::PRESS,
                border_radius: ${ app.control_radius() }
            ) {
                if token.revealed {
                    glyph(icons::ICON_EYE_OFF, theme::INK2, 15)
                } else {
                    glyph(icons::ICON_EYE, theme::INK2, 15)
                }
            } on Tap { app.toggle_reveal_token(&id_reveal); }
            Button (
                style: ICON_BUTTON,
                normal_color: CLEAR,
                pressed_color: theme::PRESS,
                border_radius: ${ app.control_radius() }
            ) {
                glyph(icons::ICON_PENCIL, theme::INK2, 15)
            } on Tap { app.edit_token(&id_edit); }
            Button (
                style: ICON_BUTTON,
                normal_color: CLEAR,
                pressed_color: theme::PRESS,
                border_radius: ${ app.control_radius() }
            ) {
                glyph(icons::ICON_TRASH, theme::INK2, 15)
            } on Tap { app.open_delete_token(&id_delete); }
        }
    }
}
