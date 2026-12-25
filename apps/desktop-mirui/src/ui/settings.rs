//! 设置页：皮肤、外观、字号、并发、外部链接与关于。

use gfs_settings::ThemePref;
use mirui::input::event::scroll::{ScrollAxis, ScrollConfig, ScrollOffset};
use mirui::prelude::*;
use mirui::ui::widgets::ParagraphStyle;

use crate::app::MiruiApp;
use crate::icons;
use crate::icons::Glyph;
use crate::theme;
use crate::ui::widgets::{BUTTON, CLEAR, fs, glyph};

#[compose]
pub fn settings_page(app: model!(MiruiApp)) -> Entity {
    ui! {
        Column (
            frame: Dimension::FULL,
            min_height: 0,
            padding: 12,
            clip_children: true,
            enter: mirui::anim::Transition::tween(160, &mirui::anim::ease::OUT_CUBIC).slide_px(0, 6).fade()
        ) {
            Column (shrink: 0, gap: 2) {
                Text (
                    "SETTINGS",
                    font_size: ${ fs(app.font_scale(), 10.5) },
                    text_color: theme::INK3,
                    paragraph: ParagraphStyle::label_start()
                )
                Text (
                    "设置",
                    font_size: ${ fs(app.font_scale(), 20.0) },
                    text_color: theme::INK,
                    paragraph: ParagraphStyle::label_start()
                )
                Text (
                    "外观、字号、并发与关于信息",
                    font_size: ${ fs(app.font_scale(), 12.0) },
                    text_color: theme::INK3,
                    paragraph: ParagraphStyle::label_start()
                )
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
                    Column (gap: 10) {
                        Text ("通用", font_size: 12, text_color: theme::INK3, paragraph: ParagraphStyle::label_start())
                        Column (
                            bg_color: theme::SURFACE1,
                            border: (theme::HAIRLINE, 1),
                            border_radius: ${ app.panel_radius() }
                        ) {
                            Row (padding: (16, 12), gap: 16, align: AlignItems::Center) {
                                Column (width: 240, shrink: 0, gap: 2) {
                                    Text ("皮肤", font_size: ${ fs(app.font_scale(), 13.5) }, text_color: theme::INK, paragraph: ParagraphStyle::label_start())
                                    Text ("切换整套色彩、圆角与图形语言", font_size: ${ fs(app.font_scale(), 12.0) }, text_color: theme::INK3, paragraph: ParagraphStyle::label_start())
                                }
                                Row (grow: 1, justify: JustifyContent::FlexEnd, align: AlignItems::Center) {
                                    picker(app, ${ { app.rev(); app.skin_display_name() } }, 0)
                                }
                            }
                            divider(app)
                            Row (padding: (16, 12), gap: 16, align: AlignItems::Center) {
                                Column (width: 240, shrink: 0, gap: 2) {
                                    Text ("外观", font_size: ${ fs(app.font_scale(), 13.5) }, text_color: theme::INK, paragraph: ParagraphStyle::label_start())
                                    Text ("跟随系统或固定亮/暗主题", font_size: ${ fs(app.font_scale(), 12.0) }, text_color: theme::INK3, paragraph: ParagraphStyle::label_start())
                                }
                                Row (grow: 1, justify: JustifyContent::FlexEnd, align: AlignItems::Center) {
                                    theme_choices(app)
                                }
                            }
                            divider(app)
                            Row (padding: (16, 12), gap: 16, align: AlignItems::Center) {
                                Column (width: 240, shrink: 0, gap: 2) {
                                    Text ("字号缩放", font_size: ${ fs(app.font_scale(), 13.5) }, text_color: theme::INK, paragraph: ParagraphStyle::label_start())
                                    Text ("调整整个界面的字号与布局比例", font_size: ${ fs(app.font_scale(), 12.0) }, text_color: theme::INK3, paragraph: ParagraphStyle::label_start())
                                }
                                Row (grow: 1, justify: JustifyContent::FlexEnd, align: AlignItems::Center) {
                                    scale_choices(app)
                                }
                            }
                            divider(app)
                            Row (padding: (16, 12), gap: 16, align: AlignItems::Center) {
                                Column (width: 240, shrink: 0, gap: 2) {
                                    Text ("并发数", font_size: ${ fs(app.font_scale(), 13.5) }, text_color: theme::INK, paragraph: ParagraphStyle::label_start())
                                    Text ("检查与同步时同时请求的仓库数量", font_size: ${ fs(app.font_scale(), 12.0) }, text_color: theme::INK3, paragraph: ParagraphStyle::label_start())
                                }
                                Row (grow: 1, justify: JustifyContent::FlexEnd, align: AlignItems::Center) {
                                    concurrency_choices(app)
                                }
                            }
                            divider(app)
                            Row (padding: (16, 12), gap: 16, align: AlignItems::Center) {
                                Column (width: 240, shrink: 0, gap: 2) {
                                    Text ("外部链接", font_size: ${ fs(app.font_scale(), 13.5) }, text_color: theme::INK, paragraph: ParagraphStyle::label_start())
                                    Text ("仓库地址、主页与文档用哪个浏览器打开", font_size: ${ fs(app.font_scale(), 12.0) }, text_color: theme::INK3, paragraph: ParagraphStyle::label_start())
                                }
                                Row (grow: 1, justify: JustifyContent::FlexEnd, align: AlignItems::Center) {
                                    picker(app, ${ { app.rev(); app.browser_display_name() } }, 1)
                                }
                            }
                        }
                    }
                    Column (gap: 10) {
                        Text ("关于", font_size: 12, text_color: theme::INK3, paragraph: ParagraphStyle::label_start())
                        Row (
                            padding: (16, 12),
                            gap: 12,
                            align: AlignItems::Center,
                            bg_color: theme::SURFACE1,
                            border: (theme::HAIRLINE, 1),
                            border_radius: ${ app.panel_radius() }
                        ) {
                            View (
                                frame: 30,
                                border_radius: ${ app.icon_radius() },
                                border: (theme::HAIRLINE, 1),
                                bg_color: theme::SURFACE2,
                                align: AlignItems::Center,
                                justify: JustifyContent::Center
                            ) {
                                glyph(icons::ICON_GIT_FORK, theme::INK2, 15)
                            }
                            Column (grow: 1, gap: 2) {
                                Text (
                                    text: ${ format!("GitHub Fork 同步 {}", env!("CARGO_PKG_VERSION")) },
                                    font_size: ${ fs(app.font_scale(), 13.5) },
                                    text_color: theme::INK,
                                    paragraph: ParagraphStyle::label_start()
                                )
                                Text (
                                    "Rust + mirui 0.64.0 · WGPU 原生桌面应用",
                                    font_size: ${ fs(app.font_scale(), 12.0) },
                                    text_color: theme::INK3,
                                    paragraph: ParagraphStyle::label_start()
                                )
                            }
                            Button (
                                style: BUTTON,
                                border_radius: ${ app.control_radius() },
                                normal_color: theme::CONTROL,
                                pressed_color: theme::PRESS,
                                text_color: theme::INK,
                                gap: 6,
                                font_size: ${ fs(app.font_scale(), 13.0) }
                            ) {
                                glyph(icons::ICON_SQUARE_ARROW_OUT_UP_RIGHT, theme::INK2, 13)
                                Text ("GitHub API 文档", paragraph: ParagraphStyle::label())
                            } on Tap { app.open_docs(); }
                        }
                    }
                }
            }
        }
    }
}

