//! 通用视觉基元：按钮、分段控件、输入面、状态符号与占位态。
//!
//! 设计语言参考 Linear：暖灰画布、7% 白描边、小圆角 chip、主题蓝只留给
//! 选中态与唯一主按钮；语义色只出现在 ≤16pt 的状态符号里。

use std::cell::RefCell;
use std::collections::HashMap;
use std::time::Duration;

use gpui_kit::assets::IconName;
use gpui_kit::base::Button;
use gpui_kit::base::ElementExt as _;
use gpui_kit::component::Icon;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use gfs_model::StatusKind;

use crate::skin::{PageHeaderStyle, StatusSymbolStyle};
use crate::theme::{self, Palette};
use crate::ui::{dot_matrix, icon_motion};

/// 按钮色调：主按钮（主题蓝）、次级、蓝调选中、幽灵、危险。
/// Figma 皮肤下主/次级/选中三档统一为与设置页皮肤选择器同款的字段按钮；
/// Framework 皮肤下全部按钮统一为槽位圆角 6（与设置页选择器 / 输入槽一致）。
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Primary,
    Secondary,
    Select,
    Ghost,
    Danger,
}

/// 悬停提亮（保持色相，只抬一点亮度）。
fn brighter(color: Hsla) -> Hsla {
    Hsla {
        l: (color.l * 1.08).min(1.),
        ..color
    }
}

/// 控件高度：Apple / Figma / Framework / Feishu 34px，其余皮肤保持 30px 紧凑桌面密度。
pub fn control_height(palette: &Palette) -> f32 {
    if palette.amie.is_some() {
        return 34.;
    }
    if palette.glass_effect
        || palette.figma.is_some()
        || palette.framework.is_some()
        || palette.feishu.is_some()
        || palette.teenage.is_some()
        || palette.nomos.is_some()
        || palette.remarkable.is_some()
        || palette.ikea.is_some()
        || palette.playdate.is_some()
        || palette.monzo.is_some()
        || palette.playstation.is_some()
        || palette.procreate.is_some()
        || palette.tailscale.is_some()
    {
        34.
    } else {
        30.
    }
}

/// 顶部受光描边：1px 顶部内高光，玻璃控件与墨色胶囊共用。
fn rim_shadow(color: Hsla) -> BoxShadow {
    BoxShadow {
        color,
        offset: point(px(0.), px(1.)),
        blur_radius: px(0.),
        spread_radius: px(0.),
        inset: true,
    }
}

impl Tone {
    fn foreground(self, palette: &Palette) -> Hsla {
        if palette.amie.is_some() {
            // 主胶囊白字（on_action），次/选中墨字，危险用樱粉深墨（底为浅樱粉胶囊）。
            return match self {
                Tone::Primary => palette.on_action,
                Tone::Secondary | Tone::Select => palette.ink,
                Tone::Danger => palette.urgent,
                Tone::Ghost => palette.ink2,
            };
        }
        if palette.remarkable.is_some() {
            // 纸墨：主按钮墨底纸字，次/选中/危险墨字，幽灵石墨灰；荧光黄绝不写字。
            return match self {
                Tone::Primary => palette.on_action,
                Tone::Secondary | Tone::Select | Tone::Danger => palette.ink,
                Tone::Ghost => palette.ink2,
            };
        }
        if palette.playdate.is_some() {
            // 掌机键帽：主键 / 选中键按下去 = 墨黑底黄字；次键与幽灵键为丝印黑。
            return match self {
                Tone::Primary | Tone::Select | Tone::Danger => palette.on_action,
                Tone::Secondary | Tone::Ghost => palette.ink,
            };
        }
        if palette.ikea.is_some() {
            // IKEA：主按钮蓝底白字，次按钮墨字，幽灵次级墨色，危险红底白字。
            return match self {
                Tone::Primary | Tone::Select | Tone::Danger => palette.on_action,
                Tone::Secondary => palette.ink,
                Tone::Ghost => palette.ink2,
            };
        }
        if palette.monzo.is_some() {
            // Monzo：主按钮深海军蓝底白字，选中胶囊浅底深字，次按钮墨字，幽灵 slate。
            return match self {
                Tone::Primary => palette.on_action,
                Tone::Select => palette.components.nav_selected_fg,
                Tone::Secondary | Tone::Danger => palette.ink,
                Tone::Ghost => palette.ink2,
            };
        }
        if palette.procreate.is_some() {
            // Procreate：主按钮 / 选中 = 选中蓝底白字；次按钮墨字；幽灵 slate；危险白字。
            return match self {
                Tone::Primary | Tone::Select => palette.on_action,
                Tone::Danger => palette.on_urgent,
                Tone::Secondary => palette.ink,
                Tone::Ghost => palette.ink2,
            };
        }
        if palette.tailscale.is_some() {
            // Tailscale：主按钮蓝底白字，次按钮墨字，选中浅蓝底蓝字，幽灵暖灰，危险红底白字。
            return match self {
                Tone::Primary | Tone::Danger => palette.on_action,
                Tone::Secondary => palette.ink,
                Tone::Select => palette
                    .tailscale
                    .map_or(palette.accent_ink, |ts| ts.blue_ink),
                Tone::Ghost => palette.ink2,
            };
        }
        if palette.playstation.is_some() {
            // PlayStation：主按钮白字，选中白胶囊深字，次按钮（玻璃）白字，幽灵 Mist。
            return match self {
                Tone::Primary | Tone::Danger | Tone::Secondary => palette.on_action,
                Tone::Select => palette.components.nav_selected_fg,
                Tone::Ghost => palette.ink2,
            };
        }
        if let Some(nomos) = palette.nomos {
            // Nomos：蓝钢只给主行动 / 选中态的文字与描边；危险操作不写红字。
            return match self {
                Tone::Primary | Tone::Select => nomos.blue,
                Tone::Secondary | Tone::Danger => palette.ink,
                Tone::Ghost => palette.ink2,
            };
        }
        if palette.teenage.is_some() {
            // TE 按键：主橙键反白、次键墨字、选中键黑底反白、幽灵用次级墨色。
            return match self {
                Tone::Primary | Tone::Danger => palette.on_action,
                Tone::Select => palette.on_accent,
                Tone::Secondary => palette.ink,
                Tone::Ghost => palette.ink2,
            };
        }
        let figma = palette.figma.is_some();
        let framework = palette.framework.is_some();
        let feishu = palette.feishu.is_some();
        match self {
            Tone::Primary if framework => palette.on_action,
            Tone::Primary if figma => palette.ink,
            Tone::Primary => palette.on_action,
            Tone::Danger if framework => palette.on_urgent,
            Tone::Secondary if feishu => palette.accent_ink,
            Tone::Secondary | Tone::Danger => palette.ink,
            Tone::Select if figma || framework => palette.ink,
            Tone::Select if feishu => palette.accent_ink,
            Tone::Select => palette.accent,
            Tone::Ghost => palette.ink2,
        }
    }
}

/// 按钮圆角：Figma 主/次级/选中与皮肤选择器同用字段圆角；Framework 全部按钮都走
/// 槽位圆角 6（与设置页皮肤选择器 / 输入槽一致），不再退回 999 胶囊；
/// Feishu 按钮统一用 8px 圆角（与输入框、消息卡片按钮一致）。
pub fn button_radius(palette: &Palette, tone: Tone) -> f32 {
    if let Some(skin) = palette.figma {
        if matches!(tone, Tone::Primary | Tone::Secondary | Tone::Select) {
            skin.field_radius
        } else {
            palette.shape.control_radius
        }
    } else if palette.framework.is_some() {
        palette.shape.segment_track_radius
    } else {
        palette.shape.control_radius
    }
}

/// 紧凑按钮；Apple 皮肤为 34px 玻璃/墨色玻璃胶囊，Figma 皮肤为主/次级/选中
/// 三档字段按钮（`board` 填充、字段圆角 5、无描边，与设置页皮肤选择器同款），
/// Framework 皮肤为槽位式按钮（圆角 6、sheet + line 描边，主按钮 ink 填充）。
pub fn button(id: impl Into<ElementId>, palette: &Palette, tone: Tone) -> Button {
    if palette.amie.is_some() {
        return crate::ui::amie::button(id, palette, tone);
    }
    if palette.remarkable.is_some() {
        return remarkable_button(id, palette, tone);
    }
    if palette.playdate.is_some() {
        return playdate_button(id, palette, tone);
    }
    if palette.ikea.is_some() {
        return ikea_button(id, palette, tone);
    }
    if palette.monzo.is_some() {
        return monzo_button(id, palette, tone);
    }
    if palette.procreate.is_some() {
        return procreate_button(id, palette, tone);
    }
    if palette.playstation.is_some() {
        return playstation_button(id, palette, tone);
    }
    if palette.tailscale.is_some() {
        return tailscale_button(id, palette, tone);
    }
    if palette.nomos.is_some() {
        return nomos_button(id, palette, tone);
    }
    if palette.teenage.is_some() {
        return teenage_button(id, palette, tone);
    }
    let palette = *palette;
    let glass = palette.glass_effect;
    let figma = palette.figma.is_some();
    let framework = palette.framework.is_some();
    let feishu = palette.feishu.is_some();
    let clear = palette.canvas.opacity(0.);
    let (bg, border) = match tone {
        Tone::Primary if framework => (palette.action, clear),
        Tone::Primary if figma => (palette.surface2, clear),
        Tone::Primary => (palette.action, clear),
        // Framework 次/选中按钮与设置页选择器、输入槽同款：sheet 底 + line 1px 描边。
        Tone::Secondary if framework => (palette.surface1, palette.hairline_strong),
        Tone::Secondary if figma => (palette.surface2, clear),
        // Feishu 次按钮：白底 + 主蓝描边 + 蓝字（消息卡片底部蓝色描边按钮）。
        Tone::Secondary if feishu => (palette.surface1, palette.accent),
        Tone::Secondary if glass => (palette.glass, palette.glass_rim_bottom),
        Tone::Secondary => (palette.control, palette.hairline_strong),
        Tone::Select if framework => (palette.surface1, palette.hairline_strong),
        Tone::Select if figma => (palette.surface2, clear),
        Tone::Select if feishu => (
            palette
                .feishu
                .map_or(palette.surface2, |skin| skin.blue_wash),
            clear,
        ),
        Tone::Select => (palette.accent.opacity(0.12), palette.accent.opacity(0.36)),
        Tone::Ghost => (clear, clear),
        Tone::Danger => (palette.urgent, clear),
    };
    let height = control_height(&palette);
    let radius = button_radius(&palette, tone);
    let face = Button::new(id)
        .relative()
        .h(px(height))
        .px(px(if glass || figma || framework || feishu {
            14.
        } else {
            11.
        }))
        .flex_shrink_0()
        .gap(px(6.))
        .justify_center()
        .rounded(px(radius))
        .border_1()
        .border_color(border)
        .bg(bg)
        .text_color(tone.foreground(&palette))
        .text_size(theme::font(if framework { 13.5 } else { 13. }))
        .font_weight(if framework && matches!(tone, Tone::Primary) {
            FontWeight::SEMIBOLD
        } else if framework || glass || figma || feishu {
            FontWeight::MEDIUM
        } else {
            theme::LABEL_WEIGHT
        })
        .whitespace_nowrap();
    // Figma / Framework / Feishu：禁用态整体降到 40% 不透明度。
    let face = if figma || framework || feishu {
        face.styles(|styles| styles.disabled(|style| style.opacity(0.4)))
    } else {
        face
    };
    // 墨色玻璃主操作与危险按钮带顶部受光描边；次级玻璃胶囊由浅面与受光描边承担。
    let face = if glass {
        match tone {
            Tone::Primary | Tone::Danger => face.shadow(vec![rim_shadow(palette.ink_rim_top)]),
            Tone::Secondary => face.shadow(vec![rim_shadow(palette.glass_rim_top)]),
            Tone::Ghost | Tone::Select => face,
        }
    } else {
        face
    };
    face.hover(move |style| match tone {
        Tone::Primary if framework => style.bg(palette.action_hover),
        Tone::Primary if figma => style.bg(palette.control_hover),
        Tone::Primary => style.bg(palette.action_hover),
        Tone::Secondary if feishu => style.bg(palette
            .feishu
            .map_or(palette.surface2, |skin| skin.blue_wash)),
        Tone::Secondary if framework => style.bg(palette.surface2).border_color(palette.ink),
        Tone::Secondary => {
            if glass {
                style.bg(palette.glass_hover)
            } else {
                style.bg(palette.control_hover)
            }
        }
        Tone::Select if framework => style.bg(palette.surface2).border_color(palette.ink),
        Tone::Select if figma => style.bg(palette.control_hover),
        Tone::Select if feishu => style.bg(palette
            .feishu
            .map_or(palette.surface2, |skin| skin.blue_tint)),
        Tone::Select => style.bg(theme::mix(palette.canvas, palette.accent, 0.16)),
        Tone::Ghost if feishu => style
            .bg(palette.feishu.map_or(palette.hover, |skin| skin.blue_wash))
            .text_color(palette.accent_ink),
        Tone::Ghost => style
            .bg(if glass {
                palette.glass_hover
            } else {
                palette.hover
            })
            .text_color(palette.ink),
        Tone::Danger if framework => style.bg(palette.action_hover),
        Tone::Danger => {
            let hover = if palette.shape.flat {
                palette.urgent.opacity(0.85)
            } else {
                brighter(palette.urgent)
            };
            style.bg(hover)
        }
    })
    .active(move |style| match tone {
        Tone::Primary if framework => style.bg(palette.action_active),
        Tone::Primary if figma => style.bg(palette.press),
        Tone::Primary => style.bg(palette.action_active),
        Tone::Secondary if feishu => {
            style.bg(palette.feishu.map_or(palette.press, |skin| skin.blue_tint))
        }
        Tone::Secondary if framework => style.bg(palette.press).border_color(palette.ink),
        Tone::Secondary | Tone::Ghost => style.bg(if glass {
            palette.glass_press
        } else {
            palette.press
        }),
        Tone::Select if framework => style.bg(palette.press).border_color(palette.ink),
        Tone::Select if figma => style.bg(palette.press),
        Tone::Select if feishu => {
            style.bg(palette.feishu.map_or(palette.press, |skin| skin.blue_tint))
        }
        Tone::Select => style.bg(theme::mix(palette.canvas, palette.accent, 0.24)),
        Tone::Danger if framework => style.bg(palette.action_active),
        Tone::Danger => {
            let active = if palette.shape.flat {
                palette.urgent.opacity(0.76)
            } else {
                palette.urgent.opacity(0.88)
            };
            style.bg(active)
        }
    })
}

/// IKEA 按钮：完整胶囊（圆角 999）；主行动 = 动作蓝底白字粗体，
/// 次按钮 = 白底 + 1.5pt 墨色描边 + 墨字粗体，幽灵 = 纯文字，危险 = 「新品」红底白字；禁用态 40%。
fn ikea_button(id: impl Into<ElementId>, palette: &Palette, tone: Tone) -> Button {
    let palette = *palette;
    let ikea = palette.ikea.unwrap_or(crate::theme::IkeaSkin {
        ink: palette.ink,
        shelf: palette.surface2,
        line: palette.hairline,
        rule: palette.hairline,
        blue: palette.action,
        yellow: palette.action,
        on_yellow: palette.on_action,
        new: palette.urgent,
        pencil_wood: palette.ink3,
        pencil_tip: palette.ink3,
        pencil_lead: palette.ink,
    });
    let clear = palette.canvas.opacity(0.);
    let (bg, border, fg) = match tone {
        Tone::Primary | Tone::Select => (palette.action, palette.action, palette.on_action),
        Tone::Secondary => (palette.surface1, ikea.ink, palette.ink),
        Tone::Ghost => (clear, clear, palette.ink2),
        Tone::Danger => (palette.urgent, palette.urgent, palette.on_action),
    };
    let face = Button::new(id)
        .relative()
        .h(px(control_height(&palette)))
        .px(px(if matches!(tone, Tone::Ghost) {
            10.
        } else {
            18.
        }))
        .flex_shrink_0()
        .gap(px(6.))
        .justify_center()
        .rounded(px(palette.shape.control_radius))
        .border(px(if matches!(tone, Tone::Secondary) {
            1.5
        } else {
            1.
        }))
        .border_color(border)
        .bg(bg)
        .text_color(fg)
        .text_size(theme::font(13.))
        .font_weight(match tone {
            Tone::Ghost => FontWeight::NORMAL,
            _ => FontWeight::BOLD,
        })
        .styles(|styles| styles.disabled(|style| style.opacity(0.4)))
        .whitespace_nowrap();
    face.hover(move |style| match tone {
        Tone::Primary | Tone::Select => style.bg(palette.action_hover),
        Tone::Secondary => style.bg(ikea.shelf).border_color(ikea.ink),
        Tone::Ghost => style.bg(ikea.shelf).text_color(palette.ink),
        Tone::Danger => style.bg(theme::mix(palette.urgent, palette.ink, 0.12)),
    })
    .active(move |style| match tone {
        Tone::Primary | Tone::Select => style.bg(palette.action_active),
        Tone::Secondary => style.bg(palette.press),
        Tone::Ghost => style.bg(palette.press),
        Tone::Danger => style.bg(theme::mix(palette.urgent, palette.ink, 0.22)),
    })
}

/// Nomos 按钮：完整胶囊（圆角 999）；主行动 / 选中 = 蓝钢细框 + 蓝钢文字（蓝是线不是面），
/// 次级 = 发丝细框 + 墨字，幽灵 = 纯文字，危险 = 墨色细框（红永远是点，不写红字）；禁用态 40%。
/// reMarkable-inspired 按钮：4px 纸切圆角、34px 高、常规字重；
/// 主按钮墨色实心纸色字，次按钮纸底细框，选中纸色加深 + 墨框，危险只用墨框不写红字，禁用 40%。
fn remarkable_button(id: impl Into<ElementId>, palette: &Palette, tone: Tone) -> Button {
    let skin = palette
        .remarkable
        .expect("remarkable_button called without remarkable palette");
    let palette = *palette;
    let clear = palette.canvas.opacity(0.);
    let (bg, border, fg) = match tone {
        Tone::Primary => (palette.action, palette.action, palette.on_action),
        Tone::Secondary => (
            skin.sheet,
            palette.hairline_strong.opacity(0.55),
            palette.ink,
        ),
        Tone::Select => (skin.paper, palette.ink, palette.ink),
        Tone::Ghost => (clear, clear, palette.ink2),
        Tone::Danger => (clear, palette.ink, palette.ink),
    };
    Button::new(id)
        .relative()
        .h(px(control_height(&palette)))
        .px(px(if matches!(tone, Tone::Ghost) {
            10.
        } else {
            14.
        }))
        .flex_shrink_0()
        .gap(px(6.))
        .justify_center()
        .rounded(px(palette.shape.control_radius))
        .border_1()
        .border_color(border)
        .bg(bg)
        .text_color(fg)
        .text_size(theme::font(13.))
        .font_weight(FontWeight::NORMAL)
        .styles(|styles| styles.disabled(|style| style.opacity(0.4)))
        .whitespace_nowrap()
        .hover(move |style| match tone {
            Tone::Primary => style
                .bg(palette.action_hover)
                .border_color(palette.action_hover),
            Tone::Secondary => style.bg(palette.control_hover).border_color(palette.ink),
            Tone::Select => style.bg(palette.control_hover),
            Tone::Ghost => style.bg(palette.hover).text_color(palette.ink),
            Tone::Danger => style.bg(palette.hover).border_color(palette.ink),
        })
        .active(move |style| match tone {
            Tone::Primary => style.bg(palette.action_active),
            _ => style.bg(palette.press),
        })
}

/// Monzo 按钮：完整胶囊、禁用态 40%。主行动深海军蓝底白字（把唯一整面珊瑚留给 CoralCard），
/// 次按钮白底海军蓝字无硬框，选中为海军蓝 8% 淡胶囊，幽灵纯文字，危险珊瑚底白字。
fn monzo_button(id: impl Into<ElementId>, palette: &Palette, tone: Tone) -> Button {
    let palette = *palette;
    let clear = palette.canvas.opacity(0.);
    let (bg, fg) = match tone {
        Tone::Primary => (palette.action, palette.on_action),
        Tone::Secondary => (palette.surface1, palette.ink),
        Tone::Select => (
            palette.components.nav_selected_bg,
            palette.components.nav_selected_fg,
        ),
        Tone::Ghost => (clear, palette.ink2),
        Tone::Danger => (palette.urgent, palette.on_urgent),
    };
    let face = Button::new(id)
        .relative()
        .h(px(control_height(&palette)))
        .px(px(if matches!(tone, Tone::Ghost) {
            12.
        } else {
            16.
        }))
        .flex_shrink_0()
        .gap(px(6.))
        .justify_center()
        .rounded(px(palette.shape.control_radius))
        .border_1()
        .border_color(clear)
        .bg(bg)
        .text_color(fg)
        .text_size(theme::font(13.))
        .font_weight(if matches!(tone, Tone::Primary) {
            FontWeight::SEMIBOLD
        } else {
            FontWeight::MEDIUM
        })
        .styles(|styles| styles.disabled(|style| style.opacity(0.4)))
        .whitespace_nowrap();
    face.hover(move |style| match tone {
        Tone::Primary => style.bg(palette.action_hover),
        Tone::Secondary => style.bg(palette.hover).text_color(palette.ink),
        Tone::Select => style.bg(palette.components.nav_selected_bg),
        Tone::Ghost => style.bg(palette.hover).text_color(palette.ink),
        Tone::Danger => style.bg(theme::mix(palette.urgent, palette.ink, 0.1)),
    })
    .active(move |style| match tone {
        Tone::Primary => style.bg(palette.action_active),
        Tone::Secondary | Tone::Ghost => style.bg(palette.press),
        Tone::Select => style.bg(palette.press),
        Tone::Danger => style.bg(theme::mix(palette.urgent, palette.ink, 0.2)),
    })
}