#[compose]
fn divider(app: model!(MiruiApp)) -> Entity {
    ui! {
        Row (padding: (16, 0), shrink: 0) {
            View (height: 1, width: Dimension::FULL, bg_color: theme::HAIRLINE)
        }
    }
}

#[compose]
fn picker(app: model!(MiruiApp), label: prop!(String), kind: i32) -> Entity {
    ui! {
        Button (
            style: BUTTON,
            height: 30,
            padding: (10, 0),
            gap: 6,
            border: (theme::HAIRLINE_STRONG, 1),
            border_radius: ${ app.control_radius() },
            normal_color: theme::CONTROL,
            pressed_color: theme::PRESS,
            text_color: theme::INK,
            font_size: ${ fs(app.font_scale(), 13.0) }
        ) {
            Text (
                text: ${ label },
                paragraph: ParagraphStyle::label()
            )
            glyph(icons::ICON_CHEVRON_DOWN, theme::INK3, 12)
        } on Tap {
            if kind == 0 {
                app.open_skin_menu(event.x.to_int() - 150, event.y.to_int() + 18);
            } else {
                app.open_browser_menu(event.x.to_int() - 150, event.y.to_int() + 18, None);
            }
        }
    }
}

#[compose]
fn theme_choices(app: model!(MiruiApp)) -> Entity {
    ui! {
        Row (
            height: 30,
            padding: 2,
            gap: 2,
            align: AlignItems::Center,
            bg_color: theme::CHOICE_TRACK,
            border: (theme::HAIRLINE, 1),
            border_radius: ${ app.control_radius() }
        ) {
            theme_choice(app, ThemePref::System, "跟随系统", icons::ICON_MONITOR)
            theme_choice(app, ThemePref::Light, "亮", icons::ICON_SUN)
            theme_choice(app, ThemePref::Dark, "暗", icons::ICON_MOON)
        }
    }
}