/// PlayStation 按钮：完整胶囊、Light/Medium 字重、禁用 40%。
/// 主行动 = PS Blue 实心白字；次按钮 = 玻璃胶囊 + 受光细边；选中 = 白胶囊深字（控制中心口径）；
/// 幽灵纯文字；危险 = 圆红实心白字。
fn playstation_button(id: impl Into<ElementId>, palette: &Palette, tone: Tone) -> Button {
    let palette = *palette;
    let ps = palette
        .playstation
        .expect("playstation_button called without playstation palette");
    let clear = palette.canvas.opacity(0.);
    let (bg, border, fg) = match tone {
        Tone::Primary => (palette.action, palette.action, palette.on_action),
        Tone::Secondary => (ps.glass, ps.glass_rim, ps.white),
        Tone::Select => (
            palette.components.nav_selected_bg,
            palette.components.nav_selected_bg,
            palette.components.nav_selected_fg,
        ),
        Tone::Ghost => (clear, clear, ps.mist),
        Tone::Danger => (palette.urgent, palette.urgent, palette.on_urgent),
    };
    let face = Button::new(id)
        .relative()
        .h(px(control_height(&palette)))
        .px(px(if matches!(tone, Tone::Ghost) {
            10.
        } else {
            16.
        }))
        .flex_shrink_0()
        .gap(px(6.))
        .justify_center()
        .rounded(px(palette.shape.control_radius))
        .border_1()
        .border_color(border)
        .bg(bg)
        .text_color(fg)
        .font_family(crate::ui::playstation::sans())
        .text_size(theme::font(12.5))
        .font_weight(match tone {
            Tone::Primary => FontWeight::MEDIUM,
            _ => FontWeight::NORMAL,
        })
        .styles(|styles| styles.disabled(|style| style.opacity(0.4)))
        .whitespace_nowrap();
    face.hover(move |style| match tone {
        Tone::Primary => style.bg(palette.action_hover),
        Tone::Secondary => style
            .bg(ps.glass_strong)
            .border_color(ps.focus_ring.opacity(0.5)),
        Tone::Select => style.opacity(0.9),
        Tone::Ghost => style.bg(ps.glass).text_color(ps.white),
        Tone::Danger => style.bg(theme::mix(palette.urgent, palette.ink, 0.12)),
    })
    .active(move |style| match tone {
        Tone::Primary => style.bg(palette.action_active),
        Tone::Secondary | Tone::Ghost | Tone::Select | Tone::Danger => style.bg(palette.press),
    })
}

/// Tailscale 按钮：8pt 圆角、34px 高、禁用态 40%。主按钮蓝底白字（全界面唯一实心蓝面），
/// 次按钮白底 1px edge 描边 + 墨字，选中浅蓝底 + 蓝字，幽灵纯文字，危险红底白字。
fn tailscale_button(id: impl Into<ElementId>, palette: &Palette, tone: Tone) -> Button {
    let Some(ts) = palette.tailscale else {
        unreachable!("tailscale_button called without tailscale palette");
    };
    let palette = *palette;
    let clear = palette.canvas.opacity(0.);
    let (bg, border, fg) = match tone {
        Tone::Primary => (palette.action, palette.action, palette.on_action),
        Tone::Secondary => (palette.surface1, ts.edge, ts.ink0),
        Tone::Select => (ts.blue_wash, palette.accent.opacity(0.4), ts.blue_ink),
        Tone::Ghost => (clear, clear, palette.ink2),
        Tone::Danger => (palette.urgent, palette.urgent, palette.on_urgent),
    };
    let face = Button::new(id)
        .relative()
        .h(px(control_height(&palette)))
        .px(px(if matches!(tone, Tone::Ghost) {
            10.
        } else {
            13.
        }))
        .flex_shrink_0()
        .gap(px(6.))
        .justify_center()
        .rounded(px(palette.shape.control_radius))
        .border_1()
        .border_color(border)
        .bg(bg)
        .text_color(fg)
        .text_size(theme::font(13.))
        .font_weight(FontWeight::MEDIUM)
        .styles(|styles| styles.disabled(|style| style.opacity(0.4)))
        .whitespace_nowrap();
    face.hover(move |style| match tone {
        Tone::Primary => style.bg(palette.action_hover),
        Tone::Secondary => style.bg(palette.hover).border_color(palette.ink3),
        Tone::Select => style.bg(ts.blue_wash).border_color(palette.accent),
        Tone::Ghost => style.bg(palette.hover).text_color(ts.ink0),
        Tone::Danger => style.bg(theme::mix(palette.urgent, palette.ink, 0.1)),
    })
    .active(move |style| match tone {
        Tone::Primary => style.bg(palette.action_active),
        Tone::Secondary | Tone::Ghost => style.bg(palette.press),
        Tone::Select => style.bg(palette.hover),
        Tone::Danger => style.bg(theme::mix(palette.urgent, palette.ink, 0.2)),
    })
}

/// Procreate 按钮：8pt 圆角、34px 高、禁用态 40%。主按钮 / 选中 = 选中蓝底白字，
/// 次级 = 炭灰面 + 发丝线，幽灵纯文字，危险 = urgent 红底白字。
fn procreate_button(id: impl Into<ElementId>, palette: &Palette, tone: Tone) -> Button {
    let Some(p) = palette.procreate else {
        unreachable!("procreate_button called without procreate palette");
    };
    let palette = *palette;
    let clear = p.void.opacity(0.);
    let (bg, border, fg) = match tone {
        Tone::Primary | Tone::Select => (p.blue, p.blue, p.on_blue),
        Tone::Secondary => (p.chrome, p.hair, p.ink),
        Tone::Ghost => (clear, clear, p.ink2),
        Tone::Danger => (palette.urgent, palette.urgent, palette.on_urgent),
    };
    let face = Button::new(id)
        .relative()
        .h(px(control_height(&palette)))
        .px(px(if matches!(tone, Tone::Ghost) {
            10.
        } else {
            14.
        }))
        .flex_shrink_0()
        .gap(px(6.))
        .justify_center()
        .rounded(px(palette.shape.control_radius))
        .border_1()
        .border_color(border)
        .bg(bg)
        .text_color(fg)
        .text_size(theme::font(13.))
        .font_weight(FontWeight::MEDIUM)
        .styles(|styles| styles.disabled(|style| style.opacity(0.4)))
        .whitespace_nowrap();
    face.hover(move |style| match tone {
        Tone::Primary | Tone::Select => style.bg(theme::mix(p.blue, p.ink, 0.08)),
        Tone::Secondary => style.bg(p.row_hover).border_color(p.ink3),
        Tone::Ghost => style.bg(p.row_hover).text_color(p.ink),
        Tone::Danger => style.bg(theme::mix(palette.urgent, p.ink, 0.1)),
    })
    .active(move |style| match tone {
        Tone::Primary | Tone::Select => style.bg(theme::mix(p.blue, p.void, 0.14)),
        Tone::Secondary | Tone::Ghost => style.bg(p.row_hover),
        Tone::Danger => style.bg(theme::mix(palette.urgent, p.ink, 0.2)),
    })
}

/// Playdate 键帽按钮：圆角 8、2pt 丝印墨描边；次键为黄面键帽 + 4pt 墨黑厚度（BoxShadow 硬沿），
/// 主键 / 选中 / 危险键为「按下去」的整颗墨黑 + 黄字（无厚度）；幽灵键纯文字；禁用态 40%。
fn playdate_button(id: impl Into<ElementId>, palette: &Palette, tone: Tone) -> Button {
    let Some(pd) = palette.playdate else {
        return Button::new(id).h(px(control_height(palette)));
    };
    let height = control_height(palette);
    let clear = palette.canvas.opacity(0.);
    let pressed = matches!(tone, Tone::Primary | Tone::Select | Tone::Danger);
    let face = Button::new(id)
        .relative()
        .h(px(height))
        .px(px(if tone == Tone::Ghost { 10. } else { 13. }))
        .flex_shrink_0()
        .gap(px(6.))
        .justify_center()
        .rounded(px(palette.shape.control_radius))
        .border_2()
        .border_color(if pressed || tone != Tone::Ghost {
            pd.ink
        } else {
            clear
        })
        .bg(match tone {
            Tone::Ghost => clear,
            _ if pressed => pd.ink,
            _ => pd.body,
        })
        .text_color(tone.foreground(palette))
        .text_size(theme::font(13.))
        .font_weight(if pressed {
            FontWeight::SEMIBOLD
        } else {
            FontWeight::MEDIUM
        })
        .whitespace_nowrap()
        .when(!pressed && tone != Tone::Ghost, |this| {
            this.shadow(vec![
                BoxShadow::new(px(0.), px(4.), pd.ink).blur_radius(px(0.)),
            ])
        })
        .styles(|styles| styles.disabled(|style| style.opacity(0.4)));
    face.hover(move |style| match tone {
        Tone::Ghost => style.bg(pd.shade).text_color(pd.ink),
        Tone::Primary | Tone::Select | Tone::Danger => style.bg(pd.pixel),
        Tone::Secondary => style.bg(pd.shade),
    })
    .active(move |style| match tone {
        Tone::Ghost => style.bg(pd.shade),
        Tone::Primary | Tone::Select | Tone::Danger => style.bg(pd.ink),
        Tone::Secondary => style.bg(pd.shade).shadow(vec![]),
    })
}

/// Nomos 按钮：完整胶囊（圆角 999）；主行动 / 选中 = 蓝钢细框 + 蓝钢文字（蓝是线不是面），
/// 次级 = 发丝细框 + 墨字，幽灵 = 纯文字，危险 = 墨色细框（红永远是点，不写红字）；禁用态 40%。
fn nomos_button(id: impl Into<ElementId>, palette: &Palette, tone: Tone) -> Button {
    let Some(nomos) = palette.nomos else {
        unreachable!("nomos_button called without nomos palette");
    };
    let palette = *palette;
    let clear = palette.canvas.opacity(0.);
    let (border, fg) = match tone {
        Tone::Primary | Tone::Select => (nomos.blue, nomos.blue),
        Tone::Secondary => (nomos.rule, palette.ink),
        Tone::Ghost => (clear, palette.ink2),
        Tone::Danger => (palette.ink, palette.ink),
    };
    let face = Button::new(id)
        .relative()
        .h(px(control_height(&palette)))
        .px(px(if matches!(tone, Tone::Ghost) {
            10.
        } else {
            14.
        }))
        .flex_shrink_0()
        .gap(px(6.))
        .justify_center()
        .rounded(px(palette.shape.control_radius))
        .border_1()
        .border_color(border)
        .bg(clear)
        .text_color(fg)
        .text_size(theme::font(13.))
        .font_weight(match tone {
            Tone::Primary | Tone::Select => FontWeight::MEDIUM,
            _ => FontWeight::NORMAL,
        })
        .styles(|styles| styles.disabled(|style| style.opacity(0.4)))
        .whitespace_nowrap();
    face.hover(move |style| match tone {
        Tone::Primary | Tone::Select => style.bg(palette.hover),
        Tone::Secondary | Tone::Danger => style.bg(palette.hover).border_color(nomos.print),
        Tone::Ghost => style.bg(palette.hover).text_color(palette.ink),
    })
    .active(move |style| style.bg(palette.press))
}

/// 带图标与文字的按钮：图标在前、文字在后，图标可播放悬浮动效。
pub fn icon_text_button(
    id: impl Into<ElementId>,
    control: impl Into<SharedString>,
    icon: IconName,
    label: impl Into<SharedString>,
    palette: &Palette,
    tone: Tone,
    busy: bool,
) -> Button {
    let control: SharedString = control.into();
    let label: SharedString = label.into();
    let foreground = tone.foreground(palette);
    let leading = if busy {
        loading_spinner(&control, 14., foreground)
    } else {
        icon_motion::moving_icon(&control, icon, None, None)
    };
    button(id, palette, tone)
        .accessibility_label(label.clone())
        .child(leading)
        .child(div().whitespace_nowrap().child(label))
}

/// 给按钮套一层相对容器并覆盖悬浮探针：指针进入按钮时启动图标动效。
pub fn with_icon_probe(button: Button, control: impl Into<SharedString>) -> Div {
    let control: SharedString = control.into();
    div()
        .relative()
        .flex_shrink_0()
        .child(button)
        .child(icon_motion::icon_probe(&control))
}

/// 30×30 的幽灵图标按钮，图标可播放悬浮动效。
pub fn icon_button(
    control: impl Into<SharedString>,
    icon: IconName,
    palette: &Palette,
    tone: Tone,
) -> Button {
    let control: SharedString = control.into();
    let side = control_height(palette);
    button(control.clone(), palette, tone)
        .w(px(side))
        .px(px(0.))
        .child(icon_motion::moving_icon(&control, icon, None, None))
}

/// 工具栏上的图标工具按钮：加载时原地换成旋转指示器；`toggled` 为真时
/// 使用选中面（surface-2 + ink）。
pub fn tool_button(
    control: impl Into<SharedString>,
    palette: &Palette,
    icon: IconName,
    loading: bool,
    toggled: bool,
) -> Button {
    let control: SharedString = control.into();
    let palette = *palette;
    let side = control_height(&palette);
    let face = button(control.clone(), &palette, Tone::Ghost)
        .w(px(side))
        .px(px(0.))
        .when(toggled, |this| {
            if palette.amie.is_some() {
                this.bg(palette.surface1)
                    .border_color(palette.hairline)
                    .text_color(palette.ink)
            } else if palette.remarkable.is_some() {
                // 纸墨：当前工具为纸底细墨框 + 墨色图标，不铺彩色块。
                this.bg(palette.surface1)
                    .border_color(palette.hairline_strong)
                    .text_color(palette.ink)
            } else if palette.playdate.is_some() {
                // Playdate：当前工具 = 按下去的键帽（墨黑底 + 黄图标）。
                this.bg(palette.ink)
                    .border_color(palette.ink)
                    .text_color(palette.canvas)
            } else if palette.playstation.is_some() {
                // PlayStation：当前工具 = 白胶囊深字（控制中心选中项）。
                this.bg(palette.components.nav_selected_bg)
                    .border_color(palette.components.nav_selected_bg)
                    .text_color(palette.components.nav_selected_fg)
                    .opacity(1.)
            } else if palette.procreate.is_some() {
                // Procreate：当前工具 = 炭灰面板底 + 纸白图标，不额外铺蓝。
                this.bg(palette.surface2)
                    .border_color(palette.hairline)
                    .text_color(palette.ink)
            } else if let Some(ts) = palette.tailscale {
                // Tailscale：当前工具 = blue-50 浅底 + 蓝细框 + 蓝字（蓝只给可点 / 活跃态）。
                this.bg(ts.blue_wash)
                    .border_color(palette.accent.opacity(0.4))
                    .text_color(ts.blue_ink)
                    .opacity(1.)
            } else if palette.teenage.is_some() {
                // TE：当前工具键翻成墨色键，仅用黑白表达开关。
                this.bg(palette.ink)
                    .border_color(palette.ink)
                    .text_color(palette.canvas)
            } else if palette.nomos.is_some() {
                // Nomos：当前工具只把图标转成蓝钢指针色，不铺色块。
                this.border_color(palette.canvas.opacity(0.))
                    .text_color(palette.nomos.map_or(palette.ink, |skin| skin.blue))
            } else if palette.feishu.is_some() {
                // Feishu：当前视图按钮 = B50 浅蓝底 + 主蓝图标（无描边）。
                this.bg(palette.feishu.map_or(palette.hover, |skin| skin.blue_wash))
                    .border_color(palette.canvas.opacity(0.))
                    .text_color(palette.accent_ink)
            } else if palette.framework.is_some() {
                // Framework：已装槽位 = sheet 底 + ink 轮廓。
                this.bg(palette.surface1)
                    .border_color(palette.ink)
                    .text_color(palette.ink)
            } else if palette.figma.is_some() {
                // Figma UI3 当前工具：select 蓝底 + 白色图标（沿用按钮的 full 胶囊，即圆形）。
                this.bg(palette.accent)
                    .border_color(palette.accent)
                    .text_color(palette.on_accent)
            } else {
                this.bg(palette.surface2)
                    .border_color(palette.hairline)
                    .text_color(palette.ink)
            }
        });
    if loading {
        face.child(loading_spinner(&control, 14., palette.ink2))
    } else {
        face.child(icon_motion::moving_icon(&control, icon, None, None))
    }
}

/// 纯文本 tooltip：`div().tooltip(...)` 需要返回视图的闭包，这里统一包装。
pub fn text_tooltip(
    text: impl Into<SharedString>,
) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    let text: SharedString = text.into();
    move |window, cx| gpui_kit::component::tooltip::Tooltip::new(text.clone()).build(window, cx)
}

/// Apple 空气网格底：冰蓝（上）、暖银（左下）、薄荷（右下）三团极低对比的斜向光晕，
/// 让空气底有微弱色温变化，为玻璃控件提供可折射的底色（ΔL < 6）。
pub fn air_mesh(palette: &Palette) -> Div {
    let p = *palette;
    let stop = |color: Hsla, alpha: f32, at: f32| linear_color_stop(color.opacity(alpha), at);
    div()
        .absolute()
        .inset_0()
        .overflow_hidden()
        .child(div().absolute().inset_0().bg(linear_gradient(
            180.,
            stop(p.air_ice, 0.82, 0.),
            stop(p.air_ice, 0.0, 0.62),
        )))
        .child(div().absolute().inset_0().bg(linear_gradient(
            135.,
            stop(p.air_mint, 0.0, 0.42),
            stop(p.air_mint, 0.78, 1.),
        )))
        .child(div().absolute().inset_0().bg(linear_gradient(
            225.,
            stop(p.air_silver, 0.0, 0.42),
            stop(p.air_silver, 0.84, 1.),
        )))
}

/// Feishu 页面的晨雾光晕层：三团径向衰减的蓝 / 青 / 淡紫柔光，只做背景、不参与布局。
/// 放在根视图 `.absolute()` 层内并裁切，由页面容器确定尺寸。
pub fn feishu_aura(palette: &Palette) -> AnyElement {
    div()
        .absolute()
        .top_0()
        .left_0()
        .right_0()
        .h(px(420.))
        .overflow_hidden()
        .child(feishu_aura_canvas(palette, false))
        .into_any_element()
}

/// Feishu 文档封面：清透青蓝斜向渐变 + 光晕，硬边结束（下方不再渐隐成灰）。
pub fn feishu_cover_aura(palette: &Palette) -> AnyElement {
    let Some(feishu) = palette.feishu else {
        return div()
            .absolute()
            .inset_0()
            .bg(palette.surface2)
            .into_any_element();
    };
    div()
        .absolute()
        .inset_0()
        .overflow_hidden()
        .bg(linear_gradient(
            135.,
            linear_color_stop(feishu.blue_wash, 0.),
            linear_color_stop(feishu.teal_wash, 1.),
        ))
        .child(feishu_aura_canvas(palette, true))
        .into_any_element()
}

/// 用多圈低透明度同心圆模拟高斯模糊光晕。每圈透明度按 `1-(1-a)^(1/n)` 反推，
/// 让中心累计透明度等于令牌 alpha、边缘平滑衰减到 0；圆的直径按容器宽度比例计算。
fn feishu_aura_canvas(palette: &Palette, cover: bool) -> AnyElement {
    let Some(feishu) = palette.feishu else {
        return div().into_any_element();
    };
    let blobs: [(f32, f32, f32, Hsla); 3] = if cover {
        [
            (0.84, -0.08, 0.46, feishu.aura_blue),
            (0.12, 0.16, 0.40, feishu.aura_teal),
            (0.50, -0.28, 0.30, feishu.aura_lilac),
        ]
    } else {
        [
            (0.86, -0.06, 0.46, feishu.aura_blue),
            (0.10, 0.12, 0.38, feishu.aura_teal),
            (0.52, -0.22, 0.30, feishu.aura_lilac),
        ]
    };
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let width = f32::from(bounds.size.width);
            let height = f32::from(bounds.size.height);
            if width <= 0. || height <= 0. {
                return;
            }
            for (cx, cy, fraction, color) in blobs {
                let center = point(
                    bounds.left() + px(width * cx),
                    bounds.top() + px(width * cy),
                );
                let radius = width * fraction;
                let rings = 24u32;
                let base_alpha = color.a.clamp(0., 1.);
                let step = 1. - (1. - base_alpha).powf(1. / rings as f32);
                // 外层先画、内层后画：半径由大到小叠加出平滑的径向衰减。
                for ring in 0..rings {
                    let r = radius * (1. - ring as f32 / rings as f32);
                    if r <= 0.5 {
                        break;
                    }
                    let mut path = PathBuilder::fill();
                    push_circle(&mut path, center, px(r));
                    if let Ok(path) = path.build() {
                        window.paint_path(path, color.opacity(step));
                    }
                }
            }
        },
    )
    .absolute()
    .inset_0()
    .into_any_element()
}

/// Feishu 三色签名条：主蓝 / 青 / 深靛三段 24×3 圆头色条，只出现在页脚 / 分节。
pub fn feishu_brand_bar(palette: &Palette) -> Div {
    let Some(feishu) = palette.feishu else {
        return div();
    };
    let seg = |color: Hsla| div().w(px(8.)).h(px(3.)).rounded(px(1.5)).bg(color);
    div()
        .flex()
        .items_center()
        .gap(px(2.))
        .flex_shrink_0()
        .child(seg(feishu.primary))
        .child(seg(feishu.teal))
        .child(seg(feishu.indigo))
}

/// Feishu 标签色调：浅底 + 同色系深字，不描边、不用白字实心。
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FeishuTag {
    Blue,
    Teal,
    Orange,
    Purple,
    Red,
    Neutral,
}

fn feishu_tag_colors(palette: &Palette, tone: FeishuTag) -> (Hsla, Hsla) {
    let Some(feishu) = palette.feishu else {
        return (palette.surface2, palette.ink2);
    };
    match tone {
        FeishuTag::Blue => (feishu.blue_wash, feishu.primary),
        FeishuTag::Teal => (feishu.teal_wash, feishu.teal_ink),
        FeishuTag::Orange => (feishu.orange_wash, feishu.orange_ink),
        FeishuTag::Purple => (feishu.purple_wash, feishu.purple_ink),
        FeishuTag::Red => (feishu.red_wash, feishu.red_ink),
        FeishuTag::Neutral => (palette.surface2, palette.ink2),
    }
}

/// Feishu 标签：22px 高、圆角 4、12 Medium、浅底同色系深字。
pub fn feishu_tag_inner(
    palette: &Palette,
    tone: FeishuTag,
    icon: Option<IconName>,
    text: SharedString,
) -> AnyElement {
    let (bg, fg) = feishu_tag_colors(palette, tone);
    div()
        .h(px(22.))
        .px(px(7.))
        .flex()
        .items_center()
        .gap(px(4.))
        .flex_shrink_0()
        .rounded(px(palette.shape.chip_radius))
        .bg(bg)
        .text_size(theme::font(12.))
        .font_weight(FontWeight::MEDIUM)
        .line_height(relative(1.))
        .text_color(fg)
        .whitespace_nowrap()
        .when_some(icon, |this, icon| {
            this.child(Icon::new(icon).size(px(11.)).text_color(fg))
        })
        .child(text)
        .into_any_element()
}

pub fn feishu_tag(palette: &Palette, tone: FeishuTag, text: impl Into<SharedString>) -> AnyElement {
    feishu_tag_inner(palette, tone, None, text.into())
}

/// Feishu 状态标签：落后橙、最新青、领先蓝、异常红、检查中蓝、未知中性，均为浅底深字。
pub fn feishu_status_tag(
    palette: &Palette,
    kind: StatusKind,
    text: impl Into<SharedString>,
) -> AnyElement {
    let tone = match kind {
        StatusKind::Behind => FeishuTag::Orange,
        StatusKind::Ahead | StatusKind::Checking => FeishuTag::Blue,
        StatusKind::Latest | StatusKind::Synced => FeishuTag::Teal,
        StatusKind::Problem => FeishuTag::Red,
        StatusKind::Unknown => FeishuTag::Neutral,
    };
    let (bg, fg) = feishu_tag_colors(palette, tone);
    div()
        .h(px(22.))
        .px(px(7.))
        .flex()
        .items_center()
        .gap(px(5.))
        .flex_shrink_0()
        .rounded(px(palette.shape.chip_radius))
        .bg(bg)
        .text_size(theme::font(12.))
        .font_weight(FontWeight::MEDIUM)
        .line_height(relative(1.))
        .text_color(fg)
        .whitespace_nowrap()
        .child(dot(fg, 5.))
        .child(text.into())
        .into_any_element()
}