#[compose]
fn theme_choice(app: model!(MiruiApp), pref: ThemePref, label: &'static str, icon: i32) -> Entity {
    ui! {
        Button (
            height: 24,
            padding: (9, 0),
            gap: 5,
            border_radius: ${ app.control_radius() },
            normal_color: ${ app.pick_color(app.rev(), if app.theme_mode() == pref { theme::CHOICE_PILL } else { CLEAR }) },
            pressed_color: theme::PRESS,
            text_color: ${ app.pick_color(app.rev(), if app.theme_mode() == pref { theme::CHOICE_PILL_TEXT } else { theme::CHOICE_TEXT }) },
            font_size: 12
        ) {
            Glyph (frame: 13, icon: icon, text_color: ${ app.pick_color(app.rev(), if app.theme_mode() == pref { theme::CHOICE_PILL_TEXT } else { theme::CHOICE_TEXT }) })
            Text (label, paragraph: ParagraphStyle::label())
        } on Tap { app.set_theme_pref(pref); }
    }
}

#[compose]
fn scale_choices(app: model!(MiruiApp)) -> Entity {
    ui! {
        Row (
            height: 30,
            padding: 2,
            gap: 2,
            align: AlignItems::Center,
            bg_color: theme::CHOICE_TRACK,
            border: (theme::HAIRLINE, 1),
            border_radius: ${ app.control_radius() }
        ) {
            scale_choice(app, 100)
            scale_choice(app, 110)
            scale_choice(app, 125)
        }
    }
}

#[compose]
fn scale_choice(app: model!(MiruiApp), percent: i32) -> Entity {
    ui! {
        Button (
            height: 24,
            padding: (10, 0),
            border_radius: ${ app.control_radius() },
            normal_color: ${ app.pick_color(app.rev(), if app.font_scale() == percent { theme::CHOICE_PILL } else { CLEAR }) },
            pressed_color: theme::PRESS,
            text_color: ${ app.pick_color(app.rev(), if app.font_scale() == percent { theme::CHOICE_PILL_TEXT } else { theme::CHOICE_TEXT }) },
            font_size: 12
        ) {
            Text (
                text: ${ format!("{percent}%") },
                paragraph: ParagraphStyle::label()
            )
        } on Tap { app.set_font_scale(percent as f32 / 100.0); }
    }
}

#[compose]
fn concurrency_choices(app: model!(MiruiApp)) -> Entity {
    ui! {
        Row (
            height: 30,
            padding: 2,
            gap: 2,
            align: AlignItems::Center,
            bg_color: theme::CHOICE_TRACK,
            border: (theme::HAIRLINE, 1),
            border_radius: ${ app.control_radius() }
        ) {
            concurrency_choice(app, 2)
            concurrency_choice(app, 4)
            concurrency_choice(app, 8)
        }
    }
}

#[compose]
fn concurrency_choice(app: model!(MiruiApp), amount: usize) -> Entity {
    ui! {
        Button (
            height: 24,
            padding: (11, 0),
            border_radius: ${ app.control_radius() },
            normal_color: ${ app.pick_color(app.rev(), if app.concurrency() == amount { theme::CHOICE_PILL } else { CLEAR }) },
            pressed_color: theme::PRESS,
            text_color: ${ app.pick_color(app.rev(), if app.concurrency() == amount { theme::CHOICE_PILL_TEXT } else { theme::CHOICE_TEXT }) },
            font_size: 12
        ) {
            Text (
                text: ${ format!("{amount}") },
                paragraph: ParagraphStyle::label()
            )
        } on Tap { app.set_concurrency(amount); }
    }
}