/// Feishu @提及胶囊：B100 浅蓝底 + 主蓝文字 + 全圆角，用于 Token / 作者引用。
pub fn feishu_mention(palette: &Palette, text: impl Into<SharedString>) -> AnyElement {
    let Some(feishu) = palette.feishu else {
        return div()
            .text_color(palette.ink2)
            .child(text.into())
            .into_any_element();
    };
    div()
        .h(px(20.))
        .px(px(7.))
        .flex()
        .items_center()
        .flex_shrink_0()
        .rounded_full()
        .bg(feishu.blue_tint)
        .text_size(theme::font(11.5))
        .font_weight(FontWeight::MEDIUM)
        .line_height(relative(1.))
        .text_color(feishu.primary)
        .whitespace_nowrap()
        .child(text.into())
        .into_any_element()
}

/// Feishu 高亮块（Callout）：B50 浅蓝底 + 圆角 8 + 左侧主蓝线性图标。
pub fn feishu_callout(
    palette: &Palette,
    icon: IconName,
    text: impl Into<SharedString>,
) -> AnyElement {
    let Some(feishu) = palette.feishu else {
        return div().child(text.into()).into_any_element();
    };
    div()
        .flex()
        .items_start()
        .gap(px(8.))
        .px(px(12.))
        .py(px(9.))
        .rounded(px(8.))
        .bg(feishu.blue_wash)
        .child(
            Icon::new(icon)
                .size(px(16.))
                .flex_shrink_0()
                .text_color(feishu.primary),
        )
        .child(
            div()
                .min_w(px(0.))
                .flex_1()
                .text_size(theme::font(13.))
                .line_height(relative(1.5))
                .text_color(palette.ink)
                .child(text.into()),
        )
        .into_any_element()
}

/// Feishu 彩色图标块：圆角 10 左右、浅底 + 同色系深字；按 index 稳定取蓝 / 青 / 橙 / 紫 / 靛 / 红。
pub fn feishu_tile(palette: &Palette, index: usize, icon: IconName, size: f32) -> AnyElement {
    let Some(feishu) = palette.feishu else {
        return row_icon(palette, icon, size, palette.ink3);
    };
    let tones = [
        (feishu.blue_wash, feishu.primary),
        (feishu.teal_wash, feishu.teal_ink),
        (feishu.orange_wash, feishu.orange_ink),
        (feishu.purple_wash, feishu.purple_ink),
        (feishu.blue_wash, feishu.indigo),
        (feishu.red_wash, feishu.red_ink),
    ];
    let (bg, fg) = tones[index % tones.len()];
    div()
        .size(px(size))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px((size * 0.28).round().clamp(6., 12.)))
        .bg(bg)
        .child(
            Icon::new(icon)
                .size(px((size * 0.5).round()))
                .text_color(fg),
        )
        .into_any_element()
}

/// TE 按键的下沿：1.5pt 深一档阴影，不画描边、不做投影。
pub fn teenage_key_edge(edge: Hsla, height: f32) -> BoxShadow {
    BoxShadow::new(px(0.), px(height), edge).blur_radius(px(0.))
}

/// TE 键面色：白键只上机身条，白页上的灰键用 `Grey`。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TeenageKey {
    White,
    Grey,
    Orange,
}

/// TE 带文字按键：8pt 圆角方键 + 1.5pt 下沿；白键 / 灰键 / 橙色信号键，禁用态 40%。
pub fn teenage_key_button(
    id: impl Into<ElementId>,
    control: impl Into<SharedString>,
    icon: Option<IconName>,
    label: impl Into<SharedString>,
    palette: &Palette,
    face: TeenageKey,
    busy: bool,
) -> Button {
    teenage_key(
        id,
        control.into(),
        icon,
        Some(label.into()),
        palette,
        face,
        busy,
    )
}

/// TE 正方形按键：只放一个图标，用于橙色主操作键。
pub fn teenage_square_key(
    id: impl Into<ElementId>,
    control: impl Into<SharedString>,
    icon: IconName,
    palette: &Palette,
    face: TeenageKey,
    busy: bool,
) -> Button {
    teenage_key(id, control.into(), Some(icon), None, palette, face, busy)
}

fn teenage_key(
    id: impl Into<ElementId>,
    control: SharedString,
    icon: Option<IconName>,
    label: Option<SharedString>,
    palette: &Palette,
    face: TeenageKey,
    busy: bool,
) -> Button {
    let Some(teenage) = palette.teenage else {
        return button(id, palette, Tone::Secondary);
    };
    let height = control_height(palette);
    let (bg, fg, edge, hover_bg, active_bg) = match face {
        TeenageKey::White => (
            teenage.key_white,
            palette.ink,
            teenage.key_edge,
            theme::mix(teenage.key_white, palette.ink, 0.05),
            palette.control,
        ),
        TeenageKey::Grey => (
            teenage.key,
            palette.ink,
            teenage.key_edge,
            palette.control_hover,
            palette.press,
        ),
        TeenageKey::Orange => (
            teenage.orange,
            palette.on_action,
            teenage.orange_ink,
            palette.action_hover,
            palette.action_active,
        ),
    };
    let foreground = fg;
    let leading = if busy {
        loading_spinner(&control, 14., foreground).into_any_element()
    } else if let Some(icon) = icon {
        icon_motion::moving_icon(&control, icon, Some(foreground), None).into_any_element()
    } else {
        div().into_any_element()
    };
    let mut key = Button::new(id)
        .relative()
        .h(px(height))
        .flex_shrink_0()
        .gap(px(6.))
        .justify_center()
        .rounded(px(palette.shape.control_radius))
        .bg(bg)
        .text_color(fg)
        .text_size(theme::font(13.))
        .font_weight(FontWeight::LIGHT)
        .whitespace_nowrap()
        .shadow(vec![teenage_key_edge(edge, 1.5)])
        .styles(|styles| styles.disabled(|style| style.opacity(0.4)))
        .hover(move |style| style.bg(hover_bg))
        .active(move |style| style.bg(active_bg));
    if let Some(label) = &label {
        key = key.px(px(12.)).accessibility_label(label.clone());
    } else {
        key = key
            .w(px(height))
            .px(px(0.))
            .accessibility_label(control.clone());
    }
    if icon.is_some() || busy {
        key = key.child(leading);
    }
    if let Some(label) = label {
        key = key.child(div().whitespace_nowrap().child(label));
    }
    key
}

/// TE 普通按钮：白页上灰键面（body）、墨色选中键、橙色主键 / 红色危险键，统一 8pt 圆角 + 下沿。
fn teenage_button(id: impl Into<ElementId>, palette: &Palette, tone: Tone) -> Button {
    let Some(teenage) = palette.teenage else {
        return Button::new(id).h(px(control_height(palette)));
    };
    let height = control_height(palette);
    let clear = palette.canvas.opacity(0.);
    let (bg, fg, edge, hover_bg, active_bg) = match tone {
        Tone::Primary => (
            teenage.orange,
            palette.on_action,
            teenage.orange_ink,
            palette.action_hover,
            palette.action_active,
        ),
        Tone::Secondary => (
            teenage.key,
            palette.ink,
            teenage.key_edge,
            palette.control_hover,
            palette.press,
        ),
        Tone::Select => (
            palette.ink,
            palette.on_accent,
            palette.hairline_strong,
            palette.ink2,
            palette.ink2,
        ),
        Tone::Ghost => (clear, palette.ink2, clear, teenage.body, palette.press),
        Tone::Danger => (
            teenage.red,
            palette.on_urgent,
            palette.urgent.opacity(0.7),
            palette.urgent.opacity(0.88),
            palette.urgent.opacity(0.76),
        ),
    };
    Button::new(id)
        .relative()
        .h(px(height))
        .px(px(if tone == Tone::Ghost { 10. } else { 12. }))
        .flex_shrink_0()
        .gap(px(6.))
        .justify_center()
        .rounded(px(palette.shape.control_radius))
        .bg(bg)
        .text_color(fg)
        .text_size(theme::font(13.))
        .font_weight(FontWeight::LIGHT)
        .whitespace_nowrap()
        .when(tone != Tone::Ghost, |this| {
            this.shadow(vec![teenage_key_edge(edge, 1.5)])
        })
        .styles(|styles| styles.disabled(|style| style.opacity(0.4)))
        .hover(move |style| style.bg(hover_bg))
        .active(move |style| style.bg(active_bg))
}

/// TE 状态小圆点语义色：落后橙、领先蓝、最新绿、异常红、检查黄、未知灰。
pub fn teenage_status_color(palette: &Palette, kind: StatusKind) -> Hsla {
    let Some(teenage) = palette.teenage else {
        return palette.status(kind);
    };
    match kind {
        StatusKind::Behind => teenage.orange,
        StatusKind::Ahead => teenage.blue,
        StatusKind::Latest | StatusKind::Synced => teenage.green,
        StatusKind::Problem => teenage.red,
        StatusKind::Checking => teenage.yellow,
        StatusKind::Unknown => palette.ink3,
    }
}

/// TE 点阵柱状图：每根柱由 3pt 方点组成，未亮点 7% 白，亮起为屏幕白 / 强调柱橙。
/// `values` 按最大值归一化到 `rows` 行；`labels` 与列一一对应（小写，屏幕内等宽字）。
#[allow(clippy::too_many_arguments)]
pub fn teenage_dot_bars(
    palette: &Palette,
    values: &[f32],
    labels: &[&str],
    highlight: Option<usize>,
    rows: usize,
    dot: f32,
    gap: f32,
    bar_gap: f32,
) -> AnyElement {
    let Some(teenage) = palette.teenage else {
        return div().into_any_element();
    };
    let max = values.iter().copied().fold(0.0_f32, f32::max);
    let chart_h = rows as f32 * dot + rows.saturating_sub(1) as f32 * gap;
    let mut columns = Vec::with_capacity(values.len());
    for (index, value) in values.iter().enumerate() {
        let lit = if max <= 0. || *value <= 0. {
            0
        } else {
            ((value / max) * rows as f32).ceil().clamp(1., rows as f32) as usize
        };
        let lit_color = if highlight == Some(index) {
            teenage.orange
        } else {
            teenage.screen_ink
        };
        let mut chart = div()
            .h(px(chart_h))
            .flex()
            .flex_col()
            .gap(px(gap))
            .flex_shrink_0();
        for row in 0..rows {
            let on = row >= rows - lit;
            chart = chart.child(div().size(px(dot)).flex_shrink_0().bg(if on {
                lit_color
            } else {
                teenage.screen_off
            }));
        }
        let label = labels.get(index).copied().unwrap_or("");
        columns.push(
            div()
                .flex()
                .flex_col()
                .items_center()
                .gap(px(4.))
                .flex_shrink_0()
                .child(chart)
                .child(
                    div()
                        .font_family(theme::mono())
                        .text_size(theme::font(8.5))
                        .line_height(relative(1.))
                        .text_color(if highlight == Some(index) {
                            teenage.orange
                        } else {
                            teenage.screen_dim
                        })
                        .child(label.to_owned()),
                )
                .into_any_element(),
        );
    }
    div()
        .flex()
        .items_end()
        .gap(px(bar_gap))
        .flex_shrink_0()
        .children(columns)
        .into_any_element()
}

/// TE 参数条：四格固定蓝 / 绿 / 白 / 橙编码器，每格 = 小圆点 + 小写标签 + 等宽数值。
/// 参数条不画分隔线；橙格标签随屏上的橙色声明一起亮起。
pub fn teenage_encoder_strip(palette: &Palette, cells: [(&str, String); 4]) -> Div {
    let Some(teenage) = palette.teenage else {
        return div();
    };
    let dots = [
        teenage.blue,
        teenage.green,
        teenage.screen_ink,
        teenage.orange,
    ];
    div()
        .flex()
        .items_start()
        .gap(px(6.))
        .w_full()
        .children(
            cells
                .into_iter()
                .enumerate()
                .map(|(index, (label, value))| {
                    let is_orange = index == 3;
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .flex()
                        .flex_col()
                        .gap(px(3.))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(5.))
                                .child(dot(dots[index], 6.))
                                .child(
                                    div()
                                        .min_w(px(0.))
                                        .overflow_hidden()
                                        .whitespace_nowrap()
                                        .text_ellipsis()
                                        .text_size(theme::font(10.5))
                                        .line_height(relative(1.))
                                        .text_color(if is_orange {
                                            teenage.orange
                                        } else {
                                            teenage.screen_dim
                                        })
                                        .child(label.to_owned()),
                                ),
                        )
                        .child(
                            div()
                                .font_family(theme::mono())
                                .text_size(theme::font(11.5))
                                .line_height(relative(1.1))
                                .text_color(teenage.screen_ink)
                                .whitespace_nowrap()
                                .child(value),
                        )
                        .into_any_element()
                }),
        )
}

/// TE 旋钮读数：圆形刻度 270°，指针角度按 log(1 + value) / log(1 + max) 定位；
/// 离群值（当前项）指针为橙色，其余为墨色。
pub fn teenage_knob(palette: &Palette, value: f32, max: f32, hot: bool, size: f32) -> AnyElement {
    let ink = palette.ink;
    let tick = palette.ink3;
    let orange = palette.teenage.map_or(palette.accent, |skin| skin.orange);
    let t = if max <= 0. || value <= 0. {
        0.0_f32
    } else {
        ((1. + value).ln() / (1. + max).ln()).clamp(0., 1.)
    };
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let width = f32::from(bounds.size.width);
            let height = f32::from(bounds.size.height);
            let side = width.min(height);
            if side <= 2. {
                return;
            }
            let center = point(
                bounds.left() + px(width / 2.),
                bounds.top() + px(height / 2.),
            );
            let radius = side * 0.38;
            let start = 135.0_f32.to_radians();
            let sweep = 270.0_f32.to_radians();
            let point_at = |angle: f32, r: f32| {
                point(
                    center.x + px(r * angle.cos()),
                    center.y + px(r * angle.sin()),
                )
            };
            // 270° 圆弧刻度：细环 + 7 根短刻度。
            let mut path = PathBuilder::stroke(px(1.));
            for step in 0..=28 {
                let angle = start + sweep * step as f32 / 28.;
                let p = point_at(angle, radius);
                if step == 0 {
                    path.move_to(p);
                } else {
                    path.line_to(p);
                }
            }
            if let Ok(path) = path.build() {
                window.paint_path(path, tick.opacity(0.75));
            }
            let mut ticks = PathBuilder::stroke(px(1.));
            for step in 0..=6 {
                let angle = start + sweep * step as f32 / 6.;
                ticks.move_to(point_at(angle, radius - 2.2));
                ticks.line_to(point_at(angle, radius + 1.6));
            }
            if let Ok(path) = ticks.build() {
                window.paint_path(path, tick.opacity(0.65));
            }
            let needle_angle = start + sweep * t;
            let color = if hot { orange } else { ink };
            let mut needle = PathBuilder::stroke(px(if hot { 1.6 } else { 1.3 }));
            needle.move_to(center);
            needle.line_to(point_at(needle_angle, radius * 0.68));
            if let Ok(path) = needle.build() {
                window.paint_path(path, color);
            }
            let mut hub = PathBuilder::fill();
            push_circle(&mut hub, center, px((side * 0.09).max(1.5)));
            if let Ok(path) = hub.build() {
                window.paint_path(path, color);
            }
        },
    )
    .size(px(size))
    .flex_shrink_0()
    .into_any_element()
}

/// TE 页头：`ST–1` 型号 + 小写页名 + 右侧日期；下方超细巨型数字 / 标题、元信息与动作键。
fn teenage_page_header(
    palette: &Palette,
    eyebrow: &str,
    title: SharedString,
    count: Option<usize>,
    meta: SharedString,
    actions: impl IntoElement,
) -> AnyElement {
    let word = match eyebrow {
        "REPOSITORIES" => "repos",
        "TOKENS" => "tokens",
        "SETTINGS" => "settings",
        _ => "system",
    };
    let now = time::OffsetDateTime::now_utc();
    let date = format!("{:02}月{:02}日", now.month() as u8, now.day());
    let model_line = div()
        .flex()
        .items_center()
        .justify_between()
        .pb(px(8.))
        .child(
            div()
                .flex()
                .items_baseline()
                .gap(px(6.))
                .child(
                    div()
                        .whitespace_nowrap()
                        .text_size(theme::font(12.))
                        .font_weight(FontWeight::NORMAL)
                        .line_height(relative(1.2))
                        .text_color(palette.ink)
                        .child("ST–1"),
                )
                .child(
                    div()
                        .whitespace_nowrap()
                        .text_size(theme::font(11.))
                        .font_weight(FontWeight::LIGHT)
                        .line_height(relative(1.2))
                        .text_color(palette.ink2)
                        .child(word),
                ),
        )
        .child(
            div()
                .whitespace_nowrap()
                .text_size(theme::font(10.5))
                .font_weight(FontWeight::LIGHT)
                .text_color(palette.ink3)
                .child(date),
        );
    let main = if let Some(count) = count {
        div()
            .min_w(px(0.))
            .flex()
            .items_end()
            .gap(px(14.))
            .child(
                div()
                    .flex_shrink_0()
                    .font_family(theme::display())
                    .text_size(theme::font(52.))
                    .font_weight(FontWeight::THIN)
                    .line_height(relative(0.9))
                    .text_color(palette.ink)
                    .child(count.to_string()),
            )
            .child(
                div()
                    .min_w(px(0.))
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .pb(px(3.))
                    .child(
                        div()
                            .whitespace_nowrap()
                            .text_size(theme::font(20.))
                            .font_weight(FontWeight::LIGHT)
                            .line_height(relative(1.05))
                            .text_color(palette.ink)
                            .child(word),
                    )
                    .child(
                        div()
                            .whitespace_nowrap()
                            .text_size(theme::font(12.))
                            .font_weight(FontWeight::LIGHT)
                            .line_height(relative(1.3))
                            .text_color(palette.ink2)
                            .child(title.clone()),
                    )
                    .child(
                        div()
                            .min_w(px(0.))
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_ellipsis()
                            .text_size(theme::font(12.))
                            .font_weight(FontWeight::LIGHT)
                            .line_height(relative(1.35))
                            .text_color(palette.ink3)
                            .child(meta),
                    ),
            )
    } else {
        div()
            .min_w(px(0.))
            .flex()
            .items_end()
            .gap(px(14.))
            .child(
                div()
                    .flex_shrink_0()
                    .whitespace_nowrap()
                    .font_family(theme::display())
                    .text_size(theme::font(palette.typography.page_title_size))
                    .font_weight(palette.weight(palette.typography.page_title_weight))
                    .line_height(relative(1.02))
                    .text_color(palette.ink)
                    .child(title),
            )
            .child(
                div()
                    .min_w(px(0.))
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .pb(px(4.))
                    .child(
                        div()
                            .whitespace_nowrap()
                            .text_size(theme::font(14.))
                            .font_weight(FontWeight::LIGHT)
                            .line_height(relative(1.1))
                            .text_color(palette.ink2)
                            .child(word),
                    )
                    .child(
                        div()
                            .min_w(px(0.))
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_ellipsis()
                            .text_size(theme::font(12.))
                            .font_weight(FontWeight::LIGHT)
                            .line_height(relative(1.35))
                            .text_color(palette.ink3)
                            .child(meta),
                    ),
            )
    };
    div()
        .flex_shrink_0()
        .flex()
        .flex_col()
        .pb(px(12.))
        .border_b_1()
        .border_color(palette.hairline)
        .child(model_line)
        .child(
            div()
                .flex()
                .items_end()
                .gap(px(16.))
                .child(main)
                .child(div().flex_1())
                .child(div().flex_shrink_0().pb(px(4.)).child(actions)),
        )
        .into_any_element()
}

/// TE 空态 / 加载态：黑色小屏 + 点阵柱 + Thin 标题 + 说明 + 可选按键。
fn teenage_state(
    palette: &Palette,
    leading: Option<IconName>,
    title: SharedString,
    hint: SharedString,
    action: Option<AnyElement>,
    loading: bool,
) -> AnyElement {
    let Some(teenage) = palette.teenage else {
        return div().into_any_element();
    };
    let screen = div()
        .w(px(264.))
        .h(px(116.))
        .flex_shrink_0()
        .rounded(px(10.))
        .bg(teenage.screen)
        .px(px(14.))
        .py(px(11.))
        .flex()
        .flex_col()
        .justify_between()
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .font_family(theme::mono())
                .text_size(theme::font(9.5))
                .line_height(relative(1.))
                .text_color(teenage.screen_dim)
                .child(if loading { "loading…" } else { "ready" })
                .child("ST–1"),
        )
        .child(
            div()
                .flex()
                .items_end()
                .justify_between()
                .child(if loading {
                    loading_spinner("page-loading", 26., teenage.screen_ink).into_any_element()
                } else if let Some(icon) = leading {
                    div()
                        .size(px(34.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(8.))
                        .border_1()
                        .border_color(teenage.screen_off)
                        .child(Icon::new(icon).size(px(18.)).text_color(teenage.screen_ink))
                        .into_any_element()
                } else {
                    div().into_any_element()
                })
                .child(teenage_dot_bars(
                    palette,
                    &[0.35, 0.62, 0.48, 0.9, 0.55, 0.28],
                    &["a", "b", "c", "d", "e", "f"],
                    Some(3),
                    7,
                    3.,
                    2.,
                    5.,
                )),
        );
    div()
        .size_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(10.))
        .child(screen)
        .child(
            div()
                .pt(px(2.))
                .font_family(theme::display())
                .text_size(theme::font(palette.typography.empty_title_size))
                .font_weight(palette.weight(palette.typography.empty_title_weight))
                .line_height(relative(1.2))
                .text_color(palette.ink)
                .child(title),
        )
        .child(
            div()
                .max_w(px(380.))
                .text_center()
                .text_size(theme::font(13.))
                .font_weight(FontWeight::LIGHT)
                .line_height(relative(1.55))
                .text_color(palette.ink2)
                .child(hint),
        )
        .when_some(action, |this, action| {
            this.child(div().mt(px(4.)).child(action))
        })
        .into_any_element()
}

/// TE 分段：无轨道 / 无胶囊，小写细字标签 + 当前项下 4pt 橙色 LED 点。
/// TE 分段没有图标，任何宽度下都保留文字标签；计数只进 tooltip，不挤占标签行。
fn teenage_segmented(
    control: SharedString,
    palette: &Palette,
    _style: SegmentStyle,
    segments: Vec<Segment>,
) -> AnyElement {
    let orange = palette.teenage.map_or(palette.accent, |skin| skin.orange);
    let mut track = div()
        .id(SharedString::from(format!("segmented:{control}")))
        .flex()
        .items_center()
        .gap(px(2.))
        .flex_shrink_0();
    for segment in segments {
        let Segment {
            id,
            label,
            icon: _,
            symbol: _,
            count,
            selected,
            on_click,
        } = segment;
        let text = label.to_string().to_ascii_lowercase();
        let chosen = selected;
        let tip: SharedString = match count {
            Some(count) => format!("{text} {count}").into(),
            None => text.clone().into(),
        };
        let mut option = div()
            .id(id)
            .relative()
            .h(px(30.))
            .flex_shrink_0()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(2.))
            .px(px(8.))
            .rounded(px(palette.shape.control_radius))
            .cursor_pointer()
            .whitespace_nowrap()
            .text_size(theme::font(13.))
            .font_weight(FontWeight::LIGHT)
            .text_color(if chosen { palette.ink } else { palette.ink2 })
            .when(!chosen, |this| {
                this.hover(move |style| style.bg(palette.hover).text_color(palette.ink))
            })
            .tooltip(text_tooltip(tip))
            .on_click(move |event, window, cx| {
                if let Some(handler) = &on_click {
                    handler(event, window, cx);
                }
            });
        option = option.child(div().flex().items_baseline().gap(px(4.)).child(text));
        option = option.child(div().size(px(4.)).rounded_full().bg(if chosen {
            orange
        } else {
            palette.canvas.opacity(0.)
        }));
        track = track.child(option);
    }
    track.into_any_element()
}

/// 数据面板（surface-1 + 14px 圆角 + hairline 描边）。
pub fn panel(palette: &Palette) -> Div {
    div()
        .rounded(px(palette.shape.panel_radius))
        .border_1()
        .border_color(palette.hairline)
        .bg(palette.surface1)
}

pub fn dot(color: Hsla, size: f32) -> Div {
    div()
        .w(px(size))
        .h(px(size))
        .rounded_full()
        .bg(color)
        .flex_shrink_0()
}

/// 列表行左侧图标块：28px、7px 圆角、surface-2 底 + hairline 描边（Linear 列表行图标）。
/// Figma 皮肤为中性 board 方块、圆角 = 边长 × 0.25、无描边。
pub fn row_icon(palette: &Palette, icon: IconName, size: f32, icon_color: Hsla) -> AnyElement {
    if palette.remarkable.is_some() {
        // 墨水屏灰阶线性图标：无底框、无彩色块，直接印在纸上。
        return div()
            .size(px(size))
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .child(
                Icon::new(icon)
                    .size(px((size * 0.56).round().max(13.)))
                    .text_color(icon_color),
            )
            .into_any_element();
    }
    if palette.teenage.is_some() {
        // TE 产品图标框：机身灰底 + 0.5pt 发丝线 + 8pt 圆角，白图标不会再消失在白页上。
        return div()
            .size(px(size))
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .rounded(px((size * 0.28).round().clamp(5., 8.)))
            .border_1()
            .border_color(palette.hairline)
            .bg(palette.control)
            .child(
                Icon::new(icon)
                    .size(px((size * 0.5).round()))
                    .text_color(icon_color),
            )
            .into_any_element();
    }
    if let Some(feishu) = palette.feishu {
        // Feishu 图标块：浅蓝底、圆角约 10、无描边。
        return div()
            .size(px(size))
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .rounded(px((size * 0.28).round().clamp(6., 12.)))
            .bg(feishu.blue_wash)
            .child(
                Icon::new(icon)
                    .size(px((size * 0.5).round()))
                    .text_color(icon_color),
            )
            .into_any_element();
    }
    if palette.framework.is_some() {
        // Framework 模块卡：槽位/模块圆角、well 底 + 1pt 轮廓，平涂无高光。
        return div()
            .size(px(size))
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .rounded(px((size * 0.25).round().clamp(4., 8.)))
            .border_1()
            .border_color(palette.hairline_strong)
            .bg(palette.surface2)
            .child(
                Icon::new(icon)
                    .size(px((size * 0.5).round()))
                    .text_color(icon_color),
            )
            .into_any_element();
    }
    if palette.figma.is_some() {
        return div()
            .size(px(size))
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(size * 0.25))
            .bg(palette.surface2)
            .child(
                Icon::new(icon)
                    .size(px((size * 0.5).round()))
                    .text_color(icon_color),
            )
            .into_any_element();
    }
    div()
        .size(px(size))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(palette.shape.row_icon_radius))
        .border_1()
        .border_color(palette.hairline)
        .bg(palette.surface2)
        .child(
            Icon::new(icon)
                .size(px((size * 0.5).round()))
                .text_color(icon_color),
        )
        .into_any_element()
}

/// Figma 产品图标块：浅色圆角方块（圆角 = 边长 × 0.25）+ 同色系饱和图形。
/// 按 `index % 7` 稳定取蓝 / 紫 / 粉 / 绿 / 橙 / 靛 / 石板七组；其他皮肤回退中性图标块。
pub fn tile_icon(palette: &Palette, index: usize, icon: IconName, size: f32) -> AnyElement {
    if palette.teenage.is_some() {
        return row_icon(palette, icon, size, palette.ink2);
    }
    if palette.feishu.is_some() {
        return feishu_tile(palette, index, icon, size);
    }
    let Some(figma) = palette.figma else {
        return row_icon(palette, icon, size, palette.ink3);
    };
    let (bg, fg) = figma.tile(index);
    div()
        .size(px(size))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px((size * 0.25).round()))
        .bg(bg)
        .child(
            Icon::new(icon)
                .size(px((size * 0.55).round()))
                .text_color(fg),
        )
        .into_any_element()
}

/// Figma 画布点阵：`board` 底上 16pt 间距的 1.2pt 圆点，铺满父容器。
pub fn figma_dots(palette: &Palette) -> AnyElement {
    let color = palette.figma.map_or(palette.ink3, |figma| figma.dot);
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let width = f32::from(bounds.size.width);
            let height = f32::from(bounds.size.height);
            let mut path = PathBuilder::fill();
            let mut y = 8.0_f32;
            while y < height {
                let mut x = 8.0_f32;
                while x < width {
                    push_circle(
                        &mut path,
                        point(bounds.left() + px(x), bounds.top() + px(y)),
                        px(1.2),
                    );
                    x += 16.0;
                }
                y += 16.0;
            }
            if let Ok(path) = path.build() {
                window.paint_path(path, color);
            }
        },
    )
    .absolute()
    .inset_0()
    .into_any_element()
}

/// Framework 图纸点阵：8pt 间距、1pt 圆点的 `grid` 色点阵，只铺在「图」面板里。
pub fn framework_dots(palette: &Palette) -> AnyElement {
    let color = palette.hairline;
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let width = f32::from(bounds.size.width);
            let height = f32::from(bounds.size.height);
            let mut path = PathBuilder::fill();
            let mut y = 8.0_f32;
            while y < height {
                let mut x = 8.0_f32;
                while x < width {
                    push_circle(
                        &mut path,
                        point(bounds.left() + px(x), bounds.top() + px(y)),
                        px(1.),
                    );
                    x += 8.0;
                }
                y += 8.0;
            }
            if let Ok(path) = path.build() {
                window.paint_path(path, color);
            }
        },
    )
    .absolute()
    .inset_0()
    .into_any_element()
}

/// Framework 空槽斜线阴影：45°、间距 5pt 的 `line` 色细线，铺满父容器。
pub fn framework_hatch(palette: &Palette) -> AnyElement {
    let color = palette.hairline_strong;
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let width = f32::from(bounds.size.width);
            let height = f32::from(bounds.size.height);
            let mut path = PathBuilder::stroke(px(1.));
            let mut x = -height;
            while x < width {
                path.move_to(point(bounds.left() + px(x), bounds.top() + px(height)));
                path.line_to(point(bounds.left() + px(x + height), bounds.top() + px(0.)));
                x += 5.0;
            }
            if let Ok(path) = path.build() {
                window.paint_path(path, color);
            }
        },
    )
    .absolute()
    .inset_0()
    .into_any_element()
}

/// Framework 状态符号：语义色只有 ok 一个——最新/已同步为 ok 圆点，落后为 ink 圆点，
/// 领先为空心环，异常为 ink 告警（无红色），检查中为静默旋转环，未知为 mute 空心点。
pub fn framework_status_symbol(palette: &Palette, kind: StatusKind, size: f32) -> AnyElement {
    let framework = palette.framework;
    let ok = framework.map_or(palette.ok, |skin| skin.ok);
    let body: AnyElement = match kind {
        StatusKind::Latest | StatusKind::Synced => dot(ok, 6.).into_any_element(),
        StatusKind::Behind => dot(palette.ink, 6.).into_any_element(),
        StatusKind::Ahead => div()
            .size(px((size * 0.62).max(8.)))
            .rounded_full()
            .border_1()
            .border_color(palette.ink2)
            .into_any_element(),
        StatusKind::Problem => Icon::new(IconName::TriangleAlert)
            .size(px(size))
            .text_color(palette.ink)
            .into_any_element(),
        StatusKind::Checking => Icon::new(IconName::LoaderCircle)
            .size(px(size))
            .text_color(palette.ink2)
            .into_any_element(),
        StatusKind::Unknown => div()
            .size(px(6.))
            .rounded_full()
            .border_1()
            .border_color(palette.ink3)
            .into_any_element(),
    };
    div()
        .size(px(size))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .child(body)
        .into_any_element()
}

/// Framework 图签：mono 9.5 的 `DWG / PCS / REV` 小表格，让一张面板成为「图纸」。
pub fn framework_title_tag(palette: &Palette, code: &str, count: Option<usize>) -> AnyElement {
    let cell = |label: &str, value: String| {
        div()
            .h(px(24.))
            .px(px(8.))
            .flex()
            .items_center()
            .gap(px(5.))
            .child(
                div()
                    .font_family(theme::mono())
                    .text_size(theme::font(9.))
                    .line_height(relative(1.))
                    .text_color(palette.ink3)
                    .child(label.to_owned()),
            )
            .child(
                div()
                    .font_family(theme::mono())
                    .text_size(theme::font(10.5))
                    .line_height(relative(1.))
                    .text_color(palette.ink2)
                    .child(value),
            )
    };
    let mut tag = div()
        .flex()
        .flex_shrink_0()
        .items_center()
        .rounded(px(palette.shape.chip_radius))
        .border_1()
        .border_color(palette.hairline)
        .bg(palette.surface1)
        .overflow_hidden()
        .child(cell("DWG", code.to_owned()));
    if let Some(count) = count {
        tag = tag.child(
            div()
                .border_l_1()
                .border_color(palette.hairline)
                .child(cell("PCS", format!("{count:02}"))),
        );
    }
    tag.child(
        div()
            .border_l_1()
            .border_color(palette.hairline)
            .child(cell("REV", "1.0".to_owned())),
    )
    .into_any_element()
}

/// 详情页属性 chip：默认皮肤高 26、radius 6、hairline 描边；Apple 皮肤为 tile 胶囊。
pub fn chip(
    palette: &Palette,
    icon: Option<IconName>,
    text: impl Into<SharedString>,
) -> AnyElement {
    if palette.amie.is_some() {
        // Amie 小标签：白底发丝线胶囊，灰字，不铺粉彩。
        return div()
            .h(px(24.))
            .px(px(10.))
            .flex()
            .items_center()
            .gap(px(5.))
            .flex_shrink_0()
            .rounded(px(999.))
            .border_1()
            .border_color(palette.hairline)
            .bg(palette.surface1)
            .text_size(theme::font(12.))
            .line_height(relative(1.))
            .text_color(palette.ink2)
            .whitespace_nowrap()
            .when_some(icon, |this, icon| {
                this.child(Icon::new(icon).size(px(12.)).text_color(palette.ink2))
            })
            .child(text.into())
            .into_any_element();
    }
    if palette.remarkable.is_some() {
        // 纸墨小标签：不做胶囊底，只排石墨灰小字（可选 11px 灰阶图标）。
        return div()
            .h(px(22.))
            .flex()
            .items_center()
            .gap(px(4.))
            .flex_shrink_0()
            .text_size(theme::font(12.))
            .line_height(relative(1.2))
            .text_color(palette.ink2)
            .whitespace_nowrap()
            .when_some(icon, |this, icon| {
                this.child(Icon::new(icon).size(px(11.)).text_color(palette.ink3))
            })
            .child(text.into())
            .into_any_element();
    }
    if let Some(monzo) = palette.monzo {
        // Monzo 小标签：海军蓝 8% 淡胶囊底 + 深海军蓝 Medium 小字，无描边。
        return div()
            .h(px(26.))
            .px(px(11.))
            .flex()
            .items_center()
            .gap(px(5.))
            .flex_shrink_0()
            .rounded(px(999.))
            .bg(monzo.glass_pill)
            .font_family(crate::ui::monzo::sans())
            .text_size(theme::font(12.))
            .font_weight(FontWeight::MEDIUM)
            .line_height(relative(1.))
            .text_color(palette.components.nav_selected_fg)
            .whitespace_nowrap()
            .when_some(icon, |this, icon| {
                this.child(
                    Icon::new(icon)
                        .size(px(12.))
                        .text_color(palette.components.nav_selected_fg),
                )
            })
            .child(text.into())
            .into_any_element();
    }
    if let Some(ps) = palette.playstation {
        // PlayStation 小标签：玻璃胶囊 + 受光细边 + Mist 字。
        return div()
            .h(px(26.))
            .px(px(10.))
            .flex()
            .items_center()
            .gap(px(5.))
            .flex_shrink_0()
            .rounded(px(999.))
            .border_1()
            .border_color(ps.glass_rim)
            .bg(ps.glass)
            .font_family(crate::ui::playstation::sans())
            .text_size(theme::font(11.5))
            .line_height(relative(1.))
            .text_color(ps.mist)
            .whitespace_nowrap()
            .when_some(icon, |this, icon| {
                this.child(Icon::new(icon).size(px(12.)).text_color(ps.white))
            })
            .child(text.into())
            .into_any_element();
    }
    let glass = palette.glass_effect;
    if palette.ikea.is_some() {
        // IKEA 标签：胶囊细框（1px line）+ 白纸底，12 号墨二文字。
        return div()
            .h(px(26.))
            .px(px(10.))
            .flex()
            .items_center()
            .gap(px(4.))
            .flex_shrink_0()
            .rounded(px(palette.shape.chip_radius))
            .border_1()
            .border_color(palette.ikea.map_or(palette.hairline, |skin| skin.line))
            .bg(palette.surface1)
            .text_size(theme::font(12.))
            .line_height(relative(1.))
            .text_color(palette.ink2)
            .whitespace_nowrap()
            .when_some(icon, |this, icon| {
                this.child(Icon::new(icon).size(px(12.)).text_color(palette.ink2))
            })
            .child(text.into())
            .into_any_element();
    }
    if palette.nomos.is_some() {
        // Nomos：没有标签胶囊，只把信息印成石墨灰小字（可选 11px 线性图标）。
        return div()
            .h(px(22.))
            .flex()
            .items_center()
            .gap(px(4.))
            .flex_shrink_0()
            .text_size(theme::font(12.))
            .line_height(relative(1.2))
            .text_color(palette.ink2)
            .whitespace_nowrap()
            .when_some(icon, |this, icon| {
                this.child(Icon::new(icon).size(px(11.)).text_color(palette.ink3))
            })
            .child(text.into())
            .into_any_element();
    }
    if palette.teenage.is_some() {
        // 规格标签：机身灰底 + 发丝线描边 + 4px 圆角，不加投影与胶囊。
        return div()
            .h(px(22.))
            .px(px(6.))
            .flex()
            .items_center()
            .gap(px(4.))
            .flex_shrink_0()
            .rounded(px(palette.shape.chip_radius))
            .border_1()
            .border_color(palette.hairline)
            .bg(palette.control)
            .text_size(theme::font(11.5))
            .line_height(relative(1.))
            .text_color(palette.ink2)
            .whitespace_nowrap()
            .when_some(icon, |this, icon| {
                this.child(Icon::new(icon).size(px(11.)).text_color(palette.ink3))
            })
            .child(text.into())
            .into_any_element();
    }
    if palette.feishu.is_some() {
        // 多维表格选项标签：按字段图标取浅底深字色调，无描边。
        let tone = match icon {
            Some(IconName::GitBranch) => FeishuTag::Blue,
            Some(IconName::Code) => FeishuTag::Teal,
            Some(IconName::Star) => FeishuTag::Orange,
            Some(IconName::Clock) => FeishuTag::Purple,
            _ => FeishuTag::Neutral,
        };
        return feishu_tag_inner(palette, tone, icon, text.into());
    }
    if palette.framework.is_some() {
        // 料号/规格标签：sheet 底 + 发丝线描边 + 4px 圆角。
        return div()
            .h(px(22.))
            .px(px(6.))
            .flex()
            .items_center()
            .gap(px(4.))
            .flex_shrink_0()
            .rounded(px(palette.shape.chip_radius))
            .border_1()
            .border_color(palette.hairline)
            .bg(palette.surface1)
            .text_size(theme::font(11.5))
            .text_color(palette.ink2)
            .whitespace_nowrap()
            .when_some(icon, |this, icon| {
                this.child(Icon::new(icon).size(px(11.)).text_color(palette.ink3))
            })
            .child(text.into())
            .into_any_element();
    }
    if palette.figma.is_some() {
        return div()
            .h(px(18.))
            .px(px(6.))
            .flex()
            .items_center()
            .gap(px(4.))
            .flex_shrink_0()
            .rounded(px(4.))
            .bg(palette.surface2)
            .text_size(theme::font(11.))
            .text_color(palette.ink2)
            .whitespace_nowrap()
            .when_some(icon, |this, icon| {
                this.child(Icon::new(icon).size(px(11.)).text_color(palette.ink3))
            })
            .child(text.into())
            .into_any_element();
    }
    let clear = palette.canvas.opacity(0.);
    div()
        .h(px(if glass { 28. } else { 26. }))
        .px(px(if glass { 10. } else { 8. }))
        .flex()
        .items_center()
        .gap(px(5.))
        .flex_shrink_0()
        .rounded(px(palette.shape.chip_radius))
        .border_1()
        .border_color(if glass { clear } else { palette.hairline })
        .when(glass, |this| this.bg(palette.surface2))
        .text_size(theme::font(if glass { 12. } else { 13. }))
        .font_weight(if glass {
            FontWeight::MEDIUM
        } else {
            theme::LABEL_WEIGHT
        })
        .text_color(palette.ink2)
        .whitespace_nowrap()
        .when_some(icon, |this, icon| {
            this.child(Icon::new(icon).size(px(12.)).text_color(palette.ink3))
        })
        .child(text.into())
        .into_any_element()
}

/// 分区标签：默认 13 ink-3；Apple 为 12.5 medium 钛色说明文字；Figma 为 11 ink-3 框名。
pub fn section_label(palette: &Palette, text: impl Into<SharedString>) -> Div {
    if palette.amie.is_some() {
        let text: SharedString = text.into();
        return crate::ui::amie::eyebrow(palette, text.as_ref());
    }
    if palette.playstation.is_some() {
        // 全大写宽字距小标签（Mist 色，10.5–11pt）。
        let text: SharedString = text.into();
        return div()
            .font_family(crate::ui::playstation::sans())
            .text_size(theme::font(10.5))
            .font_weight(FontWeight::MEDIUM)
            .line_height(relative(1.3))
            .text_color(palette.ink2)
            .child(crate::ui::playstation::wide_label(text.as_ref()));
    }
    if palette.remarkable.is_some() {
        // 句子式中文小标题：13 Regular 石墨灰，不全大写、不宽字距。
        return div()
            .text_size(theme::font(13.))
            .font_weight(FontWeight::NORMAL)
            .line_height(relative(1.3))
            .text_color(palette.ink2)
            .child(text.into());
    }
    if palette.ikea.is_some() {
        // IKEA 小标题：12 号粗体墨色，像货架分类牌。
        return div()
            .text_size(theme::font(12.))
            .font_weight(FontWeight::BOLD)
            .line_height(relative(1.3))
            .text_color(palette.ink)
            .child(text.into());
    }
    if palette.nomos.is_some() {
        // 表背铭文式眉题：10.5 Medium、细字距、石墨灰。
        let text: SharedString = text.into();
        return div()
            .text_size(theme::font(10.5))
            .font_weight(FontWeight::MEDIUM)
            .line_height(relative(1.3))
            .text_color(palette.ink3)
            .child(crate::ui::nomos::tracked(text.as_ref()));
    }
    if palette.teenage.is_some() {
        // TE 说明小标题：小写、细字、墨三等，编号 `((n))` 由调用方排在同一行。
        return div()
            .text_size(theme::font(11.5))
            .font_weight(FontWeight::LIGHT)
            .line_height(relative(1.3))
            .text_color(palette.ink3)
            .child(text.into());
    }
    if palette.feishu.is_some() {
        // 文档 H3 语汇：13 Medium 次级文字，不做大写丝印。
        return div()
            .text_size(theme::font(13.))
            .font_weight(FontWeight::MEDIUM)
            .line_height(relative(1.3))
            .text_color(palette.ink2)
            .child(text.into());
    }
    if palette.framework.is_some() {
        // 中文标注：11.5 Medium mute，丝印式不强行大写。
        return div()
            .text_size(theme::font(11.5))
            .font_weight(FontWeight::MEDIUM)
            .text_color(palette.ink3)
            .child(text.into());
    }
    if palette.figma.is_some() {
        div()
            .text_size(theme::font(11.))
            .line_height(relative(1.25))
            .text_color(palette.ink3)
            .child(text.into())
    } else if palette.glass_effect {
        div()
            .text_size(theme::font(12.5))
            .font_weight(FontWeight::MEDIUM)
            .text_color(palette.ink2)
            .child(text.into())
    } else {
        div()
            .text_size(theme::font(13.))
            .font_weight(theme::LABEL_WEIGHT)
            .text_color(palette.ink3)
            .child(text.into())
    }
}

/// 键帽提示：单行 mono 10.5，白 5% 底 + hairline 描边；Apple 为 tile 小胶囊；
/// Figma 为白底发丝线小方键。
pub fn kbd(palette: &Palette, label: impl Into<SharedString>) -> Div {
    if palette.amie.is_some() {
        return crate::ui::amie::keycap(palette, label);
    }
    if palette.remarkable.is_some() {
        // 规范禁等宽字装饰：键帽提示用无衬线小字 + 纸面细框。
        return div()
            .h(px(18.))
            .px(px(5.))
            .flex()
            .items_center()
            .flex_shrink_0()
            .rounded(px(palette.shape.chip_radius))
            .border_1()
            .border_color(palette.hairline)
            .font_family(theme::sans())
            .text_size(theme::font(10.))
            .line_height(relative(1.))
            .text_color(palette.ink2)
            .child(label.into());
    }
    let glass = palette.glass_effect;
    if palette.ikea.is_some() {
        // IKEA 键帽：1.5pt 墨框直角小牌 + Verdana Bold 小字。
        return div()
            .h(px(18.))
            .px(px(5.))
            .flex()
            .items_center()
            .flex_shrink_0()
            .rounded(px(0.))
            .border_1()
            .border_color(palette.ikea.map_or(palette.ink, |skin| skin.ink))
            .bg(palette.surface1)
            .font_family(crate::ui::ikea::numeric())
            .text_size(theme::font(10.))
            .font_weight(FontWeight::BOLD)
            .line_height(relative(1.))
            .text_color(palette.ink)
            .child(label.into());
    }
    if let Some(nomos) = palette.nomos {
        return div()
            .h(px(18.))
            .px(px(5.))
            .flex()
            .items_center()
            .flex_shrink_0()
            .rounded(px(palette.shape.chip_radius))
            .border_1()
            .border_color(nomos.rule)
            .font_family(theme::mono())
            .text_size(theme::font(10.))
            .line_height(relative(1.))
            .text_color(palette.ink3)
            .child(label.into());
    }
    if let Some(ps) = palette.playstation {
        // 键帽提示：玻璃小胶囊，不用等宽字。
        return div()
            .h(px(18.))
            .px(px(6.))
            .flex()
            .items_center()
            .flex_shrink_0()
            .rounded(px(999.))
            .border_1()
            .border_color(ps.glass_rim)
            .font_family(crate::ui::playstation::sans())
            .text_size(theme::font(10.))
            .line_height(relative(1.))
            .text_color(ps.mist)
            .child(label.into());
    }
    if palette.teenage.is_some() {
        // 小键帽：与机身键同一套灰面 + 1.5pt 下沿。
        return div()
            .h(px(18.))
            .px(px(5.))
            .flex()
            .items_center()
            .flex_shrink_0()
            .rounded(px(4.))
            .bg(palette.control)
            .text_size(theme::font(10.5))
            .line_height(relative(1.))
            .text_color(palette.ink2)
            .shadow(vec![teenage_key_edge(
                palette
                    .teenage
                    .map_or(palette.hairline_strong, |skin| skin.key_edge),
                1.,
            )])
            .child(label.into());
    }
    if palette.feishu.is_some() {
        return div()
            .h(px(18.))
            .px(px(5.))
            .flex()
            .items_center()
            .flex_shrink_0()
            .rounded(px(palette.shape.chip_radius))
            .border_1()
            .border_color(palette.hairline)
            .bg(palette.surface1)
            .font_family(theme::mono())
            .text_size(theme::font(10.5))
            .line_height(relative(1.))
            .text_color(palette.ink3)
            .child(label.into());
    }
    if palette.framework.is_some() {
        return div()
            .h(px(18.))
            .px(px(5.))
            .flex()
            .items_center()
            .flex_shrink_0()
            .rounded(px(palette.shape.chip_radius))
            .border_1()
            .border_color(palette.hairline)
            .bg(palette.surface1)
            .font_family(theme::mono())
            .text_size(theme::font(10.5))
            .line_height(relative(1.))
            .text_color(palette.ink3)
            .child(label.into());
    }
    if palette.figma.is_some() {
        return div()
            .h(px(18.))
            .px(px(5.))
            .flex()
            .items_center()
            .flex_shrink_0()
            .rounded(px(4.))
            .border_1()
            .border_color(palette.hairline)
            .bg(palette.canvas)
            .font_family(theme::mono())
            .text_size(theme::font(10.5))
            .line_height(relative(1.))
            .text_color(palette.ink3)
            .child(label.into());
    }
    div()
        .h(px(if glass { 20. } else { 18. }))
        .px(px(if glass { 7. } else { 5. }))
        .flex()
        .items_center()
        .flex_shrink_0()
        .rounded(px(if glass { 6. } else { 4. }))
        .border_1()
        .border_color(if glass {
            palette.canvas.opacity(0.)
        } else {
            palette.hairline
        })
        .when(glass, |this| this.bg(palette.surface2))
        .when(!glass, |this| this.bg(palette.control))
        .font_family(theme::mono())
        .text_size(theme::font(10.5))
        .line_height(relative(1.))
        .text_color(if glass { palette.ink2 } else { palette.ink3 })
        .child(label.into())
}

/// Figma 状态点：五原件色只落在 7px 圆点上（落后橙 / 领先与检查蓝 / 最新绿 / 异常红 / 未知灰）。
pub fn figma_status_color(palette: &Palette, kind: StatusKind) -> Hsla {
    use StatusKind::*;
    match kind {
        Behind => palette.warn,
        Ahead | Checking => palette.accent,
        Latest | Synced => palette.ok,
        Problem => palette.urgent,
        Unknown => palette.ink3,
    }
}

/// 小而精确的状态符号（≤16pt），语义色只出现在这里：
///
/// - `Problem`：urgent 描边圆角方块内「!」（空心线性符号，与其他状态符号一致）
/// - `Behind`：三格信号柱，按落后提交数点亮 1–3 格（warn）；未亮格 ink-3 35%
/// - `Ahead`：中性圆环上箭头（ink-2）
/// - `Latest / Synced`：ok 圆圈勾
/// - `Checking`：accent-ink 旋转环
/// - `Unknown`：ink-3 空心环
pub fn status_symbol(palette: &Palette, kind: StatusKind, behind: u32, size: f32) -> AnyElement {
    if palette.amie.is_some() {
        // 单色小圆点替代彩色柱条/杂色符号，保持事件块外的单色骨架。
        return div()
            .size(px(size))
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .child(dot(palette.ink2, (size * 0.42).max(4.)))
            .into_any_element();
    }
    if palette.playstation.is_some() {
        return div()
            .size(px(size))
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .child(dot(crate::ui::playstation::status_color(palette, kind), 6.))
            .into_any_element();
    }
    if palette.teenage.is_some() {
        return div()
            .size(px(size))
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .child(dot(teenage_status_color(palette, kind), 6.))
            .into_any_element();
    }
    if palette.framework.is_some() {
        return framework_status_symbol(palette, kind, size);
    }
    if palette.motif.status_symbol == StatusSymbolStyle::Monochrome {
        return mono_status_symbol(palette, kind, size);
    }
    let body: AnyElement = match kind {
        StatusKind::Problem => div()
            .size(px(size))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px((size * 0.3).max(3.)))
            .border_1()
            .border_color(palette.urgent)
            .text_color(palette.urgent)
            .font_family(theme::display())
            .font_weight(FontWeight::BOLD)
            .text_size(theme::font(size * 0.7))
            .line_height(relative(1.))
            .child("!")
            .into_any_element(),
        StatusKind::Behind => {
            let lit = if behind == 0 {
                2
            } else if behind == 1 {
                1
            } else if behind <= 4 {
                2
            } else {
                3
            };
            let dim = palette.ink3.opacity(0.35);
            let bar = |height: f32, on: bool| {
                div()
                    .w(px((size * 0.17).max(2.)))
                    .h(px(size * height))
                    .rounded(px(1.))
                    .bg(if on { palette.warn } else { dim })
            };
            div()
                .size(px(size))
                .flex()
                .items_end()
                .justify_center()
                .gap(px((size * 0.1).max(1.5)))
                .pb(px(size * 0.06))
                .child(bar(0.36, lit >= 1))
                .child(bar(0.58, lit >= 2))
                .child(bar(0.82, lit >= 3))
                .into_any_element()
        }
        StatusKind::Ahead => Icon::new(IconName::CircleArrowUp)
            .size(px(size))
            .text_color(palette.ink2)
            .into_any_element(),
        StatusKind::Latest | StatusKind::Synced => Icon::new(IconName::CircleCheck)
            .size(px(size))
            .text_color(palette.ok)
            .into_any_element(),
        StatusKind::Checking => Icon::new(IconName::LoaderCircle)
            .size(px(size))
            .text_color(palette.accent_ink)
            .into_any_element(),
        StatusKind::Unknown => div()
            .size(px(size * 0.6))
            .rounded_full()
            .border_1()
            .border_color(palette.ink3.opacity(0.55))
            .into_any_element(),
    };
    div()
        .size(px(size))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .child(body)
        .into_any_element()
}

/// 单色状态符号：只用点、环、描边方块区分语义，不引入额外彩色。
fn mono_status_symbol(palette: &Palette, kind: StatusKind, size: f32) -> AnyElement {
    let mark: AnyElement = match kind {
        StatusKind::Behind => dot(palette.ink, (size * 0.58).max(6.)).into_any_element(),
        StatusKind::Ahead => div()
            .size(px((size * 0.72).max(8.)))
            .rounded_full()
            .border_1()
            .border_color(palette.ink)
            .into_any_element(),
        StatusKind::Latest | StatusKind::Synced => {
            dot(palette.ink2, (size * 0.52).max(5.)).into_any_element()
        }
        StatusKind::Problem => div()
            .size(px((size * 0.72).max(8.)))
            .rounded(px((size * 0.2).max(2.)))
            .border_1()
            .border_color(palette.ink)
            .into_any_element(),
        StatusKind::Checking => div()
            .size(px((size * 0.72).max(8.)))
            .rounded_full()
            .border_1()
            .border_color(palette.ink2.opacity(0.75))
            .into_any_element(),
        StatusKind::Unknown => dot(palette.ink3, (size * 0.4).max(4.)).into_any_element(),
    };
    div()
        .size(px(size))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .child(mark)
        .into_any_element()
}

/// 页面标题栏：默认皮肤保留标题 + 元信息；单色皮肤增加等宽眉题与 `( N )` 计数；
/// Apple 皮肤为大号 Bold 标题 + 钛色副标题的纵向组合，右侧放玻璃胶囊操作。
pub fn page_header(
    palette: &Palette,
    eyebrow: &str,
    title: impl Into<SharedString>,
    count: Option<usize>,
    meta: impl Into<SharedString>,
    actions: impl IntoElement,
) -> AnyElement {
    let title: SharedString = title.into();
    let meta: SharedString = meta.into();
    if palette.amie.is_some() {
        return crate::ui::amie::page_header(palette, eyebrow, title, count, meta, actions);
    }
    if palette.playdate.is_some() {
        return crate::ui::playdate::page_header(palette, eyebrow, title, count, meta, actions);
    }
    if palette.ikea.is_some() {
        return crate::ui::ikea::page_header(palette, eyebrow, title, count, meta, actions);
    }
    if palette.monzo.is_some() {
        return crate::ui::monzo::page_header(palette, eyebrow, title, count, meta, actions);
    }
    if palette.playstation.is_some() {
        return crate::ui::playstation::page_header(palette, eyebrow, title, count, meta, actions);
    }
    if palette.procreate.is_some() {
        return crate::ui::procreate::page_header(palette, eyebrow, title, count, meta, actions);
    }
    if palette.tailscale.is_some() {
        return crate::ui::tailscale::page_header(palette, eyebrow, title, count, meta, actions);
    }
    if palette.remarkable.is_some() {
        return crate::ui::remarkable::page_header(palette, eyebrow, title, count, meta, actions);
    }
    if palette.nomos.is_some() {
        return crate::ui::nomos::page_header(palette, eyebrow, title, count, meta, actions);
    }
    if palette.teenage.is_some() {
        return teenage_page_header(palette, eyebrow, title, count, meta, actions);
    }
    if palette.feishu.is_some() {
        return feishu_page_header(palette, eyebrow, title, count, meta, actions);
    }
    if palette.framework.is_some() {
        return framework_page_header(palette, eyebrow, title, count, meta, actions);
    }
    if palette.figma.is_some() {
        return div()
            .flex_shrink_0()
            .flex()
            .items_end()
            .gap(px(16.))
            .pb(px(12.))
            .child(
                div()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(
                        div()
                            .whitespace_nowrap()
                            .font_family(theme::mono())
                            .text_size(theme::font(11.))
                            .line_height(relative(1.3))
                            .text_color(palette.ink3)
                            .child(eyebrow.to_owned()),
                    )
                    .child(
                        div()
                            .min_w_0()
                            .flex()
                            .items_baseline()
                            .gap(px(10.))
                            .child(
                                div()
                                    .flex_shrink_0()
                                    .whitespace_nowrap()
                                    .font_family(theme::display())
                                    .text_size(theme::font(palette.typography.page_title_size))
                                    .font_weight(
                                        palette.weight(palette.typography.page_title_weight),
                                    )
                                    .line_height(relative(1.08))
                                    .text_color(palette.ink)
                                    .child(title),
                            )
                            .child(
                                div()
                                    .min_w_0()
                                    .overflow_hidden()
                                    .whitespace_nowrap()
                                    .text_ellipsis()
                                    .text_size(theme::font(13.))
                                    .text_color(palette.ink2)
                                    .child(meta),
                            ),
                    ),
            )
            .child(div().flex_1())
            .child(actions)
            .into_any_element();
    }
    if palette.glass_effect {
        return div()
            .flex_shrink_0()
            .flex()
            .items_center()
            .gap(px(16.))
            .child(
                div()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(
                        div()
                            .min_w_0()
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_ellipsis()
                            .font_family(theme::display())
                            .text_size(theme::font(palette.typography.page_title_size))
                            .font_weight(palette.weight(palette.typography.page_title_weight))
                            .line_height(relative(1.15))
                            .text_color(palette.ink)
                            .child(title),
                    )
                    .child(
                        div()
                            .min_w_0()
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_ellipsis()
                            .text_size(theme::font(13.))
                            .line_height(relative(1.35))
                            .text_color(palette.ink2)
                            .child(meta),
                    ),
            )
            .child(div().flex_1())
            .child(actions)
            .into_any_element();
    }
    let labeled = palette.motif.page_header == PageHeaderStyle::Labeled;
    let title_el = if labeled {
        div()
            .flex_shrink_0()
            .whitespace_nowrap()
            .font_family(theme::display())
            .text_size(theme::font(palette.typography.page_title_size))
            .font_weight(palette.weight(palette.typography.page_title_weight))
            .line_height(relative(1.15))
            .text_color(palette.ink)
            .child(title)
    } else {
        div()
            .flex_shrink_0()
            .whitespace_nowrap()
            .font_family(theme::sans())
            .text_size(theme::font(26.))
            .font_weight(theme::LABEL_WEIGHT)
            .line_height(relative(1.15))
            .text_color(palette.ink)
            .child(title)
    };
    let mut info = div().min_w_0().flex().items_baseline().gap_2().pb(px(3.));
    if labeled && let Some(count) = count {
        info = info.child(
            div()
                .flex_shrink_0()
                .whitespace_nowrap()
                .font_family(theme::mono())
                .text_size(theme::font(12.))
                .text_color(palette.ink2)
                .child(format!("( {count} )")),
        );
    }
    info = info.child(
        div()
            .min_w_0()
            .overflow_hidden()
            .whitespace_nowrap()
            .text_ellipsis()
            .text_size(theme::font(12.))
            .text_color(palette.ink3)
            .child(meta),
    );
    let row = div()
        .h(px(44.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap_3()
        .child(title_el)
        .child(info)
        .child(div().flex_1())
        .child(actions);
    if labeled {
        div()
            .flex_shrink_0()
            .flex()
            .flex_col()
            .gap(px(1.))
            .child(
                div()
                    .whitespace_nowrap()
                    .font_family(theme::mono())
                    .text_size(theme::font(9.5))
                    .text_color(palette.ink3)
                    .child(eyebrow.to_owned()),
            )
            .child(row)
            .into_any_element()
    } else {
        row.into_any_element()
    }
}

/// Feishu 文档头：面包屑 → 36px 文档图标 + 26 Semibold 标题 + 元信息行（含统计标签）。
fn feishu_page_header(
    palette: &Palette,
    eyebrow: &str,
    title: SharedString,
    count: Option<usize>,
    meta: SharedString,
    actions: impl IntoElement,
) -> AnyElement {
    let (icon, section) = match eyebrow {
        "REPOSITORIES" => (IconName::GitFork, "仓库"),
        "TOKENS" => (IconName::KeyRound, "令牌"),
        "SETTINGS" => (IconName::Settings, "设置"),
        _ => (IconName::Book, "文档"),
    };
    let mut meta_row = div().min_w(px(0.)).flex().items_center().gap(px(8.)).child(
        div()
            .min_w(px(0.))
            .overflow_hidden()
            .whitespace_nowrap()
            .text_ellipsis()
            .text_size(theme::font(13.))
            .line_height(relative(1.4))
            .text_color(palette.ink2)
            .child(meta),
    );
    if let Some(count) = count {
        meta_row = meta_row.child(feishu_tag(
            palette,
            FeishuTag::Blue,
            format!("共 {count} 项"),
        ));
    }
    div()
        .flex_shrink_0()
        .flex()
        .flex_col()
        .gap(px(6.))
        .pb(px(12.))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(5.))
                .text_size(theme::font(12.))
                .line_height(relative(1.2))
                .text_color(palette.ink3)
                .child("GitHub Fork 同步")
                .child(
                    Icon::new(IconName::ChevronRight)
                        .size(px(11.))
                        .text_color(palette.ink3),
                )
                .child(div().text_color(palette.ink2).child(section.to_owned())),
        )
        .child(
            div()
                .flex()
                .items_end()
                .gap(px(12.))
                .child(
                    div()
                        .min_w(px(0.))
                        .flex()
                        .items_center()
                        .gap(px(10.))
                        .child(
                            div()
                                .size(px(36.))
                                .flex_shrink_0()
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded(px(10.))
                                .bg(palette.accent)
                                .child(Icon::new(icon).size(px(18.)).text_color(palette.on_accent)),
                        )
                        .child(
                            div()
                                .min_w(px(0.))
                                .flex()
                                .flex_col()
                                .gap(px(2.))
                                .child(
                                    div()
                                        .whitespace_nowrap()
                                        .font_family(theme::display())
                                        .text_size(theme::font(palette.typography.page_title_size))
                                        .font_weight(
                                            palette.weight(palette.typography.page_title_weight),
                                        )
                                        .line_height(relative(1.05))
                                        .text_color(palette.ink)
                                        .child(title),
                                )
                                .child(meta_row),
                        ),
                )
                .child(div().flex_1())
                .child(div().flex_shrink_0().pb(px(2.)).child(actions)),
        )
        .into_any_element()
}

/// Framework 页头：mono 10.5 墨点标注 + 28 Semibold 标题 + 15 号副标；右侧图签
/// （DWG 图号 / PCS 数量 / REV 版本）与 ink 胶囊操作。
fn framework_page_header(
    palette: &Palette,
    eyebrow: &str,
    title: SharedString,
    count: Option<usize>,
    meta: SharedString,
    actions: impl IntoElement,
) -> AnyElement {
    let code = match eyebrow {
        "REPOSITORIES" => "RS-01",
        "TOKENS" => "TK-01",
        "SETTINGS" => "ST-01",
        _ => "GEN-01",
    };
    div()
        .flex_shrink_0()
        .flex()
        .items_end()
        .gap(px(16.))
        .pb(px(12.))
        .child(
            div()
                .min_w(px(0.))
                .flex()
                .flex_col()
                .gap(px(4.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .child(div().size(px(7.)).flex_shrink_0().bg(palette.ink))
                        .child(
                            div()
                                .whitespace_nowrap()
                                .font_family(theme::mono())
                                .text_size(theme::font(10.5))
                                .font_weight(FontWeight::MEDIUM)
                                .line_height(relative(1.2))
                                .text_color(palette.ink3)
                                .child(eyebrow.to_uppercase()),
                        ),
                )
                .child(
                    div()
                        .min_w(px(0.))
                        .flex()
                        .items_baseline()
                        .gap(px(12.))
                        .child(
                            div()
                                .flex_shrink_0()
                                .whitespace_nowrap()
                                .font_family(theme::display())
                                .text_size(theme::font(palette.typography.page_title_size))
                                .font_weight(palette.weight(palette.typography.page_title_weight))
                                .line_height(relative(1.08))
                                .text_color(palette.ink)
                                .child(title),
                        )
                        .child(
                            div()
                                .min_w(px(0.))
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .text_ellipsis()
                                .text_size(theme::font(13.5))
                                .text_color(palette.ink2)
                                .child(meta),
                        ),
                ),
        )
        .child(div().flex_1())
        .child(
            div()
                .flex_shrink_0()
                .pb(px(2.))
                .flex()
                .items_center()
                .gap(px(10.))
                .child(framework_title_tag(palette, code, count))
                .child(actions),
        )
        .into_any_element()
}

/// 加载指示器的几何尺寸（描边 8%、绕行半径 42%、点半径 34%）。
struct SpinnerGeometry {
    stroke: f32,
    radius: f32,
    dot_radius: f32,
}

fn spinner_geometry(side: f32) -> SpinnerGeometry {
    let stroke = (side * 0.08).round().max(1.);
    let radius = (side - stroke) / 2.;
    SpinnerGeometry {
        stroke,
        radius,
        dot_radius: radius * 0.34,
    }
}

/// 细轨道环内有一个实心点沿轨道匀速旋转；开启“减少动态效果”时停在初始姿态。
pub fn loading_spinner(control: &str, side: f32, color: Hsla) -> AnyElement {
    div()
        .w(px(side))
        .h(px(side))
        .flex_shrink_0()
        .with_animation(
            ElementId::Name(SharedString::from(format!("loading-spinner:{control}"))),
            Animation::new(Duration::from_millis(1200)).repeat(),
            move |this, delta| {
                this.child(spinner_canvas(side, color, delta * std::f32::consts::TAU))
            },
        )
        .into_any_element()
}

/// 绘制一帧：轨道环固定，实心点沿轨道顺时针绕行。
fn spinner_canvas(side: f32, color: Hsla, angle: f32) -> impl IntoElement {
    let geometry = spinner_geometry(side);
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _cx| {
            let center = bounds.center();
            let mut ring = PathBuilder::stroke(px(geometry.stroke));
            push_circle(&mut ring, center, px(geometry.radius));
            if let Ok(path) = ring.build() {
                window.paint_path(path, color.opacity(0.28));
            }
            let orbit = geometry.radius * 0.42;
            let dot_center = point(
                center.x + px(orbit * angle.sin()),
                center.y - px(orbit * angle.cos()),
            );
            let mut dot = PathBuilder::fill();
            push_circle(&mut dot, dot_center, px(geometry.dot_radius));
            if let Ok(path) = dot.build() {
                window.paint_path(path, color);
            }
        },
    )
    .size_full()
}

/// 用两段半圆弧拼出一个整圆；`builder` 决定描边还是填充。
fn push_circle(builder: &mut PathBuilder, center: Point<Pixels>, radius: Pixels) {
    let left = point(center.x - radius, center.y);
    let right = point(center.x + radius, center.y);
    builder.move_to(left);
    builder.arc_to(point(radius, radius), px(0.), false, true, right);
    builder.arc_to(point(radius, radius), px(0.), false, true, left);
    builder.close();
}

/// 加载中的占位状态：默认皮肤为细环指示器，单色皮肤为三点加载，Apple 为玻璃圆球。
pub fn loading_state(
    palette: &Palette,
    title: impl Into<SharedString>,
    hint: impl Into<SharedString>,
) -> AnyElement {
    if palette.amie.is_some() {
        return crate::ui::amie::state_view(palette, None, title.into(), hint.into(), None, true);
    }
    if palette.playdate.is_some() {
        return crate::ui::playdate::state(palette, None, title.into(), hint.into(), None, true);
    }
    if palette.ikea.is_some() {
        return crate::ui::ikea::state(palette, None, title.into(), hint.into(), None, true);
    }
    if palette.monzo.is_some() {
        return crate::ui::monzo::state(palette, None, title.into(), hint.into(), None, true);
    }
    if palette.playstation.is_some() {
        return crate::ui::playstation::state(palette, None, title.into(), hint.into(), None, true);
    }
    if palette.tailscale.is_some() {
        return crate::ui::tailscale::state(palette, None, title.into(), hint.into(), None, true);
    }
    if palette.remarkable.is_some() {
        return crate::ui::remarkable::state(palette, None, title.into(), hint.into(), None, true);
    }
    if palette.nomos.is_some() {
        return crate::ui::nomos::state(palette, None, title.into(), hint.into(), None, true);
    }
    if palette.teenage.is_some() {
        return teenage_state(palette, None, title.into(), hint.into(), None, true);
    }
    if palette.feishu.is_some() {
        return feishu_state(palette, None, title.into(), hint.into(), None, true);
    }
    if palette.framework.is_some() {
        return framework_state(palette, None, title.into(), hint.into(), None, true);
    }
    if palette.figma.is_some() {
        return figma_state(palette, None, title.into(), hint.into(), None);
    }
    if palette.glass_effect {
        let orb = glass_orb(palette, loading_spinner("page-loading", 26., palette.ink2));
        return apple_state_layout(palette, orb, title.into(), hint.into(), None);
    }
    let dot_style = palette.motif.empty_state == crate::skin::EmptyStateStyle::DotDisc;
    let leading = if dot_style {
        dot_matrix::loading_dots(palette)
    } else {
        loading_spinner("page-loading", 28., palette.ink3)
    };
    state_layout(
        palette,
        leading,
        title.into(),
        hint.into(),
        None,
        dot_style,
        if dot_style { 16. } else { 14.5 },
    )
}

pub fn empty_state(
    palette: &Palette,
    icon: IconName,
    title: impl Into<SharedString>,
    hint: impl Into<SharedString>,
    action: Option<AnyElement>,
) -> AnyElement {
    if palette.amie.is_some() {
        return crate::ui::amie::state_view(
            palette,
            Some(icon),
            title.into(),
            hint.into(),
            action,
            false,
        );
    }
    if palette.playdate.is_some() {
        return crate::ui::playdate::state(
            palette,
            Some(icon),
            title.into(),
            hint.into(),
            action,
            false,
        );
    }
    if palette.ikea.is_some() {
        return crate::ui::ikea::state(
            palette,
            Some(icon),
            title.into(),
            hint.into(),
            action,
            false,
        );
    }
    if palette.monzo.is_some() {
        return crate::ui::monzo::state(
            palette,
            Some(icon),
            title.into(),
            hint.into(),
            action,
            false,
        );
    }
    if palette.playstation.is_some() {
        return crate::ui::playstation::state(
            palette,
            Some(icon),
            title.into(),
            hint.into(),
            action,
            false,
        );
    }
    if palette.procreate.is_some() {
        return crate::ui::procreate::state(
            palette,
            Some(icon),
            title.into(),
            hint.into(),
            action,
            false,
        );
    }
    if palette.tailscale.is_some() {
        return crate::ui::tailscale::state(
            palette,
            Some(icon),
            title.into(),
            hint.into(),
            action,
            false,
        );
    }
    if palette.remarkable.is_some() {
        return crate::ui::remarkable::state(
            palette,
            Some(icon),
            title.into(),
            hint.into(),
            action,
            false,
        );
    }
    if palette.nomos.is_some() {
        return crate::ui::nomos::state(
            palette,
            Some(icon),
            title.into(),
            hint.into(),
            action,
            false,
        );
    }
    if palette.teenage.is_some() {
        return teenage_state(
            palette,
            Some(icon),
            title.into(),
            hint.into(),
            action,
            false,
        );
    }
    if palette.feishu.is_some() {
        return feishu_state(
            palette,
            Some(icon),
            title.into(),
            hint.into(),
            action,
            false,
        );
    }
    if palette.framework.is_some() {
        return framework_state(
            palette,
            Some(icon),
            title.into(),
            hint.into(),
            action,
            false,
        );
    }
    if palette.figma.is_some() {
        return figma_state(palette, Some((icon, 0)), title.into(), hint.into(), action);
    }
    if palette.glass_effect {
        let orb = glass_orb(
            palette,
            Icon::new(icon).size(px(26.)).text_color(palette.ink),
        );
        return apple_state_layout(palette, orb, title.into(), hint.into(), action);
    }
    let dot_style = palette.motif.empty_state == crate::skin::EmptyStateStyle::DotDisc;
    let leading = if dot_style {
        dot_matrix::dot_disc(palette, 1.15)
    } else {
        div()
            .size(px(44.))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(12.))
            .border_1()
            .border_color(palette.hairline)
            .bg(palette.surface1)
            .child(Icon::new(icon).size(px(20.)).text_color(palette.ink3))
            .into_any_element()
    };
    state_layout(
        palette,
        leading,
        title.into(),
        hint.into(),
        action,
        dot_style,
        if dot_style {
            palette.typography.empty_title_size
        } else {
            14.5
        },
    )
}

/// Figma 画框：框名 11px ink-3 位于画框左上方 6px + 白色圆角画框（无描边、浅阴影）。
pub fn figma_frame(palette: &Palette, label: &str, body: impl IntoElement) -> AnyElement {
    let figma = palette.figma.expect("figma frame requires figma skin");
    div()
        .flex()
        .flex_col()
        .child(
            div()
                .pb(px(6.))
                .pl(px(2.))
                .whitespace_nowrap()
                .text_size(theme::font(11.))
                .line_height(relative(1.25))
                .text_color(palette.ink3)
                .child(label.to_owned()),
        )
        .child(
            div()
                .rounded(px(figma.frame_radius))
                .bg(palette.canvas)
                .shadow(figma.frame_shadow())
                .child(body),
        )
        .into_any_element()
}

/// Figma 占位状态：点阵画布上浮一张白色画框（40px 产品图标块 + 15 Medium 标题 + 12.5 说明）。
fn figma_state(
    palette: &Palette,
    leading: Option<(IconName, usize)>,
    title: SharedString,
    hint: SharedString,
    action: Option<AnyElement>,
) -> AnyElement {
    let figma = palette.figma.expect("figma state requires figma skin");
    div()
        .relative()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .bg(palette.surface2)
        .child(figma_dots(palette))
        .child(
            div()
                .min_w(px(260.))
                .max_w(px(420.))
                .px(px(28.))
                .py(px(24.))
                .flex()
                .flex_col()
                .items_center()
                .gap(px(8.))
                .rounded(px(figma.frame_radius))
                .bg(palette.canvas)
                .shadow(figma.frame_shadow())
                .when_some(leading, |this, (icon, index)| {
                    this.child(tile_icon(palette, index, icon, 40.))
                })
                .child(
                    div()
                        .text_size(theme::font(15.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(palette.ink)
                        .child(title),
                )
                .child(
                    div()
                        .max_w(px(340.))
                        .text_center()
                        .text_size(theme::font(12.5))
                        .line_height(relative(1.5))
                        .text_color(palette.ink2)
                        .child(hint),
                )
                .when_some(action, |this, action| {
                    this.child(div().mt(px(6.)).child(action))
                }),
        )
        .into_any_element()
}

/// Feishu 占位状态：浅蓝圆角图标块 + 16 Medium 标题 + 13 说明；加载中在块内放主蓝转环。
fn feishu_state(
    palette: &Palette,
    leading: Option<IconName>,
    title: SharedString,
    hint: SharedString,
    action: Option<AnyElement>,
    loading: bool,
) -> AnyElement {
    let Some(feishu) = palette.feishu else {
        return div().into_any_element();
    };
    let glyph = if loading {
        loading_spinner("page-loading", 26., palette.accent_ink)
    } else {
        Icon::new(leading.unwrap_or(IconName::Inbox))
            .size(px(26.))
            .text_color(palette.accent_ink)
            .into_any_element()
    };
    div()
        .size_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(10.))
        .child(
            div()
                .size(px(64.))
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(18.))
                .border_1()
                .border_color(feishu.blue_tint)
                .bg(feishu.blue_wash)
                .child(glyph),
        )
        .child(
            div()
                .pt(px(2.))
                .font_family(theme::display())
                .text_size(theme::font(palette.typography.empty_title_size))
                .font_weight(palette.weight(palette.typography.empty_title_weight))
                .line_height(relative(1.25))
                .text_color(palette.ink)
                .child(title),
        )
        .child(
            div()
                .max_w(px(380.))
                .text_center()
                .text_size(theme::font(13.))
                .line_height(relative(1.55))
                .text_color(palette.ink2)
                .child(hint),
        )
        .when_some(action, |this, action| {
            this.child(div().mt(px(4.)).child(action))
        })
        .into_any_element()
}

/// Framework 占位状态：空槽（well 底 + 斜线阴影）与一句话；加载中在槽内放墨色转环。
fn framework_state(
    palette: &Palette,
    leading: Option<IconName>,
    title: SharedString,
    hint: SharedString,
    action: Option<AnyElement>,
    loading: bool,
) -> AnyElement {
    let slot = div()
        .relative()
        .w(px(132.))
        .h(px(84.))
        .flex_shrink_0()
        .rounded(px(palette.shape.segment_track_radius))
        .border_1()
        .border_color(palette.hairline_strong)
        .bg(palette.surface2)
        .overflow_hidden()
        .flex()
        .items_center()
        .justify_center()
        .child(framework_hatch(palette))
        .child(if loading {
            div()
                .relative()
                .child(loading_spinner("page-loading", 28., palette.ink2))
                .into_any_element()
        } else if let Some(icon) = leading {
            Icon::new(icon)
                .size(px(26.))
                .text_color(palette.ink2)
                .into_any_element()
        } else {
            div().into_any_element()
        });
    div()
        .size_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(10.))
        .child(slot)
        .child(
            div()
                .pt(px(2.))
                .font_family(theme::display())
                .text_size(theme::font(palette.typography.empty_title_size))
                .font_weight(palette.weight(palette.typography.empty_title_weight))
                .line_height(relative(1.2))
                .text_color(palette.ink)
                .child(title),
        )
        .child(
            div()
                .max_w(px(380.))
                .text_center()
                .text_size(theme::font(13.))
                .line_height(relative(1.55))
                .text_color(palette.ink2)
                .child(hint),
        )
        .when_some(action, |this, action| {
            this.child(div().mt(px(4.)).child(action))
        })
        .into_any_element()
}

/// Apple 空态/加载态的 64px 玻璃圆球：全屏唯一允许的「插图」，内部只放墨色线性图标。
fn glass_orb(palette: &Palette, glyph: impl IntoElement) -> AnyElement {
    palette
        .glass_control(
            div().size(px(64.)).flex().items_center().justify_center(),
            999.,
        )
        .shadow(vec![
            BoxShadow::new(px(0.), px(4.), palette.shadow).blur_radius(px(16.)),
        ])
        .child(glyph)
        .into_any_element()
}

/// Apple 占位状态布局：玻璃圆球 + Bold 标题 + 钛色说明。
fn apple_state_layout(
    palette: &Palette,
    leading: AnyElement,
    title: SharedString,
    hint: SharedString,
    action: Option<AnyElement>,
) -> AnyElement {
    div()
        .size_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(12.))
        .child(leading)
        .child(
            div()
                .pt(px(2.))
                .font_family(theme::display())
                .text_size(theme::font(23.))
                .font_weight(FontWeight::BOLD)
                .line_height(relative(1.2))
                .text_color(palette.ink)
                .child(title),
        )
        .child(
            div()
                .max_w(px(400.))
                .text_center()
                .text_size(theme::font(13.))
                .line_height(relative(1.55))
                .text_color(palette.ink2)
                .child(hint),
        )
        .when_some(action, |this, action| this.child(action))
        .into_any_element()
}

/// 占位状态的公共布局：指示器、标题、提示与可选操作。
fn state_layout(
    palette: &Palette,
    leading: AnyElement,
    title: SharedString,
    hint: SharedString,
    action: Option<AnyElement>,
    display_title: bool,
    title_size: f32,
) -> AnyElement {
    let title_el = div()
        .pt(px(2.))
        .text_size(theme::font(title_size))
        .when(display_title, |this| {
            this.font_family(theme::display())
                .font_weight(palette.weight(palette.typography.empty_title_weight))
                .line_height(relative(1.18))
        })
        .when(!display_title, |this| this.font_weight(theme::LABEL_WEIGHT))
        .text_color(palette.ink)
        .child(title);
    div()
        .size_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(if display_title { 10. } else { 9. }))
        .child(leading)
        .child(title_el)
        .child(
            div()
                .max_w(px(360.))
                .text_center()
                .text_size(theme::font(if display_title { 12. } else { 12.5 }))
                .line_height(relative(1.55))
                .text_color(if display_title {
                    palette.ink2
                } else {
                    palette.ink3
                })
                .child(hint),
        )
        .when_some(action, |this, action| this.child(action))
        .into_any_element()
}

/// 分段选项的点击回调。
type SegmentClick = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// 分段控件的一个选项。
/// Nomos 分段选择：一排文字、无轨道底；选中项文字转墨 Medium，下方一根 16×2 蓝钢短针
/// 随选项滑动；计数降为 10.5 细体石墨灰。
/// IKEA 分段：一排分类 chip（胶囊）。选中项黑底白字粗体，未选中白底 + 1px 灰线框；
/// 与参考图分类 chip 一致，不画滑动胶囊，计数跟在标签后（选中用反白小字）。
fn ikea_segmented(_control: SharedString, palette: &Palette, segments: Vec<Segment>) -> AnyElement {
    let palette = *palette;
    let pill_bg = palette.components.choice_pill;
    let pill_fg = palette.components.choice_pill_text;
    let mut track = div()
        .flex()
        .items_center()
        .gap(px(8.))
        .h(px(34.))
        .flex_shrink_0();
    for segment in segments {
        let Segment {
            id,
            label,
            icon,
            symbol: _,
            count,
            selected,
            on_click,
        } = segment;
        let mut chip = div()
            .id(id)
            .h(px(30.))
            .px(px(14.))
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .gap(px(5.))
            .rounded(px(999.))
            .border_1()
            .border_color(if selected {
                pill_bg
            } else {
                palette.ikea.map_or(palette.hairline, |skin| skin.line)
            })
            .bg(if selected { pill_bg } else { palette.surface1 })
            .text_size(theme::font(13.))
            .font_weight(if selected {
                FontWeight::BOLD
            } else {
                FontWeight::NORMAL
            })
            .text_color(if selected { pill_fg } else { palette.ink2 })
            .whitespace_nowrap()
            .cursor_pointer()
            .hover(move |style| {
                if selected {
                    style
                } else {
                    style.bg(palette.hover).text_color(palette.ink)
                }
            })
            .when_some(icon.filter(|_| selected), |this, icon| {
                this.child(Icon::new(icon).size(px(13.)).text_color(pill_fg))
            })
            .child(label)
            .when_some(count, |this, count| {
                this.child(
                    div()
                        .font_family(crate::ui::ikea::numeric())
                        .text_size(theme::font(11.))
                        .font_weight(FontWeight::BOLD)
                        .text_color(if selected {
                            pill_fg.opacity(0.78)
                        } else {
                            palette.ink3
                        })
                        .child(count.to_string()),
                )
            });
        if let Some(handler) = on_click {
            chip = chip.on_click(handler);
        }
        track = track.child(chip);
    }
    track.into_any_element()
}

/// Monzo 分段胶囊（§7.5）：内层选项 32 高、14 Medium；选中深海军蓝实心白字，未选白底 slate 字；
/// 轨道为淡蓝灰完整胶囊（内边距 3，外高 38）。
fn monzo_segmented(
    _control: SharedString,
    palette: &Palette,
    segments: Vec<Segment>,
) -> AnyElement {
    let monzo = palette
        .monzo
        .expect("monzo_segmented requires monzo palette");
    let mut track = div()
        .flex()
        .items_center()
        .gap(px(4.))
        .p(px(3.))
        .h(px(38.))
        .rounded(px(999.))
        .bg(monzo.segment_track)
        .flex_shrink_0();
    for segment in segments {
        let Segment {
            id,
            label,
            icon,
            symbol,
            count,
            selected,
            on_click,
        } = segment;
        let fg = if selected {
            palette.components.choice_pill_text
        } else {
            palette.components.choice_text
        };
        let mut pill = div()
            .id(id)
            .h(px(32.))
            .px(px(13.))
            .flex()
            .items_center()
            .justify_center()
            .gap(px(5.))
            .rounded(px(999.))
            .bg(if selected {
                palette.components.choice_pill
            } else {
                palette.surface1
            })
            .font_family(crate::ui::monzo::sans())
            .text_size(theme::font(14.))
            .font_weight(FontWeight::MEDIUM)
            .line_height(relative(1.))
            .text_color(fg)
            .whitespace_nowrap()
            .flex_shrink_0()
            .cursor_pointer()
            .when(!selected, |this| {
                this.hover(move |style| style.bg(palette.surface2).text_color(palette.ink))
            })
            .when_some(icon, |this, icon| {
                this.child(Icon::new(icon).size(px(13.)).text_color(fg))
            })
            .when_some(symbol, |this, (kind, behind)| {
                this.child(status_symbol(palette, kind, behind, 12.))
            })
            .child(label)
            .when_some(count, |this, count| {
                this.child(
                    div()
                        .font_family(crate::ui::monzo::sans())
                        .text_size(theme::font(12.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(if selected {
                            fg.opacity(0.8)
                        } else {
                            palette.ink3
                        })
                        .child(count.to_string()),
                )
            });
        if let Some(handler) = on_click {
            pill = pill.on_click(handler);
        }
        track = track.child(pill);
    }
    track.into_any_element()
}

/// PlayStation 文字分段（DESIGN.md boards / control center）：无轨道无胶囊，五个文字标签全部露出；
/// 选中项白色 Medium + 底部一道 2pt PS Blue 短下划线，未选 Mist；计数在玻璃小胶囊里。
fn playstation_segmented(
    _control: SharedString,
    palette: &Palette,
    segments: Vec<Segment>,
) -> AnyElement {
    let Some(ps) = palette.playstation else {
        return div().into_any_element();
    };
    div()
        .flex()
        .items_center()
        .gap(px(6.))
        .flex_shrink_0()
        .children(segments.into_iter().map(|segment| {
            let Segment {
                id,
                label,
                icon,
                symbol,
                count,
                selected,
                on_click,
            } = segment;
            let fg = if selected { ps.white } else { ps.mist };
            let mut option = div()
                .id(id)
                .relative()
                .h(px(32.))
                .px(px(9.))
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .gap(px(5.))
                .cursor_pointer()
                .whitespace_nowrap()
                .font_family(crate::ui::playstation::sans())
                .text_size(theme::font(14.))
                .font_weight(if selected {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::NORMAL
                })
                .line_height(relative(1.))
                .text_color(fg)
                .when(!selected, |this| {
                    this.hover(move |style| style.text_color(ps.white))
                })
                .when_some(icon, |this, icon| {
                    this.child(Icon::new(icon).size(px(13.)).text_color(fg))
                })
                .when_some(symbol, |this, (kind, behind)| {
                    this.child(status_symbol(palette, kind, behind, 12.))
                })
                .when_some(count, |this, count| {
                    this.child(
                        div()
                            .h(px(18.))
                            .px(px(6.))
                            .flex()
                            .items_center()
                            .rounded(px(999.))
                            .bg(ps.tile)
                            .font_family(crate::ui::playstation::sans())
                            .text_size(theme::font(10.5))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(if selected { ps.white } else { ps.mist })
                            .child(count.to_string()),
                    )
                })
                .child(label)
                .when(selected, |this| {
                    // 选中下划线：白色文字下方 2pt PS Blue 短线（全屏小面积强调）。
                    this.child(
                        div()
                            .absolute()
                            .bottom(px(1.))
                            .left(px(12.))
                            .right(px(12.))
                            .h(px(2.))
                            .rounded(px(999.))
                            .bg(ps.ps_blue),
                    )
                });
            if let Some(handler) = on_click {
                option = option.on_click(handler);
            }
            option
        }))
        .into_any_element()
}

/// Tailscale 分段（控制台式下划线 Tab）：无轨道无胶囊；选中项 ink-0 Medium + 底部 2pt 蓝线，
/// 未选项 ink-2；计数降为 11.5 细字，语义状态符号跟随文字。
fn tailscale_segmented(
    _control: SharedString,
    palette: &Palette,
    style: SegmentStyle,
    segments: Vec<Segment>,
) -> AnyElement {
    let Some(ts) = palette.tailscale else {
        return div().into_any_element();
    };
    div()
        .flex()
        .items_center()
        .gap(px(20.))
        .h(px(36.))
        .flex_shrink_0()
        .font_family(theme::sans())
        .children(segments.into_iter().map(|segment| {
            let Segment {
                id,
                label,
                icon,
                symbol,
                count,
                selected,
                on_click,
            } = segment;
            let fg = if selected { ts.ink0 } else { palette.ink2 };
            let mut option = div()
                .id(id)
                .relative()
                .h(px(36.))
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .gap(px(5.))
                .cursor_pointer()
                .whitespace_nowrap()
                .text_size(theme::font(13.))
                .font_weight(if selected {
                    FontWeight::MEDIUM
                } else {
                    FontWeight::NORMAL
                })
                .text_color(fg)
                .when(!selected, |this| {
                    this.hover(move |style| style.text_color(ts.ink0))
                })
                .on_click(move |event, window, cx| {
                    if let Some(handler) = &on_click {
                        handler(event, window, cx);
                    }
                });
            if style.shows_label() {
                if let Some(icon) = icon {
                    option = option.child(Icon::new(icon).size(px(13.)).text_color(fg));
                }
                if let Some((kind, behind)) = symbol {
                    option = option.child(status_symbol(palette, kind, behind, 12.));
                }
                option = option.child(label);
                if let Some(count) = count
                    && style.shows_count()
                {
                    option = option.child(
                        div()
                            .font_family(theme::mono())
                            .text_size(theme::font(11.))
                            .text_color(if selected { palette.ink2 } else { palette.ink3 })
                            .child(count.to_string()),
                    );
                }
            } else if let Some(icon) = icon {
                option = option.child(Icon::new(icon).size(px(15.)).text_color(fg));
            } else {
                option = option.child(label);
            }
            if selected {
                option = option.child(
                    div()
                        .absolute()
                        .left(px(0.))
                        .right(px(0.))
                        .bottom(px(2.))
                        .h(px(2.))
                        .bg(palette.accent),
                );
            }
            option
        }))
        .into_any_element()
}

/// Procreate 分段（选中即蓝）：无轨道无胶囊；选中项蓝字 Medium + 下方 2pt 蓝色短线，
/// 未选项次级灰字；计数降为 11.5 细字，图标只跟着文字走。
fn procreate_segmented(
    _control: SharedString,
    palette: &Palette,
    style: SegmentStyle,
    segments: Vec<Segment>,
) -> AnyElement {
    let Some(p) = palette.procreate else {
        return div().into_any_element();
    };
    div()
        .flex()
        .items_center()
        .gap(px(18.))
        .h(px(36.))
        .flex_shrink_0()
        .font_family(crate::ui::procreate::sans())
        .children(segments.into_iter().map(|segment| {
            let Segment {
                id,
                label,
                icon,
                symbol,
                count,
                selected,
                on_click,
            } = segment;
            let fg = if selected { p.blue } else { p.ink2 };
            let mut option = div()
                .id(id)
                .relative()
                .h(px(36.))
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .gap(px(5.))
                .cursor_pointer()
                .whitespace_nowrap()
                .text_size(theme::font(13.))
                .font_weight(if selected {
                    FontWeight::MEDIUM
                } else {
                    FontWeight::NORMAL
                })
                .text_color(fg)
                .when(!selected, |this| {
                    this.hover(move |style| style.text_color(p.ink))
                })
                .on_click(move |event, window, cx| {
                    if let Some(handler) = &on_click {
                        handler(event, window, cx);
                    }
                });
            if style.shows_label() {
                if let Some(icon) = icon {
                    option = option.child(Icon::new(icon).size(px(13.)).text_color(fg));
                }
                if let Some((kind, behind)) = symbol {
                    option = option.child(status_symbol(palette, kind, behind, 12.));
                }
                option = option.child(label);
                if let Some(count) = count
                    && style.shows_count()
                {
                    option = option.child(
                        div()
                            .text_size(theme::font(11.5))
                            .text_color(if selected {
                                p.blue.opacity(0.8)
                            } else {
                                p.ink3
                            })
                            .child(count.to_string()),
                    );
                }
            } else if let Some(icon) = icon {
                option = option.child(Icon::new(icon).size(px(15.)).text_color(fg));
            } else {
                option = option.child(label);
            }
            if selected {
                option = option.child(
                    div()
                        .absolute()
                        .left(px(0.))
                        .right(px(0.))
                        .bottom(px(3.))
                        .h(px(2.))
                        .rounded(px(1.))
                        .bg(p.blue),
                );
            }
            option
        }))
        .into_any_element()
}

/// 分类文字 Tab：一排文字、无轨道无胶囊；选中墨色 Regular + 文字下方一道逐段笔压的手绘墨线，
/// 墨线随选项 250ms 滑动；未选 Graphite，计数为 Garamond 衬线小数字。
fn remarkable_segmented(
    control: SharedString,
    palette: &Palette,
    _style: SegmentStyle,
    segments: Vec<Segment>,
) -> AnyElement {
    let Some(skin) = palette.remarkable else {
        return div().into_any_element();
    };
    let selected = segments
        .iter()
        .position(|segment| segment.selected)
        .unwrap_or(0);
    let track_key = SharedString::from(format!("seg:{control}"));
    let item_key = |index: usize| SharedString::from(format!("seg:{control}:{index}"));
    let geometry = SEGMENT_ANCHORS.with(|anchors| {
        let anchors = anchors.borrow();
        let track = anchors.get(&track_key)?;
        let item = anchors.get(&item_key(selected))?;
        Some(Pill {
            left: f32::from(item.left() - track.left()),
            width: f32::from(item.size.width),
        })
    });
    let (from, to, generation) = SEGMENT_SLIDES.with(|slides| {
        let mut slides = slides.borrow_mut();
        let slide = slides.entry(control.clone()).or_insert(Slide {
            selected,
            generation: 0,
            from: None,
            to: geometry,
        });
        update_slide(slide, selected, geometry)
    });
    let mut track = div()
        .id(SharedString::from(format!("segmented:{control}")))
        .relative()
        .flex()
        .items_center()
        .gap(px(18.))
        .h(px(34.))
        .flex_shrink_0()
        .on_prepaint(remember_segment_anchor(track_key.clone()));
    if let Some(to) = to {
        let width = (to.width - 4.).max(14.);
        let left = to.left + (to.width - width) / 2.;
        let underline = div()
            .absolute()
            .left(px(left))
            .bottom(px(2.))
            .w(px(width))
            .h(px(5.))
            .child(crate::ui::remarkable::ink_underline(palette));
        let underline = match (from, generation > 0) {
            (Some(from), true) if !icon_motion::still() && from != to => {
                let from_w = (from.width - 4.).max(14.);
                let from_left = from.left + (from.width - from_w) / 2.;
                underline
                    .with_animation(
                        ElementId::NamedInteger(
                            SharedString::from(format!("seg-slide:{control}")),
                            generation,
                        ),
                        Animation::new(Duration::from_millis(250)),
                        move |el, delta| {
                            let t = theme::ease_move(delta);
                            el.left(px(from_left + (left - from_left) * t))
                                .w(px(from_w + (width - from_w) * t))
                        },
                    )
                    .into_any_element()
            }
            _ => underline.into_any_element(),
        };
        track = track.child(underline);
    }
    for (index, segment) in segments.into_iter().enumerate() {
        let Segment {
            id,
            label,
            count,
            on_click,
            ..
        } = segment;
        let chosen = index == selected;
        let option = div()
            .id(id)
            .relative()
            .h(px(34.))
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .gap(px(5.))
            .cursor_pointer()
            .whitespace_nowrap()
            .text_size(theme::font(13.5))
            .font_weight(FontWeight::NORMAL)
            .text_color(if chosen { skin.ink } else { skin.graphite })
            .when(!chosen, |this| {
                this.hover(move |style| style.text_color(palette.ink))
            })
            .on_click(move |event, window, cx| {
                if let Some(handler) = &on_click {
                    handler(event, window, cx);
                }
            })
            .on_prepaint(remember_segment_anchor(item_key(index)))
            .child(label)
            .when_some(count, |this, count| {
                this.child(
                    div()
                        .font_family(crate::ui::remarkable::serif())
                        .text_size(theme::font(12.))
                        .text_color(if chosen { skin.graphite } else { palette.ink3 })
                        .child(count.to_string()),
                )
            });
        track = track.child(option);
    }
    track.into_any_element()
}

/// Nomos 分段选择：一排文字、无轨道底；选中项文字转墨 Medium，下方一根 16×2 蓝钢短针
/// 随选项滑动；计数降为 10.5 细体石墨灰。
fn nomos_segmented(
    control: SharedString,
    palette: &Palette,
    style: SegmentStyle,
    segments: Vec<Segment>,
) -> AnyElement {
    let Some(nomos) = palette.nomos else {
        return div().into_any_element();
    };
    const NEEDLE: f32 = 16.;
    let selected = segments
        .iter()
        .position(|segment| segment.selected)
        .unwrap_or(0);
    let track_key = SharedString::from(format!("seg:{control}"));
    let item_key = |index: usize| SharedString::from(format!("seg:{control}:{index}"));
    let geometry = SEGMENT_ANCHORS.with(|anchors| {
        let anchors = anchors.borrow();
        let track = anchors.get(&track_key)?;
        let item = anchors.get(&item_key(selected))?;
        Some(Pill {
            left: f32::from(item.left() - track.left()),
            width: f32::from(item.size.width),
        })
    });
    let (from, to, generation) = SEGMENT_SLIDES.with(|slides| {
        let mut slides = slides.borrow_mut();
        let slide = slides.entry(control.clone()).or_insert(Slide {
            selected,
            generation: 0,
            from: None,
            to: geometry,
        });
        update_slide(slide, selected, geometry)
    });
    let mut track = div()
        .id(SharedString::from(format!("segmented:{control}")))
        .relative()
        .flex()
        .items_center()
        .gap(px(18.))
        .h(px(34.))
        .flex_shrink_0()
        .on_prepaint(remember_segment_anchor(track_key.clone()));
    if let Some(to) = to {
        let centered = (to.width - NEEDLE).max(0.) / 2.;
        let needle = div()
            .absolute()
            .left(px(to.left + centered))
            .bottom(px(0.))
            .w(px(NEEDLE))
            .h(px(2.))
            .rounded(px(1.))
            .bg(nomos.blue);
        let needle = match (from, generation > 0) {
            (Some(from), true) if !icon_motion::still() && from != to => {
                let from_left = from.left + (from.width - NEEDLE).max(0.) / 2.;
                let to_left = to.left + centered;
                needle
                    .with_animation(
                        ElementId::NamedInteger(
                            SharedString::from(format!("seg-slide:{control}")),
                            generation,
                        ),
                        Animation::new(Duration::from_millis(250)),
                        move |needle, delta| {
                            let t = theme::ease_move(delta);
                            needle.left(px(from_left + (to_left - from_left) * t))
                        },
                    )
                    .into_any_element()
            }
            _ => needle.into_any_element(),
        };
        track = track.child(needle);
    }
    for (index, segment) in segments.into_iter().enumerate() {
        let Segment {
            id,
            label,
            icon,
            symbol,
            count,
            selected: _,
            on_click,
        } = segment;
        let chosen = index == selected;
        let option_control = SharedString::from(format!("{track_key}:{index}"));
        let mut option = div()
            .id(id)
            .relative()
            .h(px(34.))
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .gap(px(5.))
            .cursor_pointer()
            .whitespace_nowrap()
            .text_size(theme::font(13.5))
            .font_weight(if chosen {
                FontWeight::MEDIUM
            } else {
                FontWeight::NORMAL
            })
            .text_color(if chosen { palette.ink } else { palette.ink2 })
            .when(!chosen, |this| {
                this.hover(move |style| style.text_color(palette.ink))
            })
            .on_click(move |event, window, cx| {
                if let Some(handler) = &on_click {
                    handler(event, window, cx);
                }
            })
            .on_prepaint(remember_segment_anchor(item_key(index)));
        if style.shows_label() {
            option = option.child(label);
        }
        if let Some(count) = count
            && style.shows_count()
        {
            option = option.child(
                div()
                    .font_family(theme::display())
                    .text_size(theme::font(10.5))
                    .font_weight(FontWeight::LIGHT)
                    .text_color(nomos.graphite)
                    .child(count.to_string()),
            );
        }
        if !chosen && icon.is_some() && symbol.is_none() {
            option = option.child(icon_motion::icon_probe(&option_control));
        }
        track = track.child(option);
    }
    track.into_any_element()
}

pub struct Segment {
    id: SharedString,
    label: SharedString,
    icon: Option<IconName>,
    symbol: Option<(StatusKind, u32)>,
    count: Option<usize>,
    selected: bool,
    on_click: Option<SegmentClick>,
}

impl Segment {
    pub fn new(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        selected: bool,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            symbol: None,
            count: None,
            selected,
            on_click: None,
        }
    }

    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// 用状态符号替代图标（筛选分段使用）。
    pub fn symbol(mut self, kind: StatusKind, behind: u32) -> Self {
        self.symbol = Some((kind, behind));
        self
    }

    pub fn count(mut self, count: usize) -> Self {
        self.count = Some(count);
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Pill {
    left: f32,
    width: f32,
}

struct Slide {
    selected: usize,
    /// 选择每变化一次加一，用作动画 id，确保每次切换都重新滑动。
    generation: u64,
    from: Option<Pill>,
    to: Option<Pill>,
}

thread_local! {
    static SEGMENT_ANCHORS: RefCell<HashMap<SharedString, Bounds<Pixels>>> =
        RefCell::new(HashMap::new());
    static SEGMENT_SLIDES: RefCell<HashMap<SharedString, Slide>> = RefCell::new(HashMap::new());
}

/// 记录轨道或选项的窗口坐标；几何变化时请求一次重绘，让胶囊在下一帧就位。
fn remember_segment_anchor(
    key: SharedString,
) -> impl Fn(Bounds<Pixels>, &mut Window, &mut App) + 'static {
    move |bounds, window, cx| {
        let changed = SEGMENT_ANCHORS
            .with(|anchors| anchors.borrow_mut().insert(key.clone(), bounds) != Some(bounds));
        if changed {
            let view = window.current_view();
            window.defer(cx, move |_, cx| cx.notify(view));
        }
    }
}

/// 推进一次分段控件的滑动状态：选择变化时把旧胶囊位置记为起点，
/// 代号加一以重启动画；同一选择的重绘保持代号不变。
fn update_slide(
    slide: &mut Slide,
    selected: usize,
    geometry: Option<Pill>,
) -> (Option<Pill>, Option<Pill>, u64) {
    if slide.selected != selected {
        slide.from = slide.to;
        slide.selected = selected;
        slide.generation += 1;
    }
    if geometry.is_some() {
        slide.to = geometry;
    }
    (slide.from, slide.to, slide.generation)
}

pub use gfs_session::SegmentStyle;

/// 按表格可用宽度选择分段控件的紧凑层级；阈值随字号缩放。
pub fn segment_style(table_width: f32) -> SegmentStyle {
    let scale = f32::from(theme::font(13.)) / 13.;
    SegmentStyle::for_width(table_width, scale)
}

/// Playdate 分段：机身上的反白选中条（圆角 4、墨黑底 + 黄字 + Semibold），未选丝印黑文字；
/// 无轨道；任何宽度都保留文字标签。
fn playdate_segmented(
    _control: SharedString,
    palette: &Palette,
    style: SegmentStyle,
    segments: Vec<Segment>,
) -> AnyElement {
    let Some(pd) = palette.playdate else {
        return div().into_any_element();
    };
    div()
        .flex()
        .items_center()
        .gap(px(2.))
        .flex_shrink_0()
        .children(segments.into_iter().map(|segment| {
            let Segment {
                id,
                label,
                icon,
                symbol: _,
                count,
                selected,
                on_click,
            } = segment;
            let fg = if selected { palette.canvas } else { pd.ink };
            let mut option = div()
                .id(id)
                .h(px(28.))
                .px(px(9.))
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .gap(px(5.))
                .rounded(px(palette.shape.segment_pill_radius))
                .cursor_pointer()
                .whitespace_nowrap()
                .text_size(theme::font(12.5))
                .font_weight(if selected {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::NORMAL
                })
                .text_color(fg)
                .when(selected, |this| this.bg(pd.ink))
                .when(!selected, |this| {
                    this.hover(move |style| style.bg(pd.shade))
                })
                .on_click(move |event, window, cx| {
                    if let Some(handler) = &on_click {
                        handler(event, window, cx);
                    }
                });
            if let Some(icon) = icon {
                option = option.child(Icon::new(icon).size(px(13.)).text_color(fg));
            }
            // 掌机分段始终保留文字标签（参考图：键帽式分段 + 中文）。
            option = option.child(label);
            if let Some(count) = count
                && style.shows_count()
            {
                option = option.child(
                    div()
                        .text_size(theme::font(11.))
                        .font_weight(FontWeight::NORMAL)
                        .text_color(fg)
                        .child(count.to_string()),
                );
            }
            option
        }))
        .into_any_element()
}

/// 分段控件：默认皮肤 surface-1 轨道 + 可滑动 surface-2 胶囊；Apple 皮肤为
/// 玻璃胶囊轨道 + 墨色玻璃选中胶囊（白字 semibold）+ 钛色未选项。
/// Amie 日历本切换：无轨道底；未选灰字无彩点无粉彩；选中墨色胶囊 + 白字 + 白 5px 圆点（暗色自动反相）。
fn amie_segmented(palette: &Palette, style: SegmentStyle, segments: Vec<Segment>) -> AnyElement {
    let palette = *palette;
    let clear = palette.canvas.opacity(0.);
    div()
        .flex()
        .items_center()
        .gap(px(4.))
        .flex_shrink_0()
        .children(segments.into_iter().map(|segment| {
            let Segment {
                id,
                label,
                icon,
                symbol: _,
                count,
                selected,
                on_click,
            } = segment;
            let fg = if selected {
                palette.components.choice_pill_text
            } else {
                palette.components.choice_text
            };
            let mut option = div()
                .id(id)
                .h(px(30.))
                .px(px(if style.shows_label() { 12. } else { 8. }))
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .gap(px(6.))
                .rounded(px(999.))
                .cursor_pointer()
                .whitespace_nowrap()
                .text_size(theme::font(12.5))
                .font_weight(FontWeight::MEDIUM)
                .text_color(fg)
                .when(selected, |this| this.bg(palette.components.choice_pill))
                .when(!selected, |this| {
                    this.hover(move |style| {
                        style
                            .bg(palette.components.menu_hover)
                            .text_color(palette.ink)
                    })
                })
                .on_click(move |event, window, cx| {
                    if let Some(handler) = &on_click {
                        handler(event, window, cx);
                    }
                });
            if style.shows_label() {
                option = option.child(label);
            } else if let Some(icon) = icon {
                option = option.child(Icon::new(icon).size(px(13.)).text_color(fg));
            } else {
                option = option.child(label);
            }
            if let Some(count) = count
                && style.shows_count()
                && style.shows_label()
            {
                option = option.child(
                    div()
                        .text_size(theme::font(11.))
                        .font_weight(FontWeight::NORMAL)
                        .text_color(fg.opacity(0.8))
                        .child(count.to_string()),
                );
            }
            // 只有选中项在胶囊内带一颗白点（暗色反相为深墨点）；未选一律不带点。
            if selected {
                option = option.child(div().size(px(5.)).rounded_full().bg(fg));
            }
            let _ = clear;
            option
        }))
        .into_any_element()
}

pub fn segmented(
    control: impl Into<SharedString>,
    palette: &Palette,
    style: SegmentStyle,
    segments: Vec<Segment>,
) -> AnyElement {
    if palette.amie.is_some() {
        return amie_segmented(palette, style, segments);
    }
    if palette.playdate.is_some() {
        return playdate_segmented(control.into(), palette, style, segments);
    }
    if palette.teenage.is_some() {
        return teenage_segmented(control.into(), palette, style, segments);
    }
    if palette.ikea.is_some() {
        return ikea_segmented(control.into(), palette, segments);
    }
    if palette.monzo.is_some() {
        return monzo_segmented(control.into(), palette, segments);
    }
    if palette.playstation.is_some() {
        return playstation_segmented(control.into(), palette, segments);
    }
    if palette.procreate.is_some() {
        return procreate_segmented(control.into(), palette, style, segments);
    }
    if palette.tailscale.is_some() {
        return tailscale_segmented(control.into(), palette, style, segments);
    }
    if palette.remarkable.is_some() {
        return remarkable_segmented(control.into(), palette, style, segments);
    }
    if palette.nomos.is_some() {
        return nomos_segmented(control.into(), palette, style, segments);
    }
    if palette.nomos.is_some() {
        return nomos_segmented(control.into(), palette, style, segments);
    }
    let palette = *palette;
    let flat = palette.shape.flat;
    let glass = palette.glass_effect;
    let figma = palette.figma.is_some();
    let framework = palette.framework.is_some();
    let feishu = palette.feishu.is_some();
    let (track_bg, pill_bg, pill_border, selected_fg, selected_muted, unselected_fg) = if feishu {
        // Feishu 视图标签栏：无轨道底，未选 N600，选中主蓝 Medium + 2pt 蓝色下划线。
        let feishu_skin = palette.feishu.expect("feishu segmented");
        (
            palette.canvas.opacity(0.),
            feishu_skin.primary,
            palette.canvas.opacity(0.),
            feishu_skin.primary,
            feishu_skin.primary.opacity(0.72),
            palette.ink2,
        )
    } else if framework {
        // Framework：well 轨道（槽位）+ 1pt ink 描边的 sheet 选中键。
        let cp = palette.components;
        (
            cp.choice_track,
            cp.choice_pill,
            cp.choice_pill_border,
            cp.choice_pill_text,
            palette.ink2,
            cp.choice_text,
        )
    } else if figma {
        let cp = palette.components;
        (
            cp.choice_track,
            cp.choice_pill,
            cp.choice_pill_border,
            cp.choice_pill_text,
            palette.ink3,
            cp.choice_text,
        )
    } else if glass {
        let cp = palette.components;
        (
            palette.surface2,
            cp.choice_pill,
            cp.choice_pill_border,
            cp.choice_pill_text,
            cp.choice_pill_text.opacity(0.72),
            cp.choice_text,
        )
    } else {
        (
            if flat {
                palette.surface2
            } else {
                palette.surface1
            },
            if flat {
                palette.action
            } else {
                palette.surface2
            },
            if flat {
                palette.action
            } else {
                palette.hairline
            },
            if flat { palette.on_action } else { palette.ink },
            if flat {
                palette.on_action.opacity(0.72)
            } else {
                palette.ink2
            },
            if flat { palette.ink2 } else { palette.ink3 },
        )
    };
    let hover_bg = if feishu {
        palette.feishu.map_or(palette.hover, |skin| skin.blue_wash)
    } else {
        palette.hover
    };
    let hover_fg = if flat || glass || figma || framework || feishu {
        palette.ink
    } else {
        palette.ink2
    };
    let pad = if feishu {
        0.
    } else if glass {
        3.
    } else {
        2.
    };
    let option_h = if glass {
        34.
    } else if feishu {
        32.
    } else if framework {
        28.
    } else {
        26.
    };
    let control: SharedString = control.into();
    let selected = segments
        .iter()
        .position(|segment| segment.selected)
        .unwrap_or(0);
    let track_key = SharedString::from(format!("seg:{control}"));
    let item_key = |index: usize| SharedString::from(format!("seg:{control}:{index}"));
    let geometry = SEGMENT_ANCHORS.with(|anchors| {
        let anchors = anchors.borrow();
        let track = anchors.get(&track_key)?;
        let item = anchors.get(&item_key(selected))?;
        Some(Pill {
            left: f32::from(item.left() - track.left()),
            width: f32::from(item.size.width),
        })
    });
    // 选择变化时记下旧几何与新几何；首次布局不播放滑动。
    let (from, to, generation) = SEGMENT_SLIDES.with(|slides| {
        let mut slides = slides.borrow_mut();
        let slide = slides.entry(control.clone()).or_insert(Slide {
            selected,
            generation: 0,
            from: None,
            to: geometry,
        });
        update_slide(slide, selected, geometry)
    });
    let mut track = div()
        .id(SharedString::from(format!("segmented:{control}")))
        .relative()
        .flex()
        .items_center()
        .gap(px(if feishu { 4. } else { 2. }))
        .p(px(pad))
        .flex_shrink_0()
        .rounded(px(palette.shape.segment_track_radius))
        .bg(track_bg)
        .when(feishu, |this| this.h(px(34.)))
        .when(glass, |this| {
            this.h(px(40.))
                .border_1()
                .border_color(palette.hairline)
                .shadow(vec![rim_shadow(palette.glass_rim_top)])
        })
        .on_prepaint(remember_segment_anchor(track_key.clone()));
    if let Some(to) = to {
        let pill = if feishu {
            // 视图标签栏的选中标记：2pt 主蓝下划线，随选项滑动。
            div()
                .absolute()
                .left(px(to.left))
                .bottom(px(0.))
                .w(px(to.width))
                .h(px(2.))
                .rounded(px(1.))
                .bg(pill_bg)
        } else {
            div()
                .absolute()
                .top(px(pad))
                .bottom(px(pad))
                .left(px(to.left))
                .w(px(to.width))
                .rounded(px(palette.shape.segment_pill_radius))
                .bg(pill_bg)
                .border_1()
                .border_color(pill_border)
                .when(glass, |this| {
                    this.shadow(vec![rim_shadow(palette.ink_rim_top)])
                })
                .when(figma, |this| {
                    let shadow = palette.figma.map_or(palette.hairline, |skin| skin.shadow);
                    this.shadow(vec![
                        BoxShadow::new(px(0.), px(1.), shadow.opacity(0.65)).blur_radius(px(2.)),
                    ])
                })
        };
        let pill = match (from, generation > 0) {
            (Some(from), true) if !icon_motion::still() && from != to => pill
                .with_animation(
                    ElementId::NamedInteger(
                        SharedString::from(format!("seg-slide:{control}")),
                        generation,
                    ),
                    Animation::new(Duration::from_millis(250)),
                    move |pill, delta| {
                        let t = theme::ease_move(delta);
                        let left = from.left + (to.left - from.left) * t;
                        let width = from.width + (to.width - from.width) * t;
                        pill.left(px(left)).w(px(width))
                    },
                )
                .into_any_element(),
            _ => pill.into_any_element(),
        };
        track = track.child(pill);
    }
    for (index, segment) in segments.into_iter().enumerate() {
        let Segment {
            id,
            label,
            icon,
            symbol,
            count,
            selected: _,
            on_click,
        } = segment;
        let chosen = index == selected;
        let option_control = SharedString::from(format!("{track_key}:{index}"));
        let icon_only = !style.shows_label();
        let has_icon = icon.is_some() && symbol.is_none();
        let tip: SharedString = match count {
            Some(count) if !style.shows_count() => format!("{label} {count}").into(),
            _ => label.clone(),
        };
        let mut option = div()
            .id(id)
            .relative()
            .h(px(option_h))
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .gap(px(if glass { 6. } else { 5. }))
            .px(px(if icon_only {
                if glass { 0. } else { 8. }
            } else if glass {
                12.
            } else if figma || framework || feishu {
                10.
            } else {
                9.
            }))
            .when(glass && icon_only, |this| this.w(px(34.)))
            .rounded(px(palette.shape.segment_pill_radius))
            .cursor_pointer()
            .whitespace_nowrap()
            .text_size(theme::font(13.))
            .when(glass, |this| {
                this.font_weight(if chosen {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::MEDIUM
                })
            })
            .when(figma || framework || feishu, |this| {
                this.font_weight(if chosen {
                    FontWeight::MEDIUM
                } else {
                    FontWeight::NORMAL
                })
            })
            .text_color(if chosen { selected_fg } else { unselected_fg })
            // 首帧还没有测量结果：由选中项自己先画胶囊面，下一帧换成真正的胶囊。
            // Feishu 的选中标记是下划线，首帧不铺底色。
            .when(chosen && to.is_none() && !feishu, |this| this.bg(pill_bg))
            .when(!chosen, |this| {
                this.hover(move |style| style.bg(hover_bg).text_color(hover_fg))
            })
            .when(style != SegmentStyle::Full, |this| {
                this.tooltip(text_tooltip(tip.clone()))
            })
            .on_click(move |event, window, cx| {
                if let Some(handler) = &on_click {
                    handler(event, window, cx);
                }
            })
            .on_prepaint(remember_segment_anchor(item_key(index)));
        if let Some((kind, behind)) = symbol {
            option = option.child(status_symbol(&palette, kind, behind, 13.));
        } else if let Some(icon) = icon {
            let color = if chosen { selected_fg } else { unselected_fg };
            option = option.child(icon_motion::moving_icon(
                &option_control,
                icon,
                Some(color),
                Some(px(14.)),
            ));
        }
        if style.shows_label() {
            option = option.child(label);
        }
        if let Some(count) = count
            && style.shows_count()
        {
            option = option.child(
                div()
                    .when(framework, |this| {
                        this.font_family(theme::mono()).text_size(theme::font(10.5))
                    })
                    .when(!framework, |this| this.text_size(theme::font(12.)))
                    .text_color(if chosen {
                        selected_muted
                    } else {
                        unselected_fg
                    })
                    .child(count.to_string()),
            );
        }
        // 只有未选中项在悬停时播放图标动效。
        if !chosen && has_icon {
            option = option.child(icon_motion::icon_probe(&option_control));
        }
        track = track.child(option);
    }
    track.into_any_element()
}

/// 输入框面：默认皮肤 32px 高、8px 圆角、surface-1 底 + hairline 描边；
/// Apple 皮肤为 36px 高的玻璃胶囊（顶部受光描边，聚焦改为墨色描边与细焦点环）。
pub fn input_face(
    id: impl Into<ElementId>,
    palette: &Palette,
    focused: bool,
    _filled: bool,
    placeholder: Option<(&str, Pixels, Pixels)>,
    input: impl IntoElement,
) -> Stateful<Div> {
    if palette.amie.is_some() {
        return crate::ui::amie::input_face(id, palette, focused, placeholder, input);
    }
    if let Some(ts) = palette.tailscale {
        // Tailscale 输入框：33px 高、8pt 圆角白卡 + 1px edge 描边，聚焦换主蓝描边；
        // 纸面安静，无内阴影无渐变。
        let face = div()
            .relative()
            .size_full()
            .flex()
            .items_center()
            .rounded(px(palette.shape.control_radius))
            .border_1()
            .border_color(if focused { palette.accent } else { ts.edge })
            .bg(palette.surface1)
            .font_family(theme::sans())
            .text_color(ts.ink0)
            .when(!focused, |this| {
                this.hover(move |style| style.border_color(palette.ink3))
            })
            .when_some(placeholder, |this, (text, left, right)| {
                this.child(
                    div()
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .left(left)
                        .right(right)
                        .flex()
                        .items_center()
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .font_family(theme::sans())
                        .text_size(theme::font(13.))
                        .line_height(relative(1.25))
                        .text_color(palette.ink3)
                        .child(text.to_owned()),
                )
            })
            .child(input);
        return div().id(id).relative().h(px(33.)).child(face);
    }
    if let Some(p) = palette.procreate {
        // Procreate 输入框：34px 高、8pt 圆角、最深黑画布底 + 发丝线，聚焦换选中蓝细边。
        let face = div()
            .relative()
            .size_full()
            .flex()
            .items_center()
            .rounded(px(palette.shape.control_radius))
            .border_1()
            .border_color(if focused { p.blue } else { p.canvas_line })
            .bg(p.void)
            .font_family(crate::ui::procreate::sans())
            .text_color(p.stroke)
            .when(!focused, |this| {
                this.hover(move |style| style.border_color(p.ink3))
            })
            .when_some(placeholder, |this, (text, left, right)| {
                this.child(
                    div()
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .left(left)
                        .right(right)
                        .flex()
                        .items_center()
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .font_family(crate::ui::procreate::sans())
                        .text_size(theme::font(13.))
                        .line_height(relative(1.25))
                        .text_color(p.canvas_ink2)
                        .child(text.to_owned()),
                )
            })
            .child(input);
        return div().id(id).relative().h(px(34.)).child(face);
    }
    let palette = *palette;
    if let Some(rm) = palette.remarkable {
        // 纸面输入框：34px 高、Sheet 底、2px 圆角细墨框，聚焦转纯墨框、无焦点光晕。
        let border = if focused { rm.ink } else { palette.hairline };
        let face = div()
            .relative()
            .size_full()
            .flex()
            .items_center()
            .rounded(px(palette.shape.panel_radius))
            .border_1()
            .border_color(border)
            .bg(rm.sheet)
            .text_color(rm.ink)
            .when(!focused, |this| {
                this.hover(move |style| style.border_color(palette.hairline_strong))
            })
            .when_some(placeholder, |this, (text, left, right)| {
                this.child(
                    div()
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .left(left)
                        .right(right)
                        .flex()
                        .items_center()
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_size(theme::font(13.))
                        .line_height(relative(1.25))
                        .text_color(palette.ink3)
                        .child(text.to_owned()),
                )
            })
            .child(input);
        return div().id(id).relative().h(px(34.)).child(face);
    }
    let flat = palette.shape.flat;
    let glass = palette.glass_effect;
    if let Some(pd) = palette.playdate {
        // Playdate 输入框：一块嵌入式小屏——银灰底 + 2pt 丝印墨描边 + 8pt 圆角，字用像素黑。
        let face = div()
            .relative()
            .size_full()
            .flex()
            .items_center()
            .rounded(px(palette.shape.control_radius))
            .border_2()
            .border_color(if focused { pd.pixel } else { pd.ink })
            .bg(pd.screen)
            .text_color(pd.pixel)
            .when_some(placeholder, |this, (text, left, right)| {
                this.child(
                    div()
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .left(left)
                        .right(right)
                        .flex()
                        .items_center()
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_size(theme::font(13.))
                        .line_height(relative(1.25))
                        .text_color(pd.pixel)
                        .child(text.to_owned()),
                )
            })
            .child(input);
        return div().id(id).relative().h(px(34.)).child(face);
    }
    if let Some(ikea) = palette.ikea {
        // IKEA 输入框：34px 高、货架浅灰胶囊；聚焦换成白纸底 + 动作蓝描边，无光晕。
        let border = if focused {
            palette.components.input_focus_border
        } else {
            palette.components.input_bg
        };
        let face = div()
            .relative()
            .size_full()
            .flex()
            .items_center()
            .rounded(px(palette.shape.control_radius))
            .border_1()
            .border_color(border)
            .bg(if focused {
                palette.surface1
            } else {
                palette.components.input_bg
            })
            .text_color(palette.ink)
            .when(!focused, |this| {
                this.hover(move |style| style.border_color(ikea.line))
            })
            .when_some(placeholder, |this, (text, left, right)| {
                this.child(
                    div()
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .left(left)
                        .right(right)
                        .flex()
                        .items_center()
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_size(theme::font(13.))
                        .line_height(relative(1.25))
                        .text_color(palette.ink3)
                        .child(text.to_owned()),
                )
            })
            .child(input);
        return div().id(id).relative().h(px(34.)).child(face);
    }
    if palette.monzo.is_some() {
        // Monzo 输入框：38px 白色完整胶囊 + 1pt hair 软圈（非硬黑框），聚焦换深海军蓝环。
        let border = if focused {
            palette.components.input_focus_border
        } else {
            palette.components.input_border
        };
        let face = div()
            .relative()
            .size_full()
            .flex()
            .items_center()
            .rounded(px(palette.shape.control_radius))
            .border_1()
            .border_color(border)
            .bg(palette.components.input_bg)
            .font_family(crate::ui::monzo::sans())
            .text_color(palette.ink)
            .when(!focused, |this| {
                this.hover(move |style| style.border_color(palette.hairline_strong))
            })
            .when_some(placeholder, |this, (text, left, right)| {
                this.child(
                    div()
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .left(left)
                        .right(right)
                        .flex()
                        .items_center()
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_size(theme::font(13.))
                        .line_height(relative(1.25))
                        .text_color(palette.ink3)
                        .child(text.to_owned()),
                )
            })
            .child(input);
        return div().id(id).relative().h(px(38.)).child(face);
    }
    if let Some(ps) = palette.playstation {
        // PlayStation 输入台：38px 高玻璃胶囊 + 受光细边，聚焦换成白色（亮色墨色）细框。
        let border = if focused {
            palette.components.input_focus_border
        } else {
            palette.components.input_border
        };
        let face = div()
            .relative()
            .size_full()
            .flex()
            .items_center()
            .rounded(px(palette.shape.control_radius))
            .border_1()
            .border_color(border)
            .bg(palette.components.input_bg)
            .font_family(crate::ui::playstation::sans())
            .text_color(ps.white)
            .when(!focused, |this| {
                this.hover(move |style| style.border_color(ps.glass_rim))
            })
            .when_some(placeholder, |this, (text, left, right)| {
                this.child(
                    div()
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .left(left)
                        .right(right)
                        .flex()
                        .items_center()
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_size(theme::font(13.))
                        .line_height(relative(1.25))
                        .text_color(ps.mist)
                        .child(text.to_owned()),
                )
            })
            .child(input);
        return div().id(id).relative().h(px(38.)).child(face);
    }
    if let Some(nomos) = palette.nomos {
        // Nomos 输入框：34px 高、磨砂镀层面、完整胶囊（细框发丝线）；聚焦换成蓝钢细框，无光晕。
        let border = if focused {
            palette.components.input_focus_border
        } else {
            palette.components.input_border
        };
        let face = div()
            .relative()
            .size_full()
            .flex()
            .items_center()
            .rounded(px(palette.shape.control_radius))
            .border_1()
            .border_color(border)
            .bg(nomos.frosted)
            .text_color(palette.ink)
            .when(!focused, |this| {
                this.hover(move |style| style.border_color(palette.hairline_strong))
            })
            .when_some(placeholder, |this, (text, left, right)| {
                this.child(
                    div()
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .left(left)
                        .right(right)
                        .flex()
                        .items_center()
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_size(theme::font(13.))
                        .line_height(relative(1.25))
                        .text_color(palette.ink3)
                        .child(text.to_owned()),
                )
            })
            .child(input);
        return div().id(id).relative().h(px(34.)).child(face);
    }
    if palette.teenage.is_some() {
        // TE 输入框：34px 高、圆角 8、机身灰底 + 发丝线，聚焦切成墨色描边；无光晕。
        let border = if focused {
            palette.components.input_focus_border
        } else {
            palette.components.input_border
        };
        let face = div()
            .relative()
            .size_full()
            .flex()
            .items_center()
            .rounded(px(palette.shape.control_radius))
            .border_1()
            .border_color(border)
            .bg(palette.components.input_bg)
            .text_color(palette.ink)
            .when(!focused, |this| {
                this.hover(move |style| style.bg(palette.control_hover))
            })
            .when_some(placeholder, |this, (text, left, right)| {
                this.child(
                    div()
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .left(left)
                        .right(right)
                        .flex()
                        .items_center()
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_size(theme::font(13.))
                        .line_height(relative(1.25))
                        .text_color(palette.ink3)
                        .child(text.to_owned()),
                )
            })
            .child(input);
        return div().id(id).relative().h(px(34.)).child(face);
    }
    if palette.feishu.is_some() {
        // Feishu 输入框：34px 高、圆角 8、白底 + #DEE0E3 描边，聚焦主蓝描边 + 浅蓝焦点环。
        let border = if focused {
            palette.components.input_focus_border
        } else {
            palette.components.input_border
        };
        let face = div()
            .relative()
            .size_full()
            .flex()
            .items_center()
            .rounded(px(palette.shape.control_radius))
            .border_1()
            .border_color(border)
            .bg(palette.components.input_bg)
            .text_color(palette.ink)
            .when(focused, |this| {
                this.shadow(vec![BoxShadow {
                    color: palette.accent.opacity(0.16),
                    offset: point(px(0.), px(0.)),
                    blur_radius: px(0.),
                    spread_radius: px(2.),
                    inset: false,
                }])
            })
            .when(!focused, |this| {
                this.hover(move |style| style.border_color(palette.hairline_strong))
            })
            .when_some(placeholder, |this, (text, left, right)| {
                this.child(
                    div()
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .left(left)
                        .right(right)
                        .flex()
                        .items_center()
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_size(theme::font(13.))
                        .line_height(relative(1.25))
                        .text_color(palette.ink3)
                        .child(text.to_owned()),
                )
            })
            .child(input);
        return div().id(id).relative().h(px(34.)).child(face);
    }
    if palette.framework.is_some() {
        let border = if focused {
            palette.components.input_focus_border
        } else {
            palette.components.input_border
        };
        let face = div()
            .relative()
            .size_full()
            .flex()
            .items_center()
            .rounded(px(palette.shape.segment_track_radius))
            .border_1()
            .border_color(border)
            .bg(palette.components.input_bg)
            .text_color(palette.ink)
            .when(!focused, |this| {
                this.hover(move |style| style.bg(palette.control_hover))
            })
            .when_some(placeholder, |this, (text, left, right)| {
                this.child(
                    div()
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .left(left)
                        .right(right)
                        .flex()
                        .items_center()
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_size(theme::font(13.))
                        .line_height(relative(1.25))
                        .text_color(palette.ink3)
                        .child(text.to_owned()),
                )
            })
            .child(input);
        return div().id(id).relative().h(px(32.)).child(face);
    }
    if let Some(skin) = palette.figma {
        let border = if focused {
            palette.accent
        } else {
            palette.components.input_border
        };
        let face = div()
            .relative()
            .size_full()
            .flex()
            .items_center()
            .rounded(px(skin.field_radius))
            .border_1()
            .border_color(border)
            .bg(palette.components.input_bg)
            .text_color(palette.ink)
            .when(focused, |this| {
                this.shadow(vec![BoxShadow {
                    color: palette.accent,
                    offset: point(px(0.), px(0.)),
                    blur_radius: px(0.),
                    spread_radius: px(0.5),
                    inset: false,
                }])
            })
            .when(!focused, |this| {
                this.hover(move |style| style.bg(palette.control_hover))
            })
            .when_some(placeholder, |this, (text, left, right)| {
                this.child(
                    div()
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .left(left)
                        .right(right)
                        .flex()
                        .items_center()
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_size(theme::font(13.))
                        .line_height(relative(1.25))
                        .text_color(palette.ink3)
                        .child(text.to_owned()),
                )
            })
            .child(input);
        return div().id(id).relative().h(px(32.)).child(face);
    }
    let height = if glass { 36. } else { 32. };
    let border = if focused {
        if flat {
            palette.accent_ink
        } else if glass {
            palette.components.input_focus_border
        } else {
            palette.accent_ink.opacity(0.65)
        }
    } else if glass {
        palette.glass_rim_bottom
    } else {
        palette.hairline_strong
    };
    let face = div()
        .relative()
        .size_full()
        .flex()
        .items_center()
        .rounded(px(palette.shape.control_radius))
        .border_1()
        .border_color(border)
        .bg(if flat {
            palette.surface2
        } else if glass {
            if focused {
                palette.glass_hover
            } else {
                palette.glass
            }
        } else {
            palette.surface1
        })
        .text_color(palette.ink)
        .when(focused && !flat && !glass, |this| {
            this.shadow(vec![BoxShadow {
                color: palette.accent_ink.opacity(0.16),
                offset: point(px(0.), px(0.)),
                blur_radius: px(0.),
                spread_radius: px(2.),
                inset: false,
            }])
        })
        .when(glass && focused, |this| {
            this.shadow(vec![BoxShadow {
                color: palette.accent_ink.opacity(0.14),
                offset: point(px(0.), px(0.)),
                blur_radius: px(0.),
                spread_radius: px(2.),
                inset: false,
            }])
        })
        .when(glass && !focused, |this| {
            this.shadow(vec![rim_shadow(palette.glass_rim_top)])
        })
        .when(glass, |this| {
            this.hover(move |style| style.bg(palette.glass_hover))
        })
        .when(!glass && !focused, |this| {
            this.hover(move |style| style.border_color(palette.hairline_strong))
        })
        .when_some(placeholder, |this, (text, left, right)| {
            this.child(
                div()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .left(left)
                    .right(right)
                    .flex()
                    .items_center()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_size(theme::font(13.))
                    .line_height(relative(1.25))
                    .text_color(palette.ink3)
                    .child(text.to_owned()),
            )
        })
        .child(input);
    div().id(id).relative().h(px(height)).child(face)
}

#[cfg(test)]
mod tests {
    use super::{
        Pill, SegmentStyle, Slide, Tone, button_radius, segment_style, spinner_geometry,
        update_slide,
    };
    use crate::theme::Palette;
    use gfs_settings::SkinPref;

    #[test]
    fn framework_and_figma_buttons_follow_their_field_radius() {
        let framework = Palette::resolve(SkinPref::new("framework"), false);
        for tone in [
            Tone::Primary,
            Tone::Secondary,
            Tone::Select,
            Tone::Ghost,
            Tone::Danger,
        ] {
            assert_eq!(
                button_radius(&framework, tone),
                framework.shape.segment_track_radius
            );
            assert_ne!(
                button_radius(&framework, tone),
                framework.shape.control_radius
            );
        }
        let figma = Palette::resolve(SkinPref::new("figma"), false);
        let field = figma.figma.unwrap().field_radius;
        assert_eq!(button_radius(&figma, Tone::Primary), field);
        assert_eq!(button_radius(&figma, Tone::Secondary), field);
        assert_eq!(button_radius(&figma, Tone::Select), field);
        assert_eq!(
            button_radius(&figma, Tone::Ghost),
            figma.shape.control_radius
        );
        let feishu = Palette::resolve(SkinPref::new("feishu"), false);
        for tone in [
            Tone::Primary,
            Tone::Secondary,
            Tone::Select,
            Tone::Ghost,
            Tone::Danger,
        ] {
            assert_eq!(button_radius(&feishu, tone), 8.);
        }
        assert_eq!(super::control_height(&feishu), 34.);
    }

    #[test]
    fn nomos_buttons_are_capsules_with_34px_control_height() {
        let nomos = Palette::resolve(SkinPref::new("nomos"), false);
        assert_eq!(super::control_height(&nomos), 34.);
        for tone in [
            Tone::Primary,
            Tone::Secondary,
            Tone::Select,
            Tone::Ghost,
            Tone::Danger,
        ] {
            assert_eq!(button_radius(&nomos, tone), 999.);
        }
        assert_eq!(nomos.typography.page_title_size, 34.);
    }

    #[test]
    fn spinner_geometry_keeps_the_dot_inside_the_track() {
        for side in [16., 24., 32., 40., 64.] {
            let geometry = spinner_geometry(side);
            let inner_edge = geometry.radius - geometry.stroke / 2.;
            let dot_far_edge = geometry.radius * 0.42 + geometry.dot_radius;
            assert!(dot_far_edge < inner_edge, "side={side}");
            assert!(geometry.radius > geometry.dot_radius, "side={side}");
        }
    }

    fn slide(selected: usize, to: Option<Pill>) -> Slide {
        Slide {
            selected,
            generation: 0,
            from: None,
            to,
        }
    }

    #[test]
    fn first_layout_places_the_pill_without_sliding() {
        let mut slide = slide(0, None);
        let pill = Pill {
            left: 2.,
            width: 80.,
        };
        assert_eq!(
            update_slide(&mut slide, 0, Some(pill)),
            (None, Some(pill), 0)
        );
    }

    #[test]
    fn choosing_another_option_slides_from_the_old_pill() {
        let first = Pill {
            left: 2.,
            width: 80.,
        };
        let second = Pill {
            left: 120.,
            width: 92.,
        };
        let mut slide = slide(0, Some(first));
        assert_eq!(
            update_slide(&mut slide, 2, Some(second)),
            (Some(first), Some(second), 1)
        );
    }

    #[test]
    fn re_rendering_with_the_same_choice_keeps_the_animation_id() {
        let pill = Pill {
            left: 2.,
            width: 80.,
        };
        let mut slide = slide(1, Some(pill));
        assert_eq!(
            update_slide(&mut slide, 1, Some(pill)),
            (None, Some(pill), 0)
        );
        // 窗口缩放后新几何直接落位，不重播滑动。
        let moved = Pill {
            left: 4.,
            width: 90.,
        };
        assert_eq!(
            update_slide(&mut slide, 1, Some(moved)),
            (None, Some(moved), 0)
        );
    }

    #[test]
    fn segmented_style_steps_down_as_the_table_narrows() {
        // 默认字号（1.0）：宽表格保留计数，中宽隐藏计数，窄表格只留图标。
        assert_eq!(segment_style(1000.), SegmentStyle::Full);
        assert_eq!(segment_style(800.), SegmentStyle::WithoutCounts);
        assert_eq!(segment_style(520.), SegmentStyle::Icons);
    }
}
